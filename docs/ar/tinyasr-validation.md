# التحقق من TinyASR (2026-12-28، آلة افتراضية Linux x86_64، 4 vCPU)

المحرك: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`، حزمة `tinyasr` 0.1.0، إصدار API ‏10، بلا تبعيات، إصدار 2024. بُني بـrustc 1.101.0: ‏`cargo build --release --features c-api` في 29.5 s، و`libtinyasr.a` بحجم 29 MB. استُخدم أيضًا مباشرة كتبعية مسار Rust.

## API كما تحقق من المصدر

- الصوت: f32 أحادي [-1,1] عند 16 kHz ‏(`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` يبث .tzf من القرص؛ و`Models::load(Files{asr, vad})` من البايتات. يجب على المضيف فك ضغط `.tzf.gz`.
- لغة واحدة بالضبط لكل تعرّف (`Session::new(&models, "fa", opts)`، `Transcription::new(&models, lang, beam)`)؛ اختر بـtinylid ‏(`lid::Model::detect(audio, &models.langs())`) عند الجهل.
- `Session::push(&[f32]) -> Vec<Event>` ‏(Commit/Replace/Partial/Eou)، و`finish()`. و`Transcription` مكرِّر لقطع `Vec<Word>`.
- `Word { text, start, end, join }` — الترقيم مشمول، والطوابع الزمنية بالثواني.
- `set_threads(n)`، و`set_context_phrases(&[&str], score)` (انحياز قاموس)، و`set_para(tinypar)` للفقرات، و`Options { beam, low_cpu, .. }`.
- قطعة تدفق 320 ms لـen-fa. و`langs()` = ["en", "fa"].

## المقاس (كلام اصطناعي نظيف: Piper fa_IR-ganji / en_US-lessac)

| | فارسية 8.19 s | إنجليزية 6.80 s |
|---|---|---|
| LID | fa، p=0.955، 114 ms | en، p=0.952، 105 ms |
| تمرير ملف، 4 خيوط | 318 ms، RTF 0.039 | 383 ms، RTF 0.056 |
| تمرير ملف، خيط واحد | 362 ms، RTF 0.044 | — |
| تدفق (دفع دفعة) | 3.18 s، RTF 0.39، 23 جزئيًا | 2.04 s، RTF 0.30، 20 جزئيًا |
| تحميل النموذج | 0.33–0.87 s | |
| RSS بعد التحميل | ~50 MB | |
| RSS أثناء/بعد ASR+LID | 79–95 MB | |

كان النسخ كامل الكلمات على العينتين، بما فيه ZWNJ الفارسي (می‌خواهم) والترقيم والأحرف الكبيرة. تحذير: كلام TTS الاصطناعي أسهل من كلام ميكروفون حقيقي؛ الدقة على تسجيلات fa/en حقيقية وعلى عتاد Android/سطح مكتب فعلي لم تُقَس بعد.

RSS أعلى من ادعاء المشروع الأولي ~46 MB بعد شمول VAD + LID + مخازن التشغيل؛ خصّص ~100 MB ذروة على سطح المكتب، وقِس مجددًا على Android.

## ملفات النموذج (Hugging Face TelegramMessenger/TinyASR، main، 2026-12-28)

| الملف | البايتات | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

تثبيت fa+en الافتراضي ≈ 36.6 MB تنزيلًا إجمالًا. ثبّت إصدار HF وهذه المجاميع في `models/manifest.json`؛ وأعد التحقق عند كل رفع للبيان.

_هذه ترجمة أولية/آلية؛ تحسينها مرحّب به._
