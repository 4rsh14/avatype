# AvaType — Bahasa Melayu

AvaType ialah **pengetaipan suara percuma, sumber terbuka dan luar talian** untuk Linux, Windows, macOS, Android dan iOS. Ia menggunakan model TinyASR INT4 Telegram: muat turun sekali sekitar 36 MB, selepas itu semuanya berfungsi tanpa internet. Tiada akaun, tiada awan, tiada penjejakan — suara anda tidak pernah meninggalkan peranti anda.

## Status

Pembangunan awal (0.1.0, belum dikeluarkan). Lihat README bahasa Inggeris untuk status penuh.

## Bina daripada kod sumber

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lesen

AvaType diedarkan di bawah GNU General Public License v3.0 atau lebih baharu (GPL-3.0-or-later), lesen yang sama seperti TinyASR dan modelnya.

## Pautan

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Terjemahan ini ialah terjemahan mesin dan masih awal; sumbangan untuk memperbaikinya amat dialu-alukan._
