# Xác thực TinyASR (2026-12-28, máy ảo Linux x86_64, 4 vCPU)

Công cụ: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`,
crate `tinyasr` 0.1.0, phiên bản API 10, không có phụ thuộc, edition 2024.
Được build bằng rustc 1.101.0: `cargo build --release --features c-api`
trong 29.5 s, `libtinyasr.a` 29 MB. Cũng được dùng trực tiếp như một
phụ thuộc đường dẫn (path dependency) của Rust.

## API như đã xác minh từ mã nguồn

- Âm thanh: mono f32 [-1,1] ở 16 kHz (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` tải streaming tệp .tzf
  từ đĩa; `Models::load(Files{asr, vad})` từ các byte. Máy chủ (host)
  phải giải nén gunzip `.tzf.gz`.
- Mỗi lần nhận dạng chỉ có đúng một ngôn ngữ
  (`Session::new(&models, "fa", opts)`,
  `Transcription::new(&models, lang, beam)`); hãy chọn bằng tinylid
  (`lid::Model::detect(audio, &models.langs())`) khi chưa biết.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou),
  `finish()`. `Transcription` là một iterator của các mảnh `Vec<Word>`.
- `Word { text, start, end, join }` — bao gồm dấu câu, dấu thời gian
  tính bằng s.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (thiên lệch
  từ điển), `set_para(tinypar)` cho các đoạn văn,
  `Options { beam, low_cpu, .. }`.
- Đoạn (chunk) streaming 320 ms cho en-fa. `langs()` = ["en", "fa"].

## Đã đo (giọng nói tổng hợp sạch: Piper fa_IR-ganji / en_US-lessac)

| | Tiếng Ba Tư 8.19 s | Tiếng Anh 6.80 s |
|---|---|---|
| LID | fa, p=0.955, 114 ms | en, p=0.952, 105 ms |
| Lượt tệp, 4 luồng | 318 ms, RTF 0.039 | 383 ms, RTF 0.056 |
| Lượt tệp, 1 luồng | 362 ms, RTF 0.044 | — |
| Streaming (đẩy theo đợt) | 3.18 s, RTF 0.39, 23 kết quả từng phần | 2.04 s, RTF 0.30, 20 kết quả từng phần |
| Tải mô hình | 0.33–0.87 s | |
| RSS sau khi tải | ~50 MB | |
| RSS trong/sau ASR+LID | 79–95 MB | |

Bản chuyển ghi đúng từng từ trên cả hai mẫu, bao gồm ZWNJ của tiếng Ba
Tư (می‌خواهم), dấu câu và viết hoa. Lưu ý: giọng TTS tổng hợp dễ hơn
giọng micro thật; độ chính xác trên các bản ghi fa/en thật và trên
phần cứng Android/desktop thật vẫn còn phải đo.

RSS cao hơn tuyên bố ~46 MB của phía thượng nguồn một khi VAD + LID +
các bộ đệm runtime được tính vào; hãy dự trù ~100 MB đỉnh trên
desktop, và đo lại trên Android.

## Các tệp mô hình (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Tệp | Byte | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Bản cài đặt fa+en mặc định ≈ tổng cộng 36.6 MB tải xuống. Hãy ghim
revision HF và các checksum này trong `models/manifest.json`; xác minh
lại mỗi lần nâng phiên bản manifest.

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._
