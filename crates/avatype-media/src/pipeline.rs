//! Parallel, silence-skipping, bounded-memory media transcription.
//!
//! The pipeline is producer/consumer:
//!
//! ```text
//! decode (ffmpeg pipe / WAV reader, streamed)
//!   -> Silero VAD segmentation (speech spans + padding)
//!   -> bounded channel of segments (<= 55 s each)
//!   -> N workers, each with its own tinyasr Transcription session
//!      over ONE shared, read-only loaded engine
//!   -> words assembled in segment order, timestamps offset exactly
//! ```
//!
//! Why sharing one engine is sound: `tinyasr::Models` is documented
//! read-only after load ("one instance can serve several sessions"),
//! each `Transcription` owns its streaming state, and the internal
//! parallel-for pool explicitly tolerates several sessions on one
//! instance (a contending parallel step runs on the calling thread
//! instead of queueing — see `crates/tinyasr/src/par.rs`). The core
//! pins `TinyAsrEngine: Sync` with a compile-time test. Loading one
//! engine per worker would duplicate ~40 MB of weights per worker
//! for no benefit.
//!
//! Memory bound: the decoder streams, the segmenter keeps at most
//! one segment plus padding/lookahead, the channel holds a bounded
//! number of segments, and each worker's `Transcription` keeps its
//! own sliding window. Nothing scales with recording duration
//! except the resulting word list.
//!
//! Determinism: segment boundaries depend only on the audio and VAD
//! probabilities (never on timing), workers may finish out of order
//! but results are assembled by segment sequence number, and
//! tinyasr results do not depend on thread count. The same file
//! with the same options produces the same words; changing the
//! worker count does not change segmentation, so it does not change
//! the transcript either.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender};
use std::sync::Mutex;

use avatype_core::Word;

use crate::error::{MediaError, Result};

pub const SAMPLE_RATE: usize = 16_000;
/// Samples per Silero VAD probability (32 ms).
pub const VAD_CHUNK_SAMPLES: usize = 512;
/// Longest segment handed to one worker (the pre-0.5.3 chunk size).
pub const MAX_SEGMENT_SAMPLES: usize = 55 * SAMPLE_RATE;
/// Silence kept on each side of a speech span (0.6 s, raised from
/// 0.35 s in 0.5.4 after a real 2h6m run whose opening cue moved
/// ~13 s versus the pre-VAD pipeline). Generous on purpose: Silero
/// can mark quiet onsets late, and clipping a quiet first syllable
/// costs accuracy while 0.6 s of silence costs almost no decode
/// time (tinyasr compresses long pauses internally too).
pub const PAD_SAMPLES: usize = 9_600;
/// Speech spans separated by less silence than this are one segment
/// (1.2 s): sentence-internal pauses stay in context.
pub const MERGE_GAP_SAMPLES: usize = 19_200;
/// Left context prepended when a long speech span must be split:
/// the next segment hears this much of the previous segment's tail
/// (words ending inside it are dropped as duplicates).
pub const CONTEXT_SAMPLES: usize = PAD_SAMPLES;
/// RMS above which audio with zero VAD speech is treated as "VAD is
/// probably wrong" (loud music/noise) and falls back to transcribing
/// everything, instead of silently returning an empty transcript.
const LOUD_RMS: f32 = 0.02;

// ---- thread budget -----------------------------------------------------

/// How a transcription job splits its CPU budget: `workers` segments
/// decode concurrently, each worker's engine may use
/// `engine_threads` threads for its bigger steps. The product is
/// the job's approximate core ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThreadBudget {
    pub workers: usize,
    pub engine_threads: usize,
}

impl ThreadBudget {
    /// Efficiency-first default from the machine's parallelism
    /// (0.5.4 sweep, docs/en/benchmarks.md): engine_threads = 1
    /// was the most speed-per-CPU-second at every worker count —
    /// per-worker thread parallelism mostly buys contention —
    /// and workers = half the 3/4-core budget was the knee
    /// (4-core VM: 2x1 best on BOTH wall time and efficiency,
    /// 98x realtime at 8.4 CPU-s vs 2x2 at 90x / 9.2 CPU-s).
    /// The real i7-11700 0.5.3 run (6x2) was 1.91x faster in
    /// wall time but spent +54% total CPU-seconds; that shape
    /// stays available explicitly via --workers/--engine-threads
    /// as the fast option, it is just no longer the default.
    /// Capped at 6 workers; Android cap keeps the math sane if
    /// media ever runs on a phone.
    ///
    /// Examples: 16 threads -> 6 workers x 1; 8 -> 3x1; 4 -> 2x1;
    /// 2 -> 1x1; 1 -> 1x1.
    pub fn default_for(available: usize) -> ThreadBudget {
        #[cfg(target_os = "android")]
        let cap = 4;
        #[cfg(not(target_os = "android"))]
        let cap = 12;
        let budget = available.saturating_sub(available / 4).clamp(1, cap);
        let workers = budget.div_ceil(2).clamp(1, 6);
        let engine_threads = 1;
        ThreadBudget {
            workers,
            engine_threads,
        }
    }

