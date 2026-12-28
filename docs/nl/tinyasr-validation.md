# TinyASR-validatie (2026-12-28, Linux x86_64 VM, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API-versie 10, nul afhankelijkheden, editie 2024.
Gebouwd met rustc 1.101.0: `cargo build --release --features c-api` in 29.5 s,
`libtinyasr.a` 29 MB. Ook direct gebruikt als Rust-path-afhankelijkheid.

## API zoals geverifieerd uit broncode

- Audio: mono f32 [-1,1] op 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` streamt de .tzf van schijf;
  `Models::load(Files{asr, vad})` uit bytes. Host moet `.tzf.gz` gunzippen.
- Precies één taal per herkenning (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); kies met tinylid
  (`lid::Model::detect(audio, &models.langs())`) als die onbekend is.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` is een iterator van `Vec<Word>`-stukken.
- `Word { text, start, end, join }` — interpunctie inbegrepen, tijdstempels in s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (woordenboek-bias),
  `set_para(tinypar)` voor alinea's, `Options { beam, low_cpu, .. }`.
- Streaming-chunk 320 ms voor en-fa. `langs()` = ["en", "fa"].

## Gemeten (synthetische schone spraak: Piper fa_IR-ganji / en_US-lessac)

| | Perzisch 8.19 s | Engels 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Bestandspassage, 4 threads | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Bestandspassage, 1 thread | 362 ms, RTF 0.044 | — |
| Streaming (burst-push) | 3.18 s, RTF 0.39, 23 deelresultaten | 2.04 s, RTF 0.30, 20 deelresultaten |
| Model laden | 0.33–0.87 s | |
| RSS na laden | ~50 MB | |
| RSS tijdens/na ASR+LID | 79–95 MB | |

Transcriptie was woordperfect op beide samples, inclusief Perzische ZWNJ
(می‌خواهم), interpunctie en hoofdletters. Kanttekening: synthetische TTS-spraak is
makkelijker dan echte microfoonspraak; nauwkeurigheid op echte fa/en-opnames en
op fysieke Android/desktop-hardware moet nog worden gemeten.

RSS is hoger dan de upstream-claim van ~46 MB zodra VAD + LID + runtime-buffers
zijn inbegrepen; budgetteer ~100 MB piek op desktop, meet opnieuw op Android.

## Modelbestanden (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Bestand | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standaard fa+en-installatie ≈ 36.6 MB download totaal. Pin de HF-revisie en
deze checksums in `models/manifest.json`; verifieer opnieuw bij elke manifest-bump.

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._
