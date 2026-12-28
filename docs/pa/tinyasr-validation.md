# TinyASR ਜਾਂਚ (2026-12-28, Linux x86_64 VM, 4 vCPU)

ਇੰਜਣ: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
ਕਰੇਟ `tinyasr` 0.1.0, API ਸੰਸਕਰਣ 10, ਜ਼ੀਰੋ ਨਿਰਭਰਤਾਵਾਂ, ਐਡੀਸ਼ਨ 2024।
rustc 1.101.0 ਨਾਲ ਬਣਾਇਆ: 29.5 s ਵਿੱਚ `cargo build --release --features c-api`,
`libtinyasr.a` 29 MB। ਸਿੱਧੇ Rust ਪਾਥ ਨਿਰਭਰਤਾ ਵਜੋਂ ਵੀ ਵਰਤਿਆ।

## ਸੋਰਸ ਤੋਂ ਜਾਂਚੀ API

- ਆਡੀਓ: 16 kHz ਉੱਤੇ ਮੋਨੋ f32 [-1,1] (`SAMPLE_RATE`)।
- `Models::load_file(asr.tzf, silero_vad.onnx)` ਡਿਸਕ ਤੋਂ .tzf ਸਟ੍ਰੀਮ ਕਰਦਾ ਹੈ;
  `Models::load(Files{asr, vad})` ਬਾਈਟਾਂ ਤੋਂ। ਹੋਸਟ ਨੂੰ `.tzf.gz` gunzip ਕਰਨਾ ਪੈਂਦਾ ਹੈ।
- ਪ੍ਰਤੀ ਪਛਾਣ ਠੀਕ ਇੱਕ ਭਾਸ਼ਾ (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); ਅਣਜਾਣ ਹੋਵੇ ਤਾਂ tinylid ਨਾਲ
  ਚੁਣੋ (`lid::Model::detect(audio, &models.langs())`)।
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`। `Transcription` `Vec<Word>` ਟੁਕੜਿਆਂ ਦਾ ਇਟਰੇਟਰ ਹੈ।
- `Word { text, start, end, join }` — ਵਿਰਾਮ ਚਿੰਨ੍ਹ ਸਮੇਤ, ਟਾਈਮਸਟੈਂਪ s ਵਿੱਚ।
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (ਸ਼ਬਦਕੋਸ਼ ਪੱਖਪਾਤ),
  ਪੈਰਾਗ੍ਰਾਫ਼ਾਂ ਲਈ `set_para(tinypar)`, `Options { beam, low_cpu, .. }`।
- en-fa ਲਈ ਸਟ੍ਰੀਮਿੰਗ ਚੰਕ 320 ms। `langs()` = ["en", "fa"]।

## ਮਾਪਿਆ (ਸਿੰਥੈਟਿਕ ਸਾਫ਼ ਬੋਲੀ: Piper fa_IR-ganji / en_US-lessac)

| | ਫ਼ਾਰਸੀ 8.19 s | ਅੰਗਰੇਜ਼ੀ 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ਫ਼ਾਈਲ ਪਾਸ, 4 ਥ੍ਰੈੱਡ | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ਫ਼ਾਈਲ ਪਾਸ, 1 ਥ੍ਰੈੱਡ | 362 ms, RTF 0.044 | — |
| ਸਟ੍ਰੀਮਿੰਗ (ਬਰਸਟ ਪੁਸ਼) | 3.18 s, RTF 0.39, 23 ਅੰਸ਼ਕ | 2.04 s, RTF 0.30, 20 ਅੰਸ਼ਕ |
| ਮਾਡਲ ਲੋਡ | 0.33–0.87 s | |
| ਲੋਡ ਤੋਂ ਬਾਅਦ RSS | ~50 MB | |
| ASR+LID ਦੌਰਾਨ/ਬਾਅਦ RSS | 79–95 MB | |

ਦੋਵਾਂ ਨਮੂਨਿਆਂ ਉੱਤੇ ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ ਸ਼ਬਦ-ਦਰ-ਸ਼ਬਦ ਸੰਪੂਰਨ ਸੀ, ਫ਼ਾਰਸੀ ZWNJ
(می‌خواهم), ਵਿਰਾਮ ਚਿੰਨ੍ਹ ਅਤੇ ਵੱਡੇ ਅੱਖਰਾਂ ਸਮੇਤ। ਚੇਤਾਵਨੀ: ਸਿੰਥੈਟਿਕ TTS
ਬੋਲੀ ਅਸਲ ਮਾਈਕ੍ਰੋਫ਼ੋਨ ਬੋਲੀ ਨਾਲੋਂ ਸੌਖੀ ਹੈ; ਅਸਲ fa/en ਰਿਕਾਰਡਿੰਗਾਂ ਉੱਤੇ ਅਤੇ
ਭੌਤਿਕ Android/ਡੈਸਕਟਾਪ ਹਾਰਡਵੇਅਰ ਉੱਤੇ ਸ਼ੁੱਧਤਾ ਅਜੇ ਮਾਪਣੀ ਬਾਕੀ ਹੈ।

VAD + LID + ਰਨਟਾਈਮ ਬਫ਼ਰ ਸ਼ਾਮਲ ਹੋਣ ਤੋਂ ਬਾਅਦ RSS ਅੱਪਸਟ੍ਰੀਮ ਦੇ ~46 MB
ਦਾਅਵੇ ਨਾਲੋਂ ਵੱਧ ਹੈ; ਡੈਸਕਟਾਪ ਉੱਤੇ ~100 MB ਸਿਖਰ ਬਜਟ ਰੱਖੋ, Android ਉੱਤੇ
ਮੁੜ ਮਾਪੋ।

## ਮਾਡਲ ਫ਼ਾਈਲਾਂ (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ਫ਼ਾਈਲ | ਬਾਈਟ | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ਡਿਫ਼ਾਲਟ fa+en ਇੰਸਟਾਲ ≈ ਕੁੱਲ 36.6 MB ਡਾਊਨਲੋਡ। HF ਸੋਧ ਅਤੇ ਇਹ ਚੈੱਕਸਮ
`models/manifest.json` ਵਿੱਚ ਪਿੰਨ ਕਰੋ; ਹਰ ਮੈਨੀਫੈਸਟ ਅੱਪਡੇਟ ਉੱਤੇ ਮੁੜ ਜਾਂਚੋ।

_ਇਹ ਅਨੁਵਾਦ ਮੁੱਢਲਾ/ਮਸ਼ੀਨ-ਅਨੁਵਾਦਿਤ ਹੈ; ਇਸ ਨੂੰ ਬਿਹਤਰ ਬਣਾਉਣ ਲਈ ਯੋਗਦਾਨ ਦਾ ਸਵਾਗਤ ਹੈ।_
