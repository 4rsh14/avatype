<div align="center">

# 🎙️ AvaType

### 支援 73 種語言嘅離線語音輸入——免費、開源、由設計開始就注重私隱

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**唔使帳戶 · 唔使雲端 · 唔使 API 密鑰 · 唔使訂閱 · 冇遙測**

你把聲永遠唔會離開你部裝置。

</div>

<details>
<summary>🌍 用你嘅語言睇呢一頁（73 種語言）</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType 係一個免費、開源、**離線優先嘅語音輸入**程式，適用於
Linux、Windows、macOS、Android 同 iOS，由 Telegram 嘅
[TinyASR](https://github.com/dkaraush/tinyasr) INT4 模型驅動。揀你嘅
語言，一次過下載佢嘅模型包（**大36.6–46.3 MB**，經 SHA-256 驗證），
跟住就可以喺任何地方聽寫——唔使上網、唔使帳戶、冇追蹤。
波斯文同英文會以一個合併包形式提供，係一等公民，
有完整嘅 RTL（由右至左）支援。

## ✨ 亮點

- **73 種語言，38 個模型包**——由波斯文同阿拉伯文到
  日文、印地文、烏克蘭文同粵語。只會下載你揀嗰個包。
- **真正離線**——辨識、語音活動偵測、語言
  識別同分段，全部喺裝置上面用 CPU 行。
- **又快又細**——喺手提電腦 CPU 上面實測大約係即時速度嘅 25 倍，
  80–95 MB 記憶體、4 MB 嘅 CLI、21 MB 嘅桌面二進制檔。
- **全系統聽寫**——桌面有全域快捷鍵同文字插入，Android 有
  真正嘅語音鍵盤（IME），iOS 有合規嘅
  程式 + 鍵盤擴充流程。
- **即時文字**——串流部分結果，有標點、
  大小寫、字詞時間戳同話輪結束偵測。
- **架構層面嘅私隱**——冇遙測、冇分析、冇音訊
  上載，預設唔會持久保存錄音。

## 📊 實測效能

Linux x86_64，合成嘅乾淨語音（真實咪高峰嘅準確度仲
有待量度——合成語音比較易）：

| 測試 | 結果 |
|---|---|
| 波斯文，8.2 秒片段 | 318 毫秒內逐字正確（RTF 0.039），語言識別 p = 0.955 |
| 英文，6.8 秒片段 | 383 毫秒內逐字正確（RTF 0.056） |
| 模型載入 | 0.3–0.9 秒 |
| 峰值記憶體（含 VAD + LID） | 80–95 MB |
| 波斯文 + 英文包下載 | 總共 36.6 MB |

上游 TinyASR 嘅基準測試（唔係我哋嘅）：波斯文 FLEURS WER 5.5，
英文 FLEURS WER 7.8。詳情：
[TinyASR 驗證](tinyasr-validation.md)。

## 🖥️ 平台同狀態

早期開發階段（0.2.0，未發布）。測試證據會老實
標示——編譯到唔等於喺真機上面試過。

| 部分 | 狀態 |
|---|---|
| TinyASR 引擎驗證（fa/en） | ✅ 喺 Linux x86_64 上面實測 |
| Rust 核心（模型管理員、音訊、文字、儲存） | ✅ 單元 + 整合測試 |
| CLI（`download-model`、`languages`、`transcribe`、`doctor`） | ✅ 喺 Linux 上面端到端測試 |
| 桌面程式（Tauri 2、深色 fa/en RTL 介面、全語言選擇器） | ✅ 喺 CI 入面建置；真實咪高峰／插入測試待做 |
| Android 程式 + 語音 IME 鍵盤 | 🟡 程式碼完成，CI 編譯關卡 |
| iOS 程式 + 鍵盤擴充 | 🟡 程式碼完成，CI 入面未簽署嘅模擬器建置 |
| CI/CD（測試、打包、APK/AAB、有標籤嘅發布） | ✅ 工作流程已上線 |

冇任何嘢發布到 Google Play 或者 App Store。

## 🏗️ 點樣運作

```mermaid
flowchart LR
    Mic["🎤 咪高峰<br/>16 kHz 單聲道"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>語言識別"]
    LID --> ASR["TinyASR INT4<br/>串流 + 最後一遍"]
    ASR --> Text["標點 · 時間戳<br/>詞典 · 規範化"]
    Text --> Out["⌨️ 插入去任何程式"]
    Models["📦 模型包大36.6–46.3 MB<br/>已固定 + SHA-256"] -.-> ASR
```

- **引擎：** TinyASR（內置 vendored，Apache-2.0）。每次
  辨識啱啱一種語言；「auto」（自動）會先行語言識別。
- **模型：** 由 Hugging Face
  （`TelegramMessenger/TinyASR`）一次過下載，喺
  [`models/manifest.json`](../../models/manifest.json) 入面固定到某個 commit，可以續傳、
  經校驗和驗證、原子化安裝。支援由本地檔案
  手動／離線安裝。
- **桌面：** 喺平台容許嘅地方有全域快捷鍵（Alt+Space）、
  系統匣、有剪貼簿後備嘅插入。喺 **Wayland** 上面，全域
  快捷鍵由合成器控制——請改為將合成器快捷鍵綁去
  `avatype --toggle`。
- **Android：** 原生程式加一個可以喺系統設定揀嘅
  真正語音鍵盤；聽寫嘅文字會提交去任何輸入框。
- **iOS：** 鍵盤擴充用唔到咪高峰（Apple 嘅
  限制，絕對唔會繞過）。喺 AvaType 程式入面錄音；鍵盤
  擴充透過共享嘅 App Group 插入文字。

## 🚀 由原始碼建置

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en pack
cargo run --release -p avatype-cli -- download-model de     # any of 38 packs
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK needed on Linux, see platform notes)
cd apps/desktop && npm ci && npm run tauri dev
```

Android 需要 NDK 同 `cargo-ndk`；iOS 需要 Xcode 同 XcodeGen。
睇[架構](architecture.md)同
[平台說明](platforms.md)。

## 📚 文件

**全部 73 種語言**嘅完整文件——打開上面你嘅語言，
或者由粵語開始：

- [研究：可比項目](research.md)
- [架構](architecture.md)
- [TinyASR 驗證](tinyasr-validation.md)
- [平台說明同限制](platforms.md)
- [私隱](privacy.md)
- [故障排除](troubleshooting.md)
- [工程報告](engineering-report.md)

## 🔒 私隱

唔使帳戶、冇雲端、冇 API 密鑰、冇遙測或者分析、冇
音訊上載、冇背景上網。唯一嘅網絡活動係你
啟動嘅一次過模型下載。睇[私隱](privacy.md)。

## 📄 授權條款

Apache-2.0（睇 [LICENSE](../../LICENSE)）。TinyASR 嘅程式碼同模型
係 Apache-2.0；Silero VAD 係 MIT；TinyASR 嘅訓練數據
（YODAS v3）係 CC BY 3.0。完整歸屬睇 [NOTICE](../../NOTICE)。

## 🤝 參與貢獻

睇 [CONTRIBUTING.md](../../CONTRIBUTING.md)。好歡迎改進
73 種語言入面任何一種嘅翻譯；平台方面嘅講法需要
標示測試證據（compiled / unit / integration / emulator /
physical，即已編譯／單元／整合／模擬器／真機）。

_呢篇係初步／機器翻譯，歡迎改善。_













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
