# ઇજનેરી અહેવાલ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0 ની પ્રામાણિક સ્થિતિ (હજુ પ્રકાશિત થયું નથી). પુરાવા લેબલ:
કમ્પાઇલ કરેલ / યુનિટ / ઇન્ટિગ્રેશન / એમ્યુલેટર / ભૌતિક.

## અમલમાં મૂકેલ

- Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text અને TinyASR નું
  **સંશોધન** લાઇસન્સ સાથે (`docs/en/research.md`). નામ VoxType થી
  (≥3 પ્રોજેક્ટ્સ સાથે ટકરાયું) AvaType બદલાયું.
- **Rust કોર** (`avatype-core`): પિન કરેલ મૉડેલ મેનિફેસ્ટ, રિઝ્યુમેબલ
  SHA-256-ચકાસાયેલ એટોમિક મૉડેલ ડાઉનલોડ (+ મેન્યુઅલ ઑફલાઇન ઇન્સ્ટોલ,
  પ્રોક્સી/NO_PROXY સંભાળ), ઑડિયો પાઇપલાઇન સહાયકો, fa/en ટેક્સ્ટ
  સામાન્યીકરણ, ઓળખ પક્ષપાત સાથે કસ્ટમ શબ્દકોશ, સ્થાનિક
  સેટિંગ્સ/ઇતિહાસ, `AsrEngine` ટ્રેઇટ + સ્ટ્રીમિંગ સેશન અને ભાષા ઓળખ
  સાથે TinyASR અમલ.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB બાઇનરી.
- **ડેસ્કટોપ** (Tauri 2 + React/TS, fa RTL + en): માઇક કેપ્ચર (cpal),
  લાઇવ આંશિક સાથે સ્ટ્રીમિંગ ડિક્ટેશન, ઑટો ભાષા ઓળખ, ક્લિપબોર્ડ
  ફૉલબેક સાથે દાખલ, ટ્રે, Alt+Space ગ્લોબલ શૉર્ટકટ, Wayland માટે
  `--toggle`/`--cancel` એકલ-ઇન્સ્ટન્સ રિમોટ, ઇતિહાસ.
- **Android** (Kotlin): મૉડેલ ડાઉનલોડ અને ડિક્ટેશન સાથે એપ, કોઈપણ
  ફીલ્ડમાં ટેક્સ્ટ કમિટ કરતું ખરું IME વૉઇસ કીબોર્ડ, JNI FFI દ્વારા.
- **iOS** (SwiftUI + UIKit એક્સટેન્શન): ધરાવતી એપ રેકોર્ડ અને ટ્રાન્સક્રાઇબ
  કરે છે; કીબોર્ડ એક્સટેન્શન App Group દ્વારા દાખલ કરે છે (એક્સટેન્શનને
  માઇક્રોફોન ઍક્સેસ નથી — દસ્તાવેજી, બાયપાસ નહીં).
- **FFI** (`avatype-ffi`): કોર ઉપર C ABI + JNI બાઇન્ડિંગ.
- **CI/CD:** CI (Linux/Windows/macOS પર fmt/clippy/ટેસ્ટ, ફ્રન્ટએન્ડ
  બિલ્ડ, મેનિફેસ્ટ ચકાસણી), ડેસ્કટોપ બંડલ (AppImage/DEB/RPM,
  MSI/NSIS, DMG), મોબાઇલ (cargo-ndk દ્વારા APK/AAB, iOS સિમ્યુલેટર),
  SHA256SUMS સાથે ટેગ કરેલી રિલીઝ, કોડ-ગુણવત્તા અને સુરક્ષા વર્કફ્લો,
  dependabot, issue/PR ટેમ્પલેટ.
- **ડૉક્સ:** દ્વિભાષી README, સંશોધન, આર્કિટેક્ચર, ચકાસણી, પ્લેટફોર્મ,
  ગોપનીયતા, મુશ્કેલી નિવારણ; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## ખરેખર ટેસ્ટ કરેલ

| ટેસ્ટ | પુરાવો |
|---|---|
| TinyASR fa/en ટ્રાન્સક્રિપ્શન, LID, સ્ટ્રીમિંગ, ટાઇમસ્ટેમ્પ | ઇન્ટિગ્રેશન, Linux x86_64, સિન્થેટિક Piper વાણી, શબ્દશઃ સંપૂર્ણ |
| ખરા ડાઉનલોડ સામે મૉડેલ મેનિફેસ્ટ ચેકસમ | ઇન્ટિગ્રેશન |
| ડાઉનલોડ રિઝ્યુમ (Range), ટૂંકા-વાંચન ફરી પ્રયાસ, ચેકસમ અસ્વીકાર, એટોમિક ઇન્સ્ટોલ | યુનિટ (સ્થાનિક HTTP સર્વર) |
| ઑડિયો મોનો/રિસેમ્પલ/રિંગ બફર/મૌન, ટેક્સ્ટ શબ્દકોશ/અંતર/RTL, સ્ટોરેજ રાઉન્ડટ્રિપ | યુનિટ (8 કોર ટેસ્ટ) |
| TinyASR અપસ્ટ્રીમ ટેસ્ટ સ્યૂટ | યુનિટ (32 ટેસ્ટ) |
| CLI એન્ડ-ટુ-એન્ડ: ઇન્સ્ટોલ → doctor → fa/en auto ટ્રાન્સક્રાઇબ | ઇન્ટિગ્રેશન, Linux |
| ડેસ્કટોપ ફ્રન્ટએન્ડ બિલ્ડ (tsc + vite) | કમ્પાઇલ કરેલ |
| ડેસ્કટોપ Rust શેલ `cargo check` + રિલીઝ બાઇનરી (21 MB) | કમ્પાઇલ કરેલ, Linux |
| JNI ફીચર સાથે FFI ક્રેટ | કમ્પાઇલ કરેલ, Linux |
| વર્કફ્લો YAML માન્યતા | પાર્સ કરેલ |

