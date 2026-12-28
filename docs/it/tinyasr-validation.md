# Validazione di TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Motore: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, versione API 10, zero dipendenze, edizione 2024.
Compilato con rustc 1.101.0: `cargo build --release --features c-api` in 29.5 s,
`libtinyasr.a` 29 MB. Usato anche direttamente come dipendenza path Rust.

## API come verificata dal sorgente

- Audio: mono f32 [-1,1] a 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` carica in streaming il .tzf dal disco;
  `Models::load(Files{asr, vad})` dai byte. L'host deve decomprimere `.tzf.gz` con gunzip.
- Esattamente una lingua per riconoscimento (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); scegliere con tinylid
  (`lid::Model::detect(audio, &models.langs())`) quando è sconosciuta.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` è un iteratore di pezzi `Vec<Word>`.
- `Word { text, start, end, join }` — punteggiatura inclusa, timestamp in s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (bias del dizionario),
  `set_para(tinypar)` per i paragrafi, `Options { beam, low_cpu, .. }`.
- Chunk di streaming di 320 ms per en-fa. `langs()` = ["en", "fa"].

## Misurato (parlato sintetico pulito: Piper fa_IR-ganji / en_US-lessac)

| | Persiano 8.19 s | Inglese 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Passaggio su file, 4 thread | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Passaggio su file, 1 thread | 362 ms, RTF 0.044 | — |
| Streaming (push a raffica) | 3.18 s, RTF 0.39, 23 parziali | 2.04 s, RTF 0.30, 20 parziali |
| Caricamento del modello | 0.33–0.87 s | |
| RSS dopo il caricamento | ~50 MB | |
| RSS durante/dopo ASR+LID | 79–95 MB | |

La trascrizione è stata perfetta parola per parola su entrambi i campioni, incluso lo ZWNJ
persiano (می‌خواهم), la punteggiatura e le maiuscole. Avvertenza: il parlato TTS sintetico è
più facile del parlato da microfono reale; la precisione su registrazioni fa/en reali e
su hardware Android/desktop fisico è ancora da misurare.

L'RSS è più alto dell'affermazione a monte di ~46 MB una volta inclusi VAD + LID + buffer di
runtime; prevedere ~100 MB di picco su desktop, misurare di nuovo su Android.

## File dei modelli (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| File | Byte | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Installazione predefinita fa+en ≈ 36.6 MB di download totale. Fissare la revisione HF e
questi checksum in `models/manifest.json`; riverificare a ogni aggiornamento del manifest.

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._
