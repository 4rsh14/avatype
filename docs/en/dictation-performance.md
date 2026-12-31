# Dictation performance (0.5.4)

0.5.3 made the media/subtitle pipeline use the whole machine.
Normal voice-to-text still loaded the engine with a hardcoded
4 threads on every shell. 0.5.4 replaces that with a smart
thread budget everywhere, plus a parallel final pass for long
dictation on Android.

## Modes

Every shell shares the same four mode ids, stored as
`dictation_perf` (default `auto`):

| Mode | Meaning |
|---|---|
| `auto` | Platform default budget (same numbers as balanced today) |
| `low` | Battery/thermal first, about a quarter of the machine |
| `balanced` | About three quarters, capped |
| `max` | Latency first, everything but one core, capped higher |

Desktop: Settings → dictation performance. Android: Settings →
Dictation → performance (also carried in backup export/import).
iOS: Settings in the containing app. CLI:
`avatype transcribe <file.wav> [lang] [pack] --threads auto|low|balanced|max|N`.

## Budgets

Desktop engine threads from `available_parallelism`:

| Available | low | auto/balanced | max |
|---|---|---|---|
| 2 | 1 | 1 | 1 |
| 4 | 1 | 3 | 3 |
| 8 | 2 | 6 | 7 |
| 16 | 4 | 8 (cap) | 12 (cap) |

An i7-11700 (16 threads) now dictates with 8 engine threads by
default instead of 4; a 4-core laptop gets 3, leaving a core
for capture and the UI instead of pinning every core.

Android engine threads from processor count and detected
big-core count (sysfs `cpuinfo_max_freq`, cores at ≥80% of the
fastest; any failure falls back to half the processors):

| Device shape | low | auto/balanced | max |
|---|---|---|---|
| Galaxy A52s class (8 proc, 4 big) | 2 | 4 | 6 |
| 6 proc, unknown topology | 2 | 3 | 5 |
| 2 proc | 2 | 2 | 2 |
| 1 proc | 1 | 1 | 1 |

Balanced stays on the big cluster instead of spilling onto
little cores, which mostly adds latency variance and heat.
Changing the mode reloads the engine on next use when idle; a
live session is never disturbed mid-dictation.

iOS exposes no big/little topology: auto/balanced is half the
active processors clamped to 2..4, low is 2, max is 6, never
above the processor count (6-core iPhone: 3/2/3/6). The
keyboard extension cannot access the microphone (Apple
restriction), so this applies to batch transcription in the
containing app; there is no media pipeline on mobile.

## Long dictation final pass (Android)

Live streaming stays a single realtime session. When streaming
is unavailable and long dictation falls back to batch segments,
segments now transcribe through a bounded pool (low 1,
auto/balanced 2, max 3 workers) calling the core's parallel
segment transcription over shared model weights — weights are
not copied per worker. Batches are bounded (≤8 segments /
≤240 s of audio per native call) so memory stays bounded,
results merge in segment order deterministically, progress and
cancellation are preserved, and one bad segment retries alone
instead of blanking its batch.

Desktop long dictation is one streaming session with a final
flush; there is no chunk final pass to parallelize without
retaining all audio, so desktop gains come from the thread
budget itself.

## Measured (honest labels)

4-core Linux VM, synthetic 60 s harmonic-burst audio (not
speech; decode-cost only, zero-word transcript), en-fa pack,
median of 3, final-pass latency:

| Threads | Final pass | Peak RSS |
|---|---|---|
| 2 | 351 ms | ~97 MB |
| 4 (old hardcoded) | 408 ms | ~106 MB |
| auto (=3 here) | 322 ms | ~106 MB |

On this small shared VM the old hardcoded 4 was slower than
the auto budget of 3 (contention); transcripts were identical
across thread counts. These are VM numbers, not your machine:
reproduce with

```sh
python3 scripts/benchmark-dictation.py --binary <avatype> \
  --seconds 60 --threads 1,2,4,auto,low,balanced,max --repeats 3
```

or with a real recording: `--file your.wav --lang fa`.
On the Galaxy A52s, compare modes in Settings over the same
spoken paragraph; physical-device numbers are still pending
maintainer testing, and no on-device speedup is claimed yet.

## Guardrails

- Never 0 threads, never above the processor count, hard caps
  (desktop 8 balanced / 12 max; mobile 4 balanced / 6 max).
- Auto/balanced never pin every core: capture, UI and the OS
  keep headroom, and sustained dictation should not thermally
  throttle a phone or spin laptop fans. `max` is opt-in.
- Results do not depend on thread count (tinyasr parallel-for
  contract; verified identical transcripts in the benchmark
  and ordering/determinism unit tests). No accuracy change is
  intended or claimed.
- Dictation stays on CPU on every platform (see
  [gpu.md](gpu.md) for why).
