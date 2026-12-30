# تحقیق: موجودہ منصوبے اور TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

حالت: عوامی README، لائسنس، ریپوزٹری ساخت اور ورک فلو فہرستوں کا سورس سطح معائنہ۔ کوئی تیسرے فریق کوڈ چلایا یا نقل نہیں کیا گیا۔

## حوالہ منصوبے

| منصوبہ | اسٹیک | پلیٹ فارم | ASR | لائسنس | کیا ثابت کرتا ہے / حدود |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript مونوریپو، موبائل + ڈیسک ٹاپ + انٹرپرائز + CLI | macOS/Windows/Linux، موبائل | مقامی Whisper (اختیاری GPU) یا کلاؤڈ فراہم کنندہ، AI صفائی، لغت مطابقت | AGPL-3.0 | مکمل مصنوع سطح موجود، لیکن دائرہ (انٹرپرائز، مطابقت، کلاؤڈ) ہلکے آف لائن آلے سے کہیں بھاری۔ |
| Handy | Tauri (Rust + React)، Nix پیکیجنگ | Windows/macOS/Linux ڈیسک ٹاپ | Whisper Small/Medium/Turbo/Large + Parakeet V3، Silero VAD | MIT | قریب ترین ڈیسک ٹاپ UX حوالہ: دبائیں/ٹوگل شارٹ کٹ، کسی بھی فیلڈ میں چسپاں، CLI ریموٹ کنٹرول فلیگ (`--toggle-transcription`، `--cancel`) — Wayland متبادل نمونہ۔ کوئی موبائل نہیں، ماڈلز سینکڑوں MB۔ |
| OpenWhispr | Electron + React، Expo موبائل | macOS/Windows/Linux، موبائل | مقامی Whisper/Parakeet/CoreML + کلاؤڈ BYOK، ملاقاتیں، ڈائریائزیشن، ایجنٹ | MIT | وسیع ترین خصوصیات اور ریلیز میٹرکس (dmg/exe/AppImage/deb/rpm)، لیکن Electron نقش اور کلاؤڈ/ایجنٹ دائرہ ہلکے مقصد سے متصادم۔ |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux ڈیسک ٹاپ | مقامی Whisper (148 MB–1.6 GB) یا کلاؤڈ BYOK، LLM دوبارہ لکھنا، فی ایپ پروفائل | MIT | اچھے نمونے: شارٹ کٹ پر ماڈل لوڈ/بیكار کے بعد ان لوڈ، رسائی مسترد پر کلپ بورڈ متبادل، ایماندار "میری آواز کہاں جاتی ہے" جدول۔ کوئی موبائل نہیں۔ |
| TinyASR (dkaraush) | صفر انحصار Rust لائبریری، C API، WASM | موبائل/ڈیسک ٹاپ/براؤزر (دعویٰ) | INT4 Zipformer/Zapformer، 38 پیک / 75 زبانیں، اسٹریمنگ + دوسرا پاس، اوقاف، ٹائم اسٹیمپ، Silero VAD، tinylid LID، tinypar پیراگراف | GPL-3.0-or-later (کوڈ **اور** ماڈلز) | امتیازی عنصر: فی پیک ~30–38 MiB، ~40–46 MB RAM۔ فارسی پیک موجود؛ `en-fa` مشترکہ پیک بھی موجود۔ |

## سرکاری ذرائع سے تصدیق شدہ TinyASR حقائق

