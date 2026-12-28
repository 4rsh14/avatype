# AvaType — Татарча

AvaType — Linux, Windows, macOS, Android һәм iOS өчен бушлай, ачык чыганаклы, **офлайн тавыш белән язу** кушымтасы. Ул Telegram-ның TinyASR INT4 модельләрен куллана: якынча 36 МБ бер тапкыр йөкләү, аннары барысы да интернетсез эшли. Аккаунт юк, болыт юк, күзәтү юк — тавышыгыз җайланмагыздан чыкмый.

## Торошы

Иртә эшләү (0.1.0, әле чыгарылмаган). Тулы торыш өчен инглиз README-ны карагыз.

## Чыганак кодтан җыю

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лицензия

AvaType GNU General Public License v3.0 яки соңрак (GPL-3.0-or-later) лицензиясе буенча таратыла, TinyASR һәм аның модельләре кебек үк.

## Сылтамалар

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Бу тәрҗемә машина тәрҗемәсе һәм башлангыч; аны яхшыртуга өлеш кертү кабул ителә._
