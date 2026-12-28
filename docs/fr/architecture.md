# Architecture (enregistrement de décision, 2026-12-28)

## Décision

- **Noyau Rust partagé** (`crates/`) : abstraction ASR sur TinyASR, gestion des modèles, pipeline audio (rééchantillonnage/mono/tampon circulaire), VAD/fin d'énoncé, post-traitement du texte (dictionnaire, espacements de ponctuation fa/en), stockage (paramètres/historique, local uniquement), traits de plateforme.
- **Coque bureau + mobile : Tauri 2** avec une interface React + TypeScript (fa/en, RTL). Tauri donne de petits installeurs (WebView système), des plugins zone de notification, raccourci global, démarrage automatique et presse-papiers sur le bureau, et des cibles Android/iOS depuis la même base de code.
- **Ponts natifs là où Tauri ne peut pas aller** :
  - Android : clavier Kotlin `InputMethodService` + service de premier plan, appelant le noyau Rust via des liaisons de type JNI/UniFFI.
  - iOS : l'application contenante Swift enregistre (microphone), l'extension clavier insère seulement le texte partagé via un App Group. Aucune tentative de contourner l'absence documentée d'accès au microphone dans les extensions clavier.
  - Linux Wayland : les raccourcis globaux ne peuvent pas être enregistrés par les applications ; l'application expose un contrôle à distance CLI (`--toggle`, `--cancel`, style Handy) pour que les utilisateurs y lient un raccourci du compositeur (Hyprland/KDE/GNOME). X11 utilise le plugin de raccourci global. Insertion de texte : presse-papiers + collage synthétique là où c'est permis, repli presse-papiers seul, toujours documenté par session.
- **Gestion des modèles** : manifeste versionné (`models/manifest.json`) avec révision Hugging Face épinglée, taille et SHA-256 par pack, téléchargement reprenable, installation atomique (télécharger → vérifier → renommer), annulation, installation manuelle/hors ligne. Pack par défaut : `en-fa`. Uniquement des packs d'exécution `.tzf.gz`, jamais de checkpoints float32.
- **Licence** : GPL-3.0-or-later pour tout le produit (code+modèles TinyASR). NOTICE porte l'attribution TinyASR, Silero VAD (MIT) et YODAS v3 (CC BY 3.0).

## Pourquoi pas les alternatives

- Electron (OpenWhispr) : l'empreinte contredit l'objectif de légèreté.
- Applications natives séparées par plateforme : cinq bases de code, aucun noyau partagé.
- Whisper.cpp : tailles de modèles (≥148 Mo) et histoire persane plus faible qu'un pack fa dédié de 34 Mio ; gardé possible derrière l'abstraction ASR.

## Règles d'honnêteté des plateformes

- « Pris en charge » signifie : vrai point d'entrée + intégration testée, étiquetée compilé / testé unitairement / testé en intégration / émulateur / appareil physique.
- IPA iOS uniquement avec des identifiants de signature ; sinon archive simulateur/non signée, étiquetée comme telle.
- Les limites d'insertion et de raccourci Wayland sont documentées, pas cachées.

## Ordre de construction

1. Valider TinyASR : construire sous Linux x86_64, transcrire des échantillons fa+en, mesurer RAM/latence/RTF.
2. Noyau Rust + gestion des modèles + preuve de dictée CLI.
3. Bureau Tauri (Linux d'abord : Arch est le système du mainteneur).
4. Application Android + IME.
5. Application iOS + extension clavier.
6. Matrice CI, packaging, automatisation des releases, documentation fa/en tout au long.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._
