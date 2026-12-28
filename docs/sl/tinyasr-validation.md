# Validacija TinyASR (2026-12-28, navidezni stroj Linux x86_64, 4 vCPU)

Mehanizem: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, zaboj `tinyasr` 0.1.0, različica API 10, nič odvisnosti, izdaja 2024. Zgrajeno z rustc 1.101.0: `cargo build --release --features c-api` v 29.5 s, `libtinyasr.a` 29 MB. Uporabljeno tudi neposredno kot odvisnost poti Rust.

## API, kot je preverjen iz vira

- Zvok: mono f32 [-1,1] pri 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` pretaka .tzf z diska; `Models::load(Files{asr, vad})` iz bajtov. Gostitelj mora razpakirati `.tzf.gz` z gunzip.
- Natanko en jezik na prepoznavanje (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); izberite s tinylid (`lid::Model::detect(audio, &models.langs())`), kadar ni znan.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` je iterator kosov `Vec<Word>`.
- `Word { text, start, end, join }` — ločila vključena, časovni žigi v s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (pristranskost slovarja), `set_para(tinypar)` za odstavke, `Options { beam, low_cpu, .. }`.
- Pretočni kos 320 ms za en-fa. `langs()` = ["en", "fa"].

## Izmerjeno (sintetični čisti govor: Piper fa_IR-ganji / en_US-lessac)

| | Perzijščina 8.19 s | Angleščina 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Prehod datoteke, 4 niti | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Prehod datoteke, 1 nit | 362 ms, RTF 0.044 | — |
| Pretakanje (sunek) | 3.18 s, RTF 0.39, 23 delnih | 2.04 s, RTF 0.30, 20 delnih |
| Nalaganje modela | 0.33–0.87 s | |
| RSS po nalaganju | ~50 MB | |
| RSS med/po ASR+LID | 79–95 MB | |

Prepis je bil brez napak v besedah pri obeh vzorcih, vključno s perzijskim ZWNJ (می‌خواهم), ločili in velikimi začetnicami. Opozorilo: sintetični govor TTS je lažji od govora s pravim mikrofonom; natančnost na pravih posnetkih fa/en in na fizični strojni opremi Android/namizje je še treba izmeriti.

RSS je višji od trditve pri viru ~46 MB, ko so vključeni VAD + LID + izvajalni medpomnilniki; načrtujte ~100 MB največ na namizju, znova izmerite v Androidu.

## Datoteke modela (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Datoteka | Bajti | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Privzeta namestitev fa+en ≈ skupaj 36.6 MB prenosa. Pripnite revizijo HF in te kontrolne vsote v `models/manifest.json`; znova preverite ob vsaki posodobitvi manifesta.

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._
