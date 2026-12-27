# AvaType — Հայերեն

AvaType-ը անվճար, բաց կոդով, **օֆլայն ձայնային մուտքագրում** է Linux-ի, Windows-ի, macOS-ի, Android-ի և iOS-ի համար։ Այն օգտագործում է Telegram-ի TinyASR INT4 մոդելները՝ մոտ 36 ՄԲ միանվագ ներբեռնում, որից հետո ամեն ինչ աշխատում է առանց ինտերնետի։ Ոչ հաշիվ, ոչ ամպ, ոչ հետևում — ձեր ձայնը երբեք չի լքում ձեր սարքը։

## Կարգավիճակ

Վաղ մշակում (0.1.0, դեռ չի թողարկվել)։ Լիարժեք կարգավիճակի համար տեսեք անգլերեն README-ն։

## Կառուցում աղբյուրից

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Լիցենզիա

AvaType-ը տարածվում է GNU General Public License v3.0 կամ ավելի նոր (GPL-3.0-or-later) լիցենզիայով, նույնը, ինչ TinyASR-ը և նրա մոդելները։

## Հղումներ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Այս թարգմանությունը մեքենայական է և նախնական. այն բարելավելու ներդրումները ողջունվում են։_
