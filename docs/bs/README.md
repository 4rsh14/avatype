# AvaType — Bosanski

AvaType je besplatno, otvorenog koda, **offline glasovno tipkanje** za Linux, Windows, macOS, Android i iOS. Koristi Telegramove TinyASR INT4 modele: jednokratno preuzimanje od oko 36 MB, nakon čega sve radi bez interneta. Bez računa, bez oblaka, bez praćenja — vaš glas nikada ne napušta vaš uređaj.

## Status

Rani razvoj (0.1.0, još nije objavljeno). Za potpuni status pogledajte engleski README.

## Gradnja iz izvornog koda

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licenca

AvaType se distribuira pod GNU General Public License v3.0 ili novijom (GPL-3.0-or-later), istom licencom kao TinyASR i njegovi modeli.

## Poveznice

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Ovaj prijevod je strojni i preliminarni; doprinosi za njegovo poboljšanje su dobrodošli._
