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

> **AvaType 0.6.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.9 is the current published release**
> (Apache-2.0) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.6.0 is in
> development** (not yet published): TinyTranslate any-to-any
> offline speech translation — speak one language, type another,
> direct among all 73 speech languages (82 languages with modular
> shared packs; first direction ~47 MB, each extra language
> ~10 MB, pinned SHA-256, finalized segments only, original text
> as fallback), with Mozilla Bergamot fa<->en kept as the
> light/fast fallback (~15 MB per direction)
> (docs/en/translation.md). 0.5.9: offline speech translation
> fa<->en with Bergamot. 0.5.8: shift types uppercase again in the
> Cyrillic/Greek/Armenian/Georgian keyboards (effectively
> lowercase-only in 0.5.7), and media/subtitle transcription
> misses less speech (inner/outer VAD match, gain
> normalization, suspicious-gap recovery). AvaType is
> not Persian-specific; Persian is a strength, not the
> boundary. 0.5.7: Android keyboard redesign — mic in the
> toolbar instead of oversized voice bars, rebuilt Persian
> layout, and a typeable layout for every one of the 73
> voice-supported languages (globe tap cycles, long-press
> picks; Chinese/Cantonese are Latin layouts without a
> candidate engine yet). 0.5.6: in-app updater — Android checks version.json on
> launch (6h throttle, opt-out), downloads the signed APK
> in-app, verifies SHA-256 and the signing certificate, and
> hands off to Android's native update prompt; desktop
> AppImage/Windows/macOS update via the minisign-verified
> Tauri updater (deb/rpm get verified-download guidance);
> iOS shows an honest notice. 0.5.5: a voice-typing experience
> release — core prefix-diff text synchronization (minimal range
> updates, user-edit freeze/protection, recognized text never
> silently discarded) wired into the Android IME with a
> pure-Kotlin fallback, labelled dictation states with live
> preview and best-partial recovery, session/VAD/decode
> configuration with a configurable final beam, deterministic
> paragraph segmentation, model download/resume/storage
> management, and a Persian regression suite. 0.5.4: dictation
> performance — a smart thread budget on desktop/Android/iOS
> (auto/low/balanced/max, big-core aware on Android), a parallel
> long-dictation final pass on Android, efficiency tuning and an
> official benchmark page. 0.5.3 features: a
> faster media pipeline — parallel speech-segment transcription
> with a smart thread budget, Silero VAD silence skipping,
> streaming bounded-memory decode — plus honest GPU work: a
> feasibility study, runtime GPU detection and backend selection
> in `avatype-agent` (`gpu` CLI, MCP `gpu_status`, 32 tools) with
> explicit CPU fallback until a GPU kernel is measured on real
> hardware, and Android backup/migration export-import. 0.5.2:
> pure-black premium theme system and themes as data (validated
> JSON theme format, `avatype-agent theme` CLI, MCP theme tools).
> 0.5.1: Apache-2.0 licensing after upstream TinyASR relicensed,
> Android debug builds as a separate testing app
> (`app.avatype.debug`) so signed updates install in place,
> Gboard-grade keyboard. Earlier: multilingual model packs
> registered once for all their languages (73 language codes
> across 38 packs), mixed Persian/English code-switching
> preserved, intent-aware local formatting (no cloud LLM), a full
> Android keyboard with voice dictation primary, long/streaming
> recording, and `avatype-agent`, a standalone no-GUI binary
> exposing AvaType over MCP (stdio) and a CLI for AI agents.
> Honest limits: recognition quality is not claimed equal for
> all 73 languages; GPU execution does not exist yet (detection/
> reporting only); iOS ships as a labelled simulator build only
> and its keyboard extension cannot access the microphone (Apple
> restriction) or import custom themes; Android's signed APK is
> self-signed and hosted on the project page; macOS is ad-hoc
> signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
