# AvaType — Кыргызча

AvaType — Linux, Windows, macOS, Android жана iOS үчүн акысыз, ачык булактуу, **офлайн үн менен жазуу** тиркемеси. Ал Telegram'дын TinyASR INT4 моделдерин колдонот: болжол менен 36 МБ бир жолку жүктөө, андан кийин баары интернетсиз иштейт. Аккаунт жок, булут жок, көзөмөл жок — үнүңүз түзмөгүңүздөн эч качан чыкпайт.

## Абал

Эрте иштеп чыгуу (0.1.0, азырынча чыга элек). Толук абал үчүн англис README'ны караңыз.

## Булак коддон куруу

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лицензия

AvaType GNU General Public License v3.0 же кийинки (GPL-3.0-or-later) лицензиясы менен таратылат, TinyASR жана анын моделдери менен бирдей.

## Шилтемелер

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Бул котормо машиналык жана алдын ала; аны жакшыртууга салым кошуу кубатталат._
