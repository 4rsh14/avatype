# AvaType — Беларуская

AvaType — бясплатны, з адкрытым кодам, **афлайн галасавы ўвод** для Linux, Windows, macOS, Android і iOS. Ён выкарыстоўвае мадэлі TinyASR INT4 ад Telegram: аднаразовая загрузка каля 36 МБ, пасля чаго ўсё працуе без інтэрнэту. Няма ўліковага запісу, няма воблака, няма сачэння — ваш голас ніколі не пакідае прыладу.

## Статус

Рання распрацоўка (0.1.0, яшчэ не выпушчана). Поўны статус глядзіце ў англійскім README.

## Зборка з зыходнага кода

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Ліцэнзія

AvaType распаўсюджваецца па ліцэнзіі GNU General Public License v3.0 або пазнейшай (GPL-3.0-or-later), як TinyASR і яго мадэлі.

## Спасылкі

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Гэты пераклад машынны і папярэдні; унёскі для яго паляпшэння вельмі вітаюцца._
