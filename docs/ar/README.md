<div align="center">

# 🎙️ AvaType

### كتابة صوتية دون اتصال بـ73 لغة — مجانية، مفتوحة المصدر، وخصوصية بالتصميم

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**لا حساب · لا سحابة · لا مفتاح API · لا اشتراك · لا تتبّع**

صوتك لا يغادر جهازك أبدًا.

</div>

<details>
<summary>🌍 اقرأ هذه الصفحة بلغتك (73 لغة)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType تطبيق **كتابة صوتية مجاني ومفتوح المصدر يعمل دون اتصال أولًا** لأنظمة Linux وWindows وmacOS وAndroid وiOS، يعمل بنماذج TinyASR INT4 من Telegram. اختر لغتك، ونزّل حزمة نموذجها مرة واحدة (**36.6–46.3 MB**، مُتحقق منها بـSHA-256)، وأملِ في أي مكان — دون إنترنت ودون حساب ودون تتبّع. الفارسية والإنجليزية تأتيان في حزمة واحدة مجمّعة وهما من الدرجة الأولى، مع دعم كامل للكتابة من اليمين إلى اليسار.

## ✨ أبرز المزايا

- **73 لغة، 38 حزمة نماذج** — من الفارسية والعربية إلى اليابانية والهندية والأوكرانية والكانتونية. لا تُنزَّل إلا الحزمة التي تختارها.
- **دون اتصال حقًا** — التعرف على الكلام، وكشف النشاط الصوتي، وتحديد اللغة، والتقسيم إلى فقرات، كلها تعمل على الجهاز على وحدة المعالجة المركزية.
- **سريع وصغير** — قِيس بنحو 25 ضعف الزمن الحقيقي على معالج حاسوب محمول، و80–95 MB من الذاكرة، وCLI بحجم 4 MB، وملف سطح مكتب تنفيذي بحجم 21 MB.
- **إملاء على مستوى النظام** — اختصار عام وإدراج نص على سطح المكتب، ولوحة مفاتيح صوتية حقيقية (IME) على Android، وتدفق متوافق بين التطبيق وامتداد لوحة المفاتيح على iOS.
- **نص مباشر** — نتائج جزئية متدفقة مع علامات الترقيم والأحرف الكبيرة والطوابع الزمنية للكلمات وكشف نهاية الدور.
- **خصوصية بالمعمارية** — لا تتبّع، لا تحليلات، لا رفع للصوت، ولا تسجيلات محفوظة افتراضيًا.

## 📊 الأداء المقاس

Linux x86_64، كلام اصطناعي نظيف (دقة الميكروفون الحقيقي لم تُقَس بعد — الكلام الاصطناعي أسهل):

| الاختبار | النتيجة |
|---|---|
| الفارسية، مقطع 8.2 ثانية | كامل الكلمات في 318 ms (RTF 0.039)، تحديد اللغة p = 0.955 |
| الإنجليزية، مقطع 6.8 ثانية | كامل الكلمات في 383 ms (RTF 0.056) |
| تحميل النموذج | 0.3–0.9 s |
| ذروة الذاكرة (مع VAD + LID) | 80–95 MB |
| تنزيل حزمة الفارسية + الإنجليزية | 36.6 MB إجمالًا |

معايير TinyASR الأولية (ليست قياساتنا): الفارسية FLEURS WER 5.5، والإنجليزية FLEURS WER 7.8. التفاصيل: [التحقق من TinyASR](tinyasr-validation.md).

## 🖥️ المنصات والحالة

تطوير مبكر (0.2.0، غير مُصدر). أدلة الاختبار مُوسومة بصدق — التجميع ليس كالاختبار الفعلي.

| الجزء | الحالة |
|---|---|
| التحقق من محرك TinyASR (fa/en) | ✅ قِيس على Linux x86_64 |
| نواة Rust (مدير النماذج، الصوت، النص، التخزين) | ✅ اختبارات وحدة وتكامل |
| CLI (`download-model`، `languages`، `transcribe`، `doctor`) | ✅ من الطرف إلى الطرف على Linux |
| تطبيق سطح المكتب (Tauri 2، واجهة داكنة fa/en RTL، منتقي كل اللغات) | ✅ يُبنى في CI؛ اختبار الميكروفون/الإدراج الحقيقي معلّق |
| تطبيق Android + لوحة مفاتيح صوتية IME | 🟡 الكود كامل، بوابة التجميع هي CI |
| تطبيق iOS + امتداد لوحة المفاتيح | 🟡 الكود كامل، بناء محاكاة غير موقّع في CI |
| CI/CD (اختبارات، حزم، APK/AAB، إصدارات موسومة) | ✅ سير العمل حي |

