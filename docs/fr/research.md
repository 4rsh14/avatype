# Recherche : projets existants et TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

État : inspection au niveau des sources des README publics, des licences, de la structure des dépôts et des listes de workflows. Aucun code tiers n'a été exécuté ni copié.

## Projets de référence

| Projet | Stack | Plateformes | ASR | Licence | Ce qu'il prouve / limites |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mobile + bureau + entreprise + CLI | macOS/Windows/Linux, mobile | Whisper local (GPU optionnel) ou fournisseurs cloud, nettoyage par IA, synchronisation du glossaire | AGPL-3.0 | Une surface produit complète existe, mais le périmètre (entreprise, sync, cloud) est bien plus lourd qu'un outil hors ligne léger. |
| Handy | Tauri (Rust + React), packaging Nix | Bureau Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Référence UX de bureau la plus proche : raccourci maintien/bascule, collage dans n'importe quel champ, drapeaux CLI de contrôle à distance (`--toggle-transcription`, `--cancel`) — le modèle de contournement Wayland. Pas de mobile, les modèles font des centaines de Mo. |
| OpenWhispr | Electron + React, mobile Expo | macOS/Windows/Linux, mobile | Whisper/Parakeet/CoreML local + cloud BYOK, réunions, diarisation, agents | MIT | Ensemble de fonctions et matrice de releases les plus larges (dmg/exe/AppImage/deb/rpm), mais l'empreinte Electron et le périmètre cloud/agents contredisent l'objectif de légèreté. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Bureau macOS/Windows/Linux | Whisper local (148 Mo–1,6 Go) ou cloud BYOK, réécriture LLM, profils par application | MIT | Bons modèles : chargement du modèle au raccourci / déchargement après inactivité, repli presse-papiers quand l'accessibilité est refusée, tableau honnête « où va ma voix ». Pas de mobile. |
| TinyASR (dkaraush) | Bibliothèque Rust sans dépendances, API C, WASM | Mobile/bureau/navigateur (affirmé) | INT4 Zipformer/Zapformer, 38 packs / 75 langues, streaming + second passage, ponctuation, horodatages, Silero VAD, LID tinylid, paragraphes tinypar | GPL-3.0-or-later (code **et** modèles) | Le facteur différenciant : ~30–38 Mio par pack, ~40–46 Mo de RAM. Le pack persan existe ; un pack combiné `en-fa` existe aussi. |

## Faits TinyASR vérifiés depuis les sources officielles

- Crate Rust `tinyasr` 0.1.0, édition 2024, `crate-type = ["rlib", "staticlib"]`, fonctionnalités `std` (par défaut) et `c-api`, **zéro dépendance**. Build natif : `cargo build --release --features c-api` → `libtinyasr.a`, en-têtes `include/tinyasr.h`, `include/tinylid.h`.
- Noyaux SIMD : ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. CPU uniquement.
- Modèles sur Hugging Face `TelegramMessenger/TinyASR` : `models/*.tzf.gz` (38 packs), `tinylid.bin.gz` (~4 Mio, 78 langues), `tinypar.tpar.gz` (~700 Ko), `silero_vad.onnx.gz`. Les checkpoints float32 sous `checkpoints/float32/` ne doivent jamais être téléchargés par les utilisateurs finaux.
- Persan : FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1 (benchmark en amont, pack 34,2 Mio). Anglais : 7,8/3,4 FLEURS, 13,5/6,6 CV17. Ce sont des chiffres en amont, pas nos mesures.
- Un pack `en-fa` existe, donc l'installation par défaut persan+anglais peut être un seul téléchargement de ~35 Mio au lieu de deux packs.
- Licence : GPL-3.0-or-later pour la bibliothèque et les modèles ; l'amont demande explicitement aux distributeurs de publier le code source de l'application. Silero VAD est sous MIT ; les données d'entraînement YODAS v3 sont sous CC BY 3.0 (attribution requise).

## Ce que ce projet fait différemment

1. TinyASR d'abord plutôt que Whisper : un pack de ~35 Mio couvre fa+en, contre 148 Mo–1,6 Go de téléchargements Whisper dans les références.
2. Aucun cloud, aucun compte, aucune clé d'API, aucune télémétrie — du tout, pas comme un mode.
3. Persan/anglais en première classe : interface RTL, dictée mixte fa/en, dictionnaire fa.
4. Vrai IME Android (InputMethodService) et conception iOS conforme (les extensions clavier n'ont pas accès au microphone ; l'enregistrement a lieu dans l'application contenante, le texte est inséré par l'extension via l'App Group).
5. GPL-3.0-or-later pour tout le produit, en accord avec les obligations TinyASR au lieu de prétendre à une licence permissive.

## Questions ouvertes à valider en construisant (non supposées)

- Surface exacte de l'API Rust de `tinyasr` 0.1.0 (type de session de streaming, format audio : fréquence d'échantillonnage/canaux attendus, modèle de threads, annulation).
- Si la crate est publiée sur crates.io ou doit être une dépendance git épinglée ; épingler par commit dans les deux cas.
- Chargement des fichiers de modèle : chargement en streaming de `.tzf.gz` contre `.tzf` décompressé.
- Comportement sous Linux ARM64, Windows ARM64, macOS Intel (replis SIMD).
- Limites de mémoire de l'extension clavier iOS contre ~46 Mo de RAM du modèle : le modèle ne peut probablement pas vivre dans l'extension ; il doit vivre dans l'application contenante.

## Nom

Le nom de travail d'origine « VoxType » entre en collision avec au moins trois projets publics de dictée vocale (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Le projet a été renommé **AvaType** (آواتایپ) le 2026-12-28.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._
