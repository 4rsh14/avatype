<div align="center">

# 🎙️ AvaType

### Hlasové písanie offline pre 73 jazykov — bezplatné, s otvoreným zdrojovým kódom, súkromné už svojím návrhom

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Žiadny účet · Žiadny cloud · Žiadny kľúč API · Žiadne predplatné · Žiadna telemetria**

Váš hlas nikdy neopustí vaše zariadenie.

</div>

<details>
<summary>🌍 Prečítajte si túto stránku vo svojom jazyku (73 jazykov)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType je bezplatná aplikácia s otvoreným zdrojovým kódom na **hlasové
písanie fungujúce predovšetkým offline** pre Linux, Windows, macOS, Android
a iOS, poháňaná modelmi [TinyASR](https://github.com/dkaraush/tinyasr) INT4
od Telegramu. Vyberte si jazyk, raz si stiahnite jeho balík modelu
(**36.6–46.3 MB**, overený pomocou SHA-256) a diktujte kdekoľvek — bez internetu,
bez účtu a bez sledovania. Perzština a angličtina sa dodávajú v jednom
spoločnom balíku a sú plnohodnotne podporované, s úplnou podporou RTL.

## ✨ Hlavné prednosti

- **73 jazykov, 38 balíkov modelov** — od perzštiny a arabčiny po
  japončinu, hindčinu, ukrajinčinu a kantončinu. Sťahuje sa len balík,
  ktorý si vyberiete.
- **Skutočne offline** — rozpoznávanie, detekcia hlasovej aktivity,
  identifikácia jazyka aj členenie na odseky bežia celé v zariadení na CPU.
- **Rýchle a malé** — namerané ~25× rýchlejšie ako v reálnom čase na CPU
  notebooku, 80–95 MB RAM, 4 MB CLI, 21 MB binárny súbor pre desktop.
- **Diktovanie v celom systéme** — globálna klávesová skratka a vkladanie
  textu na desktope, skutočná hlasová klávesnica (IME) na Androide a na
  iOS vyhovujúci postup s aplikáciou a rozšírením klávesnice.
- **Živý text** — priebežné čiastočné výsledky s interpunkciou, veľkými
  písmenami, časovými značkami slov a detekciou konca prehovoru.
- **Súkromné svojou architektúrou** — žiadna telemetria, žiadna analytika,
  žiadne nahrávanie zvuku na server, v predvolenom nastavení žiadne trvalé
  nahrávky.

## 📊 Nameraný výkon

Linux x86_64, syntetická čistá reč (presnosť so skutočným mikrofónom ešte
treba namerať — syntetická reč je ľahšia):

| Test | Výsledok |
|---|---|
| Perzština, klip 8.2 s | bezchybné slová za 318 ms (RTF 0.039), identifikácia jazyka p = 0.955 |
| Angličtina, klip 6.8 s | bezchybné slová za 383 ms (RTF 0.056) |
| Načítanie modelu | 0.3–0.9 s |
| Maximálna RAM (vrátane VAD + LID) | 80–95 MB |
| Stiahnutie balíka perzština + angličtina | celkovo 36.6 MB |

Benchmarky TinyASR od pôvodného projektu (nie naše): perzština FLEURS
WER 5.5, angličtina FLEURS WER 7.8. Podrobnosti:
[validácia TinyASR](tinyasr-validation.md).

## 🖥️ Platformy a stav

Raný vývoj (0.2.0, zatiaľ nevydané). Dôkazy z testovania sú označené
poctivo — skompilované nie je to isté ako fyzicky otestované.

| Časť | Stav |
|---|---|
| Validácia enginu TinyASR (fa/en) | ✅ namerané na Linuxe x86_64 |
| Jadro v Ruste (správca modelov, zvuk, text, úložisko) | ✅ jednotkové + integračné testy |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ od začiatku do konca na Linuxe |
| Desktopová aplikácia (Tauri 2, tmavé používateľské rozhranie fa/en RTL, výber zo všetkých jazykov) | ✅ zostavuje sa v CI; testovanie so skutočným mikrofónom/vkladaním čaká |
| Aplikácia pre Android + hlasová klávesnica IME | 🟡 kód je hotový, kompilačná brána v CI |
| Aplikácia pre iOS + rozšírenie klávesnice | 🟡 kód je hotový, nepodpísané zostavenie pre simulátor v CI |
| CI/CD (testy, balíky, APK/AAB, označené vydania) | ✅ pracovné postupy sú aktívne |

Nič nie je zverejnené v Google Play ani v App Store.

## 🏗️ Ako to funguje

```mermaid
flowchart LR
    Mic["🎤 Mikrofón<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>identifikácia jazyka"]
    LID --> ASR["TinyASR INT4<br/>priebežné + záverečné spracovanie"]
    ASR --> Text["Interpunkcia · časové značky<br/>slovník · normalizácia"]
    Text --> Out["⌨️ Vloženie do ľubovoľnej aplikácie"]
    Models["📦 Balík modelu 36.6–46.3 MB<br/>pripnutý + SHA-256"] -.-> ASR
```

- **Engine:** TinyASR (pripojený ako vendored, Apache-2.0). Presne
  jeden jazyk na jedno rozpoznávanie; „auto“ najprv spustí identifikáciu
  jazyka.
- **Modely:** stiahnu sa raz z Hugging Face
  (`TelegramMessenger/TinyASR`), sú pripnuté ku commitu v súbore
  [`models/manifest.json`](../../models/manifest.json), dajú sa obnoviť po
  prerušení, overujú sa kontrolným súčtom a inštalujú atomicky. Podporovaná
  je aj manuálna/offline inštalácia z lokálnych súborov.
- **Desktop:** globálna klávesová skratka (Alt+Space) tam, kde to platforma
  umožňuje, systémová lišta, vkladanie so záložným použitím schránky. Na
  **Waylande** ovládajú globálne skratky kompozitory — namiesto toho
  naviažte skratku kompozitora na `avatype --toggle`.
- **Android:** natívna aplikácia plus skutočná hlasová klávesnica, ktorú si
  vyberiete v systémových nastaveniach; nadiktovaný text sa vloží do
  ľubovoľného poľa.
- **iOS:** rozšírenia klávesnice nemajú prístup k mikrofónu (obmedzenie
  Apple, ktoré sa nikdy neobchádza). Nahrávajte v aplikácii AvaType;
  rozšírenie klávesnice vloží text prostredníctvom zdieľanej App Group.

## 🚀 Zostavenie zo zdrojového kódu

```sh
# Jadro + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # balík fa+en
cargo run --release -p avatype-cli -- download-model de     # ktorýkoľvek z 38 balíkov
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (na Linuxe je potrebný WebKitGTK, pozrite poznámky k platformám)
cd apps/desktop && npm ci && npm run tauri dev
```

Android potrebuje NDK a `cargo-ndk`; iOS potrebuje Xcode a XcodeGen.
Pozrite si [architektúru](architecture.md) a
[poznámky k platformám](platforms.md).

## 📚 Dokumentácia

Úplná dokumentácia vo **všetkých 73 jazykoch** — otvorte si svoj jazyk
vyššie, alebo začnite angličtinou:

- [Výskum: porovnateľné projekty](research.md)
- [Architektúra](architecture.md)
- [Validácia TinyASR](tinyasr-validation.md)
- [Poznámky a obmedzenia platforiem](platforms.md)
- [Súkromie](privacy.md)
- [Riešenie problémov](troubleshooting.md)
- [Inžinierska správa](engineering-report.md)

## 🔒 Súkromie

Žiadny účet, žiadny cloud, žiadne kľúče API, žiadna telemetria ani
analytika, žiadne nahrávanie zvuku na server, žiadna sieťová aktivita na
pozadí. Jediná sieťová aktivita je jednorazové stiahnutie modelu, ktoré
spustíte vy. Pozrite si [súkromie](privacy.md).

## 📄 Licencia

Apache-2.0 (pozrite [LICENSE](../../LICENSE)). Kód a modely TinyASR
sú pod Apache-2.0; Silero VAD je MIT; trénovacie dáta TinyASR
(YODAS v3) sú CC BY 3.0. Úplné uvedenie autorstva je v súbore
[NOTICE](../../NOTICE).

## 🤝 Prispievanie

Pozrite si [CONTRIBUTING.md](../../CONTRIBUTING.md). Vylepšenia prekladov
do ktoréhokoľvek zo 73 jazykov sú veľmi vítané; tvrdenia o platformách
potrebujú označené dôkazy z testovania (skompilované / jednotkové /
integračné / emulátor / fyzické zariadenie).

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._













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
