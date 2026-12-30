# ಎಂಜಿನಿಯರಿಂಗ್ ವರದಿ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 ನ ಪ್ರಾಮಾಣಿಕ ಸ್ಥಿತಿ (ಬಿಡುಗಡೆಯಾಗಿಲ್ಲ). ಸಾಕ್ಷ್ಯ
ಲೇಬಲ್‌ಗಳು: compiled / unit / integration / emulator / physical.

## ಅನುಷ್ಠಾನಗೊಳಿಸಲಾಗಿದೆ

- ಪರವಾನಗಿಗಳೊಂದಿಗೆ Voquill, Handy, OpenWhispr,
  JDrechsler/speech-to-text ಮತ್ತು TinyASR ನ **ಸಂಶೋಧನೆ**
  ([research.md](research.md)). ಹೆಸರನ್ನು VoxType (≥3 ಯೋಜನೆಗಳೊಂದಿಗೆ
  ಘರ್ಷಿಸಿತು) ನಿಂದ AvaType ಗೆ ಬದಲಾಯಿಸಲಾಗಿದೆ.
- **Rust ಕೋರ್** (`avatype-core`): ಪಿನ್ ಮಾಡಿದ ಮಾದರಿ ಮ್ಯಾನಿಫೆಸ್ಟ್,
  ಪುನರಾರಂಭಿಸಬಹುದಾದ SHA-256-ಪರಿಶೀಲಿತ ಪರಮಾಣು ಮಾದರಿ ಡೌನ್‌ಲೋಡ್‌ಗಳು
  (+ ಹಸ್ತಚಾಲಿತ ಆಫ್‌ಲೈನ್ ಸ್ಥಾಪನೆ, proxy/NO_PROXY ನಿರ್ವಹಣೆ), ಆಡಿಯೋ
  ಪೈಪ್‌ಲೈನ್ ಸಹಾಯಕಗಳು, fa/en ಪಠ್ಯ ಸಾಮಾನ್ಯೀಕರಣ, ಗುರುತಿಸುವಿಕೆ
  ಪಕ್ಷಪಾತದೊಂದಿಗೆ ಕಸ್ಟಮ್ ನಿಘಂಟು, ಸ್ಥಳೀಯ ಸೆಟ್ಟಿಂಗ್‌ಗಳು/ಇತಿಹಾಸ,
  ಸ್ಟ್ರೀಮಿಂಗ್ ಸೆಷನ್‌ಗಳು ಮತ್ತು ಭಾಷಾ ಪತ್ತೆಯೊಂದಿಗೆ `AsrEngine` ಟ್ರೇಟ್
  + TinyASR ಅನುಷ್ಠಾನ.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB ಬೈನರಿ.
- **ಡೆಸ್ಕ್‌ಟಾಪ್** (Tauri 2 + React/TS, fa RTL + en): ಮೈಕ್ ಸೆರೆಹಿಡಿಯುವಿಕೆ
  (cpal), ಲೈವ್ ಭಾಗಶಃಗಳೊಂದಿಗೆ ಸ್ಟ್ರೀಮಿಂಗ್ ಡಿಕ್ಟೇಶನ್, auto ಭಾಷಾ ID,
  ಕ್ಲಿಪ್‌ಬೋರ್ಡ್ ಫಾಲ್‌ಬ್ಯಾಕ್‌ನೊಂದಿಗೆ ಸೇರಿಸುವಿಕೆ, ಟ್ರೇ, Alt+Space ಜಾಗತಿಕ
  ಶಾರ್ಟ್‌ಕಟ್, Wayland ಗಾಗಿ `--toggle`/`--cancel` ಏಕ-ಉದಾಹರಣೆ
  ರಿಮೋಟ್, ಇತಿಹಾಸ.
- **Android** (Kotlin): ಮಾದರಿ ಡೌನ್‌ಲೋಡ್ ಮತ್ತು ಡಿಕ್ಟೇಶನ್‌ನೊಂದಿಗೆ
  ಅಪ್ಲಿಕೇಶನ್, ಯಾವುದೇ ಫೀಲ್ಡ್‌ಗೆ ಪಠ್ಯವನ್ನು ಕಮಿಟ್ ಮಾಡುವ ನಿಜವಾದ IME
  ಧ್ವನಿ ಕೀಬೋರ್ಡ್, JNI FFI ಮೂಲಕ.
