# የምህንድስና ሪፖርት — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

የAvaType 0.2.0 ታማኝ ሁኔታ (ገና አልወጣም)። የማስረጃ ስያሜዎች፦
የተገነባ / ክፍል / ውህደት / ኢሙሌተር / አካላዊ።

## የተተገበረ

- **ምርምር** ስለ Voquill፣ Handy፣ OpenWhispr፣ JDrechsler/speech-to-text
  እና TinyASR ከፈቃዶች ጋር (`docs/en/research.md`)። ስሙ ከVoxType
  (ከ≥3 ፕሮጀክቶች ጋር ይጋጫል) ወደ AvaType ተቀይሯል።
- **የRust ዋና ክፍል** (`avatype-core`)፦ የተጠበቀ የሞዴል ማኒፌስት፣ ሊቀጥሉ
  የሚችሉ በSHA-256 የተረጋገጡ አቶሚክ የሞዴል ማውረዶች (+ በእጅ ከመስመር ውጭ መጫን፣
  የproxy/NO_PROXY አያያዝ)፣ የድምጽ ቧንቧ ረዳቶች፣ የfa/en ጽሑፍ
  መደበኛ ማድረግ፣ የማወቂያ ዝንባሌ ያለው ብጁ መዝገበ ቃላት፣ አካባቢ
  ቅንብሮች/ታሪክ፣ `AsrEngine` ባህሪ (trait) + የሚፈሱ ክፍለ ጊዜዎች እና
  የቋንቋ መለየት ያለው የTinyASR ትግበራ።
- **CLI** (`avatype`)፦ `download-model`፣ `transcribe` (fa/en/auto)፣
  `doctor`። 4.1 MB ፕሮግራም።
- **ዴስክቶፕ** (Tauri 2 + React/TS፣ fa RTL + en)፦ የማይክሮፎን መያዝ (cpal)፣
  ቀጥታ ከፊሎች ያሉት የሚፈስ መናገር፣ ራስ-ሰር የቋንቋ ID፣
  የቅንጥብ ሰሌዳ አማራጭ ጋር ማስገባት፣ ትሬይ፣ Alt+Space ዓለም አቀፍ አቋራጭ፣
  ለWayland `--toggle`/`--cancel` የአንድ ምሳሌ የርቀት መቆጣጠሪያ፣ ታሪክ።
- **Android** (Kotlin)፦ የሞዴል ማውረድ እና መናገር ያለው መተግበሪያ፣ ጽሑፍን
  ወደ ማንኛውም መስክ የሚያስገባ እውነተኛ የIME የድምጽ ኪቦርድ፣ በJNI FFI በኩል።
- **iOS** (SwiftUI + UIKit ቅጥያ)፦ ተያዥ መተግበሪያ ይቀርጻል እና
  ይገለብጣል፤ የኪቦርድ ቅጥያ በApp Group በኩል ያስገባል (ቅጥያዎች
  የማይክሮፎን መዳረሻ የላቸውም — ተመዝግቧል፣ አልተሻገረም)።
- **FFI** (`avatype-ffi`)፦ በዋና ክፍሉ ላይ C ABI + JNI ማሰሪያዎች።
- **CI/CD፦** CI (fmt/clippy/ሙከራዎች በLinux/Windows/macOS ላይ፣ የፊት
  ግንባታ፣ የማኒፌስት ማረጋገጫ)፣ የዴስክቶፕ ጥቅሎች (AppImage/DEB/RPM፣
  MSI/NSIS፣ DMG)፣ ሞባይል (APK/AAB በcargo-ndk በኩል፣ iOS ሲሙሌተር)፣
  SHA256SUMS ያላቸው የተሰየሙ ልቀቶች፣ የኮድ ጥራት እና የደህንነት
  የሥራ ፍሰቶች፣ dependabot፣ የissue/PR አብነቶች።
- **ሰነዶች፦** የሁለት ቋንቋ README፣ ምርምር፣ ሥነ ሕንፃ፣ ማረጋገጫ፣
  መድረኮች፣ ግላዊነት፣ ችግር መፍታት፤ CONTRIBUTING፣ SECURITY፣
  CODE_OF_CONDUCT፣ CHANGELOG፣ LICENSE፣ NOTICE።

## በእውነት የተሞከረ

| ሙከራ | ማስረጃ |
|---|---|
| የTinyASR fa/en ግልባጭ፣ LID፣ መፍሰስ፣ የጊዜ ማህተሞች | ውህደት፣ Linux x86_64፣ ሰው ሠራሽ Piper ንግግር፣ ቃል-ፍጹም |
| የሞዴል ማኒፌስት ቼክሰሞች ከእውነተኛ ማውረዶች ጋር | ውህደት |
| የማውረድ መቀጠል (Range)፣ የአጭር ንባብ እንደገና መሞከር፣ የቼክሰም ውድቅ፣ አቶሚክ መጫን | ክፍል (አካባቢ HTTP አገልጋይ) |
| የድምጽ mono/እንደገና ናሙና/ቀለበት ቋት/ዝምታ፣ የጽሑፍ መዝገበ ቃላት/ክፍተት/RTL፣ የማከማቻ ዙር | ክፍል (8 የዋና ክፍል ሙከራዎች) |
| የTinyASR የላይኛው የሙከራ ስብስብ | ክፍል (32 ሙከራዎች) |
| CLI ከጫፍ እስከ ጫፍ፦ መጫን → doctor → fa/en auto መገልበጥ | ውህደት፣ Linux |
| የዴስክቶፕ ፊት ግንባታ (tsc + vite) | ተገንብቷል |
| የዴስክቶፕ Rust ዛጎል `cargo check` + የልቀት ፕሮግራም (21 MB) | ተገንብቷል፣ Linux |
| የJNI ባህሪ ያለው የFFI crate | ተገንብቷል፣ Linux |
| የሥራ ፍሰት YAML ትክክለኛነት | ተተንትኗል (parsed) |

