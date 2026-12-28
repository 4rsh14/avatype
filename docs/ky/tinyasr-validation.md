# TinyASR валидациясы (2026-12-28, Linux x86_64 VM, 4 vCPU)

Кыймылдаткыч: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API версиясы 10, нөл көз карандылык, 2024 басылышы. rustc 1.101.0 менен курулду: `cargo build --release --features c-api` 29.5 s ичинде, `libtinyasr.a` 29 MB. Ошондой эле Rust жол көз карандылыгы катары түздөн-түз колдонулду.

## Баштапкы коддон текшерилген API

- Аудио: 16 kHz-та mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf-ны дисктен агымдайт; `Models::load(Files{asr, vad})` байттардан. Хост `.tzf.gz`-ны ачышы керек.
- Ар бир таанууга так бир тил (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); белгисиз болгондо tinylid менен тандаңыз (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` — `Vec<Word>` бөлүктөрүнүн итератору.
- `Word { text, start, end, join }` — тыныш белгилери кирет, убакыт белгилери s ичинде.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (сөздүк калыстыгы), абзацтар үчүн `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa үчүн агым бөлүгү 320 ms. `langs()` = ["en", "fa"].

## Өлчөндү (синтетикалык таза сүйлөө: Piper fa_IR-ganji / en_US-lessac)

| | Фарсы 8.19 s | Англис 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Файл өтүү, 4 агым | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Файл өтүү, 1 агым | 362 ms, RTF 0.044 | — |
| Агым (жарылуу түртүү) | 3.18 s, RTF 0.39, 23 аралык | 2.04 s, RTF 0.30, 20 аралык |
| Модель жүктөө | 0.33–0.87 s | |
| Жүктөөдөн кийинки RSS | ~50 MB | |
| ASR+LID учурунда/кийин RSS | 79–95 MB | |

Транскрипция эки үлгүдө тең сөзме-сөз мыкты болду, фарсы ZWNJ (می‌خواهم), тыныш белгилери жана баш тамгаларды кошо. Эскертүү: синтетикалык TTS сүйлөөсү чыныгы микрофон сүйлөөсүнөн жеңил; чыныгы fa/en жазууларындагы жана физикалык Android/иш такта жабдыгындагы тактык дагы өлчөнүшү керек.

VAD + LID + аткаруу буферлери кошулгандан кийин RSS жогорку агымдын ~46 MB билдирүүсүнөн жогору; иш тактада ~100 MB чоку бюджеттеңиз, Android-да кайра өлчөңүз.

## Модель файлдары (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байт | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Демейки fa+en орнотуу ≈ бардыгы 36.6 MB жүктөө. HF ревизиясын жана бул текшерүү суммаларын `models/manifest.json` ичине бекитиңиз; ар бир манифест жаңыртуусунда кайра текшериңиз.

_Бул баштапкы/машиналык котормо жана аны жакшыртуу кош келиңиз._
