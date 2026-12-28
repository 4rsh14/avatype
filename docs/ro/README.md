# AvaType — Română

AvaType este **tastare vocală gratuită, open source, offline** pentru Linux, Windows, macOS, Android și iOS. Folosește modelele TinyASR INT4 ale Telegram: o descărcare unică de aproximativ 36 MB, apoi totul funcționează fără internet. Fără cont, fără cloud, fără urmărire — vocea ta nu părăsește niciodată dispozitivul.

## Stare

Dezvoltare timpurie (0.1.0, încă nelansat). Vezi README în engleză pentru starea completă.

## Compilare din surse

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licență

AvaType este distribuit sub GNU General Public License v3.0 sau mai nouă (GPL-3.0-or-later), aceeași licență ca TinyASR și modelele sale.

## Legături

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Această traducere este automată și preliminară; contribuțiile pentru îmbunătățirea ei sunt binevenite._
