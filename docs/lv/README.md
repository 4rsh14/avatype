# AvaType — Latviešu

AvaType ir bezmaksas, atvērtā koda, **bezsaistes balss rakstīšana** Linux, Windows, macOS, Android un iOS. Tā izmanto Telegram TinyASR INT4 modeļus: vienreizēja aptuveni 36 MB lejupielāde, pēc tam viss darbojas bez interneta. Bez konta, bez mākoņa, bez izsekošanas — jūsu balss nekad neatstāj jūsu ierīci.

## Statuss

Agrīna izstrāde (0.1.0, vēl nav izlaista). Pilnu statusu skatiet angļu README.

## Veidošana no pirmkoda

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licence

AvaType tiek izplatīts saskaņā ar GNU General Public License v3.0 vai jaunāku (GPL-3.0-or-later), tāpat kā TinyASR un tā modeļi.

## Saites

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Šis tulkojums ir mašīntulkots un sākotnējs; ieguldījumi tā uzlabošanā ir ļoti gaidīti._
