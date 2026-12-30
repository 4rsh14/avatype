# انجینئرنگ رپورٹ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 کی ایماندار حالت (غیر جاری شدہ)۔ ثبوت لیبل: کمپائل شدہ / یونٹ / انضمام / ایمولیٹر / جسمانی۔

## نافذ شدہ

- لائسنس سمیت Voquill، Handy، OpenWhispr، JDrechsler/speech-to-text اور TinyASR کی **تحقیق** ([research.md](research.md))۔ نام VoxType (≥3 منصوبوں سے ٹکراؤ) سے AvaType بدلا۔
- **Rust کور** (`avatype-core`): پن شدہ ماڈل مینی فیسٹ، دوبارہ شروع قابل SHA-256 تصدیق شدہ ایٹمی ماڈل ڈاؤن لوڈ (+ دستی آف لائن تنصیب، پراکسی/NO_PROXY ہینڈلنگ)، آڈیو پائپ لائن مددگار، fa/en متن معمول سازی، شناخت تعصب کے ساتھ حسب ضرورت لغت، مقامی ترتیبات/تاریخ، `AsrEngine` خصلت + اسٹریمنگ سیشن اور زبان شناخت کے ساتھ TinyASR نفاذ۔
- **CLI** (`avatype`): `download-model`، `transcribe` (fa/en/auto)، `doctor`۔ 4.1 MB بائنری۔
- **ڈیسک ٹاپ** (Tauri 2 + React/TS، fa RTL + en): مائیک گرفت (cpal)، براہ راست جزوی کے ساتھ اسٹریمنگ املا، آٹو زبان شناخت، کلپ بورڈ متبادل کے ساتھ داخل کرنا، ٹرے، Alt+Space عالمی شارٹ کٹ، Wayland کے لیے `--toggle`/`--cancel` سنگل انسٹنس ریموٹ، تاریخ۔
- **Android** (Kotlin): ماڈل ڈاؤن لوڈ اور املا کے ساتھ ایپ، کسی بھی فیلڈ میں متن داخل کرنے والا حقیقی IME آواز کی بورڈ، JNI FFI پر۔
- **iOS** (SwiftUI + UIKit توسیع): حاوی ایپ ریکارڈ اور نقل کرتی ہے؛ کی بورڈ توسیع App Group کے ذریعے داخل کرتی ہے (توسیعات کو مائیکروفون رسائی نہیں — دستاویزی، نظرانداز نہیں)۔
- **FFI** (`avatype-ffi`): کور پر C ABI + JNI بائنڈنگ۔
- **CI/CD:** CI (Linux/Windows/macOS پر fmt/clippy/ٹیسٹ، فرنٹ اینڈ بلڈ، مینی فیسٹ توثیق)، ڈیسک ٹاپ بنڈل (AppImage/DEB/RPM، MSI/NSIS، DMG)، موبائل (cargo-ndk کے ذریعے APK/AAB، iOS سمیلیٹر)، SHA256SUMS کے ساتھ ٹیگ شدہ ریلیز، کوڈ معیار اور سیکیورٹی ورک فلو، dependabot، ایشو/PR ٹیمپلیٹ۔
- **دستاویزات:** دو لسانی README، تحقیق، معماری، توثیق، پلیٹ فارم، رازداری، خرابی دور کرنا؛ CONTRIBUTING، SECURITY، CODE_OF_CONDUCT، CHANGELOG، LICENSE، NOTICE۔

## واقعی ٹیسٹ شدہ

| ٹیسٹ | ثبوت |
|---|---|
| TinyASR fa/en نقل، LID، اسٹریمنگ، ٹائم اسٹیمپ | انضمام، Linux x86_64، مصنوعی Piper گفتگو، لفظ بہ لفظ کامل |
| حقیقی ڈاؤن لوڈ کے مقابلے ماڈل مینی فیسٹ چیک سم | انضمام |
| ڈاؤن لوڈ دوبارہ شروع (Range)، مختصر پڑھت دوبارہ کوشش، چیک سم مسترد، ایٹمی تنصیب | یونٹ (مقامی HTTP سرور) |
| آڈیو مونو/ری سیمپل/رنگ بفر/خاموشی، متن لغت/وقفہ/RTL، اسٹوریج راؤنڈ ٹرپ | یونٹ (8 کور ٹیسٹ) |
| TinyASR اپ اسٹریم ٹیسٹ سوٹ | یونٹ (32 ٹیسٹ) |
| CLI سرے سے سرے تک: تنصیب ← doctor ← fa/en auto نقل | انضمام، Linux |
| ڈیسک ٹاپ فرنٹ اینڈ بلڈ (tsc + vite) | کمپائل شدہ |
| ڈیسک ٹاپ Rust شیل `cargo check` + ریلیز بائنری (21 MB) | کمپائل شدہ، Linux |
| JNI خصوصیت کے ساتھ FFI کریٹ | کمپائل شدہ، Linux |
| ورک فلو YAML درستگی | پارس شدہ |

