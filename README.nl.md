# AvaType — Nederlands

AvaType is gratis, open-source, **offline stemtypen** voor Linux, Windows, macOS, Android en iOS. Het gebruikt de TinyASR INT4-modellen van Telegram: een eenmalige download van ongeveer 36 MB, daarna werkt alles zonder internet. Geen account, geen cloud, geen tracking — je stem verlaat je apparaat nooit.

## Status

Vroege ontwikkeling (0.1.0, nog niet uitgebracht). Zie de Engelse README voor de volledige status.

## Bouwen vanuit broncode

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licentie

AvaType wordt verspreid onder de GNU General Public License v3.0 of later (GPL-3.0-or-later), dezelfde licentie als TinyASR en zijn modellen.

## Links

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Deze vertaling is machinevertaald en voorlopig; bijdragen om haar te verbeteren zijn zeer welkom._
