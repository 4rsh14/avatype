# نصب آواتایپ

برچسب وضعیت: **پیاده‌سازی‌شده** = در نسخهٔ منتشرشده هست ·
**در حال توسعه** = 0.5.0، هنوز منتشر نشده · **برنامه‌ریزی‌شده** =
ساخته نشده. نسخهٔ منتشرشدهٔ فعلی **v0.4.0** است و هیچ دانلود
0.5.0 وجود ندارد؛ هرچه پایین‌تر به فایل‌های 0.5.0 اشاره می‌کند
فقط هنگام انتشار 0.5.0 فعال می‌شود.

## دسکتاپ (لینوکس/ویندوز/مک) — سه مسیر

### ۱. از ایجنت هوش مصنوعی بخواهید (پرامپت قابل کپی)

این پرامپت را در ایجنتی با دسترسی ترمینال بچسبانید (قبلش مثل هر
پرامپتِ اجراکنندهٔ دستور، مرورش کنید):

```text
Install AvaType (offline voice typing, GPL-3.0-or-later) on this
machine:
1. Detect the OS and CPU architecture.
2. Go to https://github.com/4rsh14/avatype/releases and pick the
   latest published (non-prerelease) release. Do not invent a
   version or URL; if unsure, list the release assets first.
3. Download the desktop artifact matching this OS/arch AND the
   release SHA256SUMS.txt.
4. Verify the artifact's SHA-256 against SHA256SUMS.txt. Stop and
   report if it does not match.
5. Install using the documented method for the format; request
   admin only if the format requires it. macOS is ad-hoc signed
   (right-click -> Open first launch); Windows is unsigned
   (SmartScreen warning expected).
6. Optionally install avatype-agent from the same release if
   present, verify its checksum, and show the MCP config snippet.
7. Launch AvaType once, confirm it starts, and report exactly what
   was installed and verified. No untrusted scripts.
```

### ۲. نصب‌کنندهٔ تک‌خطی (راستی‌آزمایی‌شده؛ «دانلود و سپس اجرا» بهتر است)

نصب‌کننده‌ها در همین ریپو هستند (`scripts/install.sh` و
`scripts/install.ps1`): معماری را تشخیص می‌دهند، فایل و
`SHA256SUMS.txt` را از انتشار GitHub می‌گیرند، SHA-256 را
راستی‌آزمایی می‌کنند و بعد نصب می‌کنند.

