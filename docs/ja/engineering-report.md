# エンジニアリングレポート — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0（未リリース）の正直な状態。証拠ラベル: コンパイル済み / ユニット / 統合 / エミュレータ / 実機。

## 実装済み

- **調査**: Voquill、Handy、OpenWhispr、JDrechsler/speech-to-text、TinyASRとライセンス（`docs/en/research.md`）。名前はVoxType（3つ以上のプロジェクトと衝突）からAvaTypeに変更。
- **Rustコア**（`avatype-core`）: 固定モデルマニフェスト、再開可能でSHA-256検証済みのアトミックモデルダウンロード（＋手動オフラインインストール、プロキシ/NO_PROXY処理）、音声パイプラインヘルパー、fa/enテキスト正規化、認識バイアス付きカスタム辞書、ローカル設定/履歴、`AsrEngine`トレイト＋ストリーミングセッションと言語検出付きTinyASR実装。
- **CLI**（`avatype`）: `download-model`、`transcribe`（fa/en/auto）、`doctor`。4.1 MBバイナリ。
- **デスクトップ**（Tauri 2 + React/TS、fa RTL + en）: マイクキャプチャ（cpal）、ライブ部分結果付きストリーミング音声入力、自動言語識別、クリップボードフォールバック付き挿入、トレイ、Alt+Spaceグローバルショートカット、Wayland用`--toggle`/`--cancel`単一インスタンスリモート、履歴。
- **Android**（Kotlin）: モデルダウンロードと音声入力付きアプリ、JNI FFI経由で任意のフィールドにテキストを確定する本物のIME音声キーボード。
- **iOS**（SwiftUI + UIKit拡張）: 含有アプリが録音と文字起こし; キーボード拡張がApp Group経由で挿入（拡張にはマイクアクセスなし — 文書化済み、回避なし）。
- **FFI**（`avatype-ffi`）: コア上のC ABI + JNIバインディング。
- **CI/CD:** CI（Linux/Windows/macOSでfmt/clippy/テスト、フロントエンドビルド、マニフェスト検証）、デスクトップバンドル（AppImage/DEB/RPM、MSI/NSIS、DMG）、モバイル（cargo-ndk経由APK/AAB、iOSシミュレータ）、SHA256SUMS付きタグ付きリリース、コード品質とセキュリティワークフロー、dependabot、issue/PRテンプレート。
- **ドキュメント:** 二言語README、調査、アーキテクチャ、検証、プラットフォーム、プライバシー、トラブルシューティング; CONTRIBUTING、SECURITY、CODE_OF_CONDUCT、CHANGELOG、LICENSE、NOTICE。

## 実際にテスト済み

| テスト | 証拠 |
|---|---|
| TinyASR fa/en文字起こし、LID、ストリーミング、タイムスタンプ | 統合、Linux x86_64、合成Piper音声、単語単位で完全一致 |
| 実際のダウンロードに対するモデルマニフェストチェックサム | 統合 |
| ダウンロード再開（Range）、短読み再試行、チェックサム拒否、アトミックインストール | ユニット（ローカルHTTPサーバー） |
| 音声モノ/リサンプル/リングバッファ/無音、テキスト辞書/スペーシング/RTL、ストレージ往復 | ユニット（コアテスト8件） |
| TinyASR上流テストスイート | ユニット（32テスト） |
| CLIエンドツーエンド: インストール → doctor → fa/en auto文字起こし | 統合、Linux |
| デスクトップフロントエンドビルド（tsc + vite） | コンパイル済み |
| デスクトップRustシェル`cargo check`＋リリースバイナリ（21 MB） | コンパイル済み、Linux |
| JNI feature付きFFIクレート | コンパイル済み、Linux |
| ワークフローYAMLの妥当性 | パース済み |

## 測定性能（このマシン: Linux x86_64 VM、4 vCPU）

- fa 8.19 s: ファイルパス318 ms（RTF 0.039）; CLIエンドツーエンドはプロセス開始＋モデル読み込み込みで0.78–1.17 s実時間; 最大RSS 96 MB。
- en 6.80 s: ファイルパス383 ms（RTF 0.056）; CLI 0.63–0.67 s; RSS約91 MB。
- ストリーミング一括RTF 0.30–0.39、クリップあたり20–23部分結果。
- LID約105–114 ms、両言語ともp ≈ 0.95。
- モデルパックダウンロード36.6 MB; インストール後41 MB; 読み込み0.3–0.9 s。
- `benchmarks/run.sh`で繰り返せます。

注意: 合成クリーンTTS音声。実マイク精度、騒音環境、長時間録音、スマートフォンの熱は未測定です。

## 未検証 / 未完成

- **GitHubプッシュ:** リポジトリ`4rsh14/avatype`は存在しますが、Muse GitHubコネクタは現在読み取り専用アクセスです（書き込みで403）; まだ何もプッシュされていないため、CIは一度も実行されていません。最初のプッシュがWindows/macOS/Android/iOSの本当のコンパイルゲートになります。
- **Android:** ローカルでは未コンパイル（開発環境にSDK/NDKなし）; Kotlin + Gradle + JNIは文書化されたAPIに対して書かれています。エミュレータと実機（Galaxy A52s）テストは未実施。
- **iOS:** ローカルでは未コンパイル（Xcodeなし）; 未署名シミュレータビルドがCIにあります。署名済みIPAには署名シークレットが必要です。
- **デスクトップ実使用:** マイクキャプチャ、グローバルショートカット、テキスト挿入はArch/Wayland、Windows、macOSでの実機テストが必要です。オーバーレイウィンドウとアプリ別設定は未構築; 設定UIは最小限（言語＋履歴）です。
- **実際のHTTPS経由モデルダウンロード**は開発サンドボックスからは実行されていません（出口プロキシがHTTPクライアントを拒否）; 同じコードパスはローカルサーバー再開テストとシードファイルインストールでカバーされています。
- **HFリビジョン固定:** マニフェストはチェックサムと`main`リビジョンを固定しています; 初回リリース前にコミットSHAに固定してください。
- ブランディングは生成されたプレースホルダーアイコン; スクリーンショットはまだありません。
- ストア公開なし（Play/App Store）— 設計上、明示的な許可と資格情報が必要です。

## ライセンス義務

- 製品全体がGPL-3.0-or-later（TinyASRコード＋モデルが要求）。
- 同梱TinyASRソースはパッケージングフィールド以外未変更; `crates/tinyasr/VENDORED.md`に固定コミットが記録されています。crates.ioの`tinyasr` 0.1.0はAPI v9のため、API v10を同梱しています。
- NOTICEにSilero VAD（MIT）とYODAS v3（CC BY 3.0）の帰属表示があります。依存ライセンスはセキュリティワークフローで確認されます; `cargo license`出力はリリースごとに確認すべきです。


_この翻訳は初期の機械翻訳です。改善への貢献を歓迎します。_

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
