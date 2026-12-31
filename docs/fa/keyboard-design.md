# طراحی کیبورد و پوشش زبان‌ها (0.5.7)

آواتایپ محصولی فقط فارسی نیست. فارسی نقطهٔ قوت است — دیکتهٔ
آفلاین فارسی و کلید اختصاصی نیم‌فاصله — نه مرز محصول: هر
**73 زبان صوتی** (38 پک؛ عدد مانیفست 73 کد زبان است و با
`models/manifest.json` راستی‌آزمایی شده) روی کیبورد اندروید
تایپ‌پذیرند و محیط برنامه به انگلیسی و فارسی و عربی کامل
است و برای 70 زبان دیگر فال‌بک مستند انگلیسی دارد.

## تغییرات 0.5.7

کیبورد قبلی نوار بزرگ «بگو» و دکمهٔ «باز کردن آواتایپ» را
روی ردیف‌های فشردهٔ دوازده‌تایی فارسی می‌نشاند؛ نزدیک دو
برابر ارتفاع یک کیبورد بالغ. حالا:

- صدا دکمهٔ میکروفون در نوار ابزار است، همیشه دیده می‌شود
  (کنار پیشنهادها هم)، با چیپ زبان دیکته. مشکلات راه‌اندازی
  یک بنر باریک نشان می‌دهد.
- هنگام ضبط، پنل صدای فشرده (وضعیت، پیش‌نمایش زنده،
  مکث/لغو/پایان) جای ردیف‌های کلید را می‌گیرد.
- فارسی: یازده کلید در هر ردیف حروف (چ در ردیف سوم)،
  گلیف‌های وسط‌چین نوری، کلید اختصاصی نیم‌فاصله.
- هندسه ریسپانسیو است (`KeyboardGeometry`): از عرض و جهت و
  مقیاس ارتفاع کاربر؛ حدود 262dp روی گوشی معمولی 392dp و
  کوتاه‌تر در حالت افقی. هیچ ابعاد پیکسلی ثابتی نیست.
- اکشن‌های نوار ابزار (کلیپ‌بورد/ایموجی/مکان‌نما/تنظیمات)
  در تنظیمات قابل پیکربندی‌اند؛ صدا همیشه می‌ماند. لرزش
  کلید اختیاری است.
- ضربه روی کره زبان‌های فعال کیبورد را می‌چرخاند؛ فشردن
  طولانی انتخاب‌گر هر 73 زبان را باز می‌کند. زبان تایپ و
  زبان دیکته مستقل‌اند.

## صداقت چیدمان

زبان‌های لاتین/سیریلیک/عربی‌نویس/عبری/یونانی/ارمنی/گرجی
چیدمان استاندارد حروف با گونه‌های فشردن طولانی دارند.
خط‌های هندی و اتیوپی و جنوب‌شرق آسیا شبکهٔ الفبا دارند
(مصوت‌های مستقل + همخوان‌ها)؛ نشانه‌های ترکیبی فراتر از
شبکه هنوز پوشش ندارند. ژاپنی شبکهٔ کانا و کره‌ای شبکهٔ
جاموست. چینی و کانتونی چیدمان لاتین (پین‌یین/جیوت‌پینگ)
دارند — **موتور کاندید/ترکیب وجود ندارد**، پس نویسهٔ هان
هنوز تایپ نمی‌شود؛ دیکتهٔ zh/yue عادی کار می‌کند. فهرست
واژهٔ پیشنهاد فقط فارسی و انگلیسی است.

## جدول پوشش

