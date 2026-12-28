# הערות פלטפורמה ומגבלות

ראיות הבדיקה מסומנות: compiled / unit / integration / emulator /
physical. פלטפורמה היא "נתמכת" רק עם ראיות ברמה
הנטענת.

## Linux ‏(x86_64 נבדק; ARM64 דרך CI)

- אפליקציית שולחן עבודה: Tauri 2 + WebKitGTK. תלויות בנייה (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: ‏`webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: קיצור גלובלי (Alt+Space) והקלדה סינתטית עובדים.
- Wayland ‏(Hyprland/KDE/GNOME): ה־compositors שולטים בקיצורי דרך גלובליים
  ובקלט סינתטי. קשרו קיצור של ה־compositor אל
  `avatype-desktop --toggle` (מופע יחיד מעביר אותו לאפליקציה
  הרצה). הזנת טקסט עשויה ליפול לגיבוי של לוח עריכה + הדבקה;
  חלק מה־compositors מגבילים אפילו זאת — התמליל נשאר גלוי
  באפליקציה ובהיסטוריה להעתקה ידנית. זו מגבלת פלטפורמה,
  מתועדת ולא נעקפת.
- מודלים: `~/.local/share/avatype/models/`.

## Windows ‏(x86_64 דרך CI; ARM64 מתוכנן)

- קיצור גלובלי, מגש מערכת, הקלדה סינתטית עם גיבוי ללוח עריכה.
- מודלים: `%LOCALAPPDATA%\AvaType\models\`.
- חבילות MSI + NSIS מ־CI; לא חתומות עד שתוגדר חתימה.

## macOS ‏(Apple Silicon + Intel דרך CI)

- קיצור גלובלי, מגש בשורת התפריטים. הקלדה סינתטית דורשת
  הרשאת נגישות (Accessibility); בלעדיה משתמשים בגיבוי לוח עריכה.
- הרשאת מיקרופון מתבקשת בהכתבה הראשונה.
- מודלים: `~/Library/Application Support/AvaType/models/`.
- DMG מ־CI; נוטריזציה רק כאשר מוגדרים סודות חתימה.

## Android ‏(ARM64 עיקרי; armv7 + x86_64 כלולים)

- אפליקציית Kotlin מקורית + IME אמיתי (`InputMethodService`) הניתן לבחירה
  ב־Settings → Languages & input → On-screen keyboard.
- נדרשת הרשאת מיקרופון; המודל מאוחסן באחסון פרטי של האפליקציה.
- Debug APK, ‏release APK ו־AAB מ־CI. חתימת שחרור רק עם
  סודות keystore; אין פרסום ב־Play Store בלי אישור מפורש.

## iOS / iPadOS ‏(ARM64)

- להרחבות מקלדת **אין גישה למיקרופון** (כלל של Apple).
  AvaType אינה עוקפת זאת: הקליטו באפליקציה המארחת,
  תמללו על המכשיר, והרחבת המקלדת מזינה את הטקסט
  מה־App Group המשותף. כלול גיבוי העתקה/שיתוף.
- המקלדת זקוקה ל־"Allow Full Access" עבור העברת ה־App Group.
- בניות סימולטור לא חתומות ב־CI; IPA חתום רק עם סודות
  חתימה. אין פרסום ב־App Store בלי אישור מפורש.

---

_הערה: זהו תרגום ראשוני/מכונה; שיפורים יתקבלו בברכה._
