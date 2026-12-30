# Nghiên cứu: các dự án hiện có và TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Trạng thái: kiểm tra ở mức mã nguồn đối với các README công khai, giấy
phép, cấu trúc kho lưu trữ và danh sách workflow. Không có mã của bên
thứ ba nào được thực thi hay sao chép.

## Các dự án tham chiếu

| Dự án | Công nghệ (stack) | Nền tảng | ASR | Giấy phép | Điều nó chứng minh / các hạn chế |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, di động + desktop + doanh nghiệp + CLI | macOS/Windows/Linux, di động | Whisper cục bộ (GPU tùy chọn) hoặc các nhà cung cấp đám mây, làm sạch bằng AI, đồng bộ bảng thuật ngữ | AGPL-3.0 | Bề mặt sản phẩm đầy đủ đã tồn tại, nhưng phạm vi (doanh nghiệp, đồng bộ, đám mây) nặng hơn nhiều so với một công cụ ngoại tuyến nhẹ. |
| Handy | Tauri (Rust + React), đóng gói Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Tham chiếu UX desktop gần nhất: phím tắt giữ/bật-tắt, dán vào bất kỳ trường nào, các cờ điều khiển từ xa qua CLI (`--toggle-transcription`, `--cancel`) — mẫu giải pháp thay thế cho Wayland. Không có di động, các mô hình nặng hàng trăm MB. |
| OpenWhispr | Electron + React, Expo cho di động | macOS/Windows/Linux, di động | Whisper/Parakeet/CoreML cục bộ + cloud BYOK, họp, phân tách người nói (diarization), các agent | MIT | Bộ tính năng rộng nhất và ma trận phát hành rộng nhất (dmg/exe/AppImage/deb/rpm), nhưng dấu chân Electron và phạm vi đám mây/agent mâu thuẫn với mục tiêu nhẹ gọn. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper cục bộ (148 MB–1.6 GB) hoặc cloud BYOK, viết lại bằng LLM, hồ sơ theo từng ứng dụng | MIT | Các mẫu hay: tải mô hình khi nhấn phím tắt/gỡ tải sau khi nhàn rỗi, dự phòng qua clipboard khi quyền Accessibility bị từ chối, bảng trung thực "giọng nói của tôi đi đâu". Không có di động. |
| TinyASR (dkaraush) | Thư viện Rust không phụ thuộc (zero-dependency), C API, WASM | Di động/desktop/trình duyệt (theo tuyên bố) | INT4 Zipformer/Zapformer, 38 gói / 75 ngôn ngữ, streaming + lượt thứ hai, dấu câu, dấu thời gian, Silero VAD, nhận dạng ngôn ngữ tinylid, đoạn văn tinypar | GPL-3.0-or-later (mã **và** mô hình) | Điểm khác biệt: ~30–38 MiB mỗi gói, ~40–46 MB RAM. Có gói tiếng Ba Tư; cũng có một gói kết hợp `en-fa`. |

## Các dữ kiện về TinyASR đã xác minh từ các nguồn chính thức

- Crate Rust `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`,
  các tính năng `std` (mặc định) và `c-api`, **không có phụ thuộc nào**.
  Build gốc (native): `cargo build --release --features c-api` →
  `libtinyasr.a`, các header `include/tinyasr.h`, `include/tinylid.h`.
- Các nhân (kernel) SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Chỉ CPU.
- Các mô hình trên Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 gói), `tinylid.bin.gz` (~4 MiB, 78 ngôn ngữ), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Các checkpoint float32 dưới
  `checkpoints/float32/` không bao giờ được người dùng cuối tải xuống.
- Tiếng Ba Tư: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (điểm
  chuẩn phía thượng nguồn, gói 34.2 MiB). Tiếng Anh: 7.8/3.4 FLEURS,
  13.5/6.6 CV17. Đây là các con số phía thượng nguồn, không phải phép
  đo của chúng tôi.
- Có một gói `en-fa`, vì vậy bản cài đặt mặc định tiếng Ba Tư + tiếng
  Anh có thể là một lần tải duy nhất ~35 MiB thay vì hai gói.
- Giấy phép: GPL-3.0-or-later cho thư viện và các mô hình; phía thượng
  nguồn yêu cầu rõ ràng các nhà phân phối phải phát hành mã nguồn ứng
  dụng. Silero VAD thuộc MIT; dữ liệu huấn luyện YODAS v3 thuộc
  CC BY 3.0 (yêu cầu ghi công).

## Dự án này làm khác đi ở điểm nào

1. Ưu tiên TinyASR thay vì Whisper: một gói ~35 MiB bao phủ fa+en, so
   với các lần tải Whisper 148 MB–1.6 GB trong các dự án tham chiếu.
2. Không đám mây, không tài khoản, không khóa API, không telemetry —
   hoàn toàn không, chứ không phải như một chế độ.
3. Tiếng Ba Tư/tiếng Anh hạng nhất: giao diện RTL, đọc chính tả fa/en
   hỗn hợp, từ điển fa.
4. IME Android thực thụ (InputMethodService) và thiết kế iOS tuân thủ
   quy định (các tiện ích mở rộng bàn phím không có quyền truy cập
   micro; việc ghi âm diễn ra trong ứng dụng chứa, văn bản được tiện
   ích mở rộng chèn qua App Group).
5. GPL-3.0-or-later cho toàn bộ sản phẩm, phù hợp với các nghĩa vụ của
   TinyASR thay vì giả vờ có một giấy phép dễ dãi (permissive).

## Các câu hỏi mở cần xác thực bằng cách xây dựng (không giả định)

- Bề mặt API Rust chính xác của `tinyasr` 0.1.0 (kiểu phiên streaming,
  định dạng âm thanh: tần số lấy mẫu/kênh kỳ vọng, mô hình luồng
  (threading), hủy bỏ).
- Liệu crate có được xuất bản trên crates.io hay phải là một phụ thuộc
  git được ghim; dù thế nào cũng ghim theo commit.
- Việc tải tệp mô hình: tải streaming `.tzf.gz` so với `.tzf` đã giải nén.
- Hành vi trên Linux ARM64, Windows ARM64, macOS Intel (các phương án
  dự phòng SIMD).
- Giới hạn bộ nhớ của tiện ích mở rộng bàn phím iOS so với ~46 MB RAM
  của mô hình: mô hình có lẽ không thể nằm trong tiện ích mở rộng; nó
  phải nằm trong ứng dụng chứa.

## Tên gọi

Tên làm việc ban đầu "VoxType" trùng với ít nhất ba dự án nhập liệu
bằng giọng nói công khai (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Dự án đã được đổi tên thành **AvaType**
(آواتایپ) vào ngày 2026-12-28.

_Đây là bản dịch sơ bộ/dịch máy; mọi đóng góp cải thiện đều rất được hoan nghênh._
