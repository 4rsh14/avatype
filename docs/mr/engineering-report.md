# अभियांत्रिकी अहवाल — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 (अद्याप प्रसिद्ध नाही) ची प्रामाणिक स्थिती. पुरावा लेबल:
compiled / unit / integration / emulator / physical.

## अंमलात आणलेले

- **संशोधन** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  आणि TinyASR चे परवान्यांसह (`docs/en/research.md`). नाव VoxType
  (≥3 प्रकल्पांशी टकरले) वरून AvaType केले.
- **Rust कोर** (`avatype-core`): पिन केलेले मॉडेल मॅनिफेस्ट, पुन्हा सुरू करता येणारे
  SHA-256-पडताळलेले ॲटॉमिक मॉडेल डाउनलोड (+ मॅन्युअल ऑफलाइन इन्स्टॉल,
  प्रॉक्सी/NO_PROXY हाताळणी), ऑडिओ पाइपलाइन हेल्पर, fa/en मजकूर
  सामान्यीकरण, ओळख बायसिंगसह सानुकूल शब्दकोश, स्थानिक
  सेटिंग्ज/इतिहास, `AsrEngine` ट्रेट + स्ट्रीमिंग सेशन आणि भाषा
  ओळखीसह TinyASR अंमलबजावणी.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB बायनरी.
- **डेस्कटॉप** (Tauri 2 + React/TS, fa RTL + en): माइक कॅप्चर (cpal),
  लाइव्ह पार्शियलसह स्ट्रीमिंग डिक्टेशन, ऑटो भाषा ID, क्लिपबोर्ड
  फॉलबॅकसह इन्सर्शन, ट्रे, Alt+Space ग्लोबल शॉर्टकट,
  Wayland साठी `--toggle`/`--cancel` सिंगल-इंस्टन्स रिमोट, इतिहास.
- **Android** (Kotlin): मॉडेल डाउनलोड आणि डिक्टेशन असलेले ॲप, कोणत्याही फील्डमध्ये
  मजकूर कमिट करणारे खरे IME व्हॉइस कीबोर्ड, JNI FFI द्वारे.
- **iOS** (SwiftUI + UIKit एक्स्टेंशन): कंटेनिंग ॲप रेकॉर्ड आणि
  ट्रान्सक्राइब करते; कीबोर्ड एक्स्टेंशन App Group द्वारे इन्सर्ट करते (एक्स्टेंशन्सना
  मायक्रोफोन प्रवेश नाही — दस्तऐवजीकृत, बायपास केलेले नाही).
- **FFI** (`avatype-ffi`): कोरवर C ABI + JNI बाइंडिंग.
- **CI/CD:** CI (Linux/Windows/macOS वर fmt/clippy/चाचण्या, फ्रंटएंड
  बिल्ड, मॅनिफेस्ट पडताळणी), डेस्कटॉप बंडल (AppImage/DEB/RPM,
  MSI/NSIS, DMG), मोबाईल (cargo-ndk द्वारे APK/AAB, iOS सिम्युलेटर),
  SHA256SUMS सह टॅग केलेली रिलीझ, कोड-गुणवत्ता आणि सुरक्षा
  वर्कफ्लो, dependabot, issue/PR टेम्पलेट.
- **दस्तऐवज:** द्विभाषिक README, संशोधन, आर्किटेक्चर, पडताळणी,
  प्लॅटफॉर्म, गोपनीयता, समस्या निवारण; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## खरोखर चाचणी घेतलेले

| चाचणी | पुरावा |
|---|---|
| TinyASR fa/en ट्रान्सक्रिप्शन, LID, स्ट्रीमिंग, टाइमस्टॅम्प | integration, Linux x86_64, सिंथेटिक Piper वाणी, शब्दशः अचूक |
| खऱ्या डाउनलोडविरुद्ध मॉडेल मॅनिफेस्ट चेकसम | integration |
| डाउनलोड पुन्हा सुरू करणे (Range), शॉर्ट-रीड पुन्हा प्रयत्न, चेकसम नकार, ॲटॉमिक इन्स्टॉल | unit (स्थानिक HTTP सर्व्हर) |
| ऑडिओ मोनो/रीसॅम्पल/रिंग बफर/शांतता, मजकूर शब्दकोश/अंतर/RTL, स्टोरेज राउंडट्रिप | unit (8 कोर चाचण्या) |
| TinyASR अपस्ट्रीम चाचणी संच | unit (32 चाचण्या) |
| CLI एंड-टू-एंड: इन्स्टॉल → doctor → fa/en auto ट्रान्सक्राइब | integration, Linux |
| डेस्कटॉप फ्रंटएंड बिल्ड (tsc + vite) | compiled |
| डेस्कटॉप Rust शेल `cargo check` + release बायनरी (21 MB) | compiled, Linux |
| JNI वैशिष्ट्यासह FFI crate | compiled, Linux |
| वर्कफ्लो YAML वैधता | parsed |

