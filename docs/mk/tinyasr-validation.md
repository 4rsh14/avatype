# Валидација на TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Мотор: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, верзија на API 10, без зависности, издание 2024.
Изградено со rustc 1.101.0: `cargo build --release --features c-api` за 29.5 s,
`libtinyasr.a` 29 MB. Исто така се користи директно како Rust зависност по патека.

## API како што е проверено од изворниот код

- Аудио: моно f32 [-1,1] на 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` го стримува .tzf од дискот;
  `Models::load(Files{asr, vad})` од бајти. Домаќинот мора да го отпакува `.tzf.gz` со gunzip.
- Точно еден јазик по препознавање (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); изберете со tinylid
  (`lid::Model::detect(audio, &models.langs())`) кога е непознат.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` е итератор на делови `Vec<Word>`.
- `Word { text, start, end, join }` — вклучена интерпункција, временски ознаки во s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (пристрасност од речник),
  `set_para(tinypar)` за пасуси, `Options { beam, low_cpu, .. }`.
- Дел за стриминг од 320 ms за en-fa. `langs()` = ["en", "fa"].

## Измерено (синтетички чист говор: Piper fa_IR-ganji / en_US-lessac)

| | Персиски 8.19 s | Англиски 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Премин преку датотека, 4 нишки | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Премин преку датотека, 1 нишка | 362 ms, RTF 0.044 | — |
| Стриминг (испраќање во бран) | 3.18 s, RTF 0.39, 23 делумни резултати | 2.04 s, RTF 0.30, 20 делумни резултати |
| Вчитување на моделот | 0.33–0.87 s | |
| RSS по вчитувањето | ~50 MB | |
| RSS за време/по ASR+LID | 79–95 MB | |

Транскрипцијата беше без грешка во зборовите кај двата примероци, вклучувајќи го персискиот ZWNJ
(می‌خواهم), интерпункцијата и големите букви. Предупредување: синтетичкиот TTS говор е
полесен од говорот преку вистински микрофон; точноста кај вистински fa/en снимки и
на физички Android/десктоп хардвер сè уште треба да се измери.

RSS е повисок од оригиналното тврдење од ~46 MB кога ќе се вклучат VAD + LID + баферите за извршување;
предвидете ~100 MB врвна потрошувачка на десктоп, измерете повторно на Android.

## Датотеки со модели (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Датотека | Бајти | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Основната fa+en инсталација ≈ вкупно преземање од 36.6 MB. Фиксирајте ја ревизијата на HF и
овие контролни суми во `models/manifest.json`; проверувајте повторно при секое ажурирање на манифестот.

_Овој превод е почетен/машински превод; подобрувањата се добредојдени._
