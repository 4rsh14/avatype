# البحث: المشاريع الموجودة وTinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

الحالة: فحص على مستوى المصدر لملفات README العامة والتراخيص وبنية المستودعات وقوائم سير العمل. لم يُنفَّذ أو يُنسَخ أي كود لطرف ثالث.

## المشاريع المرجعية

| المشروع | المكدّس | المنصات | ASR | الترخيص | ما يثبته / حدوده |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript أحادي المستودع، جوال + سطح مكتب + مؤسسات + CLI | macOS/Windows/Linux، جوال | Whisper محلي (GPU اختياري) أو مزودو سحابة، تنظيف بالذكاء الاصطناعي، مزامنة مسرد | AGPL-3.0 | سطح منتج كامل موجود، لكن النطاق (مؤسسات، مزامنة، سحابة) أثقل بكثير من أداة خفيفة دون اتصال. |
| Handy | Tauri (Rust + React)، تغليف Nix | سطح مكتب Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3، Silero VAD | MIT | أقرب مرجع لتجربة سطح المكتب: اختصار ضغط/تبديل، لصق في أي حقل، أعلام تحكم عن بعد في CLI (`--toggle-transcription`، `--cancel`) — نمط الحل البديل لـWayland. لا جوال، والنماذج مئات الميغابايت. |
| OpenWhispr | Electron + React، جوال Expo | macOS/Windows/Linux، جوال | Whisper/Parakeet/CoreML محلي + سحابة BYOK، اجتماعات، فصل متحدثين، وكلاء | MIT | أوسع مجموعة مزايا ومصفوفة إصدارات (dmg/exe/AppImage/deb/rpm)، لكن بصمة Electron ونطاق السحابة/الوكلاء يناقضان هدف الخفة. |
| JDrechsler/speech-to-text | Tauri (Svelte) | سطح مكتب macOS/Windows/Linux | Whisper محلي (148 MB–1.6 GB) أو سحابة BYOK، إعادة صياغة LLM، ملفات لكل تطبيق | MIT | أنماط جيدة: تحميل النموذج عند الاختصار/تفريغه بعد الخمول، بديل الحافظة عند رفض إمكانية الوصول، جدول صادق "أين يذهب صوتي". لا جوال. |
| TinyASR (dkaraush) | مكتبة Rust بلا تبعيات، C API، WASM | جوال/سطح مكتب/متصفح (مُدّعى) | INT4 Zipformer/Zapformer، 38 حزمة / 75 لغة، تدفق + تمرير ثانٍ، ترقيم، طوابع زمنية، Silero VAD، تحديد لغة tinylid، فقرات tinypar | GPL-3.0-or-later (الكود **والنماذج**) | العامل المميز: ~30–38 MiB لكل حزمة، ~40–46 MB ذاكرة. توجد حزمة فارسية؛ وتوجد أيضًا حزمة `en-fa` مجمّعة. |

## حقائق TinyASR المُتحقق منها من المصادر الرسمية

- حزمة Rust ‏`tinyasr` 0.1.0، إصدار 2024، `crate-type = ["rlib", "staticlib"]`، مزايا `std` (افتراضي) و`c-api`، **بلا تبعيات**. البناء الأصلي: `cargo build --release --features c-api` ← `libtinyasr.a`، والترويسات `include/tinyasr.h` و`include/tinylid.h`.
- نوى SIMD: ARM i8mm/dotprod/NEON، وx86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX، وWASM SIMD128. وحدة معالجة مركزية فقط.
- النماذج على Hugging Face ‏`TelegramMessenger/TinyASR`: ‏`models/*.tzf.gz` (38 حزمة)، و`tinylid.bin.gz` (~4 MiB، 78 لغة)، و`tinypar.tpar.gz` (~700 KB)، و`silero_vad.onnx.gz`. نقاط حفظ Float32 تحت `checkpoints/float32/` يجب ألا ينزّلها المستخدمون النهائيون أبدًا.
- الفارسية: FLEURS WER/CER 5.5/1.9، وCommon Voice 17 ‏11.7/3.1 (معيار أولي، حزمة 34.2 MiB). الإنجليزية: 7.8/3.4 FLEURS، و13.5/6.6 CV17. هذه أرقام أولية، ليست قياساتنا.
- توجد حزمة `en-fa`، لذا يمكن أن يكون تثبيت الفارسية+الإنجليزية الافتراضي تنزيلًا واحدًا بنحو 35 MiB بدل حزمتين.
- الترخيص: GPL-3.0-or-later للمكتبة والنماذج؛ والمشروع الأولي يطلب صراحة من الموزعين نشر مصدر التطبيق. Silero VAD بترخيص MIT؛ وبيانات التدريب YODAS v3 بترخيص CC BY 3.0 (الإسناد مطلوب).

## ما يفعله هذا المشروع بشكل مختلف

1. TinyASR أولًا بدل Whisper: حزمة واحدة ~35 MiB تغطي fa+en، مقابل تنزيلات Whisper من 148 MB إلى 1.6 GB في المراجع.
2. لا سحابة، لا حساب، لا مفتاح API، لا تتبّع — إطلاقًا، لا كوضع اختياري.
3. الفارسية/الإنجليزية من الدرجة الأولى: واجهة RTL، إملاء fa/en مختلط، قاموس فارسي.
4. IME حقيقي على Android ‏(InputMethodService) وتصميم iOS متوافق (امتدادات لوحة المفاتيح لا تصل إلى الميكروفون؛ التسجيل في التطبيق الحاوي، والنص يُدرَج بالامتداد عبر App Group).
5. GPL-3.0-or-later للمنتج كله، مطابقةً لالتزامات TinyASR بدل ادعاء ترخيص متساهل.

## أسئلة مفتوحة للتحقق بالبناء (غير مفترضة)

- سطح Rust API الدقيق لـ`tinyasr` 0.1.0 (نوع جلسة التدفق، صيغة الصوت: معدل العينة/القنوات المتوقعة، نموذج الخيوط، الإلغاء).
- هل الحزمة منشورة على crates.io أم يجب أن تكون تبعية git مثبّتة؛ التثبيت بالإصدار في كلتا الحالتين.
- تحميل ملف النموذج: تحميل متدفق `.tzf.gz` مقابل `.tzf` مفكوك الضغط.
- السلوك على Linux ARM64 وWindows ARM64 وmacOS Intel (بدائل SIMD).
- حدود ذاكرة امتداد لوحة مفاتيح iOS مقابل ~46 MB ذاكرة نموذج: النموذج على الأرجح لا يمكن أن يعيش في الامتداد؛ يجب أن يعيش في التطبيق الحاوي.

## الاسم

اسم العمل الأصلي "VoxType" يتصادم مع ثلاثة مشاريع كتابة صوتية عامة على الأقل (zkwi/VoxType، melody0709/VoxType، prskid1000/voxtype). أُعيدت تسمية المشروع إلى **AvaType** (آواتایپ) في 2026-12-28.

_هذه ترجمة أولية/آلية؛ تحسينها مرحّب به._
