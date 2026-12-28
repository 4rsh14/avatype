# AvaType — 日本語

AvaType は Linux、Windows、macOS、Android、iOS 向けの無料・オープンソースの**オフライン音声入力**です。Telegram の TinyASR INT4 モデルを使用します。一度約36MBをダウンロードすれば、あとはインターネットなしで動作します。アカウント不要、クラウド不要、追跡なし — あなたの声が端末から出ることはありません。

## ステータス

初期開発中（0.1.0、未リリース）。詳細な状況は英語版 README をご覧ください。

## ソースからビルド

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ライセンス

AvaType は GNU General Public License v3.0 以降（GPL-3.0-or-later）で配布されます。TinyASR とそのモデルと同じライセンスです。

## リンク

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_この翻訳は機械翻訳による初期版です。改善への貢献を歓迎します。_
