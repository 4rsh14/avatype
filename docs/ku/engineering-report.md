# ڕاپۆرتی ئەندازیاری — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

دۆخی ڕاستگۆی AvaType 0.2.0 (بڵاونەکراوە). نیشانەکانی بەڵگە: کۆمپایلکراو / یەکە / یەکخستن / ئیمولەیتەر / جەستەیی.

## جێبەجێکراو

- **توێژینەوە**ی Voquill، Handy، OpenWhispr، JDrechsler/speech-to-text و TinyASR لەگەڵ مۆڵەتەکاندا ([research.md](research.md)). ناوەکە لە VoxTypeوە (لەگەڵ ≥3 پڕۆژەدا پێکدادەدا) گۆڕدرا بۆ AvaType.
- **ناوکی Rust** (`avatype-core`): مانیفێستی مۆدێلی جێگیرکراو، دابەزاندنی ئەتۆمیی مۆدێلی پشتڕاستکراو بە SHA-256 کە دەتوانرێت بەردەوام بکرێت (+ دامەزراندنی دەستیی ئۆفلاین، مامەڵەکردن لەگەڵ proxy/NO_PROXY)، یارمەتیدەرەکانی هێڵی دەنگ، ئاساییکردنەوەی دەقی fa/en، وشەنامەی تایبەت لەگەڵ لایەنگیریی ناسینەوەدا، ڕێکخستن/مێژووی ناوخۆیی، تایبەتمەندیی `AsrEngine` + جێبەجێکردنی TinyASR لەگەڵ دانیشتنی بەردەوام و دەستنیشانکردنی زماندا.
- **CLI** (`avatype`): `download-model`، `transcribe` (fa/en/auto)، `doctor`. باینەریی 4.1 MB.
- **دێسکتۆپ** (Tauri 2 + React/TS، fa RTL + en): گرتنی مایک (cpal)، نووسینی دەنگیی بەردەوام لەگەڵ بەشەکیی زیندوودا، دەستنیشانکردنی خۆکاری زمان، دانان لەگەڵ جێگرەوەی کلیپبۆرددا، ترەی، کورتەڕێی گشتیی Alt+Space، کۆنترۆڵی دووری تاکە-نموونەی `--toggle`/`--cancel` بۆ Wayland، مێژوو.
- **Android** (Kotlin): ئەپ لەگەڵ دابەزاندنی مۆدێل و نووسینی دەنگیدا، کیبۆردی دەنگیی ڕاستەقینەی IME کە دەق لە هەر خانەیەکدا دادەنێت، لە ڕێگەی JNI FFIوە.
- **iOS** (SwiftUI + پاشکۆی UIKit): ئەپی هەڵگر تۆمار دەکات و دەنووسێتەوە؛ پاشکۆی کیبۆرد لە ڕێگەی App Groupەوە دادەنێت (پاشکۆکان دەستیان بە مایکرۆفۆن ناگات — بەڵگەنامە کراوە، دەورلێنەدراوە).
- **FFI** (`avatype-ffi`): بەستەرەکانی C ABI + JNI لەسەر ناوکەکە.
- **CI/CD:** CI (fmt/clippy/تاقیکردنەوە لەسەر Linux/Windows/macOS، دروستکردنی فرۆنتئێند، پشتڕاستکردنەوەی مانیفێست)، پاکێجەکانی دێسکتۆپ (AppImage/DEB/RPM، MSI/NSIS، DMG)، مۆبایل (APK/AAB لە ڕێگەی cargo-ndkوە، سیمولەیتەری iOS)، بڵاوکردنەوەی تاگکراو لەگەڵ SHA256SUMSدا، وۆرکفلۆکانی کوالێتیی کۆد و ئاسایش، dependabot، قاڵبەکانی issue/PR.
- **بەڵگەنامەکان:** READMEی دووزمانە، توێژینەوە، تەلارسازی، پشتڕاستکردنەوە، پلاتفۆرمەکان، تایبەتمەندی، چارەسەرکردنی کێشەکان؛ CONTRIBUTING، SECURITY، CODE_OF_CONDUCT، CHANGELOG، LICENSE، NOTICE.

## بەڕاستی تاقیکراوە

| تاقیکردنەوە | بەڵگە |
|---|---|
| نووسینەوەی fa/enی TinyASR، LID، بەردەوام، مۆری کات | یەکخستن، Linux x86_64، دەنگی دەستکردی Piper، وشە بە وشە دروست |
| چێکسەمەکانی مانیفێستی مۆدێل بەرامبەر دابەزاندنە ڕاستەقینەکان | یەکخستن |
| بەردەوامکردنی دابەزاندن (Range)، دووبارە هەوڵدانی خوێندنەوەی کورت، ڕەتکردنەوەی چێکسەم، دامەزراندنی ئەتۆمی | یەکە (سێرڤەری HTTPی ناوخۆیی) |
| مۆنۆ/دووبارە نموونەگرتن/بافەری بازنەیی/بێدەنگیی دەنگ، وشەنامە/بۆشایی/RTLی دەق، گەشتی گەڕانەوەی هەڵگرتن | یەکە (8 تاقیکردنەوەی ناوک) |
| کۆمەڵە تاقیکردنەوەی سەرچاوەی TinyASR | یەکە (32 تاقیکردنەوە) |
| CLI سەرتاسەر: دامەزراندن ← doctor ← نووسینەوەی fa/en auto | یەکخستن، Linux |
| دروستکردنی فرۆنتئێندی دێسکتۆپ (tsc + vite) | کۆمپایلکراو |
| `cargo check`ی قاوغی Rustی دێسکتۆپ + باینەریی بڵاوکردنەوە (21 MB) | کۆمپایلکراو، Linux |
| کرەیتی FFI لەگەڵ تایبەتمەندیی JNIدا | کۆمپایلکراو، Linux |
| دروستبوونی YAMLی وۆرکفلۆ | شیکراوەتەوە (parsed) |

