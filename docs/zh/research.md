# 调研：现有项目与 TinyASR（2026-12-28）

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

状态：对公开 README、许可证、仓库结构和工作流列表的
源码层面检查。没有执行或复制任何第三方代码。

## 参考项目

| 项目 | 技术栈 | 平台 | ASR | 许可证 | 它证明了什么 / 局限 |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo，移动 + 桌面 + 企业 + CLI | macOS/Windows/Linux、移动端 | 本地 Whisper（可选 GPU）或云服务商、AI 清理、术语表同步 | AGPL-3.0 | 完整的产品形态已经存在，但范围（企业、同步、云）远比一个轻量离线工具重。 |
| Handy | Tauri（Rust + React），Nix 打包 | Windows/macOS/Linux 桌面 | Whisper Small/Medium/Turbo/Large + Parakeet V3、Silero VAD | MIT | 最接近的桌面 UX 参考：按住/切换快捷键、粘贴到任何输入框、CLI 远程控制标志（`--toggle-transcription`、`--cancel`）——即 Wayland 的变通模式。没有移动端，模型有数百 MB。 |
| OpenWhispr | Electron + React，Expo 移动端 | macOS/Windows/Linux、移动端 | 本地 Whisper/Parakeet/CoreML + 云 BYOK、会议、说话人分离、智能体 | MIT | 功能集和发布矩阵最广（dmg/exe/AppImage/deb/rpm），但 Electron 的体积和云/智能体范围与轻量目标相矛盾。 |
| JDrechsler/speech-to-text | Tauri（Svelte） | macOS/Windows/Linux 桌面 | 本地 Whisper（148 MB–1.6 GB）或云 BYOK、LLM 重写、按应用的配置 | MIT | 好的模式：快捷键时加载模型/闲置后卸载、辅助功能被拒时剪贴板回退、诚实的“我的声音去哪了”表格。没有移动端。 |
| TinyASR (dkaraush) | 零依赖 Rust 库、C API、WASM | 移动/桌面/浏览器（宣称） | INT4 Zipformer/Zapformer、38 个包 / 75 种语言、流式 + 第二遍、标点、时间戳、Silero VAD、tinylid LID、tinypar 分段 | GPL-3.0-or-later（代码**和**模型） | 差异化所在：每个包约 30–38 MiB，约 40–46 MB 内存。存在波斯语包；也有一个 `en-fa` 合并包。 |

## 从官方来源核实的 TinyASR 事实

- Rust crate `tinyasr` 0.1.0，edition 2024，`crate-type = ["rlib", "staticlib"]`，
  特性 `std`（默认）和 `c-api`，**零依赖**。
  原生构建：`cargo build --release --features c-api` →
  `libtinyasr.a`，头文件 `include/tinyasr.h`、`include/tinylid.h`。
- SIMD 内核：ARM i8mm/dotprod/NEON，x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX，
  WASM SIMD128。仅 CPU。
- Hugging Face `TelegramMessenger/TinyASR` 上的模型：`models/*.tzf.gz`
  （38 个包）、`tinylid.bin.gz`（约 4 MiB，78 种语言）、`tinypar.tpar.gz`
  （约 700 KB）、`silero_vad.onnx.gz`。`checkpoints/float32/` 下的
  Float32 检查点绝不能被最终用户下载。
- 波斯语：FLEURS WER/CER 5.5/1.9，Common Voice 17 为 11.7/3.1（上游
  基准测试，包大小 34.2 MiB）。英语：FLEURS 7.8/3.4，CV17 13.5/6.6。
  这些是上游的数字，不是我们的测量。
- 存在一个 `en-fa` 包，所以默认的波斯语+英语安装可以是
  单次约 35 MiB 的下载，而不是两个包。
- 许可证：库和模型均为 GPL-3.0-or-later；上游明确要求
  分发者发布应用源码。Silero VAD 是 MIT；训练数据
  YODAS v3 是 CC BY 3.0（需要署名）。

## 本项目有何不同

1. TinyASR 优先而非 Whisper：一个约 35 MiB 的包覆盖 fa+en，而
   参考项目中 Whisper 下载为 148 MB–1.6 GB。
2. 无云、无账号、无 API 密钥、无遥测——完全没有，而不是作为一种模式。
3. 波斯语/英语一等公民：RTL 界面、fa/en 混合听写、fa 词典。
4. 真正的 Android IME（InputMethodService）和合规的 iOS 设计
   （键盘扩展没有麦克风访问权限；录音发生在
   宿主应用中，文本由扩展通过 App Group 插入）。
5. 整个产品采用 GPL-3.0-or-later，符合 TinyASR 的义务，
   而不是假装是宽松许可证。

## 需要通过构建来验证的开放问题（不做假设）

- `tinyasr` 0.1.0 的确切 Rust API 形态（流式会话类型、音频
  格式：预期的采样率/声道、线程模型、取消）。
- 该 crate 是否发布在 crates.io 上，还是必须是固定的 git
  依赖；无论哪种都按提交固定。
- 模型文件加载：`.tzf.gz` 流式加载 vs 解压后的 `.tzf`。
- 在 Linux ARM64、Windows ARM64、macOS Intel 上的行为（SIMD 回退）。
- iOS 键盘扩展的内存限制 vs 约 46 MB 的模型内存：模型
  可能无法住在扩展里；它必须住在宿主应用里。

## 名称

最初的工作名称 “VoxType” 与至少三个公开的
语音输入项目冲突（zkwi/VoxType、melody0709/VoxType、prskid1000/voxtype）。
项目于 2026-12-28 更名为 **AvaType**（آواتایپ）。

_本文为初步/机器翻译，欢迎改进。_
