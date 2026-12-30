# 調査: 既存プロジェクトとTinyASR（2026-12-28）

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ステータス: 公開README、ライセンス、リポジトリ構造、ワークフロー一覧のソースレベル調査。第三者のコードは実行もコピーもしていません。

## 参考プロジェクト

| プロジェクト | スタック | プラットフォーム | ASR | ライセンス | 証明すること / 制限 |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScriptモノレポ、モバイル＋デスクトップ＋エンタープライズ＋CLI | macOS/Windows/Linux、モバイル | ローカルWhisper（任意でGPU）またはクラウドプロバイダ、AIクリーンアップ、用語集同期 | AGPL-3.0 | 完全な製品面は存在するが、範囲（エンタープライズ、同期、クラウド）は軽量なオフライン ツールよりはるかに重い。 |
| Handy | Tauri（Rust + React）、Nixパッケージング | Windows/macOS/Linuxデスクトップ | Whisper Small/Medium/Turbo/Large + Parakeet V3、Silero VAD | MIT | 最も近いデスクトップUXの参考: ホールド/トグルホットキー、任意のフィールドへの貼り付け、CLIリモートコントロールフラグ（`--toggle-transcription`、`--cancel`）— Wayland回避策のパターン。モバイルなし、モデルは数百MB。 |
| OpenWhispr | Electron + React、Expoモバイル | macOS/Windows/Linux、モバイル | ローカルWhisper/Parakeet/CoreML + クラウドBYOK、会議、話者分離、エージェント | MIT | 最も広い機能セットとリリースマトリクス（dmg/exe/AppImage/deb/rpm）だが、Electronのフットプリントとクラウド/エージェントの範囲は軽量という目標に反する。 |
| JDrechsler/speech-to-text | Tauri（Svelte） | macOS/Windows/Linuxデスクトップ | ローカルWhisper（148 MB–1.6 GB）またはクラウドBYOK、LLM書き換え、アプリ別プロファイル | MIT | 良いパターン: ホットキーでモデル読み込み/アイドル後にアンロード、Accessibilityが拒否された場合のクリップボードフォールバック、正直な「あなたの声はどこへ行くか」表。モバイルなし。 |
| TinyASR（dkaraush） | 依存ゼロのRustライブラリ、C API、WASM | モバイル/デスクトップ/ブラウザ（主張） | INT4 Zipformer/Zapformer、38パック / 75言語、ストリーミング＋セカンドパス、句読点、タイムスタンプ、Silero VAD、tinylid LID、tinypar段落 | GPL-3.0-or-later（コード**と**モデル） | 差別化要因: 1パック約30–38 MiB、RAM約40–46 MB。ペルシア語パックが存在し、`en-fa`統合パックもある。 |

## 公式ソースから検証したTinyASRの事実

- Rustクレート`tinyasr` 0.1.0、edition 2024、`crate-type = ["rlib", "staticlib"]`、featuresは`std`（既定）と`c-api`、**依存ゼロ**。ネイティブビルド: `cargo build --release --features c-api` → `libtinyasr.a`、ヘッダ`include/tinyasr.h`、`include/tinylid.h`。
- SIMDカーネル: ARM i8mm/dotprod/NEON、x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX、WASM SIMD128。CPUのみ。
- Hugging Face `TelegramMessenger/TinyASR`のモデル: `models/*.tzf.gz`（38パック）、`tinylid.bin.gz`（約4 MiB、78言語）、`tinypar.tpar.gz`（約700 KB）、`silero_vad.onnx.gz`。`checkpoints/float32/`配下のfloat32チェックポイントをエンドユーザーがダウンロードしてはなりません。
- ペルシア語: FLEURS WER/CER 5.5/1.9、Common Voice 17 11.7/3.1（上流ベンチマーク、パック34.2 MiB）。英語: 7.8/3.4 FLEURS、13.5/6.6 CV17。これらは上流の数値で、私たちの測定ではありません。
- `en-fa`パックが存在するため、既定のペルシア語＋英語インストールは2パックではなく約35 MiBの単一ダウンロードにできます。
- ライセンス: ライブラリとモデルはGPL-3.0-or-later; 上流は配布者にアプリのソース公開を明示的に求めています。Silero VADはMIT; 学習データYODAS v3はCC BY 3.0（帰属表示が必要）。

## このプロジェクトの違い

1. WhisperではなくTinyASR優先: 約35 MiBのパック1つでfa+enをカバーし、参考プロジェクトの148 MB–1.6 GBのWhisperダウンロードとは対照的です。
2. クラウドなし、アカウントなし、APIキーなし、テレメトリなし — モードとしてではなく、まったくありません。
3. ペルシア語/英語を最優先: RTL UI、fa/en混在音声入力、fa辞書。
4. 本物のAndroid IME（InputMethodService）と規約準拠のiOS設計（キーボード拡張にはマイクアクセスがなく、録音は含有アプリで行い、テキストは拡張がApp Group経由で挿入します）。
5. 製品全体がGPL-3.0-or-laterで、許容的ライセンスを装うのではなくTinyASRの義務に合わせています。

## ビルドして検証すべき未解決の疑問（前提としない）

- `tinyasr` 0.1.0の正確なRust API表面（ストリーミングセッション型、音声形式: 想定サンプルレート/チャンネル、スレッディングモデル、キャンセル）。
- クレートがcrates.ioに公開されているか、固定したgit依存が必要か; いずれにせよコミットで固定します。
- モデルファイルの読み込み: `.tzf.gz`ストリーミング読み込み vs 展開済み`.tzf`。
- Linux ARM64、Windows ARM64、macOS Intelでの挙動（SIMDフォールバック）。
- iOSキーボード拡張のメモリ制限 vs 約46 MBのモデルRAM: モデルは拡張内には置けず、含有アプリに置く必要があります。

## 名前

当初の作業名「VoxType」は少なくとも3つの公開音声入力プロジェクト（zkwi/VoxType、melody0709/VoxType、prskid1000/voxtype）と衝突します。プロジェクトは2026-12-28に**AvaType**（آواتایپ）に改名されました。


_この翻訳は初期の機械翻訳です。改善への貢献を歓迎します。_
