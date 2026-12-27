# AvaType — Magyar

Az AvaType ingyenes, nyílt forráskódú, **offline hangalapú gépelés** Linuxra, Windowsra, macOS-re, Androidra és iOS-re. A Telegram TinyASR INT4 modelljeit használja: egyszeri, körülbelül 36 MB-os letöltés, utána minden internet nélkül működik. Nincs fiók, nincs felhő, nincs követés — a hangod soha nem hagyja el az eszközödet.

## Állapot

Korai fejlesztés (0.1.0, még nem jelent meg). A teljes állapotért lásd az angol README-t.

## Fordítás forráskódból

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licenc

Az AvaType a GNU General Public License v3.0 vagy újabb (GPL-3.0-or-later) licenc alatt terjeszthető, ugyanazzal, mint a TinyASR és modelljei.

## Hivatkozások

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Ez a fordítás gépi és előzetes; a javítására tett hozzájárulásokat szívesen fogadjuk._
