# AvaType — Русский

AvaType — бесплатный, с открытым исходным кодом, **офлайн голосовой ввод** для Linux, Windows, macOS, Android и iOS. Он использует модели TinyASR INT4 от Telegram: одноразовая загрузка около 36 МБ, после чего всё работает без интернета. Никакого аккаунта, никакого облака, никакой слежки — ваш голос никогда не покидает устройство.

## Статус

Ранняя разработка (0.1.0, ещё не выпущено). Полный статус смотрите в английском README.

## Сборка из исходного кода

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лицензия

AvaType распространяется по лицензии GNU General Public License v3.0 или новее (GPL-3.0-or-later), как TinyASR и его модели.

## Ссылки

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Этот перевод машинный и предварительный; вклад в его улучшение очень приветствуется._
