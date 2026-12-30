# דוח הנדסי — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

מצב כנה של AvaType 0.2.0 (טרם שוחררה). תוויות ראיות:
compiled / unit / integration / emulator / physical.

## מיושם

- **מחקר** של Voquill, ‏Handy, ‏OpenWhispr, ‏JDrechsler/speech-to-text
  ו־TinyASR עם רישיונות ([research.md](research.md)). השם שונה מ־
  VoxType (התנגש עם ≥3 פרויקטים) ל־AvaType.
- **ליבת Rust** (`avatype-core`): מניפסט מודלים מקובע, הורדות מודל
  אטומיות הניתנות לחידוש ומאומתות ב־SHA-256 (+ התקנה ידנית ללא חיבור,
  טיפול ב־proxy/NO_PROXY), עזרי צינור אודיו, נרמול טקסט fa/en,
  מילון מותאם אישית עם הטיית זיהוי, הגדרות/היסטוריה מקומיות,
  תכונת `AsrEngine` + יישום TinyASR עם
  הפעלות זרימה וזיהוי שפה.
- **CLI** (`avatype`): ‏`download-model`, ‏`transcribe` ‏(fa/en/auto),
  `doctor`. קובץ בינארי של 4.1 MB.
- **שולחן עבודה** (Tauri 2 + React/TS, ‏fa RTL + en): לכידת מיקרופון (cpal),
  הכתבה בזרימה עם חלקיים חיים, זיהוי שפה אוטומטי, הזנה
  עם גיבוי לוח עריכה, מגש מערכת, קיצור גלובלי Alt+Space,
  שלט רחוק מופע־יחיד `--toggle`/`--cancel` עבור Wayland, היסטוריה.
- **Android** (Kotlin): אפליקציה עם הורדת מודל והכתבה, מקלדת
  קולית IME אמיתית המזינה טקסט לכל שדה, מעל JNI FFI.
- **iOS** (SwiftUI + הרחבת UIKit): האפליקציה המארחת מקליטה ומתמללת;
  הרחבת המקלדת מזינה דרך App Group (להרחבות
  אין גישה למיקרופון — מתועד, לא נעקף).
- **FFI** (`avatype-ffi`): קישורי C ABI + JNI מעל הליבה.
- **CI/CD:** ‏CI ‏(fmt/clippy/tests על Linux/Windows/macOS, בניית
  חזית, אימות מניפסט), חבילות שולחן עבודה (AppImage/DEB/RPM,
  MSI/NSIS, ‏DMG), מובייל (APK/AAB דרך cargo-ndk, סימולטור iOS),
  שחרורים מתויגים עם SHA256SUMS, זרימות עבודה לאיכות קוד ולאבטחה,
  dependabot, תבניות issue/PR.
- **תיעוד:** README דו־לשוני, מחקר, ארכיטקטורה, אימות,
  פלטפורמות, פרטיות, פתרון בעיות; CONTRIBUTING, ‏SECURITY,
  CODE_OF_CONDUCT, ‏CHANGELOG, ‏LICENSE, ‏NOTICE.

## נבדק בפועל

| בדיקה | ראיות |
|---|---|
| תמלול fa/en ב־TinyASR, ‏LID, זרימה, חותמות זמן | integration, ‏Linux x86_64, דיבור Piper סינתטי, מושלם מילה־במילה |
| סכומי ביקורת של מניפסט המודלים מול הורדות אמיתיות | integration |
| חידוש הורדה (Range), ניסיון חוזר בקריאה קצרה, דחיית סכום ביקורת, התקנה אטומית | unit (שרת HTTP מקומי) |
| מונו/דגימה מחדש/מאגר טבעתי/שקט באודיו, מילון/ריווח/RTL בטקסט, סבב אחסון | unit (8 בדיקות ליבה) |
| מערך הבדיקות מהמקור של TinyASR | unit (32 בדיקות) |
| CLI מקצה לקצה: התקנה ← doctor ← תמלול fa/en auto | integration, ‏Linux |
| בניית חזית שולחן עבודה (tsc + vite) | compiled |
| מעטפת Rust לשולחן עבודה `cargo check` + קובץ בינארי לשחרור (21 MB) | compiled, ‏Linux |
| חבילת FFI עם תכונת JNI | compiled, ‏Linux |
| תקפות YAML של זרימות עבודה | parsed |

