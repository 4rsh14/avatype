# ఇంజనీరింగ్ నివేదిక — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 యొక్క నిజాయితీగల స్థితి (ఇంకా విడుదల కాలేదు). ఆధార లేబుళ్లు:
compiled / unit / integration / emulator / physical.

## అమలు చేయబడింది

- లైసెన్స్‌లతో Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  మరియు TinyASR యొక్క **పరిశోధన** (`research.md`). పేరు VoxType
  (≥3 ప్రాజెక్టులతో ఘర్షణ పడింది) నుండి AvaType గా మార్చబడింది.
- **Rust కోర్** (`avatype-core`): పిన్ చేసిన మోడల్ మానిఫెస్ట్, తిరిగి
  ప్రారంభించదగిన SHA-256-ధృవీకరించబడిన అటామిక్ మోడల్ డౌన్‌లోడ్‌లు (+ మాన్యువల్
  ఆఫ్‌లైన్ ఇన్‌స్టాల్, ప్రాక్సీ/NO_PROXY నిర్వహణ), ఆడియో పైప్‌లైన్ సహాయకాలు,
  fa/en టెక్స్ట్ సాధారణీకరణ, గుర్తింపు బయాసింగ్‌తో కస్టమ్ నిఘంటువు, స్థానిక
  సెట్టింగ్‌లు/చరిత్ర, స్ట్రీమింగ్ సెషన్‌లు మరియు భాష గుర్తింపుతో `AsrEngine`
  ట్రెయిట్ + TinyASR అమలు.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB బైనరీ.
- **డెస్క్‌టాప్** (Tauri 2 + React/TS, fa RTL + en): మైక్ క్యాప్చర్ (cpal),
  ప్రత్యక్ష పార్షియళ్లతో స్ట్రీమింగ్ డిక్టేషన్, auto భాష ID, క్లిప్‌బోర్డ్
  ఫాల్‌బ్యాక్‌తో చొప్పించడం, ట్రే, Alt+Space గ్లోబల్ షార్ట్‌కట్,
  Wayland కోసం `--toggle`/`--cancel` సింగిల్-ఇన్‌స్టాన్స్ రిమోట్, చరిత్ర.
- **Android** (Kotlin): మోడల్ డౌన్‌లోడ్ మరియు డిక్టేషన్‌తో యాప్, ఏ
  ఫీల్డ్‌లోనైనా టెక్స్ట్‌ను కమిట్ చేసే నిజమైన IME వాయిస్ కీబోర్డ్, JNI FFI ద్వారా.
- **iOS** (SwiftUI + UIKit ఎక్స్‌టెన్షన్): కలిగి ఉన్న యాప్ రికార్డ్ చేసి
  ట్రాన్స్‌క్రైబ్ చేస్తుంది; కీబోర్డ్ ఎక్స్‌టెన్షన్ App Group ద్వారా
  చొప్పిస్తుంది (ఎక్స్‌టెన్షన్‌లకు మైక్రోఫోన్ యాక్సెస్ లేదు — నమోదు చేయబడింది,
  దాటవేయబడలేదు).
- **FFI** (`avatype-ffi`): కోర్ పై C ABI + JNI బైండింగ్‌లు.
- **CI/CD:** CI (Linux/Windows/macOS పై fmt/clippy/పరీక్షలు, ఫ్రంటెండ్
  బిల్డ్, మానిఫెస్ట్ ధృవీకరణ), డెస్క్‌టాప్ బండిల్స్ (AppImage/DEB/RPM,
  MSI/NSIS, DMG), మొబైల్ (cargo-ndk ద్వారా APK/AAB, iOS సిమ్యులేటర్),
  SHA256SUMS తో ట్యాగ్ చేసిన విడుదలలు, కోడ్-నాణ్యత మరియు భద్రతా
  వర్క్‌ఫ్లోలు, dependabot, issue/PR టెంప్లేట్‌లు.
