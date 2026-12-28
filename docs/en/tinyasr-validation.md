# TinyASR validation (2026-12-28, Linux x86_64 VM, 4 vCPU)

Engine: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API version 10, zero dependencies, edition 2024.
Built with rustc 1.101.0: `cargo build --release --features c-api` in 29.5 s,
`libtinyasr.a` 29 MB. Also used directly as a Rust path dependency.

## API as verified from source

- Audio: mono f32 [-1,1] at 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` streams the .tzf from disk;
  `Models::load(Files{asr, vad})` from bytes. Host must gunzip `.tzf.gz`.
- Exactly one language per recognition (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); choose with tinylid
  (`lid::Model::detect(audio, &models.langs())`) when unknown.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` is an iterator of `Vec<Word>` pieces.
- `Word { text, start, end, join }` — punctuation included, timestamps in s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (dictionary bias),
  `set_para(tinypar)` for paragraphs, `Options { beam, low_cpu, .. }`.
- Streaming chunk 320 ms for en-fa. `langs()` = ["en", "fa"].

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

Transcription was word-perfect on both samples, including Persian ZWNJ
(می‌خواهم), punctuation and capitalization. Caveat: synthetic TTS speech is
easier than real microphone speech; accuracy on real fa/en recordings and
on physical Android/desktop hardware is still to be measured.

RSS is higher than upstream's ~46 MB claim once VAD + LID + runtime buffers
are included; budget ~100 MB peak on desktop, measure again on Android.

## Model files (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| File | Bytes | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Default fa+en install ≈ 36.6 MB download total. The HF revision and
these checksums are pinned in `models/manifest.json` (38 packs,
36.6–46.3 MB each); re-verify on every manifest bump. Measurements
above cover fa/en synthetic speech only and do not establish equal
quality for the other 71 language codes.
