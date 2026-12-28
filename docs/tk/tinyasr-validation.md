# TinyASR barlagy (2026-12-28, Linux x86_64 VM, 4 vCPU)

Hereketlendiriji: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, kreýt `tinyasr` 0.1.0, API wersiýasy 10, garaşsyz, neşir 2024. rustc 1.101.0 bilen guruldy: `cargo build --release --features c-api` 29.5 s-de, `libtinyasr.a` 29 MB. Rust ýol garaşlylygy hökmünde göni hem ulanyldy.

## Çeşmeden barlanan API

- Ses: 16 kHz-da mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf-i diskden akymlaýar; `Models::load(Files{asr, vad})` baýtlardan. Host `.tzf.gz`-i gunzip etmeli.
- Her tanama üçin takyk bir dil (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); näbelli bolanda tinylid bilen saýlaň (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` `Vec<Word>` bölekleriniň iteratory.
- `Word { text, start, end, join }` — dyngy goşulan, wagt bellikleri sekuntda.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (sözlük ýykgynlygy), abzaslar üçin `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa üçin akym bölegi 320 ms. `langs()` = ["en", "fa"].

## Ölçeldi (emeli arassa gepleşik: Piper fa_IR-ganji / en_US-lessac)

| | Pars 8.19 s | Iňlis 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Faýl geçişi, 4 sapak | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Faýl geçişi, 1 sapak | 362 ms, RTF 0.044 | — |
| Akym (partlama itekleme) | 3.18 s, RTF 0.39, 23 bölek | 2.04 s, RTF 0.30, 20 bölek |
| Model ýükleme | 0.33–0.87 s | |
| Ýüklemeden soň RSS | ~50 MB | |
| ASR+LID dowamynda/soňunda RSS | 79–95 MB | |

Göçürme iki nusgada-da sözme-söz kämildi, pars ZWNJ (می‌خواهم), dyngy we baş harplar bilen. Duýduryş: emeli TTS gepleşigi hakyky mikrofon gepleşiginden aňsat; hakyky fa/en ýazgylarynda we fiziki Android/iş stoly enjamlarynda takyklyk heniz ölçelmeli.

VAD + LID + iş wagty buferleri goşulanda RSS ýokary akymyň ~46 MB talabyndan ýokary; iş stolynda ~100 MB iň ýokary býujet goýuň, Android-de gaýtadan ölçäň.

## Model faýllary (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Faýl | Baýtlar | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Deslapky fa+en gurnamasy ≈ jemi 36.6 MB ýükleme. HF rewiziyasyny we bu barlag jemlerini `models/manifest.json`-da berkidiň; her manifest ýokarlanmasynda gaýtadan barlaň.

_Bu ilkin/maşyn terjimesidir; gowulandyrmalar hoş garşylanýar._
