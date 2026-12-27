# AvaType — Башҡорт

AvaType — Linux, Windows, macOS, Android һәм iOS өсөн бушлай, асыҡ сығанаҡлы, **офлайн тауыш менән яҙыу** ҡушымтаһы. Ул Telegram-дың TinyASR INT4 моделдәрен ҡуллана: яҡынса 36 МБ бер тапҡыр йөкләү, шунан һуң барыһы ла интернетһыҙ эшләй. Аккаунт юҡ, болот юҡ, күҙәтеү юҡ — тауышығыҙ ҡоролмағыҙҙан сыҡмай.

## Торошо

Иртә эшләү стадияһы (0.1.0, әле сығарылмаған). Тулы торош өсөн инглиз README-ны ҡарағыҙ.

## Сығанаҡтан йыйыу

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лицензия

AvaType GNU General Public License v3.0 йәки һуңғыраҡ (GPL-3.0-or-later) лицензияһы буйынса таратыла, TinyASR һәм уның моделдәре менән бер үк.

## Һылтанмалар

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Был тәржемә машина тәржемәһе һәм тәүге вариант; яҡшыртыу өсөн өлөш индереү ҡабул ителә._
