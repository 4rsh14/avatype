# Validering av TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API-versjon 10, null avhengigheter, edition
2024. Bygd med rustc 1.101.0: `cargo build --release --features c-api`
på 29,5 s, `libtinyasr.a` 29 MB. Brukes også direkte som en Rust-
stiavhengighet.

## API slik det er verifisert fra kildekoden

- Lyd: mono f32 [-1,1] ved 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` strømmer .tzf-filen fra
  disk; `Models::load(Files{asr, vad})` fra byte. Verten må gunzippe
  `.tzf.gz`.
- Nøyaktig ett språk per gjenkjenning (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); velg med tinylid
  (`lid::Model::detect(audio, &models.langs())`) når det er ukjent.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` er en iterator av `Vec<Word>`-biter.
- `Word { text, start, end, join }` — tegnsetting inkludert,
  tidsstempler i s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)`
  (ordbokbias), `set_para(tinypar)` for avsnitt,
  `Options { beam, low_cpu, .. }`.
- Strømmende chunk 320 ms for en-fa. `langs()` = ["en", "fa"].

## Målt (syntetisk ren tale: Piper fa_IR-ganji / en_US-lessac)

| | Persisk 8,19 s | Engelsk 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Filpassering, 4 tråder | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Filpassering, 1 tråd | 362 ms, RTF 0,044 | — |
| Strømming (burst-push) | 3,18 s, RTF 0,39, 23 delresultater | 2,04 s, RTF 0,30, 20 delresultater |
| Modelllasting | 0,33–0,87 s | |
| RSS etter lasting | ~50 MB | |
| RSS under/etter ASR+LID | 79–95 MB | |

Transkripsjonen var ordperfekt på begge prøvene, inkludert persisk
ZWNJ (می‌خواهم), tegnsetting og stor forbokstav. Forbehold: syntetisk
TTS-tale er lettere enn ekte mikrofotale; nøyaktigheten på ekte
fa/en-opptak og på fysisk Android-/skrivebordsmaskinvare gjenstår å
måle.

RSS er høyere enn påstanden oppstrøms om ~46 MB når VAD + LID +
kjøretidsbuffere regnes med; budsjetter ~100 MB topp på skrivebordet,
mål igjen på Android.

## Modellfiler (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fil | Byte | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30 111 631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1 936 861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3 877 996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714 826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standardinstallasjon fa+en ≈ 36,6 MB nedlasting totalt. Fest
HF-revisjonen og disse sjekksummene i `models/manifest.json`; verifiser
på nytt ved hver manifestoppdatering.

---
*Dette er en første/maskinell oversettelse; forbedringer er velkomne.*
