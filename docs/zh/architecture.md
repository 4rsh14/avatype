# 架构（决策记录，2026-12-28）

## 决策

- **共享的 Rust 核心**（`crates/`）：TinyASR 之上的 ASR 抽象、模型
  管理器、音频流水线（重采样/单声道/环形缓冲）、VAD/话语结束、
  文本后处理（词典、fa/en 标点间距）、存储
  （设置/历史，仅本地）、平台 trait。
- **桌面 + 移动外壳：Tauri 2**，配一个 React + TypeScript 界面
  （fa/en，RTL）。Tauri 提供小巧的安装包（系统 WebView）、托盘、
  全局快捷键、自动启动和剪贴板插件（桌面端），以及
  来自同一代码库的 Android/iOS 目标。
- **Tauri 到不了的地方用原生桥接**：
  - Android：Kotlin `InputMethodService` 键盘 + 前台服务，
    通过 JNI/UniFFI 风格的绑定调用 Rust 核心。
  - iOS：Swift 宿主应用负责录音（麦克风），键盘扩展只
    插入通过 App Group 共享的文本。不尝试绕过
    文档中记载的键盘扩展无麦克风访问权限这一限制。
  - Linux Wayland：应用无法注册全局快捷键；应用
    暴露 CLI 远程控制（`--toggle`、`--cancel`，Handy 风格），以便
    用户把合成器快捷键（Hyprland/KDE/GNOME）绑定到它。X11 使用
    全局快捷键插件。文本插入：剪贴板 + 合成粘贴
    （在允许的地方）、仅剪贴板回退，并始终按会话类型记录。
- **模型管理器**：带版本的清单（`models/manifest.json`），包含固定的
  Hugging Face 修订版、每个包的大小和 SHA-256、可断点续传的下载、
  原子化安装（下载 → 校验 → 重命名）、取消、手动/离线
  安装。默认包：`en-fa`。只用 `.tzf.gz` 运行时包，绝不
  用 float32 检查点。
- **许可证**：整个产品 GPL-3.0-or-later（TinyASR 代码+模型）。
  NOTICE 载有 TinyASR、Silero VAD（MIT）和 YODAS v3（CC BY 3.0）
  的署名。

## 为什么不用其他方案

- Electron（OpenWhispr）：体积与轻量目标相矛盾。
- 每个平台单独的原生应用：五个代码库，没有共享核心。
- Whisper.cpp：模型体积（≥148 MB）且波斯语方面的表现弱于
  专用的 34 MiB fa 包；保留在 ASR 抽象之后作为可能选项。

## 平台诚实规则

- “支持”意味着：真实的入口点 + 已测试的集成，并标注为
  compiled / unit-tested / integration-tested / emulator / physical device
  （已编译 / 单元测试 / 集成测试 / 模拟器 / 真机）。
- iOS IPA 仅在有签名凭据时提供；否则是模拟器/未签名
  归档，并如此标注。
- Wayland 的插入和快捷键限制会被记录，而不是隐藏。

## 构建顺序

1. 验证 TinyASR：在 Linux x86_64 上构建，转写 fa+en 样本，
   测量内存/延迟/RTF。
2. Rust 核心 + 模型管理器 + CLI 听写验证。
3. Tauri 桌面端（先 Linux：Arch 是维护者的系统）。
4. Android 应用 + IME。
5. iOS 应用 + 键盘扩展。
6. CI 矩阵、打包、发布自动化、全程 fa/en 文档。

_本文为初步/机器翻译，欢迎改进。_
