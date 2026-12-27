# AvaType — Oʻzbek

AvaType — Linux, Windows, macOS, Android va iOS uchun bepul, ochiq manbali, **oflayn ovoz bilan yozish** ilovasi. U Telegramning TinyASR INT4 modellaridan foydalanadi: taxminan 36 MB bir martalik yuklab olish, keyin hammasi internetsiz ishlaydi. Hisob yoʻq, bulut yoʻq, kuzatuv yoʻq — ovozingiz hech qachon qurilmangizdan chiqmaydi.

## Holat

Erta ishlab chiqish (0.1.0, hali chiqarilmagan). Toʻliq holat uchun inglizcha READMEga qarang.

## Manba kodidan yigʻish

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Litsenziya

AvaType GNU General Public License v3.0 yoki keyingi (GPL-3.0-or-later) litsenziyasi bilan tarqatiladi, TinyASR va uning modellari kabi.

## Havolalar

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Bu tarjima mashina tarjimasi va dastlabki; uni yaxshilashga hissa qoʻshish mamnuniyat bilan qabul qilinadi._
