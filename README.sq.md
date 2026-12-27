# AvaType — Shqip

AvaType është **shkrim me zë falas, me kod të hapur dhe jashtë linje** për Linux, Windows, macOS, Android dhe iOS. Përdor modelet TinyASR INT4 të Telegram: një shkarkim i vetëm rreth 36 MB, pastaj gjithçka punon pa internet. Pa llogari, pa cloud, pa gjurmim — zëri juaj nuk e lë kurrë pajisjen tuaj.

## Gjendja

Zhvillim i hershëm (0.1.0, ende i papublikuar). Shihni README në anglisht për gjendjen e plotë.

## Ndërtimi nga kodi burimor

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licenca

AvaType shpërndahet nën GNU General Public License v3.0 ose më të re (GPL-3.0-or-later), e njëjta licencë si TinyASR dhe modelet e tij.

## Lidhje

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Kjo përkthim është automatik dhe paraprak; kontributet për ta përmirësuar janë të mirëpritura._
