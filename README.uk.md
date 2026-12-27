# AvaType — Українська

AvaType — безкоштовне, з відкритим кодом, **офлайн голосове введення** для Linux, Windows, macOS, Android та iOS. Воно використовує моделі TinyASR INT4 від Telegram: одноразове завантаження близько 36 МБ, після чого все працює без інтернету. Жодного облікового запису, жодної хмари, жодного стеження — ваш голос ніколи не покидає пристрій.

## Статус

Рання розробка (0.1.0, ще не випущено). Повний статус дивіться в англійському README.

## Збірка з вихідного коду

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Ліцензія

AvaType поширюється за ліцензією GNU General Public License v3.0 або пізнішою (GPL-3.0-or-later), як TinyASR та його моделі.

## Посилання

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Цей переклад машинний і попередній; внески для його покращення дуже вітаються._
