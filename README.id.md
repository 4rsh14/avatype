# AvaType — Bahasa Indonesia

AvaType adalah **pengetikan suara gratis, sumber terbuka, dan offline** untuk Linux, Windows, macOS, Android, dan iOS. Aplikasi ini menggunakan model TinyASR INT4 dari Telegram: unduhan sekali sekitar 36 MB, setelah itu semuanya bekerja tanpa internet. Tanpa akun, tanpa cloud, tanpa pelacakan — suara Anda tidak pernah meninggalkan perangkat Anda.

## Status

Pengembangan awal (0.1.0, belum dirilis). Lihat README bahasa Inggris untuk status lengkap.

## Membangun dari kode sumber

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lisensi

AvaType didistribusikan di bawah GNU General Public License v3.0 atau lebih baru (GPL-3.0-or-later), lisensi yang sama dengan TinyASR dan modelnya.

## Tautan

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Terjemahan ini adalah terjemahan mesin dan masih awal; kontribusi untuk memperbaikinya sangat diterima._
