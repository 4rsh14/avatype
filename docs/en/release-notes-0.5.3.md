# AvaType 0.5.3 release notes

Status: in development, not yet published. v0.5.2 remains the
current published release until 0.5.3 is tagged and released.

## Why this release

A real benchmark on an i7-11700 (8 cores / 16 threads, GTX
1050 Ti) subtitled a 2h6m video in 44.78 s (~169x realtime) —
but AvaType averaged only ~2.67 cores and peaked at 680.7 MB
RSS. The machine was not the bottleneck; the media pipeline
was: 55-second chunks transcribed sequentially, engine threads
hardcoded to 4, no silence skipping, and the whole audio held
in memory as f32 (~484 MB for that file). 0.5.3 fixes all
four, and investigates GPU offload honestly.

## What is new in 0.5.3

- **Parallel chunk transcription.** Speech segments run
  concurrently on separate sessions sharing the model weights
  (no per-worker weight copies), with a smart thread budget:
  about 3/4 of cores by default, capped, split into workers x
  engine threads, never pinning all cores (thermal-friendly on
  laptops/phones). Override with `workers` / `engine_threads`
  request fields, `--workers/--engine-threads` CLI flags, or
  MCP arguments. Word order, timestamps, cancellation and
  progress reporting are preserved; job results report the
  budget and segment statistics.
- **VAD silence skipping.** The pack's Silero VAD segments
  speech with a conservative threshold, padding and merge gap;
  only speech spans are transcribed and timestamps are mapped
  back exactly. Quiet speech is protected by the conservative
  settings, VAD failure falls back to fixed segments, and
  `--no-vad` disables skipping entirely. Language detection
  now runs on the first speech segment, not the first 55 s.
- **Streaming decode, bounded memory.** Media is decoded to
  16 kHz mono in chunks (FFmpeg pipe, or a streaming WAV
  reader without FFmpeg) instead of one whole-file f32 buffer,
  so peak memory no longer grows with duration. Measured on a
  60-minute synthetic file on a 4-core VM: peak RSS
  554 MB -> 90 MB, wall time 42.7 s -> 17.6 s. Synthetic audio
  overstates VAD savings; reproduce on your own file with
  `scripts/benchmark-media.py`.
- **GPU: investigated, detected, not faked.** A feasibility
  study ([gpu.md](gpu.md)) covers TinyASR's quantized kernels,
  which ops dominate, and why a GPU only pays for batched
  media work while dictation stays on CPU permanently. The
  agent now detects GPUs (`avatype-agent gpu`, `gpu bench`,
  MCP `gpu_status`; 32 tools total) behind a feature flag, so
  core/mobile/APK carry none of it (+42,656 B in the agent
  binary). No GPU kernel ships in 0.5.3, so backend selection
  always resolves to CPU with an explicit reason code — we do
  not claim GPU speedups we have not measured on real
  hardware. `scripts/bench-gpu.py` reports detection and
  backend choice on your machine; the recommended future path
  is a Vulkan/WGSL quantized-linear kernel for batched media,
  gated on on-hardware equivalence tests.

- **Android backup & migration.** Settings → Backup &
  migration exports settings, personal dictionary, theme and
  the installed-model list to one validated JSON file (share
  sheet included) and imports it back. This is the safe path
  for "App not installed as package conflicts with an
  existing package": that error means the installed copy was
  signed with a different certificate (usually a pre-0.5.1
  debug build), which Android will never update in place.
  Export the backup, uninstall once, install the signed APK,
  import, re-download the listed packs — after that, signed
  updates install in place. History/clipboard and model files
  are not in the backup.

## Honest limits

- No real-speech accuracy fixture was available on the build
  VM: synthetic audio transcribes to zero words in both old and
  new paths, so accuracy equivalence is proven at the
  plumbing level (ordering/offset/dedup/determinism tests),
  not word-level WER. Boundary words at forced 55 s segment
  splits may differ from the old arbitrary cuts.
- GPU execution does not exist yet; a GTX 1050 Ti-class card
  would likely gain modestly at best over a modern CPU for
  this model (estimate in gpu.md, not a measurement).
- No physical-device test of 0.5.3 yet. Android signed APK
  installs over signed 0.5.2 (versionCode 10, same
  certificate). Store submission is not part of this release;
  macOS remains ad-hoc signed, Windows relies on checksums,
  iOS is simulator-only.
