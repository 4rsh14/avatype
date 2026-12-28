# AvaType — Dansk

AvaType er gratis, open source, **offline-først stemmeskrivning** til Linux, Windows, macOS, Android og iOS. Den bruger Telegrams TinyASR INT4-modeller: en engangsdownload på omkring 36 MB, og derefter virker alt uden internet. Ingen konto, ingen cloud, ingen sporing — din stemme forlader aldrig din enhed.

## Status

Tidlig udvikling (0.1.0, endnu ikke udgivet). Se den engelske README for fuld status.

## Byg fra kildekode

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licens

AvaType distribueres under GNU General Public License v3.0 eller senere (GPL-3.0-or-later), samme licens som TinyASR og dens modeller.

## Links

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Denne oversættelse er maskinoversat og foreløbig; bidrag til at forbedre den er meget velkomne._
