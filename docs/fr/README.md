# AvaType — Français

AvaType est une **dictée vocale gratuite, open source et hors ligne** pour Linux, Windows, macOS, Android et iOS. Elle utilise les modèles TinyASR INT4 de Telegram : un téléchargement unique d'environ 36 Mo, puis tout fonctionne sans internet. Aucun compte, aucun cloud, aucun suivi — votre voix ne quitte jamais votre appareil.

## État

Développement précoce (0.1.0, pas encore publié). Voir le README en anglais pour l'état complet.

## Compiler depuis les sources

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Licence

AvaType est distribué sous la GNU General Public License v3.0 ou ultérieure (GPL-3.0-or-later), la même licence que TinyASR et ses modèles.

## Liens

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Cette traduction est automatique et préliminaire ; les contributions pour l'améliorer sont les bienvenues._
