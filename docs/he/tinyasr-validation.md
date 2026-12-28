# אימות TinyASR ‏(2026-12-28, ‏Linux x86_64 VM, ‏4 vCPU)

מנוע: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
חבילה `tinyasr` 0.1.0, גרסת API 10, אפס תלויות, מהדורת 2024.
נבנה עם rustc 1.101.0: ‏`cargo build --release --features c-api` ב־29.5 שניות,
`libtinyasr.a` בגודל 29 MB. שימש גם ישירות כתלות נתיב ב־Rust.

## API כפי שאומת מהמקור

- אודיו: מונו f32 ‏[-1,1] ב־16 kHz ‏(`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` מזרים את ה־.tzf מהדיסק;
  `Models::load(Files{asr, vad})` מבייטים. המארח חייב לפרק `.tzf.gz`.
- בדיוק שפה אחת לכל זיהוי (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); בחרו עם tinylid
  ‏(`lid::Model::detect(audio, &models.langs())`) כאשר אינה ידועה.
- `Session::push(&[f32]) -> Vec<Event>` ‏(Commit/Replace/Partial/Eou),
  `finish()`. ‏`Transcription` הוא איטרטור של חלקי `Vec<Word>`.
- `Word { text, start, end, join }` — כולל סימני פיסוק, חותמות זמן בשניות.
- `set_threads(n)`, ‏`set_context_phrases(&[&str], score)` (הטיית מילון),
  `set_para(tinypar)` לפסקאות, `Options { beam, low_cpu, .. }`.
- מקטע זרימה של 320 ms עבור en-fa. ‏`langs()` = `["en", "fa"]`.

## נמדד (דיבור סינתטי נקי: Piper fa_IR-ganji / en_US-lessac)

| | פרסית 8.19 שניות | אנגלית 6.80 שניות |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| מעבר קובץ, 4 שרשורים | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| מעבר קובץ, שרשור 1 | 362 ms, RTF 0.044 | — |
| זרימה (דחיפה בפרץ) | 3.18 שניות, RTF 0.39, 23 חלקיים | 2.04 שניות, RTF 0.30, 20 חלקיים |
| טעינת מודל | 0.33–0.87 שניות | |
| RSS לאחר טעינה | כ־50 MB | |
| RSS במהלך/אחרי ASR+LID | 79–95 MB | |

התמלול היה מושלם מילה־במילה בשתי הדגימות, כולל ZWNJ בפרסית
(می‌خواهم), סימני פיסוק ואותיות גדולות. הסתייגות: דיבור TTS סינתטי
קל יותר מדיבור מיקרופון אמיתי; דיוק על הקלטות fa/en אמיתיות ועל
חומרת Android/שולחן עבודה פיזית עדיין צריך להימדד.

RSS גבוה מטענת המקור של כ־46 MB כאשר כוללים VAD + LID + מאגרי זמן־ריצה;
תקצבו כ־100 MB שיא על שולחן עבודה, ומדדו שוב על Android.

## קבצי מודל (Hugging Face TelegramMessenger/TinyASR, ‏main, ‏2026-12-28)

| קובץ | בייטים | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

התקנת fa+en המוגדרת כברירת מחדל ≈ 36.6 MB הורדה בסך הכול. קבעו את גרסת ה־HF ואת
סכומי הביקורת האלה ב־`models/manifest.json`; אמתו מחדש בכל העלאת מניפסט.

---

_הערה: זהו תרגום ראשוני/מכונה; שיפורים יתקבלו בברכה._
