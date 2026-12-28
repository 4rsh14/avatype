# TinyASR ଯାଞ୍ଚ (2026-12-28, Linux x86_64 VM, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API version 10, zero dependencies, edition 2024। rustc 1.101.0 ସହିତ build: 29.5 s ରେ `cargo build --release --features c-api`, `libtinyasr.a` 29 MB। Rust path dependency ଭାବେ ବି ସିଧା ବ୍ୟବହାର ହୋଇଛି।

## Source ରୁ ଯାଞ୍ଚ ହୋଇଥିବା API

- Audio: 16 kHz ରେ mono f32 [-1,1] (`SAMPLE_RATE`)।
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf କୁ disk ରୁ stream କରେ; `Models::load(Files{asr, vad})` bytes ରୁ। Host `.tzf.gz` gunzip କରିବା ଦରକାର।
- ପ୍ରତି recognition ରେ ଠିକ୍ ଗୋଟିଏ ଭାଷା (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); ଅଜଣା ହେଲେ tinylid (`lid::Model::detect(audio, &models.langs())`) ଦ୍ୱାରା ବାଛନ୍ତୁ।
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`। `Transcription` `Vec<Word>` pieces ର iterator।
- `Word { text, start, end, join }` — punctuation ଅନ୍ତର୍ଭୁକ୍ତ, timestamps s ରେ।
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (dictionary bias), paragraphs ପାଇଁ `set_para(tinypar)`, `Options { beam, low_cpu, .. }`।
- en-fa ପାଇଁ streaming chunk 320 ms। `langs()` = ["en", "fa"]।

## Measured (synthetic clean speech: Piper fa_IR-ganji / en_US-lessac)

| | Persian 8.19 s | English 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| File pass, 4 threads | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| File pass, 1 thread | 362 ms, RTF 0.044 | — |
| Streaming (burst push) | 3.18 s, RTF 0.39, 23 partials | 2.04 s, RTF 0.30, 20 partials |
| Model load | 0.33–0.87 s | |
| RSS after load | ~50 MB | |
| RSS during/after ASR+LID | 79–95 MB | |

ଉଭୟ sample ରେ transcription word-perfect ଥିଲା, Persian ZWNJ (می‌خواهم), punctuation ଏବଂ capitalization ସହିତ। Caveat: synthetic TTS speech ପ୍ରକୃତ microphone speech ଠାରୁ ସହଜ; ପ୍ରକୃତ fa/en recordings ଏବଂ physical Android/desktop hardware ରେ accuracy ଏପର୍ଯ୍ୟନ୍ତ measure ହେବାକୁ ବାକି।

VAD + LID + runtime buffers ଅନ୍ତର୍ଭୁକ୍ତ ହେଲେ RSS upstream ର ~46 MB claim ଠାରୁ ଅଧିକ; desktop ରେ ~100 MB peak budget କରନ୍ତୁ, Android ରେ ପୁଣି measure କରନ୍ତୁ।

## Model files (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| File | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Default fa+en install ≈ 36.6 MB download total। HF revision ଏବଂ ଏହି checksums `models/manifest.json` ରେ pin କରନ୍ତୁ; ପ୍ରତି manifest bump ରେ re-verify କରନ୍ତୁ।

_ଏହି ଅନୁବାଦ ପ୍ରାରମ୍ଭିକ/ଯନ୍ତ୍ର-ଅନୁବାଦ; ଏହାକୁ ଉନ୍ନତ କରିବା ପାଇଁ ଅବଦାନ ସ୍ୱାଗତ।_
