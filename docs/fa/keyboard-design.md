# طراحی کیبورد و پوشش زبان‌ها (0.5.8)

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

## ممیزی چیدمان در 0.5.8

هر چیدمان با چیدمان استاندارد/پرمصرف ملی زبانش سنجیده شد.
ردیف‌های کلید جای فیزیکی‌اند و همیشه چپ‌به‌راست رندر
می‌شوند — از جمله فارسی و عربی و اردو و کردی و عبری. پیش
از 0.5.8 کانتینر راست‌به‌چپ این ردیف‌ها را آینه‌ای می‌کرد،
پس فارسی از چپ با چ ح خ ه ع شروع به نظر می‌رسید؛ داده
استاندارد بود، رندر برعکس بود. فارسی حالا دقیقاً
ISIRI/جی‌بورد است: ض ص ث ق ف غ ع ه خ ح ج / ش س ی ب ل ا ت ن
م ک گ / ظ ط ژ ز ر ذ د پ و چ، هر 32 حرف کلید اصلی‌اند (ژ
کلید خودش است، نه شیفت ز)، کلید شیفت نیست و آ/ؤ/ئ و
حرکت‌ها روی فشردن طولانی‌اند.

چیدمان‌های لاتین هرجا استاندارد QWERTY نیست ردیف ملی واقعی
دارند (QWERTZ آلمانی/چکی/اسلواکی/کرواتی/بوسنیایی/
اسلوونیایی/مجاری، AZERTY فرانسوی، Q ترکی با کلیدهای
ı/ğ/ş/ö/ç و i→İ، آذربایجانی، ñ اسپانیایی، ç پرتغالی،
å/æ/ø دانمارکی/نروژی، å/ö/ä سوئدی/فنلاندی، استونیایی،
ð/æ ایسلندی، oʻ/gʻ ازبکی). هرجا QWERTY + فشردن طولانی
خود استاندارد است (برنامه‌نویس لهستانی، لیتوانیایی،
لتونیایی، رومانیایی، آلبانیایی، ترکمنی، ویتنامی، هلندی،
ایتالیایی) همان می‌ماند و جدول می‌گوید.

## صداقت چیدمان

زبان‌های سیریلیک/عربی‌نویس/عبری/یونانی/ارمنی/گرجی چیدمان
استاندارد ملی دارند؛ حرف‌های لایهٔ شیفت فیزیکی گونهٔ
فشردن طولانی‌اند (گرجی თშჩძჟღჭ، مقدونی ѓќжш، صربی ђжش،
بلغاری щю، حرف‌های شیفتی اردو/کردی، تونوس یونانی).
حرف‌های اضافهٔ قزاقی و باشقیری ردیف خودشان را روی ЙЦУКЕН
دارند (چیدمان قبلی قزاقی ردیف بالا را با آن‌ها جایگزین
کرده و й ц у к е н г ш з х را از دست داده بود؛ ردیف‌های
اردو/کردی کلید تکراری و حرف گمشده داشتند — همه درست شد).
هندی/مراتی InScript با لایهٔ شیفتش است. بقیهٔ خط‌های هندی
و تایلندی/خمری/لائویی/برمه‌ای شبکهٔ الفبا + ردیف نشانهٔ
وابسته دارند تا واژهٔ واقعی ساخته شود؛ این‌ها
InScript/Kedmanee نیستند. امهری شبکهٔ فیدلِ مرتبهٔ پایه
است — مرتبه‌های مصوتی هنوز پوشش ندارند. ژاپنی شبکهٔ کانای
گوجوون با فشردن طولانی داکوتن/کانای کوچک است (بدون فلیک یا
تبدیل روماجی) و کره‌ای دوبئولسیک استاندارد با جاموی
تشدیدی شیفت است. چینی و کانتونی چیدمان لاتین
(پین‌یین/جیوت‌پینگ) دارند — **موتور کاندید/ترکیب وجود
ندارد**، پس نویسهٔ هان هنوز تایپ نمی‌شود؛ دیکتهٔ zh/yue
عادی کار می‌کند. فشردن طولانی فقط گونهٔ اول را می‌نشاند
(هنوز انتخاب‌گر بازشو نیست). فهرست واژهٔ پیشنهاد فقط
فارسی و انگلیسی است.

