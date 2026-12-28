# Validacija TinyASR-a (2026-12-28, Linux x86_64 VM, 4 vCPU)

Mehanizam: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, verzija API-ja 10, bez ovisnosti, izdanje 2024.
Gradilo se s rustc 1.101.0: `cargo build --release --features c-api` za
29,5 s, `libtinyasr.a` 29 MB. Također se izravno koristio kao ovisnost
Rust puta.

## API kako je provjeren iz izvornog koda

- Zvuk: mono f32 [-1,1] pri 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` struji .tzf s diska;
  `Models::load(Files{asr, vad})` iz bajtova. Domaćin mora
  dekomprimirati `.tzf.gz` (gunzip).
- Točno jedan jezik po prepoznavanju (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); odabrati s tinylid
  (`lid::Model::detect(audio, &models.langs())`) kad je nepoznat.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` je iterator dijelova `Vec<Word>`.
- `Word { text, start, end, join }` — interpunkcija uključena,
  vremenske oznake u s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)`
  (pristranost rječnika), `set_para(tinypar)` za odlomke,
  `Options { beam, low_cpu, .. }`.
- Komad strujanja od 320 ms za en-fa. `langs()` = ["en", "fa"].

## Izmjereno (sintetički čist govor: Piper fa_IR-ganji / en_US-lessac)

| | Perzijski 8,19 s | Engleski 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Prolaz datoteke, 4 niti | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Prolaz datoteke, 1 nit | 362 ms, RTF 0,044 | — |
| Strujanje (slanje u naletu) | 3,18 s, RTF 0,39, 23 djelomična rezultata | 2,04 s, RTF 0,30, 20 djelomičnih rezultata |
| Učitavanje modela | 0,33–0,87 s | |
| RSS nakon učitavanja | ~50 MB | |
| RSS tijekom/nakon ASR+LID | 79–95 MB | |

Transkripcija je na oba uzorka bila savršena po riječima, uključujući
perzijski ZWNJ (می‌خواهم), interpunkciju i velika slova. Upozorenje:
sintetički TTS govor lakši je od govora sa stvarnog mikrofona; točnost
na stvarnim snimkama fa/en i na fizičkom hardveru Android/stolnih
računala još treba izmjeriti.

RSS je viši od tvrdnje uzvodno od ~46 MB kad se uključe VAD + LID +
međuspremnici okruženja za izvođenje; planirajte vrhunac od ~100 MB na
stolnim računalima, ponovno izmjerite na Androidu.

## Datoteke modela (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Datoteka | Bajtovi | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Zadana instalacija fa+en ≈ ukupno preuzimanje od 36,6 MB. Pričvrstite
reviziju HF-a i ove kontrolne zbrojeve u `models/manifest.json`;
ponovno provjerite pri svakom podizanju manifesta.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
