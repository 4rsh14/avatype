# TinyASR තහවුරු කිරීම (2026-12-28, Linux x86_64 VM, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API version 10, zero dependencies, edition 2024. rustc 1.101.0 සමඟ build: 29.5 s කින් `cargo build --release --features c-api`, `libtinyasr.a` 29 MB. Rust path dependency ලෙසද කෙලින්ම භාවිතා කර ඇත.

## මූලාශ්‍රයෙන් තහවුරු කළ API

- Audio: 16 kHz හි mono f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf එක disk එකෙන් stream කරයි; `Models::load(Files{asr, vad})` bytes වලින්. Host `.tzf.gz` gunzip කළ යුතුය.
- හඳුනාගැනීමකට හරියටම එක් භාෂාවක් (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); නොදන්නා විට tinylid (`lid::Model::detect(audio, &models.langs())`) මගින් තෝරන්න.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` යනු `Vec<Word>` pieces වල iterator එකකි.
- `Word { text, start, end, join }` — punctuation ඇතුළත්, timestamps s වලින්.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (dictionary bias), paragraphs සඳහා `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa සඳහා streaming chunk 320 ms. `langs()` = ["en", "fa"].

## මනින ලදී (කෘත්‍රිම පිරිසිදු කතාව: Piper fa_IR-ganji / en_US-lessac)

| | Persian 8.19 s | English 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| File pass, 4 threads | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| File pass, 1 thread | 362 ms, RTF 0.044 | — |
| Streaming (burst push) | 3.18 s, RTF 0.39, 23 partials | 2.04 s, RTF 0.30, 20 partials |
| Model load | 0.33–0.87 s | |
| RSS after load | ~50 MB | |
| RSS during/after ASR+LID | 79–95 MB | |

නියැදි දෙකෙහිම transcription word-perfect විය, Persian ZWNJ (می‌خواهم), punctuation සහ capitalization ඇතුළුව. Caveat: synthetic TTS speech සැබෑ microphone speech වලට වඩා පහසුය; සැබෑ fa/en recordings සහ physical Android/desktop hardware හි accuracy තවම measure කළ යුතුය.

VAD + LID + runtime buffers ඇතුළත් කළ විට RSS upstream හි ~46 MB claim එකට වඩා වැඩිය; desktop හි ~100 MB peak budget කරන්න, Android හි නැවත measure කරන්න.

## Model files (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| File | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Default fa+en install ≈ 36.6 MB download total. HF revision සහ මෙම checksums `models/manifest.json` හි pin කරන්න; සෑම manifest bump එකකදීම re-verify කරන්න.

_මෙම පරිවර්තනය මූලික/යන්ත්‍ර පරිවර්තනයකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._
