# ਖੋਜ: ਮੌਜੂਦਾ ਪ੍ਰੋਜੈਕਟ ਅਤੇ TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ਸਥਿਤੀ: ਜਨਤਕ README, ਲਾਇਸੈਂਸ, ਰਿਪੋਜ਼ਿਟਰੀ ਢਾਂਚੇ ਅਤੇ ਵਰਕਫ਼ਲੋ ਸੂਚੀਆਂ ਦੀ
ਸੋਰਸ-ਪੱਧਰ ਦੀ ਜਾਂਚ। ਕੋਈ ਤੀਜੀ ਧਿਰ ਦਾ ਕੋਡ ਚਲਾਇਆ ਜਾਂ ਨਕਲ ਨਹੀਂ ਕੀਤਾ ਗਿਆ।

## ਹਵਾਲਾ ਪ੍ਰੋਜੈਕਟ

| ਪ੍ਰੋਜੈਕਟ | ਸਟੈਕ | ਪਲੇਟਫ਼ਾਰਮ | ASR | ਲਾਇਸੈਂਸ | ਇਹ ਕੀ ਸਾਬਤ ਕਰਦਾ ਹੈ / ਸੀਮਾਵਾਂ |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript ਮੋਨੋਰੇਪੋ, ਮੋਬਾਈਲ + ਡੈਸਕਟਾਪ + ਐਂਟਰਪ੍ਰਾਈਜ਼ + CLI | macOS/Windows/Linux, ਮੋਬਾਈਲ | ਸਥਾਨਕ Whisper (ਵਿਕਲਪਿਕ GPU) ਜਾਂ ਕਲਾਊਡ ਪ੍ਰਦਾਤਾ, AI ਸਫ਼ਾਈ, ਸ਼ਬਦਾਵਲੀ ਸਿੰਕ | AGPL-3.0 | ਪੂਰਾ ਉਤਪਾਦ ਸਤਹ ਮੌਜੂਦ ਹੈ, ਪਰ ਘੇਰਾ (ਐਂਟਰਪ੍ਰਾਈਜ਼, ਸਿੰਕ, ਕਲਾਊਡ) ਹਲਕੇ ਆਫ਼ਲਾਈਨ ਸੰਦ ਨਾਲੋਂ ਬਹੁਤ ਭਾਰੀ ਹੈ। |
| Handy | Tauri (Rust + React), Nix ਪੈਕੇਜਿੰਗ | Windows/macOS/Linux ਡੈਸਕਟਾਪ | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | ਸਭ ਤੋਂ ਨੇੜਲਾ ਡੈਸਕਟਾਪ UX ਹਵਾਲਾ: ਹੋਲਡ/ਟੌਗਲ ਹੌਟਕੀ, ਕਿਸੇ ਵੀ ਫ਼ੀਲਡ ਵਿੱਚ ਪੇਸਟ, CLI ਰਿਮੋਟ-ਕੰਟਰੋਲ ਫ਼ਲੈਗ (`--toggle-transcription`, `--cancel`) — Wayland ਵਰਕਅਰਾਊਂਡ ਪੈਟਰਨ। ਮੋਬਾਈਲ ਨਹੀਂ, ਮਾਡਲ ਸੈਂਕੜੇ MB ਦੇ ਹਨ। |
| OpenWhispr | Electron + React, Expo ਮੋਬਾਈਲ | macOS/Windows/Linux, ਮੋਬਾਈਲ | ਸਥਾਨਕ Whisper/Parakeet/CoreML + ਕਲਾਊਡ BYOK, ਮੀਟਿੰਗਾਂ, ਡਾਇਰਾਈਜ਼ੇਸ਼ਨ, ਏਜੰਟ | MIT | ਸਭ ਤੋਂ ਵਿਸ਼ਾਲ ਵਿਸ਼ੇਸ਼ਤਾ ਸੈੱਟ ਅਤੇ ਰਿਲੀਜ਼ ਮੈਟ੍ਰਿਕਸ (dmg/exe/AppImage/deb/rpm), ਪਰ Electron ਦਾ ਆਕਾਰ ਅਤੇ ਕਲਾਊਡ/ਏਜੰਟ ਘੇਰਾ ਹਲਕੇ ਟੀਚੇ ਦੇ ਉਲਟ ਹੈ। |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux ਡੈਸਕਟਾਪ | ਸਥਾਨਕ Whisper (148 MB–1.6 GB) ਜਾਂ ਕਲਾਊਡ BYOK, LLM ਮੁੜ ਲਿਖਤ, ਪ੍ਰਤੀ-ਐਪ ਪ੍ਰੋਫ਼ਾਈਲ | MIT | ਚੰਗੇ ਪੈਟਰਨ: ਹੌਟਕੀ ਉੱਤੇ ਮਾਡਲ ਲੋਡ/ਵਿਹਲੇਪਣ ਤੋਂ ਬਾਅਦ ਅਨਲੋਡ, Accessibility ਨਕਾਰੇ ਜਾਣ ਉੱਤੇ ਕਲਿੱਪਬੋਰਡ ਫ਼ਾਲਬੈਕ, ਇਮਾਨਦਾਰ "ਮੇਰੀ ਆਵਾਜ਼ ਕਿੱਥੇ ਜਾਂਦੀ ਹੈ" ਸਾਰਣੀ। ਮੋਬਾਈਲ ਨਹੀਂ। |
| TinyASR (dkaraush) | ਜ਼ੀਰੋ-ਨਿਰਭਰਤਾ Rust ਲਾਇਬ੍ਰੇਰੀ, C API, WASM | ਮੋਬਾਈਲ/ਡੈਸਕਟਾਪ/ਬ੍ਰਾਊਜ਼ਰ (ਦਾਅਵਾ ਕੀਤਾ) | INT4 Zipformer/Zapformer, 38 ਪੈਕ / 75 ਭਾਸ਼ਾਵਾਂ, ਸਟ੍ਰੀਮਿੰਗ + ਦੂਜਾ ਪਾਸ, ਵਿਰਾਮ ਚਿੰਨ੍ਹ, ਟਾਈਮਸਟੈਂਪ, Silero VAD, tinylid LID, tinypar ਪੈਰਾਗ੍ਰਾਫ਼ | GPL-3.0-or-later (ਕੋਡ **ਅਤੇ** ਮਾਡਲ) | ਫ਼ਰਕ ਪਾਉਣ ਵਾਲਾ: ਪ੍ਰਤੀ ਪੈਕ ~30–38 MiB, ~40–46 MB RAM। ਫ਼ਾਰਸੀ ਪੈਕ ਹੈ; `en-fa` ਸਾਂਝਾ ਪੈਕ ਵੀ ਹੈ। |

