//! Dictation performance budgets (0.5.4): how many CPU threads a
//! dictation engine / long-dictation final pass may use, per
//! platform shape and user preference.
//!
//! Before 0.5.4 every shell hardcoded 4 engine threads: too many
//! for a 2-core laptop (pins the machine, fans spin), too few for a
//! 16-thread desktop (final-pass latency left on the table), and
//! blind to big/little phone SoCs. The functions here are pure
//! arithmetic over counts the shell measures
//! (`available_parallelism`, Android processor/big-core counts), so
//! they are unit-testable without hardware and every shell agrees
//! on the same tables.
//!
//! Guardrails shared by all tables: never 0 (a 0-thread engine
//! would hang or panic downstream), never pin *every* core in
//! Auto/Balanced (the OS, audio capture and UI keep headroom —
//! dictation is latency-sensitive but must not make the machine
//! unusable or thermally throttle a phone), and hard caps so a
//! many-core workstation does not spawn dozens of decode threads
//! for one utterance (tinyasr's parallel steps saturate well
//! before that; extra threads only add contention).

use std::sync::atomic::{AtomicUsize, Ordering};

/// User-facing dictation performance preference, shared verbatim by
/// desktop settings, the Android settings UI and CLI `--threads`.
/// Serialized as the lowercase [`DictationPerf::as_str`] form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DictationPerf {
    /// Platform default budget (same numbers as `Balanced` today;
    /// kept distinct so a future release can retune the default
    /// without changing what an explicit `Balanced` choice means).
    #[default]
    Auto,
    /// Battery/thermal first: about a quarter of the machine.
    Low,
    /// About three quarters of the machine, capped.
    Balanced,
    /// Latency first: everything but one core, capped higher.
    Max,
}

impl DictationPerf {
    pub fn as_str(&self) -> &'static str {
        match self {
            DictationPerf::Auto => "auto",
            DictationPerf::Low => "low",
            DictationPerf::Balanced => "balanced",
            DictationPerf::Max => "max",
        }
    }

    /// Parse a stored/typed value: case-insensitive, surrounding
    /// whitespace ignored. `None` for anything else (callers decide
    /// whether that is a settings error or falls back to `Auto`).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(DictationPerf::Auto),
            "low" => Some(DictationPerf::Low),
            "balanced" => Some(DictationPerf::Balanced),
            "max" => Some(DictationPerf::Max),
            _ => None,
        }
    }
}

/// Engine threads for desktop dictation from
/// `available_parallelism`.
///
/// | available | low | auto/balanced | max |
/// |-----------|-----|---------------|-----|
/// | 1         | 1   | 1             | 1   |
/// | 2         | 1   | 1             | 1   |
/// | 4         | 1   | 3             | 3   |
/// | 8         | 2   | 6             | 7   |
/// | 16        | 4   | 8 (cap)       | 12 (cap) |
/// | 32        | 4 (cap) | 8 (cap)   | 12 (cap) |
///
/// Balanced is `floor(3/4 * available)` capped at 8: on the
/// 4-core class the old hardcoded 4 pinned every core; 3 leaves
/// one for capture/UI. Max is `available - 1` capped at 12. Low is
/// `floor(available / 4)` capped at 4.
pub fn desktop_threads(available: usize, mode: DictationPerf) -> usize {
    let available = available.max(1);
    match mode {
        DictationPerf::Auto | DictationPerf::Balanced => (available * 3 / 4).clamp(1, 8),
        DictationPerf::Low => (available / 4).clamp(1, 4),
        DictationPerf::Max => available.saturating_sub(1).clamp(1, 12),
    }
}

/// Engine threads for phone dictation from the processor count and,
/// when the platform can report it, the big-core count
/// (`big_cores: None` = unknown topology, assume half the
/// processors are big — the common 4+4 / 2+6 shapes).
///
/// Galaxy A52s class (8 processors, 4 big): auto/balanced 4,
/// low 2, max 6. The balanced cap of 4 keeps decode on the big
/// cluster instead of spilling onto little cores (which mostly
/// adds latency variance and heat); max may spill two threads
/// past the big cluster for the final pass. Low is 2 (1 on a
/// single-processor device). The result never exceeds
/// `processors`, and a single processor always yields 1.
pub fn mobile_threads(processors: usize, big_cores: Option<usize>, mode: DictationPerf) -> usize {
    let processors = processors.max(1);
    let big = big_cores.map(|b| b.clamp(1, processors));
    let threads = match mode {
        DictationPerf::Auto | DictationPerf::Balanced => {
            big.unwrap_or(processors / 2).clamp(2, 4)
        }
        DictationPerf::Low => 2,
        DictationPerf::Max => match big {
            Some(big) => big + 2,
            None => processors.saturating_sub(1),
        }
        .clamp(1, 6),
    };
    threads.clamp(1, processors)
}

