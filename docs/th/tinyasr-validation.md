# การตรวจสอบ TinyASR (2026-12-28, Linux x86_64 VM, 4 vCPU)

เอนจิน: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
เครต `tinyasr` 0.1.0, เวอร์ชัน API 10, ไม่มี dependency, edition 2024
สร้างด้วย rustc 1.101.0: `cargo build --release --features c-api` ใน 29.5 วินาที
`libtinyasr.a` 29 MB ใช้โดยตรงเป็น dependency แบบพาธ Rust ด้วย

## API ตามที่ตรวจสอบจากซอร์ส

- เสียง: โมโน f32 [-1,1] ที่ 16 kHz (`SAMPLE_RATE`)
- `Models::load_file(asr.tzf, silero_vad.onnx)` สตรีม .tzf จากดิสก์
  `Models::load(Files{asr, vad})` จากไบต์ โฮสต์ต้องแตก gzip `.tzf.gz`
- หนึ่งภาษาเท่านั้นต่อการรู้จำ (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`) เลือกด้วย tinylid
  (`lid::Model::detect(audio, &models.langs())`) เมื่อไม่ทราบภาษา
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()` `Transcription` เป็นตัววนซ้ำของชิ้น `Vec<Word>`
- `Word { text, start, end, join }` — รวมวรรคตอน การประทับเวลาเป็นวินาที
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (การโน้มเอียงพจนานุกรม)
  `set_para(tinypar)` สำหรับย่อหน้า `Options { beam, low_cpu, .. }`
- ชิ้นสตรีมมิง 320 ms สำหรับ en-fa `langs()` = ["en", "fa"]

## ที่วัดได้ (เสียงสังเคราะห์สะอาด: Piper fa_IR-ganji / en_US-lessac)

| | เปอร์เซีย 8.19 วินาที | อังกฤษ 6.80 วินาที |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| รอบไฟล์ 4 เธรด | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| รอบไฟล์ 1 เธรด | 362 ms, RTF 0.044 | — |
| สตรีมมิง (ส่งแบบระเบิด) | 3.18 วินาที, RTF 0.39, ผลบางส่วน 23 ครั้ง | 2.04 วินาที, RTF 0.30, ผลบางส่วน 20 ครั้ง |
| การโหลดโมเดล | 0.33–0.87 วินาที | |
| RSS หลังโหลด | ~50 MB | |
| RSS ระหว่าง/หลัง ASR+LID | 79–95 MB | |

การถอดเสียงถูกต้องทุกคำในทั้งสองตัวอย่าง รวมถึง ZWNJ ภาษาเปอร์เซีย
(می‌خواهم) วรรคตอน และการใช้ตัวพิมพ์ใหญ่ ข้อควรระวัง: เสียง TTS สังเคราะห์
ง่ายกว่าเสียงไมโครโฟนจริง ความแม่นยำกับบันทึก fa/en จริงและ
บนฮาร์ดแวร์ Android/เดสก์ท็อปจริงยังต้องวัด

RSS สูงกว่าคำอ้าง ~46 MB ของต้นทางเมื่อรวม VAD + LID + บัฟเฟอร์รันไทม์
งบประมาณสูงสุด ~100 MB บนเดสก์ท็อป และวัดอีกครั้งบน Android

## ไฟล์โมเดล (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| ไฟล์ | ไบต์ | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

การติดตั้ง fa+en เริ่มต้น ≈ ดาวน์โหลดรวม 36.6 MB ตรึงรีวิชัน HF และ
เช็กซัมเหล่านี้ใน `models/manifest.json` ตรวจสอบซ้ำทุกครั้งที่อัปเดตรายการ

_คำแปลนี้เป็นการแปลเบื้องต้น/ด้วยเครื่อง และยินดีรับการปรับปรุง_
