# TinyASR валидациясе (2026-12-28, Linux x86_64 VM, 4 vCPU)

Двигатель: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API версиясе 10, нуль бәйлелек, 2024 басылышы. rustc 1.101.0 белән төзелде: `cargo build --release --features c-api` 29.5 s эчендә, `libtinyasr.a` 29 MB. Шулай ук Rust юл бәйлелеге буларак турыдан-туры кулланылды.

## Башлангыч кодтан тикшерелгән API

- Аудио: 16 kHz-та mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf-ны дисктан агымлый; `Models::load(Files{asr, vad})` байтлардан. Хост `.tzf.gz`-ны ачарга тиеш.
- Һәр тануга төгәл бер тел (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); билгесез булганда tinylid белән сайлагыз (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` — `Vec<Word>` өлешләренең итераторы.
- `Word { text, start, end, join }` — тыныш билгеләре керә, вакыт билгеләре s эчендә.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (сүзлек яклылыгы), абзацлар өчен `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa өчен агым өлеше 320 ms. `langs()` = ["en", "fa"].

## Үлчәнде (синтетик чиста сөйләү: Piper fa_IR-ganji / en_US-lessac)

| | Фарсы 8.19 s | Инглиз 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Файл үтү, 4 агым | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Файл үтү, 1 агым | 362 ms, RTF 0.044 | — |
| Агым (шартлау этү) | 3.18 s, RTF 0.39, 23 арадаш | 2.04 s, RTF 0.30, 20 арадаш |
| Модель йөкләү | 0.33–0.87 s | |
| Йөкләүдән соң RSS | ~50 MB | |
| ASR+LID вакытында/соң RSS | 79–95 MB | |

Транскрипция ике үрнәктә дә сүзгә-сүз камил булды, фарсы ZWNJ (می‌خواهم), тыныш билгеләре һәм баш хәрефләрне дә кертеп. Искәрмә: синтетик TTS сөйләве чын микрофон сөйләвеннән җиңелрәк; чын fa/en язмаларындагы һәм физик Android/эш өстәле җиһазындагы төгәллек әле үлчәнергә тиеш.

VAD + LID + башкару буферлары кушылганнан соң RSS югары агымның ~46 MB белдерүеннән югарырак; эш өстәлендә ~100 MB чың бюджетләгез, Android-да яңадан үлчәгез.

## Модель файллары (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байт | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Килешү fa+en урнаштыру ≈ барлыгы 36.6 MB йөкләү. HF ревизиясын һәм бу тикшерү суммаларын `models/manifest.json` эченә беркетегез; һәр манифест яңартуында яңадан тикшерегез.

_Бу башлангыч/машина тәрҗемәсе һәм аны яхшырту хуш киләсез._
