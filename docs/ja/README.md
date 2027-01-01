<div align="center">

# 🎙️ AvaType

### 73言語対応のオフライン音声入力 — 無料、オープンソース、プライバシー優先

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**アカウント不要 · クラウド不要 · APIキー不要 · サブスクリプション不要 · テレメトリなし**

あなたの声がデバイスの外に出ることはありません。

</div>

<details>
<summary>🌍 このページをあなたの言語で読む（73言語）</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaTypeは、Linux、Windows、macOS、Android、iOS向けの無料でオープンソースの**オフライン優先の音声入力**アプリで、Telegramの[TinyASR](https://github.com/dkaraush/tinyasr) INT4モデルで動作します。言語を選び、そのモデルパックを一度だけダウンロードすれば（**36.6–46.3 MB**、SHA-256で検証済み）、インターネットもアカウントも追跡もなしに、どこでも音声入力できます。ペルシア語と英語は1つの統合パックに含まれ、完全なRTLサポート付きで最優先に扱われます。

## ✨ ハイライト

- **73言語、38モデルパック** — ペルシア語やアラビア語から日本語、ヒンディー語、ウクライナ語、広東語まで。ダウンロードされるのは選んだパックだけです。
- **真のオフライン** — 認識、音声区間検出、言語識別、段落分割はすべてCPU上でデバイス内処理されます。
- **高速で小さい** — ノートPCのCPUで実時間の約25倍と測定、RAM 80–95 MB、CLI 4 MB、デスクトップバイナリ21 MB。
- **システム全体の音声入力** — デスクトップではグローバルホットキーとテキスト挿入、Androidでは本物の音声キーボード（IME）、iOSでは規約に準拠したアプリ＋キーボード拡張の流れ。
- **ライブテキスト** — 句読点、大文字化、単語タイムスタンプ、発話終了検出付きのストリーミング部分結果。
- **設計からプライベート** — テレメトリなし、解析なし、音声アップロードなし、既定では録音を保存しません。

## 📊 測定性能

Linux x86_64、合成されたクリーンな音声（実マイクの精度はまだ測定が必要 — 合成音声の方が簡単です）:

| テスト | 結果 |
|---|---|
| ペルシア語、8.2秒クリップ | 318 msで単語単位で完全一致（RTF 0.039）、言語識別 p = 0.955 |
| 英語、6.8秒クリップ | 383 msで完全一致（RTF 0.056） |
| モデル読み込み | 0.3–0.9 s |
| ピークRAM（VAD + LID含む） | 80–95 MB |
| ペルシア語＋英語パックのダウンロード | 合計36.6 MB |

上流のTinyASRベンチマーク（私たちの測定ではありません）: ペルシア語FLEURS WER 5.5、英語FLEURS WER 7.8。詳細: [TinyASR検証](tinyasr-validation.md)。

## 🖥️ プラットフォームとステータス

初期開発段階（0.2.0、未リリース）。テスト証拠は正直にラベル付けされています — コンパイルできたことと実機テスト済みは同じではありません。

| 部分 | 状態 |
|---|---|
| TinyASRエンジン検証（fa/en） | ✅ Linux x86_64で測定済み |
| Rustコア（モデルマネージャー、音声、テキスト、ストレージ） | ✅ ユニット＋統合テスト |
| CLI（`download-model`、`languages`、`transcribe`、`doctor`） | ✅ Linuxでエンドツーエンド |
| デスクトップアプリ（Tauri 2、ダークなfa/en RTL UI、全言語ピッカー） | ✅ CIでビルド; 実マイク/挿入テストは未実施 |
| Androidアプリ＋音声IMEキーボード | 🟡 コード完成、CIがコンパイルゲート |
| iOSアプリ＋キーボード拡張 | 🟡 コード完成、CIで未署名シミュレータビルド |
| CI/CD（テスト、バンドル、APK/AAB、タグ付きリリース） | ✅ ワークフロー稼働中 |

Google PlayやApp Storeには何も公開されていません。

## 🏗️ 仕組み

```mermaid
flowchart LR
    Mic["🎤 マイク<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>言語識別"]
    LID --> ASR["TinyASR INT4<br/>ストリーミング＋最終パス"]
    ASR --> Text["句読点 · タイムスタンプ<br/>辞書 · 正規化"]
    Text --> Out["⌨️ 任意のアプリに挿入"]
    Models["📦 モデルパック 36.6–46.3 MB<br/>固定＋SHA-256"] -.-> ASR
```

- **エンジン:** TinyASR（同梱、Apache-2.0）。認識は一度にちょうど1言語; "auto"は先に言語識別を実行します。
- **モデル:** Hugging Face（`TelegramMessenger/TinyASR`）から一度だけダウンロードし、[`models/manifest.json`](../../models/manifest.json)でコミットに固定、再開可能、チェックサム検証済み、アトミックにインストール。ローカルファイルからの手動/オフラインインストールも対応。
- **デスクトップ:** プラットフォームが許す場所ではグローバルホットキー（Alt+Space）、トレイ、クリップボードフォールバック付き挿入。**Wayland**ではグローバルショートカットはコンポジタが管理します — 代わりにコンポジタのショートカットを`avatype --toggle`に割り当ててください。
- **Android:** ネイティブアプリと、システム設定で選択できる本物の音声キーボード。音声入力したテキストは任意のフィールドに確定されます。
- **iOS:** キーボード拡張はマイクにアクセスできません（Appleの制限、回避はしません）。AvaTypeアプリで録音し、キーボード拡張が共有App Group経由でテキストを挿入します。

## 🚀 ソースからビルド

```sh
# コア + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+enパック
cargo run --release -p avatype-cli -- download-model de     # 38パックのいずれか
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# デスクトップ（LinuxではWebKitGTKが必要、プラットフォーム注記を参照）
cd apps/desktop && npm ci && npm run tauri dev
```

AndroidにはNDKと`cargo-ndk`、iOSにはXcodeとXcodeGenが必要です。[アーキテクチャ](architecture.md)と[プラットフォーム注記](platforms.md)を参照してください。

## 📚 ドキュメント

**全73言語**の完全なドキュメント — 上であなたの言語を開くか、日本語から始めてください:

- [調査: 類似プロジェクト](research.md)
- [アーキテクチャ](architecture.md)
- [TinyASR検証](tinyasr-validation.md)
- [プラットフォーム注記と制限](platforms.md)
- [プライバシー](privacy.md)
- [トラブルシューティング](troubleshooting.md)
- [エンジニアリングレポート](engineering-report.md)

## 🔒 プライバシー

アカウントなし、クラウドなし、APIキーなし、テレメトリや解析なし、音声アップロードなし、バックグラウンド通信なし。ネットワーク活動は、あなたが開始する一度きりのモデルダウンロードだけです。[プライバシー](privacy.md)を参照してください。

## 📄 ライセンス

Apache-2.0（[LICENSE](../../LICENSE)を参照）。TinyASRのコードとモデルはApache-2.0; Silero VADはMIT; TinyASRの学習データ（YODAS v3）はCC BY 3.0。完全な帰属表示は[NOTICE](../../NOTICE)にあります。

## 🤝 貢献

[CONTRIBUTING.md](../../CONTRIBUTING.md)を参照してください。73言語いずれの翻訳改善も大歓迎です; プラットフォームに関する主張にはラベル付きテスト証拠（コンパイル済み / ユニット / 統合 / エミュレータ / 実機）が必要です。

_この翻訳は初期の機械翻訳です。改善への貢献を歓迎します。_

_この翻訳は初期の機械翻訳です。改善への貢献を歓迎します。_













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
