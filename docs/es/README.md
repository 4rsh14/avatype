# AvaType — Español

AvaType es **dictado por voz gratuito, de código abierto y sin conexión** para Linux, Windows, macOS, Android e iOS. Usa los modelos TinyASR INT4 de Telegram: una descarga única de unos 36 MB y después todo funciona sin internet. Sin cuenta, sin nube, sin rastreo: tu voz nunca sale de tu dispositivo.

## Estado

Desarrollo temprano (0.1.0, aún sin publicar). Consulta el README en inglés para ver el estado completo.

## Compilar desde el código fuente

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licencia

AvaType se distribuye bajo la GNU General Public License v3.0 o posterior (GPL-3.0-or-later), la misma licencia que TinyASR y sus modelos.

## Enlaces

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Esta traducción es automática y preliminar; las contribuciones para mejorarla son muy bienvenidas._
