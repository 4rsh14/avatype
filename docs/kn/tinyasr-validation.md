# TinyASR ಮೌಲ್ಯೀಕರಣ (2026-12-28, Linux x86_64 VM, 4 vCPU)

ಎಂಜಿನ್: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API ಆವೃತ್ತಿ 10, ಶೂನ್ಯ ಅವಲಂಬನೆಗಳು, edition 2024.
rustc 1.101.0 ನೊಂದಿಗೆ ನಿರ್ಮಿಸಲಾಗಿದೆ: 29.5 s ನಲ್ಲಿ
`cargo build --release --features c-api`, `libtinyasr.a` 29 MB.
Rust ಪಥ ಅವಲಂಬನೆಯಾಗಿ ನೇರವಾಗಿಯೂ ಬಳಸಲಾಗಿದೆ.

## ಮೂಲದಿಂದ ಪರಿಶೀಲಿಸಿದ API

- ಆಡಿಯೋ: 16 kHz ನಲ್ಲಿ mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf ಅನ್ನು ಡಿಸ್ಕ್‌ನಿಂದ
  ಸ್ಟ್ರೀಮ್ ಮಾಡುತ್ತದೆ; `Models::load(Files{asr, vad})` ಬೈಟ್‌ಗಳಿಂದ.
  ಹೋಸ್ಟ್ `.tzf.gz` ಅನ್ನು gunzip ಮಾಡಬೇಕು.
- ಪ್ರತಿ ಗುರುತಿಸುವಿಕೆಗೆ ನಿಖರವಾಗಿ ಒಂದು ಭಾಷೆ
  (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); ಅಜ್ಞಾತವಾಗಿದ್ದಾಗ
  tinylid ನೊಂದಿಗೆ ಆರಿಸಿ (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` ಎಂಬುದು `Vec<Word>` ತುಣುಕುಗಳ
  ಇಟರೇಟರ್ ಆಗಿದೆ.
- `Word { text, start, end, join }` — ವಿರಾಮಚಿಹ್ನೆ ಸೇರಿದೆ,
  ಟೈಮ್‌ಸ್ಟ್ಯಾಂಪ್‌ಗಳು s ನಲ್ಲಿ.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (ನಿಘಂಟು
  ಪಕ್ಷಪಾತ), ಪ್ಯಾರಾಗ್ರಾಫ್‌ಗಳಿಗಾಗಿ `set_para(tinypar)`,
  `Options { beam, low_cpu, .. }`.
- en-fa ಗಾಗಿ ಸ್ಟ್ರೀಮಿಂಗ್ ಚಂಕ್ 320 ms. `langs()` = ["en", "fa"].

## ಅಳೆಯಲಾಗಿದೆ (ಸಂಶ್ಲೇಷಿತ ಸ್ಪಷ್ಟ ಮಾತು: Piper fa_IR-ganji / en_US-lessac)

| | ಪರ್ಷಿಯನ್ 8.19 s | ಇಂಗ್ಲಿಷ್ 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ಫೈಲ್ ಪಾಸ್, 4 ಥ್ರೆಡ್‌ಗಳು | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ಫೈಲ್ ಪಾಸ್, 1 ಥ್ರೆಡ್ | 362 ms, RTF 0.044 | — |
| ಸ್ಟ್ರೀಮಿಂಗ್ (ಬರ್ಸ್ಟ್ ಪುಶ್) | 3.18 s, RTF 0.39, 23 ಭಾಗಶಃಗಳು | 2.04 s, RTF 0.30, 20 ಭಾಗಶಃಗಳು |
| ಮಾದರಿ ಲೋಡ್ | 0.33–0.87 s | |
| ಲೋಡ್ ನಂತರ RSS | ~50 MB | |
| ASR+LID ಸಮಯದಲ್ಲಿ/ನಂತರ RSS | 79–95 MB | |

ಎರಡೂ ಮಾದರಿಗಳಲ್ಲಿ ಪ್ರತಿಲೇಖನ ಪದ-ಪರಿಪೂರ್ಣವಾಗಿತ್ತು, ಪರ್ಷಿಯನ್ ZWNJ
(می‌خواهم), ವಿರಾಮಚಿಹ್ನೆ ಮತ್ತು ಕ್ಯಾಪಿಟಲೈಸೇಶನ್ ಸೇರಿದಂತೆ. ಎಚ್ಚರಿಕೆ:
ಸಂಶ್ಲೇಷಿತ TTS ಮಾತು ನೈಜ ಮೈಕ್ರೋಫೋನ್ ಮಾತಿಗಿಂತ ಸುಲಭ; ನೈಜ fa/en
ರೆಕಾರ್ಡಿಂಗ್‌ಗಳಲ್ಲಿ ಮತ್ತು ಭೌತಿಕ Android/ಡೆಸ್ಕ್‌ಟಾಪ್ ಹಾರ್ಡ್‌ವೇರ್‌ನಲ್ಲಿ
ನಿಖರತೆ ಇನ್ನೂ ಅಳೆಯಬೇಕಿದೆ.

VAD + LID + ರನ್‌ಟೈಮ್ ಬಫರ್‌ಗಳನ್ನು ಸೇರಿಸಿದ ನಂತರ RSS ಅಪ್‌ಸ್ಟ್ರೀಮ್‌ನ
~46 MB ಹಕ್ಕಿಗಿಂತ ಹೆಚ್ಚಾಗಿದೆ; ಡೆಸ್ಕ್‌ಟಾಪ್‌ನಲ್ಲಿ ~100 MB ಗರಿಷ್ಠ
ಬಜೆಟ್ ಮಾಡಿ, Android ನಲ್ಲಿ ಮತ್ತೆ ಅಳೆಯಿರಿ.

## ಮಾದರಿ ಫೈಲ್‌ಗಳು (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ಫೈಲ್ | ಬೈಟ್‌ಗಳು | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ಪೂರ್ವನಿಯೋಜಿತ fa+en ಸ್ಥಾಪನೆ ≈ ಒಟ್ಟು 36.6 MB ಡೌನ್‌ಲೋಡ್. HF
ಪರಿಷ್ಕರಣೆ ಮತ್ತು ಈ ಚೆಕ್‌ಸಮ್‌ಗಳನ್ನು `models/manifest.json` ನಲ್ಲಿ
ಪಿನ್ ಮಾಡಿ; ಪ್ರತಿ ಮ್ಯಾನಿಫೆಸ್ಟ್ ಹೆಚ್ಚಳದಲ್ಲೂ ಮರು-ಪರಿಶೀಲಿಸಿ.

_ಈ ಅನುವಾದವು ಪ್ರಾಥಮಿಕ/ಯಂತ್ರ ಅನುವಾದವಾಗಿದೆ; ಇದನ್ನು ಸುಧಾರಿಸಲು ಕೊಡುಗೆಗಳನ್ನು ಸ್ವಾಗತಿಸಲಾಗುತ್ತದೆ._
