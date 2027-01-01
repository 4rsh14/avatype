<div align="center">

# 🎙️ AvaType

### הקלדה קולית ללא חיבור לאינטרנט ב־73 שפות — חינמית, בקוד פתוח ופרטית מעצם התכנון

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**בלי חשבון · בלי ענן · בלי מפתח API · בלי מנוי · בלי טלמטריה**

הקול שלך אף פעם לא עוזב את המכשיר שלך.

</div>

<details>
<summary>🌍 קראו דף זה בשפה שלכם (73 שפות)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType היא אפליקציית **הקלדה קולית חינמית, בקוד פתוח ובעדיפות לעבודה ללא חיבור (offline-first)**
עבור Linux, Windows, macOS, Android ו־iOS, המופעלת על ידי מודלי
[TinyASR](https://github.com/dkaraush/tinyasr) INT4 של Telegram. בחרו את
השפה שלכם, הורידו את חבילת המודל שלה פעם אחת (**36.6–46.3 MB**, מאומתת ב־SHA-256),
והכתיבו בכל מקום — בלי אינטרנט, בלי חשבון ובלי מעקב.
פרסית ואנגלית מגיעות בחבילה משולבת אחת ומקבלות יחס ממדרגה ראשונה,
עם תמיכה מלאה ב־RTL.

## ✨ נקודות עיקריות

- **73 שפות, 38 חבילות מודל** — מפרסית וערבית ועד
  יפנית, הינדי, אוקראינית וקנטונזית. רק החבילה שתבחרו
  מורדת.
- **באמת ללא חיבור** — זיהוי דיבור, זיהוי פעילות קולית, זיהוי שפה
  וחלוקה לפסקאות, כולם רצים על המכשיר עצמו על ה־CPU.
- **מהירה וקטנה** — נמדדה כ־25× זמן אמת על CPU של מחשב נייד,
  80–95 MB RAM, ‏4 MB CLI, ‏21 MB קובץ בינארי לשולחן העבודה.
- **הכתבה בכל המערכת** — מקש קיצור גלובלי והזנת טקסט על
  שולחן העבודה, מקלדת קולית אמיתית (IME) ב־Android, ותהליך תקין של
  אפליקציה + הרחבת מקלדת ב־iOS.
- **טקסט חי** — תוצאות חלקיות בזרימה עם סימני פיסוק,
  אותיות גדולות, חותמות זמן למילים וזיהוי סוף תור.
- **פרטיות מעצם הארכיטקטורה** — בלי טלמטריה, בלי אנליטיקה, בלי העלאת
  אודיו, בלי הקלטות מתמשכות כברירת מחדל.

## 📊 ביצועים שנמדדו

Linux x86_64, דיבור סינתטי נקי (דיוק עם מיקרופון אמיתי עדיין
צריך להימדד — דיבור סינתטי קל יותר):

| בדיקה | תוצאה |
|---|---|
| פרסית, קטע של 8.2 שניות | מילה־במילה מושלם ב־318 ms ‏(RTF 0.039), זיהוי שפה p = 0.955 |
| אנגלית, קטע של 6.8 שניות | מילה־במילה מושלם ב־383 ms ‏(RTF 0.056) |
| טעינת מודל | 0.3–0.9 שניות |
| שיא RAM (כולל VAD + LID) | 80–95 MB |
| הורדת חבילת פרסית + אנגלית | 36.6 MB בסך הכול |

מדדי TinyASR מהמקור (לא שלנו): פרסית FLEURS WER 5.5,
אנגלית FLEURS WER 7.8. פרטים:
[אימות TinyASR](tinyasr-validation.md).

## 🖥️ פלטפורמות ומצב

פיתוח מוקדם (0.2.0, טרם שוחרר). ראיות הבדיקה מסומנות
בכנות — קומפילציה אינה אותו דבר כמו בדיקה פיזית.

| חלק | מצב |
|---|---|
| אימות מנוע TinyASR (fa/en) | ✅ נמדד על Linux x86_64 |
| ליבת Rust (מנהל מודלים, אודיו, טקסט, אחסון) | ✅ בדיקות יחידה + אינטגרציה |
| CLI ‏(`download-model`, `languages`, `transcribe`, `doctor`) | ✅ מקצה לקצה על Linux |
| אפליקציית שולחן עבודה (Tauri 2, ממשק כהה fa/en RTL, בורר כל השפות) | ✅ נבנית ב־CI; בדיקת מיקרופון/הזנה אמיתית ממתינה |
| אפליקציית Android + מקלדת IME קולית | 🟡 הקוד שלם, שער קומפילציה ב־CI |
| אפליקציית iOS + הרחבת מקלדת | 🟡 הקוד שלם, בניית סימולטור לא חתומה ב־CI |
| CI/CD (בדיקות, חבילות, APK/AAB, שחרורים מתויגים) | ✅ זרימות העבודה פעילות |

שום דבר לא פורסם ב־Google Play או ב־App Store.

## 🏗️ איך זה עובד

```mermaid
flowchart LR
    Mic["🎤 Microphone<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>language ID"]
    LID --> ASR["TinyASR INT4<br/>streaming + final pass"]
    ASR --> Text["Punctuation · timestamps<br/>dictionary · normalization"]
    Text --> Out["⌨️ Insert into any app"]
    Models["📦 Model pack 36.6–46.3 MB<br/>pinned + SHA-256"] -.-> ASR
```

- **מנוע:** TinyASR (מוטמע, Apache-2.0). בדיוק שפה
  אחת לכל זיהוי; מצב "auto" מריץ קודם זיהוי שפה.
- **מודלים:** מורדים פעם אחת מ־Hugging Face
  (`TelegramMessenger/TinyASR`), מקובעים ל־commit ב־
  [`models/manifest.json`](../../models/manifest.json), ניתנים לחידוש,
  מאומתים בסכום ביקורת, מותקנים באופן אטומי. נתמכת התקנה ידנית/ללא חיבור
  מקבצים מקומיים.
- **שולחן עבודה:** מקש קיצור גלובלי (Alt+Space) היכן שהפלטפורמה מאפשרת
  זאת, מגש מערכת, הזנה עם גיבוי ללוח העריכה. ב־**Wayland** קיצורי דרך
  גלובליים נשלטים על ידי ה־compositor — קשרו במקום זאת קיצור של ה־compositor
  אל `avatype --toggle`.
- **Android:** אפליקציה מקורית וגם מקלדת קולית אמיתית שאתם בוחרים
  בהגדרות המערכת; הטקסט המוכתב מוזן לכל שדה.
- **iOS:** הרחבות מקלדת אינן יכולות לגשת למיקרופון (מגבלה של
  Apple, שלעולם אינה נעקפת). הקליטו באפליקציית AvaType; הרחבת
  המקלדת מזינה את הטקסט דרך ה־App Group המשותף.

## 🚀 בנייה מקוד מקור

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pack
cargo run --release -p avatype-cli -- download-model de     # any of 38 packs
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK needed on Linux, see platform notes)
cd apps/desktop && npm ci && npm run tauri dev
```

Android דורש את ה־NDK ואת `cargo-ndk`; ‏iOS דורש Xcode ו־XcodeGen.
ראו [ארכיטקטורה](architecture.md) ו־
[הערות פלטפורמה](platforms.md).

## 📚 תיעוד

תיעוד מלא ב**כל 73 השפות** — פתחו את השפה שלכם למעלה,
או התחילו עם אנגלית:

- [מחקר: פרויקטים דומים](research.md)
- [ארכיטקטורה](architecture.md)
- [אימות TinyASR](tinyasr-validation.md)
- [הערות פלטפורמה ומגבלות](platforms.md)
- [פרטיות](privacy.md)
- [פתרון בעיות](troubleshooting.md)
- [דוח הנדסי](engineering-report.md)

## 🔒 פרטיות

בלי חשבון, בלי ענן, בלי מפתחות API, בלי טלמטריה או אנליטיקה, בלי
העלאת אודיו, בלי רשת ברקע. פעילות הרשת היחידה היא
הורדת המודל החד־פעמית שאתם מתחילים. ראו [פרטיות](privacy.md).

## 📄 רישיון

Apache-2.0 (ראו [LICENSE](../../LICENSE)). קוד ומודלי TinyASR
הם Apache-2.0; ‏Silero VAD הוא MIT; נתוני האימון של TinyASR
‏(YODAS v3) הם CC BY 3.0. ייחוס מלא ב־[NOTICE](../../NOTICE).

## 🤝 תרומה

ראו [CONTRIBUTING.md](../../CONTRIBUTING.md). שיפורי תרגום לכל
אחת מ־73 השפות יתקבלו בברכה רבה; טענות על פלטפורמות דורשות
ראיות בדיקה מסומנות (compiled / unit / integration / emulator /
physical).

---

_הערה: זהו תרגום ראשוני/מכונה; שיפורים יתקבלו בברכה._













---

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
