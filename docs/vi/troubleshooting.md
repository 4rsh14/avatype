# Xử lý sự cố

**Tải mô hình thất bại**
Hãy kiểm tra kết nối và thử lại — các lần tải tiếp tục từ nơi chúng đã
dừng và được xác minh bằng checksum. Đằng sau một proxy, hãy đặt
`HTTPS_PROXY`. Phương án ngoại tuyến: sao chép các tệp `.gz` từ
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` sang một
máy khác và cài đặt chúng cục bộ; các checksum trong
[`models/manifest.json`](../../models/manifest.json) phải khớp.

**`avatype doctor` báo MISSING**
Hãy chạy `avatype download-model`. Thư mục mô hình mà nó in ra là nơi
các tệp phải nằm (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Phím tắt không làm gì trên Linux**
Có lẽ bạn đang dùng Wayland. Hãy gán một phím tắt của compositor cho
`avatype-desktop --toggle`. Trên X11, hãy kiểm tra không có thứ gì
khác chiếm Alt+Space.

**Văn bản không được chèn**
Một số ứng dụng/compositor chặn đầu vào tổng hợp. AvaType dự phòng
sang clipboard + dán; nếu điều đó cũng bị chặn, hãy sao chép từ cửa
sổ ứng dụng hoặc lịch sử. Trên macOS, hãy cấp quyền Accessibility.

**Sai ngôn ngữ ở chế độ auto**
Các đoạn rất ngắn khó nhận dạng. Hãy nói một câu đầy đủ, hoặc chọn rõ
ràng فارسی / English.

**Bàn phím Android không xuất hiện**
Hãy bật AvaType trong Cài đặt → Ngôn ngữ & nhập liệu → Bàn phím trên
màn hình (Settings → Languages & input → On-screen keyboard), rồi
chuyển bàn phím bằng phím quả địa cầu. Hãy mở ứng dụng AvaType một lần
trước để mô hình được tải xuống.

**Bàn phím iOS không thể ghi âm**
Đúng vậy — Apple không cho phép các tiện ích mở rộng bàn phím dùng
micro. Hãy ghi âm trong ứng dụng AvaType, rồi chèn từ bàn phím. Hãy
bật "Allow Full Access" để việc bàn giao hoạt động.

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._
