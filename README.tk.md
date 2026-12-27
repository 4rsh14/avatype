# AvaType — Türkmen

AvaType Linux, Windows, macOS, Android we iOS üçin mugt, açyk çeşmeli, **oflayn ses bilen ýazmak** programmasy. Ol Telegram-yň TinyASR INT4 modellerini ulanýar: takmynan 36 MB bir gezeklik ýükleme, soňra hemmesi internetsiz işleýär. Hasap ýok, bulut ýok, yzarlama ýok — sesiňiz hiç wagt enjamyňyzdan çykmaýar.

## Ýagdaýy

Irki ösüş (0.1.0, heniz çykarylmady). Doly ýagdaý üçin iňlis README-na serediň.

## Çeşmeden gurmak

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Ygtyýarnama

AvaType GNU General Public License v3.0 ýa-da soňky (GPL-3.0-or-later) ygtyýarnamasy bilen ýaýradylýar, TinyASR we modelleri ýaly.

## Salgylar

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Bu terjime maşyn terjimesi we ilkinji wariant; ony gowulandyrmaga goşant goşmak kabul edilýär._
