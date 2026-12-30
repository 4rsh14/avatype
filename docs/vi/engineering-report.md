# Báo cáo kỹ thuật — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Trạng thái trung thực của AvaType 0.2.0 (chưa phát hành). Các nhãn
bằng chứng: đã biên dịch / đơn vị / tích hợp / trình giả lập / thiết
bị thật.

## Đã triển khai

- **Nghiên cứu** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  và TinyASR cùng các giấy phép ([research.md](research.md)). Tên đã
  đổi từ VoxType (trùng với ≥3 dự án) thành AvaType.
- **Lõi Rust** (`avatype-core`): manifest mô hình được ghim, tải mô
  hình nguyên tử, có thể tiếp tục, được xác minh bằng SHA-256 (+ cài
  đặt ngoại tuyến thủ công, xử lý proxy/NO_PROXY), các tiện ích đường
  ống âm thanh, chuẩn hóa văn bản fa/en, từ điển tùy chỉnh với thiên
  lệch nhận dạng, cài đặt/lịch sử cục bộ, trait `AsrEngine` + triển
  khai TinyASR với các phiên streaming và phát hiện ngôn ngữ.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Tệp thực thi 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): thu micro (cpal), đọc
  chính tả streaming với các kết quả từng phần trực tiếp, nhận dạng
  ngôn ngữ tự động, chèn văn bản với dự phòng clipboard, khay hệ
  thống, phím tắt toàn cục Alt+Space, điều khiển từ xa một-thể-hiện
  `--toggle`/`--cancel` cho Wayland, lịch sử.
- **Android** (Kotlin): ứng dụng với tải mô hình và đọc chính tả, bàn
  phím giọng nói IME thực thụ đưa văn bản vào bất kỳ trường nào, qua
  JNI FFI.
- **iOS** (SwiftUI + tiện ích mở rộng UIKit): ứng dụng chứa ghi âm và
  chuyển ghi; tiện ích mở rộng bàn phím chèn qua App Group (các tiện
  ích mở rộng không có quyền truy cập micro — được ghi nhận, không bị
  vượt qua).
- **FFI** (`avatype-ffi`): C ABI + các binding JNI trên lõi.
- **CI/CD:** CI (fmt/clippy/kiểm thử trên Linux/Windows/macOS, build
  frontend, xác thực manifest), các gói desktop (AppImage/DEB/RPM,
  MSI/NSIS, DMG), di động (APK/AAB qua cargo-ndk, mô phỏng iOS), các
  bản phát hành theo thẻ với SHA256SUMS, các workflow chất lượng mã và
  bảo mật, dependabot, các mẫu issue/PR.
- **Tài liệu:** README song ngữ, nghiên cứu, kiến trúc, xác thực, nền
  tảng, quyền riêng tư, xử lý sự cố; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Đã thực sự kiểm thử

| Bài kiểm thử | Bằng chứng |
|---|---|
| Chuyển ghi fa/en của TinyASR, LID, streaming, dấu thời gian | tích hợp, Linux x86_64, giọng Piper tổng hợp, đúng từng từ |
| Các checksum của manifest mô hình so với các lần tải thật | tích hợp |
| Tiếp tục tải (Range), thử lại khi đọc ngắn, từ chối checksum, cài đặt nguyên tử | đơn vị (máy chủ HTTP cục bộ) |
| Âm thanh mono/lấy mẫu lại/bộ đệm vòng/im lặng, từ điển/khoảng cách/RTL của văn bản, vòng lưu trữ | đơn vị (8 kiểm thử lõi) |
| Bộ kiểm thử phía thượng nguồn của TinyASR | đơn vị (32 kiểm thử) |
| CLI đầu-cuối: cài đặt → doctor → chuyển ghi fa/en auto | tích hợp, Linux |
| Build frontend desktop (tsc + vite) | đã biên dịch |
| Vỏ Rust desktop `cargo check` + tệp thực thi phát hành (21 MB) | đã biên dịch, Linux |
| Crate FFI với tính năng JNI | đã biên dịch, Linux |
| Tính hợp lệ YAML của workflow | đã phân tích cú pháp |

