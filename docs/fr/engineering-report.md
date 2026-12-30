# Rapport d'ingénierie — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

État honnête d'AvaType 0.2.0 (non publié). Étiquettes de preuve : compilé / unitaire / intégration / émulateur / physique.

## Implémenté

- **Recherche** sur Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text et TinyASR avec les licences ([research.md](research.md)). Nom changé de VoxType (en collision avec ≥3 projets) en AvaType.
- **Noyau Rust** (`avatype-core`) : manifeste de modèles épinglé, téléchargements de modèles atomiques reprenables et vérifiés par SHA-256 (+ installation manuelle hors ligne, gestion proxy/NO_PROXY), aides de pipeline audio, normalisation de texte fa/en, dictionnaire personnalisé avec biais de reconnaissance, paramètres/historique locaux, trait `AsrEngine` + implémentation TinyASR avec sessions de streaming et détection de langue.
- **CLI** (`avatype`) : `download-model`, `transcribe` (fa/en/auto), `doctor`. Binaire de 4,1 Mo.
- **Bureau** (Tauri 2 + React/TS, fa RTL + en) : capture micro (cpal), dictée en streaming avec partiels en direct, identification automatique de langue, insertion avec repli presse-papiers, zone de notification, raccourci global Alt+Space, contrôle à distance instance unique `--toggle`/`--cancel` pour Wayland, historique.
- **Android** (Kotlin) : application avec téléchargement de modèle et dictée, vrai clavier vocal IME insérant le texte dans n'importe quel champ, via FFI JNI.
- **iOS** (SwiftUI + extension UIKit) : l'application contenante enregistre et transcrit ; l'extension clavier insère via l'App Group (les extensions n'ont pas accès au microphone — documenté, non contourné).
- **FFI** (`avatype-ffi`) : liaisons ABI C + JNI sur le noyau.
- **CI/CD :** CI (fmt/clippy/tests sous Linux/Windows/macOS, build frontend, validation du manifeste), bundles de bureau (AppImage/DEB/RPM, MSI/NSIS, DMG), mobile (APK/AAB via cargo-ndk, simulateur iOS), releases étiquetées avec SHA256SUMS, workflows de qualité de code et de sécurité, dependabot, modèles d'issue/PR.
- **Documentation :** README bilingue, recherche, architecture, validation, plateformes, confidentialité, dépannage ; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Réellement testé

| Test | Preuve |
|---|---|
| Transcription TinyASR fa/en, LID, streaming, horodatages | intégration, Linux x86_64, parole Piper synthétique, au mot près |
| Sommes de contrôle du manifeste de modèles contre de vrais téléchargements | intégration |
| Reprise de téléchargement (Range), nouvel essai après lecture courte, rejet de somme de contrôle, installation atomique | unitaire (serveur HTTP local) |
| Audio mono/rééchantillonnage/tampon circulaire/silence, dictionnaire/espacements/RTL du texte, aller-retour de stockage | unitaire (8 tests du noyau) |
| Suite de tests TinyASR en amont | unitaire (32 tests) |
| CLI de bout en bout : installer → doctor → transcrire fa/en auto | intégration, Linux |
| Build du frontend de bureau (tsc + vite) | compilé |
| Coque Rust de bureau `cargo check` + binaire de release (21 Mo) | compilé, Linux |
| Crate FFI avec fonctionnalité JNI | compilé, Linux |
| Validité du YAML des workflows | analysé |

## Performances mesurées (cette machine : VM Linux x86_64, 4 vCPU)

- fa 8,19 s : passage fichier 318 ms (RTF 0,039) ; CLI de bout en bout 0,78–1,17 s de temps réel incluant démarrage du processus + chargement du modèle ; RSS max 96 Mo.
- en 6,80 s : passage fichier 383 ms (RTF 0,056) ; CLI 0,63–0,67 s ; RSS ~91 Mo.
- RTF de rafale en streaming 0,30–0,39 avec 20–23 partiels par clip.
- LID ~105–114 ms, p ≈ 0,95 dans les deux langues.
- Téléchargement du pack de modèles 36,6 Mo ; installé 41 Mo ; chargement 0,3–0,9 s.
- Répétez avec `benchmarks/run.sh`.

Réserve : parole TTS synthétique propre. La précision au vrai microphone, les environnements bruyants, les longs enregistrements et la thermique des téléphones ne sont pas mesurés.

## Pas encore vérifié / incomplet

- **Push GitHub :** le dépôt `4rsh14/avatype` existe mais le connecteur GitHub de Muse a actuellement un accès en lecture seule (403 en écriture) ; rien n'est encore poussé, donc la CI n'a jamais tourné. Le premier push sera la vraie porte de compilation pour Windows/macOS/Android/iOS.
- **Android :** non compilé localement (pas de SDK/NDK dans l'environnement de développement) ; Kotlin + Gradle + JNI sont écrits contre des API documentées. Tests en émulateur et physiques (Galaxy A52s) en attente.
- **iOS :** non compilé localement (pas de Xcode) ; le build simulateur non signé est en CI. Une IPA signée exige des secrets de signature.
- **Usage réel du bureau :** la capture du microphone, le raccourci global et l'insertion de texte ont besoin de tests physiques sous Arch/Wayland, Windows et macOS. La fenêtre de superposition et les paramètres par application ne sont pas encore construits ; l'interface de paramètres est minimale (langue + historique).
- **Le téléchargement de modèle via HTTPS réel** n'a pas été exercé depuis le bac à sable de développement (le proxy de sortie rejette le client HTTP) ; le même chemin de code est couvert par les tests de reprise sur serveur local et les installations avec fichiers préparés.
- **Épinglage de la révision HF :** le manifeste épingle les sommes de contrôle et la révision `main` ; épinglez un SHA de commit avant la première release.
- L'identité visuelle est une icône provisoire générée ; pas encore de captures d'écran.
- Aucune publication en boutique (Play/App Store) — par conception, exige une autorisation explicite et des identifiants.

## Obligations de licence

- Tout le produit sous GPL-3.0-or-later (le code + les modèles TinyASR l'exigent).
- Le code source TinyASR vendored est non modifié sauf les champs de packaging ; `crates/tinyasr/VENDORED.md` enregistre le commit épinglé. Crates.io `tinyasr` 0.1.0 est l'API v9, d'où le vendoring de l'API v10.
- NOTICE porte l'attribution Silero VAD (MIT) et YODAS v3 (CC BY 3.0). Les licences des dépendances sont vérifiées dans le workflow de sécurité ; la sortie de `cargo license` devrait être examinée à chaque release.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
