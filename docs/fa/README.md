# آواتایپ — AvaType

[English](README.md) | **فارسی**

[Afrikaans](README.af.md) · [አማርኛ](README.am.md) · [العربية](README.ar.md) · [অসমীয়া](README.as.md) · [Azərbaycan](README.az.md) · [Башҡорт](README.ba.md) · [Беларуская](README.be.md) · [Български](README.bg.md) · [বাংলা](README.bn.md) · [Bosanski](README.bs.md) · [Čeština](README.cs.md) · [Dansk](README.da.md) · [Deutsch](README.de.md) · [Ελληνικά](README.el.md) · [English](README.md) · [Español](README.es.md) · [Eesti](README.et.md) · [فارسی](README.fa.md) · [Suomi](README.fi.md) · [Français](README.fr.md) · [ગુજરાતી](README.gu.md) · [עברית](README.he.md) · [हिन्दी](README.hi.md) · [Hrvatski](README.hr.md) · [Magyar](README.hu.md) · [Հայերեն](README.hy.md) · [Bahasa Indonesia](README.id.md) · [Íslenska](README.is.md) · [Italiano](README.it.md) · [日本語](README.ja.md) · [ქართული](README.ka.md) · [Қазақша](README.kk.md) · [ខ្មែរ](README.km.md) · [ಕನ್ನಡ](README.kn.md) · [한국어](README.ko.md) · [کوردی](README.ku.md) · [Кыргызча](README.ky.md) · [ລາວ](README.lo.md) · [Lietuvių](README.lt.md) · [Latviešu](README.lv.md) · [Македонски](README.mk.md) · [മലയാളം](README.ml.md) · [Монгол](README.mn.md) · [मराठी](README.mr.md) · [Bahasa Melayu](README.ms.md) · [မြန်မာ](README.my.md) · [Nederlands](README.nl.md) · [Norsk](README.no.md) · [ଓଡ଼ିଆ](README.or.md) · [ਪੰਜਾਬੀ](README.pa.md) · [Polski](README.pl.md) · [Português](README.pt.md) · [Română](README.ro.md) · [Русский](README.ru.md) · [සිංහල](README.si.md) · [Slovenčina](README.sk.md) · [Slovenščina](README.sl.md) · [Shqip](README.sq.md) · [Српски](README.sr.md) · [Svenska](README.sv.md) · [தமிழ்](README.ta.md) · [తెలుగు](README.te.md) · [Тоҷикӣ](README.tg.md) · [ไทย](README.th.md) · [Türkmen](README.tk.md) · [Türkçe](README.tr.md) · [Татарча](README.tt.md) · [Українська](README.uk.md) · [اردو](README.ur.md) · [Oʻzbek](README.uz.md) · [Tiếng Việt](README.vi.md) · [粵語](README.yue.md) · [中文](README.zh.md)


تایپ صوتی رایگان، متن‌باز و **آفلاین** برای لینوکس، ویندوز، مک،
اندروید و iOS. فارسی و انگلیسی درجه‌یک‌اند. با مدل‌های INT4
TinyASR تلگرام: کل پکیج فارسی + انگلیسی — بازشناس، تشخیص فعالیت
صدا، تشخیص زبان و پاراگراف‌بندی — فقط **۳۶٫۶ مگابایت** دانلود
یک‌باره است. بعد از آن همه‌چیز آفلاین کار می‌کند.

بدون حساب کاربری. بدون ابر. بدون کلید API. بدون اشتراک. بدون
ردیابی. صدای شما هرگز از دستگاه خارج نمی‌شود.

## وضعیت

ابتدای توسعه (۰٫۱٫۰، منتشرنشده). وضعیت واقعی با برچسب مدرک تست:

