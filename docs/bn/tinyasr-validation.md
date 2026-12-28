# TinyASR যাচাইকরণ (2026-12-28, Linux x86_64 VM, 4 vCPU)

ইঞ্জিন: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
ক্রেট `tinyasr` 0.1.0, API সংস্করণ 10, শূন্য নির্ভরতা, এডিশন 2024।
rustc 1.101.0 দিয়ে বিল্ড করা: 29.5 s-এ `cargo build --release --features c-api`,
`libtinyasr.a` 29 MB। সরাসরি Rust পাথ নির্ভরতা হিসেবেও ব্যবহৃত।

## সোর্স থেকে যাচাই করা API

- অডিও: 16 kHz-এ মনো f32 [-1,1] (`SAMPLE_RATE`)।
- `Models::load_file(asr.tzf, silero_vad.onnx)` ডিস্ক থেকে .tzf স্ট্রিম করে;
  `Models::load(Files{asr, vad})` বাইট থেকে। হোস্টকে `.tzf.gz` gunzip করতে হয়।
- প্রতি শনাক্তকরণে ঠিক একটি ভাষা (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); অজানা থাকলে tinylid দিয়ে
  বেছে নিন (`lid::Model::detect(audio, &models.langs())`)।
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`। `Transcription` হলো `Vec<Word>` অংশের ইটারেটর।
- `Word { text, start, end, join }` — বিরামচিহ্ন অন্তর্ভুক্ত, টাইমস্ট্যাম্প s-এ।
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (অভিধান পক্ষপাত),
  অনুচ্ছেদের জন্য `set_para(tinypar)`, `Options { beam, low_cpu, .. }`।
- en-fa-এর জন্য স্ট্রিমিং চাংক 320 ms। `langs()` = ["en", "fa"]।

## পরিমাপ করা (সিন্থেটিক পরিষ্কার বক্তৃতা: Piper fa_IR-ganji / en_US-lessac)

| | ফারসি 8.19 s | ইংরেজি 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| ফাইল পাস, 4 থ্রেড | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| ফাইল পাস, 1 থ্রেড | 362 ms, RTF 0.044 | — |
| স্ট্রিমিং (বার্স্ট পুশ) | 3.18 s, RTF 0.39, 23 আংশিক | 2.04 s, RTF 0.30, 20 আংশিক |
| মডেল লোড | 0.33–0.87 s | |
| লোডের পর RSS | ~50 MB | |
| ASR+LID চলাকালীন/পরে RSS | 79–95 MB | |

উভয় নমুনাতেই ট্রান্সক্রিপশন শব্দে-শব্দে নিখুঁত ছিল, ফারসি ZWNJ
(می‌خواهم), বিরামচিহ্ন ও বড় হাতের অক্ষরসহ। সতর্কতা: সিন্থেটিক TTS বক্তৃতা
আসল মাইক্রোফোন বক্তৃতার চেয়ে সহজ; আসল fa/en রেকর্ডিংয়ে এবং শারীরিক
Android/ডেস্কটপ হার্ডওয়্যারে নির্ভুলতা এখনো মাপা বাকি।

VAD + LID + রানটাইম বাফার অন্তর্ভুক্ত হলে RSS আপস্ট্রিমের ~46 MB দাবির
চেয়ে বেশি; ডেস্কটপে ~100 MB সর্বোচ্চ বাজেট ধরুন, Android-এ আবার মাপুন।

## মডেল ফাইল (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ফাইল | বাইট | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ডিফল্ট fa+en ইনস্টল ≈ মোট 36.6 MB ডাউনলোড। HF রিভিশন ও এই চেকসামগুলো
`models/manifest.json`-এ পিন করুন; প্রতিটি ম্যানিফেস্ট আপডেটে আবার যাচাই করুন।

_এই অনুবাদটি প্রাথমিক/মেশিন-অনূদিত; উন্নতির জন্য অবদান স্বাগত।_
