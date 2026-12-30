# ລາຍງານວິສະວະກຳ — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

ສະຖານະທີ່ຊື່ສັດຂອງ AvaType 0.2.0 (ຍັງບໍ່ທັນເປີດຕົວ). ປ້າຍຫຼັກຖານ: compiled / unit / integration / emulator / physical.

## ສິ່ງທີ່ນຳໃຊ້ແລ້ວ

- **ການຄົ້ນຄວ້າ** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text ແລະ TinyASR ພ້ອມໃບອະນຸຍາດ (`docs/en/research.md`). ຊື່ໄດ້ປ່ຽນຈາກ VoxType (ຂັດກັບ ≥3 ໂຄງການ) ເປັນ AvaType.
- **ແກນຫຼັກ Rust** (`avatype-core`): manifest ໂມເດລທີ່ຕຶງໄວ້, ການດາວໂຫລດໂມເດລແບບອະຕອມມິກທີ່ກວດສອບດ້ວຍ SHA-256 ແລະ ສືບຕໍ່ໄດ້ (+ ການຕິດຕັ້ງອອບລາຍດ້ວຍຕົນເອງ, ການຈັດການ proxy/NO_PROXY), ຕົວຊ່ວຍທໍ່ສົ່ງສຽງ, ການເຮັດໃຫ້ຂໍ້ຄວາມ fa/en ເປັນມາດຕະຖານ, ວັດຈະນານຸກົມທີ່ກຳນົດເອງພ້ອມຄວາມລຳອຽງການຮັບຮູ້, ການຕັ້ງຄ່າ/ປະຫວັດໃນທ້ອງຖິ່ນ, ລັກສະນະ `AsrEngine` + ການນຳໃຊ້ TinyASR ພ້ອມເຊດຊັນສະຕຣີມ ແລະ ການກວດຈັບພາສາ.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. ໄຟລ໌ປະຕິບັດການ 4.1 MB.
- **ເດສທັອບ** (Tauri 2 + React/TS, fa RTL + en): ການຈັບໄມກ໌ (cpal), ການພິມດ້ວຍສຽງແບບສະຕຣີມພ້ອມສ່ວນບາງສ່ວນສົດ, ການລະບຸພາສາອັດຕະໂນມັດ, ການແຊກຂໍ້ຄວາມພ້ອມທາງສຳຮອງ clipboard, ຖາດລະບົບ, ປຸ່ມລັດທົ່ວໄປ Alt+Space, ການຄວບຄຸມໄລຍະໄກອິນສະແຕນດ໌ດຽວ `--toggle`/`--cancel` ສຳລັບ Wayland, ປະຫວັດ.
- **Android** (Kotlin): ແອັບພ້ອມການດາວໂຫລດໂມເດລ ແລະ ການພິມດ້ວຍສຽງ, ແປ້ນພິມສຽງ IME ທີ່ແທ້ຈິງທີ່ສົ່ງຂໍ້ຄວາມເຂົ້າໃນທຸກຊ່ອງ, ຜ່ານ JNI FFI.
- **iOS** (SwiftUI + ສ່ວນຂະຫຍາຍ UIKit): ແອັບທີ່ບັນຈຸບັນທຶກ ແລະ ຖອດຂໍ້ຄວາມ; ສ່ວນຂະຫຍາຍແປ້ນພິມແຊກຜ່ານ App Group (ສ່ວນຂະຫຍາຍບໍ່ມີການເຂົ້າເຖິງໄມໂຄຣໂຟນ — ມີເອກະສານໄວ້, ບໍ່ໄດ້ຫຼີກລ່ຽງ).
- **FFI** (`avatype-ffi`): ການເຊື່ອມໂຍງ C ABI + JNI ເທິງແກນຫຼັກ.
- **CI/CD:** CI (fmt/clippy/ການທົດສອບໃນ Linux/Windows/macOS, ການສ້າງສ່ວນໜ້າ, ການກວດສອບ manifest), ຊຸດຕິດຕັ້ງເດສທັອບ (AppImage/DEB/RPM, MSI/NSIS, DMG), ມືຖື (APK/AAB ຜ່ານ cargo-ndk, ເຄື່ອງຈຳລອງ iOS), ການເປີດຕົວທີ່ມີແທັກພ້ອມ SHA256SUMS, ຂະບວນການເຮັດວຽກຄຸນນະພາບໂຄ້ດ ແລະ ຄວາມປອດໄພ, dependabot, ແມ່ແບບ issue/PR.
- **ເອກະສານ:** README ສອງພາສາ, ການຄົ້ນຄວ້າ, ສະຖາປັດຕະຍະກຳ, ການກວດສອບ, ແພລດຟອມ, ຄວາມເປັນສ່ວນຕົວ, ການແກ້ໄຂບັນຫາ; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## ສິ່ງທີ່ທົດສອບແລ້ວຢ່າງແທ້ຈິງ