    pub fn current_default() -> ThreadBudget {
        let available = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        Self::default_for(available)
    }

    /// Apply user/agent overrides. Each override must be 1..=32 and
    /// the product at most 64 — beyond that the request is a mistake
    /// (or a fork bomb), not a tuning choice.
    pub fn resolve(
        available: usize,
        workers: Option<u32>,
        engine_threads: Option<u32>,
    ) -> Result<ThreadBudget> {
        for (name, value) in [("workers", workers), ("engine_threads", engine_threads)] {
            if let Some(v) = value {
                if !(1..=32).contains(&v) {
                    return Err(MediaError::InvalidArgument(format!(
                        "{name} must be between 1 and 32, got {v}"
                    )));
                }
            }
        }
        let default = Self::default_for(available);
        let budget = default.workers * 2; // pre-0.5.4 split budget for single overrides
        let resolved = match (workers, engine_threads) {
            (Some(w), Some(t)) => ThreadBudget {
                workers: w as usize,
                engine_threads: t as usize,
            },
            (Some(w), None) => ThreadBudget {
                workers: w as usize,
                engine_threads: (budget / w as usize).max(1),
            },
            (None, Some(t)) => ThreadBudget {
                workers: (budget / t as usize).max(1),
                engine_threads: t as usize,
            },
            (None, None) => default,
        };
        if resolved.workers * resolved.engine_threads > 64 {
            return Err(MediaError::InvalidArgument(format!(
                "workers x engine_threads must be at most 64, got {} x {}",
                resolved.workers, resolved.engine_threads
            )));
        }
        Ok(resolved)
    }
}

// ---- segmentation ------------------------------------------------------

/// One unit of transcription work: up to [`MAX_SEGMENT_SAMPLES`] of
/// 16 kHz mono audio starting at an exact sample offset.
/// `context_samples` leading samples are left context borrowed from
/// the previous segment (split long speech); words ending inside
/// the context are duplicates and dropped during assembly.
#[derive(Clone, Debug)]
pub struct Segment {
    pub seq: u64,
    pub start_sample: u64,
    pub context_samples: usize,
    pub audio: Vec<f32>,
}

