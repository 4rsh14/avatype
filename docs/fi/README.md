# AvaType — Suomi

AvaType on ilmainen, avoimen lähdekoodin **offline-äänikirjoitus** Linuxille, Windowsille, macOSille, Androidille ja iOSille. Se käyttää Telegramin TinyASR INT4 -malleja: noin 36 MB:n kertalataus, jonka jälkeen kaikki toimii ilman internetiä. Ei tiliä, ei pilveä, ei seurantaa — äänesi ei koskaan poistu laitteeltasi.

## Tila

Varhainen kehitys (0.1.0, ei vielä julkaistu). Katso täydellinen tila englanninkielisestä README-tiedostosta.

## Rakentaminen lähdekoodista

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lisenssi

AvaType jaetaan GNU General Public License v3.0 -lisenssillä tai uudemmalla (GPL-3.0-or-later), samalla lisenssillä kuin TinyASR ja sen mallit.

## Linkit

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Tämä käännös on konekäännetty ja alustava; parannusehdotukset ovat erittäin tervetulleita._
