# التقرير الهندسي — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

الحالة الصادقة لـAvaType 0.2.0 (غير مُصدر). وسوم الأدلة: مُجمّع / وحدة / تكامل / محاكاة / فعلي.

## المنفَّذ

- **بحث** Voquill وHandy وOpenWhispr وJDrechsler/speech-to-text وTinyASR مع التراخيص ([research.md](research.md)). تغيّر الاسم من VoxType (تصادم مع ≥3 مشاريع) إلى AvaType.
- **نواة Rust** (`avatype-core`): بيان نماذج مثبّت، تنزيلات نماذج قابلة للاستئناف ومُتحقق منها بـSHA-256 وذرية (+ تثبيت يدوي دون اتصال، معالجة وكيل/NO_PROXY)، مساعدات خط أنابيب صوت، تطبيع نص fa/en، قاموس مخصص مع انحياز تعرّف، إعدادات/سجل محلي، سمة `AsrEngine` + تنفيذ TinyASR بجلسات متدفقة وتحديد لغة.
- **CLI** (`avatype`): `download-model`، `transcribe` (fa/en/auto)، `doctor`. ملف تنفيذي 4.1 MB.
- **سطح المكتب** (Tauri 2 + React/TS، fa RTL + en): التقاط ميكروفون (cpal)، إملاء متدفق بجزئيات مباشرة، تحديد لغة تلقائي، إدراج مع بديل حافظة، صينية، اختصار عام Alt+Space، تحكم عن بعد بمثيل واحد `--toggle`/`--cancel` لـWayland، سجل.
- **Android** (Kotlin): تطبيق بتنزيل نموذج وإملاء، لوحة مفاتيح صوتية IME حقيقية تُدخل النص في أي حقل، عبر JNI FFI.
- **iOS** (SwiftUI + امتداد UIKit): التطبيق الحاوي يسجّل وينسخ؛ وامتداد لوحة المفاتيح يُدرج عبر App Group (الامتدادات لا تصل إلى الميكروفون — موثّق، لا مُتجاوز).
- **FFI** (`avatype-ffi`): C ABI + روابط JNI فوق النواة.
- **CI/CD:** CI (fmt/clippy/اختبارات على Linux/Windows/macOS، بناء واجهة، تحقق بيان)، حزم سطح مكتب (AppImage/DEB/RPM، MSI/NSIS، DMG)، جوال (APK/AAB عبر cargo-ndk، محاكاة iOS)، إصدارات موسومة مع SHA256SUMS، سير عمل جودة كود وأمان، dependabot، قوالب قضايا/PR.
- **المستندات:** README ثنائي اللغة، بحث، معمارية، تحقق، منصات، خصوصية، استكشاف أخطاء؛ CONTRIBUTING وSECURITY وCODE_OF_CONDUCT وCHANGELOG وLICENSE وNOTICE.

## المختبر فعليًا

| الاختبار | الدليل |
|---|---|
| نسخ TinyASR fa/en، LID، تدفق، طوابع زمنية | تكامل، Linux x86_64، كلام Piper اصطناعي، كامل الكلمات |
| مجاميع بيان النموذج مقابل تنزيلات حقيقية | تكامل |
| استئناف التنزيل (Range)، إعادة محاولة قراءة قصيرة، رفض مجموع، تثبيت ذري | وحدة (خادم HTTP محلي) |
| صوت أحادي/إعادة عينة/مخزن حلقي/صمت، قاموس نص/تباعد/RTL، دورة تخزين | وحدة (8 اختبارات نواة) |
| مجموعة اختبارات TinyASR الأولية | وحدة (32 اختبارًا) |
| CLI من الطرف إلى الطرف: تثبيت ← doctor ← نسخ fa/en auto | تكامل، Linux |
| بناء واجهة سطح المكتب (tsc + vite) | مُجمّع |
| غلاف Rust لسطح المكتب `cargo check` + ملف إصدار تنفيذي (21 MB) | مُجمّع، Linux |
| حزمة FFI مع ميزة JNI | مُجمّع، Linux |
| صلاحية YAML سير العمل | مُحلَّل |

