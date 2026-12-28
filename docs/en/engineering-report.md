# Engineering report — 2026-12-28

Honest state of AvaType 0.2.0. Evidence labels:
compiled / unit / integration / emulator / physical.

## Implemented

- **Research** of Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  and TinyASR with licences (`docs/en/research.md`). Name changed from
  VoxType (collided with ≥3 projects) to AvaType.
- **Rust core** (`avatype-core`): pinned model manifest, resumable
  SHA-256-verified atomic model downloads (+ manual offline install,
  proxy/NO_PROXY handling), audio pipeline helpers, fa/en text
  normalization, custom dictionary with recognition biasing, local
  settings/history, `AsrEngine` trait + TinyASR implementation with
  streaming sessions and language detection.
- **CLI** (`avatype`): `download-model`, `languages`, `transcribe`
  (any of 73 codes / auto), `doctor`. 4.1 MB binary.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): mic capture (cpal),
  streaming dictation with live partials, auto language ID, insertion
  with clipboard fallback, tray, Alt+Space global shortcut,
  `--toggle`/`--cancel` single-instance remote for Wayland, history.
- **Android** (Kotlin): app with model download and dictation, real
  IME voice keyboard committing text into any field, over JNI FFI.
- **iOS** (SwiftUI + UIKit extension): containing app records and
  transcribes; keyboard extension inserts via App Group (extensions
  have no microphone access — documented, not bypassed).
- **FFI** (`avatype-ffi`): C ABI + JNI bindings over the core.
- **CI/CD:** CI (fmt/clippy/tests on Linux/Windows/macOS, frontend
  build, manifest validation), desktop bundles (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobile (APK/AAB via cargo-ndk, iOS simulator),
  tagged releases with SHA256SUMS, code-quality and security
  workflows, dependabot, issue/PR templates.
- **Docs:** bilingual README, research, architecture, validation,
  platforms, privacy, troubleshooting; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Actually tested

| Test | Evidence |
|---|---|
| TinyASR fa/en transcription, LID, streaming, timestamps | integration, Linux x86_64, synthetic Piper speech, word-perfect |
| Model manifest checksums vs real downloads | integration |
| Download resume (Range), short-read retry, checksum rejection, atomic install | unit (local HTTP server) |
| Audio mono/resample/ring buffer/silence, text dictionary/spacing/RTL, storage roundtrip | unit (8 core tests) |
| TinyASR upstream test suite | unit (32 tests) |
| CLI end-to-end: install → doctor → transcribe fa/en auto | integration, Linux |
| Desktop frontend build (tsc + vite) | compiled |
| Desktop Rust shell `cargo check` + release binary (21 MB) | compiled, Linux |
| FFI crate with JNI feature | compiled, Linux |
| Workflow YAML validity | parsed |

## Measured performance (this machine: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: file pass 318 ms (RTF 0.039); CLI end-to-end 0.78–1.17 s
  wall including process start + model load; max RSS 96 MB.
- en 6.80 s: file pass 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Streaming burst RTF 0.30–0.39 with 20–23 partials per clip.
- LID ~105–114 ms, p ≈ 0.95 both languages.
- Model pack download 36.6 MB; installed 41 MB; load 0.3–0.9 s.
- Repeat with `benchmarks/run.sh`.

Caveat: synthetic clean TTS speech. Real-microphone accuracy, noisy
environments, long recordings and phone thermals are unmeasured.

## Not yet verified / incomplete

- **CI evidence:** workflows are the compile gate for
  Windows/macOS/Android/iOS; a green run on the release commit is
  required before tagging (labelled compiled, not physical).
- **Android:** not compiled locally (no SDK/NDK in dev environment);
  Kotlin + Gradle + JNI are written against documented APIs. Emulator
  and physical (Galaxy A52s) testing pending.
- **iOS:** not compiled locally (no Xcode); unsigned simulator build
  is in CI. Signed IPA requires signing secrets.
- **Desktop real use:** microphone capture, global shortcut and text
  insertion need physical testing on Arch/Wayland, Windows and macOS.
  Overlay window and per-app settings are not built yet; settings UI
  is minimal (language + history).
- **Model download over real HTTPS** was not exercised from the dev
  sandbox (egress proxy rejects the HTTP client); the same code path
  is covered by local-server resume tests and seeded-file installs.
- **HF revision pinning:** manifest pins checksums and a Hugging
  Face commit revision; re-verify on every manifest bump.
- Branding is a generated placeholder icon; no screenshots yet.
- **Signing:** without signing secrets, Android release artifacts
  are unsigned (plus a debug APK), iOS is simulator-only, and
  desktop bundles are unsigned/unnotarized. Signed Android
  (keystore secrets) and signed iOS IPA (certificate + app/keyboard
  profiles + team ID) paths exist in the release workflow but are
  untested until real secrets are configured.
- **Language quality:** 73 codes / 38 packs are registered and
  parity-checked in CI, but measured recognition evidence covers
  fa/en synthetic speech only; equal quality is not claimed.
- No store publication (Play/App Store) — by design, needs explicit
  authorization and credentials.

## Licensing obligations

- Whole product GPL-3.0-or-later (TinyASR code + models require it).
- Vendored TinyASR source is unmodified except packaging fields;
  `crates/tinyasr/VENDORED.md` records the pinned commit. Crates.io
  `tinyasr` 0.1.0 is API v9, hence vendoring API v10.
- NOTICE carries Silero VAD (MIT) and YODAS v3 (CC BY 3.0)
  attribution. Dependency licences are checked in the security
  workflow; `cargo license` output should be reviewed per release.
