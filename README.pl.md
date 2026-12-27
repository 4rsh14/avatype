# AvaType — Polski

AvaType to darmowe, otwarte **pisanie głosowe działające offline** na Linux, Windows, macOS, Android i iOS. Używa modeli TinyASR INT4 Telegrama: jednorazowe pobranie około 36 MB, a potem wszystko działa bez internetu. Bez konta, bez chmury, bez śledzenia — twój głos nigdy nie opuszcza urządzenia.

## Status

Wczesny rozwój (0.1.0, jeszcze niewydane). Pełny status znajdziesz w angielskim README.

## Budowanie ze źródeł

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licencja

AvaType jest dystrybuowany na licencji GNU General Public License v3.0 lub nowszej (GPL-3.0-or-later), tej samej co TinyASR i jego modele.

## Linki

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_To tłumaczenie jest maszynowe i wstępne; wkład w jego poprawę jest bardzo mile widziany._