- **iOS** (SwiftUI + UIKit ವಿಸ್ತರಣೆ): ಒಳಗೊಂಡ ಅಪ್ಲಿಕೇಶನ್ ರೆಕಾರ್ಡ್
  ಮಾಡುತ್ತದೆ ಮತ್ತು ಪ್ರತಿಲೇಖಿಸುತ್ತದೆ; ಕೀಬೋರ್ಡ್ ವಿಸ್ತರಣೆ App Group
  ಮೂಲಕ ಸೇರಿಸುತ್ತದೆ (ವಿಸ್ತರಣೆಗಳಿಗೆ ಮೈಕ್ರೋಫೋನ್ ಪ್ರವೇಶವಿಲ್ಲ —
  ದಾಖಲಿಸಲಾಗಿದೆ, ಬೈಪಾಸ್ ಮಾಡಲಾಗಿಲ್ಲ).
- **FFI** (`avatype-ffi`): ಕೋರ್ ಮೇಲಿನ C ABI + JNI ಬೈಂಡಿಂಗ್‌ಗಳು.
- **CI/CD:** CI (Linux/Windows/macOS ಮೇಲೆ fmt/clippy/ಪರೀಕ್ಷೆಗಳು,
  ಫ್ರಂಟ್‌ಎಂಡ್ ಬಿಲ್ಡ್, ಮ್ಯಾನಿಫೆಸ್ಟ್ ಮೌಲ್ಯೀಕರಣ), ಡೆಸ್ಕ್‌ಟಾಪ್
  ಬಂಡಲ್‌ಗಳು (AppImage/DEB/RPM, MSI/NSIS, DMG), ಮೊಬೈಲ್
  (cargo-ndk ಮೂಲಕ APK/AAB, iOS ಸಿಮ್ಯುಲೇಟರ್), SHA256SUMS ನೊಂದಿಗೆ
  ಟ್ಯಾಗ್ ಮಾಡಿದ ಬಿಡುಗಡೆಗಳು, ಕೋಡ್-ಗುಣಮಟ್ಟ ಮತ್ತು ಭದ್ರತಾ
  ವರ್ಕ್‌ಫ್ಲೋಗಳು, dependabot, issue/PR ಟೆಂಪ್ಲೇಟ್‌ಗಳು.
- **ದಾಖಲೆಗಳು:** ದ್ವಿಭಾಷಾ README, ಸಂಶೋಧನೆ, ವಾಸ್ತುಶಿಲ್ಪ,
  ಮೌಲ್ಯೀಕರಣ, ವೇದಿಕೆಗಳು, ಗೌಪ್ಯತೆ, ಸಮಸ್ಯೆ ನಿವಾರಣೆ; CONTRIBUTING,
  SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## ವಾಸ್ತವವಾಗಿ ಪರೀಕ್ಷಿಸಲಾಗಿದೆ

