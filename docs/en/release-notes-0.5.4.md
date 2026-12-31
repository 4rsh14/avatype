# AvaType 0.5.4 release notes

Status: in development, not yet published. v0.5.3 remains the
current published release until 0.5.4 is tagged and released.

## Why this release

0.5.3 optimized the media/subtitle pipeline, but normal
voice-to-text still loaded the engine with a hardcoded
4 threads on desktop, Android and iOS — too many for a 2-core
laptop, too few for a 16-thread desktop, blind to big/little
phone SoCs. Long dictation on Android also transcribed its
fallback segments one at a time. 0.5.4 fixes both. Details:
[dictation-performance.md](dictation-performance.md).

## What is new in 0.5.4

- **Smart dictation thread budget everywhere.** Four shared
  modes (`auto` default, `low`, `balanced`, `max`) in desktop
  Settings, Android Settings → Dictation (carried in backup
  export/import), iOS Settings, and CLI
  `avatype transcribe --threads`. Desktop auto is ~3/4 of
  cores capped at 8 (i7-11700: 8 threads, was 4; 4-core
  laptop: 3, leaving capture/UI headroom). Android auto
  follows the detected big-core count capped at 4 (Galaxy
  A52s class: 4; low 2, max 6), so sustained dictation stays
  on the big cluster instead of heating the phone. iOS auto
  is half the active processors clamped to 2..4. Changing
  the mode reloads the engine when idle, never mid-session.
- **Parallel long-dictation final pass (Android).** When
  streaming is unavailable, fallback segments transcribe
  concurrently (2 workers auto, 3 max) over shared model
  weights via the core's new parallel segment transcription,
  in bounded batches, merged deterministically in order,
  with progress/cancellation preserved. Live streaming stays
  a single realtime session on every platform.
- **Efficiency-first media budget + official benchmarks.**
  The real i7-11700 0.5.3 run was 1.91x faster in wall time
  but spent +54% total CPU-seconds. `scripts/benchmark-sweep.py`
  now ranks workers × engine-threads by speed-per-CPU-second;
  the VM sweep put 2×1 ahead of the old 2×2 default shape on
  both wall time and efficiency, so defaults are 6×1 / 3×1 /
  2×1 (16/8/4 threads) with 6×2 kept as explicit fast option.
  [benchmarks.md](benchmarks.md) publishes the full real-machine
  table with caveats — no cherry-picking.
- **VAD quiet-dialogue safety.** Speech threshold is now 70%
  of the pack `vad_off`, span padding 0.35 s → 0.6 s, with a
  quiet-onset fixture test, after the 0.5.3 opening cue moved
  ~13 s versus pre-VAD. Accuracy remains ungraded without
  reference subtitles; no improvement is claimed.
- **Benchmark script.** `scripts/benchmark-dictation.py`
  measures final-pass latency and peak RSS per thread
  budget, synthetic or `--file your.wav`. On a 4-core Linux
  VM with 60 s synthetic audio (decode-cost only): old
  hardcoded 4 threads 408 ms median final pass, auto (3)
  322 ms, identical transcripts. VM numbers, honestly
  labelled; run it on your own machine.

## Honest limits

- No physical-device measurement yet: Galaxy A52s and
  i7-11700 dictation latency before/after are still pending
  maintainer testing, and no on-phone speedup is claimed.
  The synthetic VM audio transcribes to zero words, so this
  proves decode cost and thread-count invariance, not WER.
- Desktop long dictation has no chunk final pass to
  parallelize (one streaming session); its gain is the
  thread budget. iOS keyboard extension still cannot access
  the microphone (Apple restriction); the budget applies to
  the containing app. No media pipeline on mobile.
- Dictation stays on CPU (see [gpu.md](gpu.md)). Android
  signed APK installs over signed 0.5.3 (versionCode 11,
  same certificate); a differently-signed pre-0.5.1 debug
  install still needs the one-time uninstall (backup first
  where available — see troubleshooting). Store submission
  is not part of this release; macOS remains ad-hoc signed,
  Windows relies on checksums, iOS is simulator-only.
