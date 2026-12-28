# Validering af TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API-version 10, nul afhængigheder, edition
2024. Bygget med rustc 1.101.0: `cargo build --release --features c-api`
på 29,5 s, `libtinyasr.a` 29 MB. Bruges også direkte som en Rust-
stiafhængighed.

## API, som det er verificeret fra kildekoden

- Lyd: mono f32 [-1,1] ved 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` streamer .tzf-filen fra
  disk; `Models::load(Files{asr, vad})` fra byte. Værten skal gunzippe
  `.tzf.gz`.
- Præcis ét sprog pr. genkendelse (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); vælg med tinylid
  (`lid::Model::detect(audio, &models.langs())`), når det er ukendt.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` er en iterator af `Vec<Word>`-stykker.
- `Word { text, start, end, join }` — tegnsætning inkluderet,
  tidsstempler i s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)`
  (ordbogs-bias), `set_para(tinypar)` til afsnit,
  `Options { beam, low_cpu, .. }`.
- Streamende chunk 320 ms til en-fa. `langs()` = ["en", "fa"].

## Målt (syntetisk ren tale: Piper fa_IR-ganji / en_US-lessac)

| | Persisk 8,19 s | Engelsk 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Filgennemgang, 4 tråde | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Filgennemgang, 1 tråd | 362 ms, RTF 0,044 | — |
| Streaming (burst-push) | 3,18 s, RTF 0,39, 23 delresultater | 2,04 s, RTF 0,30, 20 delresultater |
| Modelindlæsning | 0,33–0,87 s | |
| RSS efter indlæsning | ~50 MB | |
| RSS under/efter ASR+LID | 79–95 MB | |

Transskriptionen var ordperfekt på begge prøver, inklusive persisk
ZWNJ (می‌خواهم), tegnsætning og stort begyndelsesbogstav. Forbehold:
syntetisk TTS-tale er lettere end ægte mikrofotale; nøjagtigheden på
ægte fa/en-optagelser og på fysisk Android-/skrivebordshardware
udestår at måle.

RSS er højere end påstanden opstrøms om ~46 MB, når VAD + LID +
kørselsbuffere regnes med; budgetter ~100 MB top på skrivebordet, mål
igen på Android.

## Modelfiler (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fil | Byte | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30 111 631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1 936 861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3 877 996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714 826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standardinstallation fa+en ≈ 36,6 MB download i alt. Lås
HF-revisionen og disse kontrolsummer fast i `models/manifest.json`;
verificer igen ved hver manifestopdatering.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*
