# AvaType — آواتایپ

[English](../../README.md) | [فارسی](../fa/README.md)

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · **Français** · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

**Dictée vocale gratuite, open source et hors ligne d'abord** pour Linux, Windows, macOS, Android et iOS. Le persan et l'anglais sont pris en charge en première classe. Propulsée par les modèles TinyASR INT4 de Telegram : tout le pack persan + anglais — reconnaisseur, détection d'activité vocale, identification de la langue et découpage en paragraphes — représente un téléchargement unique de **36,6 Mo**. Après cela, tout fonctionne hors ligne.

Aucun compte. Aucun cloud. Aucune clé d'API. Aucun abonnement. Aucune télémétrie. Votre voix ne quitte jamais votre appareil.

## État

Développement précoce (0.2.0, non publié). Ce qui existe aujourd'hui, avec des preuves de test étiquetées honnêtement :

| Élément | État |
|---|---|
| Validation du moteur TinyASR (fa/en) | ✅ mesurée sous Linux x86_64 — [rapport](tinyasr-validation.md) |
| Noyau Rust (gestion des modèles, audio, texte, stockage) | ✅ tests unitaires + d'intégration |
| CLI (`download-model`, `transcribe`, `doctor`) | ✅ de bout en bout sous Linux |
| Application de bureau (Tauri 2, fa/en RTL) | ✅ le frontend se construit, Rust compile, binaire de release Linux construit ; tests réels du micro/de l'insertion en attente |
| Application Android + clavier vocal IME | 🟡 code complet, la porte de compilation est la CI (pas encore de SDK dans l'environnement de développement) |
| Application iOS + extension clavier | 🟡 code complet, build simulateur non signé en CI |
| CI/CD (tests, bundles, APK/AAB, releases) | ✅ workflows écrits |

Rien n'est publié sur Google Play ni sur l'App Store.

## Fonctionnement

- **Moteur :** TinyASR (vendored, Apache-2.0), sessions en streaming avec texte partiel en direct, détection de fin de tour, ponctuation, majuscules et horodatages par mot. Exactement une langue par reconnaissance ; « auto » lance d'abord l'identification de langue tinylid.
- **Modèles :** téléchargés une fois depuis Hugging Face (`TelegramMessenger/TinyASR`), épinglés dans `models/manifest.json`, vérifiés par SHA-256, reprenables, installés de façon atomique. L'installation manuelle/hors ligne depuis des fichiers `.gz` locaux est prise en charge.
- **Bureau :** raccourci global (Alt+Space) là où la plateforme le permet, zone de notification, insertion de texte avec repli sur le presse-papiers. Sous **Wayland**, les raccourcis globaux et la saisie synthétique sont contrôlés par le compositeur ; liez plutôt un raccourci du compositeur à `avatype --toggle`.
- **Android :** application native plus un vrai clavier vocal (IME) que vous pouvez sélectionner dans les paramètres système ; le texte dicté s'insère dans n'importe quel champ.
- **iOS :** les extensions clavier ne peuvent pas accéder au microphone (restriction d'Apple, non contournée). Vous enregistrez dans l'application AvaType ; l'extension clavier insère le texte via l'App Group partagé. Repli copier/partager inclus.

## Performances mesurées (Linux x86_64, parole synthétique propre)

- Clip persan de 8,2 s : transcrit au mot près en 318 ms (RTF 0,039, ~25× le temps réel), identification de langue p = 0,955.
- Clip anglais de 6,8 s : au mot près, 383 ms (RTF 0,056).
- Chargement du modèle 0,3–0,9 s ; RSS de pointe 80–95 Mo, VAD + LID inclus.
- Binaire CLI 4,1 Mo ; binaire de bureau 21 Mo.

La précision au vrai microphone et les performances sur téléphone restent à mesurer ; la parole synthétique est plus facile que la parole réelle. Benchmarks TinyASR en amont (pas les nôtres) : persan FLEURS WER 5,5.

## Compiler depuis les sources

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (needs WebKitGTK on Linux, see docs)
cd apps/desktop && npm ci && npm run tauri dev
```

Android nécessite le NDK et `cargo-ndk` ; iOS nécessite Xcode et XcodeGen. Voir [architecture](architecture.md) et [notes de plateforme](platforms.md).

## Documentation

- [Recherche : projets comparables](research.md)
- [Architecture](architecture.md)
- [Validation TinyASR](tinyasr-validation.md)
- [Notes de plateforme et limites](platforms.md)
- [Confidentialité](privacy.md)
- [Dépannage](troubleshooting.md)

## Licence

Apache-2.0 (voir [LICENSE](../../LICENSE)). Le code et les modèles TinyASR sont sous Apache-2.0 ; Silero VAD est sous MIT ; les données d'entraînement TinyASR (YODAS v3) sont sous CC BY 3.0. Attribution complète dans [NOTICE](../../NOTICE).

## Contribuer

Voir [CONTRIBUTING.md](../../CONTRIBUTING.md). La documentation est livrée ensemble en anglais et en persan ; les affirmations sur les plateformes exigent des preuves de test étiquetées.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._




---

> **AvaType 0.5.1 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.0 is the current published release**
> (2026-12-30, GPL-3.0-or-later) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.5.1 is in
> development** (not yet published): it relicenses AvaType to
> Apache-2.0 after upstream TinyASR relicensed its code and model
> weights, makes Android debug builds a separate testing app
> (`app.avatype.debug`) so they never block signed updates, and
> redesigns the Android keyboard and project page with a premium
> Material-3-aligned design system. 0.5.0 features: multilingual
> model packs registered once for all their languages (73 language
> codes across 38 packs, 36.6-46.3 MB per pack), mixed
> Persian/English code-switching preserved in one sentence,
> intent-aware local formatting (no cloud LLM), a full Android
> keyboard (English QWERTY + Persian layout, clipboard, emoji,
> suggestions) with voice dictation still primary, long/streaming
> recording without the old fixed 120-second cap, and
> `avatype-agent`, a standalone no-GUI binary exposing AvaType
> over MCP (stdio) and a CLI for AI agents. Desktop installs get
> three paths on the download page: a copyable AI-agent install
> prompt, a verified one-line installer, and direct release
> downloads with SHA-256 checksums. Honest limits: recognition
> quality is not claimed equal for all 73 languages (measured
> evidence covers Persian/English synthetic speech); iOS keyboard
> extensions cannot access the microphone (Apple restriction) and
> iOS ships as a labelled simulator build only; Android's signed
> APK is self-signed and hosted on the project page; macOS is
> ad-hoc signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
