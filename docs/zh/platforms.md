# 平台说明与限制

测试证据会被标注：compiled / unit / integration / emulator /
physical（已编译 / 单元 / 集成 / 模拟器 / 真机）。一个平台只有在有
所宣称级别的证据时才算“支持”。

## Linux（x86_64 已测试；ARM64 通过 CI）

- 桌面应用：Tauri 2 + WebKitGTK。构建依赖（Debian/Ubuntu）：
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`。
  Arch：`webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`。
- X11：全局快捷键（Alt+Space）和合成输入可用。
- Wayland（Hyprland/KDE/GNOME）：合成器控制全局快捷键
  和合成输入。把合成器快捷键绑定到
  `avatype-desktop --toggle`（单实例会把它转发给
  正在运行的应用）。文本插入可能回退到剪贴板 + 粘贴；
  有些合成器连这也限制——转写文本会保留可见
  在应用和历史记录中以便手动复制。这是平台限制，
  会被记录而不是绕过。
- 模型：`~/.local/share/avatype/models/`。

## Windows（x86_64 通过 CI；ARM64 计划中）

- 全局快捷键、托盘、带剪贴板回退的合成输入。
- 模型：`%LOCALAPPDATA%\AvaType\models\`。
- 来自 CI 的 MSI + NSIS 安装包；在配置签名之前未签名。

## macOS（Apple Silicon + Intel 通过 CI）

- 全局快捷键、菜单栏托盘。合成输入需要
  辅助功能权限；没有它时使用剪贴板回退。
- 首次听写时请求麦克风权限。
- 模型：`~/Library/Application Support/AvaType/models/`。
- 来自 CI 的 DMG；仅在配置了签名密钥时公证。

## Android（ARM64 为主；包含 armv7 + x86_64）

- 原生 Kotlin 应用 + 真正的 IME（`InputMethodService`），可在
  设置 → 语言和输入法 → 屏幕键盘 中选择。
- 需要麦克风权限；模型存储在应用私有存储中。
- 来自 CI 的调试 APK、发布 APK 和 AAB。发布签名仅在有
  keystore 密钥时进行；未经明确
  授权不发布到 Play 商店。

## iOS / iPadOS（ARM64）

- 键盘扩展**没有麦克风访问权限**（Apple 规则）。
  AvaType 不绕过这一点：在宿主应用中录音、
  在设备上转写，键盘扩展从
  共享的 App Group 插入文本。包含复制/分享回退。
- 键盘需要“允许完全访问”才能进行 App Group 交接。
- CI 中未签名的模拟器构建；签名的 IPA 仅在有签名
  密钥时提供。未经明确授权不发布到 App Store。

_本文为初步/机器翻译，欢迎改进。_
