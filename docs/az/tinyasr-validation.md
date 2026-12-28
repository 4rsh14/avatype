# TinyASR yoxlanılması (2026-12-28, Linux x86_64 VM, 4 vCPU)

Mühərrik: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, API versiyası 10, sıfır asılılıq, edition 2024.
rustc 1.101.0 ilə yığılıb: `cargo build --release --features c-api` 29.5 s-də,
`libtinyasr.a` 29 MB. Həmçinin birbaşa Rust path asılılığı kimi istifadə olunub.

## Mənbədən yoxlanılmış API

- Səs: 16 kHz-də (`SAMPLE_RATE`) mono f32 [-1,1].
- `Models::load_file(asr.tzf, silero_vad.onnx)` .tzf faylını diskdən axınla
  yükləyir; `Models::load(Files{asr, vad})` baytlardan. Host `.tzf.gz`
  faylını gunzip etməlidir.
- Hər tanıma üçün dəqiq bir dil (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); bilinmədikdə tinylid ilə
  seçin (`lid::Model::detect(audio, &models.langs())`).
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` `Vec<Word>` hissələrinin iteratorudur.
- `Word { text, start, end, join }` — durğu işarələri daxildir, vaxt
  nişanları saniyə ilədir.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (lüğət meyli),
  abzaslar üçün `set_para(tinypar)`, `Options { beam, low_cpu, .. }`.
- en-fa üçün axın hissəsi 320 ms. `langs()` = ["en", "fa"].

## Ölçülüb (sintetik təmiz nitq: Piper fa_IR-ganji / en_US-lessac)

| | Fars dili 8.19 s | İngilis dili 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Fayl keçidi, 4 axın | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Fayl keçidi, 1 axın | 362 ms, RTF 0.044 | — |
| Axın (partlayışla göndərmə) | 3.18 s, RTF 0.39, 23 qismən | 2.04 s, RTF 0.30, 20 qismən |
| Modelin yüklənməsi | 0.33–0.87 s | |
| Yükləmədən sonra RSS | ~50 MB | |
| ASR+LID zamanı/sonra RSS | 79–95 MB | |

Transkripsiya hər iki nümunədə sözbəsöz dəqiq idi, o cümlədən fars ZWNJ
(می‌خواهم), durğu işarələri və böyük hərflər. Qeyd: sintetik TTS nitqi
real mikrofon nitqindən daha asandır; real fa/en yazılarında və fiziki
Android/masaüstü avadanlığında dəqiqlik hələ ölçülməlidir.

VAD + LID + iş vaxtı buferləri daxil edildikdən sonra RSS yuxarı axının
~46 MB iddiasından daha yüksəkdir; masaüstündə ~100 MB pik büdcə ayırın,
Android-də yenidən ölçün.

## Model faylları (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Fayl | Bayt | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Standart fa+en quraşdırması ≈ cəmi 36.6 MB yükləmə. HF reviziyasını və bu
yoxlama cəmlərini `models/manifest.json` faylında sabitləşdirin; hər
manifest yeniləməsində yenidən yoxlayın.

_Bu ilkin/maşın tərcüməsidir; təkmilləşdirmələr xoş qarşılanır._