## ناپی گئی کارکردگی (یہ مشین: Linux x86_64 VM، 4 vCPU)

- fa 8.19 s: فائل پاس 318 ms (RTF 0.039)؛ CLI سرے سے سرے تک عمل شروع + ماڈل لوڈ سمیت 0.78–1.17 s دیوار؛ زیادہ سے زیادہ RSS 96 MB۔
- en 6.80 s: فائل پاس 383 ms (RTF 0.056)؛ CLI 0.63–0.67 s؛ RSS ~91 MB۔
- فی کلپ 20–23 جزوی کے ساتھ اسٹریمنگ برسٹ RTF 0.30–0.39۔
- LID ~105–114 ms، دونوں زبانوں p ≈ 0.95۔
- ماڈل پیک ڈاؤن لوڈ 36.6 MB؛ نصب شدہ 41 MB؛ لوڈ 0.3–0.9 s۔
- `benchmarks/run.sh` سے دہرائیں۔

انتباہ: مصنوعی صاف TTS گفتگو۔ حقیقی مائیکروفون درستگی، شور ماحول، لمبی ریکارڈنگ اور فون حرارت غیر ناپے۔

## ابھی غیر تصدیق شدہ / نامکمل

- **GitHub پش:** ریپوزٹری `4rsh14/avatype` موجود لیکن Muse GitHub کنیکٹر فی الحال صرف پڑھنے رسائی رکھتا ہے (لکھنے پر 403)؛ ابھی کچھ پش نہیں، لہٰذا CI کبھی نہیں چلا۔ پہلا پش Windows/macOS/Android/iOS کے لیے حقیقی کمپائل گیٹ ہوگا۔
- **Android:** مقامی طور پر کمپائل نہیں (ترقی ماحول میں SDK/NDK نہیں)؛ Kotlin + Gradle + JNI دستاویزی API کے مقابل لکھے گئے۔ ایمولیٹر اور جسمانی (Galaxy A52s) ٹیسٹ زیر التوا۔
- **iOS:** مقامی طور پر کمپائل نہیں (Xcode نہیں)؛ غیر دستخط شدہ سمیلیٹر بلڈ CI میں ہے۔ دستخط شدہ IPA کو دستخط راز درکار۔
- **ڈیسک ٹاپ حقیقی استعمال:** مائیکروفون گرفت، عالمی شارٹ کٹ اور متن داخل کرنے کو Arch/Wayland، Windows اور macOS پر جسمانی ٹیسٹ درکار۔ اوورلے ونڈو اور فی ایپ ترتیبات ابھی نہیں بنیں؛ ترتیبات UI کم سے کم (زبان + تاریخ)۔
- **حقیقی HTTPS پر ماڈل ڈاؤن لوڈ** ترقی سینڈ باکس سے نہیں آزمایا گیا (ایگریس پراکسی HTTP کلائنٹ مسترد کرتا ہے)؛ وہی کوڈ راستہ مقامی سرور دوبارہ شروع ٹیسٹ اور سیڈ فائل تنصیب سے ڈھکا ہے۔
- **HF ریویژن پننگ:** مینی فیسٹ چیک سم اور `main` ریویژن پن کرتا ہے؛ پہلی ریلیز سے پہلے کمٹ SHA پر پن کریں۔
- برانڈنگ تیار کردہ پلیس ہولڈر آئیکن؛ ابھی اسکرین شاٹ نہیں۔
- کوئی اسٹور اشاعت نہیں (Play/App Store) — ڈیزائن کے لحاظ سے، واضح اجازت اور اسناد درکار۔

## لائسنس ذمہ داریاں

- پوری مصنوع GPL-3.0-or-later (TinyASR کوڈ + ماڈلز اسے درکار کرتے ہیں)۔
- شامل شدہ TinyASR سورس پیکیجنگ فیلڈ کے سوا غیر ترمیم شدہ؛ `crates/tinyasr/VENDORED.md` پن شدہ کمٹ ریکارڈ کرتا ہے۔ Crates.io `tinyasr` 0.1.0 API v9 ہے، اس لیے API v10 شامل کرنا۔
- NOTICE Silero VAD (MIT) اور YODAS v3 (CC BY 3.0) انتساب رکھتا ہے۔ انحصار لائسنس سیکیورٹی ورک فلو میں چیک ہوتے ہیں؛ `cargo license` آؤٹ پٹ فی ریلیز جائزہ لینا چاہیے۔

_یہ ابتدائی/مشینی ترجمہ ہے؛ اس کی بہتری خوش آمدید ہے۔_

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
