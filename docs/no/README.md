# AvaType — Norsk

AvaType er gratis, åpen kildekode, **offline taletiltekst** for Linux, Windows, macOS, Android og iOS. Den bruker Telegrams TinyASR INT4-modeller: en engangsnedlasting på rundt 36 MB, og deretter fungerer alt uten internett. Ingen konto, ingen sky, ingen sporing — stemmen din forlater aldri enheten din.

## Status

Tidlig utvikling (0.1.0, ikke utgitt ennå). Se den engelske README-en for full status.

## Bygg fra kildekode

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lisens

AvaType distribueres under GNU General Public License v3.0 eller senere (GPL-3.0-or-later), samme lisens som TinyASR og modellene dens.

## Lenker

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Denne oversettelsen er maskinoversatt og foreløpig; bidrag for å forbedre den er svært velkomne._