/// Concurrent segment workers for a long-dictation final pass
/// (desktop-style split of the same budget): the mode's thread
/// budget is split roughly evenly between segment workers and
/// per-segment engine threads, mirroring the media pipeline's
/// `ThreadBudget`, so `workers * engine_threads` stays near the
/// budget instead of multiplying past it. Capped at 4 workers
/// (each worker holds a decode session; more mostly multiplies
/// memory and contention) and at the segment count. `segments ==
/// 0` yields 0 — there is no work to staff.
///
/// `available_or_big` is the desktop `available_parallelism`, or
/// the phone big-core count (fall back to processors/2 when the
/// topology is unknown, matching [`mobile_threads`]).
///
/// | available_or_big | low | auto/balanced | max |
/// |------------------|-----|---------------|-----|
/// | 2                | 1   | 1             | 1   |
/// | 4 (A52s big)     | 1   | 2             | 2   |
/// | 8                | 1   | 3             | 4 (cap) |
/// | 16               | 2   | 4 (cap)       | 4 (cap) |
///
/// (with at least that many segments; fewer segments cap lower).
pub fn long_final_workers(available_or_big: usize, mode: DictationPerf, segments: usize) -> usize {
    if segments == 0 {
        return 0;
    }
    let budget = desktop_threads(available_or_big, mode);
    budget.div_ceil(2).clamp(1, 4).min(segments)
}

