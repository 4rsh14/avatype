# સંશોધન: હાલના પ્રોજેક્ટ્સ અને TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

સ્થિતિ: જાહેર README, લાઇસન્સ, રિપોઝિટરી માળખું અને વર્કફ્લો યાદીઓની
સોર્સ-સ્તરની તપાસ. કોઈ ત્રીજા પક્ષનો કોડ ચલાવાયો કે નકલ કરાયો નથી.

## સંદર્ભ પ્રોજેક્ટ્સ

| પ્રોજેક્ટ | સ્ટેક | પ્લેટફોર્મ | ASR | લાઇસન્સ | તે શું સાબિત કરે છે / મર્યાદાઓ |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript મોનોરેપો, મોબાઇલ + ડેસ્કટોપ + એન્ટરપ્રાઇઝ + CLI | macOS/Windows/Linux, મોબાઇલ | સ્થાનિક Whisper (વૈકલ્પિક GPU) અથવા ક્લાઉડ પ્રદાતાઓ, AI સફાઈ, શબ્દાવલિ સિંક | AGPL-3.0 | સંપૂર્ણ પ્રોડક્ટ સપાટી અસ્તિત્વમાં છે, પણ અવકાશ (એન્ટરપ્રાઇઝ, સિંક, ક્લાઉડ) હળવા ઑફલાઇન ટૂલ કરતાં ઘણો ભારે છે. |
| Handy | Tauri (Rust + React), Nix પેકેજિંગ | Windows/macOS/Linux ડેસ્કટોપ | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | સૌથી નજીકનો ડેસ્કટોપ UX સંદર્ભ: હોલ્ડ/ટૉગલ હોટકી, કોઈપણ ફીલ્ડમાં પેસ્ટ, CLI રિમોટ-કંટ્રોલ ફ્લેગ (`--toggle-transcription`, `--cancel`) — Wayland વર્કઅરાઉન્ડ પેટર્ન. મોબાઇલ નહીં, મૉડેલો સેંકડો MB ના. |
| OpenWhispr | Electron + React, Expo મોબાઇલ | macOS/Windows/Linux, મોબાઇલ | સ્થાનિક Whisper/Parakeet/CoreML + ક્લાઉડ BYOK, મીટિંગ, ડાયરાઇઝેશન, એજન્ટ | MIT | સૌથી વિશાળ ફીચર સેટ અને રિલીઝ મેટ્રિક્સ (dmg/exe/AppImage/deb/rpm), પણ Electron નો ફૂટપ્રિન્ટ અને ક્લાઉડ/એજન્ટ અવકાશ હળવા લક્ષ્યની વિરુદ્ધ છે. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux ડેસ્કટોપ | સ્થાનિક Whisper (148 MB–1.6 GB) અથવા ક્લાઉડ BYOK, LLM ફરી લખાણ, પ્રતિ-એપ પ્રોફાઇલ | MIT | સારા પેટર્ન: હોટકી પર મૉડેલ લોડ/નિષ્ક્રિયતા પછી અનલોડ, Accessibility નકારાય ત્યારે ક્લિપબોર્ડ ફૉલબેક, પ્રામાણિક "મારો અવાજ ક્યાં જાય છે" કોષ્ટક. મોબાઇલ નહીં. |
| TinyASR (dkaraush) | શૂન્ય-આધાર Rust લાઇબ્રેરી, C API, WASM | મોબાઇલ/ડેસ્કટોપ/બ્રાઉઝર (દાવો કરેલ) | INT4 Zipformer/Zapformer, 38 પેક / 75 ભાષાઓ, સ્ટ્રીમિંગ + બીજો પાસ, વિરામચિહ્નો, ટાઇમસ્ટેમ્પ, Silero VAD, tinylid LID, tinypar ફકરા | GPL-3.0-or-later (કોડ **અને** મૉડેલો) | ભેદ પાડનાર: પ્રતિ પેક ~30–38 MiB, ~40–46 MB RAM. ફારસી પેક છે; `en-fa` સંયુક્ત પેક પણ છે. |

## સત્તાવાર સ્રોતોમાંથી ચકાસાયેલ TinyASR તથ્યો

- Rust ક્રેટ `tinyasr` 0.1.0, એડિશન 2024, `crate-type = ["rlib", "staticlib"]`,
  ફીચર્સ `std` (ડિફૉલ્ટ) અને `c-api`, **શૂન્ય આધાર**.
  નેટિવ બિલ્ડ: `cargo build --release --features c-api` →
  `libtinyasr.a`, હેડર્સ `include/tinyasr.h`, `include/tinylid.h`.
