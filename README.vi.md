# AvaType — Tiếng Việt

AvaType là **nhập liệu bằng giọng nói miễn phí, mã nguồn mở, ngoại tuyến** cho Linux, Windows, macOS, Android và iOS. Ứng dụng dùng mô hình TinyASR INT4 của Telegram: tải một lần khoảng 36 MB, sau đó mọi thứ hoạt động không cần internet. Không tài khoản, không đám mây, không theo dõi — giọng nói của bạn không bao giờ rời khỏi thiết bị.

## Trạng thái

Đang phát triển sớm (0.1.0, chưa phát hành). Xem README tiếng Anh để biết trạng thái đầy đủ.

## Build từ mã nguồn

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Giấy phép

AvaType được phân phối theo GNU General Public License v3.0 hoặc mới hơn (GPL-3.0-or-later), cùng giấy phép với TinyASR và các mô hình của nó.

## Liên kết

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Bản dịch này là dịch máy và còn sơ bộ; đóng góp để cải thiện rất được hoan nghênh._
