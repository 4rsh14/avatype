# AvaType — Português

O AvaType é **digitação por voz gratuita, de código aberto e offline** para Linux, Windows, macOS, Android e iOS. Usa os modelos TinyASR INT4 do Telegram: um download único de cerca de 36 MB e depois tudo funciona sem internet. Sem conta, sem nuvem, sem rastreamento — a sua voz nunca sai do seu dispositivo.

## Estado

Desenvolvimento inicial (0.1.0, ainda não lançado). Veja o README em inglês para o estado completo.

## Compilar a partir do código-fonte

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licença

O AvaType é distribuído sob a GNU General Public License v3.0 ou posterior (GPL-3.0-or-later), a mesma licença do TinyASR e dos seus modelos.

## Ligações

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Esta tradução é automática e preliminar; contribuições para a melhorar são muito bem-vindas._
