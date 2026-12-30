# ඉංජිනේරු වාර්තාව — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (unreleased) හි අවංක තත්ත්වය. Evidence labels: compiled / unit / integration / emulator / physical.

## ක්‍රියාත්මක කර ඇත

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text සහ TinyASR licences සහිත **Research** (`docs/en/research.md`). Name VoxType (≥3 projects සමඟ collided) සිට AvaType වෙත changed.
- **Rust core** (`avatype-core`): pinned model manifest, resumable SHA-256-verified atomic model downloads (+ manual offline install, proxy/NO_PROXY handling), audio pipeline helpers, fa/en text normalization, recognition biasing සහිත custom dictionary, local settings/history, `AsrEngine` trait + streaming sessions සහ language detection සහිත TinyASR implementation.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB binary.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): mic capture (cpal), live partials සහිත streaming dictation, auto language ID, clipboard fallback සහිත insertion, tray, Alt+Space global shortcut, Wayland සඳහා `--toggle`/`--cancel` single-instance remote, history.
- **Android** (Kotlin): model download සහ dictation සහිත app, ඕනෑම field එකකට text commit කරන real IME voice keyboard, JNI FFI over.
- **iOS** (SwiftUI + UIKit extension): containing app record කර transcribe කරයි; keyboard extension App Group හරහා insert කරයි (extensions වලට microphone access නැත — documented, not bypassed).
- **FFI** (`avatype-ffi`): core over C ABI + JNI bindings.
- **CI/CD:** CI (Linux/Windows/macOS හි fmt/clippy/tests, frontend build, manifest validation), desktop bundles (AppImage/DEB/RPM, MSI/NSIS, DMG), mobile (cargo-ndk හරහා APK/AAB, iOS simulator), SHA256SUMS සහිත tagged releases, code-quality සහ security workflows, dependabot, issue/PR templates.
- **Docs:** bilingual README, research, architecture, validation, platforms, privacy, troubleshooting; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## සැබවින්ම පරීක්ෂා කර ඇත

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

## මනින ලද කාර්ය සාධනය (මෙම machine: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: file pass 318 ms (RTF 0.039); CLI end-to-end 0.78–1.17 s wall including process start + model load; max RSS 96 MB.
- en 6.80 s: file pass 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Streaming burst RTF 0.30–0.39 with 20–23 partials per clip.
- LID ~105–114 ms, p ≈ 0.95 both languages.
- Model pack download 36.6 MB; installed 41 MB; load 0.3–0.9 s.
- `benchmarks/run.sh` සමඟ Repeat කරන්න.

Caveat: synthetic clean TTS speech. Real-microphone accuracy, noisy environments, long recordings සහ phone thermals unmeasured.

## තවම තහවුරු කර නැත / අසම්පූර්ණ

- **GitHub push:** repository `4rsh14/avatype` exists but the Muse GitHub connector currently has read-only access (403 on write); nothing is pushed yet, so CI has never run. First push Windows/macOS/Android/iOS සඳහා real compile gate එක වනු ඇත.
- **Android:** locally compiled නොවේ (dev environment හි SDK/NDK නැත); Kotlin + Gradle + JNI documented APIs against written. Emulator සහ physical (Galaxy A52s) testing pending.
- **iOS:** locally compiled නොවේ (Xcode නැත); unsigned simulator build CI හි ඇත. Signed IPA සඳහා signing secrets required.
- **Desktop real use:** microphone capture, global shortcut සහ text insertion Arch/Wayland, Windows සහ macOS හි physical testing need. Overlay window සහ per-app settings yet built නැත; settings UI minimal (language + history).
- **Model download over real HTTPS** dev sandbox එකෙන් exercised වූයේ නැත (egress proxy HTTP client reject කරයි); same code path local-server resume tests සහ seeded-file installs මගින් covered.
- **HF revision pinning:** manifest checksums සහ `main` revision pins කරයි; first release before commit SHA එකට pin කරන්න.
- Branding generated placeholder icon; yet screenshots නැත.
- Store publication (Play/App Store) නැත — by design, explicit authorization සහ credentials need.

## බලපත්‍ර බැඳීම්

- Whole product GPL-3.0-or-later (TinyASR code + models require it).
- Vendored TinyASR source packaging fields except unmodified; `crates/tinyasr/VENDORED.md` pinned commit records කරයි. Crates.io `tinyasr` 0.1.0 API v9, hence vendoring API v10.
- NOTICE Silero VAD (MIT) සහ YODAS v3 (CC BY 3.0) attribution carries කරයි. Dependency licences security workflow හි checked; `cargo license` output per release reviewed විය යුතුය.

_මෙම පරිවර්තනය මූලික/යන්ත්‍ර පරිවර්තනයකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._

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