```sh
curl -fsSLO https://raw.githubusercontent.com/4rsh14/avatype/dev/scripts/install.sh
less install.sh          # اول بررسی کنید
sh install.sh --dry-run  # نمایش اینکه چه اتفاقی می‌افتد
sh install.sh            # نصب آخرین نسخهٔ منتشرشده
sh install.sh --version 0.4.0 --agent
```

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/4rsh14/avatype/dev/scripts/install.ps1 -OutFile install.ps1
notepad install.ps1
.\install.ps1 -DryRun
.\install.ps1
```

لوله‌کردن کورکورانه به شل (`curl ... | sh`) تنها مسیر نیست و
توصیه نمی‌شود؛ راستی‌آزمایی چک‌سام داخل نصب‌کننده فایل برنامه را
پوشش می‌دهد، نه خود اسکریپت را. گزینهٔ `--agent` با انتشار حاوی
فایل‌های agent (0.5.0) فعال می‌شود؛ در برابر v0.4.0 صادقانه گزارش
می‌دهد که چنین فایلی در آن انتشار نیست.

### ۳. دانلود مستقیم

فایل‌های هر سکو با برچسب معماری/نسخه/قالب و چک‌سام:
[انتشارهای GitHub](https://github.com/4rsh14/avatype/releases) و
[صفحهٔ پروژه/دانلود](https://4rsh14.github.io/avatype/). هر دانلود
را با `SHA256SUMS.txt` همان انتشار راستی‌آزمایی کنید.

واقعیت امضا (در 0.5.0 بدون تغییر): مک ad-hoc و بدون notarize
(اجرای اول: راست‌کلیک ← Open)؛ ویندوز بدون امضا (هشدار
SmartScreen)؛ لینوکس بدون امضا. چک‌سام سازوکار یکپارچگی است.

نیازمندی‌ها: سیستم ۶۴بیتی، حدود ۱۰۰ مگابایت برای برنامه به‌علاوهٔ
36.6 تا 46.3 مگابایت برای هر بستهٔ مدل انتخابی (یک‌بار، داخل
برنامه، با راستی‌آزمایی SHA-256)، میکروفون. بدون حساب و کلید API.
FFmpeg فقط وابستگی اختیاری سیستمی برای رونویسی فایل مدیاست (هرگز
باندل یا خودکار نصب نمی‌شود).

## اندروید

1. APK امضاشده را از [صفحهٔ پروژه](https://4rsh14.github.io/avatype/)
   بگیرید (کلید خودامضا؛ اثرانگشت گواهی SHA-256:
   `77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`).
   انتشار GitHub به‌جای آن APK دیباگِ برچسب‌دار فقط برای تست
   دارد. از 0.5.1 این یک برنامهٔ تستی جداست (**آواتایپ Debug**،
   `app.avatype.debug`) که کنار نسخهٔ امضاشده نصب می‌شود —
   به‌روزرسانی آن نیست و کیبوردش ورودی جداگانه‌ای در تنظیمات
   سیستم دارد. فقط نصب دیباگ قبل از 0.5.1 (که شناسه‌اش
   `app.avatype` بود) باید یک بار حذف شود — با از دست رفتن
   داده‌های برنامه‌اش — تا APK امضاشده نصب شود. هرگز APK بدون
   امضا نصب نکنید (اندروید ردش می‌کند).
2. هنگام پرسش اندروید، نصب از مرورگر/فایل‌ها را اجازه دهید.
3. آواتایپ را باز کنید، بستهٔ مدل بگیرید، اجازهٔ میکروفون بدهید.
4. فعال‌سازی کیبورد: تنظیمات ← سیستم ← زبان‌ها و ورودی ← کیبورد
   روی صفحه ← مدیریت کیبوردها ← **AvaType** را فعال کنید.
5. پیش‌فرض‌کردن (اختیاری): همان مسیر ← کیبورد پیش‌فرض ←
   **AvaType**، یا از دکمهٔ تعویض کیبورد در هر فیلد متنی.
6. به‌روزرسانی: APK امضاشدهٔ جدید را روی قبلی نصب کنید (همان گواهی،
   داده‌ها می‌مانند). رفع اشکال: [troubleshooting.md](troubleshooting.md)
   و [android-keyboard.md](android-keyboard.md).

مجوزها: میکروفون (دیکته). تشخیص گفتار به شبکه نیاز ندارد؛ تنها
استفاده از شبکه دانلود مدل است. کیبورد متن تایپ‌شده را جمع‌آوری یا
ارسال نمی‌کند؛ پیشنهاد واژه و کلیپ‌بورد روی دستگاه می‌مانند و در
فیلد رمز غیرفعال‌اند.

## iOS — وضعیت صادقانه

**امروز نصب مستقیم پشتیبانی نمی‌شود.** نسخهٔ App Store/TestFlight
و IPA امضاشده وجود ندارد (حساب Apple Developer می‌خواهد).
انتشارها فقط بیلد برچسب‌دار و بدون امضای **شبیه‌ساز** دارند که
روی آیفون نصب نمی‌شود. توسعه‌دهندگان می‌توانند از سورس بسازند و با
AltStore/SideStore و Apple ID رایگان سایدلود کنند. اکستنشن کیبورد
iOS به میکروفون دسترسی ندارد (محدودیت اپل، هرگز دور زده نمی‌شود):
در برنامه ضبط کنید، از کیبورد درج کنید.

## avatype-agent (مستقل، بدون رابط گرافیکی) — در حال توسعه (0.5.0)

باینری تکی برای ایجنت‌ها: MCP روی stdio + CLI، بدون رابط گرافیکی،
بدون دیمن، بدون شنوندهٔ شبکه؛ تکامل `avatype-mcp` نسخهٔ 0.3.0 با
حفظ نام قبلی به‌صورت alias. راهنمای کامل:
[agent-integration/](agent-integration/README.md). تا انتشار 0.5.0
از سورس بسازید؛ آرشیوهای `AvaType-Agent-<version>-<os>-<arch>.*`
با انتشار 0.5.0 می‌آیند.

## حذف نصب

- دسکتاپ: برنامه را با سازوکار سیستم حذف کنید؛ داده/مدل‌ها در
  پوشهٔ دادهٔ برنامه‌اند (تنظیمات ← حریم خصوصی نشانش می‌دهد).
- اندروید: برنامه را حذف کنید؛ اگر کیبورد پیش‌فرض است اول در
  تنظیمات سیستم عوضش کنید.
- Agent: باینری و پوشهٔ پیکربندی‌اش را حذف کنید؛ هیچ سرویسی نصب
  نمی‌کند.