| بخش | وضعیت |
|---|---|
| اعتبارسنجی موتور TinyASR (فارسی/انگلیسی) | ✅ اندازه‌گیری روی لینوکس — [گزارش](docs/en/tinyasr-validation.md) |
| هسته Rust (مدیر مدل، صدا، متن، ذخیره‌سازی) | ✅ تست واحد و یکپارچه |
| خط فرمان (`download-model`، `transcribe`، `doctor`) | ✅ سرتاسری روی لینوکس |
| اپ دسکتاپ (Tauri 2، فارسی راست‌چین/انگلیسی) | ✅ فرانت‌اند و بک‌اند ساخته شد؛ تست میکروفون واقعی مانده |
| اپ اندروید + کیبورد صوتی IME | 🟡 کد کامل؛ دروازه کامپایل CI است |
| اپ iOS + اکستنشن کیبورد | 🟡 کد کامل؛ بیلد شبیه‌ساز بدون امضا در CI |
| CI/CD (تست، باندل، APK/AAB، انتشار) | ✅ ورک‌فلوها نوشته شد |

هیچ‌چیز روی گوگل‌پلی یا اپ‌استور منتشر نشده است.

## چطور کار می‌کند

- **موتور:** TinyASR با نشست استریمینگ، متن زنده، تشخیص پایان جمله،
  نشانه‌گذاری و برچسب زمانی کلمات. هر بازشناسی دقیقاً یک زبان دارد؛
  حالت «خودکار» اول زبان را با tinylid تشخیص می‌دهد.
- **مدل‌ها:** یک بار از Hugging Face دانلود، در
  `models/manifest.json` قفل، با SHA-256 تأیید و به‌صورت اتمیک نصب
  می‌شوند. نصب دستی/آفلاین از فایل `.gz` محلی هم ممکن است.
- **دسکتاپ:** میان‌بر سراسری Alt+Space هرجا سکو اجازه دهد، سینی
  سیستم، درج متن با جایگزین کلیپ‌بورد. روی **ویلند** میان‌بر سراسری
  دست کامپوزیتور است؛ یک میان‌بر کامپوزیتور را به `avatype --toggle`
  وصل کنید.
- **اندروید:** اپ بومی + کیبورد صوتی واقعی (IME) قابل انتخاب در
  تنظیمات سیستم؛ متن در هر فیلدی درج می‌شود.
- **iOS:** اکستنشن کیبورد به میکروفون دسترسی ندارد (محدودیت اپل،
  دور زده نمی‌شود). در اپ آواتایپ ضبط می‌کنید و کیبورد متن را از
  App Group مشترک درج می‌کند. کپی/اشتراک‌گذاری هم هست.

## عملکرد اندازه‌گیری‌شده (لینوکس، صدای مصنوعی تمیز)

- فارسی ۸٫۲ ثانیه: کلمه‌به‌کلمه درست در ۳۱۸ میلی‌ثانیه
  (حدود ۲۵ برابر سریع‌تر از زمان واقعی)، تشخیص زبان با اطمینان ۹۵٪.
- انگلیسی ۶٫۸ ثانیه: کامل درست، ۳۸۳ میلی‌ثانیه.
- بارگذاری مدل ۰٫۳ تا ۰٫۹ ثانیه؛ مصرف رم ۸۰ تا ۹۵ مگابایت.
- باینری خط فرمان ۴٫۱ مگابایت؛ دسکتاپ ۲۱ مگابایت.

دقت با میکروفون واقعی و عملکرد روی گوشی هنوز باید اندازه‌گیری شود؛
صدای مصنوعی از صدای واقعی آسان‌تر است.

## ساخت از سورس

```sh
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto
cd apps/desktop && npm ci && npm run tauri dev
```

## مستندات

- [پژوهش پروژه‌های مشابه](docs/en/research.md)
- [معماری](docs/en/architecture.md)
- [اعتبارسنجی TinyASR](docs/en/tinyasr-validation.md)
- [یادداشت سکوها و محدودیت‌ها](docs/fa/platforms.md)
- [حریم خصوصی](docs/fa/privacy.md)
- [رفع اشکال](docs/fa/troubleshooting.md)

## مجوز

GPL-3.0-or-later. کد و مدل‌های TinyASR تحت همین مجوزند؛ Silero VAD
مجوز MIT دارد و داده آموزشی YODAS v3 مجوز CC BY 3.0. انتساب کامل در
[NOTICE](NOTICE).