- SIMD કર્નલ: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. ફક્ત CPU.
- Hugging Face `TelegramMessenger/TinyASR` પર મૉડેલો: `models/*.tzf.gz`
  (38 પેક), `tinylid.bin.gz` (~4 MiB, 78 ભાષાઓ), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` હેઠળના
  Float32 ચેકપોઇન્ટ અંતિમ વપરાશકર્તાઓએ ક્યારેય ડાઉનલોડ કરવા જોઈએ નહીં.
- ફારસી: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (અપસ્ટ્રીમ
  બેન્ચમાર્ક, પેક 34.2 MiB). અંગ્રેજી: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  આ અપસ્ટ્રીમ આંકડા છે, અમારા માપ નહીં.
- `en-fa` પેક છે, તેથી ડિફૉલ્ટ ફારસી+અંગ્રેજી ઇન્સ્ટોલ બે પેકને બદલે એક
  ~35 MiB ડાઉનલોડ હોઈ શકે છે.
- લાઇસન્સ: લાઇબ્રેરી અને મૉડેલો માટે GPL-3.0-or-later; અપસ્ટ્રીમ સ્પષ્ટપણે
  વિતરકોને એપ સોર્સ પ્રકાશિત કરવા કહે છે. Silero VAD એ MIT છે; તાલીમ ડેટા
  YODAS v3 એ CC BY 3.0 છે (શ્રેય જરૂરી).

## આ પ્રોજેક્ટ શું જુદું કરે છે

1. Whisper ને બદલે TinyASR-પ્રથમ: એક ~35 MiB પેક fa+en આવરી લે છે,
   સંદર્ભોમાં 148 MB–1.6 GB Whisper ડાઉનલોડની સામે.
2. કોઈ ક્લાઉડ નહીં, એકાઉન્ટ નહીં, API key નહીં, ટેલિમેટ્રી નહીં — બિલકુલ
   નહીં, મોડ તરીકે નહીં.
3. ફારસી/અંગ્રેજી પ્રથમ-શ્રેણી: RTL UI, મિશ્ર fa/en ડિક્ટેશન, fa શબ્દકોશ.
4. ખરું Android IME (InputMethodService) અને નિયમ-અનુરૂપ iOS ડિઝાઇન
   (કીબોર્ડ એક્સટેન્શનને માઇક્રોફોન ઍક્સેસ નથી; રેકોર્ડિંગ ધરાવતી એપમાં
   થાય છે, ટેક્સ્ટ App Group દ્વારા એક્સટેન્શન દાખલ કરે છે).
5. આખા પ્રોડક્ટ માટે GPL-3.0-or-later, પરવાનગીવાળા લાઇસન્સનો ઢોંગ કર્યા
   વિના TinyASR જવાબદારીઓ સાથે મેળ ખાતું.

## બિલ્ડ કરીને ચકાસવાના ખુલ્લા પ્રશ્નો (ધારી લીધા નથી)

- `tinyasr` 0.1.0 ની ચોક્કસ Rust API સપાટી (સ્ટ્રીમિંગ સેશન પ્રકાર, ઑડિયો
  ફોર્મેટ: અપેક્ષિત સેમ્પલ રેટ/ચેનલ, થ્રેડિંગ મોડેલ, રદ્દીકરણ).
- ક્રેટ crates.io પર પ્રકાશિત છે કે પિન કરેલ git આધાર હોવો જોઈએ; બંને
  રીતે કમિટથી પિન કરો.
- મૉડેલ ફાઇલ લોડિંગ: `.tzf.gz` સ્ટ્રીમિંગ લોડ વિરુદ્ધ ડિકમ્પ્રેસ કરેલ `.tzf`.
- Linux ARM64, Windows ARM64, macOS Intel પર વર્તન (SIMD ફૉલબેક).
- iOS કીબોર્ડ એક્સટેન્શન મેમરી મર્યાદા વિરુદ્ધ ~46 MB મૉડેલ RAM: મૉડેલ
  કદાચ એક્સટેન્શનમાં રહી શકે નહીં; તે ધરાવતી એપમાં રહેવું જોઈએ.

## નામ

મૂળ કાર્યનામ "VoxType" ઓછામાં ઓછા ત્રણ જાહેર વૉઇસ-ટાઇપિંગ પ્રોજેક્ટ્સ સાથે
ટકરાય છે (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
પ્રોજેક્ટનું નામ 2026-12-28 ના રોજ **AvaType** (آواتایپ) રખાયું.

_આ અનુવાદ પ્રારંભિક/મશીન-અનુવાદિત છે; તેને સુધારવા માટેના યોગદાનનું સ્વાગત છે._
