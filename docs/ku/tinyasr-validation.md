# پشتڕاستکردنەوەی TinyASR (2026-12-28، Linux x86_64 VM، 4 vCPU)

مۆتۆڕ: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`، کرەیتی `tinyasr` 0.1.0، وەشانی API 10، بێ پاشکۆ، وەشانی 2024. بە rustc 1.101.0 دروستکراوە: `cargo build --release --features c-api` لە 29.5 sدا، `libtinyasr.a` 29 MB. هەروەها ڕاستەوخۆ وەک پاشکۆی ڕێڕەوی Rust بەکارهێنراوە.

## API وەک لە سەرچاوەوە پشتڕاستکراوە

- دەنگ: مۆنۆ f32 [-1,1] لە 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzfەکە لە دیسکەوە بە بەردەوام دەخوێنێتەوە؛ `Models::load(Files{asr, vad})` لە بایتەکانەوە. خانەخوێ دەبێت `.tzf.gz` لە پەستان دەربهێنێت (gunzip).
- بۆ هەر ناسینەوەیەک تەنیا یەک زمان (`Session::new(&models, "fa", opts)`، `Transcription::new(&models, lang, beam)`)؛ کاتێک نەزانراوە بە tinylid هەڵیبژێرە (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou)، `finish()`. `Transcription` ئیتەرەیتەرێکی پارچەکانی `Vec<Word>`ە.
- `Word { text, start, end, join }` — خاڵبەندی تێدایە، مۆری کات بە s.
- `set_threads(n)`، `set_context_phrases(&[&str], score)` (لایەنگیریی وشەنامە)، `set_para(tinypar)` بۆ پەرەگرافەکان، `Options { beam, low_cpu, .. }`.
- پارچەی بەردەوام 320 ms بۆ en-fa. `langs()` = ["en", "fa"].

## پێوراو (دەنگی پاکی دەستکرد: Piper fa_IR-ganji / en_US-lessac)

| | فارسی 8.19 s | ئینگلیزی 6.80 s |
|---|---|---|
| LID | fa، p=0.955، 114 ms | en، p=0.952، 105 ms |
| دەوری فایل، 4 تێد | 318 ms، RTF 0.039 | 383 ms، RTF 0.056 |
| دەوری فایل، 1 تێد | 362 ms، RTF 0.044 | — |
| بەردەوام (پاڵنانی بەکۆمەڵ) | 3.18 s، RTF 0.39، 23 بەشەکی | 2.04 s، RTF 0.30، 20 بەشەکی |
| بارکردنی مۆدێل | 0.33–0.87 s | |
| RSS دوای بارکردن | نزیکەی 50 MB | |
| RSS لە کاتی/دوای ASR+LID | 79–95 MB | |

نووسینەوەکە لە هەردوو نموونەکەدا وشە بە وشە دروست بوو، لەوانە ZWNJی فارسی (می‌خواهم)، خاڵبەندی و گەورەکردنی پیت. ئاگاداری: دەنگی TTSی دەستکرد لە دەنگی مایکرۆفۆنی ڕاستەقینە ئاسانترە؛ وردی لەسەر تۆمارە ڕاستەقینەکانی fa/en و لەسەر ئامێری جەستەیی Android/دێسکتۆپ هێشتا دەبێت بپێورێت.

RSS لە بانگەشەی نزیکەی 46 MBی سەرچاوە بەرزترە کاتێک VAD + LID + بافەرەکانی کاتی جێبەجێکردن دەخرێنە ناوەوە؛ نزیکەی 100 MBی زۆرترین لەسەر دێسکتۆپ بودجە بکە، لەسەر Android دووبارە بپێوە.

## فایلەکانی مۆدێل (Hugging Face TelegramMessenger/TinyASR، main، 2026-12-28)

| فایل | بایت | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

دامەزراندنی بنەڕەتیی fa+en نزیکەی 36.6 MB دابەزاندنی گشتییە. پێداچوونەوەی HF و ئەم چێکسەمانە لە `models/manifest.json`دا جێگیر بکە؛ لە هەر بەرزکردنەوەیەکی مانیفێستدا دووبارە پشتڕاستیان بکەرەوە.

_ئەم وەرگێڕانە سەرەتایی/ئامێرییە و باشترکردنی بەخێربێت._
