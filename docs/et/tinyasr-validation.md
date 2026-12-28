# TinyASR-i valideerimine (2026-12-28, Linux x86_64 VM, 4 vCPU)

Mootor: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API versioon 10, sõltuvused puuduvad, edition 2024.
Ehitatud rustc 1.101.0-ga: `cargo build --release --features c-api` 29.5 s-ga,
`libtinyasr.a` 29 MB. Kasutatud ka otse Rusti tee-sõltuvusena.

## Lähtekoodist kontrollitud API

- Heli: mono f32 [-1,1] 16 kHz juures (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` voogedastab .tzf-i kettalt;
  `Models::load(Files{asr, vad})` baitidest. Host peab `.tzf.gz` lahti pakkima.
- Täpselt üks keel iga tuvastuse kohta (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); valige tinylid-iga
  (`lid::Model::detect(audio, &models.langs())`), kui keel pole teada.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` on `Vec<Word>` tükkide iteraator.
- `Word { text, start, end, join }` — kirjavahemärgid kaasas, ajatemplid
  sekundites.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (sõnastiku
  kallutamine), `set_para(tinypar)` lõikude jaoks, `Options { beam, low_cpu, .. }`.
- Voogedastuse tükk 320 ms en-fa jaoks. `langs()` = ["en", "fa"].

## Mõõdetud (sünteetiline puhas kõne: Piper fa_IR-ganji / en_US-lessac)

| | Pärsia 8.19 s | Inglise 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Failikäik, 4 lõime | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Failikäik, 1 lõim | 362 ms, RTF 0.044 | — |
| Voogedastus (puhanguna lükkamine) | 3.18 s, RTF 0.39, 23 osa | 2.04 s, RTF 0.30, 20 osa |
| Mudeli laadimine | 0.33–0.87 s | |
| RSS pärast laadimist | ~50 MB | |
| RSS ASR+LID ajal/pärast | 79–95 MB | |

Transkriptsioon oli mõlemal näidisel sõnatäpne, sealhulgas pärsia ZWNJ
(می‌خواهم), kirjavahemärgid ja suurtähed. Hoiatus: sünteetiline TTS-kõne on
lihtsam kui tegelik mikrofoni kõne; täpsus tegelikel fa/en salvestistel ja
füüsilisel Androidi/töölaua riistvaral on veel mõõtmata.

RSS on kõrgem kui ülesvoolu ~46 MB väide, kui VAD + LID + käitusaja puhvrid
on kaasatud; arvestage töölaual ~100 MB tipuga, mõõtke Androidis uuesti.

## Mudelifailid (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fail | Baidid | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Vaikimisi fa+en paigaldus ≈ 36.6 MB allalaadimist kokku. Kinnitage HF-i
revisjon ja need kontrollsummad failis `models/manifest.json`; kontrollige
uuesti iga manifesti uuenduse korral.

_See on esialgne/masintõlge ja selle parandamine on teretulnud._
