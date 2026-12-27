# AvaType — Svenska

AvaType är gratis, öppen källkod, **offline röstskrivning** för Linux, Windows, macOS, Android och iOS. Den använder Telegrams TinyASR INT4-modeller: en engångsnedladdning på cirka 36 MB, sedan fungerar allt utan internet. Inget konto, inget moln, ingen spårning — din röst lämnar aldrig din enhet.

## Status

Tidig utveckling (0.1.0, ännu inte släppt). Se den engelska README för full status.

## Bygg från källkod

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licens

AvaType distribueras under GNU General Public License v3.0 eller senare (GPL-3.0-or-later), samma licens som TinyASR och dess modeller.

## Länkar

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Den här översättningen är maskinöversatt och preliminär; bidrag för att förbättra den är mycket välkomna._
