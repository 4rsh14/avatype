# Validácia TinyASR (2026-12-28, virtuálny počítač Linux x86_64, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, verzia API 10, nulové závislosti, edícia 2024.
Zostavené s rustc 1.101.0: `cargo build --release --features c-api` za 29.5 s,
`libtinyasr.a` 29 MB. Používané aj priamo ako cestová závislosť v Ruste.

## API overené zo zdrojového kódu

- Zvuk: mono f32 [-1,1] pri 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` priebežne načítava .tzf
  z disku; `Models::load(Files{asr, vad})` z bajtov. Hostiteľ musí rozbaliť
  `.tzf.gz` pomocou gunzip.
- Presne jeden jazyk na jedno rozpoznávanie (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); pri neznámom jazyku vybrať
  pomocou tinylid (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` je iterátor častí `Vec<Word>`.
- `Word { text, start, end, join }` — vrátane interpunkcie, časové značky v s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (skreslenie podľa
  slovníka), `set_para(tinypar)` pre odseky, `Options { beam, low_cpu, .. }`.
- Dĺžka priebežného bloku 320 ms pre en-fa. `langs()` = ["en", "fa"].

## Namerané (syntetická čistá reč: Piper fa_IR-ganji / en_US-lessac)

| | Perzština 8.19 s | Angličtina 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Spracovanie súboru, 4 vlákna | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Spracovanie súboru, 1 vlákno | 362 ms, RTF 0.044 | — |
| Priebežné spracovanie (dávkové odoslanie) | 3.18 s, RTF 0.39, 23 čiastočných výsledkov | 2.04 s, RTF 0.30, 20 čiastočných výsledkov |
| Načítanie modelu | 0.33–0.87 s | |
| RSS po načítaní | ~50 MB | |
| RSS počas/po ASR+LID | 79–95 MB | |

Prepis bol na oboch vzorkách bezchybný po slovách, vrátane perzského ZWNJ
(می‌خواهم), interpunkcie a veľkých písmen. Upozornenie: syntetická reč TTS je
ľahšia než reč zo skutočného mikrofónu; presnosť na skutočných nahrávkach fa/en
a na fyzickom hardvéri Android/desktop ešte treba namerať.

RSS je vyššie než tvrdenie pôvodného projektu ~46 MB, keď sa započítajú VAD +
LID + runtime vyrovnávacie buffery; počítajte s maximom ~100 MB na desktope
a na Androide namerajte znova.

## Súbory modelov (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Súbor | Bajty | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Predvolená inštalácia fa+en ≈ celkové stiahnutie 36.6 MB. Pripnite revíziu HF
a tieto kontrolné súčty v `models/manifest.json`; pri každom zvýšení verzie
manifestu ich znova overte.

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._