| ການທົດສອບ | ຫຼັກຖານ |
|---|---|
| ການຖອດຂໍ້ຄວາມ fa/en TinyASR, LID, ການສະຕຣີມ, ເວລາ | integration, Linux x86_64, ສຽງເວົ້າ Piper ສັງເຄາະ, ຖືກຕ້ອງທຸກຄຳ |
| checksum manifest ໂມເດລທຽບກັບການດາວໂຫລດແທ້ | integration |
| ການສືບຕໍ່ການດາວໂຫລດ (Range), ການລອງອີກຄັ້ງເມື່ອອ່ານສັ້ນ, ການປະຕິເສດ checksum, ການຕິດຕັ້ງແບບອະຕອມມິກ | unit (ເຊີບເວີ HTTP ໃນທ້ອງຖິ່ນ) |
| ສຽງ mono/ການເກັບຕົວຢ່າງໃໝ່/ບັບເຟີວົງ/ຄວາມງຽບ, ວັດຈະນານຸກົມຂໍ້ຄວາມ/ການຈັດໄລຍະ/RTL, ການຂຽນ-ອ່ານການເກັບຂໍ້ມູນ | unit (ການທົດສອບແກນຫຼັກ 8 ອັນ) |
| ຊຸດທົດສອບຕົ້ນນ້ຳ TinyASR | unit (32 ການທົດສອບ) |
| CLI ຄົບວົງຈອນ: ຕິດຕັ້ງ → doctor → ຖອດຂໍ້ຄວາມ fa/en auto | integration, Linux |
| ການສ້າງສ່ວນໜ້າເດສທັອບ (tsc + vite) | compiled |
| ເປືອກ Rust ເດສທັອບ `cargo check` + ໄຟລ໌ປະຕິບັດການປ່ອຍ (21 MB) | compiled, Linux |
| crate FFI ພ້ອມຄຸນສົມບັດ JNI | compiled, Linux |
| ຄວາມຖືກຕ້ອງຂອງ YAML ຂະບວນການເຮັດວຽກ | parsed |

## ປະສິດທິພາບທີ່ວັດແທກໄດ້ (ເຄື່ອງນີ້: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: ຮອບໄຟລ໌ 318 ms (RTF 0.039); CLI ຄົບວົງຈອນ 0.78–1.17 s ເວລາຈິງລວມການເລີ່ມຂະບວນການ + ການໂຫລດໂມເດລ; RSS ສູງສຸດ 96 MB.
- en 6.80 s: ຮອບໄຟລ໌ 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF ການສະຕຣີມແບບລະເບີດ 0.30–0.39 ພ້ອມ 20–23 ສ່ວນບາງສ່ວນຕໍ່ຄລິບ.
- LID ~105–114 ms, p ≈ 0.95 ທັງສອງພາສາ.
- ການດາວໂຫລດຊຸດໂມເດລ 36.6 MB; ຕິດຕັ້ງແລ້ວ 41 MB; ໂຫລດ 0.3–0.9 s.
- ເຮັດຊ້ຳດ້ວຍ `benchmarks/run.sh`.

ຂໍ້ຄວນລະວັງ: ສຽງເວົ້າ TTS ສັງເຄາະທີ່ສະອາດ. ຄວາມຖືກຕ້ອງກັບໄມໂຄຣໂຟນແທ້, ສະພາບແວດລ້ອມທີ່ມີສຽງດັງ, ການບັນທຶກຍາວ ແລະ ຄວາມຮ້ອນຂອງໂທລະສັບຍັງບໍ່ໄດ້ວັດແທກ.

## ຍັງບໍ່ໄດ້ກວດສອບ / ບໍ່ຄົບຖ້ວນ

