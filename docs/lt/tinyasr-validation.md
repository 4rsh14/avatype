# TinyASR patikrinimas (2026-12-28, Linux x86_64 VM, 4 vCPU)

Variklis: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API versija 10, jokių priklausomybių, edition 2024. Sukurta naudojant rustc 1.101.0: `cargo build --release --features c-api` per 29.5 s, `libtinyasr.a` 29 MB. Taip pat naudota tiesiogiai kaip Rust kelio priklausomybė.

## API, kaip patikrinta iš šaltinio kodo

- Garsas: mono f32 [-1,1] esant 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` srautiniu būdu įkelia .tzf iš disko; `Models::load(Files{asr, vad})` — iš baitų. Pagrindinė programa turi išskleisti `.tzf.gz` (gunzip).
- Vienam atpažinimui — lygiai viena kalba (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); kai kalba nežinoma, pasirinkite naudodami tinylid (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` yra `Vec<Word>` dalių iteratorius.
- `Word { text, start, end, join }` — skyryba įtraukta, laiko žymos sekundėmis.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (žodyno poslinkis), `set_para(tinypar)` pastraipoms, `Options { beam, low_cpu, .. }`.
- Srautinė dalis 320 ms en-fa paketui. `langs()` = ["en", "fa"].

## Išmatuota (sintetinė švari kalba: Piper fa_IR-ganji / en_US-lessac)

| | Persų kalba 8.19 s | Anglų kalba 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Failo apdorojimas, 4 gijos | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Failo apdorojimas, 1 gija | 362 ms, RTF 0.044 | — |
| Srautinis (staigus pateikimas) | 3.18 s, RTF 0.39, 23 daliniai rezultatai | 2.04 s, RTF 0.30, 20 dalinių rezultatų |
| Modelio įkėlimas | 0.33–0.87 s | |
| RSS po įkėlimo | ~50 MB | |
| RSS ASR+LID metu / po | 79–95 MB | |

Abiejų pavyzdžių transkripcija buvo be žodžių klaidų, įskaitant persų ZWNJ (می‌خواهم), skyrybą ir didžiąsias raides. Įspėjimas: sintetinė TTS kalba yra lengvesnė nei tikra kalba per mikrofoną; tikslumas tikruose fa/en įrašuose ir fizinėje Android / darbalaukio aparatinėje įrangoje dar turi būti išmatuotas.

RSS yra didesnis nei kūrėjų teigiami ~46 MB, kai įtraukiami VAD + LID + vykdymo buferiai; darbalaukyje numatykite ~100 MB didžiausią naudojimą, Android sistemoje išmatuokite iš naujo.

## Modelio failai (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Failas | Baitai | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Numatytasis fa+en diegimas ≈ 36.6 MB atsisiuntimo iš viso. Užfiksuokite HF reviziją ir šias kontrolines sumas faile `models/manifest.json`; patikrinkite iš naujo kiekvieną kartą atnaujinant manifestą.

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._
