# AvaType Performance Baseline — 0.2.2 (2026-12-29)

Only measured numbers are reported, with method. Anything not
measured here is listed as not measured — no estimates dressed as
data.

## Measured this round (maintainer build machine, Linux x86_64)

| Item | Result | Method |
|---|---|---|
| Rust workspace tests | 87 pass, ~0.6 s test time | `cargo test --workspace --release` |
| Desktop shell tests | 23 pass | `cargo test --release` in `apps/desktop/src-tauri` |
| Frontend production build | passes, main bundle 16.05 kB (5.50 kB gzip) | `npm run build` (tsc + vite) |
| SBOM generation | 730 components | `scripts/generate-sbom.py` on committed lockfiles |
| Benchmark harness self-test | 12/12 | `benchmarks/run_benchmark.py --self-test` |
| Resampler anti-alias | 12 kHz tone @48k→16k attenuated below 0.2 RMS (was ~0.71 aliased); 1 kHz tone passes >0.6 RMS | unit test `downsampling_attenuates_above_nyquist` |

## Previously measured (2026-12-28 validation, docs/en/tinyasr-validation.md)

- en-fa pack 30.1 MB gz (~36.6 MB with VAD/LID/paragraphing).
- File-pass RTF 0.04–0.06, RSS ~80–95 MB, Linux x86_64, synthetic
  Piper fa/en speech word-perfect, language ID p≈0.95.
- Desktop Linux release binary ~21 MB.
- These are synthetic-speech numbers, **not** real-microphone
  accuracy. No WER/CER claim is made for any of the 73 languages.

## Not measured (explicit gaps)

- Real-microphone WER/CER per language (needs licensed datasets —
  harness ready in `benchmarks/`, see its README for FLEURS/
  Common Voice plug-in and normalization choices).
- Streaming first-partial latency, end-to-end dictation latency.
- Android/iOS CPU, memory, battery on physical devices.
- LID confidence calibration (0.40 threshold is uncalibrated).
- Resampler CPU cost change (windowed-sinc vs linear): bounded
  (~36 taps/output sample at 48k→16k) but not benchmarked;
  desktop capture chunks are small. Measure before optimizing.
- Cold start / model load time per platform.

## How to reproduce

- `benchmarks/run.sh` — legacy synthetic-sample timing (needs
  local `.work/samples`, model installed).
- `benchmarks/run_benchmark.py` — manifest-driven WER/CER/RTF
  harness; `--self-test` needs no model or audio.