- **ການຊຸກຍູ້ GitHub:** ຄັງເກັບ `4rsh14/avatype` ມີຢູ່ແຕ່ຕົວເຊື່ອມຕໍ່ GitHub ຂອງ Muse ປັດຈຸບັນມີການເຂົ້າເຖິງແບບອ່ານເທົ່ານັ້ນ (403 ໃນການຂຽນ); ຍັງບໍ່ມີຫຍັງຖືກຊຸກຍູ້, ດັ່ງນັ້ນ CI ຈຶ່ງບໍ່ເຄີຍແລ່ນ. ການຊຸກຍູ້ຄັ້ງທຳອິດຈະເປັນປະຕູການຄອມໄພລ໌ແທ້ສຳລັບ Windows/macOS/Android/iOS.
- **Android:** ບໍ່ໄດ້ຄອມໄພລ໌ໃນທ້ອງຖິ່ນ (ບໍ່ມີ SDK/NDK ໃນສະພາບແວດລ້ອມພັດທະນາ); Kotlin + Gradle + JNI ຖືກຂຽນຕາມ API ທີ່ມີເອກະສານ. ການທົດສອບເຄື່ອງຈຳລອງ ແລະ ທາງກາຍະພາບ (Galaxy A52s) ຍັງລໍຖ້າ.
- **iOS:** ບໍ່ໄດ້ຄອມໄພລ໌ໃນທ້ອງຖິ່ນ (ບໍ່ມີ Xcode); ການສ້າງແບບຈຳລອງທີ່ບໍ່ໄດ້ເຊັນແມ່ນຢູ່ໃນ CI. IPA ທີ່ເຊັນແລ້ວຕ້ອງການຄວາມລັບການເຊັນ.
- **ການໃຊ້ເດສທັອບແທ້:** ການຈັບໄມໂຄຣໂຟນ, ປຸ່ມລັດທົ່ວໄປ ແລະ ການແຊກຂໍ້ຄວາມຕ້ອງການການທົດສອບທາງກາຍະພາບໃນ Arch/Wayland, Windows ແລະ macOS. ໜ້າຕ່າງຊ້ອນທັບ ແລະ ການຕັ້ງຄ່າຕໍ່ແອັບຍັງບໍ່ໄດ້ສ້າງ; UI ການຕັ້ງຄ່າມີໜ້ອຍທີ່ສຸດ (ພາສາ + ປະຫວັດ).
- **ການດາວໂຫລດໂມເດລຜ່ານ HTTPS ແທ້** ບໍ່ໄດ້ຖືກໃຊ້ຈາກ sandbox ພັດທະນາ (ພຣັອກຊີຂາອອກປະຕິເສດລູກຄ້າ HTTP); ເສັ້ນທາງໂຄ້ດດຽວກັນຖືກກວມໂດຍການທົດສອບສືບຕໍ່ເຊີບເວີໃນທ້ອງຖິ່ນ ແລະ ການຕິດຕັ້ງໄຟລ໌ທີ່ໃສ່ໄວ້ລ່ວງໜ້າ.
- **ການຕຶງການປັບປຸງ HF:** manifest ຕຶງ checksum ແລະ ການປັບປຸງ `main`; ຕຶງກັບ SHA ຄອມມິດກ່ອນການເປີດຕົວຄັ້ງທຳອິດ.
- ການສ້າງແບຣນແມ່ນໄອຄອນຕົວແທນທີ່ສ້າງຂຶ້ນ; ຍັງບໍ່ມີພາບໜ້າຈໍ.
- ບໍ່ມີການເຜີຍແຜ່ໃນຮ້ານຄ້າ (Play/App Store) — ໂດຍການອອກແບບ, ຕ້ອງການອະນຸຍາດຢ່າງຊັດເຈນ ແລະ ຂໍ້ມູນປະຈຳຕົວ.

## ພັນທະດ້ານໃບອະນຸຍາດ

- ຜະລິດຕະພັນທັງໝົດ GPL-3.0-or-later (ໂຄ້ດ + ໂມເດລ TinyASR ຕ້ອງການມັນ).
- ແຫຼ່ງທີ່ມາ TinyASR ທີ່ vendored ບໍ່ໄດ້ຖືກແກ້ໄຂຍົກເວັ້ນຊ່ອງການຫຸ້ມຫໍ່; `crates/tinyasr/VENDORED.md` ບັນທຶກຄອມມິດທີ່ຕຶງໄວ້. Crates.io `tinyasr` 0.1.0 ແມ່ນ API v9, ດັ່ງນັ້ນຈຶ່ງ vendor API v10.
- NOTICE ມີການໃຫ້ເຄຣດິດ Silero VAD (MIT) ແລະ YODAS v3 (CC BY 3.0). ໃບອະນຸຍາດການເພິ່ງພາຖືກກວດສອບໃນຂະບວນການເຮັດວຽກຄວາມປອດໄພ; ຜົນອອກ `cargo license` ຄວນຖືກກວດສອບຕໍ່ການເປີດຕົວ.

_ການແປນີ້ແມ່ນແປເບື້ອງຕົ້ນ/ໂດຍເຄື່ອງ ແລະ ການປັບປຸງມັນແມ່ນຍິນດີຕ້ອນຮັບ_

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
