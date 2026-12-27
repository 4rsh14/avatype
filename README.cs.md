# AvaType — Čeština

AvaType je bezplatné, open-source **hlasové psaní fungující offline** pro Linux, Windows, macOS, Android a iOS. Používá modely TinyASR INT4 od Telegramu: jednorázové stažení asi 36 MB a poté vše funguje bez internetu. Žádný účet, žádný cloud, žádné sledování — váš hlas nikdy neopustí vaše zařízení.

## Stav

Raný vývoj (0.1.0, zatím nevydáno). Úplný stav najdete v anglickém README.

## Sestavení ze zdrojového kódu

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licence

AvaType je distribuován pod licencí GNU General Public License v3.0 nebo novější (GPL-3.0-or-later), stejně jako TinyASR a jeho modely.

## Odkazy

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Tento překlad je strojový a předběžný; příspěvky k jeho vylepšení jsou vítány._
