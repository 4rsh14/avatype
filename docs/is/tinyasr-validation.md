# Staðfesting á TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

Vél: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, pakkinn `tinyasr` 0.1.0, API-útgáfa 10, engin ósjálfstæð tengsl, edition 2024. Byggt með rustc 1.101.0: `cargo build --release --features c-api` á 29.5 s, `libtinyasr.a` 29 MB. Einnig notað beint sem Rust-slóðarósjálfstæður pakki (path dependency).

## API eins og staðfest úr frumkóða

- Hljóð: einhljóma f32 [-1,1] við 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` streymir .tzf af diski; `Models::load(Files{asr, vad})` úr bætum. Hýsillinn verður að afþjappa `.tzf.gz` (gunzip).
- Nákvæmlega eitt tungumál í hverri greiningu (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); veldu með tinylid (`lid::Model::detect(audio, &models.langs())`) þegar það er óþekkt.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` er ítrari (iterator) yfir `Vec<Word>`-hluta.
- `Word { text, start, end, join }` — greinarmerki innifalin, tímasetningar í s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (orðabókarhlutdrægni), `set_para(tinypar)` fyrir málsgreinar, `Options { beam, low_cpu, .. }`.
- Streymisbútur 320 ms fyrir en-fa. `langs()` = ["en", "fa"].

## Mælt (tilbúið hreint tal: Piper fa_IR-ganji / en_US-lessac)

| | Persneska 8.19 s | Enska 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Skráarumferð, 4 þræðir | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Skráarumferð, 1 þráður | 362 ms, RTF 0.044 | — |
| Streymi (skotinn inntak, burst push) | 3.18 s, RTF 0.39, 23 bráðabirgðaniðurstöður | 2.04 s, RTF 0.30, 20 bráðabirgðaniðurstöður |
| Hleðsla líkans | 0.33–0.87 s | |
| RSS eftir hleðslu | ~50 MB | |
| RSS meðan á/eftir ASR+LID | 79–95 MB | |

Uppskriftin var orðrétt á báðum sýnum, þar með talinn persneskur ZWNJ (می‌خواهم), greinarmerki og hástafir. Fyrirvari: tilbúið TTS-tal er auðveldara en tal úr raunverulegum hljóðnema; nákvæmni á raunverulegum fa/en-upptökum og á raunverulegum Android-/skjáborðsbúnaði á eftir að mæla.

RSS er hærra en ~46 MB fullyrðing upprunaaðila þegar VAD + LID + keyrslubiðminni eru talin með; gerðu ráð fyrir ~100 MB hámarki á skjáborði, mældu aftur á Android.

## Líkanaskrár (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Skrá | Bæti | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Sjálfgefin fa+en-uppsetning ≈ 36.6 MB niðurhal samtals. Festu HF-endurskoðunina og þessar gátsummur í `models/manifest.json`; staðfestu aftur við hverja uppfærslu yfirlitsins.

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._
