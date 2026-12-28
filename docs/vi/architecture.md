# Kiến trúc (hồ sơ quyết định, 2026-12-28)

## Quyết định

- **Lõi Rust dùng chung** (`crates/`): lớp trừu tượng ASR trên
  TinyASR, trình quản lý mô hình, đường ống âm thanh (lấy mẫu lại/mono/
  bộ đệm vòng), VAD/kết thúc phát ngôn, hậu xử lý văn bản (từ điển,
  khoảng cách dấu câu fa/en), lưu trữ (cài đặt/lịch sử, chỉ cục bộ),
  các trait nền tảng.
- **Vỏ desktop + di động: Tauri 2** với một giao diện React +
  TypeScript duy nhất (fa/en, RTL). Tauri cho các trình cài đặt nhỏ
  (WebView hệ thống), khay hệ thống, phím tắt toàn cục, tự khởi động
  và các plugin clipboard trên desktop, cùng các đích Android/iOS từ
  cùng một cơ sở mã.
- **Các cầu nối gốc (native bridge) ở nơi Tauri không thể tới được**:
  - Android: bàn phím Kotlin `InputMethodService` + dịch vụ tiền cảnh
    (foreground service), gọi lõi Rust qua các binding kiểu JNI/UniFFI.
  - iOS: ứng dụng chứa bằng Swift ghi âm (micro), tiện ích mở rộng bàn
    phím chỉ chèn văn bản được chia sẻ qua một App Group. Không có nỗ
    lực nào nhằm vượt qua việc thiếu quyền truy cập micro đã được ghi
    nhận trong các tiện ích mở rộng bàn phím.
  - Linux Wayland: các phím tắt toàn cục không thể được ứng dụng đăng
    ký; ứng dụng cung cấp điều khiển từ xa qua CLI (`--toggle`,
    `--cancel`, theo kiểu Handy) để người dùng gán một phím tắt của
    compositor (Hyprland/KDE/GNOME) cho nó. X11 dùng plugin phím tắt
    toàn cục. Chèn văn bản: clipboard + dán tổng hợp ở nơi được phép,
    dự phòng chỉ-clipboard, luôn được ghi nhận theo từng phiên.
- **Trình quản lý mô hình**: manifest có phiên bản
  (`models/manifest.json`) với revision Hugging Face được ghim, kích
  thước và SHA-256 cho từng gói, tải có thể tiếp tục, cài đặt nguyên
  tử (tải xuống → xác minh → đổi tên), hủy bỏ, cài đặt thủ công/ngoại
  tuyến. Gói mặc định: `en-fa`. Chỉ các gói runtime `.tzf.gz`, không
  bao giờ dùng checkpoint float32.
- **Giấy phép**: GPL-3.0-or-later cho toàn bộ sản phẩm (mã + mô hình
  TinyASR). NOTICE mang ghi công cho TinyASR, Silero VAD (MIT) và
  YODAS v3 (CC BY 3.0).

## Vì sao không chọn các phương án thay thế

- Electron (OpenWhispr): dấu chân mâu thuẫn với mục tiêu nhẹ gọn.
- Các ứng dụng gốc riêng biệt cho từng nền tảng: năm cơ sở mã, không
  có lõi dùng chung.
- Whisper.cpp: kích thước mô hình (≥148 MB) và câu chuyện tiếng Ba Tư
  yếu hơn một gói fa chuyên dụng 34 MiB; vẫn giữ khả năng dùng sau lớp
  trừu tượng ASR.

## Quy tắc trung thực về nền tảng

- "Được hỗ trợ" có nghĩa là: điểm vào thực tế + tích hợp đã kiểm thử,
  được ghi nhãn là đã biên dịch / kiểm thử đơn vị / kiểm thử tích hợp /
  trình giả lập / thiết bị thật.
- IPA iOS chỉ khi có thông tin xác thực ký; nếu không thì là bản lưu
  trữ mô phỏng/chưa ký, được ghi nhãn như vậy.
- Các giới hạn chèn văn bản và phím tắt trên Wayland được ghi nhận,
  không bị che giấu.

## Thứ tự xây dựng

1. Xác thực TinyASR: build trên Linux x86_64, chuyển ghi các mẫu
   fa+en, đo RAM/độ trễ/RTF.
2. Lõi Rust + trình quản lý mô hình + bằng chứng đọc chính tả qua CLI.
3. Desktop Tauri (Linux trước: Arch là hệ thống của người bảo trì).
4. Ứng dụng Android + IME.
5. Ứng dụng iOS + tiện ích mở rộng bàn phím.
6. Ma trận CI, đóng gói, tự động hóa phát hành, tài liệu fa/en xuyên suốt.

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._