- **డాక్స్:** ద్విభాషా README, పరిశోధన, నిర్మాణం, ధృవీకరణ,
  ప్లాట్‌ఫారమ్‌లు, గోప్యత, సమస్య పరిష్కారం; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## నిజంగా పరీక్షించబడింది

| పరీక్ష | ఆధారం |
|---|---|
| TinyASR fa/en ట్రాన్స్‌క్రిప్షన్, LID, స్ట్రీమింగ్, టైమ్‌స్టాంప్‌లు | integration, Linux x86_64, సింథటిక్ Piper ప్రసంగం, పద-పరిపూర్ణం |
| నిజమైన డౌన్‌లోడ్‌లకు వ్యతిరేకంగా మోడల్ మానిఫెస్ట్ చెక్‌సమ్‌లు | integration |
| డౌన్‌లోడ్ తిరిగి ప్రారంభం (Range), షార్ట్-రీడ్ రీట్రై, చెక్‌సమ్ తిరస్కరణ, అటామిక్ ఇన్‌స్టాల్ | unit (స్థానిక HTTP సర్వర్) |
| ఆడియో mono/రీసాంపిల్/రింగ్ బఫర్/నిశ్శబ్దం, టెక్స్ట్ నిఘంటువు/అంతరం/RTL, స్టోరేజ్ రౌండ్‌ట్రిప్ | unit (8 కోర్ పరీక్షలు) |
| TinyASR అప్‌స్ట్రీమ్ పరీక్ష సూట్ | unit (32 పరీక్షలు) |
| CLI ఎండ్-టు-ఎండ్: ఇన్‌స్టాల్ → doctor → fa/en auto ట్రాన్స్‌క్రైబ్ | integration, Linux |
| డెస్క్‌టాప్ ఫ్రంటెండ్ బిల్డ్ (tsc + vite) | compiled |
| డెస్క్‌టాప్ Rust షెల్ `cargo check` + విడుదల బైనరీ (21 MB) | compiled, Linux |
| JNI ఫీచర్‌తో FFI క్రేట్ | compiled, Linux |
| వర్క్‌ఫ్లో YAML చెల్లుబాటు | parsed |

## కొలిచిన పనితీరు (ఈ మెషీన్: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: ఫైల్ పాస్ 318 ms (RTF 0.039); ప్రాసెస్ ప్రారంభం + మోడల్ లోడ్‌తో
  సహా CLI ఎండ్-టు-ఎండ్ 0.78–1.17 s వాల్; గరిష్ఠ RSS 96 MB.
- en 6.80 s: ఫైల్ పాస్ 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- స్ట్రీమింగ్ బర్స్ట్ RTF 0.30–0.39, క్లిప్‌కు 20–23 పార్షియళ్లతో.
- LID ~105–114 ms, రెండు భాషల్లో p ≈ 0.95.
- మోడల్ ప్యాక్ డౌన్‌లోడ్ 36.6 MB; ఇన్‌స్టాల్ చేయబడింది 41 MB; లోడ్ 0.3–0.9 s.
- `benchmarks/run.sh` తో పునరావృతం చేయండి.

హెచ్చరిక: సింథటిక్ శుభ్రమైన TTS ప్రసంగం. నిజమైన-మైక్రోఫోన్ ఖచ్చితత్వం,
శబ్ద వాతావరణాలు, దీర్ఘ రికార్డింగ్‌లు మరియు ఫోన్ థర్మల్స్ కొలవబడలేదు.

## ఇంకా ధృవీకరించబడలేదు / అసంపూర్ణం

- **GitHub పుష్:** రిపోజిటరీ `4rsh14/avatype` ఉంది కానీ Muse
  GitHub కనెక్టర్‌కు ప్రస్తుతం రీడ్-ఓన్లీ యాక్సెస్ ఉంది (రాయడంపై 403);
  ఇంకా ఏదీ పుష్ చేయబడలేదు, కాబట్టి CI ఎప్పుడూ నడవలేదు. మొదటి పుష్
  Windows/macOS/Android/iOS కోసం నిజమైన కంపైల్ గేట్ అవుతుంది.