## मोजलेली कामगिरी (हे मशीन: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: फाइल पास 318 ms (RTF 0.039); CLI एंड-टू-एंड 0.78–1.17 s
  वॉल वेळ ज्यात प्रोसेस स्टार्ट + मॉडेल लोड समाविष्ट; कमाल RSS 96 MB.
- en 6.80 s: फाइल पास 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- स्ट्रीमिंग बर्स्ट RTF 0.30–0.39 प्रति क्लिप 20–23 पार्शियलसह.
- LID ~105–114 ms, दोन्ही भाषांमध्ये p ≈ 0.95.
- मॉडेल पॅक डाउनलोड 36.6 MB; इन्स्टॉल केलेले 41 MB; लोड 0.3–0.9 s.
- `benchmarks/run.sh` ने पुन्हा करा.

सावधगिरी: सिंथेटिक स्वच्छ TTS वाणी. खऱ्या-मायक्रोफोनची अचूकता, गोंगाटयुक्त
परिसर, लांब रेकॉर्डिंग आणि फोन थर्मल अमोजलेले आहेत.

## अद्याप पडताळलेले नाही / अपूर्ण

- **GitHub पुश:** रिपॉझिटरी `4rsh14/avatype` अस्तित्वात आहे पण Muse
  GitHub कनेक्टरकडे सध्या फक्त-वाचन प्रवेश आहे (लेखनावर 403);
  अद्याप काहीही पुश झालेले नाही, त्यामुळे CI कधीही चाललेले नाही. पहिला पुश
  Windows/macOS/Android/iOS साठी खरा कंपाइल गेट असेल.
- **Android:** स्थानिकरित्या कंपाइल झालेले नाही (dev वातावरणात SDK/NDK नाही);
  Kotlin + Gradle + JNI दस्तऐवजीकृत API विरुद्ध लिहिलेले आहेत. एम्युलेटर
  आणि भौतिक (Galaxy A52s) चाचणी बाकी.
- **iOS:** स्थानिकरित्या कंपाइल झालेले नाही (Xcode नाही); स्वाक्षरीविरहित सिम्युलेटर बिल्ड
  CI मध्ये आहे. स्वाक्षरी केलेल्या IPA साठी स्वाक्षरी सीक्रेट लागतात.
- **डेस्कटॉप खरा वापर:** मायक्रोफोन कॅप्चर, ग्लोबल शॉर्टकट आणि मजकूर
  इन्सर्शनसाठी Arch/Wayland, Windows आणि macOS वर भौतिक चाचणी लागते.
  ओव्हरले विंडो आणि प्रति-ॲप सेटिंग्ज अद्याप बनलेल्या नाहीत; सेटिंग्ज UI
  किमान आहे (भाषा + इतिहास).
- **खऱ्या HTTPS वर मॉडेल डाउनलोड** dev सँडबॉक्समधून वापरले गेले नाही
  (एग्रेस प्रॉक्सी HTTP क्लायंट नाकारतो); तोच कोड पाथ
  स्थानिक-सर्व्हर पुन्हा-सुरू चाचण्या आणि सीड केलेल्या फाइल इन्स्टॉलने व्यापलेला आहे.
- **HF रिव्हिजन पिनिंग:** मॅनिफेस्ट चेकसम आणि `main`
  रिव्हिजन पिन करते; पहिल्या रिलीझआधी कमिट SHA वर पिन करा.
- ब्रँडिंग हे तयार केलेले प्लेसहोल्डर चिन्ह आहे; अद्याप स्क्रीनशॉट नाहीत.
- स्टोअर प्रकाशन नाही (Play/App Store) — रचनेनुसार, स्पष्ट
  प्राधिकरण आणि क्रेडेन्शियल्स लागतात.

## परवाना जबाबदाऱ्या

- संपूर्ण उत्पादन GPL-3.0-or-later (TinyASR कोड + मॉडेल्स त्याची मागणी करतात).
- Vendored TinyASR सोर्स पॅकेजिंग फील्ड वगळता बदललेला नाही;
  `crates/tinyasr/VENDORED.md` पिन केलेला कमिट नोंदवते. Crates.io
  `tinyasr` 0.1.0 हा API v9 आहे, म्हणून API v10 vendoring.
- NOTICE मध्ये Silero VAD (MIT) आणि YODAS v3 (CC BY 3.0)
  श्रेय आहे. निर्भरता परवाने सुरक्षा वर्कफ्लोमध्ये तपासले जातात;
  `cargo license` आउटपुट प्रति रिलीझ तपासले जावे.

_हे भाषांतर प्रारंभिक/यंत्र-भाषांतरित आहे; ते सुधारण्याचे योगदान स्वागतार्ह आहे._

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