- Rust کریٹ `tinyasr` 0.1.0، ایڈیشن 2024، `crate-type = ["rlib", "staticlib"]`، خصوصیات `std` (ڈیفالٹ) اور `c-api`، **صفر انحصار**۔ مقامی بلڈ: `cargo build --release --features c-api` ← `libtinyasr.a`، ہیڈر `include/tinyasr.h`، `include/tinylid.h`۔
- SIMD کرنل: ARM i8mm/dotprod/NEON، x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX، WASM SIMD128۔ صرف CPU۔
- Hugging Face `TelegramMessenger/TinyASR` پر ماڈلز: `models/*.tzf.gz` (38 پیک)، `tinylid.bin.gz` (~4 MiB، 78 زبانیں)، `tinypar.tpar.gz` (~700 KB)، `silero_vad.onnx.gz`۔ `checkpoints/float32/` کے تحت Float32 چیک پوائنٹ آخری صارفین کو کبھی ڈاؤن لوڈ نہیں کرنے چاہئیں۔
- فارسی: FLEURS WER/CER 5.5/1.9، Common Voice 17 11.7/3.1 (اپ اسٹریم بینچ مارک، پیک 34.2 MiB)۔ انگریزی: 7.8/3.4 FLEURS، 13.5/6.6 CV17۔ یہ اپ اسٹریم اعداد ہیں، ہماری پیمائش نہیں۔
- `en-fa` پیک موجود، لہٰذا ڈیفالٹ فارسی+انگریزی تنصیب دو پیک کے بجائے ایک ~35 MiB ڈاؤن لوڈ ہو سکتی ہے۔
- لائسنس: لائبریری اور ماڈلز کے لیے GPL-3.0-or-later؛ اپ اسٹریم صراحتاً تقسیم کنندگان سے ایپ سورس جاری کرنے کو کہتا ہے۔ Silero VAD MIT؛ تربیتی ڈیٹا YODAS v3 CC BY 3.0 (انتساب درکار)۔

## یہ منصوبہ مختلف کیا کرتا ہے

1. Whisper کے بجائے TinyASR اول: ایک ~35 MiB پیک fa+en کو ڈھانپتا ہے، حوالوں میں 148 MB–1.6 GB Whisper ڈاؤن لوڈ کے مقابلے۔
2. کوئی کلاؤڈ نہیں، کوئی اکاؤنٹ نہیں، کوئی API کلید نہیں، کوئی ٹیلی میٹری نہیں — بالکل، موڈ کے طور پر نہیں۔
3. فارسی/انگریزی درجہ اول: RTL UI، مخلوط fa/en املا، fa لغت۔
4. حقیقی Android IME (InputMethodService) اور مطابقت پذیر iOS ڈیزائن (کی بورڈ توسیعات کو مائیکروفون رسائی نہیں؛ ریکارڈنگ حاوی ایپ میں، متن App Group کے ذریعے توسیع داخل کرتی ہے)۔
5. پوری مصنوع کے لیے GPL-3.0-or-later، TinyASR ذمہ داریوں سے مطابقت، اجازتی لائسنس کا بہانہ نہیں۔

## بنا کر توثیق کے کھلے سوالات (فرض نہیں)

- `tinyasr` 0.1.0 کی درست Rust API سطح (اسٹریمنگ سیشن قسم، آڈیو فارمیٹ: متوقع نمونہ شرح/چینل، تھریڈنگ ماڈل، منسوخی)۔
- آیا کریٹ crates.io پر شائع ہے یا پن شدہ git انحصار ہونا چاہیے؛ دونوں صورت کمٹ سے پن کریں۔
- ماڈل فائل لوڈنگ: `.tzf.gz` اسٹریمنگ لوڈ بمقابلہ ڈی کمپریس شدہ `.tzf`۔
- Linux ARM64، Windows ARM64، macOS Intel پر رویہ (SIMD متبادل)۔
- iOS کی بورڈ توسیع میموری حدود بمقابلہ ~46 MB ماڈل RAM: ماڈل غالباً توسیع میں نہیں رہ سکتا؛ حاوی ایپ میں رہنا چاہیے۔

## نام

اصل کار نام "VoxType" کم از کم تین عوامی آواز ٹائپنگ منصوبوں سے ٹکراتا ہے (zkwi/VoxType، melody0709/VoxType، prskid1000/voxtype)۔ منصوبے کا نام 2026-12-28 کو **AvaType** (آواتایپ) رکھا گیا۔

_یہ ابتدائی/مشینی ترجمہ ہے؛ اس کی بہتری خوش آمدید ہے۔_
