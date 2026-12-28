# ບັນທຶກແພລດຟອມ ແລະ ຂໍ້ຈຳກັດ

ຫຼັກຖານການທົດສອບຖືກຕິດປ້າຍ: compiled / unit / integration / emulator / physical. ແພລດຟອມຈະຖືກ "ຮອງຮັບ" ກໍຕໍ່ເມື່ອມີຫຼັກຖານໃນລະດັບທີ່ອ້າງ.

## Linux (x86_64 ທົດສອບແລ້ວ; ARM64 ຜ່ານ CI)

- ແອັບເດສທັອບ: Tauri 2 + WebKitGTK. ການເພິ່ງພາການສ້າງ (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: ປຸ່ມລັດທົ່ວໄປ (Alt+Space) ແລະ ການພິມສັງເຄາະເຮັດວຽກ.
- Wayland (Hyprland/KDE/GNOME): compositor ຄວບຄຸມປຸ່ມລັດທົ່ວໄປ ແລະ ການປ້ອນສັງເຄາະ. ຜູກປຸ່ມລັດຂອງ compositor ກັບ `avatype-desktop --toggle` (ອິນສະແຕນດ໌ດຽວຈະສົ່ງຕໍ່ໄປຫາແອັບທີ່ກຳລັງແລ່ນ). ການແຊກຂໍ້ຄວາມອາດຈະຕົກໄປເປັນທາງສຳຮອງ clipboard + ວາງ; compositor ບາງອັນຈຳກັດແມ່ນແຕ່ສິ່ງນັ້ນ — ຂໍ້ຄວາມທີ່ຖອດແລ້ວຍັງຄົງເຫັນໄດ້ໃນແອັບ ແລະ ປະຫວັດສຳລັບການຄັດລອກດ້ວຍຕົນເອງ. ນີ້ແມ່ນຂໍ້ຈຳກັດຂອງແພລດຟອມ, ມີເອກະສານໄວ້ແທນທີ່ຈະຫຼີກລ່ຽງ.
- ໂມເດລ: `~/.local/share/avatype/models/`.

## Windows (x86_64 ຜ່ານ CI; ARM64 ວາງແຜນໄວ້)

- ປຸ່ມລັດທົ່ວໄປ, ຖາດລະບົບ, ການພິມສັງເຄາະພ້ອມທາງສຳຮອງ clipboard.
- ໂມເດລ: `%LOCALAPPDATA%\AvaType\models\`.
- ຊຸດຕິດຕັ້ງ MSI + NSIS ຈາກ CI; ບໍ່ໄດ້ເຊັນຈົນກວ່າການເຊັນຈະຖືກຕັ້ງຄ່າ.

## macOS (Apple Silicon + Intel ຜ່ານ CI)

- ປຸ່ມລັດທົ່ວໄປ, ຖາດແຖບເມນູ. ການພິມສັງເຄາະຕ້ອງການອະນຸຍາດ Accessibility; ໂດຍບໍ່ມີມັນ, ທາງສຳຮອງ clipboard ຈະຖືກໃຊ້.
- ອະນຸຍາດໄມໂຄຣໂຟນຖືກຮ້ອງຂໍໃນການພິມດ້ວຍສຽງຄັ້ງທຳອິດ.
- ໂມເດລ: `~/Library/Application Support/AvaType/models/`.
- DMG ຈາກ CI; ການ notarization ມີພຽງເມື່ອຄວາມລັບການເຊັນຖືກຕັ້ງຄ່າ.

## Android (ARM64 ເປັນຫຼັກ; armv7 + x86_64 ລວມຢູ່)

- ແອັບ Kotlin ພື້ນເມືອງ + IME ທີ່ແທ້ຈິງ (`InputMethodService`) ທີ່ເລືອກໄດ້ໃນ Settings → Languages & input → On-screen keyboard.
- ຕ້ອງການອະນຸຍາດໄມໂຄຣໂຟນ; ໂມເດລຖືກເກັບໄວ້ໃນພື້ນທີ່ເກັບຂໍ້ມູນສ່ວນຕົວຂອງແອັບ.
- APK ດີບັກ, APK ປ່ອຍ ແລະ AAB ຈາກ CI. ການເຊັນປ່ອຍມີພຽງເມື່ອມີຄວາມລັບ keystore; ບໍ່ມີການເຜີຍແຜ່ໃນ Play Store ໂດຍບໍ່ມີອະນຸຍາດຢ່າງຊັດເຈນ.

## iOS / iPadOS (ARM64)

- ສ່ວນຂະຫຍາຍແປ້ນພິມ**ບໍ່ມີການເຂົ້າເຖິງໄມໂຄຣໂຟນ** (ກົດຂອງ Apple). AvaType ບໍ່ຫຼີກລ່ຽງສິ່ງນີ້: ບັນທຶກໃນແອັບທີ່ບັນຈຸ, ຖອດຂໍ້ຄວາມຢູ່ໃນອຸປະກອນ, ແລະ ສ່ວນຂະຫຍາຍແປ້ນພິມແຊກຂໍ້ຄວາມຈາກ App Group ທີ່ໃຊ້ຮ່ວມກັນ. ລວມທາງສຳຮອງຄັດລອກ/ແບ່ງປັນ.
- ແປ້ນພິມຕ້ອງການ "Allow Full Access" ສຳລັບການສົ່ງຕໍ່ App Group.
- ການສ້າງແບບຈຳລອງທີ່ບໍ່ໄດ້ເຊັນໃນ CI; IPA ທີ່ເຊັນແລ້ວມີພຽງເມື່ອມີຄວາມລັບການເຊັນ. ບໍ່ມີການເຜີຍແຜ່ໃນ App Store ໂດຍບໍ່ມີອະນຸຍາດຢ່າງຊັດເຈນ.

_ການແປນີ້ແມ່ນແປເບື້ອງຕົ້ນ/ໂດຍເຄື່ອງ ແລະ ການປັບປຸງມັນແມ່ນຍິນດີຕ້ອນຮັບ_
