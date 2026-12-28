# AvaType — Slovenčina

AvaType je bezplatné, open-source **hlasové písanie fungujúce offline** pre Linux, Windows, macOS, Android a iOS. Používa modely TinyASR INT4 od Telegramu: jednorazové stiahnutie asi 36 MB a potom všetko funguje bez internetu. Žiadny účet, žiadny cloud, žiadne sledovanie — váš hlas nikdy neopustí vaše zariadenie.

## Stav

Raný vývoj (0.1.0, zatiaľ nevydané). Úplný stav nájdete v anglickom README.

## Zostavenie zo zdrojového kódu

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licencia

AvaType je distribuovaný pod licenciou GNU General Public License v3.0 alebo novšou (GPL-3.0-or-later), rovnako ako TinyASR a jeho modely.

## Odkazy

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Tento preklad je strojový a predbežný; príspevky na jeho vylepšenie sú vítané._
