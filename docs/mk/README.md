# AvaType — Македонски

AvaType е бесплатно, со отворен код, **офлајн гласовно пишување** за Linux, Windows, macOS, Android и iOS. Ги користи моделите TinyASR INT4 на Telegram: еднократно преземање од околу 36 MB, потоа сè работи без интернет. Без сметка, без облак, без следење — вашиот глас никогаш не го напушта вашиот уред.

## Статус

Ран развој (0.1.0, сè уште не е објавено). За целосниот статус видете го англискиот README.

## Градење од изворен код

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лиценца

AvaType се дистрибуира под GNU General Public License v3.0 или понова (GPL-3.0-or-later), истата лиценца како TinyASR и неговите модели.

## Врски

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Овој превод е машински и прелиминарен; придонесите за негово подобрување се добредојдени._
