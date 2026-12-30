# รายงานวิศวกรรม — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

สถานะที่ซื่อสัตย์ของ AvaType 0.2.0 (ยังไม่เผยแพร่) ป้ายหลักฐาน:
คอมไพล์ / หน่วย / รวมระบบ / อีมูเลเตอร์ / อุปกรณ์จริง

## ที่ทำเสร็จแล้ว

- **การวิจัย** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  และ TinyASR พร้อมสัญญาอนุญาต (`docs/en/research.md`) ชื่อเปลี่ยนจาก
  VoxType (ชนกับโครงการ ≥3 โครงการ) เป็น AvaType
- **แกน Rust** (`avatype-core`): รายการโมเดลที่ตรึงไว้ การดาวน์โหลดโมเดล
  แบบอะตอมมิกที่ตรวจสอบ SHA-256 และต่อได้ (+ การติดตั้งออฟไลน์ด้วยตนเอง
  การจัดการพร็อกซี/NO_PROXY) ตัวช่วยไปป์ไลน์เสียง การปรับข้อความ fa/en
  ให้เป็นมาตรฐาน พจนานุกรมกำหนดเองพร้อมการโน้มเอียงการรู้จำ การตั้งค่า/ประวัติ
  ในเครื่อง เทรต `AsrEngine` + การใช้งาน TinyASR พร้อม
  เซสชันสตรีมมิงและการตรวจจับภาษา
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor` ไบนารี 4.1 MB
- **เดสก์ท็อป** (Tauri 2 + React/TS, fa RTL + en): การจับเสียงไมโครโฟน (cpal)
  การพูดแบบสตรีมมิงพร้อมผลบางส่วนสด การระบุภาษาอัตโนมัติ การแทรก
  พร้อมทางเลือกคลิปบอร์ด ถาดระบบ ปุ่มลัดส่วนกลาง Alt+Space
  รีโมตอินสแตนซ์เดียว `--toggle`/`--cancel` สำหรับ Wayland ประวัติ
- **Android** (Kotlin): แอปพร้อมการดาวน์โหลดโมเดลและการพูด
  คีย์บอร์ดเสียง IME จริงที่ใส่ข้อความลงในช่องใดก็ได้ ผ่าน JNI FFI
- **iOS** (SwiftUI + ส่วนขยาย UIKit): แอปหลักบันทึกและ
  ถอดเสียง ส่วนขยายคีย์บอร์ดแทรกผ่าน App Group (ส่วนขยาย
  ไม่มีสิทธิ์เข้าถึงไมโครโฟน — มีเอกสารระบุ ไม่หลีกเลี่ยง)
- **FFI** (`avatype-ffi`): C ABI + การผูก JNI เหนือแกน
- **CI/CD:** CI (fmt/clippy/การทดสอบบน Linux/Windows/macOS การสร้าง
  ส่วนหน้า การตรวจสอบรายการ) แพ็กเกจเดสก์ท็อป (AppImage/DEB/RPM,
  MSI/NSIS, DMG) มือถือ (APK/AAB ผ่าน cargo-ndk ซิมูเลเตอร์ iOS)
  การเผยแพร่ตามแท็กพร้อม SHA256SUMS เวิร์กโฟลว์คุณภาพโค้ดและความปลอดภัย
  dependabot เทมเพลตปัญหา/PR
- **เอกสาร:** README สองภาษา การวิจัย สถาปัตยกรรม การตรวจสอบ
  แพลตฟอร์ม ความเป็นส่วนตัว การแก้ปัญหา; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE

## ที่ทดสอบจริง

| การทดสอบ | หลักฐาน |
|---|---|
| การถอดเสียง fa/en ของ TinyASR, LID, สตรีมมิง, การประทับเวลา | รวมระบบ, Linux x86_64, เสียงสังเคราะห์ Piper, ถูกต้องทุกคำ |
| เช็กซัมรายการโมเดลเทียบกับการดาวน์โหลดจริง | รวมระบบ |
| การดาวน์โหลดต่อ (Range) การลองซ้ำเมื่ออ่านสั้น การปฏิเสธเช็กซัม การติดตั้งอะตอมมิก | หน่วย (เซิร์ฟเวอร์ HTTP ในเครื่อง) |
| เสียงโมโน/สุ่มตัวอย่างใหม่/บัฟเฟอร์วงแหวน/ความเงียบ พจนานุกรมข้อความ/การเว้นวรรค/RTL การไปกลับพื้นที่จัดเก็บ | หน่วย (การทดสอบแกน 8 รายการ) |
| ชุดทดสอบต้นทาง TinyASR | หน่วย (32 การทดสอบ) |
| CLI ครบวงจร: ติดตั้ง → doctor → ถอดเสียง fa/en auto | รวมระบบ, Linux |
| การสร้างส่วนหน้าเดสก์ท็อป (tsc + vite) | คอมไพล์ |
| เชลล์ Rust เดสก์ท็อป `cargo check` + ไบนารีเผยแพร่ (21 MB) | คอมไพล์, Linux |
| เครต FFI พร้อมคุณสมบัติ JNI | คอมไพล์, Linux |
| ความถูกต้อง YAML ของเวิร์กโฟลว์ | แยกวิเคราะห์แล้ว |

## ประสิทธิภาพที่วัดได้ (เครื่องนี้: Linux x86_64 VM, 4 vCPU)

- fa 8.19 วินาที: รอบไฟล์ 318 ms (RTF 0.039); CLI ครบวงจร 0.78–1.17 วินาที
  เวลาจริงรวมการเริ่มกระบวนการ + การโหลดโมเดล; RSS สูงสุด 96 MB
- en 6.80 วินาที: รอบไฟล์ 383 ms (RTF 0.056); CLI 0.63–0.67 วินาที; RSS ~91 MB
- RTF สตรีมมิงแบบระเบิด 0.30–0.39 พร้อมผลบางส่วน 20–23 ครั้งต่อคลิป
- LID ~105–114 ms, p ≈ 0.95 ทั้งสองภาษา
- ดาวน์โหลดแพ็กโมเดล 36.6 MB; ติดตั้งแล้ว 41 MB; โหลด 0.3–0.9 วินาที
- ทำซ้ำด้วย `benchmarks/run.sh`

ข้อควรระวัง: เสียง TTS สังเคราะห์สะอาด ความแม่นยำไมโครโฟนจริง สภาพแวดล้อม
ที่มีเสียงรบกวน การบันทึกยาว และความร้อนของโทรศัพท์ยังไม่ได้วัด

## ยังไม่ตรวจสอบ / ไม่สมบูรณ์

- **การพุช GitHub:** ที่เก็บ `4rsh14/avatype` มีอยู่แต่ตัวเชื่อมต่อ GitHub
  ของ Muse ปัจจุบันมีสิทธิ์อ่านอย่างเดียว (403 เมื่อเขียน)
  ยังไม่มีการพุช ดังนั้น CI ยังไม่เคยทำงาน การพุชครั้งแรกจะเป็น
  ประตูการคอมไพล์จริงสำหรับ Windows/macOS/Android/iOS
- **Android:** ไม่ได้คอมไพล์ในเครื่อง (ไม่มี SDK/NDK ในสภาพแวดล้อมพัฒนา)
  Kotlin + Gradle + JNI เขียนตาม API ที่มีเอกสาร การทดสอบอีมูเลเตอร์
  และอุปกรณ์จริง (Galaxy A52s) ยังค้างอยู่
- **iOS:** ไม่ได้คอมไพล์ในเครื่อง (ไม่มี Xcode) การสร้างซิมูเลเตอร์
  แบบไม่เซ็นชื่ออยู่ใน CI IPA ที่เซ็นชื่อต้องใช้ความลับการเซ็นชื่อ
- **การใช้งานเดสก์ท็อปจริง:** การจับเสียงไมโครโฟน ปุ่มลัดส่วนกลาง และการแทรก
  ข้อความต้องทดสอบบนอุปกรณ์จริงบน Arch/Wayland, Windows และ macOS
  หน้าต่างซ้อนทับและการตั้งค่าต่อแอปยังไม่สร้าง UI การตั้งค่า
  มีน้อย (ภาษา + ประวัติ)
- **การดาวน์โหลดโมเดลผ่าน HTTPS จริง** ไม่ได้ทดลองจากแซนด์บ็อกซ์พัฒนา
  (พร็อกซีขาออกปฏิเสธไคลเอนต์ HTTP) เส้นทางโค้ดเดียวกัน
  ครอบคลุมโดยการทดสอบต่อในเซิร์ฟเวอร์เครื่องและการติดตั้งไฟล์ที่เตรียมไว้
- **การตรึงรีวิชัน HF:** รายการตรึงเช็กซัมและรีวิชัน `main`
  ตรึงที่ SHA คอมมิตก่อนการเผยแพร่ครั้งแรก
- แบรนด์เป็นไอคอนตัวยึดที่สร้างขึ้น ยังไม่มีภาพหน้าจอ
- ไม่มีการเผยแพร่ร้านค้า (Play/App Store) — โดยการออกแบบ ต้องมีการอนุญาต
  อย่างชัดเจนและข้อมูลรับรอง

## ภาระผูกพันด้านสัญญาอนุญาต

- ผลิตภัณฑ์ทั้งหมด GPL-3.0-or-later (โค้ด + โมเดล TinyASR กำหนด)
- ซอร์ส TinyASR ที่รวมมาไม่ถูกแก้ไขยกเว้นฟิลด์การแพ็กเกจ
  `crates/tinyasr/VENDORED.md` บันทึกคอมมิตที่ตรึงไว้ Crates.io
  `tinyasr` 0.1.0 เป็น API v9 จึงรวม API v10 มาเอง
- NOTICE มีการระบุแหล่งที่มา Silero VAD (MIT) และ YODAS v3 (CC BY 3.0)
  สัญญาอนุญาต dependency ตรวจสอบในเวิร์กโฟลว์ความปลอดภัย
  ผลลัพธ์ `cargo license` ควรตรวจสอบทุกการเผยแพร่

_คำแปลนี้เป็นการแปลเบื้องต้น/ด้วยเครื่อง และยินดีรับการปรับปรุง_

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
