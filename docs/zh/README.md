<div align="center">

# 🎙️ AvaType

### 支持 73 种语言的离线语音输入——免费、开源、隐私优先

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**无需账号 · 无需云端 · 无需 API 密钥 · 无需订阅 · 无遥测**

你的声音永远不会离开你的设备。

</div>

<details>
<summary>🌍 用你的语言阅读本页（73 种语言）</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType 是一款免费、开源、**离线优先的语音输入**应用，适用于
Linux、Windows、macOS、Android 和 iOS，由 Telegram 的
[TinyASR](https://github.com/dkaraush/tinyasr) INT4 模型驱动。选择你的
语言，一次性下载它的模型包（**约 36 MB**，经 SHA-256 校验），
然后就可以在任何地方听写——无需互联网、无需账号、无追踪。
波斯语和英语以单个合并包的形式提供，并作为一等公民受到支持，
带有完整的 RTL（从右到左）支持。

## ✨ 亮点

- **73 种语言，38 个模型包**——从波斯语和阿拉伯语到
  日语、印地语、乌克兰语和粤语。只会下载你选择的那个包。
- **真正的离线**——识别、语音活动检测、语言
  识别和分段全部在设备上用 CPU 运行。
- **又快又小**——在笔记本电脑 CPU 上实测约为实时速度的 25 倍，
  80–95 MB 内存、4 MB 的 CLI、21 MB 的桌面二进制文件。
- **全系统听写**——桌面端有全局快捷键和文本插入，Android 上有
  真正的语音键盘（IME），iOS 上有合规的
  应用 + 键盘扩展流程。
- **实时文本**——流式部分结果，带有标点、
  大小写、单词时间戳和话轮结束检测。
- **架构层面的隐私**——无遥测、无分析、无音频
  上传，默认不持久保存录音。

## 📊 实测性能

Linux x86_64，合成的干净语音（真实麦克风的准确率仍
有待测量——合成语音更容易）：

| 测试 | 结果 |
|---|---|
| 波斯语，8.2 秒片段 | 318 毫秒内逐字正确（RTF 0.039），语言识别 p = 0.955 |
| 英语，6.8 秒片段 | 383 毫秒内逐字正确（RTF 0.056） |
| 模型加载 | 0.3–0.9 秒 |
| 峰值内存（含 VAD + LID） | 80–95 MB |
| 波斯语 + 英语包下载 | 总计 36.6 MB |

上游 TinyASR 的基准测试（不是我们的）：波斯语 FLEURS WER 5.5，
英语 FLEURS WER 7.8。详情：
[TinyASR 验证](tinyasr-validation.md)。

## 🖥️ 平台与状态

早期开发阶段（0.2.0，尚未发布）。测试证据会被诚实地
标注——能编译不等于在真机上测试过。

| 部分 | 状态 |
|---|---|
| TinyASR 引擎验证（fa/en） | ✅ 在 Linux x86_64 上实测 |
| Rust 核心（模型管理器、音频、文本、存储） | ✅ 单元 + 集成测试 |
| CLI（`download-model`、`languages`、`transcribe`、`doctor`） | ✅ 在 Linux 上端到端测试 |
| 桌面应用（Tauri 2、深色 fa/en RTL 界面、全语言选择器） | ✅ 在 CI 中构建；真实麦克风/插入测试待进行 |
| Android 应用 + 语音 IME 键盘 | 🟡 代码完成，CI 编译关卡 |
| iOS 应用 + 键盘扩展 | 🟡 代码完成，CI 中未签名的模拟器构建 |
| CI/CD（测试、打包、APK/AAB、打标签的发布） | ✅ 工作流已上线 |

没有任何内容发布到 Google Play 或 App Store。

## 🏗️ 工作原理

```mermaid
flowchart LR
    Mic["🎤 麦克风<br/>16 kHz 单声道"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>语言识别"]
    LID --> ASR["TinyASR INT4<br/>流式 + 最终一遍"]
    ASR --> Text["标点 · 时间戳<br/>词典 · 规范化"]
    Text --> Out["⌨️ 插入到任意应用"]
    Models["📦 模型包约 36 MB<br/>已固定 + SHA-256"] -.-> ASR
```

- **引擎：** TinyASR（内置 vendored，Apache-2.0）。每次
  识别恰好一种语言；“auto”（自动）会先运行语言识别。
- **模型：** 从 Hugging Face
  （`TelegramMessenger/TinyASR`）一次性下载，在
  [`models/manifest.json`](../../models/manifest.json) 中固定到某个提交，可断点续传、
  经校验和验证、原子化安装。支持从本地文件
  手动/离线安装。
- **桌面端：** 在平台允许的地方有全局快捷键（Alt+Space）、
  托盘、带剪贴板回退的插入。在 **Wayland** 上，全局
  快捷键由合成器控制——请改为把合成器快捷键绑定到
  `avatype --toggle`。
- **Android：** 原生应用加一个可在系统设置中选择的
  真正的语音键盘；听写的文本会提交到任何输入框。
- **iOS：** 键盘扩展无法访问麦克风（Apple 的
  限制，绝不绕过）。在 AvaType 应用中录音；键盘
  扩展通过共享的 App Group 插入文本。

## 🚀 从源码构建

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pack
cargo run --release -p avatype-cli -- download-model de     # any of 38 packs
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK needed on Linux, see platform notes)
cd apps/desktop && npm ci && npm run tauri dev
```

Android 需要 NDK 和 `cargo-ndk`；iOS 需要 Xcode 和 XcodeGen。
见[架构](architecture.md)和
[平台说明](platforms.md)。

## 📚 文档

**全部 73 种语言**的完整文档——打开上面的你的语言，
或从中文开始：

- [调研：可比项目](research.md)
- [架构](architecture.md)
- [TinyASR 验证](tinyasr-validation.md)
- [平台说明与限制](platforms.md)
- [隐私](privacy.md)
- [故障排查](troubleshooting.md)
- [工程报告](engineering-report.md)

## 🔒 隐私

无账号、无云端、无 API 密钥、无遥测或分析、无
音频上传、无后台联网。唯一的网络活动是你
启动的一次性模型下载。见[隐私](privacy.md)。

## 📄 许可证

Apache-2.0（见 [LICENSE](../../LICENSE)）。TinyASR 的代码和模型
是 Apache-2.0；Silero VAD 是 MIT；TinyASR 的训练数据
（YODAS v3）是 CC BY 3.0。完整归属见 [NOTICE](../../NOTICE)。

## 🤝 参与贡献

见 [CONTRIBUTING.md](../../CONTRIBUTING.md)。非常欢迎对
73 种语言中任何一种的翻译改进；平台方面的说法需要
标注测试证据（compiled / unit / integration / emulator /
physical，即已编译 / 单元 / 集成 / 模拟器 / 真机）。

_本文为初步/机器翻译，欢迎改进。_













---

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
