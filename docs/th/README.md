# AvaType — ไทย

AvaType คือ**การพิมพ์ด้วยเสียงฟรี โอเพนซอร์ส และออฟไลน์**สำหรับ Linux, Windows, macOS, Android และ iOS ใช้โมเดล TinyASR INT4 ของ Telegram: ดาวน์โหลดครั้งเดียวประมาณ 36 MB หลังจากนั้นทุกอย่างทำงานโดยไม่ต้องใช้อินเทอร์เน็ต ไม่มีบัญชี ไม่มีคลาวด์ ไม่มีการติดตาม — เสียงของคุณจะไม่ออกจากอุปกรณ์ของคุณ

## สถานะ

การพัฒนาในช่วงต้น (0.1.0 ยังไม่เผยแพร่) ดู README ภาษาอังกฤษสำหรับสถานะฉบับเต็ม

## สร้างจากซอร์สโค้ด

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## สัญญาอนุญาต

AvaType เผยแพร่ภายใต้ GNU General Public License v3.0 หรือใหม่กว่า (GPL-3.0-or-later) เช่นเดียวกับ TinyASR และโมเดลของมัน

## ลิงก์

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_คำแปลนี้เป็นการแปลด้วยเครื่องและเป็นฉบับเบื้องต้น ยินดีรับการมีส่วนร่วมเพื่อปรับปรุงให้ดีขึ้น_
