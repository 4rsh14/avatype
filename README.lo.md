# AvaType — ລາວ

AvaType ແມ່ນ**ການພິມດ້ວຍສຽງແບບຟຣີ, ເປີດແຫຼ່ງທີ່ມາ ແລະ ອອບລາຍ** ສຳລັບ Linux, Windows, macOS, Android ແລະ iOS. ມັນໃຊ້ໂມເດລ TinyASR INT4 ຂອງ Telegram: ດາວໂຫລດຄັ້ງດຽວປະມານ 36 MB, ຫຼັງຈາກນັ້ນທຸກຢ່າງເຮັດວຽກໂດຍບໍ່ມີອິນເຕີເນັດ. ບໍ່ມີບັນຊີ, ບໍ່ມີຄລາວ, ບໍ່ມີການຕິດຕາມ — ສຽງຂອງທ່ານບໍ່ເຄີຍອອກຈາກອຸປະກອນຂອງທ່ານ.

## ສະຖານະ

ການພັດທະນາເບື້ອງຕົ້ນ (0.1.0, ຍັງບໍ່ທັນເປີດຕົວ). ເບິ່ງ README ພາສາອັງກິດສຳລັບສະຖານະເຕັມ.

## ສ້າງຈາກແຫຼ່ງທີ່ມາ

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ໃບອະນຸຍາດ

AvaType ຖືກແຈກຢາຍພາຍໃຕ້ GNU General Public License v3.0 ຫຼືໃໝ່ກວ່າ (GPL-3.0-or-later), ເຊັ່ນດຽວກັບ TinyASR ແລະໂມເດລຂອງມັນ.

## ລິ້ງ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ການແປນີ້ແມ່ນແປໂດຍເຄື່ອງ ແລະ ເບື້ອງຕົ້ນ; ການປະກອບສ່ວນເພື່ອປັບປຸງມັນແມ່ນຍິນດີຕ້ອນຮັບ._
