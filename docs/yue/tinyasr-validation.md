# TinyASR 驗證（2026-12-28，Linux x86_64 虛擬機，4 vCPU）

引擎：dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`，
crate `tinyasr` 0.1.0，API 版本 10，零依賴，edition 2024。
用 rustc 1.101.0 建置：`cargo build --release --features c-api` 用咗 29.5 秒，
`libtinyasr.a` 29 MB。亦直接用作 Rust 路徑依賴。

## 由原始碼核實嘅 API

- 音訊：16 kHz 單聲道 f32 [-1,1]（`SAMPLE_RATE`）。
- `Models::load_file(asr.tzf, silero_vad.onnx)` 由磁碟串流讀取 .tzf；
  `Models::load(Files{asr, vad})` 由位元組載入。宿主必須 gunzip `.tzf.gz`。
- 每次辨識啱啱一種語言（`Session::new(&models, "fa", opts)`、
  `Transcription::new(&models, lang, beam)`）；唔知嗰陣用 tinylid
  （`lid::Model::detect(audio, &models.langs())`）嚟揀。
- `Session::push(&[f32]) -> Vec<Event>`（Commit/Replace/Partial/Eou），
  `finish()`。`Transcription` 係 `Vec<Word>` 片段嘅迭代器。
- `Word { text, start, end, join }`——包含標點，時間戳單位係秒。
- `set_threads(n)`、`set_context_phrases(&[&str], score)`（詞典偏置）、
  `set_para(tinypar)` 用嚟分段，`Options { beam, low_cpu, .. }`。
- en-fa 嘅串流區塊係 320 毫秒。`langs()` = ["en", "fa"]。

## 實測（合成嘅乾淨語音：Piper fa_IR-ganji / en_US-lessac）

| | 波斯文 8.19 秒 | 英文 6.80 秒 |
|---|---|---|
| LID | fa，p=0.955，114 毫秒 | en，p=0.952，105 毫秒 |
| 檔案一遍，4 執行緒 | 318 毫秒，RTF 0.039 | 383 毫秒，RTF 0.056 |
| 檔案一遍，1 執行緒 | 362 毫秒，RTF 0.044 | — |
| 串流（爆發推送） | 3.18 秒，RTF 0.39，23 個部分結果 | 2.04 秒，RTF 0.30，20 個部分結果 |
| 模型載入 | 0.33–0.87 秒 | |
| 載入後 RSS | 大約 50 MB | |
| ASR+LID 期間／之後 RSS | 79–95 MB | |

兩個樣本嘅轉寫都逐字正確，包括波斯文 ZWNJ
（می‌خواهم）、標點同大小寫。留意：合成 TTS 語音比
真實咪高峰語音容易；真實 fa/en 錄音同
真機 Android／桌面硬件上面嘅準確度仲有待量度。

將 VAD + LID + 執行時緩衝計埋之後，RSS 高過上游大約 46 MB 嘅講法；
桌面按大約 100 MB 峰值做預算，喺 Android 上面再量一次。

## 模型檔案（Hugging Face TelegramMessenger/TinyASR，main，2026-12-28）

| 檔案 | 位元組 | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

預設 fa+en 安裝 ≈ 總共 36.6 MB 下載。喺 `models/manifest.json` 入面固定 HF 修訂版同
呢啲校驗和；每次更新清單嗰陣重新驗證。

_呢篇係初步／機器翻譯，歡迎改善。_
