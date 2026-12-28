# Тасдиқи TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Муҳаррик: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
крейти `tinyasr` 0.1.0, версияи API 10, сифр вобастагӣ, нашри 2024.
Бо rustc 1.101.0 сохта шуд: `cargo build --release --features c-api` дар 29.5 s,
`libtinyasr.a` 29 MB. Ҳамчунин мустақиман ҳамчун вобастагии роҳи Rust истифода шуд.

## API, тавре ки аз сарчашма тасдиқ шуд

- Садо: моно f32 [-1,1] дар 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf-ро аз диск ҷорӣ мекунад;
  `Models::load(Files{asr, vad})` аз байтҳо. Хост бояд `.tzf.gz`-ро gunzip кунад.
- Дақиқан як забон барои ҳар шинохтан (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); вақте номаълум аст, бо tinylid
  интихоб кунед (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` итератори қисмҳои `Vec<Word>` аст.
- `Word { text, start, end, join }` — аломатҳои китобат дохил, тамғаҳои вақт дар s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (тарафдории луғат),
  `set_para(tinypar)` барои абзацҳо, `Options { beam, low_cpu, .. }`.
- Қисми ҷорӣ 320 ms барои en-fa. `langs()` = ["en", "fa"].

## Ченшуда (нутқи тозаи синтетикӣ: Piper fa_IR-ganji / en_US-lessac)

| | Форсӣ 8.19 s | Англисӣ 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Гузариши файл, 4 ришта | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Гузариши файл, 1 ришта | 362 ms, RTF 0.044 | — |
| Ҷорӣ (фишори таркишӣ) | 3.18 s, RTF 0.39, 23 қисмӣ | 2.04 s, RTF 0.30, 20 қисмӣ |
| Боркунии модел | 0.33–0.87 s | |
| RSS пас аз боркунӣ | ~50 MB | |
| RSS ҳангоми/пас аз ASR+LID | 79–95 MB | |

Транскрипт дар ҳар ду намуна бехато буд, аз ҷумла ZWNJ-и форсӣ
(می‌خواهم), аломатҳои китобат ва ҳарфи калон. Эҳтиёт: нутқи синтетикии TTS
аз нутқи микрофони воқеӣ осонтар аст; дақиқӣ дар сабтҳои воқеии fa/en ва
дар сахтафзори воқеии Android/мизикорӣ ҳанӯз бояд чен карда шавад.

RSS аз даъвои ~46 MB-и болоӣ баландтар аст, вақте VAD + LID + буферҳои иҷро
дохил мешаванд; ~100 MB ҳадди аксарро дар мизикорӣ буҷет кунед, дар Android
дубора чен кунед.

## Файлҳои модел (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байтҳо | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Насби пешфарзи fa+en ≈ ҷамъ 36.6 MB зеркашӣ. Ревизияи HF ва ин чексуммаҳоро
дар `models/manifest.json` собит кунед; ҳангоми ҳар баландкунии манифест дубора
тасдиқ кунед.

---

_Ин тарҷумаи аввалӣ/мошинӣ аст; беҳтар кардани он хуш омадед._