## جدول پوشش

| کد | زبان | بومی | صدا | چیدمان کیبورد | رشته‌های محیط | راست‌به‌چپ |
|---|---|---|---|---|---|---|
| af | Afrikaans | Afrikaans | yes | QWERTY + long-press diacritics | English fallback | no |
| am | Amharic | አማርኛ | yes | fidel grid, base order only (vowel orders not yet) | English fallback | no |
| ar | Arabic | العربية | yes | Arabic standard, ض leftmost (not mirrored) | full | yes |
| as | Assamese | অসমীয়া | yes | alphabet grid + dependent-sign row | English fallback | no |
| az | Azerbaijani | Azərbaycan | yes | Azerbaijani rows (ö/ı/ə/ç/ş keys, ğ long-press, i→İ) | English fallback | no |
| ba | Bashkir | Башҡорт | yes | ЙЦУКЕН + Bashkir extra-letter row | English fallback | no |
| be | Belarusian | Беларуская | yes | Belarusian ЙЦУКЕН (ў/і) | English fallback | no |
| bg | Bulgarian | Български | yes | Bulgarian BDS, щ/ю long-press | English fallback | no |
| bn | Bengali | বাংলা | yes | alphabet grid + dependent-sign row | English fallback | no |
| bs | Bosnian | Bosanski | yes | QWERTZ + long-press čćđšž | English fallback | no |
| cs | Czech | Čeština | yes | QWERTZ + long-press diacritics | English fallback | no |
| da | Danish | Dansk | yes | Danish rows (å/æ/ø keys) | English fallback | no |
| de | German | Deutsch | yes | QWERTZ, ü/ö/ä keys, ß long-press | English fallback | no |
| el | Greek | Ελληνικά | yes | Greek standard, tonos long-press | English fallback | no |
| en | English | English | yes | QWERTY hand-tuned | full | no |
| es | Spanish | Español | yes | Spanish rows, ñ key, accents long-press | English fallback | no |
| et | Estonian | Eesti | yes | Estonian rows (ü/ö/ä keys, õ long-press) | English fallback | no |
| fa | Persian | فارسی | yes | ISIRI/Gboard Persian hand-tuned, ض leftmost, ژ own key, no shift | full | yes |
| fi | Finnish | Suomi | yes | Finnish rows (å/ö/ä keys) | English fallback | no |
| fr | French | Français | yes | AZERTY, accents/ç long-press | English fallback | no |
| gu | Gujarati | ગુજરાતી | yes | alphabet grid + dependent-sign row | English fallback | no |
| he | Hebrew | עברית | yes | Hebrew standard, not mirrored | English fallback | yes |
| hi | Hindi | हिन्दी | yes | InScript (shift layer incl. independent vowels) | English fallback | no |
| hr | Croatian | Hrvatski | yes | QWERTZ + long-press čćđšž | English fallback | no |
| hu | Hungarian | Magyar | yes | QWERTZ, ő/é/á keys, other accents long-press | English fallback | no |
| hy | Armenian | Հայերեն | yes | Armenian Eastern phonetic incl. number-row letters | English fallback | no |
| id | Indonesian | Bahasa Indonesia | yes | QWERTY | English fallback | no |
| is | Icelandic | Íslenska | yes | Icelandic rows (ð/æ keys, þ long-press) | English fallback | no |
| it | Italian | Italiano | yes | QWERTY + long-press accents | English fallback | no |
| ja | Japanese | 日本語 | yes | gojūon kana grid, dakuten/small kana long-press (no flick) | English fallback | no |
| ka | Georgian | ქართული | yes | Georgian phonetic, თშჩძჟღჭ long-press | English fallback | no |
| kk | Kazakh | Қазақша | yes | ЙЦУКЕН + Kazakh extra-letter row | English fallback | no |
| km | Khmer | ខ្មែរ | yes | consonant grid + vowel-sign rows | English fallback | no |
| kn | Kannada | ಕನ್ನಡ | yes | alphabet grid + dependent-sign row | English fallback | no |
| ko | Korean | 한국어 | yes | dubeolsik, shifted tense jamo ㅃㅉㄸㄲㅆ | English fallback | no |
| ku | Kurdish | کوردی | yes | Sorani phonetic, خ/ع/غ/ڵ long-press, not mirrored | English fallback | yes |
| ky | Kyrgyz | Кыргызча | yes | ЙЦУКЕН + ң/ү/ө | English fallback | no |
| lo | Lao | ລາວ | yes | consonant grid + vowel/tone-sign rows | English fallback | no |
| lt | Lithuanian | Lietuvių | yes | QWERTY + long-press diacritics (standard) | English fallback | no |
| lv | Latvian | Latviešu | yes | QWERTY + long-press diacritics (standard) | English fallback | no |
| mk | Macedonian | Македонски | yes | Macedonian standard, ѓ/ќ/ж/ш long-press | English fallback | no |
| ml | Malayalam | മലയാളം | yes | alphabet grid + dependent-sign row | English fallback | no |
| mn | Mongolian | Монгол | yes | Mongolian Cyrillic (ү/ө) | English fallback | no |
| mr | Marathi | मराठी | yes | InScript (shift layer, ळ on shift-ल) | English fallback | no |
| ms | Malay | Bahasa Melayu | yes | QWERTY | English fallback | no |
| my | Burmese | မြန်မာ | yes | consonant grid + vowel/medial-sign rows | English fallback | no |
| nl | Dutch | Nederlands | yes | QWERTY + long-press diacritics | English fallback | no |
| no | Norwegian | Norsk | yes | Norwegian rows (å/æ/ø keys) | English fallback | no |
| or | Odia | ଓଡ଼ିଆ | yes | alphabet grid + dependent-sign row | English fallback | no |
| pa | Punjabi | ਪੰਜਾਬੀ | yes | alphabet grid + dependent-sign row | English fallback | no |
| pl | Polish | Polski | yes | QWERTY + long-press diacritics (Polish programmers standard) | English fallback | no |
| pt | Portuguese | Português | yes | Portuguese rows, ç key, accents long-press | English fallback | no |
| ro | Romanian | Română | yes | QWERTY + long-press ăâîșț | English fallback | no |
| ru | Russian | Русский | yes | ЙЦУКЕН | English fallback | no |
| si | Sinhala | සිංහල | yes | alphabet grid + dependent-sign rows | English fallback | no |
| sk | Slovak | Slovenčina | yes | QWERTZ + long-press diacritics | English fallback | no |
| sl | Slovenian | Slovenščina | yes | QWERTZ + long-press čšž | English fallback | no |
| sq | Albanian | Shqip | yes | QWERTY + long-press ç/ë | English fallback | no |
| sr | Serbian | Српски | yes | Serbian Cyrillic, ђ/ж/ш long-press | English fallback | no |
| sv | Swedish | Svenska | yes | Swedish rows (å/ö/ä keys) | English fallback | no |
| ta | Tamil | தமிழ் | yes | alphabet grid + dependent-sign row | English fallback | no |
| te | Telugu | తెలుగు | yes | alphabet grid + dependent-sign row | English fallback | no |
| tg | Tajik | Тоҷикӣ | yes | Tajik standard, ъ long-press | English fallback | no |
| th | Thai | ไทย | yes | consonant grid + vowel/tone rows (not Kedmanee) | English fallback | no |
| tk | Turkmen | Türkmen | yes | QWERTY + long-press diacritics | English fallback | no |
| tr | Turkish | Türkçe | yes | Turkish Q (ı/ğ/ş/i/ö/ç keys, ü long-press, i→İ) | English fallback | no |
| tt | Tatar | Татарча | yes | ЙЦУКЕН + ә/ө/җ/ң/һ | English fallback | no |
| uk | Ukrainian | Українська | yes | Ukrainian ЙЦУКЕН (ї/і/є/ґ) | English fallback | no |
| ur | Urdu | اردو | yes | Urdu phonetic, shifted letters long-press, not mirrored | English fallback | yes |
| uz | Uzbek | Oʻzbek | yes | QWERTY + oʻ/gʻ keys | English fallback | no |
| vi | Vietnamese | Tiếng Việt | yes | QWERTY + long-press tone letters (Telex-style base) | English fallback | no |
| yue | Cantonese | 粵語 | yes | Latin (jyutping), no candidate engine | English fallback | no |
| zh | Chinese | 中文 | yes | Latin (pinyin), no candidate engine | English fallback | no |