| ಪರೀಕ್ಷೆ | ಸಾಕ್ಷ್ಯ |
|---|---|
| TinyASR fa/en ಪ್ರತಿಲೇಖನ, LID, ಸ್ಟ್ರೀಮಿಂಗ್, ಟೈಮ್‌ಸ್ಟ್ಯಾಂಪ್‌ಗಳು | integration, Linux x86_64, ಸಂಶ್ಲೇಷಿತ Piper ಮಾತು, ಪದ-ಪರಿಪೂರ್ಣ |
| ನೈಜ ಡೌನ್‌ಲೋಡ್‌ಗಳ ವಿರುದ್ಧ ಮಾದರಿ ಮ್ಯಾನಿಫೆಸ್ಟ್ ಚೆಕ್‌ಸಮ್‌ಗಳು | integration |
| ಡೌನ್‌ಲೋಡ್ ಪುನರಾರಂಭ (Range), ಶಾರ್ಟ್-ರೀಡ್ ಮರುಪ್ರಯತ್ನ, ಚೆಕ್‌ಸಮ್ ನಿರಾಕರಣೆ, ಪರಮಾಣು ಸ್ಥಾಪನೆ | unit (ಸ್ಥಳೀಯ HTTP ಸರ್ವರ್) |
| ಆಡಿಯೋ mono/resample/ರಿಂಗ್ ಬಫರ್/ಮೌನ, ಪಠ್ಯ ನಿಘಂಟು/ಅಂತರ/RTL, ಸಂಗ್ರಹ ರೌಂಡ್‌ಟ್ರಿಪ್ | unit (8 ಕೋರ್ ಪರೀಕ್ಷೆಗಳು) |
| TinyASR ಅಪ್‌ಸ್ಟ್ರೀಮ್ ಪರೀಕ್ಷಾ ಸೂಟ್ | unit (32 ಪರೀಕ್ಷೆಗಳು) |
| CLI ಎಂಡ್-ಟು-ಎಂಡ್: ಸ್ಥಾಪಿಸಿ → doctor → fa/en auto ಪ್ರತಿಲೇಖಿಸಿ | integration, Linux |
| ಡೆಸ್ಕ್‌ಟಾಪ್ ಫ್ರಂಟ್‌ಎಂಡ್ ಬಿಲ್ಡ್ (tsc + vite) | compiled |
| ಡೆಸ್ಕ್‌ಟಾಪ್ Rust ಶೆಲ್ `cargo check` + ಬಿಡುಗಡೆ ಬೈನರಿ (21 MB) | compiled, Linux |
| JNI ವೈಶಿಷ್ಟ್ಯದೊಂದಿಗೆ FFI crate | compiled, Linux |
| ವರ್ಕ್‌ಫ್ಲೋ YAML ಮಾನ್ಯತೆ | parsed |

## ಅಳೆಯಲಾದ ಕಾರ್ಯಕ್ಷಮತೆ (ಈ ಯಂತ್ರ: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: ಫೈಲ್ ಪಾಸ್ 318 ms (RTF 0.039); CLI ಎಂಡ್-ಟು-ಎಂಡ್
  ಪ್ರಕ್ರಿಯೆ ಪ್ರಾರಂಭ + ಮಾದರಿ ಲೋಡ್ ಸೇರಿದಂತೆ 0.78–1.17 s ವಾಲ್;
  ಗರಿಷ್ಠ RSS 96 MB.
- en 6.80 s: ಫೈಲ್ ಪಾಸ್ 383 ms (RTF 0.056); CLI 0.63–0.67 s;
  RSS ~91 MB.
- ಸ್ಟ್ರೀಮಿಂಗ್ ಬರ್ಸ್ಟ್ RTF 0.30–0.39, ಪ್ರತಿ ಕ್ಲಿಪ್‌ಗೆ 20–23
  ಭಾಗಶಃಗಳೊಂದಿಗೆ.
- LID ~105–114 ms, ಎರಡೂ ಭಾಷೆಗಳಲ್ಲಿ p ≈ 0.95.
- ಮಾದರಿ ಪ್ಯಾಕ್ ಡೌನ್‌ಲೋಡ್ 36.6 MB; ಸ್ಥಾಪಿಸಲಾಗಿದೆ 41 MB;
  ಲೋಡ್ 0.3–0.9 s.
- `benchmarks/run.sh` ನೊಂದಿಗೆ ಪುನರಾವರ್ತಿಸಿ.

ಎಚ್ಚರಿಕೆ: ಸಂಶ್ಲೇಷಿತ ಸ್ಪಷ್ಟ TTS ಮಾತು. ನೈಜ-ಮೈಕ್ರೋಫೋನ್ ನಿಖರತೆ,
ಶಬ್ದಭರಿತ ಪರಿಸರಗಳು, ದೀರ್ಘ ರೆಕಾರ್ಡಿಂಗ್‌ಗಳು ಮತ್ತು ಫೋನ್ ಥರ್ಮಲ್‌ಗಳನ್ನು
ಅಳೆಯಲಾಗಿಲ್ಲ.

