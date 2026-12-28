# TinyASR توثیق (2026-12-28، Linux x86_64 VM، 4 vCPU)

انجن: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`، کریٹ `tinyasr` 0.1.0، API ورژن 10، صفر انحصار، ایڈیشن 2024۔ rustc 1.101.0 سے بنا: `cargo build --release --features c-api` 29.5 s میں، `libtinyasr.a` 29 MB۔ Rust راستہ انحصار کے طور پر براہ راست بھی استعمال ہوا۔

## سورس سے تصدیق شدہ API

- آڈیو: 16 kHz پر مونو f32 [-1,1] (`SAMPLE_RATE`)۔
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf کو ڈسک سے اسٹریم کرتا ہے؛ `Models::load(Files{asr, vad})` بائٹس سے۔ میزبان کو `.tzf.gz` گن زپ کرنا ہوگا۔
- فی شناخت بالکل ایک زبان (`Session::new(&models, "fa", opts)`، `Transcription::new(&models, lang, beam)`)؛ نامعلوم ہونے پر tinylid سے منتخب کریں (`lid::Model::detect(audio, &models.langs())`)۔
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou)، `finish()`۔ `Transcription` `Vec<Word>` ٹکڑوں کا اٹیریٹر ہے۔
- `Word { text, start, end, join }` — اوقاف شامل، ٹائم اسٹیمپ سیکنڈ میں۔
- `set_threads(n)`، `set_context_phrases(&[&str], score)` (لغت تعصب)، پیراگراف کے لیے `set_para(tinypar)`، `Options { beam, low_cpu, .. }`۔
- en-fa کے لیے اسٹریمنگ چنک 320 ms۔ `langs()` = ["en", "fa"]۔

## ناپا گیا (مصنوعی صاف گفتگو: Piper fa_IR-ganji / en_US-lessac)

| | فارسی 8.19 s | انگریزی 6.80 s |
|---|---|---|
| LID | fa، p=0.955، 114 ms | en، p=0.952، 105 ms |
| فائل پاس، 4 تھریڈ | 318 ms، RTF 0.039 | 383 ms، RTF 0.056 |
| فائل پاس، 1 تھریڈ | 362 ms، RTF 0.044 | — |
| اسٹریمنگ (برسٹ پش) | 3.18 s، RTF 0.39، 23 جزوی | 2.04 s، RTF 0.30، 20 جزوی |
| ماڈل لوڈ | 0.33–0.87 s | |
| لوڈ کے بعد RSS | ~50 MB | |
| ASR+LID دوران/بعد RSS | 79–95 MB | |

دونوں نمونوں پر نقل لفظ بہ لفظ کامل تھی، فارسی ZWNJ (می‌خواهم)، اوقاف اور بڑے حروف سمیت۔ انتباہ: مصنوعی TTS گفتگو حقیقی مائیکروفون گفتگو سے آسان ہے؛ حقیقی fa/en ریکارڈنگ اور جسمانی Android/ڈیسک ٹاپ ہارڈویئر پر درستگی ابھی ناپنی ہے۔

VAD + LID + رن ٹائم بفر شامل ہونے پر RSS اپ اسٹریم کے ~46 MB دعوے سے زیادہ ہے؛ ڈیسک ٹاپ پر ~100 MB زیادہ سے زیادہ بجٹ رکھیں، Android پر دوبارہ ناپیں۔

## ماڈل فائلیں (Hugging Face TelegramMessenger/TinyASR، main، 2026-12-28)

| فائل | بائٹس | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ڈیفالٹ fa+en تنصیب ≈ کل 36.6 MB ڈاؤن لوڈ۔ HF ریویژن اور یہ چیک سم `models/manifest.json` میں پن کریں؛ ہر مینی فیسٹ اضافے پر دوبارہ تصدیق کریں۔

_یہ ابتدائی/مشینی ترجمہ ہے؛ اس کی بہتری خوش آمدید ہے۔_