## Hiệu năng đã đo (máy này: máy ảo Linux x86_64, 4 vCPU)

- fa 8.19 s: lượt tệp 318 ms (RTF 0.039); CLI đầu-cuối 0.78–1.17 s
  thời gian thực bao gồm khởi động tiến trình + tải mô hình; RSS tối
  đa 96 MB.
- en 6.80 s: lượt tệp 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF streaming theo đợt 0.30–0.39 với 20–23 kết quả từng phần mỗi đoạn.
- LID ~105–114 ms, p ≈ 0.95 cho cả hai ngôn ngữ.
- Tải gói mô hình 36.6 MB; đã cài đặt 41 MB; tải 0.3–0.9 s.
- Lặp lại bằng [`benchmarks/run.sh`](../../benchmarks/run.sh).

Lưu ý: giọng TTS tổng hợp sạch. Độ chính xác với micro thật, môi
trường ồn, các bản ghi dài và nhiệt độ điện thoại chưa được đo.

## Chưa xác minh / chưa hoàn chỉnh

- **Đẩy lên GitHub:** kho lưu trữ `4rsh14/avatype` tồn tại nhưng trình
  kết nối GitHub của Muse hiện chỉ có quyền đọc (403 khi ghi); chưa
  có gì được đẩy lên, vì vậy CI chưa bao giờ chạy. Lần đẩy đầu tiên sẽ
  là cổng biên dịch thực sự cho Windows/macOS/Android/iOS.
- **Android:** chưa biên dịch cục bộ (không có SDK/NDK trong môi trường
  phát triển); Kotlin + Gradle + JNI được viết dựa trên các API đã
  được ghi nhận. Kiểm thử trên trình giả lập và thiết bị thật (Galaxy
  A52s) còn chờ.
- **iOS:** chưa biên dịch cục bộ (không có Xcode); bản build mô phỏng
  chưa ký nằm trong CI. IPA đã ký yêu cầu các bí mật ký.
- **Sử dụng desktop thật:** thu micro, phím tắt toàn cục và chèn văn
  bản cần kiểm thử trên thiết bị thật trên Arch/Wayland, Windows và
  macOS. Cửa sổ lớp phủ (overlay) và cài đặt theo từng ứng dụng chưa
  được xây dựng; giao diện cài đặt còn tối thiểu (ngôn ngữ + lịch sử).
- **Tải mô hình qua HTTPS thật** chưa được thực thi từ sandbox phát
  triển (proxy ra ngoài từ chối máy khách HTTP); cùng đường mã đó được
  bao phủ bởi các kiểm thử tiếp tục tải trên máy chủ cục bộ và các bản
  cài đặt từ tệp đã gieo sẵn.
- **Ghim revision HF:** manifest ghim các checksum và revision `main`;
  hãy ghim vào một SHA commit trước bản phát hành đầu tiên.
- Nhận diện thương hiệu là một biểu tượng giữ chỗ được tạo ra; chưa có
  ảnh chụp màn hình.
- Không xuất bản lên cửa hàng (Play/App Store) — theo thiết kế, cần sự
  cho phép rõ ràng và thông tin xác thực.

## Các nghĩa vụ giấy phép

- Toàn bộ sản phẩm GPL-3.0-or-later (mã + mô hình TinyASR yêu cầu điều đó).
- Mã nguồn TinyASR được vendored không bị sửa đổi ngoại trừ các trường
  đóng gói; [`crates/tinyasr/VENDORED.md`](../../crates/tinyasr/VENDORED.md)
  ghi lại commit được ghim. `tinyasr` 0.1.0 trên crates.io là API v9,
  do đó việc vendoring API v10.
- NOTICE mang ghi công Silero VAD (MIT) và YODAS v3 (CC BY 3.0). Các
  giấy phép phụ thuộc được kiểm tra trong workflow bảo mật; đầu ra
  `cargo license` nên được xem xét cho mỗi bản phát hành.

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._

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
