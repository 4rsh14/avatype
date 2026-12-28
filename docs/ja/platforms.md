# プラットフォーム注記と制限

テスト証拠にはラベルが付きます: コンパイル済み / ユニット / 統合 / エミュレータ / 実機。プラットフォームが「対応」と言えるのは、主張するレベルの証拠がある場合だけです。

## Linux（x86_64テスト済み; ARM64はCI経由）

- デスクトップアプリ: Tauri 2 + WebKitGTK。ビルド依存（Debian/Ubuntu）: `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`。Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`。
- X11: グローバルショートカット（Alt+Space）と合成タイピングが動作します。
- Wayland（Hyprland/KDE/GNOME）: コンポジタがグローバルショートカットと合成入力を管理します。コンポジタのショートカットを`avatype-desktop --toggle`に割り当ててください（単一インスタンスが実行中アプリに転送します）。テキスト挿入はクリップボード＋貼り付けにフォールバックする場合があり、一部のコンポジタはそれさえ制限します — 文字起こしは手動コピー用にアプリと履歴に表示されたままです。これはプラットフォームの制限で、回避せず文書化しています。
- モデル: `~/.local/share/avatype/models/`。

## Windows（x86_64はCI経由; ARM64計画中）

- グローバルショートカット、トレイ、クリップボードフォールバック付き合成タイピング。
- モデル: `%LOCALAPPDATA%\AvaType\models\`。
- CIからMSI + NSISバンドル; 署名が設定されるまで未署名です。

## macOS（Apple Silicon + Intel、CI経由）

- グローバルショートカット、メニューバートレイ。合成タイピングにはAccessibility権限が必要です; なければクリップボードフォールバックを使います。
- マイク権限は最初の音声入力時に要求されます。
- モデル: `~/Library/Application Support/AvaType/models/`。
- CIからDMG; 公証は署名シークレットが設定された場合のみです。

## Android（ARM64が主; armv7 + x86_64含む）

- ネイティブKotlinアプリ＋本物のIME（`InputMethodService`）、設定 → 言語と入力 → 画面キーボードで選択可能。
- マイク権限が必要; モデルはアプリ専用ストレージに保存されます。
- CIからデバッグAPK、リリースAPK、AAB。リリース署名はキーストアシークレットがある場合のみ; 明示的な許可なしにPlay Storeへ公開しません。

## iOS / iPadOS（ARM64）

- キーボード拡張には**マイクアクセスがありません**（Appleのルール）。AvaTypeはこれを回避しません: 含有アプリで録音し、デバイス上で文字起こしし、キーボード拡張が共有App Groupからテキストを挿入します。コピー/共有フォールバック付き。
- キーボードにはApp Group引き渡しのために「フルアクセスを許可」が必要です。
- CIでは未署名シミュレータビルド; 署名済みIPAは署名シークレットがある場合のみ。明示的な許可なしにApp Storeへ公開しません。


_この翻訳は初期の機械翻訳です。改善への貢献を歓迎します。_
