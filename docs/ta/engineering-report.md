# பொறியியல் அறிக்கை — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 இன் நேர்மையான நிலை (வெளியிடப்படவில்லை). சான்றுக் குறிகள்: தொகுக்கப்பட்டது / அலகு / ஒருங்கிணைப்பு / எமுலேட்டர் / உடல்.

## செயல்படுத்தப்பட்டது

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text மற்றும் TinyASR பற்றிய **ஆராய்ச்சி** உரிமங்களுடன் ([research.md](research.md)). பெயர் VoxType இலிருந்து (≥3 திட்டங்களுடன் மோதியது) AvaType என மாற்றப்பட்டது.
- **Rust மையம்** (`avatype-core`): பின் செய்யப்பட்ட மாதிரி மேனிஃபெஸ்ட், மீண்டும் தொடரக்கூடிய SHA-256-சரிபார்க்கப்பட்ட அணு மாதிரி பதிவிறக்கங்கள் (+ கைமுறை ஆஃப்லைன் நிறுவல், proxy/NO_PROXY கையாளுதல்), ஒலி குழாய் உதவிகள், fa/en உரை இயல்பாக்கம், அங்கீகார சார்புடன் தனிப்பயன் அகராதி, உள்ளூர் அமைப்புகள்/வரலாறு, `AsrEngine` பண்பு + ஸ்ட்ரீமிங் அமர்வுகள் மற்றும் மொழி கண்டறிதலுடன் TinyASR செயல்படுத்தல்.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB பைனரி.
- **டெஸ்க்டாப்** (Tauri 2 + React/TS, fa RTL + en): மைக் பிடிப்பு (cpal), நேரடி பகுதிகளுடன் ஸ்ட்ரீமிங் குரல் எழுத்து, auto மொழி ID, கிளிப்போர்டு மாற்றுடன் செருகல், ட்ரே, Alt+Space உலகளாவிய குறுக்குவழி, Wayland க்கு `--toggle`/`--cancel` ஒற்றை-நிகழ்வு தொலை, வரலாறு.
- **Android** (Kotlin): மாதிரி பதிவிறக்கம் மற்றும் குரல் எழுத்துடன் பயன்பாடு, எந்தப் புலத்திலும் உரையைப் பதியும் உண்மையான IME குரல் விசைப்பலகை, JNI FFI வழியாக.
- **iOS** (SwiftUI + UIKit நீட்டிப்பு): உள்ளடக்கிய பயன்பாடு பதிவு செய்து எழுத்தாக்குகிறது; விசைப்பலகை நீட்டிப்பு App Group வழியாகச் செருகுகிறது (நீட்டிப்புகளுக்கு மைக்ரோஃபோன் அணுகல் இல்லை — ஆவணப்படுத்தப்பட்டது, தவிர்க்கப்படவில்லை).
- **FFI** (`avatype-ffi`): மையத்தின் மீது C ABI + JNI பிணைப்புகள்.
- **CI/CD:** CI (Linux/Windows/macOS இல் fmt/clippy/சோதனைகள், முன்புற உருவாக்கம், மேனிஃபெஸ்ட் சரிபார்ப்பு), டெஸ்க்டாப் தொகுப்புகள் (AppImage/DEB/RPM, MSI/NSIS, DMG), மொபைல் (cargo-ndk வழியாக APK/AAB, iOS சிமுலேட்டர்), SHA256SUMS உடன் குறியிடப்பட்ட வெளியீடுகள், குறியீட்டுத் தரம் மற்றும் பாதுகாப்பு பணிஓட்டங்கள், dependabot, issue/PR வார்ப்புருக்கள்.
- **ஆவணங்கள்:** இருமொழி README, ஆராய்ச்சி, கட்டமைப்பு, சரிபார்ப்பு, தளங்கள், தனியுரிமை, சிக்கல் தீர்வு; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## உண்மையில் சோதிக்கப்பட்டது

| சோதனை | சான்று |
|---|---|
| TinyASR fa/en எழுத்தாக்கம், LID, ஸ்ட்ரீமிங், நேர முத்திரைகள் | ஒருங்கிணைப்பு, Linux x86_64, செயற்கை Piper பேச்சு, சொல்-சரியாக |
| உண்மையான பதிவிறக்கங்களுக்கு எதிராக மாதிரி மேனிஃபெஸ்ட் செக்சம்கள் | ஒருங்கிணைப்பு |
| பதிவிறக்க மீண்டும் தொடர்தல் (Range), குறுகிய-வாசிப்பு மீண்டும் முயற்சி, செக்சம் நிராகரிப்பு, அணு நிறுவல் | அலகு (உள்ளூர் HTTP சர்வர்) |
| ஒலி மோனோ/மீண்டும் மாதிரி/வளைய இடையகம்/மௌனம், உரை அகராதி/இடைவெளி/RTL, சேமிப்பு சுற்றுப்பயணம் | அலகு (8 மைய சோதனைகள்) |
| TinyASR மேல்நிலை சோதனைத் தொகுப்பு | அலகு (32 சோதனைகள்) |
| CLI முழுமையாக: நிறுவல் → doctor → fa/en auto எழுத்தாக்கம் | ஒருங்கிணைப்பு, Linux |
| டெஸ்க்டாப் முன்புற உருவாக்கம் (tsc + vite) | தொகுக்கப்பட்டது |
| டெஸ்க்டாப் Rust ஷெல் `cargo check` + வெளியீட்டு பைனரி (21 MB) | தொகுக்கப்பட்டது, Linux |
| JNI அம்சத்துடன் FFI crate | தொகுக்கப்பட்டது, Linux |
| பணிஓட்ட YAML செல்லுபடி | பாகுபடுத்தப்பட்டது |

