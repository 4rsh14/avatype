# AvaType — Српски

AvaType је бесплатно, отвореног кода, **офлајн гласовно куцање** за Linux, Windows, macOS, Android и iOS. Користи Telegram-ове TinyASR INT4 моделе: једнократно преузимање од око 36 MB, након чега све ради без интернета. Без налога, без облака, без праћења — ваш глас никада не напушта ваш уређај.

## Статус

Рани развој (0.1.0, још није објављено). За потпуни статус погледајте енглески README.

## Градња из изворног кода

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лиценца

AvaType се дистрибуира под GNU General Public License v3.0 или новијом (GPL-3.0-or-later), истом лиценцом као TinyASR и његови модели.

## Везе

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Овај превод је машински и прелиминарни; доприноси за његово побољшање су добродошли._