## ביצועים שנמדדו (מחשב זה: Linux x86_64 VM, ‏4 vCPU)

- fa 8.19 שניות: מעבר קובץ 318 ms ‏(RTF 0.039); ‏CLI מקצה לקצה 0.78–1.17 שניות
  זמן קיר כולל הפעלת תהליך + טעינת מודל; RSS מרבי 96 MB.
- en 6.80 שניות: מעבר קובץ 383 ms ‏(RTF 0.056); ‏CLI 0.63–0.67 שניות; RSS כ־91 MB.
- RTF פרץ זרימה 0.30–0.39 עם 20–23 חלקיים לקטע.
- LID כ־105–114 ms, ‏p ≈ 0.95 בשתי השפות.
- הורדת חבילת מודל 36.6 MB; מותקן 41 MB; טעינה 0.3–0.9 שניות.
- חזרו עם `benchmarks/run.sh`.

הסתייגות: דיבור TTS סינתטי נקי. דיוק מיקרופון אמיתי, סביבות
רועשות, הקלטות ארוכות ותרמיקת טלפון לא נמדדו.

## טרם אומת / לא שלם

- **דחיפת GitHub:** המאגר `4rsh14/avatype` קיים אך מחבר
  ה־GitHub של Muse כרגע בעל גישת קריאה בלבד (403 בכתיבה);
  שום דבר לא נדחף עדיין, כך ש־CI מעולם לא רץ. הדחיפה הראשונה תהיה
  שער הקומפילציה האמיתי עבור Windows/macOS/Android/iOS.
- **Android:** לא קומפל מקומית (אין SDK/NDK בסביבת הפיתוח);
  Kotlin + Gradle + JNI כתובים מול API מתועדים. בדיקת
  אמולטור ופיזית (Galaxy A52s) ממתינה.
- **iOS:** לא קומפל מקומית (אין Xcode); בניית סימולטור לא חתומה
  נמצאת ב־CI. IPA חתום דורש סודות חתימה.
- **שימוש אמיתי בשולחן עבודה:** לכידת מיקרופון, קיצור גלובלי והזנת
  טקסט זקוקים לבדיקה פיזית על Arch/Wayland, ‏Windows ו־macOS.
  חלון שכבת־על והגדרות לכל אפליקציה טרם נבנו; ממשק ההגדרות
  מינימלי (שפה + היסטוריה).
- **הורדת מודל מעל HTTPS אמיתי** לא הופעלה מארגז החול של הפיתוח
  (proxy יציאה דוחה את לקוח ה־HTTP); אותו נתיב קוד
  מכוסה על ידי בדיקות חידוש בשרת מקומי והתקנות קבצים מוזרעים.
- **קיבוע גרסת HF:** המניפסט מקבע סכומי ביקורת וגרסת `main`;
  קבעו ל־commit SHA לפני השחרור הראשון.
- המיתוג הוא אייקון מציין־מקום שנוצר; אין עדיין צילומי מסך.
- אין פרסום בחנויות (Play/App Store) — מעצם התכנון, דורש אישור
  מפורש ואישורי גישה.

## חובות רישוי

- המוצר כולו GPL-3.0-or-later (קוד + מודלי TinyASR דורשים זאת).
- מקור TinyASR המוטמע אינו משונה מלבד שדות אריזה;
  `crates/tinyasr/VENDORED.md` מתעד את ה־commit המקובע. Crates.io
  ‏`tinyasr` 0.1.0 הוא API v9, ומכאן ההטמעה של API v10.
- NOTICE נושא ייחוס ל־Silero VAD ‏(MIT) ו־YODAS v3 ‏(CC BY 3.0).
  רישיונות תלויות נבדקים בזרימת העבודה לאבטחה; פלט
  `cargo license` צריך להיבדק בכל שחרור.

---

_הערה: זהו תרגום ראשוני/מכונה; שיפורים יתקבלו בברכה._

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
