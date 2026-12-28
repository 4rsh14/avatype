# 平台說明同限制

測試證據會標示：compiled / unit / integration / emulator /
physical（已編譯／單元／整合／模擬器／真機）。一個平台淨係喺有
所聲稱級別嘅證據嗰陣先算「支援」。

## Linux（x86_64 試過；ARM64 透過 CI）

- 桌面程式：Tauri 2 + WebKitGTK。建置依賴（Debian/Ubuntu）：
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`。
  Arch：`webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`。
- X11：全域快捷鍵（Alt+Space）同合成輸入用到。
- Wayland（Hyprland/KDE/GNOME）：合成器控制全域快捷鍵
  同合成輸入。將合成器快捷鍵綁去
  `avatype-desktop --toggle`（單實例會將佢轉發畀
  行緊嘅程式）。文字插入可能後備到剪貼簿 + 貼上；
  有啲合成器連呢樣都限制——轉寫文字會保留可見
  喺程式同歷史記錄入面，方便手動複製。呢個係平台限制，
  會記錄低而唔係繞過。
- 模型：`~/.local/share/avatype/models/`。

## Windows（x86_64 透過 CI；ARM64 計劃中）

- 全域快捷鍵、系統匣、有剪貼簿後備嘅合成輸入。
- 模型：`%LOCALAPPDATA%\AvaType\models\`。
- 嚟自 CI 嘅 MSI + NSIS 安裝包；未設定簽署之前未簽署。

## macOS（Apple Silicon + Intel 透過 CI）

- 全域快捷鍵、選單列系統匣。合成輸入需要
  輔助功能權限；冇佢嗰陣用剪貼簿後備。
- 第一次聽寫嗰陣要求咪高峰權限。
- 模型：`~/Library/Application Support/AvaType/models/`。
- 嚟自 CI 嘅 DMG；淨係喺設定咗簽署密鑰嗰陣先公證。

## Android（ARM64 為主；包含 armv7 + x86_64）

- 原生 Kotlin 程式 + 真正嘅 IME（`InputMethodService`），可以喺
  設定 → 語言同輸入法 → 螢幕鍵盤 入面揀。
- 需要咪高峰權限；模型儲存喺程式私有儲存空間。
- 嚟自 CI 嘅除錯 APK、發布 APK 同 AAB。發布簽署淨係喺有
  keystore 密鑰嗰陣先做；未經明確
  授權唔會發布去 Play 商店。

## iOS / iPadOS（ARM64）

- 鍵盤擴充**冇咪高峰存取權**（Apple 規則）。
  AvaType 唔會繞過呢點：喺宿主程式入面錄音、
  喺裝置上面轉寫，鍵盤擴充由
  共享嘅 App Group 插入文字。包含複製／分享後備。
- 鍵盤需要「允許完全存取」先做到 App Group 交接。
- CI 入面未簽署嘅模擬器建置；簽署咗嘅 IPA 淨係喺有簽署
  密鑰嗰陣先提供。未經明確授權唔會發布去 App Store。

_呢篇係初步／機器翻譯，歡迎改善。_
