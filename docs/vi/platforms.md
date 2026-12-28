# Ghi chú nền tảng và các hạn chế

Bằng chứng kiểm thử được ghi nhãn: đã biên dịch / đơn vị / tích hợp /
trình giả lập / thiết bị thật. Một nền tảng chỉ "được hỗ trợ" khi có
bằng chứng ở mức được tuyên bố.

## Linux (x86_64 đã kiểm thử; ARM64 qua CI)

- Ứng dụng desktop: Tauri 2 + WebKitGTK. Các phụ thuộc build
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: phím tắt toàn cục (Alt+Space) và gõ tổng hợp hoạt động.
- Wayland (Hyprland/KDE/GNOME): các compositor kiểm soát phím tắt toàn
  cục và đầu vào tổng hợp. Hãy gán một phím tắt của compositor cho
  `avatype-desktop --toggle` (cơ chế một-thể-hiện duy nhất chuyển tiếp
  nó tới ứng dụng đang chạy). Việc chèn văn bản có thể dự phòng sang
  clipboard + dán; một số compositor hạn chế ngay cả điều đó — bản
  chuyển ghi vẫn hiển thị trong ứng dụng và lịch sử để sao chép thủ
  công. Đây là một giới hạn của nền tảng, được ghi nhận thay vì bị
  vượt qua.
- Các mô hình: `~/.local/share/avatype/models/`.

## Windows (x86_64 qua CI; ARM64 đã lên kế hoạch)

- Phím tắt toàn cục, khay hệ thống, gõ tổng hợp với dự phòng clipboard.
- Các mô hình: `%LOCALAPPDATA%\AvaType\models\`.
- Các gói MSI + NSIS từ CI; chưa ký cho đến khi việc ký được cấu hình.

## macOS (Apple Silicon + Intel qua CI)

- Phím tắt toàn cục, khay trên thanh menu. Gõ tổng hợp yêu cầu quyền
  Accessibility; không có nó, dự phòng clipboard được dùng.
- Quyền micro được yêu cầu ở lần đọc chính tả đầu tiên.
- Các mô hình: `~/Library/Application Support/AvaType/models/`.
- DMG từ CI; công chứng (notarization) chỉ khi các bí mật ký được cấu hình.

## Android (ARM64 chính; armv7 + x86_64 đi kèm)

- Ứng dụng Kotlin gốc + IME thực thụ (`InputMethodService`) có thể
  chọn trong Cài đặt → Ngôn ngữ & nhập liệu → Bàn phím trên màn hình
  (Settings → Languages & input → On-screen keyboard).
- Yêu cầu quyền micro; mô hình được lưu trong bộ nhớ riêng của ứng dụng.
- APK gỡ lỗi (debug), APK phát hành và AAB từ CI. Ký bản phát hành chỉ
  khi có các bí mật keystore; không xuất bản lên Play Store nếu không
  có sự cho phép rõ ràng.

## iOS / iPadOS (ARM64)

- Các tiện ích mở rộng bàn phím **không có quyền truy cập micro** (quy
  định của Apple). AvaType không vượt qua điều này: hãy ghi âm trong
  ứng dụng chứa, chuyển ghi trên thiết bị, và tiện ích mở rộng bàn
  phím chèn văn bản từ App Group dùng chung. Dự phòng sao chép/chia sẻ
  được bao gồm.
- Bàn phím cần "Allow Full Access" cho việc bàn giao qua App Group.
- Các bản build mô phỏng chưa ký trong CI; IPA đã ký chỉ khi có các bí
  mật ký. Không xuất bản lên App Store nếu không có sự cho phép rõ ràng.

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._
