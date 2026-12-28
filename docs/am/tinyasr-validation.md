# TinyASR ማረጋገጫ (2026-12-28፣ Linux x86_64 VM፣ 4 vCPU)

ሞተር፦ dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`፣
crate `tinyasr` 0.1.0፣ የAPI ስሪት 10፣ ዜሮ ጥገኝነቶች፣ እትም 2024።
በrustc 1.101.0 ተገንብቷል፦ `cargo build --release --features c-api` በ29.5 s፣
`libtinyasr.a` 29 MB። በቀጥታ እንደ Rust መንገድ ጥገኝነትም ጥቅም ላይ ውሏል።

## ከምንጭ የተረጋገጠ API

- ድምጽ፦ mono f32 [-1,1] በ16 kHz (`SAMPLE_RATE`)።
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzfን ከዲስክ ያፈሳል፤
  `Models::load(Files{asr, vad})` ከባይቶች። አስተናጋጁ `.tzf.gz`ን መክፈት (gunzip) አለበት።
- ለእያንዳንዱ ማወቂያ በትክክል አንድ ቋንቋ (`Session::new(&models, "fa", opts)`፣
  `Transcription::new(&models, lang, beam)`)፤ በማይታወቅበት ጊዜ በtinylid
  ይምረጡ (`lid::Model::detect(audio, &models.langs())`)።
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou)፣
  `finish()`። `Transcription` የ`Vec<Word>` ቁራጮች ኢተሬተር ነው።
- `Word { text, start, end, join }` — ሥርዓተ ነጥብ ተካቷል፣ የጊዜ ማህተሞች በs።
- `set_threads(n)`፣ `set_context_phrases(&[&str], score)` (የመዝገበ ቃላት
  ዝንባሌ)፣ ለአንቀጾች `set_para(tinypar)`፣ `Options { beam, low_cpu, .. }`።
- ለen-fa የሚፈስ ቁራጭ 320 ms። `langs()` = ["en", "fa"]።

## የተለካ (ሰው ሠራሽ ንጹሕ ንግግር፦ Piper fa_IR-ganji / en_US-lessac)

| | ፋርስኛ 8.19 s | እንግሊዝኛ 6.80 s |
|---|---|---|
| LID | fa፣ p=0.955፣ 114 ms | en፣ p=0.952፣ 105 ms |
| የፋይል ዙር፣ 4 ክሮች | 318 ms፣ RTF 0.039 | 383 ms፣ RTF 0.056 |
| የፋይል ዙር፣ 1 ክር | 362 ms፣ RTF 0.044 | — |
| መፍሰስ (የፍንዳታ ግፊት) | 3.18 s፣ RTF 0.39፣ 23 ከፊሎች | 2.04 s፣ RTF 0.30፣ 20 ከፊሎች |
| ሞዴል መጫን | 0.33–0.87 s | |
| ከመጫን በኋላ RSS | ~50 MB | |
| በASR+LID ወቅት/በኋላ RSS | 79–95 MB | |

ግልባጩ በሁለቱም ናሙናዎች ላይ ቃል-ፍጹም ነበር፣ የፋርስኛ ZWNJን
(می‌خواهم)፣ ሥርዓተ ነጥብን እና ትልቅ ፊደልን ጨምሮ። ማስጠንቅቂያ፦ ሰው ሠራሽ
TTS ንግግር ከእውነተኛ የማይክሮፎን ንግግር ቀላል ነው፤ በእውነተኛ የfa/en ቀረጻዎች
እና በአካላዊ Android/ዴስክቶፕ ሃርድዌር ላይ ትክክለኛነት ገና ሊለካ ነው።

VAD + LID + የሩጫ ጊዜ ቋቶች ሲካተቱ RSS ከላይኛው ~46 MB የይገባኛል ጥያቄ
ይበልጣል፤ በዴስክቶፕ ላይ ~100 MB ከፍተኛ በጀት ያድርጉ፣ በAndroid ላይ እንደገና ይለኩ።

## የሞዴል ፋይሎች (Hugging Face TelegramMessenger/TinyASR፣ main፣ 2026-12-28)

| ፋይል | ባይቶች | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

ነባሪ የfa+en መጫን ≈ በአጠቃላይ 36.6 MB ማውረድ። የHF ክለሳውን እና እነዚህን
ቼክሰሞች በ`models/manifest.json` ውስጥ ይጠብቁ፤ በእያንዳንዱ የማኒፌስት
ዝላይ እንደገና ያረጋግጡ።

_ይህ የመጀመሪያ/የማሽን ትርጉም ነው፤ ማሻሻያዎች እንኳን ደህና መጡ።_
