# Notes de plateforme et limites

Les preuves de test sont étiquetées : compilé / unitaire / intégration / émulateur / physique. Une plateforme n'est « prise en charge » qu'avec des preuves au niveau affirmé.

## Linux (x86_64 testé ; ARM64 via CI)

- Application de bureau : Tauri 2 + WebKitGTK. Dépendances de build (Debian/Ubuntu) : `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch : `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11 : le raccourci global (Alt+Space) et la frappe synthétique fonctionnent.
- Wayland (Hyprland/KDE/GNOME) : les compositeurs contrôlent les raccourcis globaux et la saisie synthétique. Liez un raccourci du compositeur à `avatype-desktop --toggle` (l'instance unique le transmet à l'application en cours). L'insertion de texte peut retomber sur presse-papiers + collage ; certains compositeurs restreignent même cela — la transcription reste visible dans l'application et l'historique pour copie manuelle. C'est une limite de plateforme, documentée plutôt que contournée.
- Modèles : `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI ; ARM64 prévu)

- Raccourci global, zone de notification, frappe synthétique avec repli presse-papiers.
- Modèles : `%LOCALAPPDATA%\AvaType\models\`.
- Bundles MSI + NSIS depuis la CI ; non signés jusqu'à ce que la signature soit configurée.

## macOS (Apple Silicon + Intel via CI)

- Raccourci global, zone de notification dans la barre de menus. La frappe synthétique exige l'autorisation d'accessibilité ; sans elle, le repli presse-papiers est utilisé.
- L'autorisation du microphone est demandée à la première dictée.
- Modèles : `~/Library/Application Support/AvaType/models/`.
- DMG depuis la CI ; notarisation uniquement avec des secrets de signature configurés.

## Android (ARM64 principal ; armv7 + x86_64 inclus)

- Application Kotlin native + vrai IME (`InputMethodService`) sélectionnable dans Paramètres → Langues et saisie → Clavier à l'écran.
- Autorisation du microphone requise ; modèle stocké dans le stockage privé de l'application.
- APK de débogage, APK de release et AAB depuis la CI. Signature de release uniquement avec des secrets de keystore ; aucune publication sur le Play Store sans autorisation explicite.

## iOS / iPadOS (ARM64)

- Les extensions clavier n'ont **aucun accès au microphone** (règle d'Apple). AvaType ne contourne pas cela : enregistrez dans l'application contenante, transcrivez sur l'appareil, et l'extension clavier insère le texte depuis l'App Group partagé. Repli copier/partager inclus.
- Le clavier a besoin d'« Autoriser l'accès complet » pour le transfert via l'App Group.
- Builds simulateur non signés en CI ; IPA signée uniquement avec des secrets de signature. Aucune publication sur l'App Store sans autorisation explicite.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._