لا شيء منشور على Google Play أو App Store.

## 🏗️ كيف يعمل

```mermaid
flowchart LR
    Mic["🎤 الميكروفون<br/>16 kHz أحادي"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>تحديد اللغة"]
    LID --> ASR["TinyASR INT4<br/>تدفق + تمرير أخير"]
    ASR --> Text["ترقيم · طوابع زمنية<br/>قاموس · تطبيع"]
    Text --> Out["⌨️ إدراج في أي تطبيق"]
    Models["📦 حزمة نموذج 36.6–46.3 MB<br/>مثبّتة + SHA-256"] -.-> ASR
```

- **المحرك:** TinyASR (مضمّن، Apache-2.0). لغة واحدة بالضبط لكل تعرّف؛ و"auto" يشغّل تحديد اللغة أولًا.
- **النماذج:** تُنزَّل مرة واحدة من Hugging Face (`TelegramMessenger/TinyASR`)، مثبّتة على إصدار في [`models/manifest.json`](../../models/manifest.json)، قابلة للاستئناف، مُتحقق من مجموعها الاختباري، ومثبّتة ذريًا. التثبيت اليدوي/دون اتصال من ملفات محلية مدعوم.
- **سطح المكتب:** اختصار عام (Alt+Space) حيث تسمح المنصة، صينية نظام، إدراج مع بديل الحافظة. على **Wayland** الاختصارات العامة يتحكم بها المؤلّف — اربط اختصار مؤلّف بـ`avatype --toggle` بدلًا من ذلك.
- **Android:** تطبيق أصلي إضافة إلى لوحة مفاتيح صوتية حقيقية تختارها في إعدادات النظام؛ النص المُملى يُدخَل في أي حقل.
- **iOS:** امتدادات لوحة المفاتيح لا تستطيع الوصول إلى الميكروفون (قيد من Apple، لا يُتجاوز أبدًا). سجّل في تطبيق AvaType؛ وامتداد لوحة المفاتيح يُدرج النص عبر App Group المشتركة.

## 🚀 البناء من المصدر

```sh
# النواة + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # حزمة fa+en
cargo run --release -p avatype-cli -- download-model de     # أي من 38 حزمة
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# سطح المكتب (WebKitGTK لازم على Linux، انظر ملاحظات المنصات)
cd apps/desktop && npm ci && npm run tauri dev
```

Android يحتاج NDK و`cargo-ndk`؛ وiOS يحتاج Xcode وXcodeGen. انظر [المعمارية](architecture.md) و[ملاحظات المنصات](platforms.md).

## 📚 المستندات

مستندات كاملة بـ**كل اللغات الـ73** — افتح لغتك في الأعلى، أو ابدأ بالإنجليزية من [../../README.md](../../README.md):

- [البحث: مشاريع مشابهة](research.md)
- [المعمارية](architecture.md)
- [التحقق من TinyASR](tinyasr-validation.md)
- [ملاحظات المنصات والقيود](platforms.md)
- [الخصوصية](privacy.md)
- [استكشاف الأخطاء](troubleshooting.md)
- [التقرير الهندسي](engineering-report.md)

## 🔒 الخصوصية

لا حساب، لا سحابة، لا مفاتيح API، لا تتبّع أو تحليلات، لا رفع للصوت، ولا شبكة في الخلفية. النشاط الشبكي الوحيد هو تنزيل النموذج مرة واحدة الذي تبدأه أنت. انظر [الخصوصية](privacy.md).

## 📄 الترخيص

Apache-2.0 (انظر [LICENSE](../../LICENSE)). كود TinyASR ونماذجه Apache-2.0؛ وSilero VAD بترخيص MIT؛ وبيانات تدريب TinyASR ‏(YODAS v3) بترخيص CC BY 3.0. الإسناد الكامل في [NOTICE](../../NOTICE).

## 🤝 المساهمة

انظر [CONTRIBUTING.md](../../CONTRIBUTING.md). تحسينات الترجمة لأي من اللغات الـ73 مرحّب بها جدًا؛ وادعاءات المنصات تحتاج أدلة اختبار موسومة (مُجمّع / وحدة / تكامل / محاكاة / فعلي).

_هذه ترجمة أولية/آلية؛ تحسينها مرحّب به._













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
