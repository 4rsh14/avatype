# ምርምር፦ ያሉ ፕሮጀክቶች እና TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ሁኔታ፦ የሕዝብ READMEዎች፣ ፈቃዶች፣ የመጋዘን አወቃቀር እና የሥራ ፍሰት ዝርዝሮች
በምንጭ ደረጃ ምርመራ። ምንም የሶስተኛ ወገን ኮድ አልተፈጸመም ወይም አልተገለበጠም።

## የማጣቀሻ ፕሮጀክቶች

| ፕሮጀክት | ስብስብ | መድረኮች | ASR | ፈቃድ | የሚያረጋግጠው / ገደቦች |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo፣ ሞባይል + ዴስክቶፕ + ኢንተርፕራይዝ + CLI | macOS/Windows/Linux፣ ሞባይል | አካባቢ Whisper (አማራጭ GPU) ወይም የደመና አቅራቢዎች፣ የAI ማጽዳት፣ የመዝገበ ቃላት ማመሳሰል | AGPL-3.0 | ሙሉ የምርት ገጽ አለ፣ ግን ወሰኑ (ኢንተርፕራይዝ፣ ማመሳሰል፣ ደመና) ከቀላል ከመስመር ውጭ መሣሪያ በጣም ከባድ ነው። |
| Handy | Tauri (Rust + React)፣ Nix ማሸግ | Windows/macOS/Linux ዴስክቶፕ | Whisper Small/Medium/Turbo/Large + Parakeet V3፣ Silero VAD | MIT | በጣም ቅርብ የዴስክቶፕ UX ማጣቀሻ፦ መያዝ/መቀየር አቋራጭ፣ ወደ ማንኛውም መስክ መለጠፍ፣ የCLI የርቀት መቆጣጠሪያ ባንዲራዎች (`--toggle-transcription`፣ `--cancel`) — የWayland ማለፊያ ስርዓተ ጥለት። ሞባይል የለም፣ ሞዴሎች በመቶዎች MB ናቸው። |
| OpenWhispr | Electron + React፣ Expo ሞባይል | macOS/Windows/Linux፣ ሞባይል | አካባቢ Whisper/Parakeet/CoreML + የደመና BYOK፣ ስብሰባዎች፣ diarization፣ ወኪሎች | MIT | በጣም ሰፊ የባህሪ ስብስብ እና የልቀት ማትሪክስ (dmg/exe/AppImage/deb/rpm)፣ ግን የElectron አሻራ እና የደመና/ወኪል ወሰን የቀላልነትን ግብ ይቃረናሉ። |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux ዴስክቶፕ | አካባቢ Whisper (148 MB–1.6 GB) ወይም የደመና BYOK፣ LLM እንደገና መጻፍ፣ ለእያንዳንዱ መተግበሪያ መገለጫዎች | MIT | ጥሩ ስርዓተ ጥለቶች፦ ሞዴል በአቋራጭ መጫን/ከስራ-አልባ በኋላ ማውረድ፣ Accessibility ሲከለከል የቅንጥብ ሰሌዳ አማራጭ፣ ታማኝ «ድምጼ ወዴት ይሄዳል» ሠንጠረዥ። ሞባይል የለም። |
| TinyASR (dkaraush) | ያለ ጥገኝነት የRust ቤተ-መጻሕፍት፣ C API፣ WASM | ሞባይል/ዴስክቶፕ/አሳሽ (የተጠየቀ) | INT4 Zipformer/Zapformer፣ 38 ጥቅሎች / 75 ቋንቋዎች፣ መፍሰስ + ሁለተኛ ዙር፣ ሥርዓተ ነጥብ፣ የጊዜ ማህተሞች፣ Silero VAD፣ tinylid LID፣ tinypar አንቀጾች | GPL-3.0-or-later (ኮድ **እና** ሞዴሎች) | ለይቶ አሳያዩ፦ ~30–38 MiB ለእያንዳንዱ ጥቅል፣ ~40–46 MB RAM። የፋርስኛ ጥቅል አለ፤ የተዋሃደ `en-fa` ጥቅልም አለ። |

## ከኦፊሴላዊ ምንጮች የተረጋገጡ የTinyASR እውነታዎች

- የRust crate `tinyasr` 0.1.0፣ እትም 2024፣ `crate-type = ["rlib", "staticlib"]`፣
  ባህሪያት `std` (ነባሪ) እና `c-api`፣ **ዜሮ ጥገኝነቶች**።
  ተወላጅ ግንባታ፦ `cargo build --release --features c-api` →
  `libtinyasr.a`፣ ራስጌዎች `include/tinyasr.h`፣ `include/tinylid.h`።
- የSIMD ከርነሎች፦ ARM i8mm/dotprod/NEON፣ x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX፣
  WASM SIMD128። CPU ብቻ።