## அளவிடப்பட்ட செயல்திறன் (இந்த இயந்திரம்: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: கோப்பு பாஸ் 318 ms (RTF 0.039); CLI முழுமையாக 0.78–1.17 s சுவர், செயல்முறை தொடக்கம் + மாதிரி ஏற்றம் உட்பட; அதிகபட்ச RSS 96 MB.
- en 6.80 s: கோப்பு பாஸ் 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- ஸ்ட்ரீமிங் burst RTF 0.30–0.39, ஒரு கிளிப்பிற்கு 20–23 பகுதிகள்.
- LID ~105–114 ms, இரு மொழிகளிலும் p ≈ 0.95.
- மாதிரித் தொகுப்பு பதிவிறக்கம் 36.6 MB; நிறுவப்பட்டது 41 MB; ஏற்றம் 0.3–0.9 s.
- `benchmarks/run.sh` உடன் மீண்டும் செய்யவும்.

எச்சரிக்கை: செயற்கை தூய்மையான TTS பேச்சு. உண்மையான-மைக்ரோஃபோன் துல்லியம், சத்தமான சூழல்கள், நீண்ட பதிவுகள் மற்றும் தொலைபேசி வெப்பநிலைகள் அளவிடப்படவில்லை.

## இன்னும் சரிபார்க்கப்படவில்லை / முழுமையற்றது

- **GitHub push:** களஞ்சியம் `4rsh14/avatype` உள்ளது, ஆனால் Muse GitHub இணைப்பிக்கு தற்போது வாசிப்பு-மட்டும் அணுகல் உள்ளது (எழுதுவதில் 403); இன்னும் எதுவும் push செய்யப்படவில்லை, எனவே CI ஒருபோதும் இயங்கவில்லை. முதல் push Windows/macOS/Android/iOS க்கு உண்மையான தொகுப்பு வாயிலாக இருக்கும்.
- **Android:** உள்ளூரில் தொகுக்கப்படவில்லை (dev சூழலில் SDK/NDK இல்லை); Kotlin + Gradle + JNI ஆவணப்படுத்தப்பட்ட API களுக்கு எதிராக எழுதப்பட்டுள்ளன. எமுலேட்டர் மற்றும் உடல் (Galaxy A52s) சோதனை நிலுவையில்.
- **iOS:** உள்ளூரில் தொகுக்கப்படவில்லை (Xcode இல்லை); கையொப்பமிடப்படாத சிமுலேட்டர் உருவாக்கம் CI இல் உள்ளது. கையொப்பமிடப்பட்ட IPA க்கு கையொப்ப இரகசியங்கள் தேவை.
- **டெஸ்க்டாப் உண்மையான பயன்பாடு:** மைக்ரோஃபோன் பிடிப்பு, உலகளாவிய குறுக்குவழி மற்றும் உரை செருகலுக்கு Arch/Wayland, Windows மற்றும் macOS இல் உடல் சோதனை தேவை. மேலடுக்கு சாளரம் மற்றும் பயன்பாடு வாரியான அமைப்புகள் இன்னும் உருவாக்கப்படவில்லை; அமைப்புகள் UI குறைந்தபட்சம் (மொழி + வரலாறு).
- **உண்மையான HTTPS மீது மாதிரி பதிவிறக்கம்** dev sandbox இலிருந்து பயன்படுத்தப்படவில்லை (egress proxy HTTP கிளையண்டை நிராகரிக்கிறது); அதே குறியீட்டுப் பாதை உள்ளூர்-சர்வர் மீண்டும் தொடர் சோதனைகள் மற்றும் விதைக்கப்பட்ட-கோப்பு நிறுவல்களால் உள்ளடக்கப்படுகிறது.
- **HF திருத்த பின்னிங்:** மேனிஃபெஸ்ட் செக்சம்களையும் `main` திருத்தத்தையும் பின் செய்கிறது; முதல் வெளியீட்டிற்கு முன் கமிட் SHA க்கு பின் செய்யவும்.
- பிராண்டிங் உருவாக்கப்பட்ட இடம்பிடிப்பு ஐகான்; இன்னும் திரைக்காட்சிகள் இல்லை.
- கடை வெளியீடு இல்லை (Play/App Store) — வடிவமைப்பால், வெளிப்படையான அங்கீகாரமும் சான்றுகளும் தேவை.

## உரிமக் கடமைகள்

- முழு தயாரிப்பு GPL-3.0-or-later (TinyASR குறியீடு + மாதிரிகள் அதைக் கோருகின்றன).
- Vendored TinyASR மூலம் தொகுப்பு புலங்களைத் தவிர மாற்றப்படாதது; `crates/tinyasr/VENDORED.md` பின் செய்யப்பட்ட கமிட்டைப் பதிவு செய்கிறது. Crates.io `tinyasr` 0.1.0 API v9, எனவே API v10 vendoring.
- NOTICE Silero VAD (MIT) மற்றும் YODAS v3 (CC BY 3.0) பண்புக்கூறைக் கொண்டுள்ளது. சார்பு உரிமங்கள் பாதுகாப்பு பணிஓட்டத்தில் சரிபார்க்கப்படுகின்றன; `cargo license` வெளியீடு ஒரு வெளியீட்டிற்கு மதிப்பாய்வு செய்யப்பட வேண்டும்.

_இது ஆரம்ப/இயந்திர மொழிபெயர்ப்பு; மேம்பாடுகள் வரவேற்கப்படுகின்றன._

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
