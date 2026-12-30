# Research: existing projects and TinyASR (2026-12-28)

> **Licence update (2026-12-30):** this report is dated 2026-12-28,
> when TinyASR was GPL-3.0-or-later. Upstream relicensed TinyASR
> code and models to Apache-2.0 on 2026-12-29, and AvaType's own
> code is Apache-2.0 from 0.5.1 (≤0.5.0 GPL). See licensing.md.
> The GPL statements below describe the situation at research time.

Status: source-level inspection of public READMEs, licences, repository
structure and workflow lists. No third-party code was executed or copied.

## Reference projects

| Project | Stack | Platforms | ASR | Licence | What it proves / limits |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobile + desktop + enterprise + CLI | macOS/Windows/Linux, mobile | Local Whisper (optional GPU) or cloud providers, AI cleanup, glossary sync | AGPL-3.0 | Full product surface exists, but scope (enterprise, sync, cloud) is far heavier than a lightweight offline tool. |
| Handy | Tauri (Rust + React), Nix packaging | Windows/macOS/Linux desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Closest desktop UX reference: hold/toggle hotkey, paste into any field, CLI remote-control flags (`--toggle-transcription`, `--cancel`) — the Wayland workaround pattern. No mobile, models are hundreds of MB. |
| OpenWhispr | Electron + React, Expo mobile | macOS/Windows/Linux, mobile | Local Whisper/Parakeet/CoreML + cloud BYOK, meetings, diarization, agents | MIT | Broadest feature set and release matrix (dmg/exe/AppImage/deb/rpm), but Electron footprint and cloud/agent scope contradict the lightweight goal. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux desktop | Local Whisper (148 MB–1.6 GB) or cloud BYOK, LLM rewrite, per-app profiles | MIT | Good patterns: model load-on-hotkey/unload after idle, clipboard fallback when Accessibility is denied, honest "where does my voice go" table. No mobile. |
| TinyASR (dkaraush) | Zero-dependency Rust library, C API, WASM | Mobile/desktop/browser (claimed) | INT4 Zipformer/Zapformer, 38 packs / 75 languages, streaming + second pass, punctuation, timestamps, Silero VAD, tinylid LID, tinypar paragraphs | GPL-3.0-or-later (code **and** models) | The differentiator: ~30–38 MiB per pack, ~40–46 MB RAM. Persian pack exists; an `en-fa` combined pack also exists. |

## TinyASR facts verified from official sources

- Rust crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`,
  features `std` (default) and `c-api`, **zero dependencies**.
  Native build: `cargo build --release --features c-api` →
  `libtinyasr.a`, headers `include/tinyasr.h`, `include/tinylid.h`.
- SIMD kernels: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. CPU-only.
- Models on Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 packs), `tinylid.bin.gz` (~4 MiB, 78 languages), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32 checkpoints under
  `checkpoints/float32/` must never be downloaded by end users.
- Persian: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (upstream
  benchmark, pack 34.2 MiB). English: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  These are upstream numbers, not our measurements.
- An `en-fa` pack exists, so the default Persian+English install can be a
  single ~35 MiB download instead of two packs.
- Licence: GPL-3.0-or-later for library and models; upstream explicitly asks
  distributors to release app source. Silero VAD is MIT; training data
  YODAS v3 is CC BY 3.0 (attribution required).

## What this project does differently

1. TinyASR-first instead of Whisper: one ~35 MiB pack covers fa+en, versus
   148 MB–1.6 GB Whisper downloads in the references.
2. No cloud, no account, no API key, no telemetry — at all, not as a mode.
3. Persian/English first-class: RTL UI, mixed fa/en dictation, fa dictionary.
4. Real Android IME (InputMethodService) and a compliant iOS design
   (keyboard extensions have no microphone access; recording happens in the
   containing app, text is inserted by the extension via App Group).
5. GPL-3.0-or-later for the whole product, matching TinyASR obligations
   instead of pretending a permissive licence.

## Open questions to validate by building (not assumed)

- Exact Rust API surface of `tinyasr` 0.1.0 (streaming session type, audio
  format: expected sample rate/channels, threading model, cancellation).
- Whether the crate is published on crates.io or must be a pinned git
  dependency; pin by commit either way.
- Model file loading: `.tzf.gz` streaming load vs decompressed `.tzf`.
- Behaviour on Linux ARM64, Windows ARM64, macOS Intel (SIMD fallbacks).
- iOS keyboard extension memory limits vs ~46 MB model RAM: the model
  likely cannot live in the extension; it must live in the containing app.

## Name

The original working name "VoxType" collides with at least three public
voice-typing projects (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
The project was renamed to **AvaType** (آواتایپ) on 2026-12-28.