## ਅਧਿਕਾਰਤ ਸਰੋਤਾਂ ਤੋਂ ਜਾਂਚੇ TinyASR ਤੱਥ

- Rust ਕਰੇਟ `tinyasr` 0.1.0, ਐਡੀਸ਼ਨ 2024, `crate-type = ["rlib", "staticlib"]`,
  ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ `std` (ਡਿਫ਼ਾਲਟ) ਅਤੇ `c-api`, **ਜ਼ੀਰੋ ਨਿਰਭਰਤਾਵਾਂ**।
  ਨੇਟਿਵ ਬਿਲਡ: `cargo build --release --features c-api` →
  `libtinyasr.a`, ਹੈਡਰ `include/tinyasr.h`, `include/tinylid.h`।
- SIMD ਕਰਨਲ: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128। ਸਿਰਫ਼ CPU।
- Hugging Face `TelegramMessenger/TinyASR` ਉੱਤੇ ਮਾਡਲ: `models/*.tzf.gz`
  (38 ਪੈਕ), `tinylid.bin.gz` (~4 MiB, 78 ਭਾਸ਼ਾਵਾਂ), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`। `checkpoints/float32/` ਹੇਠ Float32
  ਚੈੱਕਪੁਆਇੰਟ ਅੰਤਮ ਵਰਤੋਂਕਾਰਾਂ ਨੂੰ ਕਦੇ ਡਾਊਨਲੋਡ ਨਹੀਂ ਕਰਨੇ ਚਾਹੀਦੇ।
- ਫ਼ਾਰਸੀ: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (ਅੱਪਸਟ੍ਰੀਮ
  ਬੈਂਚਮਾਰਕ, ਪੈਕ 34.2 MiB)। ਅੰਗਰੇਜ਼ੀ: 7.8/3.4 FLEURS, 13.5/6.6 CV17।
  ਇਹ ਅੱਪਸਟ੍ਰੀਮ ਅੰਕੜੇ ਹਨ, ਸਾਡੇ ਮਾਪ ਨਹੀਂ।
- `en-fa` ਪੈਕ ਹੈ, ਇਸ ਲਈ ਡਿਫ਼ਾਲਟ ਫ਼ਾਰਸੀ+ਅੰਗਰੇਜ਼ੀ ਇੰਸਟਾਲ ਦੋ ਪੈਕਾਂ ਦੀ ਬਜਾਏ
  ਇੱਕ ~35 MiB ਡਾਊਨਲੋਡ ਹੋ ਸਕਦਾ ਹੈ।
- ਲਾਇਸੈਂਸ: ਲਾਇਬ੍ਰੇਰੀ ਅਤੇ ਮਾਡਲਾਂ ਲਈ GPL-3.0-or-later; ਅੱਪਸਟ੍ਰੀਮ ਸਪਸ਼ਟ
  ਤੌਰ ਉੱਤੇ ਵੰਡਣ ਵਾਲਿਆਂ ਨੂੰ ਐਪ ਸੋਰਸ ਜਾਰੀ ਕਰਨ ਲਈ ਕਹਿੰਦਾ ਹੈ। Silero VAD
  MIT ਹੈ; ਸਿਖਲਾਈ ਡੇਟਾ YODAS v3 CC BY 3.0 ਹੈ (ਸਿਹਰਾ ਲੋੜੀਂਦਾ)।

## ਇਹ ਪ੍ਰੋਜੈਕਟ ਕੀ ਵੱਖਰਾ ਕਰਦਾ ਹੈ

1. Whisper ਦੀ ਬਜਾਏ TinyASR-ਪਹਿਲਾਂ: ਇੱਕ ~35 MiB ਪੈਕ fa+en ਨੂੰ ਢੱਕਦਾ ਹੈ,
   ਹਵਾਲਿਆਂ ਵਿੱਚ 148 MB–1.6 GB Whisper ਡਾਊਨਲੋਡਾਂ ਦੇ ਮੁਕਾਬਲੇ।
2. ਕੋਈ ਕਲਾਊਡ ਨਹੀਂ, ਖਾਤਾ ਨਹੀਂ, API key ਨਹੀਂ, ਟੈਲੀਮੈਟਰੀ ਨਹੀਂ — ਬਿਲਕੁਲ
   ਨਹੀਂ, ਮੋਡ ਵਜੋਂ ਨਹੀਂ।
3. ਫ਼ਾਰਸੀ/ਅੰਗਰੇਜ਼ੀ ਪਹਿਲੀ ਸ਼੍ਰੇਣੀ: RTL UI, ਮਿਸ਼ਰਤ fa/en ਡਿਕਟੇਸ਼ਨ, fa ਸ਼ਬਦਕੋਸ਼।
4. ਅਸਲੀ Android IME (InputMethodService) ਅਤੇ ਨਿਯਮ-ਅਨੁਕੂਲ iOS ਡਿਜ਼ਾਈਨ
   (ਕੀਬੋਰਡ ਐਕਸਟੈਂਸ਼ਨਾਂ ਕੋਲ ਮਾਈਕ੍ਰੋਫ਼ੋਨ ਪਹੁੰਚ ਨਹੀਂ; ਰਿਕਾਰਡਿੰਗ ਧਾਰਕ ਐਪ ਵਿੱਚ
   ਹੁੰਦੀ ਹੈ, ਟੈਕਸਟ App Group ਰਾਹੀਂ ਐਕਸਟੈਂਸ਼ਨ ਪਾਉਂਦਾ ਹੈ)।
5. ਪੂਰੇ ਉਤਪਾਦ ਲਈ GPL-3.0-or-later, ਇਜਾਜ਼ਤ ਵਾਲੇ ਲਾਇਸੈਂਸ ਦਾ ਦਿਖਾਵਾ ਕੀਤੇ
   ਬਿਨਾਂ TinyASR ਜ਼ਿੰਮੇਵਾਰੀਆਂ ਨਾਲ ਮੇਲ ਖਾਂਦਾ।

## ਬਣਾ ਕੇ ਜਾਂਚਣ ਵਾਲੇ ਖੁੱਲ੍ਹੇ ਸਵਾਲ (ਮੰਨੇ ਨਹੀਂ ਗਏ)

- `tinyasr` 0.1.0 ਦੀ ਠੀਕ Rust API ਸਤਹ (ਸਟ੍ਰੀਮਿੰਗ ਸੈਸ਼ਨ ਕਿਸਮ, ਆਡੀਓ
  ਫਾਰਮੈਟ: ਉਮੀਦ ਕੀਤੀ ਸੈਂਪਲ ਰੇਟ/ਚੈਨਲ, ਥ੍ਰੈਡਿੰਗ ਮਾਡਲ, ਰੱਦ ਕਰਨਾ)।
- ਕੀ ਕਰੇਟ crates.io ਉੱਤੇ ਪ੍ਰਕਾਸ਼ਿਤ ਹੈ ਜਾਂ ਪਿੰਨ ਕੀਤੀ git ਨਿਰਭਰਤਾ ਹੋਣੀ
  ਚਾਹੀਦੀ ਹੈ; ਦੋਵੇਂ ਹਾਲਤਾਂ ਵਿੱਚ ਕਮਿਟ ਨਾਲ ਪਿੰਨ ਕਰੋ।
- ਮਾਡਲ ਫ਼ਾਈਲ ਲੋਡਿੰਗ: `.tzf.gz` ਸਟ੍ਰੀਮਿੰਗ ਲੋਡ ਬਨਾਮ ਡੀਕੰਪ੍ਰੈਸ ਕੀਤੀ `.tzf`।
- Linux ARM64, Windows ARM64, macOS Intel ਉੱਤੇ ਵਿਵਹਾਰ (SIMD ਫ਼ਾਲਬੈਕ)।
- iOS ਕੀਬੋਰਡ ਐਕਸਟੈਂਸ਼ਨ ਮੈਮਰੀ ਸੀਮਾਵਾਂ ਬਨਾਮ ~46 MB ਮਾਡਲ RAM: ਮਾਡਲ ਸ਼ਾਇਦ
  ਐਕਸਟੈਂਸ਼ਨ ਵਿੱਚ ਨਹੀਂ ਰਹਿ ਸਕਦਾ; ਇਸ ਨੂੰ ਧਾਰਕ ਐਪ ਵਿੱਚ ਰਹਿਣਾ ਚਾਹੀਦਾ ਹੈ।

## ਨਾਮ

ਅਸਲ ਕੰਮਕਾਜੀ ਨਾਮ "VoxType" ਘੱਟੋ-ਘੱਟ ਤਿੰਨ ਜਨਤਕ ਵੌਇਸ-ਟਾਈਪਿੰਗ ਪ੍ਰੋਜੈਕਟਾਂ
ਨਾਲ ਟਕਰਾਉਂਦਾ ਹੈ (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype)।
ਪ੍ਰੋਜੈਕਟ ਦਾ ਨਾਮ 2026-12-28 ਨੂੰ **AvaType** (آواتایپ) ਰੱਖਿਆ ਗਿਆ।

_ਇਹ ਅਨੁਵਾਦ ਮੁੱਢਲਾ/ਮਸ਼ੀਨ-ਅਨੁਵਾਦਿਤ ਹੈ; ਇਸ ਨੂੰ ਬਿਹਤਰ ਬਣਾਉਣ ਲਈ ਯੋਗਦਾਨ ਦਾ ਸਵਾਗਤ ਹੈ।_
