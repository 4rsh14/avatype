# TinyASR баталгаажуулалт (2026-12-28, Linux x86_64 VM, 4 vCPU)

Хөдөлгүүр: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API хувилбар 10, тэг хамаарал, edition 2024.
rustc 1.101.0-аар бүтээсэн: `cargo build --release --features c-api`
29.5 s-д, `libtinyasr.a` 29 MB. Мөн Rust замын хамаарал болгон шууд
ашигласан.

## Эх сурвалжаас баталгаажсан API

- Аудио: 16 kHz-д моно f32 [-1,1] (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` нь .tzf-ийг дискнээс
  урсгадаг; `Models::load(Files{asr, vad})` байтуудаас. Хост нь
  `.tzf.gz`-ийг gunzip хийх ёстой.
- Танин мэдэх бүрд яг нэг хэл (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); үл мэдэгдэх үед
  tinylid-ээр сонгох (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` нь `Vec<Word>` хэсгүүдийн давтагч.
- `Word { text, start, end, join }` — цэг таслал орсон, хугацааны
  тэмдэглэгээ s-д.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (толь бичгийн
  хазайлт), догол мөрүүдэд `set_para(tinypar)`,
  `Options { beam, low_cpu, .. }`.
- en-fa-д урсгал хэсэг 320 ms. `langs()` = ["en", "fa"].

## Хэмжсэн (синтетик цэвэр яриа: Piper fa_IR-ganji / en_US-lessac)

| | Перс 8.19 s | Англи 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Файлын дамжуулалт, 4 утас | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Файлын дамжуулалт, 1 утас | 362 ms, RTF 0.044 | — |
| Урсгал (тэсрэлтээр түлхэх) | 3.18 s, RTF 0.39, 23 хэсэгчилсэн | 2.04 s, RTF 0.30, 20 хэсэгчилсэн |
| Загвар ачаалах | 0.33–0.87 s | |
| Ачаалсны дараах RSS | ~50 MB | |
| ASR+LID үеийн/дараах RSS | 79–95 MB | |

Хувиргалт нь хоёр дээжинд хоёуланд нь үг бүрээрээ төгс байсан, перс
ZWNJ (می‌خواهم), цэг таслал болон том үсгийг оролцуулаад. Анхааруулга:
синтетик TTS яриа нь бодит микрофоны ярианаас хялбар; бодит fa/en
бичлэгүүд болон биечилсэн Android/ширээний техник хангамж дээрх
нарийвчлалыг хараахан хэмжих шаардлагатай.

VAD + LID + ажиллах үеийн буферуудыг оруулсны дараа RSS нь дээд
урсгалын ~46 MB мэдэгдлээс өндөр; ширээний компьютер дээр ~100 MB
оргилыг төсөвлөх, Android дээр дахин хэмжих.

## Загварын файлууд (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Файл | Байтууд | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Анхдагч fa+en суулгалт ≈ нийт 36.6 MB татан авалт. HF засвар болон
эдгээр шалгах нийлбэрүүдийг `models/manifest.json`-д бэхлэх; манифест
шинэчлэх бүрд дахин шалгах.

_Энэ орчуулга нь анхан шатны/машин орчуулга бөгөөд түүнийг сайжруулахад оруулах хувь нэмрийг талархан хүлээж авна._
