<div align="center">

# 🎙️ AvaType

### Hlasové psaní offline pro 73 jazyků — zdarma, open source, soukromí v základu návrhu

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Žádný účet · Žádný cloud · Žádný API klíč · Žádné předplatné · Žádná telemetrie**

Váš hlas nikdy neopustí vaše zařízení.

</div>

<details>
<summary>🌍 Přečtěte si tuto stránku ve svém jazyce (73 jazyků)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType je bezplatná, open-source aplikace pro **hlasové psaní fungující
především offline** pro Linux, Windows, macOS, Android a iOS, poháněná
modely INT4 [TinyASR](https://github.com/dkaraush/tinyasr) od Telegramu.
Vyberte si svůj jazyk, jednou si stáhněte jeho balíček modelu
(**36.6–46.3 MB**, ověřený pomocí SHA-256) a diktujte kdekoli — bez internetu,
bez účtu a bez sledování. Perština a angličtina jsou dodávány v jednom
kombinovaném balíčku a mají plnou podporu, včetně plné podpory RTL.

## ✨ Hlavní přednosti

- **73 jazyků, 38 balíčků modelů** — od perštiny a arabštiny po
  japonštinu, hindštinu, ukrajinštinu a kantonštinu. Stahuje se pouze
  balíček, který si zvolíte.
- **Opravdu offline** — rozpoznávání, detekce hlasové aktivity,
  identifikace jazyka i členění do odstavců běží vše v zařízení na CPU.
- **Rychlé a malé** — naměřeno ~25× rychleji než v reálném čase na CPU
  notebooku, 80–95 MB RAM, 4 MB CLI, 21 MB desktopový binární soubor.
- **Diktování v celém systému** — globální klávesová zkratka a vkládání
  textu na desktopu, skutečná hlasová klávesnice (IME) na Androidu a
  vyhovující postup aplikace + rozšíření klávesnice na iOS.
- **Živý text** — průběžné částečné výsledky s interpunkcí, velkými
  písmeny, časovými značkami slov a detekcí konce promluvy.
- **Soukromí díky architektuře** — žádná telemetrie, žádná analytika,
  žádné nahrávání zvuku na server, žádné trvalé nahrávky ve výchozím
  nastavení.

## 📊 Naměřený výkon

Linux x86_64, syntetická čistá řeč (přesnost s reálným mikrofonem je
teprve třeba změřit — syntetická řeč je snazší):

| Test | Výsledek |
|---|---|
| Perština, klip 8.2 s | bez jediné chyby ve slovech za 318 ms (RTF 0.039), identifikace jazyka p = 0.955 |
| Angličtina, klip 6.8 s | bez jediné chyby ve slovech za 383 ms (RTF 0.056) |
| Načtení modelu | 0.3–0.9 s |
| Špičková RAM (vč. VAD + LID) | 80–95 MB |
| Stažení balíčku perština + angličtina | celkem 36.6 MB |

Benchmarky TinyASR od upstreamu (ne naše): perština FLEURS WER 5.5,
angličtina FLEURS WER 7.8. Podrobnosti:
[Ověření TinyASR](tinyasr-validation.md).

## 🖥️ Platformy a stav

Raný vývoj (0.2.0, zatím nevydáno). Důkazy z testování jsou označovány
poctivě — zkompilované není totéž co fyzicky otestované.

| Část | Stav |
|---|---|
| Ověření enginu TinyASR (fa/en) | ✅ změřeno na Linuxu x86_64 |
| Jádro v Rustu (správce modelů, zvuk, text, úložiště) | ✅ jednotkové + integrační testy |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ end-to-end na Linuxu |
| Desktopová aplikace (Tauri 2, tmavé fa/en RTL UI, výběr všech jazyků) | ✅ sestavuje se v CI; testování s reálným mikrofonem/vkládáním čeká |
| Aplikace pro Android + hlasová IME klávesnice | 🟡 kód hotový, kompilační brána v CI |
| Aplikace pro iOS + rozšíření klávesnice | 🟡 kód hotový, nepodepsané sestavení pro simulátor v CI |
| CI/CD (testy, balíčky, APK/AAB, vydání s tagy) | ✅ workflow běží |

Nic není publikováno na Google Play ani v App Store.

## 🏗️ Jak to funguje

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>identifikace jazyka"]
    LID --> ASR["TinyASR INT4<br/>streamování + finální průchod"]
    ASR --> Text["Interpunkce · časové značky<br/>slovník · normalizace"]
    Text --> Out["⌨️ Vložení do libovolné aplikace"]
    Models["📦 Balíček modelu 36.6–46.3 MB<br/>připnutý + SHA-256"] -.-> ASR
```

- **Engine:** TinyASR (vendored, Apache-2.0). Přesně jeden jazyk
  na jedno rozpoznávání; režim „auto“ nejprve spustí identifikaci jazyka.
- **Modely:** jednou stažené z Hugging Face
  (`TelegramMessenger/TinyASR`), připnuté ke commitu v souboru
  [`models/manifest.json`](../../models/manifest.json), s možností
  pokračování stahování, ověřené kontrolním součtem, atomicky
  nainstalované. Podporována je ruční/offline instalace z místních
  souborů.
- **Desktop:** globální klávesová zkratka (Alt+Space), kde to platforma
  dovoluje, systémová lišta (tray), vkládání se zálohou přes schránku.
  Na **Waylandu** jsou globální zkratky řízeny kompozitorem — místo
  toho si navažte zkratku kompozitoru na `avatype --toggle`.
- **Android:** nativní aplikace plus skutečná hlasová klávesnice, kterou
  si vyberete v systémovém nastavení; nadiktovaný text se vloží do
  libovolného pole.
- **iOS:** rozšíření klávesnice nemají přístup k mikrofonu (omezení
  Applu, nikdy neobcházené). Nahrávejte v aplikaci AvaType; rozšíření
  klávesnice vloží text prostřednictvím sdílené App Group.

## 🚀 Sestavení ze zdrojového kódu

```sh
# Jádro + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # balíček fa+en
cargo run --release -p avatype-cli -- download-model de     # kterýkoli z 38 balíčků
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (na Linuxu je potřeba WebKitGTK, viz poznámky k platformám)
cd apps/desktop && npm ci && npm run tauri dev
```

Android potřebuje NDK a `cargo-ndk`; iOS potřebuje Xcode a XcodeGen.
Viz [architektura](architecture.md) a
[poznámky k platformám](platforms.md).

## 📚 Dokumentace

Úplná dokumentace ve **všech 73 jazycích** — otevřete si výše svůj
jazyk, nebo začněte češtinou:

- [Výzkum: srovnatelné projekty](research.md)
- [Architektura](architecture.md)
- [Ověření TinyASR](tinyasr-validation.md)
- [Poznámky k platformám a omezení](platforms.md)
- [Soukromí](privacy.md)
- [Řešení problémů](troubleshooting.md)
- [Technická zpráva](engineering-report.md)

## 🔒 Soukromí

Žádný účet, žádný cloud, žádné API klíče, žádná telemetrie ani
analytika, žádné nahrávání zvuku na server, žádná síťová aktivita na
pozadí. Jedinou síťovou aktivitou je jednorázové stažení modelu, které
spustíte vy. Viz [soukromí](privacy.md).

## 📄 Licence

Apache-2.0 (viz [LICENSE](../../LICENSE)). Kód a modely TinyASR
jsou Apache-2.0; Silero VAD je MIT; trénovací data TinyASR
(YODAS v3) jsou CC BY 3.0. Úplné uvedení autorství v souboru
[NOTICE](../../NOTICE).

## 🤝 Přispívání

Viz [CONTRIBUTING.md](../../CONTRIBUTING.md). Vylepšení překladů pro
kterýkoli ze 73 jazyků jsou velmi vítána; tvrzení o platformách
potřebují označené důkazy z testování (compiled / unit / integration /
emulator / physical).

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._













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
