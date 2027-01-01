<div align="center">

# 🎙️ AvaType

### Nhập liệu bằng giọng nói ngoại tuyến cho 73 ngôn ngữ — miễn phí, mã nguồn mở, riêng tư ngay từ thiết kế

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Không tài khoản · Không đám mây · Không khóa API · Không đăng ký thuê bao · Không đo lường từ xa (telemetry)**

Giọng nói của bạn không bao giờ rời khỏi thiết bị của bạn.

</div>

<details>
<summary>🌍 Đọc trang này bằng ngôn ngữ của bạn (73 ngôn ngữ)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../en/README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType là ứng dụng **nhập liệu bằng giọng nói ưu tiên ngoại tuyến**
(offline-first), miễn phí và mã nguồn mở, dành cho Linux, Windows,
macOS, Android và iOS, được hỗ trợ bởi các mô hình INT4
[TinyASR](https://github.com/dkaraush/tinyasr) của Telegram. Hãy chọn
ngôn ngữ của bạn, tải gói mô hình của ngôn ngữ đó một lần duy nhất
(**36.6–46.3 MB**, đã xác minh bằng SHA-256), rồi đọc chính tả ở bất cứ đâu —
không cần internet, không tài khoản và không bị theo dõi. Tiếng Ba Tư
và tiếng Anh được đóng gói chung trong một gói kết hợp duy nhất và là
hai ngôn ngữ hạng nhất, với hỗ trợ RTL (viết từ phải sang trái) đầy đủ.

## ✨ Điểm nổi bật

- **73 ngôn ngữ, 38 gói mô hình** — từ tiếng Ba Tư và tiếng Ả Rập đến
  tiếng Nhật, tiếng Hindi, tiếng Ukraina và tiếng Quảng Đông. Chỉ gói
  bạn chọn mới được tải xuống.
- **Thực sự ngoại tuyến** — nhận dạng giọng nói, phát hiện hoạt động
  giọng nói (voice activity detection), nhận dạng ngôn ngữ và chia
  đoạn văn đều chạy trên thiết bị, trên CPU.
- **Nhanh và nhỏ gọn** — đo được nhanh gấp ~25 lần thời gian thực trên
  CPU máy tính xách tay, 80–95 MB RAM, CLI 4 MB, tệp thực thi desktop
  21 MB.
- **Đọc chính tả trên toàn hệ thống** — phím tắt toàn cục và chèn văn
  bản trên desktop, bàn phím giọng nói thực thụ (IME) trên Android,
  cùng quy trình ứng dụng + tiện ích mở rộng bàn phím tuân thủ quy
  định trên iOS.
- **Văn bản trực tiếp** — kết quả từng phần theo luồng (streaming) kèm
  dấu câu, viết hoa, dấu thời gian theo từng từ và phát hiện kết thúc
  lượt nói.
- **Riêng tư theo kiến trúc** — không telemetry, không phân tích
  (analytics), không tải âm thanh lên, mặc định không lưu bản ghi lâu dài.

## 📊 Hiệu năng đã đo

Linux x86_64, giọng nói tổng hợp sạch (độ chính xác với micro thật vẫn
còn phải đo — giọng tổng hợp dễ nhận dạng hơn):

| Bài kiểm tra | Kết quả |
|---|---|
| Tiếng Ba Tư, đoạn 8.2 s | đúng từng từ trong 318 ms (RTF 0.039), nhận dạng ngôn ngữ p = 0.955 |
| Tiếng Anh, đoạn 6.8 s | đúng từng từ trong 383 ms (RTF 0.056) |
| Tải mô hình | 0.3–0.9 s |
| RAM đỉnh (gồm VAD + LID) | 80–95 MB |
| Tải gói tiếng Ba Tư + tiếng Anh | tổng cộng 36.6 MB |

Điểm chuẩn của TinyASR phía thượng nguồn (không phải của chúng tôi):
tiếng Ba Tư FLEURS WER 5.5, tiếng Anh FLEURS WER 7.8. Chi tiết:
[Xác thực TinyASR](tinyasr-validation.md).

## 🖥️ Nền tảng & trạng thái

Đang phát triển ở giai đoạn đầu (0.2.0, chưa phát hành). Bằng chứng
kiểm thử được ghi nhãn trung thực — biên dịch được không đồng nghĩa
với đã kiểm thử trên thiết bị thật.

| Thành phần | Trạng thái |
|---|---|
| Xác thực công cụ TinyASR (fa/en) | ✅ đã đo trên Linux x86_64 |
| Lõi Rust (trình quản lý mô hình, âm thanh, văn bản, lưu trữ) | ✅ kiểm thử đơn vị + tích hợp |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ đầu-cuối trên Linux |
| Ứng dụng desktop (Tauri 2, giao diện tối fa/en RTL, bộ chọn mọi ngôn ngữ) | ✅ build được trong CI; kiểm thử micro/chèn văn bản thật còn chờ |
| Ứng dụng Android + bàn phím IME giọng nói | 🟡 mã đã hoàn chỉnh, cổng biên dịch CI |
| Ứng dụng iOS + tiện ích mở rộng bàn phím | 🟡 mã đã hoàn chỉnh, bản build mô phỏng chưa ký trong CI |
| CI/CD (kiểm thử, gói bundle, APK/AAB, phát hành theo thẻ) | ✅ các workflow đã hoạt động |

Chưa có gì được xuất bản lên Google Play hay App Store.

## 🏗️ Cách hoạt động

```mermaid
flowchart LR
    Mic["🎤 Micro<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>nhận dạng ngôn ngữ"]
    LID --> ASR["TinyASR INT4<br/>streaming + lượt cuối"]
    ASR --> Text["Dấu câu · dấu thời gian<br/>từ điển · chuẩn hóa"]
    Text --> Out["⌨️ Chèn vào bất kỳ ứng dụng nào"]
    Models["📦 Gói mô hình 36.6–46.3 MB<br/>đã ghim + SHA-256"] -.-> ASR
```

- **Công cụ:** TinyASR (được vendored, Apache-2.0). Mỗi lần nhận
  dạng chỉ có đúng một ngôn ngữ; chế độ "auto" chạy nhận dạng ngôn ngữ
  trước.
- **Mô hình:** được tải một lần từ Hugging Face
  (`TelegramMessenger/TinyASR`), ghim vào một commit trong
  [`models/manifest.json`](../../models/manifest.json), có thể tiếp
  tục tải khi bị gián đoạn, được xác minh bằng checksum và cài đặt
  nguyên tử (atomic). Việc cài đặt thủ công/ngoại tuyến từ các tệp cục
  bộ cũng được hỗ trợ.
- **Desktop:** phím tắt toàn cục (Alt+Space) ở nơi nền tảng cho phép,
  khay hệ thống (tray), chèn văn bản với phương án dự phòng qua
  clipboard. Trên **Wayland**, phím tắt toàn cục do compositor kiểm
  soát — thay vào đó hãy gán một phím tắt của compositor cho
  `avatype --toggle`.
- **Android:** ứng dụng gốc cộng với một bàn phím giọng nói thực thụ mà
  bạn chọn trong cài đặt hệ thống; văn bản đọc chính tả được đưa vào
  bất kỳ trường nhập nào.
- **iOS:** các tiện ích mở rộng bàn phím không thể truy cập micro (hạn
  chế của Apple, không bao giờ bị vượt qua). Hãy ghi âm trong ứng dụng
  AvaType; tiện ích mở rộng bàn phím chèn văn bản qua App Group dùng
  chung.

## 🚀 Build từ mã nguồn

```sh
# Lõi + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # gói fa+en
cargo run --release -p avatype-cli -- download-model de     # bất kỳ gói nào trong 38 gói
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (cần WebKitGTK trên Linux, xem ghi chú nền tảng)
cd apps/desktop && npm ci && npm run tauri dev
```

Android cần NDK và `cargo-ndk`; iOS cần Xcode và XcodeGen.
Xem [kiến trúc](architecture.md) và
[ghi chú nền tảng](platforms.md).

## 📚 Tài liệu

Tài liệu đầy đủ bằng **cả 73 ngôn ngữ** — hãy mở ngôn ngữ của bạn ở
trên, hoặc bắt đầu với [tiếng Anh ở thư mục gốc](../../README.md):

- [Nghiên cứu: các dự án tương tự](research.md)
- [Kiến trúc](architecture.md)
- [Xác thực TinyASR](tinyasr-validation.md)
- [Ghi chú nền tảng và các hạn chế](platforms.md)
- [Quyền riêng tư](privacy.md)
- [Xử lý sự cố](troubleshooting.md)
- [Báo cáo kỹ thuật](engineering-report.md)

## 🔒 Quyền riêng tư

Không tài khoản, không đám mây, không khóa API, không telemetry hay
phân tích, không tải âm thanh lên, không kết nối mạng nền. Hoạt động
mạng duy nhất là lần tải mô hình một lần do bạn khởi đầu. Xem
[quyền riêng tư](privacy.md).

## 📄 Giấy phép

Apache-2.0 (xem [LICENSE](../../LICENSE)). Mã và mô hình
TinyASR thuộc Apache-2.0; Silero VAD thuộc MIT; dữ liệu huấn
luyện của TinyASR (YODAS v3) thuộc CC BY 3.0. Ghi công đầy đủ trong
[NOTICE](../../NOTICE).

## 🤝 Đóng góp

Xem [CONTRIBUTING.md](../../CONTRIBUTING.md). Mọi cải thiện bản dịch
cho bất kỳ ngôn ngữ nào trong 73 ngôn ngữ đều rất được hoan nghênh;
các tuyên bố về nền tảng cần bằng chứng kiểm thử có ghi nhãn (đã biên
dịch / đơn vị / tích hợp / trình giả lập / thiết bị thật).

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._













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
