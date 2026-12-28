# TinyASR पडताळणी (2026-12-28, Linux x86_64 VM, 4 vCPU)

इंजिन: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API आवृत्ती 10, शून्य निर्भरता, edition 2024.
rustc 1.101.0 ने बिल्ड केले: `cargo build --release --features c-api` 29.5 s मध्ये,
`libtinyasr.a` 29 MB. Rust पाथ निर्भरता म्हणून थेटही वापरले.

## सोर्सवरून पडताळलेला API

- ऑडिओ: 16 kHz वर मोनो f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf डिस्कवरून स्ट्रीम करते;
  `Models::load(Files{asr, vad})` बाइट्समधून. होस्टने `.tzf.gz` गनझिप केले पाहिजे.
- प्रत्येक ओळखीसाठी नेमकी एक भाषा (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); अज्ञात असताना tinylid
  (`lid::Model::detect(audio, &models.langs())`) ने निवडा.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` हा `Vec<Word>` तुकड्यांचा इटरेटर आहे.
- `Word { text, start, end, join }` — विरामचिन्हे समाविष्ट, टाइमस्टॅम्प s मध्ये.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (शब्दकोश बायस),
  परिच्छेदांसाठी `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa साठी स्ट्रीमिंग चंक 320 ms. `langs()` = ["en", "fa"].

## मोजलेले (सिंथेटिक स्वच्छ वाणी: Piper fa_IR-ganji / en_US-lessac)

| | फारसी 8.19 s | इंग्रजी 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| फाइल पास, 4 थ्रेड | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| फाइल पास, 1 थ्रेड | 362 ms, RTF 0.044 | — |
| स्ट्रीमिंग (बर्स्ट पुश) | 3.18 s, RTF 0.39, 23 पार्शियल | 2.04 s, RTF 0.30, 20 पार्शियल |
| मॉडेल लोड | 0.33–0.87 s | |
| लोडनंतर RSS | ~50 MB | |
| ASR+LID दरम्यान/नंतर RSS | 79–95 MB | |

दोन्ही नमुन्यांवर ट्रान्सक्रिप्शन शब्दशः अचूक होते, ज्यात फारसी ZWNJ
(می‌خواهم), विरामचिन्हे आणि कॅपिटलायझेशन समाविष्ट आहे. सावधगिरी: सिंथेटिक TTS वाणी
खऱ्या मायक्रोफोन वाणीपेक्षा सोपी असते; खऱ्या fa/en रेकॉर्डिंगवर आणि
भौतिक Android/डेस्कटॉप हार्डवेअरवर अचूकता अद्याप मोजायची आहे.

VAD + LID + रनटाइम बफर समाविष्ट केल्यावर RSS अपस्ट्रीमच्या ~46 MB दाव्यापेक्षा जास्त आहे;
डेस्कटॉपवर ~100 MB पीकचे बजेट ठेवा, Android वर पुन्हा मोजा.

## मॉडेल फाइल्स (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| फाइल | बाइट्स | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

डीफॉल्ट fa+en इन्स्टॉल ≈ एकूण 36.6 MB डाउनलोड. HF रिव्हिजन आणि
हे चेकसम `models/manifest.json` मध्ये पिन करा; प्रत्येक मॅनिफेस्ट बंपवर पुन्हा पडताळा.

_हे भाषांतर प्रारंभिक/यंत्र-भाषांतरित आहे; ते सुधारण्याचे योगदान स्वागतार्ह आहे._
