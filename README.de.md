# AvaType — Deutsch

AvaType ist kostenloses, quelloffenes **Offline-Sprachdiktat** für Linux, Windows, macOS, Android und iOS. Es nutzt die TinyASR-INT4-Modelle von Telegram: ein einmaliger Download von etwa 36 MB, danach funktioniert alles ohne Internet. Kein Konto, keine Cloud, keine Telemetrie — Ihre Stimme verlässt Ihr Gerät nie.

## Status

Frühe Entwicklung (0.1.0, noch nicht veröffentlicht). Den vollständigen Status finden Sie in der englischen README.

## Aus dem Quellcode bauen

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lizenz

AvaType wird unter der GNU General Public License v3.0 oder später (GPL-3.0-or-later) vertrieben, derselben Lizenz wie TinyASR und seine Modelle.

## Links

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Diese Übersetzung ist maschinell erstellt und vorläufig; Beiträge zu ihrer Verbesserung sind sehr willkommen._
