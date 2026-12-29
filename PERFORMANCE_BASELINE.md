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

## 0.3.0 media/MCP measurements (2026-12-29)

Environment: shared VM, 4 vCPU AMD EPYC 9D64, 8 GB RAM, Linux,
system FFmpeg 9.1, release profile (opt-level 3, thin LTO,
codegen-units 1, symbols stripped). Synthetic fa/en speech samples
(6.80 s en, 8.19 s fa), en-fa pack. Wall time includes model load.
These are this-machine numbers, not a promise for other hardware.

| Operation | Wall time | Notes |
|---|---|---|
| `transcribe en16.wav` | 1.07 s | RTF ≈ 0.16 incl. model load |
| `transcribe fa16.wav` | 1.28 s | RTF ≈ 0.16 incl. model load |
| `transcribe-media multi.mp4` (en track) | 1.62 s | inspect+extract+ASR+segment, system FFmpeg |
| `inspect multi.mp4` | 0.23 s | ffprobe metadata/streams |
| Peak child RSS (ASR runs) | ~89–96 MB | `getrusage` max child RSS |

### Artifact sizes (Linux x86_64 release)

| Artifact | Before strip | After strip (shipped profile) | Budget |
|---|---|---|---|
| CLI `avatype` | 5,013,176 B | 4,327,328 B | 8 MB |
| MCP `avatype-mcp` (optional) | 7,614,264 B | 6,360,832 B | 12 MB |
| Desktop frontend dist | — | 282,977 B | 512 KB |
| Desktop binary | — | 22,097,992 B | 32 MB |

0.2.2 CLI was 4,220,096 B; 0.3.0 CLI adds the media/subtitle/job
service layer and is 4,327,328 B stripped. MCP weight (tokio+rmcp)
lives only in its own optional binary. Models (36–46 MB/pack) are
separate on-demand downloads; FFmpeg is a system dependency; the
73-language docs (~3.4 MB) are repo-only. `scripts/check-sizes.py`
reports against these budgets in CI.
