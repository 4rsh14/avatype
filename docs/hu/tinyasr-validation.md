# TinyASR-validáció (2026-12-28, Linux x86_64 VM, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API-verzió 10, nulla függőség, 2024-es kiadás.
rustc 1.101.0-val fordítva: `cargo build --release --features c-api`
29.5 s alatt, `libtinyasr.a` 29 MB. Közvetlenül Rust path-függőségként
is használva.

## API a forrásból ellenőrizve

- Hang: mono f32 [-1.1] 16 kHz-en (`SAMPLE_RATE`).
- A `Models::load_file(asr.tzf, silero_vad.onnx)` lemezről streameli a
  .tzf-et; a `Models::load(Files{asr, vad})` bájtokból. A gazdának ki
  kell csomagolnia a `.tzf.gz`-t (gunzip).
- Felismerésenként pontosan egy nyelv (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); ismeretlen esetben a
  tinylid-del válassz (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. A `Transcription` `Vec<Word>` darabok iterátora.
- `Word { text, start, end, join }` — írásjelekkel együtt, az
  időbélyegek másodpercben.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (szótári
  torzítás), `set_para(tinypar)` a bekezdésekhez,
  `Options { beam, low_cpu, .. }`.
- Streaming darab 320 ms az en-fa esetében. `langs()` = ["en", "fa"].

## Mérve (szintetikus tiszta beszéd: Piper fa_IR-ganji / en_US-lessac)

| | Perzsa 8.19 s | Angol 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Fájlátfutás, 4 szál | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Fájlátfutás, 1 szál | 362 ms, RTF 0.044 | — |
| Streaming (burst push) | 3.18 s, RTF 0.39, 23 részeredmény | 2.04 s, RTF 0.30, 20 részeredmény |
| Modell betöltése | 0.33–0.87 s | |
| RSS betöltés után | ~50 MB | |
| RSS ASR+LID alatt/után | 79–95 MB | |

Az átírás mindkét mintán szóra pontos volt, beleértve a perzsa
ZWNJ-t (می‌خواهم), az írásjeleket és a nagybetűsítést. Figyelmeztetés:
a szintetikus TTS-beszéd könnyebb, mint a valódi mikrofonos beszéd; a
valódi fa/en felvételeken és fizikai Android/asztali hardveren mért
pontosság még mérendő.

Az RSS magasabb az upstream ~46 MB-os állításánál, ha a VAD + LID +
futásidejű pufferek is beleszámítanak; asztali gépen ~100 MB csúccsal
számolj, Androidon mérd újra.

## Modellfájlok (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fájl | Bájt | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714.826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Az alapértelmezett fa+en telepítés ≈ 36.6 MB letöltés összesen.
Rögzítsd a HF-revíziót és ezeket az ellenőrzőösszegeket a
`models/manifest.json` fájlban; minden manifest-frissítéskor ellenőrizd
újra.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._