## ಇನ್ನೂ ಪರಿಶೀಲಿಸಲಾಗಿಲ್ಲ / ಅಪೂರ್ಣ

- **GitHub push:** ರೆಪೊಸಿಟರಿ `4rsh14/avatype` ಅಸ್ತಿತ್ವದಲ್ಲಿದೆ ಆದರೆ
  Muse GitHub ಕನೆಕ್ಟರ್ ಪ್ರಸ್ತುತ ಓದಲು-ಮಾತ್ರ ಪ್ರವೇಶವನ್ನು ಹೊಂದಿದೆ
  (ಬರವಣಿಗೆಯ ಮೇಲೆ 403); ಇನ್ನೂ ಏನನ್ನೂ push ಮಾಡಲಾಗಿಲ್ಲ, ಆದ್ದರಿಂದ CI
  ಎಂದಿಗೂ ಚಲಿಸಿಲ್ಲ. ಮೊದಲ push Windows/macOS/Android/iOS ಗಾಗಿ ನೈಜ
  ಕಂಪೈಲ್ ಗೇಟ್ ಆಗಿರುತ್ತದೆ.
- **Android:** ಸ್ಥಳೀಯವಾಗಿ ಕಂಪೈಲ್ ಮಾಡಲಾಗಿಲ್ಲ (dev ಪರಿಸರದಲ್ಲಿ
  SDK/NDK ಇಲ್ಲ); Kotlin + Gradle + JNI ಅನ್ನು ದಾಖಲಿತ API ಗಳ
  ವಿರುದ್ಧ ಬರೆಯಲಾಗಿದೆ. ಎಮ್ಯುಲೇಟರ್ ಮತ್ತು ಭೌತಿಕ (Galaxy A52s) ಪರೀಕ್ಷೆ
  ಬಾಕಿ.
- **iOS:** ಸ್ಥಳೀಯವಾಗಿ ಕಂಪೈಲ್ ಮಾಡಲಾಗಿಲ್ಲ (Xcode ಇಲ್ಲ); ಸಹಿ ಮಾಡದ
  ಸಿಮ್ಯುಲೇಟರ್ ಬಿಲ್ಡ್ CI ನಲ್ಲಿದೆ. ಸಹಿ ಮಾಡಿದ IPA ಗೆ ಸಹಿ ರಹಸ್ಯಗಳು
  ಬೇಕು.
- **ಡೆಸ್ಕ್‌ಟಾಪ್ ನೈಜ ಬಳಕೆ:** ಮೈಕ್ರೋಫೋನ್ ಸೆರೆಹಿಡಿಯುವಿಕೆ, ಜಾಗತಿಕ
  ಶಾರ್ಟ್‌ಕಟ್ ಮತ್ತು ಪಠ್ಯ ಸೇರಿಸುವಿಕೆಗೆ Arch/Wayland, Windows ಮತ್ತು
  macOS ಮೇಲೆ ಭೌತಿಕ ಪರೀಕ್ಷೆ ಬೇಕು. ಓವರ್‌ಲೇ ವಿಂಡೋ ಮತ್ತು ಪ್ರತಿ-ಅಪ್ಲಿಕೇಶನ್
  ಸೆಟ್ಟಿಂಗ್‌ಗಳನ್ನು ಇನ್ನೂ ನಿರ್ಮಿಸಲಾಗಿಲ್ಲ; ಸೆಟ್ಟಿಂಗ್‌ಗಳ UI ಕನಿಷ್ಠವಾಗಿದೆ
  (ಭಾಷೆ + ಇತಿಹಾಸ).
- **ನೈಜ HTTPS ಮೂಲಕ ಮಾದರಿ ಡೌನ್‌ಲೋಡ್** ಅನ್ನು dev sandbox ನಿಂದ
  ಬಳಸಲಾಗಿಲ್ಲ (egress proxy HTTP ಕ್ಲೈಂಟ್ ಅನ್ನು ನಿರಾಕರಿಸುತ್ತದೆ); ಅದೇ
  ಕೋಡ್ ಪಥವನ್ನು ಸ್ಥಳೀಯ-ಸರ್ವರ್ ಪುನರಾರಂಭ ಪರೀಕ್ಷೆಗಳು ಮತ್ತು ಸೀಡ್ ಮಾಡಿದ-ಫೈಲ್
  ಸ್ಥಾಪನೆಗಳಿಂದ ಒಳಗೊಳ್ಳಲಾಗಿದೆ.
