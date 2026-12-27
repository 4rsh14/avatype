# AvaType — Eesti

AvaType on tasuta, avatud lähtekoodiga, **võrguühenduseta häälkirjutamine** Linuxi, Windowsi, macOSi, Androidi ja iOSi jaoks. See kasutab Telegrami TinyASR INT4 mudeleid: ühekordne allalaadimine umbes 36 MB, seejärel töötab kõik ilma internetita. Kontot pole, pilve pole, jälgimist pole — teie hääl ei lahku kunagi teie seadmest.

## Olek

Varajane arendus (0.1.0, veel avaldamata). Täielikku olekut vaadake ingliskeelsest README-st.

## Lähtekoodist ehitamine

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Litsents

AvaType levitatakse GNU General Public License v3.0 või uuema (GPL-3.0-or-later) alusel, sama litsents nagu TinyASR-il ja selle mudelitel.

## Viited

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_See tõlge on masintõlgitud ja esialgne; panused selle parandamiseks on väga oodatud._
