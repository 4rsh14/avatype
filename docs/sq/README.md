<div align="center">

# 🎙️ AvaType

### Shkrim me zë jashtë linje për 73 gjuhë — falas, me kod të hapur, privat që në projektim

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Ndërtimi për desktop](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Ndërtimi për celular](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Siguria](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![Licenca: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Pa llogari · Pa cloud · Pa çelës API · Pa abonim · Pa telemetri**

Zëri juaj nuk e lë kurrë pajisjen tuaj.

</div>

<details>
<summary>🌍 Lexojeni këtë faqe në gjuhën tuaj (73 gjuhë)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · **Shqip** · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

[← Kthehu te README kryesore (anglisht)](../../README.md)

AvaType është një aplikacion falas, me kod të hapur, për **shkrim me zë
me përparësi jashtë linje (offline-first)** për Linux, Windows, macOS,
Android dhe iOS, i mbështetur nga modelet INT4
[TinyASR](https://github.com/dkaraush/tinyasr) të Telegram. Zgjidhni
gjuhën tuaj, shkarkoni një herë paketën e modelit të saj (**36.6–46.3 MB**,
të verifikuar me SHA-256) dhe diktoni kudo — pa internet, pa llogari
dhe pa gjurmim. Persishtja dhe anglishtja vijnë në një paketë të vetme
të kombinuar dhe janë të klasit të parë, me mbështetje të plotë RTL.

## ✨ Pikat kryesore

- **73 gjuhë, 38 paketa modelesh** — nga persishtja dhe arabishtja deri
  te japonishtja, hindishtja, ukrainishtja dhe kantonishtja. Shkarkohet
  vetëm paketa që zgjidhni ju.
- **Vërtet jashtë linje** — njohja, zbulimi i aktivitetit zanor,
  identifikimi i gjuhës dhe ndarja në paragrafë kryhen të gjitha në
  pajisje, në CPU.
- **I shpejtë dhe i vogël** — i matur rreth 25× koha reale në CPU-në e
  një laptopi, 80–95 MB RAM, CLI 4 MB, binari për desktop 21 MB.
- **Diktim në të gjithë sistemin** — shkurtore globale tastiere dhe
  futje teksti në desktop, një tastierë e vërtetë zanore (IME) në
  Android dhe një rrjedhë në përputhje me rregullat, me aplikacion +
  zgjerim tastiere, në iOS.
- **Tekst i drejtpërdrejtë** — rezultate të pjesshme në transmetim
  (streaming), me pikësim, shkronja të mëdha, vulat kohore të fjalëve
  dhe zbulim të fundit të radhës së folësit.
- **Privat nga arkitektura** — pa telemetri, pa analitikë, pa ngarkim
  audioje, pa regjistrime të përhershme si parazgjedhje.

## 📊 Performanca e matur

Linux x86_64, të folur sintetik i pastër (saktësia me mikrofon real
ende duhet matur — të folurit sintetik është më i lehtë):

| Testi | Rezultati |
|---|---|
| Persisht, klip 8.2 s | pa asnjë gabim fjale në 318 ms (RTF 0.039), ID e gjuhës p = 0.955 |
| Anglisht, klip 6.8 s | pa asnjë gabim fjale në 383 ms (RTF 0.056) |
| Ngarkimi i modelit | 0.3–0.9 s |
| RAM maksimale (përfshirë VAD + LID) | 80–95 MB |
| Shkarkimi i paketës persisht + anglisht | 36.6 MB gjithsej |

Matjet e TinyASR në rrjedhën e sipërme (upstream, jo tonat): persisht
FLEURS WER 5.5, anglisht FLEURS WER 7.8. Detajet:
[Vlerësimi i TinyASR](tinyasr-validation.md).

## 🖥️ Platformat dhe gjendja

Zhvillim i hershëm (0.2.0, ende i papublikuar). Dëshmitë e testimit
etiketohen me ndershmëri — i përpiluar nuk është njësoj si i testuar
fizikisht.

| Pjesa | Gjendja |
|---|---|
| Vlerësimi i motorit TinyASR (fa/en) | ✅ i matur në Linux x86_64 |
| Bërthama Rust (menaxheri i modeleve, audio, tekst, ruajtje) | ✅ teste njësie + integrimi |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ nga fillimi në fund në Linux |
| Aplikacioni për desktop (Tauri 2, UI e errët fa/en me RTL, zgjedhës për të gjitha gjuhët) | ✅ ndërtohet në CI; testimi me mikrofon real/futje teksti në pritje |
| Aplikacioni Android + tastiera zanore IME | 🟡 kodi i plotë, portë përpilimi në CI |
| Aplikacioni iOS + zgjerimi i tastierës | 🟡 kodi i plotë, ndërtim i panënshkruar për simulator në CI |
| CI/CD (teste, paketa, APK/AAB, publikime me etiketë) | ✅ rrjedhat e punës janë aktive |

Asgjë nuk është publikuar në Google Play apo App Store.

## 🏗️ Si funksionon

```mermaid
flowchart LR
    Mic["🎤 Mikrofoni<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>ID e gjuhës"]
    LID --> ASR["TinyASR INT4<br/>transmetim + kalim përfundimtar"]
    ASR --> Text["Pikësim · vula kohore<br/>fjalor · normalizim"]
    Text --> Out["⌨️ Fut në çdo aplikacion"]
    Models["📦 Paketa e modelit 36.6–46.3 MB<br/>e fiksuar + SHA-256"] -.-> ASR
```

- **Motori:** TinyASR (i përfshirë në repo, Apache-2.0). Pikërisht
  një gjuhë për çdo njohje; «auto» ekzekuton më parë identifikimin e
  gjuhës.
- **Modelet:** shkarkohen një herë nga Hugging Face
  (`TelegramMessenger/TinyASR`), të fiksuara në një commit në
  [`models/manifest.json`](../../models/manifest.json), me mundësi
  rifillimi, të verifikuara me checksum dhe të instaluara në mënyrë
  atomike. Mbështetet edhe instalimi manual/jashtë linje nga skedarë
  lokalë.
- **Desktop:** shkurtore globale tastiere (Alt+Space) aty ku platforma
  e lejon, tabaka e sistemit (tray), futje teksti me alternativë në
  clipboard. Në **Wayland** shkurtoret globale kontrollohen nga
  kompozitori — në vend të kësaj lidhni një shkurtore të kompozitorit
  me `avatype --toggle`.
- **Android:** aplikacion vendas (native) plus një tastierë e vërtetë
  zanore që e zgjidhni në cilësimet e sistemit; teksti i diktuar
  vendoset në çdo fushë.
- **iOS:** zgjerimet e tastierës nuk mund të kenë qasje në mikrofon
  (kufizim i Apple, që nuk anashkalohet kurrë). Regjistroni në
  aplikacionin AvaType; zgjerimi i tastierës e fut tekstin përmes
  App Group të përbashkët.

## 🚀 Ndërtimi nga kodi burimor

```sh
# Bërthama + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # paketa fa+en
cargo run --release -p avatype-cli -- download-model de     # cilado nga 38 paketat
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (në Linux nevojitet WebKitGTK, shihni shënimet për platformat)
cd apps/desktop && npm ci && npm run tauri dev
```

Android ka nevojë për NDK dhe `cargo-ndk`; iOS ka nevojë për Xcode dhe
XcodeGen. Shihni [arkitekturën](architecture.md) dhe
[shënimet për platformat](platforms.md).

## 📚 Dokumentacioni

Dokumentacion i plotë në **të 73 gjuhët** — hapni gjuhën tuaj më sipër,
ose filloni me anglishten:

- [Kërkimi: projekte të krahasueshme](research.md)
- [Arkitektura](architecture.md)
- [Vlerësimi i TinyASR](tinyasr-validation.md)
- [Shënime për platformat dhe kufizimet](platforms.md)
- [Privatësia](privacy.md)
- [Zgjidhja e problemeve](troubleshooting.md)
- [Raporti inxhinierik](engineering-report.md)

## 🔒 Privatësia

Pa llogari, pa cloud, pa çelësa API, pa telemetri apo analitikë, pa
ngarkim audioje, pa rrjet në sfond. Aktiviteti i vetëm i rrjetit është
shkarkimi një herë i modelit, që e nisni ju. Shihni
[privatësinë](privacy.md).

## 📄 Licenca

Apache-2.0 (shihni [LICENSE](../../LICENSE)). Kodi dhe modelet e
TinyASR janë Apache-2.0; Silero VAD është MIT; të dhënat e
trajnimit të TinyASR (YODAS v3) janë CC BY 3.0. Atribuimi i plotë në
[NOTICE](../../NOTICE).

## 🤝 Kontributi

Shihni [CONTRIBUTING.md](../../CONTRIBUTING.md). Përmirësimet e
përkthimit për cilëndo nga 73 gjuhët janë shumë të mirëpritura;
pretendimet për platformat kanë nevojë për dëshmi testimi të
etiketuara (i përpiluar / njësie / integrimi / emulator / fizik).

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._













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
