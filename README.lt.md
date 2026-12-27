# AvaType — Lietuvių

AvaType – nemokamas, atvirojo kodo, **neprisijungus veikiantis balso rašymas** Linux, Windows, macOS, Android ir iOS sistemoms. Naudoja Telegram TinyASR INT4 modelius: vienkartinis maždaug 36 MB atsisiuntimas, o po to viskas veikia be interneto. Jokios paskyros, jokios debesijos, jokio sekimo – jūsų balsas niekada nepalieka įrenginio.

## Būsena

Ankstyvas kūrimas (0.1.0, dar neišleista). Visą būseną žr. angliškame README.

## Kūrimas iš šaltinio kodo

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licencija

AvaType platinamas pagal GNU General Public License v3.0 ar naujesnę (GPL-3.0-or-later), kaip TinyASR ir jo modeliai.

## Nuorodos

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Šis vertimas yra mašininis ir preliminarus; indėlis jį tobulinant labai laukiamas._
