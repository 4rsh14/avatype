<div align="center">

# 🎙️ AvaType

### การพิมพ์ด้วยเสียงแบบออฟไลน์สำหรับ 73 ภาษา — ฟรี โอเพนซอร์ส และเป็นส่วนตัวโดยการออกแบบ

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**ไม่มีบัญชี · ไม่มีคลาวด์ · ไม่มีคีย์ API · ไม่มีค่าสมาชิก · ไม่มีข้อมูลการใช้งาน**

เสียงของคุณจะไม่ออกจากอุปกรณ์ของคุณเลย

</div>

<details>
<summary>🌍 อ่านหน้านี้ในภาษาของคุณ (73 ภาษา)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType คือแอป**การพิมพ์ด้วยเสียงที่เน้นออฟไลน์** ฟรีและโอเพนซอร์ส สำหรับ
Linux, Windows, macOS, Android และ iOS ขับเคลื่อนด้วยโมเดล INT4 ของ
[TinyASR](https://github.com/dkaraush/tinyasr) จาก Telegram เลือกภาษาของคุณ
ดาวน์โหลดแพ็กโมเดลของภาษานั้นเพียงครั้งเดียว (**36.6–46.3 MB** ตรวจสอบด้วย SHA-256)
แล้วพูดเพื่อพิมพ์ได้ทุกที่ — โดยไม่ต้องใช้อินเทอร์เน็ต ไม่ต้องมีบัญชี และไม่มีการติดตาม
ภาษาเปอร์เซียและภาษาอังกฤษอยู่ในแพ็กรวมเดียวและได้รับความสำคัญเป็นอันดับแรก
พร้อมรองรับ RTL อย่างเต็มรูปแบบ

## ✨ จุดเด่น

- **73 ภาษา 38 แพ็กโมเดล** — ตั้งแต่ภาษาเปอร์เซียและอาหรับ ไปจนถึง
  ภาษาญี่ปุ่น ฮินดี ยูเครน และกวางตุ้ง จะดาวน์โหลดเฉพาะแพ็กที่คุณเลือกเท่านั้น
- **ออฟไลน์อย่างแท้จริง** — การรู้จำเสียง การตรวจจับกิจกรรมเสียง
  การระบุภาษา และการแบ่งย่อหน้า ล้วนทำงานบนอุปกรณ์ด้วย CPU
- **เร็วและเล็ก** — วัดได้ประมาณ ~25 เท่าของเวลาจริงบน CPU แล็ปท็อป
  RAM 80–95 MB, CLI ขนาด 4 MB, ไบนารีเดสก์ท็อป 21 MB
- **พูดเพื่อพิมพ์ได้ทั้งระบบ** — ปุ่มลัดส่วนกลางและการแทรกข้อความบนเดสก์ท็อป
  คีย์บอร์ดเสียงจริง (IME) บน Android และขั้นตอนแอป + ส่วนขยายคีย์บอร์ด
  ที่สอดคล้องกับกฎบน iOS
- **ข้อความแบบสด** — ผลลัพธ์บางส่วนแบบสตรีมมิง พร้อมเครื่องหมายวรรคตอน
  การใช้ตัวพิมพ์ใหญ่ การประทับเวลาของคำ และการตรวจจับการจบประโยคพูด
- **เป็นส่วนตัวโดยสถาปัตยกรรม** — ไม่มีข้อมูลการใช้งาน ไม่มีระบบวิเคราะห์
  ไม่มีการอัปโหลดเสียง และโดยค่าเริ่มต้นไม่มีการบันทึกเสียงอย่างถาวร

## 📊 ประสิทธิภาพที่วัดได้

Linux x86_64 เสียงสังเคราะห์ที่สะอาด (ความแม่นยำกับไมโครโฟนจริงยังต้องวัด —
เสียงสังเคราะห์ง่ายกว่า):

| การทดสอบ | ผลลัพธ์ |
|---|---|
| ภาษาเปอร์เซีย คลิป 8.2 วินาที | ถูกต้องทุกคำใน 318 ms (RTF 0.039) การระบุภาษา p = 0.955 |
| ภาษาอังกฤษ คลิป 6.8 วินาที | ถูกต้องทุกคำใน 383 ms (RTF 0.056) |
| การโหลดโมเดล | 0.3–0.9 วินาที |
| RAM สูงสุด (รวม VAD + LID) | 80–95 MB |
| ดาวน์โหลดแพ็กเปอร์เซีย + อังกฤษ | รวม 36.6 MB |

ผลการทดสอบเปรียบเทียบของ TinyASR ต้นทาง (ไม่ใช่ของเรา): ภาษาเปอร์เซีย FLEURS WER 5.5
ภาษาอังกฤษ FLEURS WER 7.8 รายละเอียด:
[การตรวจสอบ TinyASR](tinyasr-validation.md)

## 🖥️ แพลตฟอร์มและสถานะ

อยู่ระหว่างการพัฒนาช่วงต้น (0.2.0 ยังไม่เผยแพร่) หลักฐานการทดสอบระบุไว้
อย่างตรงไปตรงมา — การคอมไพล์ผ่านไม่ใช่สิ่งเดียวกับการทดสอบบนอุปกรณ์จริง

| ส่วนประกอบ | สถานะ |
|---|---|
| การตรวจสอบเอนจิน TinyASR (fa/en) | ✅ วัดบน Linux x86_64 |
| แกน Rust (ตัวจัดการโมเดล เสียง ข้อความ พื้นที่จัดเก็บ) | ✅ การทดสอบหน่วย + การทดสอบรวมระบบ |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ ครบวงจรบน Linux |
| แอปเดสก์ท็อป (Tauri 2, UI โทนมืด fa/en RTL, ตัวเลือกทุกภาษา) | ✅ สร้างใน CI; การทดสอบไมโครโฟน/การแทรกจริงยังค้างอยู่ |
| แอป Android + คีย์บอร์ดเสียง IME | 🟡 โค้ดเสร็จสมบูรณ์ ประตูการคอมไพล์ใน CI |
| แอป iOS + ส่วนขยายคีย์บอร์ด | 🟡 โค้ดเสร็จสมบูรณ์ สร้างสำหรับซิมูเลเตอร์แบบไม่เซ็นชื่อใน CI |
| CI/CD (การทดสอบ แพ็กเกจ APK/AAB การเผยแพร่ตามแท็ก) | ✅ เวิร์กโฟลว์ใช้งานได้ |

ไม่มีการเผยแพร่ไปยัง Google Play หรือ App Store

## 🏗️ วิธีการทำงาน

```mermaid
flowchart LR
    Mic["🎤 ไมโครโฟน<br/>16 kHz โมโน"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>การระบุภาษา"]
    LID --> ASR["TinyASR INT4<br/>สตรีมมิง + รอบสุดท้าย"]
    ASR --> Text["วรรคตอน · การประทับเวลา<br/>พจนานุกรม · การปรับให้เป็นมาตรฐาน"]
    Text --> Out["⌨️ แทรกในแอปใดก็ได้"]
    Models["📦 แพ็กโมเดล 36.6–46.3 MB<br/>ตรึงเวอร์ชัน + SHA-256"] -.-> ASR
```

- **เอนจิน:** TinyASR (รวมมาในโครงการ Apache-2.0) การรู้จำแต่ละครั้งใช้
  เพียงภาษาเดียวเท่านั้น โหมด "auto" จะระบุภาษาก่อน
- **โมเดล:** ดาวน์โหลดครั้งเดียวจาก Hugging Face
  (`TelegramMessenger/TinyASR`) ตรึงไว้ที่คอมมิตหนึ่งใน
  [`models/manifest.json`](../../models/manifest.json) ดาวน์โหลดต่อได้
  ตรวจสอบเช็กซัม และติดตั้งแบบอะตอมมิก รองรับการติดตั้งด้วยตนเอง/ออฟไลน์
  จากไฟล์ในเครื่อง
- **เดสก์ท็อป:** ปุ่มลัดส่วนกลาง (Alt+Space) ในที่ที่แพลตฟอร์มอนุญาต
  ถาดระบบ การแทรกข้อความพร้อมทางเลือกคลิปบอร์ด บน **Wayland** ปุ่มลัด
  ส่วนกลางอยู่ภายใต้การควบคุมของคอมโพซิเตอร์ — ให้ผูกปุ่มลัดของคอมโพซิเตอร์
  กับ `avatype --toggle` แทน
- **Android:** แอปเนทีฟพร้อมคีย์บอร์ดเสียงจริงที่คุณเลือกใน
  การตั้งค่าระบบ ข้อความที่พูดจะถูกใส่ลงในช่องใดก็ได้
- **iOS:** ส่วนขยายคีย์บอร์ดไม่สามารถเข้าถึงไมโครโฟนได้ (ข้อจำกัดของ Apple
  ไม่เคยหลีกเลี่ยง) บันทึกในแอป AvaType ส่วนขยายคีย์บอร์ดจะแทรกข้อความ
  ผ่าน App Group ที่ใช้ร่วมกัน

## 🚀 สร้างจากซอร์สโค้ด

```sh
# แกน + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # แพ็ก fa+en
cargo run --release -p avatype-cli -- download-model de     # แพ็กใดก็ได้จาก 38 แพ็ก
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# เดสก์ท็อป (Linux ต้องมี WebKitGTK ดูหมายเหตุแพลตฟอร์ม)
cd apps/desktop && npm ci && npm run tauri dev
```

Android ต้องใช้ NDK และ `cargo-ndk` ส่วน iOS ต้องใช้ Xcode และ XcodeGen
ดู[สถาปัตยกรรม](architecture.md) และ
[หมายเหตุแพลตฟอร์ม](platforms.md)

## 📚 เอกสาร

เอกสารฉบับเต็มใน**ทั้ง 73 ภาษา** — เปิดภาษาของคุณด้านบน
หรือเริ่มด้วยภาษาอังกฤษ:

- [การวิจัย: โครงการที่เทียบเคียงได้](research.md)
- [สถาปัตยกรรม](architecture.md)
- [การตรวจสอบ TinyASR](tinyasr-validation.md)
- [หมายเหตุแพลตฟอร์มและข้อจำกัด](platforms.md)
- [ความเป็นส่วนตัว](privacy.md)
- [การแก้ปัญหา](troubleshooting.md)
- [รายงานวิศวกรรม](engineering-report.md)

## 🔒 ความเป็นส่วนตัว

ไม่มีบัญชี ไม่มีคลาวด์ ไม่มีคีย์ API ไม่มีข้อมูลการใช้งานหรือระบบวิเคราะห์
ไม่มีการอัปโหลดเสียง ไม่มีการเชื่อมต่อเครือข่ายเบื้องหลัง กิจกรรมเครือข่ายเดียวคือ
การดาวน์โหลดโมเดลครั้งเดียวที่คุณเริ่มเอง ดู[ความเป็นส่วนตัว](privacy.md)

## 📄 สัญญาอนุญาต

Apache-2.0 (ดู [LICENSE](../../LICENSE)) โค้ดและโมเดลของ TinyASR
เป็น Apache-2.0; Silero VAD เป็น MIT; ข้อมูลฝึกของ TinyASR
(YODAS v3) เป็น CC BY 3.0 การระบุแหล่งที่มาฉบับเต็มอยู่ใน [NOTICE](../../NOTICE)

## 🤝 การมีส่วนร่วม

ดู [CONTRIBUTING.md](../../CONTRIBUTING.md) การปรับปรุงคำแปลสำหรับ
ภาษาใดก็ได้ใน 73 ภาษายินดีเป็นอย่างยิ่ง ข้ออ้างเกี่ยวกับแพลตฟอร์มต้องมี
หลักฐานการทดสอบที่ระบุประเภท (คอมไพล์ / หน่วย / รวมระบบ / อีมูเลเตอร์ /
อุปกรณ์จริง)

_คำแปลนี้เป็นการแปลเบื้องต้น/ด้วยเครื่อง และยินดีรับการปรับปรุง_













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
