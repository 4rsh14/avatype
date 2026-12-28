# AvaType — 中文

AvaType 是面向 Linux、Windows、macOS、Android 和 iOS 的免费、开源、**离线语音输入**。它使用 Telegram 的 TinyASR INT4 模型：一次性下载约 36 MB，之后全部功能无需联网。无账号、无云端、无追踪——你的声音永远不会离开你的设备。

## 状态

早期开发中（0.1.0，尚未发布）。完整状态请查看英文 README。

## 从源码构建

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## 许可证

AvaType 以 GNU General Public License v3.0 或更高版本（GPL-3.0-or-later）分发，与 TinyASR 及其模型相同。

## 链接

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_此翻译为机器翻译的初步版本；欢迎贡献改进。_
