# इंजीनियरिंग रिपोर्ट — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (अभी जारी नहीं) की ईमानदार स्थिति। साक्ष्य लेबल:
compiled / unit / integration / emulator / physical।

## कार्यान्वित

- **शोध** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  और TinyASR का लाइसेंस सहित (`docs/en/research.md`)। नाम VoxType
  (≥3 परियोजनाओं से टकराया) से बदलकर AvaType किया गया।
- **Rust कोर** (`avatype-core`): पिन किया गया मॉडल मैनिफ़ेस्ट, फिर से शुरू करने योग्य
  SHA-256-सत्यापित एटॉमिक मॉडल डाउनलोड (+ मैन्युअल ऑफ़लाइन इंस्टॉल,
  प्रॉक्सी/NO_PROXY हैंडलिंग), ऑडियो पाइपलाइन हेल्पर, fa/en टेक्स्ट
  सामान्यीकरण, पहचान बायसिंग के साथ कस्टम शब्दकोश, स्थानीय
  सेटिंग्स/इतिहास, `AsrEngine` ट्रेट + स्ट्रीमिंग सेशन और भाषा
  पहचान के साथ TinyASR कार्यान्वयन।
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`। 4.1 MB बाइनरी।
- **डेस्कटॉप** (Tauri 2 + React/TS, fa RTL + en): माइक कैप्चर (cpal),
  लाइव पार्शियल के साथ स्ट्रीमिंग डिक्टेशन, ऑटो भाषा ID, क्लिपबोर्ड
  फ़ॉलबैक के साथ इंसर्शन, ट्रे, Alt+Space ग्लोबल शॉर्टकट,
  Wayland के लिए `--toggle`/`--cancel` सिंगल-इंस्टेंस रिमोट, इतिहास।
- **Android** (Kotlin): मॉडल डाउनलोड और डिक्टेशन वाला ऐप, किसी भी फ़ील्ड में
  टेक्स्ट कमिट करने वाला असली IME वॉइस कीबोर्ड, JNI FFI के माध्यम से।
- **iOS** (SwiftUI + UIKit एक्सटेंशन): कंटेनिंग ऐप रिकॉर्ड और
  ट्रांसक्राइब करता है; कीबोर्ड एक्सटेंशन App Group के माध्यम से इंसर्ट करता है (एक्सटेंशन
  के पास माइक्रोफ़ोन पहुँच नहीं है — दस्तावेज़ित, बायपास नहीं किया गया)।
- **FFI** (`avatype-ffi`): कोर पर C ABI + JNI बाइंडिंग।
- **CI/CD:** CI (Linux/Windows/macOS पर fmt/clippy/परीक्षण, फ़्रंटएंड
  बिल्ड, मैनिफ़ेस्ट सत्यापन), डेस्कटॉप बंडल (AppImage/DEB/RPM,
  MSI/NSIS, DMG), मोबाइल (cargo-ndk के माध्यम से APK/AAB, iOS सिम्युलेटर),
  SHA256SUMS के साथ टैग किए गए रिलीज़, कोड-गुणवत्ता और सुरक्षा
  वर्कफ़्लो, dependabot, issue/PR टेम्पलेट।
- **दस्तावेज़:** द्विभाषी README, शोध, आर्किटेक्चर, सत्यापन,
  प्लेटफ़ॉर्म, गोपनीयता, समस्या निवारण; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE।

## वास्तव में परीक्षण किया गया

| परीक्षण | साक्ष्य |
|---|---|
| TinyASR fa/en ट्रांसक्रिप्शन, LID, स्ट्रीमिंग, टाइमस्टैम्प | integration, Linux x86_64, सिंथेटिक Piper वाणी, शब्द-दर-शब्द सही |
| असली डाउनलोड के विरुद्ध मॉडल मैनिफ़ेस्ट चेकसम | integration |
| डाउनलोड फिर शुरू करना (Range), शॉर्ट-रीड पुनः प्रयास, चेकसम अस्वीकृति, एटॉमिक इंस्टॉल | unit (स्थानीय HTTP सर्वर) |
| ऑडियो मोनो/रीसैंपल/रिंग बफ़र/मौन, टेक्स्ट शब्दकोश/अंतराल/RTL, स्टोरेज राउंडट्रिप | unit (8 कोर परीक्षण) |
| TinyASR अपस्ट्रीम परीक्षण सूट | unit (32 परीक्षण) |
| CLI एंड-टू-एंड: इंस्टॉल → doctor → fa/en auto ट्रांसक्राइब | integration, Linux |
| डेस्कटॉप फ़्रंटएंड बिल्ड (tsc + vite) | compiled |
| डेस्कटॉप Rust शेल `cargo check` + release बाइनरी (21 MB) | compiled, Linux |
| JNI फ़ीचर वाला FFI crate | compiled, Linux |
| वर्कफ़्लो YAML वैधता | parsed |

## मापा गया प्रदर्शन (यह मशीन: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: फ़ाइल पास 318 ms (RTF 0.039); CLI एंड-टू-एंड 0.78–1.17 s
  वॉल समय जिसमें प्रोसेस स्टार्ट + मॉडल लोड शामिल; अधिकतम RSS 96 MB।
- en 6.80 s: फ़ाइल पास 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB।
- स्ट्रीमिंग बर्स्ट RTF 0.30–0.39 प्रति क्लिप 20–23 पार्शियल के साथ।
- LID ~105–114 ms, दोनों भाषाओं में p ≈ 0.95।
- मॉडल पैक डाउनलोड 36.6 MB; इंस्टॉल किया गया 41 MB; लोड 0.3–0.9 s।
- `benchmarks/run.sh` से दोहराएँ।

चेतावनी: सिंथेटिक साफ़ TTS वाणी। असली-माइक्रोफ़ोन सटीकता, शोर भरे
वातावरण, लंबी रिकॉर्डिंग और फ़ोन थर्मल अमापित हैं।

## अभी सत्यापित नहीं / अधूरा

- **GitHub पुश:** रिपॉज़िटरी `4rsh14/avatype` मौजूद है लेकिन Muse
  GitHub कनेक्टर के पास वर्तमान में केवल-पठन पहुँच है (लेखन पर 403);
  अभी कुछ भी पुश नहीं हुआ है, इसलिए CI कभी नहीं चला। पहला पुश
  Windows/macOS/Android/iOS के लिए असली कंपाइल गेट होगा।
- **Android:** स्थानीय रूप से कंपाइल नहीं हुआ (dev वातावरण में कोई SDK/NDK नहीं);
  Kotlin + Gradle + JNI दस्तावेज़ित API के विरुद्ध लिखे गए हैं। एम्युलेटर
  और भौतिक (Galaxy A52s) परीक्षण बाकी।
- **iOS:** स्थानीय रूप से कंपाइल नहीं हुआ (कोई Xcode नहीं); अहस्ताक्षरित सिम्युलेटर बिल्ड
  CI में है। हस्ताक्षरित IPA के लिए हस्ताक्षर सीक्रेट चाहिए।
- **डेस्कटॉप असली उपयोग:** माइक्रोफ़ोन कैप्चर, ग्लोबल शॉर्टकट और टेक्स्ट
  इंसर्शन के लिए Arch/Wayland, Windows और macOS पर भौतिक परीक्षण चाहिए।
  ओवरले विंडो और प्रति-ऐप सेटिंग्स अभी नहीं बनी हैं; सेटिंग्स UI
  न्यूनतम है (भाषा + इतिहास)।
- **असली HTTPS पर मॉडल डाउनलोड** dev सैंडबॉक्स से अभ्यास नहीं किया गया
  (एग्रेस प्रॉक्सी HTTP क्लाइंट को अस्वीकार करता है); वही कोड पाथ
  स्थानीय-सर्वर फिर-शुरू परीक्षणों और सीड की गई फ़ाइल इंस्टॉल द्वारा कवर है।
- **HF रिवीज़न पिनिंग:** मैनिफ़ेस्ट चेकसम और `main`
  रिवीज़न पिन करता है; पहले रिलीज़ से पहले कमिट SHA पर पिन करें।
- ब्रांडिंग एक उत्पन्न प्लेसहोल्डर आइकन है; अभी कोई स्क्रीनशॉट नहीं।
- कोई स्टोर प्रकाशन नहीं (Play/App Store) — डिज़ाइन द्वारा, स्पष्ट
  प्राधिकरण और क्रेडेंशियल चाहिए।

## लाइसेंसिंग दायित्व

- पूरा उत्पाद GPL-3.0-or-later (TinyASR कोड + मॉडल इसकी माँग करते हैं)।
- Vendored TinyASR सोर्स पैकेजिंग फ़ील्ड को छोड़कर अपरिवर्तित है;
  `crates/tinyasr/VENDORED.md` पिन किया गया कमिट दर्ज करता है। Crates.io
  `tinyasr` 0.1.0 API v9 है, इसलिए API v10 vendoring।
- NOTICE में Silero VAD (MIT) और YODAS v3 (CC BY 3.0)
  श्रेय है। निर्भरता लाइसेंस सुरक्षा वर्कफ़्लो में जाँचे जाते हैं;
  `cargo license` आउटपुट प्रति रिलीज़ समीक्षा किया जाना चाहिए।

_यह अनुवाद प्रारंभिक/मशीन-अनूदित है; इसे बेहतर बनाने के योगदान का स्वागत है।_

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