/// Run `f(index)` for `index in 0..count` on up to `workers`
/// scoped threads and collect the results **in index order**,
/// however they finish. Workers pull the next index from an atomic
/// counter (cheap work-stealing: a slow segment does not strand a
/// static partition), and the first error *by index* is returned
/// so failures are deterministic too. `workers` is clamped to
/// `1..=count.max(1)`; `count == 0` returns an empty vec without
/// spawning anything. A panicking worker surfaces as an `Err`
/// instead of unwinding into the caller.
pub fn parallel_map_ordered<T, F>(count: usize, workers: usize, f: F) -> Result<Vec<T>, String>
where
    T: Send,
    F: Fn(usize) -> Result<T, String> + Sync,
{
    if count == 0 {
        return Ok(Vec::new());
    }
    let workers = workers.clamp(1, count);
    if workers == 1 {
        return (0..count).map(&f).collect();
    }
    let next = AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<Result<T, String>>>> =
        (0..count).map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                if index >= count {
                    return;
                }
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(index)))
                    .unwrap_or_else(|_| Err(format!("segment worker panicked on index {index}")));
                *slots[index].lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
            });
        }
    });
    let mut out = Vec::with_capacity(count);
    for slot in slots {
        match slot.into_inner().unwrap_or_else(|e| e.into_inner()) {
            Some(Ok(value)) => out.push(value),
            Some(Err(e)) => return Err(e),
            None => return Err("segment worker finished without a result".into()),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use DictationPerf::*;

    #[test]
    fn parse_and_as_str_round_trip() {
        for mode in [Auto, Low, Balanced, Max] {
            assert_eq!(DictationPerf::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(DictationPerf::parse(" AUTO "), Some(Auto));
        assert_eq!(DictationPerf::parse("Low"), Some(Low));
        assert_eq!(DictationPerf::parse("BALANCED"), Some(Balanced));
        assert_eq!(DictationPerf::parse("max\n"), Some(Max));
        assert_eq!(DictationPerf::parse(""), None);
        assert_eq!(DictationPerf::parse("turbo"), None);
        assert_eq!(DictationPerf::parse("4"), None);
        assert_eq!(DictationPerf::default(), Auto);
    }

    #[test]
    fn desktop_thread_table() {
        // (available, low, balanced, max); auto == balanced.
        let table = [
            (0, 1, 1, 1),
            (1, 1, 1, 1),
            (2, 1, 1, 1),
            (3, 1, 2, 2),
            (4, 1, 3, 3),
            (6, 1, 4, 5),
            (8, 2, 6, 7),
            (12, 3, 8, 11),
            (16, 4, 8, 12),
            (32, 4, 8, 12),
        ];
        for (available, low, balanced, max) in table {
            assert_eq!(desktop_threads(available, Low), low, "low/{available}");
            assert_eq!(
                desktop_threads(available, Balanced),
                balanced,
                "balanced/{available}"
            );
            assert_eq!(
                desktop_threads(available, Auto),
                balanced,
                "auto/{available}"
            );
            assert_eq!(desktop_threads(available, Max), max, "max/{available}");
        }
    }

    #[test]
    fn mobile_thread_table() {
        // Galaxy A52s class: 8 processors, 4 big.
        assert_eq!(mobile_threads(8, Some(4), Auto), 4);
        assert_eq!(mobile_threads(8, Some(4), Balanced), 4);
        assert_eq!(mobile_threads(8, Some(4), Low), 2);
        assert_eq!(mobile_threads(8, Some(4), Max), 6);
        // Unknown topology: assume half are big.
        assert_eq!(mobile_threads(8, None, Auto), 4);
        assert_eq!(mobile_threads(8, None, Max), 6);
        assert_eq!(mobile_threads(6, None, Auto), 3);
        // Small / odd shapes never exceed the processor count.
        assert_eq!(mobile_threads(1, None, Auto), 1);
        assert_eq!(mobile_threads(1, Some(1), Max), 1);
        assert_eq!(mobile_threads(1, None, Low), 1);
        assert_eq!(mobile_threads(2, None, Auto), 2);
        assert_eq!(mobile_threads(2, None, Max), 1);
        assert_eq!(mobile_threads(4, Some(4), Auto), 4);
        assert_eq!(mobile_threads(4, Some(4), Max), 4);
        assert_eq!(mobile_threads(4, Some(2), Auto), 2);
        assert_eq!(mobile_threads(4, Some(2), Max), 4);
        // Big-cluster caps: balanced never past 4, max never past 6.
        assert_eq!(mobile_threads(12, Some(6), Balanced), 4);
        assert_eq!(mobile_threads(12, Some(6), Max), 6);
        assert_eq!(mobile_threads(0, None, Auto), 1);
    }

    #[test]
    fn long_final_worker_table() {
        // (available_or_big, low, balanced, max) with many segments.
        let table = [(2, 1, 1, 1), (4, 1, 2, 2), (8, 1, 3, 4), (16, 2, 4, 4)];
        for (available, low, balanced, max) in table {
            assert_eq!(long_final_workers(available, Low, 64), low);
            assert_eq!(long_final_workers(available, Balanced, 64), balanced);
            assert_eq!(long_final_workers(available, Auto, 64), balanced);
            assert_eq!(long_final_workers(available, Max, 64), max);
        }
        // Segment count caps, and no segments means no workers.
        assert_eq!(long_final_workers(16, Auto, 2), 2);
        assert_eq!(long_final_workers(16, Auto, 1), 1);
        assert_eq!(long_final_workers(16, Auto, 0), 0);
    }

    #[test]
    fn parallel_map_preserves_order_under_skew() {
        // Later indices finish first; results must stay in order.
        let out = parallel_map_ordered(16, 4, |i| {
            std::thread::sleep(std::time::Duration::from_millis((16 - i) as u64));
            Ok::<usize, String>(i * 10)
        })
        .unwrap();
        assert_eq!(out, (0..16).map(|i| i * 10).collect::<Vec<_>>());
    }

    #[test]
    fn parallel_map_empty_single_and_clamped_workers() {
        let empty: Vec<usize> = parallel_map_ordered(0, 4, |_| Ok(1)).unwrap();
        assert!(empty.is_empty());
        // workers > count and workers == 0 both clamp, not hang.
        assert_eq!(
            parallel_map_ordered(3, 99, |i| Ok::<usize, String>(i)).unwrap(),
            vec![0, 1, 2]
        );
        assert_eq!(
            parallel_map_ordered(3, 0, |i| Ok::<usize, String>(i)).unwrap(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn parallel_map_error_is_lowest_index_and_panic_is_error() {
        let err = parallel_map_ordered(8, 4, |i| {
            if i == 3 || i == 5 {
                Err(format!("boom {i}"))
            } else {
                Ok(i)
            }
        })
        .unwrap_err();
        assert_eq!(err, "boom 3");
        let err = parallel_map_ordered(4, 2, |i| -> Result<usize, String> {
            if i == 1 {
                panic!("worker blew up");
            }
            Ok(i)
        })
        .unwrap_err();
        assert!(err.contains("panicked"), "{err}");
    }
}
