# AvaType — Монгол

AvaType бол Linux, Windows, macOS, Android болон iOS-д зориулсан үнэгүй, нээлттэй эх сурвалжтай, **офлайн дуу хоолойгоор бичих** програм юм. Энэ нь Telegram-ийн TinyASR INT4 загваруудыг ашигладаг: ойролцоогоор 36 МБ нэг удаагийн татан авалт, дараа нь бүх зүйл интернетгүй ажиллана. Бүртгэл байхгүй, үүл байхгүй, хяналт байхгүй — таны дуу хоолой төхөөрөмжөөс тань хэзээ ч гарахгүй.

## Төлөв

Эрт хөгжүүлэлт (0.1.0, хараахан гараагүй). Бүрэн төлөвийг англи README-ээс үзнэ үү.

## Эх кодоос бүтээх

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лиценз

AvaType нь GNU General Public License v3.0 буюу түүнээс хойших (GPL-3.0-or-later) лицензээр тархаагддаг, TinyASR болон түүний загваруудтай адил.

## Холбоосууд

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Энэ орчуулга нь машин орчуулга бөгөөд анхан шатны; сайжруулахад оруулах хувь нэмрийг урьж байна._
