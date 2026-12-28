# اعتبارسنجی TinyASR (2026-12-28، ماشین مجازی Linux x86_64، با 4 vCPU)

موتور: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`،
کریت `tinyasr` نسخهٔ 0.1.0، نسخهٔ API برابر 10، بدون وابستگی،
ویرایش 2024.
با rustc 1.101.0 ساخته شد: `cargo build --release --features c-api`
در 29.5 s، فایل `libtinyasr.a` با حجم 29 MB. همچنین مستقیماً
به‌عنوان وابستگی مسیر Rust استفاده شد.

## API همان‌طور که از سورس تأیید شد

- صدا: مونو f32 در بازهٔ [-1,1] با نرخ 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` فایل .tzf را از
  دیسک استریم می‌کند؛ `Models::load(Files{asr, vad})` از بایت‌ها
  بارگذاری می‌کند. میزبان باید `.tzf.gz` را از حالت gzip خارج کند.
- هر بازشناسی دقیقاً یک زبان دارد (`Session::new(&models, "fa", opts)`،
  `Transcription::new(&models, lang, beam)`)؛ وقتی زبان نامعلوم
  است با tinylid انتخاب کنید
  (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou)
  و `finish()`. `Transcription` یک ایتریتور از قطعه‌های `Vec<Word>`
  است.
- `Word { text, start, end, join }` — نشانه‌گذاری گنجانده شده است،
  برچسب‌های زمانی بر حسب s هستند.
- `set_threads(n)`، `set_context_phrases(&[&str], score)` (سوگیری
  دیکشنری)، `set_para(tinypar)` برای پاراگراف‌ها و
  `Options { beam, low_cpu, .. }`.
- قطعهٔ استریمینگ برای en-fa برابر 320 ms است.
  `langs()` = ["en", "fa"].

## اندازه‌گیری‌شده (گفتار مصنوعی تمیز: Piper fa_IR-ganji / en_US-lessac)

| | فارسی 8.19 s | انگلیسی 6.80 s |
|---|---|---|
| LID | fa، p=0.955، 114 ms | en، p=0.952، 105 ms |
| گذر فایل، 4 نخ | 318 ms، RTF 0.039 | 383 ms، RTF 0.056 |
| گذر فایل، 1 نخ | 362 ms، RTF 0.044 | — |
| استریمینگ (ارسال انفجاری) | 3.18 s، RTF 0.39، 23 نتیجهٔ جزئی | 2.04 s، RTF 0.30، 20 نتیجهٔ جزئی |
| بارگذاری مدل | 0.33–0.87 s | |
| RSS پس از بارگذاری | حدود 50 MB | |
| RSS حین/پس از ASR+LID | 79–95 MB | |

رونویسی در هر دو نمونه کلمه‌به‌کلمه درست بود، از جمله نیم‌فاصلهٔ
فارسی (می‌خواهم)، نشانه‌گذاری و بزرگ‌نویسی حروف. هشدار: گفتار
مصنوعی TTS از گفتار واقعی میکروفون آسان‌تر است؛ دقت روی ضبط‌های
واقعی fa/en و روی سخت‌افزار فیزیکی اندروید/دسکتاپ هنوز باید
اندازه‌گیری شود.

RSS وقتی VAD + LID + بافرهای زمان اجرا گنجانده شوند، از ادعای حدود
46 MB بالادست بالاتر است؛ برای دسکتاپ حدود 100 MB بیشینه بودجه
بگذارید و روی اندروید دوباره اندازه بگیرید.

## فایل‌های مدل (Hugging Face TelegramMessenger/TinyASR، شاخهٔ main، 2026-12-28)

| فایل | بایت | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

نصب پیش‌فرض fa+en ≈ در مجموع 36.6 MB دانلود. ریویژن HF و این
چک‌سام‌ها را در `models/manifest.json` قفل کنید؛ در هر ارتقای
مانیفست دوباره تأیید کنید.

---

> این ترجمه، ترجمه‌ای اولیه/ماشینی است و بهبود آن خوش‌آمد است.
