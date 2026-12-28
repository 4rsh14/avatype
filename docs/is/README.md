# AvaType — Íslenska

AvaType er ókeypis, opinn hugbúnaður fyrir **talinnslátt án nets** fyrir Linux, Windows, macOS, Android og iOS. Það notar TinyASR INT4 líkön Telegram: eitt niðurhal upp á um 36 MB og eftir það virkar allt án internets. Enginn reikningur, ekkert ský, engin rakning — röddin þín fer aldrei af tækinu þínu.

## Staða

Snemma í þróun (0.1.0, ekki enn gefið út). Sjá ensku README fyrir fulla stöðu.

## Byggja úr frumkóða

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Leyfi

AvaType er dreift undir GNU General Public License v3.0 eða nýrra (GPL-3.0-or-later), sama leyfi og TinyASR og líkön þess.

## Tenglar

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Þessi þýðing er vélþýdd og frumstæð; framlög til að bæta hana eru mjög velkomin._
