# AvaType — Қазақша

AvaType — Linux, Windows, macOS, Android және iOS үшін тегін, ашық бастапқы кодты, **офлайн дауыспен теру** қолданбасы. Ол Telegram-ның TinyASR INT4 үлгілерін пайдаланады: шамамен 36 МБ бір реттік жүктеу, содан кейін бәрі интернетсіз жұмыс істейді. Тіркелгі жоқ, бұлт жоқ, бақылау жоқ — дауысыңыз құрылғыңыздан ешқашан шықпайды.

## Күйі

Ерте әзірлеу (0.1.0, әлі шығарылмаған). Толық күй үшін ағылшын README-ны қараңыз.

## Бастапқы кодтан құрастыру

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Лицензия

AvaType GNU General Public License v3.0 немесе кейінгі (GPL-3.0-or-later) лицензиясымен таратылады, TinyASR және оның үлгілерімен бірдей.

## Сілтемелер

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Бұл аударма машиналық және алдын ала; оны жақсартуға қосқан үлесіңіз құпталады._
