# TinyASR валидацияһы (2026-12-28, Linux x86_64 VM, 4 vCPU)

Двигатель: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API версияһы 10, нуль бәйлелек, 2024 баҫылышы. rustc 1.101.0 менән төҙөлдө: `cargo build --release --features c-api` 29.5 s эсендә, `libtinyasr.a` 29 MB. Шулай уҡ Rust юл бәйлелеге булараҡ туранан-тура ҡулланылды.

## Башлапҡы кодтан тикшерелгән API

- Аудио: 16 kHz-та mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf-ны дисктан ағымлай; `Models::load(Files{asr, vad})` байттарҙан. Хост `.tzf.gz`-ны асырға тейеш.
- Һәр таныуға теүәл бер тел (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); билдәһеҙ булғанда tinylid менән һайлағыҙ (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` — `Vec<Word>` өлөштәренең итераторы.
- `Word { text, start, end, join }` — тыныш билдәләре керә, ваҡыт билдәләре s эсендә.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (һүҙлек яҡлылығы), абзацтар өсөн `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa өсөн ағым өлөшө 320 ms. `langs()` = ["en", "fa"].

## Үлсәнде (синтетик таҙа һөйләү: Piper fa_IR-ganji / en_US-lessac)

| | Фарсы 8.19 s | Инглиз 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Файл үтеү, 4 ағым | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Файл үтеү, 1 ағым | 362 ms, RTF 0.044 | — |
| Ағым (шартлау этеү) | 3.18 s, RTF 0.39, 23 аралаш | 2.04 s, RTF 0.30, 20 аралаш |
| Модель йөкләү | 0.33–0.87 s | |
| Йөкләүҙән һуң RSS | ~50 MB | |
| ASR+LID ваҡытында/һуң RSS | 79–95 MB | |

Транскрипция ике үрнәктә лә һүҙгә-һүҙ камил булды, фарсы ZWNJ (می‌خواهم), тыныш билдәләре һәм баш хәрефтәрҙе лә индереп. Иҫкәрмә: синтетик TTS һөйләүе ысын микрофон һөйләүенән еңелерәк; ысын fa/en яҙмаларындағы һәм физик Android/эш өҫтәле ҡорамалындағы теүәллек әле үлсәнергә тейеш.

VAD + LID + башҡарыу буферҙары ҡушылғандан һуң RSS юғары ағымдың ~46 MB белдереүенән юғарыраҡ; эш өҫтәлендә ~100 MB сың бюджетләгеҙ, Android-да яңынан үлсәгеҙ.

## Модель файлдары (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байт | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Килешеү fa+en урынлаштырыу ≈ барлығы 36.6 MB йөкләү. HF ревизияһын һәм был тикшереү суммаларын `models/manifest.json` эсенә беркетегеҙ; һәр манифест яңартыуында яңынан тикшерегеҙ.

_Был башлапҡы/машина тәржемәһе һәм уны яҡшыртыу хуш киләһегеҙ._