## የተለካ አፈጻጸም (ይህ ማሽን፦ Linux x86_64 VM፣ 4 vCPU)

- fa 8.19 s፦ የፋይል ዙር 318 ms (RTF 0.039)፤ CLI ከጫፍ እስከ ጫፍ 0.78–1.17 s
  የሂደት መጀመር + ሞዴል መጫንን ጨምሮ የግድግዳ ጊዜ፤ ከፍተኛ RSS 96 MB።
- en 6.80 s፦ የፋይል ዙር 383 ms (RTF 0.056)፤ CLI 0.63–0.67 s፤ RSS ~91 MB።
- የሚፈስ ፍንዳታ RTF 0.30–0.39 ለእያንዳንዱ ቅንጭብ 20–23 ከፊሎች ጋር።
- LID ~105–114 ms፣ p ≈ 0.95 ሁለቱም ቋንቋዎች።
- የሞዴል ጥቅል ማውረድ 36.6 MB፤ ተጭኗል 41 MB፤ መጫን 0.3–0.9 s።
- በ`benchmarks/run.sh` ይድገሙ።

ማስጠንቅቂያ፦ ሰው ሠራሽ ንጹሕ TTS ንግግር። የእውነተኛ ማይክሮፎን ትክክለኛነት፣
ጫጫታ አካባቢዎች፣ ረጅም ቀረጻዎች እና የስልክ ሙቀት አልተለኩም።

## ገና ያልተረጋገጠ / ያልተጠናቀቀ

- **የGitHub መግፋት (push)፦** መጋዘኑ `4rsh14/avatype` አለ ግን የClaude
  GitHub ማገናኛ በአሁኑ ጊዜ የማንበብ ብቻ መዳረሻ አለው (በመጻፍ ላይ 403)፤
  ገና ምንም አልተገፋም፣ ስለዚህ CI ፈጽሞ አልሠራም። የመጀመሪያው መግፋት
  ለWindows/macOS/Android/iOS እውነተኛው የመገንባት በር ይሆናል።
- **Android፦** በአካባቢ አልተገነባም (በልማት አካባቢ SDK/NDK የለም)፤
  Kotlin + Gradle + JNI ከተመዘገቡ APIዎች ጋር ተጽፈዋል። የኢሙሌተር
  እና አካላዊ (Galaxy A52s) ሙከራ በመጠበቅ ላይ።
- **iOS፦** በአካባቢ አልተገነባም (Xcode የለም)፤ ያልተፈረመ የሲሙሌተር
  ግንባታ በCI ውስጥ ነው። የተፈረመ IPA የመፈረም ምስጢሮችን ያስፈልገዋል።
- **እውነተኛ የዴስክቶፕ አጠቃቀም፦** የማይክሮፎን መያዝ፣ ዓለም አቀፍ አቋራጭ እና
  ጽሑፍ ማስገባት በArch/Wayland፣ Windows እና macOS ላይ አካላዊ ሙከራ ያስፈልጋቸዋል።
  የሽፋን መስኮት እና ለእያንዳንዱ መተግበሪያ ቅንብሮች ገና አልተገነቡም፤
  የቅንብሮች በይነገጽ አነስተኛ ነው (ቋንቋ + ታሪክ)።
- **በእውነተኛ HTTPS ላይ የሞዴል ማውረድ** ከልማት ሳንድቦክሱ አልተፈጸመም
  (የመውጫ proxy የHTTP ደንበኛውን ይቃወማል)፤ ተመሳሳይ የኮድ መንገድ
  በአካባቢ-አገልጋይ የመቀጠል ሙከራዎች እና በተዘሩ ፋይል መጫኖች ይሸፈናል።
- **የHF ክለሳ መጠበቅ፦** ማኒፌስቱ ቼክሰሞችን እና `main` ክለሳን ይጠብቃል፤
  ከመጀመሪያ ልቀት በፊት ወደ commit SHA ይጠብቁ።
- የምርት ስም የተፈጠረ የቦታ ያዥ አዶ ነው፤ ገና የምስል ቅጽበቶች የሉም።
- የሱቅ ህትመት የለም (Play/App Store) — በንድፍ፣ ግልጽ ፈቃድ እና ማስረጃዎችን ያስፈልገዋል።

## የፈቃድ ግዴታዎች

- መላው ምርት GPL-3.0-or-later (የTinyASR ኮድ + ሞዴሎች ያስፈልጉታል)።
- የተካተተ የTinyASR ምንጭ ከማሸግ መስኮች በስተቀር አልተቀየረም፤
  `crates/tinyasr/VENDORED.md` የተጠበቀውን commit ይመዘግባል። Crates.io
  `tinyasr` 0.1.0 API v9 ነው፣ ስለዚህ API v10 ተካቷል።
- NOTICE Silero VAD (MIT) እና YODAS v3 (CC BY 3.0) እውቅናን ይይዛል።
  የጥገኝነት ፈቃዶች በደህንነት የሥራ ፍሰት ውስጥ ይረጋገጣሉ፤ የ`cargo license`
  ውጤት ለእያንዳንዱ ልቀት መገምገም አለበት።

_ይህ የመጀመሪያ/የማሽን ትርጉም ነው፤ ማሻሻያዎች እንኳን ደህና መጡ።_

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
