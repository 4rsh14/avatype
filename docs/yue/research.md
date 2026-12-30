# 研究：現有項目同 TinyASR（2026-12-28）

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

狀態：對公開 README、授權條款、倉庫結構同工作流程列表嘅
原始碼層面檢查。冇執行或者複製任何第三方程式碼。

## 參考項目

| 項目 | 技術棧 | 平台 | ASR | 授權條款 | 佢證明咗啲乜／局限 |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo，流動 + 桌面 + 企業 + CLI | macOS/Windows/Linux、流動裝置 | 本地 Whisper（可選 GPU）或者雲端供應商、AI 清理、術語表同步 | AGPL-3.0 | 完整嘅產品形態已經存在，但範圍（企業、同步、雲端）遠比一個輕量離線工具重。 |
| Handy | Tauri（Rust + React），Nix 打包 | Windows/macOS/Linux 桌面 | Whisper Small/Medium/Turbo/Large + Parakeet V3、Silero VAD | MIT | 最接近嘅桌面 UX 參考：撳住／切換快捷鍵、貼去任何輸入框、CLI 遙控標誌（`--toggle-transcription`、`--cancel`）——即係 Wayland 嘅變通模式。冇流動版，模型有幾百 MB。 |
| OpenWhispr | Electron + React，Expo 流動版 | macOS/Windows/Linux、流動裝置 | 本地 Whisper/Parakeet/CoreML + 雲端 BYOK、會議、講者分離、智能體 | MIT | 功能集同發布矩陣最闊（dmg/exe/AppImage/deb/rpm），但 Electron 嘅體積同雲端／智能體範圍同輕量目標互相矛盾。 |
| JDrechsler/speech-to-text | Tauri（Svelte） | macOS/Windows/Linux 桌面 | 本地 Whisper（148 MB–1.6 GB）或者雲端 BYOK、LLM 重寫、按程式嘅設定 | MIT | 好嘅模式：快捷鍵時載入模型／閒置後卸載、輔助功能被拒時剪貼簿後備、老實嘅「我把聲去咗邊」表格。冇流動版。 |
| TinyASR (dkaraush) | 零依賴 Rust 庫、C API、WASM | 流動／桌面／瀏覽器（聲稱） | INT4 Zipformer/Zapformer、38 個包／75 種語言、串流 + 第二遍、標點、時間戳、Silero VAD、tinylid LID、tinypar 分段 | GPL-3.0-or-later（程式碼**同**模型） | 差異化所在：每個包大約 30–38 MiB，大約 40–46 MB 記憶體。有波斯文包；亦有一個 `en-fa` 合併包。 |

## 由官方來源核實嘅 TinyASR 事實

- Rust crate `tinyasr` 0.1.0，edition 2024，`crate-type = ["rlib", "staticlib"]`，
  特性 `std`（預設）同 `c-api`，**零依賴**。
  原生建置：`cargo build --release --features c-api` →
  `libtinyasr.a`，標頭檔 `include/tinyasr.h`、`include/tinylid.h`。
- SIMD 核心：ARM i8mm/dotprod/NEON，x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX，
  WASM SIMD128。淨係 CPU。
- Hugging Face `TelegramMessenger/TinyASR` 上面嘅模型：`models/*.tzf.gz`
  （38 個包）、`tinylid.bin.gz`（大約 4 MiB，78 種語言）、`tinypar.tpar.gz`
  （大約 700 KB）、`silero_vad.onnx.gz`。`checkpoints/float32/` 下面嘅
  Float32 檢查點絕對唔可以畀最終用戶下載。
- 波斯文：FLEURS WER/CER 5.5/1.9，Common Voice 17 係 11.7/3.1（上游
  基準測試，包大細 34.2 MiB）。英文：FLEURS 7.8/3.4，CV17 13.5/6.6。
  呢啲係上游嘅數字，唔係我哋量度嘅。
- 有一個 `en-fa` 包，所以預設嘅波斯文+英文安裝可以係
  一次過大約 35 MiB 嘅下載，而唔係兩個包。
- 授權條款：庫同模型都係 GPL-3.0-or-later；上游明確要求
  分發者發布程式原始碼。Silero VAD 係 MIT；訓練數據
  YODAS v3 係 CC BY 3.0（需要署名）。

## 呢個項目有乜唔同

1. TinyASR 優先而唔係 Whisper：一個大約 35 MiB 嘅包覆蓋 fa+en，而
   參考項目入面 Whisper 下載係 148 MB–1.6 GB。
2. 冇雲端、冇帳戶、冇 API 密鑰、冇遙測——完全冇，而唔係做一種模式。
3. 波斯文／英文係一等公民：RTL 介面、fa/en 混合聽寫、fa 詞典。
4. 真正嘅 Android IME（InputMethodService）同合規嘅 iOS 設計
   （鍵盤擴充冇咪高峰存取權；錄音喺
   宿主程式入面做，文字由擴充透過 App Group 插入）。
5. 成個產品用 GPL-3.0-or-later，符合 TinyASR 嘅義務，
   而唔係扮係寬鬆授權。

## 需要透過建置去驗證嘅開放問題（唔做假設）

- `tinyasr` 0.1.0 確切嘅 Rust API 形態（串流工作階段類型、音訊
  格式：預期嘅取樣率／聲道、執行緒模型、取消）。
- 呢個 crate 係咪發布咗喺 crates.io，定係必須係固定嘅 git
  依賴；無論邊種都按 commit 固定。
- 模型檔案載入：`.tzf.gz` 串流載入 vs 解壓咗嘅 `.tzf`。
- 喺 Linux ARM64、Windows ARM64、macOS Intel 上面嘅行為（SIMD 後備）。
- iOS 鍵盤擴充嘅記憶體限制 vs 大約 46 MB 嘅模型記憶體：模型
  可能住唔到喺擴充入面；佢必須住喺宿主程式入面。

## 名稱

最初嘅工作名稱「VoxType」同最少三個公開嘅
語音輸入項目撞名（zkwi/VoxType、melody0709/VoxType、prskid1000/voxtype）。
項目喺 2026-12-28 改名做 **AvaType**（آواتایپ）。

_呢篇係初步／機器翻譯，歡迎改善。_