impl Segment {
    pub fn end_sample(&self) -> u64 {
        self.start_sample + self.audio.len() as u64
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SegmentStats {
    pub total_samples: u64,
    /// Samples actually handed to the recognizer (segments incl.
    /// padding/context). `decoded / total` is the VAD savings ratio.
    pub decoded_samples: u64,
    /// Samples VAD classified as speech (probability above the
    /// model's `vad_off` threshold).
    pub speech_samples: u64,
    pub segments: u64,
    /// True when VAD was disabled, failed, or found no speech in
    /// loud audio, and fixed-size segments were used instead.
    pub vad_fallback: bool,
}

impl SegmentStats {
    pub fn decoded_ratio(&self) -> f64 {
        if self.total_samples == 0 {
            1.0
        } else {
            self.decoded_samples as f64 / self.total_samples as f64
        }
    }
}

/// Streaming segmenter. Feed decoded audio together with the VAD
/// probabilities for its complete 512-sample chunks (in stream
/// order); receive finished segments. With VAD disabled — or after
/// a VAD failure — it emits fixed [`MAX_SEGMENT_SAMPLES`] segments
/// (the pre-0.5.3 behaviour, plus left context at the joins).
///
/// Speech classification is deliberately conservative: a chunk is
/// speech when its probability exceeds 70% of the model's
/// `vad_off` (the lower hysteresis threshold, per-pack tuned —
/// e.g. very low for soft-speech packs; the 0.7 factor, added in
/// 0.5.4, keeps quiet dialogue that hovers just under `vad_off`),
/// spans merge across gaps under 1.2 s, and 0.6 s of padding is
/// kept on both sides. The failure mode this chooses is "decode
/// some silence", never "drop quiet speech".
pub struct Segmenter {
    vad_enabled: bool,
    speech_threshold: f32,
    /// Buffered audio not yet emitted or pruned; `buf[0]` is global
    /// sample `buf_start`. Bounded by one segment + lookahead.
    buf: Vec<f32>,
    buf_start: u64,
    total_samples: u64,
    /// VAD probabilities for chunks starting at `probs_start_chunk`.
    probs: Vec<f32>,
    probs_start_chunk: u64,
    scored_chunks: u64,
    /// Open speech span (first speech sample, last speech end).
    open_span: Option<(u64, u64)>,
    speech_chunks: u64,
    max_chunk_rms: f32,
    fallback: bool,
    next_seq: u64,
    emitted_end: u64,
    decoded_samples: u64,
}

impl Segmenter {
    /// `vad_off` is the pack's lower VAD threshold. Pass
    /// `vad_enabled = false` to transcribe everything.
    pub fn new(vad_enabled: bool, vad_off: f32) -> Segmenter {
        Segmenter {
            vad_enabled,
            speech_threshold: (vad_off.clamp(0.0, 1.0) * 0.7),
            buf: Vec::new(),
            buf_start: 0,
            total_samples: 0,
            probs: Vec::new(),
            probs_start_chunk: 0,
            scored_chunks: 0,
            open_span: None,
            speech_chunks: 0,
            max_chunk_rms: 0.0,
            fallback: !vad_enabled,
            next_seq: 0,
            emitted_end: 0,
            decoded_samples: 0,
        }
    }

    pub fn stats(&self) -> SegmentStats {
        SegmentStats {
            total_samples: self.total_samples,
            decoded_samples: self.decoded_samples,
            speech_samples: self.speech_chunks * VAD_CHUNK_SAMPLES as u64,
            segments: self.next_seq,
            vad_fallback: self.fallback,
        }
    }

    /// Feed audio and the VAD probabilities of its next complete
    /// 512-sample chunks. Returns segments that became final.
    pub fn push(&mut self, audio: &[f32], probs: &[f32]) -> Vec<Segment> {
        for chunk in audio.chunks(VAD_CHUNK_SAMPLES) {
            let rms = avatype_core::audio::rms_level(chunk);
            if rms > self.max_chunk_rms {
                self.max_chunk_rms = rms;
            }
        }
        self.buf.extend_from_slice(audio);
        self.total_samples += audio.len() as u64;
        let mut out = Vec::new();
        if self.vad_enabled && !self.fallback {
            for &p in probs {
                if !p.is_finite() {
                    // VAD failure: fall back to transcribing
                    // everything from what is still buffered.
                    self.enter_fallback();
                    break;
                }
                let chunk_start = self.scored_chunks * VAD_CHUNK_SAMPLES as u64;
                if p > self.speech_threshold {
                    self.speech_chunks += 1;
                    let end = chunk_start + VAD_CHUNK_SAMPLES as u64;
                    match &mut self.open_span {
                        Some((_, last_end)) => *last_end = end,
                        None => self.open_span = Some((chunk_start, end)),
                    }
                }
                self.probs.push(p);
                self.scored_chunks += 1;
                // Emit per probability, not per push: a push that
                // contains a whole silence gap plus the next speech
                // must close the previous span at the gap, or
                // segmentation would depend on decoder chunk sizes
                // (pipe reads vary with scheduling).
                self.emit_ready(&mut out, false);
            }
            // Loud audio, a full segment's worth, and VAD has never
            // heard speech: VAD is wrong for this content (music,
            // noise, a broken model). Transcribe everything instead
            // of returning silence. Buffered audio is still whole
            // here because pruning below retains it in this state.
            if !self.fallback
                && self.speech_chunks == 0
                && self.max_chunk_rms > LOUD_RMS
                && self.total_samples >= MAX_SEGMENT_SAMPLES as u64
            {
                self.enter_fallback();
            }
        }
        self.emit_ready(&mut out, false);
        self.prune();
        out
    }

    /// End of stream: flush the open span / remaining audio.
    pub fn finish(&mut self) -> Vec<Segment> {
        // Same loud-but-no-speech guard for short recordings.
        if self.vad_enabled
            && !self.fallback
            && self.speech_chunks == 0
            && self.max_chunk_rms > LOUD_RMS
            && self.total_samples > 0
        {
            self.enter_fallback();
        }
        let mut out = Vec::new();
        self.emit_ready(&mut out, true);
        out
    }

    fn enter_fallback(&mut self) {
        self.fallback = true;
        self.open_span = None;
        // Fixed segments resume from the first un-emitted sample;
        // audio pruned before the failure was scored silence (or
        // already emitted), so nothing speech-like is lost.
        self.emitted_end = self.emitted_end.max(self.buf_start);
    }

    fn emit_ready(&mut self, out: &mut Vec<Segment>, finishing: bool) {
        if self.fallback {
            loop {
                let start = self.emitted_end;
                let available = self.total_samples.saturating_sub(start);
                if available == 0 {
                    break;
                }
                if !finishing && available < MAX_SEGMENT_SAMPLES as u64 {
                    break;
                }
                let len = available.min(MAX_SEGMENT_SAMPLES as u64) as usize;
                let context = if start == 0 {
                    0
                } else {
                    CONTEXT_SAMPLES.min((start - self.buf_start) as usize)
                };
                out.push(self.take_segment(start - context as u64, start + len as u64, context));
                self.emitted_end = start + len as u64;
                if finishing && self.emitted_end >= self.total_samples {
                    break;
                }
            }
            return;
        }
        while let Some((span_start, span_end)) = self.open_span {
            let seg_start = span_start.saturating_sub(PAD_SAMPLES as u64);
            let scored_to = self.scored_chunks * VAD_CHUNK_SAMPLES as u64;
            // Split an over-long span at its quietest chunk in the
            // last 10 s before the cap, so the cut lands in a pause
            // if there is one. The next segment re-hears CONTEXT
            // samples before the cut.
            if span_end - seg_start > MAX_SEGMENT_SAMPLES as u64
                && (finishing || scored_to >= seg_start + MAX_SEGMENT_SAMPLES as u64)
            {
                let cap = seg_start + MAX_SEGMENT_SAMPLES as u64;
                let split = self.quietest_split(cap).min(self.total_samples);
                let context = if span_start == self.emitted_end && span_start > 0 {
                    CONTEXT_SAMPLES.min((span_start - self.buf_start) as usize)
                } else {
                    0
                };
                out.push(self.take_segment(seg_start, split, context));
                self.emitted_end = split;
                // Speech continues after the split; the open span
                // restarts there (its pad becomes left context).
                self.open_span = Some((split, span_end));
                continue;
            }
            // Emit once the following gap is confirmed longer than
            // the merge window (plus padding), or at end of stream.
            let gap_confirmed = scored_to >= span_end + (MERGE_GAP_SAMPLES + PAD_SAMPLES) as u64;
            if finishing || gap_confirmed {
                let seg_end = (span_end + PAD_SAMPLES as u64).min(self.total_samples);
                // Context: only when this span was created by a
                // split (its start is the previous segment's end).
                let context = if span_start == self.emitted_end && span_start > 0 {
                    CONTEXT_SAMPLES.min((span_start - self.buf_start) as usize)
                } else {
                    0
                };
                let start = if context > 0 {
                    span_start - context as u64
                } else {
                    seg_start.max(self.emitted_end)
                };
                out.push(self.take_segment(start, seg_end, context));
                self.emitted_end = seg_end;
                self.open_span = None;
                continue;
            }
            break;
        }
    }

    /// Quietest VAD chunk boundary in `(cap - 10s, cap]`, as a sample
    /// offset. Ties go to the latest boundary (longest segment).
    /// Deterministic: depends only on the probabilities.
    fn quietest_split(&self, cap: u64) -> u64 {
        let window = 10 * SAMPLE_RATE as u64;
        let lo_chunk = cap.saturating_sub(window) / VAD_CHUNK_SAMPLES as u64;
        let hi_chunk = cap / VAD_CHUNK_SAMPLES as u64;
        let mut best: Option<(f32, u64)> = None;
        for chunk in lo_chunk..hi_chunk {
            let Some(&p) = chunk
                .checked_sub(self.probs_start_chunk)
                .and_then(|i| self.probs.get(i as usize))
            else {
                continue;
            };
            let boundary = (chunk + 1) * VAD_CHUNK_SAMPLES as u64;
            if best.is_none_or(|(bp, _)| p <= bp) {
                best = Some((p, boundary));
            }
        }
        best.map(|(_, b)| b).unwrap_or(cap)
    }

    fn take_segment(&mut self, start: u64, end: u64, context: usize) -> Segment {
        let from = (start - self.buf_start) as usize;
        let to = (end - self.buf_start) as usize;
        let audio = self.buf[from..to].to_vec();
        self.decoded_samples += audio.len() as u64;
        let segment = Segment {
            seq: self.next_seq,
            start_sample: start,
            context_samples: context,
            audio,
        };
        self.next_seq += 1;
        segment
    }

    /// Drop buffered audio/probabilities no future segment can need.
    fn prune(&mut self) {
        let keep_from = if self.fallback {
            // Keep CONTEXT before the next fixed segment.
            self.emitted_end.saturating_sub(CONTEXT_SAMPLES as u64)
        } else if let Some((span_start, _)) = self.open_span {
            span_start
                .saturating_sub((PAD_SAMPLES + CONTEXT_SAMPLES) as u64)
                .max(self.emitted_end.saturating_sub(CONTEXT_SAMPLES as u64))
        } else if self.speech_chunks == 0 && self.max_chunk_rms > LOUD_RMS {
            // Loud but no speech yet: retain (bounded by the
            // fallback trigger at one segment) so the fallback can
            // still transcribe it.
            self.buf_start
        } else {
            // Silence: keep only enough for the next span's pad.
            let scored_to = self.scored_chunks * VAD_CHUNK_SAMPLES as u64;
            scored_to.saturating_sub((PAD_SAMPLES + VAD_CHUNK_SAMPLES) as u64)
        };
        if keep_from > self.buf_start {
            let drop = (keep_from - self.buf_start) as usize;
            self.buf.drain(..drop.min(self.buf.len()));
            self.buf_start = keep_from;
        }
        // Probabilities older than the buffered audio are only
        // needed for split-point search inside the open span.
        let keep_chunk = self.buf_start / VAD_CHUNK_SAMPLES as u64;
        if keep_chunk > self.probs_start_chunk {
            let drop = (keep_chunk - self.probs_start_chunk) as usize;
            self.probs.drain(..drop.min(self.probs.len()));
            self.probs_start_chunk = keep_chunk;
        }
    }
}

// ---- parallel execution ------------------------------------------------

/// Transcribe segments from `rx` (plus already-received
/// `initial` segments, e.g. the language-detection sample) on `workers`
/// threads, assembling words in segment order with exact timestamp
/// offsets. `transcribe` runs concurrently and must be `Sync`.
///
/// Cancellation/error: `stop` is set on the first error or when
/// `cancel` is observed, workers drain (discard) the channel so the
/// producer never blocks on a full queue, and in-flight segments
/// finish (bounded by one segment's decode). `on_progress` is
/// called with each completed segment (in completion order).
pub fn run_parallel<F>(
    initial: Vec<Segment>,
    rx: Receiver<Segment>,
    workers: usize,
    cancel: &AtomicBool,
    stop: &AtomicBool,
    on_progress: &(dyn Fn(&Segment) + Sync),
    transcribe: F,
) -> Result<Vec<Word>>
where
    F: Fn(&Segment) -> Result<Vec<Word>> + Sync,
{
    let workers = workers.max(1);
    let rx = Mutex::new(rx);
    let initial = Mutex::new(initial.into_iter());
    // (seq, start_sample, context_samples, words) per segment.
    type SegmentWords = (u64, u64, usize, Vec<Word>);
    let results: Mutex<Vec<SegmentWords>> = Mutex::new(Vec::new());
    let first_error: Mutex<Option<MediaError>> = Mutex::new(None);

    let record_error = |error: MediaError| {
        stop.store(true, Ordering::Relaxed);
        let mut slot = first_error.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(error);
        }
    };

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let segment = {
                    let mut initial = initial.lock().unwrap_or_else(|e| e.into_inner());
                    match initial.next() {
                        Some(segment) => Some(segment),
                        None => rx.lock().unwrap_or_else(|e| e.into_inner()).recv().ok(),
                    }
                };
                let Some(segment) = segment else {
                    break; // producer finished and channel drained
                };
                if stop.load(Ordering::Relaxed) {
                    continue; // drain without decoding
                }
                if cancel.load(Ordering::Relaxed) {
                    record_error(MediaError::Cancelled);
                    continue;
                }
                match transcribe(&segment) {
                    Ok(words) => {
                        on_progress(&segment);
                        results.lock().unwrap_or_else(|e| e.into_inner()).push((
                            segment.seq,
                            segment.start_sample,
                            segment.context_samples,
                            words,
                        ));
                    }
                    Err(error) => record_error(error),
                }
            });
        }
    });

    if let Some(error) = first_error.into_inner().unwrap_or_else(|e| e.into_inner()) {
        return Err(error);
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(MediaError::Cancelled);
    }
    let mut results = results.into_inner().unwrap_or_else(|e| e.into_inner());
    results.sort_by_key(|(seq, _, _, _)| *seq);
    let mut all_words = Vec::new();
    for (_, start_sample, context_samples, words) in results {
        let offset_s = start_sample as f32 / SAMPLE_RATE as f32;
        let context_s = context_samples as f32 / SAMPLE_RATE as f32;
        for mut word in words {
            // Drop duplicates the left context re-heard.
            if context_samples > 0 && word.end <= context_s + 0.05 {
                continue;
            }
            word.start += offset_s;
            word.end += offset_s;
            all_words.push(word);
        }
    }
    Ok(all_words)
}