- **Android:** స్థానికంగా కంపైల్ చేయబడలేదు (dev వాతావరణంలో SDK/NDK లేదు);
  Kotlin + Gradle + JNI నమోదు చేయబడిన APIలకు వ్యతిరేకంగా వ్రాయబడ్డాయి.
  ఎమ్యులేటర్ మరియు భౌతిక (Galaxy A52s) పరీక్ష పెండింగ్‌లో ఉంది.
- **iOS:** స్థానికంగా కంపైల్ చేయబడలేదు (Xcode లేదు); సంతకం లేని సిమ్యులేటర్
  బిల్డ్ CI లో ఉంది. సంతకం చేసిన IPA కు సంతకం రహస్యాలు అవసరం.
- **డెస్క్‌టాప్ నిజమైన వినియోగం:** మైక్రోఫోన్ క్యాప్చర్, గ్లోబల్ షార్ట్‌కట్ మరియు
  టెక్స్ట్ చొప్పించడానికి Arch/Wayland, Windows మరియు macOS పై భౌతిక పరీక్ష
  అవసరం. ఓవర్‌లే విండో మరియు యాప్-వారీ సెట్టింగ్‌లు ఇంకా నిర్మించబడలేదు;
  సెట్టింగ్‌ల UI కనీసంగా ఉంది (భాష + చరిత్ర).
- **నిజమైన HTTPS పై మోడల్ డౌన్‌లోడ్** dev శాండ్‌బాక్స్ నుండి ఉపయోగించబడలేదు
  (ఎగ్రెస్ ప్రాక్సీ HTTP క్లయింట్‌ను తిరస్కరిస్తుంది); అదే కోడ్ పాత్ స్థానిక-సర్వర్
  తిరిగి ప్రారంభ పరీక్షలు మరియు సీడ్ చేసిన-ఫైల్ ఇన్‌స్టాల్‌ల ద్వారా కవర్ చేయబడింది.
- **HF రివిజన్ పిన్నింగ్:** మానిఫెస్ట్ చెక్‌సమ్‌లను మరియు `main`
  రివిజన్‌ను పిన్ చేస్తుంది; మొదటి విడుదలకు ముందు ఒక కమిట్ SHA కు పిన్ చేయండి.
- బ్రాండింగ్ ఒక ఉత్పత్తి చేయబడిన ప్లేస్‌హోల్డర్ ఐకాన్; ఇంకా స్క్రీన్‌షాట్‌లు లేవు.
- స్టోర్ ప్రచురణ లేదు (Play/App Store) — రూపకల్పన ప్రకారం, స్పష్టమైన
  అధికారం మరియు ఆధారాలు అవసరం.

## లైసెన్సింగ్ బాధ్యతలు

- మొత్తం ఉత్పత్తి GPL-3.0-or-later (TinyASR కోడ్ + మోడళ్లకు ఇది అవసరం).
- వెండర్ చేసిన TinyASR సోర్స్ ప్యాకేజింగ్ ఫీల్డ్‌లు తప్ప మార్చబడలేదు;
  `crates/tinyasr/VENDORED.md` పిన్ చేసిన కమిట్‌ను నమోదు చేస్తుంది. Crates.io
  `tinyasr` 0.1.0 API v9, అందుకే API v10 ను వెండర్ చేయడం.
- NOTICE Silero VAD (MIT) మరియు YODAS v3 (CC BY 3.0) ఆపాదింపును
  కలిగి ఉంటుంది. ఆధార లైసెన్స్‌లు భద్రతా వర్క్‌ఫ్లోలో తనిఖీ చేయబడతాయి;
  `cargo license` అవుట్‌పుట్‌ను విడుదలకు సమీక్షించాలి.

_ఈ అనువాదం ప్రాథమిక/యంత్ర అనువాదం; దీన్ని మెరుగుపరచడం స్వాగతం._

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
