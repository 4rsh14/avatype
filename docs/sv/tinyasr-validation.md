# Validering av TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API-version 10, noll beroenden, edition 2024.
Byggd med rustc 1.101.0: `cargo build --release --features c-api` på
29,5 s, `libtinyasr.a` 29 MB. Används också direkt som ett
Rust-sökvägsberoende.

## API så som det verifierats från källkoden

- Ljud: mono f32 [-1,1] vid 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` strömmar .tzf-filen
  från disk; `Models::load(Files{asr, vad})` från byte. Värden måste
  gunzippa `.tzf.gz`.
- Exakt ett språk per igenkänning (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); välj med tinylid
  (`lid::Model::detect(audio, &models.langs())`) när det är okänt.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` är en iterator av `Vec<Word>`-delar.
- `Word { text, start, end, join }` — interpunktion ingår,
  tidsstämplar i s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)`
  (ordboksbias), `set_para(tinypar)` för stycken,
  `Options { beam, low_cpu, .. }`.
- Strömmande chunk 320 ms för en-fa. `langs()` = ["en", "fa"].

## Uppmätt (syntetiskt rent tal: Piper fa_IR-ganji / en_US-lessac)

| | Persiska 8,19 s | Engelska 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Filpassage, 4 trådar | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Filpassage, 1 tråd | 362 ms, RTF 0,044 | — |
| Strömning (burst-push) | 3,18 s, RTF 0,39, 23 delresultat | 2,04 s, RTF 0,30, 20 delresultat |
| Modellinläsning | 0,33–0,87 s | |
| RSS efter inläsning | ~50 MB | |
| RSS under/efter ASR+LID | 79–95 MB | |

Transkriptionen var ordperfekt på båda proverna, inklusive persisk
ZWNJ (می‌خواهم), interpunktion och versalisering. Förbehåll: syntetiskt
TTS-tal är lättare än verkligt mikrofontal; noggrannheten på verkliga
fa/en-inspelningar och på fysisk Android-/skrivbordshårdvara återstår
att mäta.

RSS är högre än uppströms påstående om ~46 MB när VAD + LID +
körningsbuffertar räknas in; budgetera ~100 MB topp på skrivbordet,
mät igen på Android.

## Modellfiler (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fil | Byte | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30 111 631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1 936 861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3 877 996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714 826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standardinstallation fa+en ≈ 36,6 MB nedladdning totalt. Nåla fast
HF-revisionen och dessa kontrollsummor i `models/manifest.json`;
verifiera igen vid varje manifestuppdatering.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*
