# מחקר: פרויקטים קיימים ו־TinyASR ‏(2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

מצב: בדיקה ברמת המקור של קבצי README ציבוריים, רישיונות, מבנה
מאגרים ורשימות זרימות עבודה. לא הופעל ולא הועתק שום קוד של צד שלישי.

## פרויקטי ייחוס

| פרויקט | מחסנית | פלטפורמות | ASR | רישיון | מה זה מוכיח / מגבלות |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, מובייל + שולחן עבודה + ארגוני + CLI | macOS/Windows/Linux, מובייל | Whisper מקומי (GPU אופציונלי) או ספקי ענן, ניקוי AI, סנכרון מילון | AGPL-3.0 | קיים משטח מוצר מלא, אך ההיקף (ארגוני, סנכרון, ענן) כבד בהרבה מכלי קל ללא חיבור. |
| Handy | Tauri ‏(Rust + React), אריזת Nix | שולחן עבודה Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, ‏Silero VAD | MIT | הייחוס הקרוב ביותר לחוויית שולחן עבודה: מקש קיצור בהחזקה/החלפה, הדבקה לכל שדה, דגלי שליטה מרחוק ב־CLI ‏(`--toggle-transcription`, `--cancel`) — דפוס הפתרון העוקף ל־Wayland. אין מובייל, המודלים הם מאות MB. |
| OpenWhispr | Electron + React, ‏Expo למובייל | macOS/Windows/Linux, מובייל | Whisper/Parakeet/CoreML מקומיים + ענן BYOK, פגישות, דיאריזציה, סוכנים | MIT | מערך התכונות ומטריצת השחרור הרחבים ביותר (dmg/exe/AppImage/deb/rpm), אך טביעת הרגל של Electron והיקף הענן/הסוכנים סותרים את מטרת הקלילות. |
| JDrechsler/speech-to-text | Tauri ‏(Svelte) | שולחן עבודה macOS/Windows/Linux | Whisper מקומי (148 MB–1.6 GB) או ענן BYOK, שכתוב LLM, פרופילים לכל אפליקציה | MIT | דפוסים טובים: טעינת מודל בלחיצת מקש קיצור/פריקתו לאחר חוסר פעילות, גיבוי ללוח עריכה כאשר נגישות נדחית, טבלת "לאן הולך הקול שלי" כנה. אין מובייל. |
| TinyASR (dkaraush) | ספריית Rust ללא תלויות, C API, ‏WASM | מובייל/שולחן עבודה/דפדפן (נטען) | INT4 Zipformer/Zapformer, ‏38 חבילות / 75 שפות, זרימה + מעבר שני, סימני פיסוק, חותמות זמן, Silero VAD, ‏tinylid LID, פסקאות tinypar | GPL-3.0-or-later (קוד **וגם** מודלים) | המבדל: כ־30–38 MiB לחבילה, כ־40–46 MB RAM. קיימת חבילת פרסית; קיימת גם חבילת `en-fa` משולבת. |

## עובדות TinyASR שאומתו ממקורות רשמיים

- חבילת Rust בשם `tinyasr` 0.1.0, מהדורת 2024, `crate-type = ["rlib", "staticlib"]`,
  תכונות `std` (ברירת מחדל) ו־`c-api`, **אפס תלויות**.
  בנייה מקורית: `cargo build --release --features c-api` ←
  `libtinyasr.a`, כותרות `include/tinyasr.h`, `include/tinylid.h`.
- ליבות SIMD: ‏ARM i8mm/dotprod/NEON, ‏x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  ‏WASM SIMD128. CPU בלבד.
- מודלים ב־Hugging Face תחת `TelegramMessenger/TinyASR`: ‏`models/*.tzf.gz`
  (38 חבילות), `tinylid.bin.gz` (כ־4 MiB, ‏78 שפות), `tinypar.tpar.gz`
  (כ־700 KB), `silero_vad.onnx.gz`. נקודות ביקורת float32 תחת
  `checkpoints/float32/` לעולם אסור שיורדו על ידי משתמשי קצה.
- פרסית: FLEURS WER/CER 5.5/1.9, ‏Common Voice 17 11.7/3.1 (מדד
  מהמקור, חבילה של 34.2 MiB). אנגלית: 7.8/3.4 FLEURS, ‏13.5/6.6 CV17.
  אלה מספרים מהמקור, לא המדידות שלנו.
- קיימת חבילת `en-fa`, כך שההתקנה המוגדרת כברירת מחדל של פרסית+אנגלית יכולה להיות
  הורדה אחת של כ־35 MiB במקום שתי חבילות.
- רישיון: GPL-3.0-or-later לספרייה ולמודלים; המקור מבקש במפורש
  ממפיצים לשחרר את קוד המקור של האפליקציה. Silero VAD הוא MIT; נתוני האימון
  YODAS v3 הם CC BY 3.0 (נדרש ייחוס).

## מה הפרויקט הזה עושה אחרת

1. TinyASR תחילה במקום Whisper: חבילה אחת של כ־35 MiB מכסה fa+en, לעומת
   הורדות Whisper של 148 MB–1.6 GB בייחוסים.
2. בלי ענן, בלי חשבון, בלי מפתח API, בלי טלמטריה — בכלל, לא כמצב.
3. פרסית/אנגלית ממדרגה ראשונה: ממשק RTL, הכתבה מעורבת fa/en, מילון fa.
4. IME אמיתי ל־Android ‏(InputMethodService) ועיצוב תקין ל־iOS
   (להרחבות מקלדת אין גישה למיקרופון; ההקלטה קורית
   באפליקציה המארחת, הטקסט מוזן על ידי ההרחבה דרך App Group).
5. GPL-3.0-or-later למוצר כולו, בהתאמה לחובות TinyASR
   במקום להעמיד פנים של רישיון מתירני.

## שאלות פתוחות לאימות באמצעות בנייה (לא מונחות)

- משטח ה־API המדויק ב־Rust של `tinyasr` 0.1.0 (סוג הפעלת זרימה, פורמט
  אודיו: קצב דגימה/ערוצים צפויים, מודל שרשורים, ביטול).
- האם החבילה מפורסמת ב־crates.io או חייבת להיות תלות git
  מקובעת; לקבע לפי commit בכל מקרה.
- טעינת קובץ מודל: טעינת זרימה של `.tzf.gz` לעומת `.tzf` מפורק.
- התנהגות על Linux ARM64, ‏Windows ARM64, ‏macOS Intel (גיבויי SIMD).
- מגבלות זיכרון של הרחבת מקלדת iOS לעומת כ־46 MB RAM של המודל: המודל
  כנראה אינו יכול לחיות בהרחבה; הוא חייב לחיות באפליקציה המארחת.

## שם

שם העבודה המקורי "VoxType" מתנגש עם לפחות שלושה פרויקטי
הקלדה קולית ציבוריים (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
הפרויקט שונה שמו ל־**AvaType** (آواتایپ) ב־2026-12-28.

---

_הערה: זהו תרגום ראשוני/מכונה; שיפורים יתקבלו בברכה._
