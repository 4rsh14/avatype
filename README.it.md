# AvaType — Italiano

AvaType è **dettatura vocale gratuita, open source e offline** per Linux, Windows, macOS, Android e iOS. Usa i modelli TinyASR INT4 di Telegram: un download unico di circa 36 MB, poi tutto funziona senza internet. Nessun account, nessun cloud, nessun tracciamento: la tua voce non lascia mai il tuo dispositivo.

## Stato

Sviluppo iniziale (0.1.0, non ancora rilasciato). Vedi il README in inglese per lo stato completo.

## Compilare dai sorgenti

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licenza

AvaType è distribuito con licenza GNU General Public License v3.0 o successiva (GPL-3.0-or-later), la stessa di TinyASR e dei suoi modelli.

## Collegamenti

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Questa traduzione è automatica e preliminare; i contributi per migliorarla sono molto graditi._
