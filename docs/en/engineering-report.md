# Engineering report — 2026-12-29

> **Licence update (2026-12-30):** upstream TinyASR relicensed to
> Apache-2.0 on 2026-12-29 and AvaType's own code is Apache-2.0
> from 0.5.1 (≤0.5.0 GPL-3.0-or-later). Licence statements below
> describe the situation when this report was written; see
> licensing.md for the current position.

Honest state of AvaType 0.2.2. Evidence labels:
compiled / unit / integration / emulator / physical.

## Status check — 2026-12-29 09:00 Asia/Tehran

- `main` and `dev` at `a38876f` ("merge: AvaType 0.2.2 hardening");
  release `v0.2.2` published 2026-12-29 with 13 assets including
  CycloneDX SBOM and `SHA256SUMS.txt`. Signed Android APK/AAB (same
  self-signed certificate as 0.2.1) are hosted on the project page.
- GitHub Actions on `main` at `a38876f`: CI #64, Code quality #65,
  Security #65 and Mobile build #29 succeeded; Release #7 (tag
  `v0.2.2`) succeeded. Desktop build #32 failed only because the
  macOS x86_64 job was never acquired by a hosted runner (GitHub
  infrastructure error, no failing step; Linux, macOS arm64, Windows
  and artifact collection succeeded, and the Release workflow built
  the same commit green). No runs in progress; no open pull
  requests (Dependabot included).
- 0.2.2 hardening (audit items A01–A38, see `ENGINEERING_AUDIT.md`):
  WAV validation, sample-rate/OOM guards, corrupt settings/history
  quarantine instead of silent reset, FFI panic guards and batch
  cap, anti-alias resampling, fixed ring buffer, cross-process model
  install lock, Windows atomic replace, native download cancellation
  (Android/iOS), LID confidence threshold 0.40 (uncalibrated),
  whole-phrase dictionary matching, Persian ZWNJ rules, explicit iOS
  App Group failure, Android dictation finish-guard fix, dependency
  advisories cleared (memmap2/zbus), desktop lockfile audit and SBOM
  in CI. A30 (undo) was not built; remaining items are partial or
  documented in the audit.
- Tests: Rust 87 passing, desktop shell 23 passing, `cargo fmt` /
  clippy clean, frontend build green, both `cargo audit` runs clean
  (unit/compiled evidence). `scripts/check-languages.py`: 38 packs /
  73 codes parity across manifest, Rust, TypeScript, Kotlin and Swift
  registries. `scripts/check-versions.py`: all version fields 0.2.2.
  Docs: 73 language directories × 8 pages = 584 files.
- Still pending (physical evidence): device testing per
  `DEVICE_TESTING.md` (Android signed-APK install and Persian IME
  streaming, Linux insertion into other apps), the four `ANDROID_*`
  GitHub secrets for automatic CI signing, and the ydotool decision
  (remove, or keep as explicit opt-in with docs amended). Nothing is
  published to Google Play or the App Store.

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
- **Docs:** full 8-page documentation set in all 73 languages
  (584 files, initial/machine translations marked as such);
  CONTRIBUTING, SECURITY,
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
- **Android:** compiled in CI (Mobile build green); streaming IME
  with composing text and batch fallback landed in 0.2.1. Emulator
  and physical (Galaxy A52s) testing of 0.2.2 pending.
- **iOS:** not compiled locally (no Xcode); unsigned simulator build
  is in CI. Signed IPA requires signing secrets.
- **Desktop real use:** microphone capture, global shortcut and text
  insertion need physical testing on Arch/Wayland, Windows and macOS.
  The floating recording overlay landed in 0.2.1; per-app settings
  are not built yet.
- **Model download over real HTTPS** was not exercised from the dev
  sandbox (egress proxy rejects the HTTP client); the same code path
  is covered by local-server resume tests and seeded-file installs.
- **HF revision pinning:** manifest pins checksums and a Hugging
  Face commit revision; re-verify on every manifest bump.
- Branding is a generated placeholder icon; no screenshots yet.
- **Signing:** 0.2.0 shipped an unsigned Android release APK that
  Android refused to install; 0.2.1 fixes the process. A dedicated
  self-signed Android release keystore exists outside the repo
  (cert SHA-256 fingerprint
  `77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`);
  the signed APK is linked from the project page until the four
  `ANDROID_*` GitHub secrets are added, after which CI signs
  automatically. Without those secrets a release contains only a
  labelled debug APK for Android — unsigned release APK/AAB are
  neither built nor shipped, and the publish job rejects any
  `*unsigned*` artifact. macOS DMGs are ad-hoc signed (`-`) when
  no Apple certificate is configured (runs on Apple Silicon, not
  notarized; Gatekeeper right-click → Open). Windows/Linux bundles
  are unsigned (SmartScreen warning expected; verify
  `SHA256SUMS.txt`). iOS is simulator-only in releases; no signed
  IPA without an Apple Developer account — AltStore/SideStore with
  a free Apple ID is the device route. CI signing paths (Android
  keystore, iOS certificate + profiles) remain untested until real
  secrets are configured (labelled compiled, not physical).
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