/// Channel capacity for segments in flight: enough to keep workers
/// fed while the decoder runs ahead, small enough to bound memory
/// (each segment <= ~3.5 MB of f32).
pub fn segment_channel(workers: usize) -> (SyncSender<Segment>, Receiver<Segment>) {
    std::sync::mpsc::sync_channel(workers.max(1) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHUNK: usize = VAD_CHUNK_SAMPLES;

    /// Feed `seconds` of audio with a per-chunk probability pattern:
    /// `speech` ranges are (start_s, end_s) at probability 0.9,
    /// elsewhere 0.01. Audio is a constant 0.1 (loud enough to trip
    /// the loud guard, quiet enough to be unremarkable).
    fn feed(segmenter: &mut Segmenter, seconds: f64, speech: &[(f64, f64)]) -> Vec<Segment> {
        let chunks = (seconds * SAMPLE_RATE as f64) as usize / CHUNK;
        let mut out = Vec::new();
        // Feed in 1 s slices to exercise streaming behaviour.
        let mut done = 0;
        while done < chunks {
            let n = (SAMPLE_RATE / CHUNK).min(chunks - done);
            let probs: Vec<f32> = (done..done + n)
                .map(|c| {
                    let t = c as f64 * CHUNK as f64 / SAMPLE_RATE as f64;
                    if speech.iter().any(|(a, b)| t >= *a && t < *b) {
                        0.9
                    } else {
                        0.01
                    }
                })
                .collect();
            out.extend(segmenter.push(&vec![0.1; n * CHUNK], &probs));
            done += n;
        }
        out
    }

    #[test]
    fn thread_budget_defaults_are_thermal_friendly() {
        let cases = [
            (1, 1, 1),
            (2, 1, 1),
            (4, 2, 1), // sweep winner on the 4-core VM
            (8, 3, 1),
            (16, 6, 1),
            (64, 6, 1), // capped: never pin a big machine by default
        ];
        for (available, workers, threads) in cases {
            let budget = ThreadBudget::default_for(available);
            assert_eq!(
                (budget.workers, budget.engine_threads),
                (workers, threads),
                "available={available}"
            );
            assert!(budget.workers * budget.engine_threads <= available.max(1));
        }
    }

    #[test]
    fn thread_budget_overrides_validate() {
        assert_eq!(
            ThreadBudget::resolve(16, Some(12), None).unwrap(),
            ThreadBudget {
                workers: 12,
                engine_threads: 1
            }
        );
        assert_eq!(
            ThreadBudget::resolve(16, None, Some(4)).unwrap(),
            ThreadBudget {
                workers: 3,
                engine_threads: 4
            }
        );
        assert!(ThreadBudget::resolve(16, Some(0), None).is_err());
        assert!(ThreadBudget::resolve(16, Some(33), None).is_err());
        assert!(ThreadBudget::resolve(16, Some(32), Some(32)).is_err());
    }

    #[test]
    fn vad_segments_skip_silence_with_exact_offsets() {
        // 60 s: speech 5-15 s and 40-50 s, silence elsewhere.
        let mut seg = Segmenter::new(true, 0.35);
        let mut segments = feed(&mut seg, 60.0, &[(5.0, 15.0), (40.0, 50.0)]);
        segments.extend(seg.finish());
        assert_eq!(segments.len(), 2, "{segments:?}");
        // VAD granularity is 512 samples: the 5 s onset is first
        // scored in chunk 157 (sample 80384), the 15 s offset ends
        // chunk 468 (sample 240128). Pad applies to those bounds.
        assert_eq!(segments[0].start_sample, 80_384 - PAD_SAMPLES as u64);
        assert_eq!(segments[0].end_sample(), 240_128 + PAD_SAMPLES as u64);
        assert_eq!(segments[1].start_sample, 40 * 16_000 - PAD_SAMPLES as u64);
        assert_eq!(segments[1].seq, 1);
        let stats = seg.stats();
        assert_eq!(stats.total_samples, 1875 * CHUNK as u64); // 60 s in whole VAD chunks
                                                              // Decoded: 2 x 10.7 s of 60 s — over 60% skipped.
        assert!(
            stats.decoded_ratio() < 0.4,
            "ratio {}",
            stats.decoded_ratio()
        );
        assert!(!stats.vad_fallback);
    }

    #[test]
    fn vad_merges_short_gaps_and_splits_long_speech() {
        // Gap of 0.8 s merges; continuous 130 s speech splits at
        // <= 55 s with context on the following segments.
        let mut seg = Segmenter::new(true, 0.35);
        let mut segments = feed(&mut seg, 20.0, &[(2.0, 6.0), (6.8, 10.0)]);
        segments.extend(seg.finish());
        assert_eq!(segments.len(), 1);

        let mut seg = Segmenter::new(true, 0.35);
        let mut segments = feed(&mut seg, 130.0, &[(0.0, 130.0)]);
        segments.extend(seg.finish());
        assert!(segments.len() >= 3, "{}", segments.len());
        for segment in &segments {
            assert!(segment.audio.len() <= MAX_SEGMENT_SAMPLES + CONTEXT_SAMPLES);
        }
        // Segments tile the timeline without gaps (context overlaps
        // the previous tail, then speech continues at its end).
        for pair in segments.windows(2) {
            assert_eq!(
                pair[1].start_sample + pair[1].context_samples as u64,
                pair[0].end_sample()
            );
            assert_eq!(pair[1].context_samples, CONTEXT_SAMPLES);
        }
        assert_eq!(segments.last().unwrap().end_sample(), 4062 * CHUNK as u64);
    }

    #[test]
    fn vad_failure_and_loud_silence_fall_back_to_full() {
        // Non-finite probability: everything is transcribed.
        let mut seg = Segmenter::new(true, 0.35);
        let mut segments = seg.push(&vec![0.1; 16_000], &[f32::NAN]);
        segments.extend(seg.finish());
        assert!(seg.stats().vad_fallback);
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].audio.len(), 16_000);

        // Loud audio VAD calls silence: full transcription, not an
        // empty transcript.
        let mut seg = Segmenter::new(true, 0.35);
        let mut segments = feed(&mut seg, 10.0, &[]);
        segments.extend(seg.finish());
        assert!(seg.stats().vad_fallback);
        let decoded: usize = segments.iter().map(|s| s.audio.len()).sum();
        assert_eq!(decoded, 312 * CHUNK);

        // Truly quiet silence: no segments, no fallback, no decode.
        let mut seg = Segmenter::new(true, 0.35);
        let probs = vec![0.01; 16_000 / CHUNK * 10];
        let mut segments = seg.push(&vec![0.0; 160_000], &probs);
        segments.extend(seg.finish());
        assert!(segments.is_empty());
        assert!(!seg.stats().vad_fallback);
        assert_eq!(seg.stats().decoded_samples, 0);
    }

    #[test]
    fn vad_quiet_onset_below_vad_off_is_kept_with_padding() {
        // Reference fixture for the 0.5.3 opening-cue difference
        // class: quiet dialogue whose VAD probability (0.28) sits
        // below the pack vad_off (0.35) must still be decoded,
        // with padding before the onset, not dropped as silence.
        let mut seg = Segmenter::new(true, 0.35);
        let chunks = 10 * SAMPLE_RATE / CHUNK;
        let probs: Vec<f32> = (0..chunks)
            .map(|c| {
                let t = c as f64 * CHUNK as f64 / SAMPLE_RATE as f64;
                if (2.0..5.0).contains(&t) {
                    0.28
                } else {
                    0.01
                }
            })
            .collect();
        let mut segments = seg.push(&vec![0.05; chunks * CHUNK], &probs);
        segments.extend(seg.finish());
        assert_eq!(segments.len(), 1, "{segments:?}");
        assert!(!seg.stats().vad_fallback);
        // Onset chunk starts at 2.0 s; segment must start PAD
        // before it and end PAD after the 5.0 s offset chunk.
        assert!(segments[0].start_sample <= 2 * 16_000 - PAD_SAMPLES as u64 + CHUNK as u64);
        assert!(segments[0].end_sample() >= 5 * 16_000 + PAD_SAMPLES as u64 - CHUNK as u64);
        assert!(seg.stats().speech_samples > 0);
    }

    #[test]
    fn vad_disabled_emits_fixed_segments() {
        let mut seg = Segmenter::new(false, 0.35);
        let mut segments = feed(&mut seg, 120.0, &[]);
        segments.extend(seg.finish());
        assert_eq!(segments.len(), 3); // 55 + 55 + 10
        assert_eq!(segments[0].audio.len(), MAX_SEGMENT_SAMPLES);
        assert_eq!(segments[1].context_samples, CONTEXT_SAMPLES);
        assert_eq!(
            segments[1].start_sample + CONTEXT_SAMPLES as u64,
            MAX_SEGMENT_SAMPLES as u64
        );
        assert_eq!(segments[2].end_sample(), 120 * 16_000);
    }

    fn word(text: &str, start: f32, end: f32) -> Word {
        Word {
            text: text.into(),
            start,
            end,
            join: false,
        }
    }

    #[test]
    fn parallel_assembly_preserves_order_offsets_and_dedup() {
        let (tx, rx) = segment_channel(4);
        // Segment 0 finishes last (sleeps), segment 1 has context
        // whose duplicate word must be dropped.
        for seq in 0..4u64 {
            tx.send(Segment {
                seq,
                start_sample: seq * 16_000 - if seq == 1 { CONTEXT_SAMPLES as u64 } else { 0 },
                context_samples: if seq == 1 { CONTEXT_SAMPLES } else { 0 },
                audio: vec![0.0; 16_000],
            })
            .unwrap();
        }
        drop(tx);
        let cancel = AtomicBool::new(false);
        let stop = AtomicBool::new(false);
        let progress = std::sync::atomic::AtomicU64::new(0);
        let words = run_parallel(
            Vec::new(),
            rx,
            4,
            &cancel,
            &stop,
            &|segment| {
                progress.fetch_add(segment.audio.len() as u64, Ordering::Relaxed);
            },
            |segment| {
                if segment.seq == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                if segment.seq == 1 {
                    // One word inside the context (duplicate of
                    // segment 0's tail), one real word at 1.5 s.
                    return Ok(vec![word("dup", 0.1, 0.3), word("w1", 1.5, 1.8)]);
                }
                Ok(vec![word(&format!("w{}", segment.seq), 0.5, 0.8)])
            },
        )
        .unwrap();
        let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, ["w0", "w1", "w2", "w3"]);
        assert_eq!(words[0].start, 0.5);
        // Segment 1 starts at 16000-PAD samples; its 1.5 s word
        // lands at (6400/16000)+1.5 = 1.9 s exactly.
        assert!((words[1].start - 1.9).abs() < 1e-6, "{}", words[1].start);
        assert_eq!(words[3].start, 3.5);
        assert_eq!(progress.load(Ordering::Relaxed), 4 * 16_000);
    }

    #[test]
    fn parallel_error_and_cancellation_drain_producer() {
        // Error in one segment: producer sending many segments must
        // not deadlock on the bounded channel.
        let (tx, rx) = segment_channel(2);
        let producer = std::thread::spawn(move || {
            for seq in 0..100u64 {
                if tx
                    .send(Segment {
                        seq,
                        start_sample: seq * 16_000,
                        context_samples: 0,
                        audio: vec![0.0; 16],
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        let cancel = AtomicBool::new(false);
        let stop = AtomicBool::new(false);
        let err = run_parallel(Vec::new(), rx, 2, &cancel, &stop, &|_| {}, |segment| {
            if segment.seq == 3 {
                Err(MediaError::ProcessFailed("boom".into()))
            } else {
                Ok(vec![])
            }
        })
        .unwrap_err();
        assert_eq!(err.kind(), "process_failed");
        assert!(stop.load(Ordering::Relaxed));
        producer.join().unwrap();

        // Pre-cancelled: typed cancellation, no decoding.
        let (tx, rx) = segment_channel(1);
        tx.send(Segment {
            seq: 0,
            start_sample: 0,
            context_samples: 0,
            audio: vec![0.0; 16],
        })
        .unwrap();
        drop(tx);
        let cancel = AtomicBool::new(true);
        let stop = AtomicBool::new(false);
        let err = run_parallel(Vec::new(), rx, 1, &cancel, &stop, &|_| {}, |_| {
            panic!("must not decode after cancellation")
        })
        .unwrap_err();
        assert_eq!(err.kind(), "cancelled");
    }
    #[test]
    fn segmentation_is_chunking_invariant() {
        // Same audio + probabilities fed in different chunk sizes
        // must yield identical segments: decoder pipe reads vary
        // with scheduling, and the transcript must not.
        let chunks = 4000usize; // ~128 s
        let probs: Vec<f32> = (0..chunks)
            .map(|c| {
                // Speech-ish pattern with long spans and gaps.
                let t = c as f32 * 0.032;
                if (t % 17.0) < 11.0 || t > 100.0 {
                    0.9
                } else {
                    0.01
                }
            })
            .collect();
        let audio = vec![0.1f32; chunks * CHUNK];
        let run = |feed_samples: usize| -> Vec<(u64, usize, usize)> {
            let mut seg = Segmenter::new(true, 0.35);
            let mut out = Vec::new();
            let mut done = 0usize;
            while done < audio.len() {
                let n = feed_samples.min(audio.len() - done);
                let p_from = done / CHUNK;
                let p_to = (done + n) / CHUNK;
                out.extend(seg.push(&audio[done..done + n], &probs[p_from..p_to]));
                done += n;
            }
            out.extend(seg.finish());
            out.iter()
                .map(|s| (s.start_sample, s.audio.len(), s.context_samples))
                .collect()
        };
        let reference = run(CHUNK);
        for feed in [1000usize, 16_384, 100_000, 999_983] {
            assert_eq!(run(feed), reference, "feed size {feed}");
        }
    }
}
