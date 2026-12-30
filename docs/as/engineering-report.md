# অভিযান্ত্ৰিক প্ৰতিবেদন — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (unreleased) ৰ সত অৱস্থা। Evidence labels: compiled / unit / integration / emulator / physical।

## ৰূপায়িত

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text আৰু TinyASR ৰ licences ৰ সৈতে **Research** (`docs/en/research.md`)। Name VoxType (≥3 projects ৰ সৈতে collided) ৰ পৰা AvaType লৈ changed।
- **Rust core** (`avatype-core`): pinned model manifest, resumable SHA-256-verified atomic model downloads (+ manual offline install, proxy/NO_PROXY handling), audio pipeline helpers, fa/en text normalization, recognition biasing ৰ সৈতে custom dictionary, local settings/history, `AsrEngine` trait + streaming sessions আৰু language detection ৰ সৈতে TinyASR implementation।
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`। 4.1 MB binary।
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): mic capture (cpal), live partials ৰ সৈতে streaming dictation, auto language ID, clipboard fallback ৰ সৈতে insertion, tray, Alt+Space global shortcut, Wayland ৰ বাবে `--toggle`/`--cancel` single-instance remote, history।
- **Android** (Kotlin): model download আৰু dictation ৰ সৈতে app, যিকোনো field ত text commit কৰা real IME voice keyboard, JNI FFI over।
- **iOS** (SwiftUI + UIKit extension): containing app এ record আৰু transcribe কৰে; keyboard extension এ App Group ৰ জৰিয়তে insert কৰে (extensions ৰ microphone access নাই — documented, not bypassed)।
- **FFI** (`avatype-ffi`): core over C ABI + JNI bindings।
- **CI/CD:** CI (Linux/Windows/macOS ত fmt/clippy/tests, frontend build, manifest validation), desktop bundles (AppImage/DEB/RPM, MSI/NSIS, DMG), mobile (cargo-ndk ৰ জৰিয়তে APK/AAB, iOS simulator), SHA256SUMS ৰ সৈতে tagged releases, code-quality আৰু security workflows, dependabot, issue/PR templates।
- **Docs:** bilingual README, research, architecture, validation, platforms, privacy, troubleshooting; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE।

## প্ৰকৃততে পৰীক্ষিত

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

## জোখা কাৰ্যদক্ষতা (এই machine: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: file pass 318 ms (RTF 0.039); CLI end-to-end 0.78–1.17 s wall including process start + model load; max RSS 96 MB।
- en 6.80 s: file pass 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB।
- Streaming burst RTF 0.30–0.39 with 20–23 partials per clip।
- LID ~105–114 ms, p ≈ 0.95 both languages।
- Model pack download 36.6 MB; installed 41 MB; load 0.3–0.9 s।
- `benchmarks/run.sh` ৰ সৈতে Repeat কৰক।

Caveat: synthetic clean TTS speech। Real-microphone accuracy, noisy environments, long recordings আৰু phone thermals unmeasured।

## এতিয়াও পৰীক্ষিত নহয় / অসম্পূৰ্ণ

- **GitHub push:** repository `4rsh14/avatype` exists but the Muse GitHub connector currently has read-only access (403 on write); nothing is pushed yet, so CI has never run। First push Windows/macOS/Android/iOS ৰ বাবে real compile gate হ'ব।
- **Android:** locally compiled নহয় (dev environment ত SDK/NDK নাই); Kotlin + Gradle + JNI documented APIs against written। Emulator আৰু physical (Galaxy A52s) testing pending।
- **iOS:** locally compiled নহয় (Xcode নাই); unsigned simulator build CI ত আছে। Signed IPA ৰ বাবে signing secrets required।
- **Desktop real use:** microphone capture, global shortcut আৰু text insertion Arch/Wayland, Windows আৰু macOS ত physical testing need। Overlay window আৰু per-app settings yet built নহয়; settings UI minimal (language + history)।
- **Model download over real HTTPS** dev sandbox ৰ পৰা exercised হোৱা নাছিল (egress proxy এ HTTP client reject কৰে); same code path local-server resume tests আৰু seeded-file installs ৰ দ্বাৰা covered।
- **HF revision pinning:** manifest এ checksums আৰু `main` revision pins কৰে; first release before commit SHA লৈ pin কৰক।
- Branding generated placeholder icon; yet screenshots নাই।
- Store publication (Play/App Store) নাই — by design, explicit authorization আৰু credentials need।

## অনুজ্ঞাপত্ৰৰ দায়িত্ব

- Whole product GPL-3.0-or-later (TinyASR code + models require it)।
- Vendored TinyASR source packaging fields except unmodified; `crates/tinyasr/VENDORED.md` এ pinned commit records কৰে। Crates.io `tinyasr` 0.1.0 API v9, hence vendoring API v10।
- NOTICE এ Silero VAD (MIT) আৰু YODAS v3 (CC BY 3.0) attribution carries কৰে। Dependency licences security workflow ত checked; `cargo license` output per release reviewed হ'ব লাগে।

_এই অনুবাদটো প্ৰাৰম্ভিক/যন্ত্ৰ-অনুবাদ; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_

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
