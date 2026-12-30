# 工程报告——2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0（未发布）的诚实状态。证据标签：
compiled / unit / integration / emulator / physical
（已编译 / 单元 / 集成 / 模拟器 / 真机）。

## 已实现

- **调研**了 Voquill、Handy、OpenWhispr、JDrechsler/speech-to-text
  和 TinyASR 及其许可证（`research.md`）。名称从
  VoxType（与 ≥3 个项目冲突）改为 AvaType。
- **Rust 核心**（`avatype-core`）：固定的模型清单、可断点续传、
  经 SHA-256 校验的原子化模型下载（+ 手动离线安装、
  代理/NO_PROXY 处理）、音频流水线辅助、fa/en 文本
  规范化、带识别偏置的自定义词典、本地
  设置/历史、`AsrEngine` trait + TinyASR 实现，带
  流式会话和语言检测。
- **CLI**（`avatype`）：`download-model`、`transcribe`（fa/en/auto）、
  `doctor`。4.1 MB 二进制文件。
- **桌面端**（Tauri 2 + React/TS，fa RTL + en）：麦克风采集（cpal）、
  带实时部分结果的流式听写、自动语言识别、带
  剪贴板回退的插入、托盘、Alt+Space 全局快捷键、
  用于 Wayland 的 `--toggle`/`--cancel` 单实例远程控制、历史记录。
- **Android**（Kotlin）：带模型下载和听写的应用、真正的
  IME 语音键盘，可把文本提交到任何输入框，通过 JNI FFI。
- **iOS**（SwiftUI + UIKit 扩展）：宿主应用录音并
  转写；键盘扩展通过 App Group 插入（扩展
  没有麦克风访问权限——已记录，不绕过）。
- **FFI**（`avatype-ffi`）：核心之上的 C ABI + JNI 绑定。
- **CI/CD：** CI（Linux/Windows/macOS 上的 fmt/clippy/测试、前端
  构建、清单校验）、桌面安装包（AppImage/DEB/RPM、
  MSI/NSIS、DMG）、移动端（通过 cargo-ndk 的 APK/AAB、iOS 模拟器）、
  带 SHA256SUMS 的打标签发布、代码质量和安全
  工作流、dependabot、issue/PR 模板。
- **文档：** 双语 README、调研、架构、验证、
  平台、隐私、故障排查；CONTRIBUTING、SECURITY、
  CODE_OF_CONDUCT、CHANGELOG、LICENSE、NOTICE。

## 实际测试过

| 测试 | 证据 |
|---|---|
| TinyASR fa/en 转写、LID、流式、时间戳 | integration（集成），Linux x86_64，合成 Piper 语音，逐字正确 |
| 模型清单校验和 vs 真实下载 | integration（集成） |
| 下载续传（Range）、短读重试、校验和拒绝、原子化安装 | unit（单元）（本地 HTTP 服务器） |
| 音频单声道/重采样/环形缓冲/静音、文本词典/间距/RTL、存储往返 | unit（单元）（8 个核心测试） |
| TinyASR 上游测试套件 | unit（单元）（32 个测试） |
| CLI 端到端：安装 → doctor → 转写 fa/en auto | integration（集成），Linux |
| 桌面前端构建（tsc + vite） | compiled（已编译） |
| 桌面 Rust 外壳 `cargo check` + 发布二进制（21 MB） | compiled（已编译），Linux |
| 带 JNI 特性的 FFI crate | compiled（已编译），Linux |
| 工作流 YAML 有效性 | parsed（已解析） |

## 实测性能（本机：Linux x86_64 虚拟机，4 vCPU）

- fa 8.19 秒：文件一遍 318 毫秒（RTF 0.039）；CLI 端到端 0.78–1.17 秒
  墙钟时间，包括进程启动 + 模型加载；最大 RSS 96 MB。
- en 6.80 秒：文件一遍 383 毫秒（RTF 0.056）；CLI 0.63–0.67 秒；RSS 约 91 MB。
- 流式突发 RTF 0.30–0.39，每个片段 20–23 个部分结果。
- LID 约 105–114 毫秒，两种语言 p ≈ 0.95。
- 模型包下载 36.6 MB；安装后 41 MB；加载 0.3–0.9 秒。
- 用 `benchmarks/run.sh` 重复。

注意事项：合成的干净 TTS 语音。真实麦克风准确率、嘈杂
环境、长录音和手机发热均未测量。

## 尚未验证 / 未完成

- **GitHub 推送：** 仓库 `4rsh14/avatype` 存在，但 Muse 的
  GitHub 连接器目前只有只读访问（写入时 403）；
  还没有任何内容被推送，所以 CI 从未运行。第一次推送将是
  Windows/macOS/Android/iOS 真正的编译关卡。
- **Android：** 未在本地编译（开发环境没有 SDK/NDK）；
  Kotlin + Gradle + JNI 是按文档记载的 API 编写的。模拟器
  和真机（Galaxy A52s）测试待进行。
- **iOS：** 未在本地编译（没有 Xcode）；未签名的模拟器构建
  在 CI 中。签名的 IPA 需要签名密钥。
- **桌面真实使用：** 麦克风采集、全局快捷键和文本
  插入需要在 Arch/Wayland、Windows 和 macOS 上做真机测试。
  悬浮窗和按应用的设置尚未构建；设置界面
  极简（语言 + 历史）。
- **通过真实 HTTPS 的模型下载**未从开发
  沙盒中行使（出口代理拒绝 HTTP 客户端）；同一代码路径
  由本地服务器续传测试和预置文件安装覆盖。
- **HF 修订版固定：** 清单固定了校验和与 `main`
  修订版；在首次发布前固定到某个提交 SHA。
- 品牌是生成的占位图标；尚无截图。
- 无商店发布（Play/App Store）——这是设计如此，需要明确
  授权和凭据。

## 许可证义务

- 整个产品 GPL-3.0-or-later（TinyASR 代码 + 模型要求如此）。
- 内置的 TinyASR 源码除打包字段外未修改；
  `crates/tinyasr/VENDORED.md` 记录固定的提交。Crates.io 上的
  `tinyasr` 0.1.0 是 API v9，因此内置 API v10。
- NOTICE 载有 Silero VAD（MIT）和 YODAS v3（CC BY 3.0）
  的署名。依赖许可证在安全
  工作流中检查；每次发布都应审查 `cargo license` 输出。

_本文为初步/机器翻译，欢迎改进。_

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
