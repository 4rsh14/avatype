# AvaType — Afrikaans

AvaType is gratis, oopbron, **vanlyn-eerste stemtik** vir Linux, Windows, macOS, Android en iOS. Dit gebruik Telegram se TinyASR INT4-modelle: 'n eenmalige aflaai van ongeveer 36 MB, en daarna werk alles sonder internet. Geen rekening, geen wolk, geen telemetrie nie — jou stem verlaat nooit jou toestel nie.

## Status

Vroeë ontwikkeling (0.1.0, nog nie vrygestel nie). Sien die Engelse README vir die volledige, eerlike status per platform.

## Bou van bronkode

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lisensie

AvaType word versprei onder die GNU General Public License v3.0 of later (GPL-3.0-or-later), dieselfde lisensie as TinyASR en sy modelle.

## Skakels

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Hierdie vertaling is masjienvertaal en voorlopig; bydraes om dit te verbeter is baie welkom._
