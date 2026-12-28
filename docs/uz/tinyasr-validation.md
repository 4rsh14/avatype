# TinyASR validatsiyasi (2026-12-28, Linux x86_64 VM, 4 vCPU)

Dvigatel: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, kreyt `tinyasr` 0.1.0, API versiyasi 10, bogʻliqliklar yoʻq, edition 2024. rustc 1.101.0 bilan yigʻilgan: `cargo build --release --features c-api` 29.5 s da, `libtinyasr.a` 29 MB. Shuningdek, Rust yoʻl bogʻliqligi (path dependency) sifatida bevosita ishlatilgan.

## Manbadan tekshirilgan API

- Audio: 16 kHz da mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf ni diskdan oqimlaydi; `Models::load(Files{asr, vad})` baytlardan. Xost `.tzf.gz` ni gunzip qilishi kerak.
- Har bir tanishda aniq bitta til (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); nomaʼlum boʻlganda tinylid bilan tanlang (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` — `Vec<Word>` boʻlaklari iteratori.
- `Word { text, start, end, join }` — tinish belgilari kiritilgan, vaqt belgilari s da.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (lugʻat moyilligi), abzaslar uchun `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa uchun oqim boʻlagi 320 ms. `langs()` = ["en", "fa"].

## Oʻlchangan (sintetik toza nutq: Piper fa_IR-ganji / en_US-lessac)

| | Fors tili 8.19 s | Ingliz tili 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Fayl oʻtishi, 4 oqim | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Fayl oʻtishi, 1 oqim | 362 ms, RTF 0.044 | — |
| Oqim (portlash bilan yuborish, burst push) | 3.18 s, RTF 0.39, 23 oraliq natija | 2.04 s, RTF 0.30, 20 oraliq natija |
| Model yuklanishi | 0.33–0.87 s | |
| Yuklangandan keyin RSS | ~50 MB | |
| ASR+LID davomida/keyin RSS | 79–95 MB | |

Transkripsiya ikkala namunada ham soʻzma-soʻz toʻgʻri edi, fors ZWNJ (می‌خواهم), tinish belgilari va bosh harflar bilan birga. Eslatma: sintetik TTS nutqi real mikrofon nutqidan osonroq; real fa/en yozuvlarida va jismoniy Android/ish stoli apparatida aniqlik hali oʻlchanishi kerak.

VAD + LID + ish vaqti buferlari kiritilgandan keyin RSS yuqori oqimning ~46 MB daʼvosidan yuqori; ish stolida ~100 MB eng yuqori qiymatga byudjet ajrating, Androidda yana oʻlchang.

## Model fayllari (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fayl | Baytlar | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standart fa+en oʻrnatish ≈ jami 36.6 MB yuklab olish. HF reviziyasini va ushbu nazorat summalarini `models/manifest.json` ga qotiring; har bir manifest yangilanishida qayta tekshiring.

_Bu dastlabki/mashina tarjimasi; uni yaxshilash boʻyicha takliflar mamnuniyat bilan qabul qilinadi._
