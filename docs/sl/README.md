# AvaType — Slovenščina

AvaType je brezplačno, odprtokodno, **brez povezave delujoče glasovno tipkanje** za Linux, Windows, macOS, Android in iOS. Uporablja Telegramove modele TinyASR INT4: enkraten prenos približno 36 MB, nato vse deluje brez interneta. Brez računa, brez oblaka, brez sledenja — vaš glas nikoli ne zapusti vaše naprave.

## Stanje

Zgodnji razvoj (0.1.0, še ni izdano). Za celotno stanje glejte angleški README.

## Gradnja iz izvorne kode

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licenca

AvaType se distribuira pod GNU General Public License v3.0 ali novejšo (GPL-3.0-or-later), enako licenco kot TinyASR in njegovi modeli.

## Povezave

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Ta prevod je strojni in predhodni; prispevki za njegovo izboljšanje so dobrodošli._