| کد | زبان | بومی | صدا | چیدمان کیبورد | رشته‌های محیط | راست‌به‌چپ |
|---|---|---|---|---|---|---|
| af | Afrikaans | Afrikaans | yes | Latin + long-press diacritics | English fallback | no |
| am | Amharic | አማርኛ | yes | alphabet grid | English fallback | no |
| ar | Arabic | العربية | yes | standard letter arrangement | full | yes |
| as | Assamese | অসমীয়া | yes | alphabet grid | English fallback | no |
| az | Azerbaijani | Azərbaycan | yes | Latin + long-press diacritics | English fallback | no |
| ba | Bashkir | Башҡорт | yes | standard letter arrangement | English fallback | no |
| be | Belarusian | Беларуская | yes | standard letter arrangement | English fallback | no |
| bg | Bulgarian | Български | yes | standard letter arrangement | English fallback | no |
| bn | Bengali | বাংলা | yes | alphabet grid | English fallback | no |
| bs | Bosnian | Bosanski | yes | Latin + long-press diacritics | English fallback | no |
| cs | Czech | Čeština | yes | Latin + long-press diacritics | English fallback | no |
| da | Danish | Dansk | yes | Latin + long-press diacritics | English fallback | no |
| de | German | Deutsch | yes | Latin + long-press diacritics | English fallback | no |
| el | Greek | Ελληνικά | yes | standard letter arrangement | English fallback | no |
| en | English | English | yes | hand-tuned standard | full | no |
| es | Spanish | Español | yes | Latin + long-press diacritics | English fallback | no |
| et | Estonian | Eesti | yes | Latin + long-press diacritics | English fallback | no |
| fa | Persian | فارسی | yes | hand-tuned standard | full | yes |
| fi | Finnish | Suomi | yes | Latin + long-press diacritics | English fallback | no |
| fr | French | Français | yes | Latin + long-press diacritics | English fallback | no |
| gu | Gujarati | ગુજરાતી | yes | alphabet grid | English fallback | no |
| he | Hebrew | עברית | yes | standard letter arrangement | English fallback | yes |
| hi | Hindi | हिन्दी | yes | alphabet grid | English fallback | no |
| hr | Croatian | Hrvatski | yes | Latin + long-press diacritics | English fallback | no |
| hu | Hungarian | Magyar | yes | Latin + long-press diacritics | English fallback | no |
| hy | Armenian | Հայերեն | yes | standard letter arrangement | English fallback | no |
| id | Indonesian | Bahasa Indonesia | yes | Latin + long-press diacritics | English fallback | no |
| is | Icelandic | Íslenska | yes | Latin + long-press diacritics | English fallback | no |
| it | Italian | Italiano | yes | Latin + long-press diacritics | English fallback | no |
| ja | Japanese | 日本語 | yes | kana grid | English fallback | no |
| ka | Georgian | ქართული | yes | standard letter arrangement | English fallback | no |
| kk | Kazakh | Қазақша | yes | standard letter arrangement | English fallback | no |
| km | Khmer | ខ្មែរ | yes | alphabet grid | English fallback | no |
| kn | Kannada | ಕನ್ನಡ | yes | alphabet grid | English fallback | no |
| ko | Korean | 한국어 | yes | jamo grid | English fallback | no |
| ku | Kurdish | کوردی | yes | standard letter arrangement | English fallback | yes |
| ky | Kyrgyz | Кыргызча | yes | standard letter arrangement | English fallback | no |
| lo | Lao | ລາວ | yes | alphabet grid | English fallback | no |
| lt | Lithuanian | Lietuvių | yes | Latin + long-press diacritics | English fallback | no |
| lv | Latvian | Latviešu | yes | Latin + long-press diacritics | English fallback | no |
| mk | Macedonian | Македонски | yes | standard letter arrangement | English fallback | no |
| ml | Malayalam | മലയാളം | yes | alphabet grid | English fallback | no |
| mn | Mongolian | Монгол | yes | standard letter arrangement | English fallback | no |
| mr | Marathi | मराठी | yes | alphabet grid | English fallback | no |
| ms | Malay | Bahasa Melayu | yes | Latin + long-press diacritics | English fallback | no |
| my | Burmese | မြန်မာ | yes | alphabet grid | English fallback | no |
| nl | Dutch | Nederlands | yes | Latin + long-press diacritics | English fallback | no |
| no | Norwegian | Norsk | yes | Latin + long-press diacritics | English fallback | no |
| or | Odia | ଓଡ଼ିଆ | yes | alphabet grid | English fallback | no |
| pa | Punjabi | ਪੰਜਾਬੀ | yes | alphabet grid | English fallback | no |
| pl | Polish | Polski | yes | Latin + long-press diacritics | English fallback | no |
| pt | Portuguese | Português | yes | Latin + long-press diacritics | English fallback | no |
| ro | Romanian | Română | yes | Latin + long-press diacritics | English fallback | no |
| ru | Russian | Русский | yes | standard letter arrangement | English fallback | no |
| si | Sinhala | සිංහල | yes | alphabet grid | English fallback | no |
| sk | Slovak | Slovenčina | yes | Latin + long-press diacritics | English fallback | no |
| sl | Slovenian | Slovenščina | yes | Latin + long-press diacritics | English fallback | no |
| sq | Albanian | Shqip | yes | Latin + long-press diacritics | English fallback | no |
| sr | Serbian | Српски | yes | standard letter arrangement | English fallback | no |
| sv | Swedish | Svenska | yes | Latin + long-press diacritics | English fallback | no |
| ta | Tamil | தமிழ் | yes | alphabet grid | English fallback | no |
| te | Telugu | తెలుగు | yes | alphabet grid | English fallback | no |
| tg | Tajik | Тоҷикӣ | yes | standard letter arrangement | English fallback | no |
| th | Thai | ไทย | yes | alphabet grid | English fallback | no |
| tk | Turkmen | Türkmen | yes | Latin + long-press diacritics | English fallback | no |
| tr | Turkish | Türkçe | yes | Latin + long-press diacritics | English fallback | no |
| tt | Tatar | Татарча | yes | standard letter arrangement | English fallback | no |
| uk | Ukrainian | Українська | yes | standard letter arrangement | English fallback | no |
| ur | Urdu | اردو | yes | standard letter arrangement | English fallback | yes |
| uz | Uzbek | Oʻzbek | yes | Latin + long-press diacritics | English fallback | no |
| vi | Vietnamese | Tiếng Việt | yes | Latin + long-press diacritics | English fallback | no |
| yue | Cantonese | 粵語 | yes | Latin (pinyin/jyutping), no candidate engine | English fallback | no |
| zh | Chinese | 中文 | yes | Latin (pinyin/jyutping), no candidate engine | English fallback | no |
