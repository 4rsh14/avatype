# Валидација TinyASR-а (2026-12-28, Linux x86_64 VM, 4 vCPU)

Мотор: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, верзија API-ја 10, нула зависности, издање 2024. Изграђено са rustc 1.101.0: `cargo build --release --features c-api` за 29.5 s, `libtinyasr.a` 29 MB. Коришћено и директно као Rust зависност по путањи.

## API како је проверен из изворног кода

- Звук: моно f32 [-1,1] на 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` стримује .tzf са диска; `Models::load(Files{asr, vad})` из бајтова. Домаћин мора да распакује `.tzf.gz` (gunzip).
- Тачно један језик по препознавању (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); бирати помоћу tinylid-а (`lid::Model::detect(audio, &models.langs())`) када је непознат.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` је итератор делова `Vec<Word>`.
- `Word { text, start, end, join }` — интерпункција укључена, временске ознаке у s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (пристрасност речника), `set_para(tinypar)` за пасусе, `Options { beam, low_cpu, .. }`.
- Део за стримовање 320 ms за en-fa. `langs()` = ["en", "fa"].

## Измерено (синтетички чист говор: Piper fa_IR-ganji / en_US-lessac)

| | Персијски 8.19 s | Енглески 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Пролаз кроз датотеку, 4 нити | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Пролаз кроз датотеку, 1 нит | 362 ms, RTF 0.044 | — |
| Стримовање (гурање у налетима) | 3.18 s, RTF 0.39, 23 делимична резултата | 2.04 s, RTF 0.30, 20 делимичних резултата |
| Учитавање модела | 0.33–0.87 s | |
| RSS после учитавања | ~50 MB | |
| RSS током/после ASR+LID | 79–95 MB | |

Транскрипција је била савршена по речима на оба узорка, укључујући персијски ZWNJ (می‌خواهم), интерпункцију и велика слова. Упозорење: синтетички TTS говор је лакши од говора са правог микрофона; тачност на правим fa/en снимцима и на физичком Android/десктоп хардверу тек треба измерити.

RSS је виши од узводне тврдње од ~46 MB када се укључе VAD + LID + бафери за извршавање; планирати ~100 MB вршно на десктопу, поново измерити на Android-у.

## Датотеке модела (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Датотека | Бајтови | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Подразумевана fa+en инсталација ≈ 36.6 MB укупног преузимања. Фиксирати HF ревизију и ове контролне збирове у `models/manifest.json`; поново проверавати при сваком повећању верзије манифеста.

_Овај превод је почетни/машински превод и побољшања су добродошла._