## الأداء المقاس (هذا الجهاز: آلة افتراضية Linux x86_64، 4 vCPU)

- fa ‏8.19 s: تمرير ملف 318 ms (RTF 0.039)؛ CLI من الطرف إلى الطرف 0.78–1.17 s جداريًا شاملًا بدء العملية + تحميل النموذج؛ أقصى RSS ‏96 MB.
- en ‏6.80 s: تمرير ملف 383 ms (RTF 0.056)؛ CLI ‏0.63–0.67 s؛ RSS ~91 MB.
- RTF دفعة تدفق 0.30–0.39 مع 20–23 جزئيًا لكل مقطع.
- LID ~105–114 ms، p ≈ 0.95 للغتين.
- تنزيل حزمة النموذج 36.6 MB؛ مثبّتة 41 MB؛ تحميل 0.3–0.9 s.
- كرّر بـ`benchmarks/run.sh`.

تحذير: كلام TTS اصطناعي نظيف. دقة ميكروفون حقيقي، وبيئات صاخبة، وتسجيلات طويلة، وحرارة الهاتف غير مقاسة.

## غير المُتحقق / غير الكامل بعد

- **دفع GitHub:** المستودع `4rsh14/avatype` موجود لكن موصّل Muse على GitHub حاليًا للقراءة فقط (403 على الكتابة)؛ لا شيء مدفوع بعد، لذا CI لم يعمل أبدًا. الدفع الأول سيكون بوابة التجميع الحقيقية لـWindows/macOS/Android/iOS.
- **Android:** غير مُجمّع محليًا (لا SDK/NDK في بيئة التطوير)؛ Kotlin + Gradle + JNI مكتوبة مقابل API موثّقة. اختبار المحاكاة والفعلي (Galaxy A52s) معلّق.
- **iOS:** غير مُجمّع محليًا (لا Xcode)؛ بناء محاكاة غير موقّع في CI. IPA الموقّع يتطلب أسرار توقيع.
- **استخدام سطح مكتب حقيقي:** التقاط الميكروفون والاختصار العام وإدراج النص تحتاج اختبارًا فعليًا على Arch/Wayland وWindows وmacOS. نافذة التراكب وإعدادات لكل تطبيق غير مبنية بعد؛ واجهة الإعدادات بسيطة (لغة + سجل).
- **تنزيل النموذج عبر HTTPS حقيقي** لم يُمارَس من صندوق التطوير (وكيل الخروج يرفض عميل HTTP)؛ مسار الكود نفسه مغطى باختبارات استئناف خادم محلي وتثبيتات ملفات مزروعة.
- **تثبيت إصدار HF:** البيان يثبّت المجاميع وإصدار `main`؛ ثبّت على SHA إصدار قبل أول إصدار.
- العلامة أيقونة عنصر نائب مولّدة؛ لا لقطات شاشة بعد.
- لا نشر متجر (Play/App Store) — بالتصميم، يحتاج إذنًا صريحًا وبيانات اعتماد.

## التزامات الترخيص

- المنتج كله GPL-3.0-or-later (كود + نماذج TinyASR تتطلب ذلك).
- مصدر TinyASR المضمّن غير معدّل عدا حقول التغليف؛ `crates/tinyasr/VENDORED.md` يسجل الإصدار المثبّت. `tinyasr` 0.1.0 على Crates.io هو API v9، لذا تضمين API v10.
- يحمل NOTICE إسناد Silero VAD ‏(MIT) وYODAS v3 ‏(CC BY 3.0). تراخيص التبعيات تُفحص في سير عمل الأمان؛ يجب مراجعة مخرجات `cargo license` لكل إصدار.

_هذه ترجمة أولية/آلية؛ تحسينها مرحّب به._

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