## માપેલ પ્રદર્શન (આ મશીન: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: ફાઇલ પાસ 318 ms (RTF 0.039); CLI એન્ડ-ટુ-એન્ડ 0.78–1.17 s
  વૉલ પ્રોસેસ શરૂ + મૉડેલ લોડ સહિત; મહત્તમ RSS 96 MB.
- en 6.80 s: ફાઇલ પાસ 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- પ્રતિ ક્લિપ 20–23 આંશિક સાથે સ્ટ્રીમિંગ બર્સ્ટ RTF 0.30–0.39.
- LID ~105–114 ms, બંને ભાષામાં p ≈ 0.95.
- મૉડેલ પેક ડાઉનલોડ 36.6 MB; ઇન્સ્ટોલ કરેલ 41 MB; લોડ 0.3–0.9 s.
- `benchmarks/run.sh` થી ફરી કરો.

ચેતવણી: સિન્થેટિક સ્વચ્છ TTS વાણી. ખરા-માઇક્રોફોન ચોકસાઈ, ઘોંઘાટવાળું
વાતાવરણ, લાંબા રેકોર્ડિંગ અને ફોન ગરમી અમાપેલ છે.

## હજુ ચકાસાયું નથી / અધૂરું

- **GitHub પુશ:** રિપોઝિટરી `4rsh14/avatype` છે પણ Muse GitHub
  કનેક્ટર પાસે હાલમાં ફક્ત-વાંચન ઍક્સેસ છે (લખાણ પર 403); હજુ કંઈ
  પુશ થયું નથી, તેથી CI ક્યારેય ચાલ્યું નથી. પ્રથમ પુશ Windows/macOS/Android/iOS
  માટે ખરું કમ્પાઇલ ગેટ હશે.
- **Android:** સ્થાનિક રીતે કમ્પાઇલ થયું નથી (ડેવ વાતાવરણમાં SDK/NDK નથી);
  Kotlin + Gradle + JNI દસ્તાવેજી API સામે લખાયા છે. એમ્યુલેટર અને ભૌતિક
  (Galaxy A52s) ટેસ્ટ બાકી.
- **iOS:** સ્થાનિક રીતે કમ્પાઇલ થયું નથી (Xcode નથી); સહી વિનાનું
  સિમ્યુલેટર બિલ્ડ CI માં છે. સહી કરેલ IPA માટે સહી સિક્રેટ જોઈએ.
- **ડેસ્કટોપ ખરો ઉપયોગ:** માઇક્રોફોન કેપ્ચર, ગ્લોબલ શૉર્ટકટ અને ટેક્સ્ટ
  દાખલને Arch/Wayland, Windows અને macOS પર ભૌતિક ટેસ્ટ જોઈએ.
  ઓવરલે વિન્ડો અને પ્રતિ-એપ સેટિંગ્સ હજુ બન્યા નથી; સેટિંગ્સ UI
  ન્યૂનતમ છે (ભાષા + ઇતિહાસ).
- **ખરા HTTPS દ્વારા મૉડેલ ડાઉનલોડ** ડેવ સેન્ડબોક્સમાંથી ચલાવાયું નથી
  (એગ્રેસ પ્રોક્સી HTTP ક્લાયન્ટ નકારે છે); એ જ કોડ પાથ સ્થાનિક-સર્વર
  રિઝ્યુમ ટેસ્ટ અને સીડ કરેલ ફાઇલ ઇન્સ્ટોલથી આવરાયેલ છે.
- **HF રિવિઝન પિનિંગ:** મેનિફેસ્ટ ચેકસમ અને `main` રિવિઝન પિન કરે છે;
  પ્રથમ રિલીઝ પહેલા કમિટ SHA પર પિન કરો.
- બ્રાન્ડિંગ બનાવેલ પ્લેસહોલ્ડર આઇકન છે; હજુ સ્ક્રીનશોટ નથી.
- સ્ટોર પ્રકાશન નથી (Play/App Store) — ડિઝાઇનથી, સ્પષ્ટ મંજૂરી અને
  ઓળખપત્રો જોઈએ.

## લાઇસન્સિંગ જવાબદારીઓ

- આખું પ્રોડક્ટ GPL-3.0-or-later (TinyASR કોડ + મૉડેલો તે માંગે છે).
- વેન્ડર કરેલ TinyASR સોર્સ પેકેજિંગ ફીલ્ડ સિવાય બદલાયેલ નથી;
  `crates/tinyasr/VENDORED.md` પિન કરેલ કમિટ નોંધે છે. Crates.io
  `tinyasr` 0.1.0 એ API v9 છે, તેથી API v10 વેન્ડર કરવું.
- NOTICE માં Silero VAD (MIT) અને YODAS v3 (CC BY 3.0) શ્રેય છે.
  આધાર લાઇસન્સ સુરક્ષા વર્કફ્લોમાં તપાસાય છે; પ્રતિ રિલીઝ
  `cargo license` આઉટપુટ સમીક્ષા કરવું જોઈએ.

_આ અનુવાદ પ્રારંભિક/મશીન-અનુવાદિત છે; તેને સુધારવા માટેના યોગદાનનું સ્વાગત છે._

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
