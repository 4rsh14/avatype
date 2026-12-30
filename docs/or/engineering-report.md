# ଇଞ୍ଜିନିୟରିଂ ରିପୋର୍ଟ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (unreleased) ର ସଚ୍ଚୋଟ ଅବସ୍ଥା। Evidence labels: compiled / unit / integration / emulator / physical।

## କାର୍ଯ୍ୟକାରୀ ହୋଇଛି

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text ଏବଂ TinyASR ର licences ସହିତ **Research** (`docs/en/research.md`)। Name VoxType (≥3 projects ସହ collided) ରୁ AvaType କୁ changed।
- **Rust core** (`avatype-core`): pinned model manifest, resumable SHA-256-verified atomic model downloads (+ manual offline install, proxy/NO_PROXY handling), audio pipeline helpers, fa/en text normalization, recognition biasing ସହ custom dictionary, local settings/history, `AsrEngine` trait + streaming sessions ଏବଂ language detection ସହ TinyASR implementation।
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`। 4.1 MB binary।
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): mic capture (cpal), live partials ସହ streaming dictation, auto language ID, clipboard fallback ସହ insertion, tray, Alt+Space global shortcut, Wayland ପାଇଁ `--toggle`/`--cancel` single-instance remote, history।
- **Android** (Kotlin): model download ଏବଂ dictation ସହ app, ଯେକୌଣସି field ରେ text commit କରୁଥିବା real IME voice keyboard, JNI FFI over।
- **iOS** (SwiftUI + UIKit extension): containing app record ଏବଂ transcribe କରେ; keyboard extension App Group ମାଧ୍ୟମରେ insert କରେ (extensions ର microphone access ନାହିଁ — documented, not bypassed)।
- **FFI** (`avatype-ffi`): core over C ABI + JNI bindings।
- **CI/CD:** CI (Linux/Windows/macOS ରେ fmt/clippy/tests, frontend build, manifest validation), desktop bundles (AppImage/DEB/RPM, MSI/NSIS, DMG), mobile (cargo-ndk ମାଧ୍ୟମରେ APK/AAB, iOS simulator), SHA256SUMS ସହ tagged releases, code-quality ଏବଂ security workflows, dependabot, issue/PR templates।
- **Docs:** bilingual README, research, architecture, validation, platforms, privacy, troubleshooting; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE।

## ପ୍ରକୃତରେ ପରୀକ୍ଷା ହୋଇଛି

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

## ମାପ ହୋଇଥିବା କାର୍ଯ୍ୟଦକ୍ଷତା (ଏହି machine: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: file pass 318 ms (RTF 0.039); CLI end-to-end 0.78–1.17 s wall including process start + model load; max RSS 96 MB।
- en 6.80 s: file pass 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB।
- Streaming burst RTF 0.30–0.39 with 20–23 partials per clip।
- LID ~105–114 ms, p ≈ 0.95 both languages।
- Model pack download 36.6 MB; installed 41 MB; load 0.3–0.9 s।
- `benchmarks/run.sh` ସହ Repeat କରନ୍ତୁ।

Caveat: synthetic clean TTS speech। Real-microphone accuracy, noisy environments, long recordings ଏବଂ phone thermals unmeasured।

## ଏପର୍ଯ୍ୟନ୍ତ ଯାଞ୍ଚ ହୋଇନାହିଁ / ଅସମ୍ପୂର୍ଣ୍ଣ

- **GitHub push:** repository `4rsh14/avatype` exists but the Muse GitHub connector currently has read-only access (403 on write); nothing is pushed yet, so CI has never run। First push Windows/macOS/Android/iOS ପାଇଁ real compile gate ହେବ।
- **Android:** locally compiled ନୁହେଁ (dev environment ରେ SDK/NDK ନାହିଁ); Kotlin + Gradle + JNI documented APIs against written। Emulator ଏବଂ physical (Galaxy A52s) testing pending।
- **iOS:** locally compiled ନୁହେଁ (Xcode ନାହିଁ); unsigned simulator build CI ରେ ଅଛି। Signed IPA ପାଇଁ signing secrets required।
- **Desktop real use:** microphone capture, global shortcut ଏବଂ text insertion Arch/Wayland, Windows ଏବଂ macOS ରେ physical testing need। Overlay window ଏବଂ per-app settings yet built ନୁହେଁ; settings UI minimal (language + history)।
- **Model download over real HTTPS** dev sandbox ରୁ exercised ହୋଇନଥିଲା (egress proxy HTTP client reject କରେ); same code path local-server resume tests ଏବଂ seeded-file installs ଦ୍ୱାରା covered।
- **HF revision pinning:** manifest checksums ଏବଂ `main` revision pins କରେ; first release before commit SHA କୁ pin କରନ୍ତୁ।
- Branding generated placeholder icon; yet screenshots ନାହିଁ।
- Store publication (Play/App Store) ନାହିଁ — by design, explicit authorization ଏବଂ credentials need।

## ଲାଇସେନ୍ସ ଦାୟିତ୍ୱ

- Whole product GPL-3.0-or-later (TinyASR code + models require it)।
- Vendored TinyASR source packaging fields except unmodified; `crates/tinyasr/VENDORED.md` pinned commit records କରେ। Crates.io `tinyasr` 0.1.0 API v9, hence vendoring API v10।
- NOTICE Silero VAD (MIT) ଏବଂ YODAS v3 (CC BY 3.0) attribution carries କରେ। Dependency licences security workflow ରେ checked; `cargo license` output per release reviewed ହେବା ଉଚିତ୍।

_ଏହି ଅନୁବାଦ ପ୍ରାରମ୍ଭିକ/ଯନ୍ତ୍ର-ଅନୁବାଦ; ଏହାକୁ ଉନ୍ନତ କରିବା ପାଇଁ ଅବଦାନ ସ୍ୱାଗତ।_

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
