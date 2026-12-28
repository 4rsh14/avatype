# Валидация на TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Двигател: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API версия 10, без зависимости, издание 2024. Компилиран с rustc 1.101.0: `cargo build --release --features c-api` за 29,5 s, `libtinyasr.a` 29 MB. Използван също директно като Rust path зависимост.

## API, както е проверено от изходния код

- Аудио: моно f32 [-1,1] при 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` предава поточно .tzf от диска; `Models::load(Files{asr, vad})` от байтове. Хостът трябва да разархивира `.tzf.gz` с gunzip.
- Точно един език на разпознаване (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); избирайте с tinylid (`lid::Model::detect(audio, &models.langs())`), когато е неизвестен.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` е итератор от части `Vec<Word>`.
- `Word { text, start, end, join }` — пунктуацията е включена, времевите отметки са в s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (отклонение чрез речник), `set_para(tinypar)` за абзаци, `Options { beam, low_cpu, .. }`.
- Поточен фрагмент 320 ms за en-fa. `langs()` = ["en", "fa"].

## Измерено (синтетична чиста реч: Piper fa_IR-ganji / en_US-lessac)

| | Персийски 8,19 s | Английски 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Проход на файл, 4 нишки | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Проход на файл, 1 нишка | 362 ms, RTF 0,044 | — |
| Поточно (burst push) | 3,18 s, RTF 0,39, 23 частични резултата | 2,04 s, RTF 0,30, 20 частични резултата |
| Зареждане на модела | 0,33–0,87 s | |
| RSS след зареждане | ~50 MB | |
| RSS по време/след ASR+LID | 79–95 MB | |

Транскрипцията беше без грешка в думите и при двата образеца, включително персийски ZWNJ (می‌خواهم), пунктуация и главни букви. Предупреждение: синтетичната TTS реч е по-лесна от речта от реален микрофон; точността при реални fa/en записи и на физически Android/десктоп хардуер все още предстои да се измери.

RSS е по-висок от upstream твърдението за ~46 MB, след като се включат VAD + LID + буферите за изпълнение; предвидете ~100 MB пиково на десктоп, измерете отново на Android.

## Файлове на модела (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байтове | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30 111 631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1 936 861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3 877 996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714 826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Инсталацията по подразбиране fa+en ≈ общо 36,6 MB изтегляне. Фиксирайте ревизията от HF и тези контролни суми в `models/manifest.json`; проверявайте отново при всяко обновяване на манифеста.

_Това е първоначален/машинен превод; подобрения са добре дошли._
