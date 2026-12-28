# TinyASR валидациясы (2026-12-28, Linux x86_64 VM, 4 vCPU)

Қозғалтқыш: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API нұсқасы 10, нөл тәуелділік, 2024 басылым. rustc 1.101.0-мен құрылды: `cargo build --release --features c-api` 29.5 s ішінде, `libtinyasr.a` 29 MB. Сондай-ақ Rust жол тәуелділігі ретінде тікелей пайдаланылды.

## Бастапқы кодтан тексерілген API

- Аудио: 16 kHz-та mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf-ны дискіден ағындайды; `Models::load(Files{asr, vad})` байттардан. Хост `.tzf.gz`-ны ашуы керек.
- Әр тануға дәл бір тіл (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); белгісіз болғанда tinylid-мен таңдаңыз (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` — `Vec<Word>` бөліктерінің итераторы.
- `Word { text, start, end, join }` — тыныс белгілері кіреді, уақыт белгілері s ішінде.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (сөздік бейімділігі), абзацтар үшін `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa үшін ағын бөлігі 320 ms. `langs()` = ["en", "fa"].

## Өлшенді (синтетикалық таза сөйлеу: Piper fa_IR-ganji / en_US-lessac)

| | Парсы 8.19 s | Ағылшын 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Файл өтуі, 4 ағын | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Файл өтуі, 1 ағын | 362 ms, RTF 0.044 | — |
| Ағын (жарылыс итеру) | 3.18 s, RTF 0.39, 23 аралық | 2.04 s, RTF 0.30, 20 аралық |
| Модель жүктеу | 0.33–0.87 s | |
| Жүктеуден кейінгі RSS | ~50 MB | |
| ASR+LID кезінде/кейін RSS | 79–95 MB | |

Транскрипция екі үлгіде де сөзбе-сөз мінсіз болды, парсы ZWNJ (می‌خواهم), тыныс белгілері және бас әріптерді қоса. Ескерту: синтетикалық TTS сөйлеуі нақты микрофон сөйлеуінен оңай; нақты fa/en жазбаларындағы және физикалық Android/жұмыс үстелі жабдығындағы дәлдік әлі өлшенуі керек.

VAD + LID + орындалу буферлері қосылғаннан кейін RSS жоғары ағынның ~46 MB мәлімдемесінен жоғары; жұмыс үстелінде ~100 MB шың бюджеттеңіз, Android-да қайта өлшеңіз.

## Модель файлдары (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байт | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Әдепкі fa+en орнату ≈ барлығы 36.6 MB жүктеу. HF ревизиясын және осы бақылау сомаларын `models/manifest.json` ішіне бекітіңіз; әр манифест жаңартуында қайта тексеріңіз.

_Бұл бастапқы/машиналық аударма және оны жақсарту қош келдіңіз._
