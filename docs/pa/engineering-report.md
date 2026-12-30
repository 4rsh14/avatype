# ਇੰਜੀਨੀਅਰਿੰਗ ਰਿਪੋਰਟ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 ਦੀ ਇਮਾਨਦਾਰ ਸਥਿਤੀ (ਅਜੇ ਜਾਰੀ ਨਹੀਂ)। ਸਬੂਤ ਲੇਬਲ:
ਕੰਪਾਇਲ ਕੀਤਾ / ਯੂਨਿਟ / ਇੰਟੀਗ੍ਰੇਸ਼ਨ / ਐਮੂਲੇਟਰ / ਭੌਤਿਕ।

## ਲਾਗੂ ਕੀਤਾ

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text ਅਤੇ TinyASR ਦੀ
  **ਖੋਜ** ਲਾਇਸੈਂਸਾਂ ਸਮੇਤ (`docs/en/research.md`)। ਨਾਮ VoxType ਤੋਂ
  (≥3 ਪ੍ਰੋਜੈਕਟਾਂ ਨਾਲ ਟਕਰਾਇਆ) AvaType ਬਦਲਿਆ ਗਿਆ।
- **Rust ਕੋਰ** (`avatype-core`): ਪਿੰਨ ਕੀਤਾ ਮਾਡਲ ਮੈਨੀਫੈਸਟ, ਮੁੜ ਸ਼ੁਰੂ ਹੋਣ
  ਯੋਗ SHA-256-ਜਾਂਚੇ ਐਟਮਿਕ ਮਾਡਲ ਡਾਊਨਲੋਡ (+ ਹੱਥੀਂ ਆਫ਼ਲਾਈਨ ਇੰਸਟਾਲ,
  ਪ੍ਰੌਕਸੀ/NO_PROXY ਸੰਭਾਲ), ਆਡੀਓ ਪਾਈਪਲਾਈਨ ਸਹਾਇਕ, fa/en ਟੈਕਸਟ
  ਸਧਾਰਨੀਕਰਨ, ਪਛਾਣ ਪੱਖਪਾਤ ਨਾਲ ਕਸਟਮ ਸ਼ਬਦਕੋਸ਼, ਸਥਾਨਕ
  ਸੈਟਿੰਗਾਂ/ਇਤਿਹਾਸ, `AsrEngine` ਟ੍ਰੇਟ + ਸਟ੍ਰੀਮਿੰਗ ਸੈਸ਼ਨਾਂ ਅਤੇ ਭਾਸ਼ਾ
  ਪਛਾਣ ਨਾਲ TinyASR ਲਾਗੂਕਰਨ।
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`। 4.1 MB ਬਾਈਨਰੀ।
- **ਡੈਸਕਟਾਪ** (Tauri 2 + React/TS, fa RTL + en): ਮਾਈਕ ਕੈਪਚਰ (cpal),
  ਲਾਈਵ ਅੰਸ਼ਕਾਂ ਨਾਲ ਸਟ੍ਰੀਮਿੰਗ ਡਿਕਟੇਸ਼ਨ, ਆਟੋ ਭਾਸ਼ਾ ਪਛਾਣ, ਕਲਿੱਪਬੋਰਡ
  ਫ਼ਾਲਬੈਕ ਨਾਲ ਪਾਉਣਾ, ਟ੍ਰੇ, Alt+Space ਗਲੋਬਲ ਸ਼ਾਰਟਕੱਟ, Wayland ਲਈ
  `--toggle`/`--cancel` ਇੱਕੋ-ਇੰਸਟੈਂਸ ਰਿਮੋਟ, ਇਤਿਹਾਸ।
- **Android** (Kotlin): ਮਾਡਲ ਡਾਊਨਲੋਡ ਅਤੇ ਡਿਕਟੇਸ਼ਨ ਨਾਲ ਐਪ, ਕਿਸੇ ਵੀ
  ਫ਼ੀਲਡ ਵਿੱਚ ਟੈਕਸਟ ਕਮਿਟ ਕਰਨ ਵਾਲਾ ਅਸਲੀ IME ਵੌਇਸ ਕੀਬੋਰਡ, JNI FFI ਰਾਹੀਂ।
- **iOS** (SwiftUI + UIKit ਐਕਸਟੈਂਸ਼ਨ): ਧਾਰਕ ਐਪ ਰਿਕਾਰਡ ਅਤੇ ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ
  ਕਰਦੀ ਹੈ; ਕੀਬੋਰਡ ਐਕਸਟੈਂਸ਼ਨ App Group ਰਾਹੀਂ ਪਾਉਂਦਾ ਹੈ (ਐਕਸਟੈਂਸ਼ਨਾਂ
  ਕੋਲ ਮਾਈਕ੍ਰੋਫ਼ੋਨ ਪਹੁੰਚ ਨਹੀਂ — ਦਸਤਾਵੇਜ਼ੀ, ਬਾਈਪਾਸ ਨਹੀਂ ਕੀਤਾ)।
- **FFI** (`avatype-ffi`): ਕੋਰ ਉੱਤੇ C ABI + JNI ਬਾਈਂਡਿੰਗਾਂ।
- **CI/CD:** CI (Linux/Windows/macOS ਉੱਤੇ fmt/clippy/ਟੈਸਟ, ਫਰੰਟਐਂਡ
  ਬਿਲਡ, ਮੈਨੀਫੈਸਟ ਜਾਂਚ), ਡੈਸਕਟਾਪ ਬੰਡਲ (AppImage/DEB/RPM,
  MSI/NSIS, DMG), ਮੋਬਾਈਲ (cargo-ndk ਰਾਹੀਂ APK/AAB, iOS ਸਿਮੂਲੇਟਰ),
  SHA256SUMS ਨਾਲ ਟੈਗ ਕੀਤੀਆਂ ਰਿਲੀਜ਼ਾਂ, ਕੋਡ-ਗੁਣਵੱਤਾ ਅਤੇ ਸੁਰੱਖਿਆ
  ਵਰਕਫ਼ਲੋ, dependabot, issue/PR ਟੈਂਪਲੇਟ।
- **ਦਸਤਾਵੇਜ਼:** ਦੋਭਾਸ਼ੀ README, ਖੋਜ, ਢਾਂਚਾ, ਜਾਂਚ, ਪਲੇਟਫ਼ਾਰਮ, ਨਿੱਜਤਾ,
  ਮੁਸ਼ਕਲ ਹੱਲ; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG,
  LICENSE, NOTICE।

## ਅਸਲ ਵਿੱਚ ਟੈਸਟ ਕੀਤਾ

| ਟੈਸਟ | ਸਬੂਤ |
|---|---|
| TinyASR fa/en ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ, LID, ਸਟ੍ਰੀਮਿੰਗ, ਟਾਈਮਸਟੈਂਪ | ਇੰਟੀਗ੍ਰੇਸ਼ਨ, Linux x86_64, ਸਿੰਥੈਟਿਕ Piper ਬੋਲੀ, ਸ਼ਬਦ-ਦਰ-ਸ਼ਬਦ ਸੰਪੂਰਨ |
| ਅਸਲ ਡਾਊਨਲੋਡਾਂ ਦੇ ਮੁਕਾਬਲੇ ਮਾਡਲ ਮੈਨੀਫੈਸਟ ਚੈੱਕਸਮ | ਇੰਟੀਗ੍ਰੇਸ਼ਨ |
| ਡਾਊਨਲੋਡ ਮੁੜ ਸ਼ੁਰੂ (Range), ਛੋਟੀ-ਪੜ੍ਹਤ ਮੁੜ ਕੋਸ਼ਿਸ਼, ਚੈੱਕਸਮ ਰੱਦ, ਐਟਮਿਕ ਇੰਸਟਾਲ | ਯੂਨਿਟ (ਸਥਾਨਕ HTTP ਸਰਵਰ) |
| ਆਡੀਓ ਮੋਨੋ/ਰੀਸੈਂਪਲ/ਰਿੰਗ ਬਫ਼ਰ/ਚੁੱਪ, ਟੈਕਸਟ ਸ਼ਬਦਕੋਸ਼/ਫ਼ਾਸਲਾ/RTL, ਸਟੋਰੇਜ ਰਾਊਂਡਟ੍ਰਿਪ | ਯੂਨਿਟ (8 ਕੋਰ ਟੈਸਟ) |
| TinyASR ਅੱਪਸਟ੍ਰੀਮ ਟੈਸਟ ਸੂਟ | ਯੂਨਿਟ (32 ਟੈਸਟ) |
| CLI ਐਂਡ-ਟੂ-ਐਂਡ: ਇੰਸਟਾਲ → doctor → fa/en auto ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ | ਇੰਟੀਗ੍ਰੇਸ਼ਨ, Linux |
| ਡੈਸਕਟਾਪ ਫਰੰਟਐਂਡ ਬਿਲਡ (tsc + vite) | ਕੰਪਾਇਲ ਕੀਤਾ |
| ਡੈਸਕਟਾਪ Rust ਸ਼ੈੱਲ `cargo check` + ਰਿਲੀਜ਼ ਬਾਈਨਰੀ (21 MB) | ਕੰਪਾਇਲ ਕੀਤਾ, Linux |
| JNI ਵਿਸ਼ੇਸ਼ਤਾ ਨਾਲ FFI ਕਰੇਟ | ਕੰਪਾਇਲ ਕੀਤਾ, Linux |
| ਵਰਕਫ਼ਲੋ YAML ਵੈਧਤਾ | ਪਾਰਸ ਕੀਤਾ |

## ਮਾਪੀ ਕਾਰਗੁਜ਼ਾਰੀ (ਇਹ ਮਸ਼ੀਨ: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: ਫ਼ਾਈਲ ਪਾਸ 318 ms (RTF 0.039); CLI ਐਂਡ-ਟੂ-ਐਂਡ 0.78–1.17 s
  ਵਾਲ ਪ੍ਰੋਸੈਸ ਸ਼ੁਰੂ + ਮਾਡਲ ਲੋਡ ਸਮੇਤ; ਵੱਧ ਤੋਂ ਵੱਧ RSS 96 MB।
- en 6.80 s: ਫ਼ਾਈਲ ਪਾਸ 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB।
- ਪ੍ਰਤੀ ਕਲਿੱਪ 20–23 ਅੰਸ਼ਕਾਂ ਨਾਲ ਸਟ੍ਰੀਮਿੰਗ ਬਰਸਟ RTF 0.30–0.39।
- LID ~105–114 ms, ਦੋਵਾਂ ਭਾਸ਼ਾਵਾਂ ਵਿੱਚ p ≈ 0.95।
- ਮਾਡਲ ਪੈਕ ਡਾਊਨਲੋਡ 36.6 MB; ਇੰਸਟਾਲ ਕੀਤਾ 41 MB; ਲੋਡ 0.3–0.9 s।
- `benchmarks/run.sh` ਨਾਲ ਦੁਹਰਾਓ।

ਚੇਤਾਵਨੀ: ਸਿੰਥੈਟਿਕ ਸਾਫ਼ TTS ਬੋਲੀ। ਅਸਲ-ਮਾਈਕ੍ਰੋਫ਼ੋਨ ਸ਼ੁੱਧਤਾ, ਰੌਲੇ ਵਾਲੇ
ਵਾਤਾਵਰਣ, ਲੰਬੀਆਂ ਰਿਕਾਰਡਿੰਗਾਂ ਅਤੇ ਫ਼ੋਨ ਗਰਮੀ ਅਣਮਾਪੇ ਹਨ।

## ਅਜੇ ਜਾਂਚਿਆ ਨਹੀਂ / ਅਧੂਰਾ

- **GitHub ਪੁਸ਼:** ਰਿਪੋਜ਼ਿਟਰੀ `4rsh14/avatype` ਹੈ ਪਰ Muse GitHub
  ਕਨੈਕਟਰ ਕੋਲ ਇਸ ਵੇਲੇ ਸਿਰਫ਼-ਪੜ੍ਹਨ ਪਹੁੰਚ ਹੈ (ਲਿਖਣ ਉੱਤੇ 403); ਅਜੇ ਕੁਝ
  ਪੁਸ਼ ਨਹੀਂ ਹੋਇਆ, ਇਸ ਲਈ CI ਕਦੇ ਨਹੀਂ ਚੱਲਿਆ। ਪਹਿਲਾ ਪੁਸ਼
  Windows/macOS/Android/iOS ਲਈ ਅਸਲ ਕੰਪਾਇਲ ਗੇਟ ਹੋਵੇਗਾ।
- **Android:** ਸਥਾਨਕ ਤੌਰ ਉੱਤੇ ਕੰਪਾਇਲ ਨਹੀਂ ਹੋਇਆ (ਡੈਵ ਵਾਤਾਵਰਣ ਵਿੱਚ
  SDK/NDK ਨਹੀਂ); Kotlin + Gradle + JNI ਦਸਤਾਵੇਜ਼ੀ API ਦੇ ਮੁਕਾਬਲੇ ਲਿਖੇ
  ਹਨ। ਐਮੂਲੇਟਰ ਅਤੇ ਭੌਤਿਕ (Galaxy A52s) ਟੈਸਟ ਬਾਕੀ।
- **iOS:** ਸਥਾਨਕ ਤੌਰ ਉੱਤੇ ਕੰਪਾਇਲ ਨਹੀਂ ਹੋਇਆ (Xcode ਨਹੀਂ); ਬਿਨਾਂ ਦਸਤਖ਼ਤ
  ਸਿਮੂਲੇਟਰ ਬਿਲਡ CI ਵਿੱਚ ਹੈ। ਦਸਤਖ਼ਤ ਕੀਤੇ IPA ਲਈ ਦਸਤਖ਼ਤ ਸੀਕ੍ਰੇਟ ਚਾਹੀਦੇ ਹਨ।
- **ਡੈਸਕਟਾਪ ਅਸਲ ਵਰਤੋਂ:** ਮਾਈਕ੍ਰੋਫ਼ੋਨ ਕੈਪਚਰ, ਗਲੋਬਲ ਸ਼ਾਰਟਕੱਟ ਅਤੇ ਟੈਕਸਟ
  ਪਾਉਣ ਨੂੰ Arch/Wayland, Windows ਅਤੇ macOS ਉੱਤੇ ਭੌਤਿਕ ਟੈਸਟ ਚਾਹੀਦਾ ਹੈ।
  ਓਵਰਲੇ ਵਿੰਡੋ ਅਤੇ ਪ੍ਰਤੀ-ਐਪ ਸੈਟਿੰਗਾਂ ਅਜੇ ਬਣੀਆਂ ਨਹੀਂ; ਸੈਟਿੰਗਾਂ UI ਘੱਟੋ-ਘੱਟ
  ਹੈ (ਭਾਸ਼ਾ + ਇਤਿਹਾਸ)।
- **ਅਸਲ HTTPS ਰਾਹੀਂ ਮਾਡਲ ਡਾਊਨਲੋਡ** ਡੈਵ ਸੈਂਡਬਾਕਸ ਤੋਂ ਨਹੀਂ ਚਲਾਇਆ ਗਿਆ
  (ਈਗ੍ਰੈਸ ਪ੍ਰੌਕਸੀ HTTP ਕਲਾਇੰਟ ਨੂੰ ਰੱਦ ਕਰਦਾ ਹੈ); ਉਹੀ ਕੋਡ ਪਾਥ
  ਸਥਾਨਕ-ਸਰਵਰ ਮੁੜ ਸ਼ੁਰੂ ਟੈਸਟਾਂ ਅਤੇ ਬੀਜ ਫ਼ਾਈਲ ਇੰਸਟਾਲਾਂ ਨਾਲ ਢੱਕਿਆ ਹੈ।
- **HF ਸੋਧ ਪਿੰਨਿੰਗ:** ਮੈਨੀਫੈਸਟ ਚੈੱਕਸਮ ਅਤੇ `main` ਸੋਧ ਪਿੰਨ ਕਰਦਾ ਹੈ;
  ਪਹਿਲੀ ਰਿਲੀਜ਼ ਤੋਂ ਪਹਿਲਾਂ ਕਮਿਟ SHA ਉੱਤੇ ਪਿੰਨ ਕਰੋ।
- ਬ੍ਰਾਂਡਿੰਗ ਬਣਾਇਆ ਪਲੇਸਹੋਲਡਰ ਆਈਕਨ ਹੈ; ਅਜੇ ਸਕ੍ਰੀਨਸ਼ਾਟ ਨਹੀਂ।
- ਸਟੋਰ ਪ੍ਰਕਾਸ਼ਨ ਨਹੀਂ (Play/App Store) — ਡਿਜ਼ਾਈਨ ਅਨੁਸਾਰ, ਸਪਸ਼ਟ ਇਜਾਜ਼ਤ
  ਅਤੇ ਪ੍ਰਮਾਣ ਪੱਤਰ ਚਾਹੀਦੇ ਹਨ।

## ਲਾਇਸੈਂਸਿੰਗ ਜ਼ਿੰਮੇਵਾਰੀਆਂ

- ਪੂਰਾ ਉਤਪਾਦ GPL-3.0-or-later (TinyASR ਕੋਡ + ਮਾਡਲ ਇਸ ਦੀ ਮੰਗ ਕਰਦੇ ਹਨ)।
- ਵੈਂਡਰ ਕੀਤਾ TinyASR ਸੋਰਸ ਪੈਕੇਜਿੰਗ ਫ਼ੀਲਡਾਂ ਨੂੰ ਛੱਡ ਕੇ ਬਦਲਿਆ ਨਹੀਂ;
  `crates/tinyasr/VENDORED.md` ਪਿੰਨ ਕੀਤਾ ਕਮਿਟ ਦਰਜ ਕਰਦਾ ਹੈ। Crates.io
  `tinyasr` 0.1.0 API v9 ਹੈ, ਇਸ ਲਈ API v10 ਵੈਂਡਰ ਕਰਨਾ।
- NOTICE ਵਿੱਚ Silero VAD (MIT) ਅਤੇ YODAS v3 (CC BY 3.0) ਸਿਹਰਾ ਹੈ।
  ਨਿਰਭਰਤਾ ਲਾਇਸੈਂਸ ਸੁਰੱਖਿਆ ਵਰਕਫ਼ਲੋ ਵਿੱਚ ਜਾਂਚੇ ਜਾਂਦੇ ਹਨ; ਪ੍ਰਤੀ ਰਿਲੀਜ਼
  `cargo license` ਆਉਟਪੁੱਟ ਦੀ ਸਮੀਖਿਆ ਕਰਨੀ ਚਾਹੀਦੀ ਹੈ।

_ਇਹ ਅਨੁਵਾਦ ਮੁੱਢਲਾ/ਮਸ਼ੀਨ-ਅਨੁਵਾਦਿਤ ਹੈ; ਇਸ ਨੂੰ ਬਿਹਤਰ ਬਣਾਉਣ ਲਈ ਯੋਗਦਾਨ ਦਾ ਸਵਾਗਤ ਹੈ।_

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