- **HF ಪರಿಷ್ಕರಣೆ ಪಿನ್ ಮಾಡುವುದು:** ಮ್ಯಾನಿಫೆಸ್ಟ್ ಚೆಕ್‌ಸಮ್‌ಗಳನ್ನು
  ಮತ್ತು `main` ಪರಿಷ್ಕರಣೆಯನ್ನು ಪಿನ್ ಮಾಡುತ್ತದೆ; ಮೊದಲ ಬಿಡುಗಡೆಗೆ ಮೊದಲು
  ಕಮಿಟ್ SHA ಗೆ ಪಿನ್ ಮಾಡಿ.
- ಬ್ರ್ಯಾಂಡಿಂಗ್ ಉತ್ಪಾದಿಸಿದ ಪ್ಲೇಸ್‌ಹೋಲ್ಡರ್ ಐಕಾನ್ ಆಗಿದೆ; ಇನ್ನೂ
  ಸ್ಕ್ರೀನ್‌ಶಾಟ್‌ಗಳಿಲ್ಲ.
- ಸ್ಟೋರ್ ಪ್ರಕಟಣೆ ಇಲ್ಲ (Play/App Store) — ವಿನ್ಯಾಸದಿಂದ, ಸ್ಪಷ್ಟ
  ಅನುಮತಿ ಮತ್ತು ರುಜುವಾತುಗಳು ಬೇಕು.

## ಪರವಾನಗಿ ಬಾಧ್ಯತೆಗಳು

- ಸಂಪೂರ್ಣ ಉತ್ಪನ್ನ GPL-3.0-or-later (TinyASR ಕೋಡ್ + ಮಾದರಿಗಳಿಗೆ ಇದು
  ಅಗತ್ಯ).
- ವೆಂಡರ್ ಮಾಡಿದ TinyASR ಮೂಲವು ಪ್ಯಾಕೇಜಿಂಗ್ ಕ್ಷೇತ್ರಗಳನ್ನು ಹೊರತುಪಡಿಸಿ
  ಮಾರ್ಪಡಿಸಿಲ್ಲ; `crates/tinyasr/VENDORED.md` ಪಿನ್ ಮಾಡಿದ ಕಮಿಟ್ ಅನ್ನು
  ದಾಖಲಿಸುತ್ತದೆ. Crates.io `tinyasr` 0.1.0 API v9 ಆಗಿದೆ, ಆದ್ದರಿಂದ
  API v10 ಅನ್ನು ವೆಂಡರ್ ಮಾಡುವುದು.
- NOTICE Silero VAD (MIT) ಮತ್ತು YODAS v3 (CC BY 3.0) ಗುಣಾರ್ಪಣೆಯನ್ನು
  ಹೊಂದಿದೆ. ಅವಲಂಬನೆ ಪರವಾನಗಿಗಳನ್ನು ಭದ್ರತಾ ವರ್ಕ್‌ಫ್ಲೋದಲ್ಲಿ
  ಪರಿಶೀಲಿಸಲಾಗುತ್ತದೆ; `cargo license` ಔಟ್‌ಪುಟ್ ಅನ್ನು ಪ್ರತಿ
  ಬಿಡುಗಡೆಗೆ ಪರಿಶೀಲಿಸಬೇಕು.

_ಈ ಅನುವಾದವು ಪ್ರಾಥಮಿಕ/ಯಂತ್ರ ಅನುವಾದವಾಗಿದೆ; ಇದನ್ನು ಸುಧಾರಿಸಲು ಕೊಡುಗೆಗಳನ್ನು ಸ್ವಾಗತಿಸಲಾಗುತ್ತದೆ._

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