## کاراییی پێوراو (ئەم ئامێرە: Linux x86_64 VM، 4 vCPU)

- fa 8.19 s: دەوری فایل 318 ms (RTF 0.039)؛ CLI سەرتاسەر 0.78–1.17 s کاتی دیوار لەوانە دەستپێکردنی پڕۆسێس + بارکردنی مۆدێل؛ زۆرترین RSS 96 MB.
- en 6.80 s: دەوری فایل 383 ms (RTF 0.056)؛ CLI 0.63–0.67 s؛ RSS نزیکەی 91 MB.
- RTFی پاڵنانی بەکۆمەڵی بەردەوام 0.30–0.39 لەگەڵ 20–23 بەشەکی بۆ هەر کلیپێک.
- LID نزیکەی 105–114 ms، p ≈ 0.95 هەردوو زمانەکە.
- دابەزاندنی پاکێجی مۆدێل 36.6 MB؛ دامەزراو 41 MB؛ بارکردن 0.3–0.9 s.
- بە `benchmarks/run.sh` دووبارەی بکەرەوە.

ئاگاداری: دەنگی TTSی پاکی دەستکرد. وردی بە مایکرۆفۆنی ڕاستەقینە، ژینگە دەنگاوەکان، تۆمارە درێژەکان و گەرمیی مۆبایل نەپێوراون.

## هێشتا پشتڕاستنەکراوە / ناتەواو

- **پاڵنانی GitHub:** کۆگای `4rsh14/avatype` هەیە بەڵام کۆنێکتەری GitHubی Muse لە ئێستادا دەستگەیشتنی تەنیا-خوێندنەوەی هەیە (403 لە نووسیندا)؛ هێشتا هیچ شتێک پاڵنەنراوە، بۆیە CI هەرگیز بەڕێوە نەچووە. یەکەم پاڵنان دەروازەی ڕاستەقینەی کۆمپایل دەبێت بۆ Windows/macOS/Android/iOS.
- **Android:** بە ناوخۆیی کۆمپایل نەکراوە (SDK/NDK لە ژینگەی گەشەپێداندا نییە)؛ Kotlin + Gradle + JNI بەپێی API بەڵگەنامەکراوەکان نووسراون. تاقیکردنەوەی ئیمولەیتەر و جەستەیی (Galaxy A52s) ماوە.
- **iOS:** بە ناوخۆیی کۆمپایل نەکراوە (Xcode نییە)؛ دروستکردنی سیمولەیتەری بێواژۆ لە CIدایە. IPAی واژۆکراو پێویستی بە نهێنییەکانی واژۆکردن هەیە.
- **بەکارهێنانی ڕاستەقینەی دێسکتۆپ:** گرتنی مایکرۆفۆن، کورتەڕێی گشتی و دانانی دەق پێویستیان بە تاقیکردنەوەی جەستەیی هەیە لەسەر Arch/Wayland، Windows و macOS. پەنجەرەی سەرپۆش و ڕێکخستنەکانی تایبەت بە هەر ئەپێک هێشتا دروست نەکراون؛ ڕووکاری ڕێکخستنەکان کەمترینە (زمان + مێژوو).
- **دابەزاندنی مۆدێل لە ڕێگەی HTTPSی ڕاستەقینەوە** لە ساندبۆکسی گەشەپێدانەوە تاقی نەکرایەوە (پرۆکسیی دەرچوون کلایەنتی HTTP ڕەت دەکاتەوە)؛ هەمان ڕێڕەوی کۆد بە تاقیکردنەوەکانی بەردەوامکردنی سێرڤەری ناوخۆیی و دامەزراندنی فایلی ئامادەکراو دەگرێتەوە.
- **جێگیرکردنی پێداچوونەوەی HF:** مانیفێست چێکسەمەکان و پێداچوونەوەی `main` جێگیر دەکات؛ پێش یەکەم بڵاوکردنەوە بە SHAی کۆمیتێک جێگیری بکە.
- براندینگ ئایکۆنێکی جێگرەوەی دروستکراوە؛ هێشتا وێنەی شاشە نییە.
- بڵاوکردنەوە لە فرۆشگا (Play/App Store) نییە — بە دیزاین، پێویستی بە ڕێگەپێدانی ڕوون و باوەڕنامە هەیە.

## ئەرکەکانی مۆڵەتدان

- هەموو بەرهەمەکە GPL-3.0-or-laterە (کۆد + مۆدێلەکانی TinyASR پێویستیان پێیەتی).
- سەرچاوەی TinyASRی هێنراوەناو پڕۆژە دەستکاری نەکراوە جگە لە خانەکانی پاکێجکردن؛ `crates/tinyasr/VENDORED.md` کۆمیتە جێگیرکراوەکە تۆمار دەکات. Crates.io `tinyasr` 0.1.0 API v9ە، بۆیە API v10 هێنراوەتە ناو پڕۆژەکە.
- NOTICE ئاماژەپێدانی Silero VAD (MIT) و YODAS v3 (CC BY 3.0) هەڵدەگرێت. مۆڵەتەکانی پاشکۆ لە وۆرکفلۆی ئاسایشدا دەپشکنرێن؛ دەرچووی `cargo license` دەبێت بۆ هەر بڵاوکردنەوەیەک پێداچوونەوەی بۆ بکرێت.

_ئەم وەرگێڕانە سەرەتایی/ئامێرییە و باشترکردنی بەخێربێت._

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
