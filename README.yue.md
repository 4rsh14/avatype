# AvaType — 粵語

AvaType 係畀 Linux、Windows、macOS、Android 同 iOS 用嘅免費、開源、**離線語音輸入**。佢用 Telegram 嘅 TinyASR INT4 模型：一次過下載大約 36 MB，之後全部功能都唔使上網。唔使帳戶、唔使雲端、唔會追蹤 — 你把聲永遠唔會離開你部裝置。

## 狀態

早期開發中（0.1.0，未發布）。完整狀態請睇英文 README。

## 由原始碼編譯

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## 授權條款

AvaType 以 GNU General Public License v3.0 或更新版本（GPL-3.0-or-later）發布，同 TinyASR 同佢嘅模型一樣。

## 連結

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_呢個翻譯係機器翻譯同初步版本；歡迎貢獻改善。_
