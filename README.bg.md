# AvaType — Български

AvaType е безплатно, с отворен код, **офлайн гласово писане** за Linux, Windows, macOS, Android и iOS. Използва моделите TinyASR INT4 на Telegram: еднократно изтегляне от около 36 MB, след което всичко работи без интернет. Без акаунт, без облак, без проследяване — гласът ви никога не напуска устройството ви.

## Състояние

Ранна разработка (0.1.0, все още не е издадена). Вижте английското README за пълното състояние.

## Компилиране от изходен код

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лиценз

AvaType се разпространява под GNU General Public License v3.0 или по-нова (GPL-3.0-or-later), същия лиценз като TinyASR и неговите модели.

## Връзки

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Този превод е машинен и предварителен; приноси за подобряването му са добре дошли._
