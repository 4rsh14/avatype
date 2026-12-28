# TinyASR-validasie (2026-12-28, Linux x86_64 VM, 4 vCPU)

Enjin: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API-weergawe 10, nul afhanklikhede, uitgawe 2024.
Gebou met rustc 1.101.0: `cargo build --release --features c-api` in 29.5 s,
`libtinyasr.a` 29 MB. Ook direk as 'n Rust-pad-afhanklikheid gebruik.

## API soos uit bronkode geverifieer

- Klank: mono f32 [-1,1] teen 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` stroom die .tzf vanaf skyf;
  `Models::load(Files{asr, vad})` vanaf grepe. Die gasheer moet `.tzf.gz` ontzip (gunzip).
- Presies een taal per herkenning (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); kies met tinylid
  (`lid::Model::detect(audio, &models.langs())`) wanneer onbekend.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` is 'n iterator van `Vec<Word>`-stukke.
- `Word { text, start, end, join }` — leestekens ingesluit, tydstempels in s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (woordeboek-
  bevooroordeling), `set_para(tinypar)` vir paragrawe, `Options { beam, low_cpu, .. }`.
- Stromingsbrok 320 ms vir en-fa. `langs()` = ["en", "fa"].

## Gemeet (sintetiese skoon spraak: Piper fa_IR-ganji / en_US-lessac)

| | Persies 8.19 s | Engels 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Lêerdeurgang, 4 drade | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Lêerdeurgang, 1 draad | 362 ms, RTF 0.044 | — |
| Stroming (bars-stoot) | 3.18 s, RTF 0.39, 23 gedeeltelikes | 2.04 s, RTF 0.30, 20 gedeeltelikes |
| Model laai | 0.33–0.87 s | |
| RSS na laai | ~50 MB | |
| RSS gedurende/na ASR+LID | 79–95 MB | |

Transkripsie was woordperfek op albei monsters, insluitend Persiese ZWNJ
(می‌خواهم), leestekens en hoofletters. Waarskuwing: sintetiese TTS-spraak is
makliker as werklike mikrofoonspraak; akkuraatheid op werklike
fa/en-opnames en op fisiese Android-/rekenaarhardeware moet nog gemeet word.

RSS is hoër as stroomop se ~46 MB-bewering sodra VAD + LID + looptydbuffers
ingesluit word; begroot ~100 MB piek op die rekenaar, meet weer op Android.

## Modellêers (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Lêer | Grepe | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Verstek fa+en-installasie ≈ 36.6 MB aflaai totaal. Speld die HF-hersiening en
hierdie kontrolesomme in `models/manifest.json` vas; herverifieer by elke
manifesverhoging.

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._