- ሞዴሎች በHugging Face `TelegramMessenger/TinyASR` ላይ፦ `models/*.tzf.gz`
  (38 ጥቅሎች)፣ `tinylid.bin.gz` (~4 MiB፣ 78 ቋንቋዎች)፣ `tinypar.tpar.gz`
  (~700 KB)፣ `silero_vad.onnx.gz`። በ`checkpoints/float32/` ሥር ያሉ
  Float32 ቼክፖይንቶች በመጨረሻ ተጠቃሚዎች ፈጽሞ መውረድ የለባቸውም።
- ፋርስኛ፦ FLEURS WER/CER 5.5/1.9፣ Common Voice 17 11.7/3.1 (የላይኛው
  መለኪያ፣ ጥቅል 34.2 MiB)። እንግሊዝኛ፦ 7.8/3.4 FLEURS፣ 13.5/6.6 CV17።
  እነዚህ የላይኛው ቁጥሮች ናቸው፣ የእኛ መለኪያዎች አይደሉም።
- `en-fa` ጥቅል አለ፣ ስለዚህ ነባሪው የፋርስኛ+እንግሊዝኛ መጫን ከሁለት ጥቅሎች
  ይልቅ አንድ ~35 MiB ማውረድ ሊሆን ይችላል።
- ፈቃድ፦ ለቤተ-መጻሕፍቱ እና ለሞዴሎቹ GPL-3.0-or-later፤ የላይኛው ክፍል
  አከፋፋዮች የመተግበሪያ ምንጭ እንዲለቁ በግልጽ ይጠይቃል። Silero VAD MIT ነው፤
  የሥልጠና ውሂብ YODAS v3 CC BY 3.0 ነው (እውቅና ያስፈልጋል)።

## ይህ ፕሮጀክት በተለየ መንገድ የሚያደርገው

1. ከWhisper ይልቅ TinyASR-መጀመሪያ፦ አንድ ~35 MiB ጥቅል fa+enን ይሸፍናል፣
   በማጣቀሻዎቹ ውስጥ ከ148 MB–1.6 GB የWhisper ማውረዶች ጋር ሲነጻጸር።
2. ደመና የለም፣ መለያ የለም፣ የAPI ቁልፍ የለም፣ ቴሌሜትሪ የለም — በጭራሽ፣
   እንደ ሁኔታ አይደለም።
3. ፋርስኛ/እንግሊዝኛ ቀዳሚ፦ RTL በይነገጽ፣ የተቀላቀለ fa/en መናገር፣
   የfa መዝገበ ቃላት።
4. እውነተኛ Android IME (InputMethodService) እና ሕግን የሚያከብር iOS ንድፍ
   (የኪቦርድ ቅጥያዎች የማይክሮፎን መዳረሻ የላቸውም፤ ቀረጻ በተያዘው መተግበሪያ ውስጥ
   ይከናወናል፣ ጽሑፍ በቅጥያው በApp Group በኩል ይገባል)።
5. ለመላው ምርት GPL-3.0-or-later፣ ከTinyASR ግዴታዎች ጋር የሚዛመድ
   ይልቅ የሚፈቅድ ፈቃድ እንዳለ ከማስመሰል።

## በመገንባት የሚረጋገጡ ክፍት ጥያቄዎች (አልተገመተም)

- የ`tinyasr` 0.1.0 ትክክለኛ የRust API ገጽ (የሚፈስ ክፍለ ጊዜ ዓይነት፣
  የድምጽ ቅርጸት፦ የሚጠበቅ የናሙና መጠን/ሰርጦች፣ የክር ሞዴል፣ መሰረዝ)።
- crate በcrates.io ላይ ታትሞ እንደሆነ ወይም የተጠበቀ የgit ጥገኝነት መሆን
  እንዳለበት፤ በማንኛውም ሁኔታ በcommit ይጠብቁ።
- የሞዴል ፋይል መጫን፦ `.tzf.gz` የሚፈስ መጫን ከተከፈተ `.tzf` ጋር።
- በLinux ARM64፣ Windows ARM64፣ macOS Intel ላይ ባህሪ (የSIMD አማራጮች)።
- የiOS የኪቦርድ ቅጥያ የማህደረ ትውስታ ገደቦች ከ~46 MB የሞዴል RAM ጋር፦
  ሞዴሉ ምናልባት በቅጥያው ውስጥ መኖር አይችልም፤ በተያዘው መተግበሪያ ውስጥ መኖር አለበት።

## ስም

መጀመሪያው የሥራ ስም «VoxType» ቢያንስ ከሦስት የሕዝብ የድምጽ መጻፍ ፕሮጀክቶች
ጋር ይጋጫል (zkwi/VoxType፣ melody0709/VoxType፣ prskid1000/voxtype)።
ፕሮጀክቱ በ2026-12-28 ወደ **AvaType** (آواتایپ) ተቀይሯል።

_ይህ የመጀመሪያ/የማሽን ትርጉም ነው፤ ማሻሻያዎች እንኳን ደህና መጡ።_
