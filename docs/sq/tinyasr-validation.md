# Vlerësimi i TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Motori: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, versioni i API-së 10, zero varësi, edicioni
2024. Ndërtuar me rustc 1.101.0:
`cargo build --release --features c-api` në 29.5 s, `libtinyasr.a`
29 MB. Përdorur gjithashtu drejtpërdrejt si varësi rruge (path) Rust.

## API-ja siç u verifikua nga kodi burimor

- Audio: mono f32 [-1,1] në 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` e transmeton .tzf nga
  disku; `Models::load(Files{asr, vad})` nga bajtet. Pritësi duhet ta
  bëjë gunzip `.tzf.gz`.
- Pikërisht një gjuhë për çdo njohje
  (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); zgjidhni me tinylid
  (`lid::Model::detect(audio, &models.langs())`) kur është e panjohur.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` është një iterator pjesësh `Vec<Word>`.
- `Word { text, start, end, join }` — pikësimi i përfshirë, vulat
  kohore në s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (anësi
  fjalori), `set_para(tinypar)` për paragrafë,
  `Options { beam, low_cpu, .. }`.
- Copë transmetimi 320 ms për en-fa. `langs()` = ["en", "fa"].

## Të maturat (të folur sintetik i pastër: Piper fa_IR-ganji / en_US-lessac)

| | Persisht 8.19 s | Anglisht 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Kalimi i skedarit, 4 fije | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Kalimi i skedarit, 1 fije | 362 ms, RTF 0.044 | — |
| Transmetimi (dërgim në shpërthim) | 3.18 s, RTF 0.39, 23 rezultate të pjesshme | 2.04 s, RTF 0.30, 20 rezultate të pjesshme |
| Ngarkimi i modelit | 0.33–0.87 s | |
| RSS pas ngarkimit | ~50 MB | |
| RSS gjatë/pas ASR+LID | 79–95 MB | |

Transkriptimi ishte pa asnjë gabim fjale në të dy mostrat, përfshirë
ZWNJ-në persiane (می‌خواهم), pikësimin dhe shkronjat e mëdha.
Paralajmërim: të folurit sintetik TTS është më i lehtë se të folurit me
mikrofon real; saktësia në regjistrime reale fa/en dhe në harduer
fizik Android/desktop ende duhet matur.

RSS është më e lartë se pretendimi ~46 MB i rrjedhës së sipërme sapo
përfshihen VAD + LID + buferët e runtime-it; buxhetoni ~100 MB
maksimale në desktop, mateni përsëri në Android.

## Skedarët e modelit (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Skedari | Bajtë | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Instalimi i parazgjedhur fa+en ≈ 36.6 MB shkarkim gjithsej. Fiksoni
rishikimin e HF dhe këto checksum-e në `models/manifest.json`;
riverifikojini në çdo përditësim të manifestit.

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._
