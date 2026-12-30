# 工程報告——2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0（未發布）嘅老實狀態。證據標籤：
compiled / unit / integration / emulator / physical
（已編譯／單元／整合／模擬器／真機）。

## 已實作

- **研究**咗 Voquill、Handy、OpenWhispr、JDrechsler/speech-to-text
  同 TinyASR 以及佢哋嘅授權條款（`research.md`）。名稱由
  VoxType（同 ≥3 個項目撞名）改做 AvaType。
- **Rust 核心**（`avatype-core`）：固定嘅模型清單、可以續傳、
  經 SHA-256 驗證嘅原子化模型下載（+ 手動離線安裝、
  代理／NO_PROXY 處理）、音訊流水線輔助、fa/en 文字
  規範化、有辨識偏置嘅自訂詞典、本地
  設定／歷史、`AsrEngine` trait + TinyASR 實作，有
  串流工作階段同語言偵測。
- **CLI**（`avatype`）：`download-model`、`transcribe`（fa/en/auto）、
  `doctor`。4.1 MB 二進制檔。
- **桌面**（Tauri 2 + React/TS，fa RTL + en）：咪高峰擷取（cpal）、
  有即時部分結果嘅串流聽寫、自動語言識別、有
  剪貼簿後備嘅插入、系統匣、Alt+Space 全域快捷鍵、
  用嚟 Wayland 嘅 `--toggle`/`--cancel` 單實例遙控、歷史記錄。
- **Android**（Kotlin）：有模型下載同聽寫嘅程式、真正嘅
  IME 語音鍵盤，可以將文字提交去任何輸入框，透過 JNI FFI。
- **iOS**（SwiftUI + UIKit 擴充）：宿主程式錄音同
  轉寫；鍵盤擴充透過 App Group 插入（擴充
  冇咪高峰存取權——已記錄，唔繞過）。
- **FFI**（`avatype-ffi`）：核心之上嘅 C ABI + JNI 綁定。
- **CI/CD：** CI（Linux/Windows/macOS 上面嘅 fmt/clippy/測試、前端
  建置、清單驗證）、桌面安裝包（AppImage/DEB/RPM、
  MSI/NSIS、DMG）、流動版（透過 cargo-ndk 嘅 APK/AAB、iOS 模擬器）、
  有 SHA256SUMS 嘅有標籤發布、程式碼質素同安全
  工作流程、dependabot、issue/PR 範本。
- **文件：** 雙語 README、研究、架構、驗證、
  平台、私隱、故障排除；CONTRIBUTING、SECURITY、
  CODE_OF_CONDUCT、CHANGELOG、LICENSE、NOTICE。

## 真正試過

| 測試 | 證據 |
|---|---|
| TinyASR fa/en 轉寫、LID、串流、時間戳 | integration（整合），Linux x86_64，合成 Piper 語音，逐字正確 |
| 模型清單校驗和 vs 真實下載 | integration（整合） |
| 下載續傳（Range）、短讀重試、校驗和拒絕、原子化安裝 | unit（單元）（本地 HTTP 伺服器） |
| 音訊單聲道／重新取樣／環形緩衝／靜音、文字詞典／間距／RTL、儲存來回 | unit（單元）（8 個核心測試） |
| TinyASR 上游測試套件 | unit（單元）（32 個測試） |
| CLI 端到端：安裝 → doctor → 轉寫 fa/en auto | integration（整合），Linux |
| 桌面前端建置（tsc + vite） | compiled（已編譯） |
| 桌面 Rust 外殼 `cargo check` + 發布二進制檔（21 MB） | compiled（已編譯），Linux |
| 有 JNI 特性嘅 FFI crate | compiled（已編譯），Linux |
| 工作流程 YAML 有效性 | parsed（已解析） |

## 實測效能（呢部機：Linux x86_64 虛擬機，4 vCPU）

- fa 8.19 秒：檔案一遍 318 毫秒（RTF 0.039）；CLI 端到端 0.78–1.17 秒
  牆鐘時間，包括程序啟動 + 模型載入；最大 RSS 96 MB。
- en 6.80 秒：檔案一遍 383 毫秒（RTF 0.056）；CLI 0.63–0.67 秒；RSS 大約 91 MB。
- 串流爆發 RTF 0.30–0.39，每個片段 20–23 個部分結果。
- LID 大約 105–114 毫秒，兩種語言 p ≈ 0.95。
- 模型包下載 36.6 MB；安裝後 41 MB；載入 0.3–0.9 秒。
- 用 `benchmarks/run.sh` 重複。

留意：合成嘅乾淨 TTS 語音。真實咪高峰準確度、嘈吵
環境、長錄音同電話發熱都未量度。

## 未驗證／未完成

- **GitHub 推送：** 倉庫 `4rsh14/avatype` 存在，但 Muse 嘅
  GitHub 連接器而家淨係有唯讀存取（寫入嗰陣 403）；
  未有任何嘢推送咗，所以 CI 從來未行過。第一次推送將會係
  Windows/macOS/Android/iOS 真正嘅編譯關卡。
- **Android：** 未喺本地編譯（開發環境冇 SDK/NDK）；
  Kotlin + Gradle + JNI 係按文件寫明嘅 API 寫嘅。模擬器
  同真機（Galaxy A52s）測試待做。
- **iOS：** 未喺本地編譯（冇 Xcode）；未簽署嘅模擬器建置
  喺 CI 入面。簽署咗嘅 IPA 需要簽署密鑰。
- **桌面真實使用：** 咪高峰擷取、全域快捷鍵同文字
  插入需要喺 Arch/Wayland、Windows 同 macOS 上面做真機測試。
  懸浮視窗同按程式嘅設定未建置；設定介面
  好簡約（語言 + 歷史）。
- **透過真實 HTTPS 嘅模型下載**未由開發
  沙盒入面行使過（出口代理拒絕 HTTP 用戶端）；同一程式碼路徑
  由本地伺服器續傳測試同預置檔案安裝覆蓋。
- **HF 修訂版固定：** 清單固定咗校驗和同 `main`
  修訂版；喺首次發布之前固定去某個 commit SHA。
- 品牌係生成嘅佔位圖示；未有截圖。
- 冇商店發布（Play/App Store）——呢個係設計如此，需要明確
  授權同憑證。

## 授權義務

- 成個產品 GPL-3.0-or-later（TinyASR 程式碼 + 模型要求咁做）。
- 內置嘅 TinyASR 原始碼除咗打包欄位之外冇改過；
  `crates/tinyasr/VENDORED.md` 記錄固定嘅 commit。Crates.io 上面嘅
  `tinyasr` 0.1.0 係 API v9，所以內置 API v10。
- NOTICE 載有 Silero VAD（MIT）同 YODAS v3（CC BY 3.0）
  嘅署名。依賴授權喺安全
  工作流程入面檢查；每次發布都應該審查 `cargo license` 輸出。

_呢篇係初步／機器翻譯，歡迎改善。_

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
