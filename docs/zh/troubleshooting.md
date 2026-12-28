# 故障排查

**模型下载失败**
检查连接并重试——下载会从中断处
续传，并经校验和验证。在代理后面时，设置 `HTTPS_PROXY`。
离线替代方案：把 `.gz` 文件从
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` 复制到另一台
机器并在本地安装；`models/manifest.json` 中的校验和
必须匹配。

**`avatype doctor` 显示 MISSING**
运行 `avatype download-model`。它打印的模型目录就是
文件必须所在的位置（`en-fa.tzf`、`silero_vad.onnx`、`tinylid.bin`、
`tinypar.tpar`）。

**Linux 上快捷键没反应**
你可能在 Wayland 上。把合成器快捷键绑定到
`avatype-desktop --toggle`。在 X11 上，检查没有其他东西占用 Alt+Space。

**文本没有被插入**
有些应用/合成器会阻止合成输入。AvaType 会回退到
剪贴板 + 粘贴；如果这也被阻止，就从应用窗口
或历史记录中复制。在 macOS 上，授予辅助功能权限。

**自动模式下语言错误**
非常短的片段很难识别。说一整句，或者明确
选择 فارسی / English。

**Android 键盘不出现**
在设置 → 语言和输入法 → 屏幕键盘 中启用 AvaType，
然后用地球键切换键盘。先打开一次 AvaType
应用，以便模型下载。

**iOS 键盘无法录音**
没错——Apple 不允许键盘扩展使用
麦克风。在 AvaType 应用中录音，然后从键盘插入。
启用“允许完全访问”，交接才能工作。

_本文为初步/机器翻译，欢迎改进。_
