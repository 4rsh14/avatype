# 架構（決策記錄，2026-12-28）

## 決策

- **共享嘅 Rust 核心**（`crates/`）：TinyASR 之上嘅 ASR 抽象、模型
  管理員、音訊流水線（重新取樣／單聲道／環形緩衝）、VAD／話語結束、
  文字後處理（詞典、fa/en 標點間距）、儲存
  （設定／歷史，淨係本地）、平台 trait。
- **桌面 + 流動外殼：Tauri 2**，配一個 React + TypeScript 介面
  （fa/en，RTL）。Tauri 提供細小嘅安裝包（系統 WebView）、系統匣、
  全域快捷鍵、自動啟動同剪貼簿外掛（桌面），以及
  嚟自同一程式碼庫嘅 Android/iOS 目標。
- **Tauri 去唔到嘅地方用原生橋接**：
  - Android：Kotlin `InputMethodService` 鍵盤 + 前台服務，
    透過 JNI/UniFFI 風格嘅綁定叫 Rust 核心。
  - iOS：Swift 宿主程式負責錄音（咪高峰），鍵盤擴充淨係
    插入透過 App Group 共享嘅文字。唔會嘗試繞過
    文件入面寫明鍵盤擴充冇咪高峰存取權呢個限制。
  - Linux Wayland：程式註冊唔到全域快捷鍵；程式
    暴露 CLI 遙控（`--toggle`、`--cancel`，Handy 風格），等
    用戶將合成器快捷鍵（Hyprland/KDE/GNOME）綁去佢。X11 用
    全域快捷鍵外掛。文字插入：剪貼簿 + 合成貼上
    （喺容許嘅地方）、淨剪貼簿後備，並始終按工作階段類型記錄。
- **模型管理員**：有版本嘅清單（`models/manifest.json`），包含固定嘅
  Hugging Face 修訂版、每個包嘅大細同 SHA-256、可以續傳嘅下載、
  原子化安裝（下載 → 驗證 → 改名）、取消、手動／離線
  安裝。預設包：`en-fa`。淨係用 `.tzf.gz` 執行時包，絕對唔
  用 float32 檢查點。
- **授權條款**：成個產品 GPL-3.0-or-later（TinyASR 程式碼+模型）。
  NOTICE 載有 TinyASR、Silero VAD（MIT）同 YODAS v3（CC BY 3.0）
  嘅署名。

## 點解唔用其他方案

- Electron（OpenWhispr）：體積同輕量目標互相矛盾。
- 每個平台獨立嘅原生程式：五個程式碼庫，冇共享核心。
- Whisper.cpp：模型體積（≥148 MB），而且波斯文方面嘅表現弱過
  專用嘅 34 MiB fa 包；保留喺 ASR 抽象後面做可能選項。

## 平台老實規則

- 「支援」即係：真實嘅入口點 + 試過嘅整合，並標示做
  compiled / unit-tested / integration-tested / emulator / physical device
  （已編譯／單元測試／整合測試／模擬器／真機）。
- iOS IPA 淨係喺有簽署憑證時先提供；唔係嘅話係模擬器／未簽署
  封存檔，並咁樣標示。
- Wayland 嘅插入同快捷鍵限制會記錄低，而唔係隱藏。

## 建置次序

1. 驗證 TinyASR：喺 Linux x86_64 上面建置，轉寫 fa+en 樣本，
   量度記憶體／延遲／RTF。
2. Rust 核心 + 模型管理員 + CLI 聽寫驗證。
3. Tauri 桌面（先 Linux：Arch 係維護者嘅系統）。
4. Android 程式 + IME。
5. iOS 程式 + 鍵盤擴充。
6. CI 矩陣、打包、發布自動化、全程 fa/en 文件。

_呢篇係初步／機器翻譯，歡迎改善。_
