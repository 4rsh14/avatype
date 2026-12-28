# TinyASR 验证（2026-12-28，Linux x86_64 虚拟机，4 vCPU）

引擎：dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`，
crate `tinyasr` 0.1.0，API 版本 10，零依赖，edition 2024。
用 rustc 1.101.0 构建：`cargo build --release --features c-api` 用时 29.5 秒，
`libtinyasr.a` 29 MB。也直接用作 Rust 路径依赖。

## 从源码核实的 API

- 音频：16 kHz 单声道 f32 [-1,1]（`SAMPLE_RATE`）。
- `Models::load_file(asr.tzf, silero_vad.onnx)` 从磁盘流式读取 .tzf；
  `Models::load(Files{asr, vad})` 从字节加载。宿主必须 gunzip `.tzf.gz`。
- 每次识别恰好一种语言（`Session::new(&models, "fa", opts)`、
  `Transcription::new(&models, lang, beam)`）；未知时用 tinylid
  （`lid::Model::detect(audio, &models.langs())`）来选择。
- `Session::push(&[f32]) -> Vec<Event>`（Commit/Replace/Partial/Eou），
  `finish()`。`Transcription` 是 `Vec<Word>` 片段的迭代器。
- `Word { text, start, end, join }`——包含标点，时间戳单位为秒。
- `set_threads(n)`、`set_context_phrases(&[&str], score)`（词典偏置）、
  `set_para(tinypar)` 用于分段，`Options { beam, low_cpu, .. }`。
- en-fa 的流式块为 320 毫秒。`langs()` = ["en", "fa"]。

## 实测（合成的干净语音：Piper fa_IR-ganji / en_US-lessac）

| | 波斯语 8.19 秒 | 英语 6.80 秒 |
|---|---|---|
| LID | fa，p=0.955，114 毫秒 | en，p=0.952，105 毫秒 |
| 文件一遍，4 线程 | 318 毫秒，RTF 0.039 | 383 毫秒，RTF 0.056 |
| 文件一遍，1 线程 | 362 毫秒，RTF 0.044 | — |
| 流式（突发推送） | 3.18 秒，RTF 0.39，23 个部分结果 | 2.04 秒，RTF 0.30，20 个部分结果 |
| 模型加载 | 0.33–0.87 秒 | |
| 加载后 RSS | 约 50 MB | |
| ASR+LID 期间/之后 RSS | 79–95 MB | |

两个样本的转写都逐字正确，包括波斯语 ZWNJ
（می‌خواهم）、标点和大小写。注意事项：合成 TTS 语音比
真实麦克风语音更容易；真实 fa/en 录音和
真机 Android/桌面硬件上的准确率仍有待测量。

把 VAD + LID + 运行时缓冲算进去后，RSS 高于上游约 46 MB 的说法；
桌面端按约 100 MB 峰值做预算，在 Android 上再测一次。

## 模型文件（Hugging Face TelegramMessenger/TinyASR，main，2026-12-28）

| 文件 | 字节 | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

默认 fa+en 安装 ≈ 总计 36.6 MB 下载。在 `models/manifest.json` 中固定 HF 修订版和
这些校验和；每次更新清单时重新校验。

_本文为初步/机器翻译，欢迎改进。_
