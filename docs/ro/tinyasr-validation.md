# Validarea TinyASR (2026-12-28, VM Linux x86_64, 4 vCPU)

Motor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, versiunea API 10, zero dependențe, ediția 2024.
Compilat cu rustc 1.101.0: `cargo build --release --features c-api` în 29.5 s,
`libtinyasr.a` 29 MB. Folosit și direct ca dependență Rust de cale.

## API așa cum a fost verificat din sursă

- Audio: mono f32 [-1,1] la 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` transmite .tzf în flux de pe disc;
  `Models::load(Files{asr, vad})` din octeți. Gazda trebuie să dezarhiveze `.tzf.gz`.
- Exact o limbă per recunoaștere (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); alege cu tinylid
  (`lid::Model::detect(audio, &models.langs())`) când este necunoscută.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` este un iterator de piese `Vec<Word>`.
- `Word { text, start, end, join }` — punctuație inclusă, marcaje temporale în s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (polarizarea dicționarului),
  `set_para(tinypar)` pentru paragrafe, `Options { beam, low_cpu, .. }`.
- Fragment în flux de 320 ms pentru en-fa. `langs()` = ["en", "fa"].

## Măsurat (vorbire sintetică curată: Piper fa_IR-ganji / en_US-lessac)

| | Persană 8.19 s | Engleză 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Trecere fișier, 4 fire | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Trecere fișier, 1 fir | 362 ms, RTF 0.044 | — |
| Flux (împingere în rafală) | 3.18 s, RTF 0.39, 23 parțiale | 2.04 s, RTF 0.30, 20 parțiale |
| Încărcarea modelului | 0.33–0.87 s | |
| RSS după încărcare | ~50 MB | |
| RSS în timpul/după ASR+LID | 79–95 MB | |

Transcrierea a fost perfectă cuvânt cu cuvânt pe ambele eșantioane, inclusiv
ZWNJ persan (می‌خواهم), punctuație și majuscule. Avertisment: vorbirea TTS
sintetică este mai ușoară decât vorbirea cu microfon real; acuratețea pe
înregistrări reale fa/en și pe hardware fizic Android/desktop urmează să fie măsurată.

RSS este mai mare decât afirmația din amonte de ~46 MB odată ce sunt incluse
VAD + LID + bufferele de rulare; bugetează ~100 MB vârf pe desktop, măsoară
din nou pe Android.

## Fișiere model (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fișier | Octeți | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Instalarea implicită fa+en ≈ 36.6 MB descărcare în total. Fixează revizia HF
și aceste sume de control în `models/manifest.json`; reverifică la fiecare
actualizare a manifestului.

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._
