# TinyASR validācija (2026-12-28, Linux x86_64 VM, 4 vCPU)

Dzinējs: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API versija 10, nulle atkarību, izdevums 2024.
Būvēts ar rustc 1.101.0: `cargo build --release --features c-api`
29.5 s laikā, `libtinyasr.a` 29 MB. Izmantots arī tieši kā Rust ceļa
atkarība.

## API, kā pārbaudīts no pirmkoda

- Audio: mono f32 [-1,1] ar 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` straumē .tzf no diska;
  `Models::load(Files{asr, vad})` no baitiem. Saimniekam jāatspiež
  `.tzf.gz` ar gunzip.
- Tieši viena valoda katrā atpazīšanā (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); ja nav zināma, izvēlieties
  ar tinylid (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` ir `Vec<Word>` gabalu iterators.
- `Word { text, start, end, join }` — interpunkcija iekļauta, laika
  zīmogi sekundēs.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (vārdnīcas
  novirze), `set_para(tinypar)` rindkopām, `Options { beam, low_cpu, .. }`.
- Straumēšanas gabals 320 ms en-fa pakotnei. `langs()` = ["en", "fa"].

## Izmērīts (sintētiska tīra runa: Piper fa_IR-ganji / en_US-lessac)

| | Persiešu 8.19 s | Angļu 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Faila kārta, 4 pavedieni | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Faila kārta, 1 pavediens | 362 ms, RTF 0.044 | — |
| Straumēšana (strauja padeve) | 3.18 s, RTF 0.39, 23 daļējie rezultāti | 2.04 s, RTF 0.30, 20 daļējie rezultāti |
| Modeļa ielāde | 0.33–0.87 s | |
| RSS pēc ielādes | ~50 MB | |
| RSS ASR+LID laikā/pēc | 79–95 MB | |

Transkripcija abos paraugos bija vārds vārdā pareiza, ieskaitot
persiešu ZWNJ (می‌خواهم), interpunkciju un lielo burtu lietojumu.
Brīdinājums: sintētiskā TTS runa ir vieglāka nekā īsta mikrofona
runa; precizitāte īstos fa/en ierakstos un fiziskā Android/darbvirsmas
aparatūrā vēl jāizmēra.

RSS ir augstāka nekā augšupējais ~46 MB apgalvojums, kad iekļauti
VAD + LID + izpildlaika buferi; budžetējiet ~100 MB maksimumu
darbvirsmā, izmēriet vēlreiz Android vidē.

## Modeļu faili (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fails | Baiti | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Noklusējuma fa+en instalācija ≈ kopā 36.6 MB lejupielāde. Piespraudiet
HF revīziju un šīs kontrolsummas failā `models/manifest.json`;
pārbaudiet vēlreiz katrā manifesta paaugstināšanā.

_Šis ir sākotnējs mašīntulkojums, un tā uzlabojumi ir ļoti gaidīti._
