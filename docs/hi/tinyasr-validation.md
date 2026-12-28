# TinyASR सत्यापन (2026-12-28, Linux x86_64 VM, 4 vCPU)

इंजन: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API संस्करण 10, शून्य निर्भरताएँ, edition 2024।
rustc 1.101.0 के साथ बिल्ड किया गया: `cargo build --release --features c-api` 29.5 s में,
`libtinyasr.a` 29 MB। Rust पाथ निर्भरता के रूप में सीधे भी उपयोग किया गया।

## सोर्स से सत्यापित API

- ऑडियो: 16 kHz पर मोनो f32 [-1,1] (`SAMPLE_RATE`)।
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf को डिस्क से स्ट्रीम करता है;
  `Models::load(Files{asr, vad})` बाइट्स से। होस्ट को `.tzf.gz` गनज़िप करना होगा।
- प्रति पहचान ठीक एक भाषा (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); अज्ञात होने पर tinylid
  (`lid::Model::detect(audio, &models.langs())`) से चुनें।
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`। `Transcription` `Vec<Word>` टुकड़ों का इटरेटर है।
- `Word { text, start, end, join }` — विराम-चिह्न शामिल, टाइमस्टैम्प s में।
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (शब्दकोश बायस),
  पैराग्राफ़ के लिए `set_para(tinypar)`, `Options { beam, low_cpu, .. }`।
- en-fa के लिए स्ट्रीमिंग चंक 320 ms। `langs()` = ["en", "fa"]।

## मापा गया (सिंथेटिक साफ़ वाणी: Piper fa_IR-ganji / en_US-lessac)

| | फ़ारसी 8.19 s | अंग्रेज़ी 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| फ़ाइल पास, 4 थ्रेड | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| फ़ाइल पास, 1 थ्रेड | 362 ms, RTF 0.044 | — |
| स्ट्रीमिंग (बर्स्ट पुश) | 3.18 s, RTF 0.39, 23 पार्शियल | 2.04 s, RTF 0.30, 20 पार्शियल |
| मॉडल लोड | 0.33–0.87 s | |
| लोड के बाद RSS | ~50 MB | |
| ASR+LID के दौरान/बाद RSS | 79–95 MB | |

दोनों नमूनों पर ट्रांसक्रिप्शन शब्द-दर-शब्द सही था, जिसमें फ़ारसी ZWNJ
(می‌خواهم), विराम-चिह्न और कैपिटलाइज़ेशन शामिल हैं। चेतावनी: सिंथेटिक TTS वाणी
असली माइक्रोफ़ोन वाणी से आसान होती है; असली fa/en रिकॉर्डिंग पर और
भौतिक Android/डेस्कटॉप हार्डवेयर पर सटीकता अभी मापनी बाकी है।

VAD + LID + रनटाइम बफ़र शामिल करने पर RSS अपस्ट्रीम के ~46 MB दावे से अधिक है;
डेस्कटॉप पर ~100 MB पीक का बजट रखें, Android पर फिर से मापें।

## मॉडल फ़ाइलें (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| फ़ाइल | बाइट्स | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

डिफ़ॉल्ट fa+en इंस्टॉल ≈ कुल 36.6 MB डाउनलोड। HF रिवीज़न और
ये चेकसम `models/manifest.json` में पिन करें; हर मैनिफ़ेस्ट बंप पर पुनः सत्यापित करें।

_यह अनुवाद प्रारंभिक/मशीन-अनूदित है; इसे बेहतर बनाने के योगदान का स्वागत है।_
