<div align="center">

# 🎙️ AvaType

### Glasovno tipkanje bez interneta za 73 jezika — besplatno, otvorenog koda, privatno po dizajnu

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Bez računa · Bez oblaka · Bez API ključa · Bez pretplate · Bez telemetrije**

Vaš glas nikada ne napušta vaš uređaj.

</div>

<details>
<summary>🌍 Pročitajte ovu stranicu na svojem jeziku (73 jezika)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType je besplatna aplikacija otvorenog koda za **glasovno tipkanje s
prvenstveno izvanmrežnim radom** za Linux, Windows, macOS, Android i iOS,
koju pokreću Telegramovi INT4 modeli
[TinyASR](https://github.com/dkaraush/tinyasr). Odaberite svoj jezik,
jednokratno preuzmite njegov paket modela (**36.6–46.3 MB**, provjereno
SHA-256 zbrojem) i diktirajte bilo gdje — bez interneta, bez računa i
bez praćenja. Perzijski i engleski dolaze u jednom zajedničkom paketu i
imaju prvorazrednu podršku, s punom podrškom za RTL.

## ✨ Istaknute značajke

- **73 jezika, 38 paketa modela** — od perzijskog i arapskog do
  japanskog, hindskog, ukrajinskog i kantonskog. Preuzima se samo paket
  koji odaberete.
- **Doista izvan mreže** — prepoznavanje, otkrivanje glasovne
  aktivnosti, prepoznavanje jezika i podjela na odlomke sve se izvodi
  na uređaju, na CPU-u.
- **Brzo i malo** — izmjereno ~25× brže od stvarnog vremena na CPU-u
  prijenosnog računala, 80–95 MB RAM-a, CLI od 4 MB, binarna datoteka
  za stolna računala od 21 MB.
- **Diktiranje u cijelom sustavu** — globalni prečac i umetanje teksta
  na stolnim računalima, prava glasovna tipkovnica (IME) na Androidu
  te usklađen tijek aplikacije i proširenja tipkovnice na iOS-u.
- **Tekst uživo** — djelomični rezultati u strujanju s interpunkcijom,
  velikim slovima, vremenskim oznakama riječi i otkrivanjem kraja
  govornog okreta.
- **Privatno po arhitekturi** — bez telemetrije, bez analitike, bez
  slanja zvuka, bez trajnih snimaka prema zadanim postavkama.

## 📊 Izmjerene performanse

Linux x86_64, sintetički čist govor (točnost sa stvarnim mikrofonom još
treba izmjeriti — sintetički je govor lakši):

| Test | Rezultat |
|---|---|
| Perzijski, isječak od 8,2 s | savršeno po riječima za 318 ms (RTF 0,039), prepoznavanje jezika p = 0,955 |
| Engleski, isječak od 6,8 s | savršeno po riječima za 383 ms (RTF 0,056) |
| Učitavanje modela | 0,3–0,9 s |
| Vrhunac RAM-a (uklj. VAD + LID) | 80–95 MB |
| Preuzimanje paketa perzijski + engleski | ukupno 36,6 MB |

Mjerila TinyASR-a uzvodno (nisu naša): perzijski FLEURS WER 5,5,
engleski FLEURS WER 7,8. Pojedinosti:
[Validacija TinyASR-a](tinyasr-validation.md).

## 🖥️ Platforme i status

Rani razvoj (0.2.0, još nije objavljeno). Dokazi o testiranju označeni
su pošteno — kompilirano nije isto što i fizički testirano.

| Dio | Stanje |
|---|---|
| Validacija mehanizma TinyASR (fa/en) | ✅ izmjereno na Linuxu x86_64 |
| Jezgra u Rustu (upravitelj modela, zvuk, tekst, pohrana) | ✅ jedinični + integracijski testovi |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ od početka do kraja na Linuxu |
| Aplikacija za stolna računala (Tauri 2, tamno fa/en RTL sučelje, odabir svih jezika) | ✅ gradi se u CI-ju; testiranje sa stvarnim mikrofonom/umetanjem tek slijedi |
| Aplikacija za Android + glasovna IME tipkovnica | 🟡 kôd dovršen, vrata kompilacije u CI-ju |
| Aplikacija za iOS + proširenje tipkovnice | 🟡 kôd dovršen, nepotpisana gradnja za simulator u CI-ju |
| CI/CD (testovi, paketi, APK/AAB, označena izdanja) | ✅ tijekovi rada su aktivni |

Ništa nije objavljeno na Google Playu ni u App Storeu.

## 🏗️ Kako radi

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>prepoznavanje jezika"]
    LID --> ASR["TinyASR INT4<br/>strujanje + završni prolaz"]
    ASR --> Text["Interpunkcija · vremenske oznake<br/>rječnik · normalizacija"]
    Text --> Out["⌨️ Umetni u bilo koju aplikaciju"]
    Models["📦 Paket modela 36.6–46.3 MB<br/>pričvršćen + SHA-256"] -.-> ASR
```

- **Mehanizam:** TinyASR (uključen u repozitorij, Apache-2.0).
  Točno jedan jezik po prepoznavanju; „auto" najprije pokreće
  prepoznavanje jezika.
- **Modeli:** jednokratno se preuzimaju s Hugging Facea
  (`TelegramMessenger/TinyASR`), pričvršćeni na commit u
  [`models/manifest.json`](../../models/manifest.json), s mogućnošću
  nastavka, provjereni kontrolnim zbrojem, atomski instalirani.
  Podržana je ručna/izvanmrežna instalacija iz lokalnih datoteka.
- **Stolna računala:** globalni prečac (Alt+Space) gdje to platforma
  dopušta, sistemska traka, umetanje s pričuvnim kopiranjem u
  međuspremnik. Na **Waylandu** globalnim prečacima upravlja
  kompozitor — umjesto toga povežite prečac kompozitora s
  `avatype --toggle`.
- **Android:** izvorna aplikacija plus prava glasovna tipkovnica koju
  odabirete u postavkama sustava; diktirani se tekst upisuje u bilo
  koje polje.
- **iOS:** proširenja tipkovnice ne mogu pristupiti mikrofonu
  (Appleovo ograničenje, nikada se ne zaobilazi). Snimajte u
  aplikaciji AvaType; proširenje tipkovnice umeće tekst putem
  zajedničke App Group.

## 🚀 Gradnja iz izvornog koda

```sh
# Jezgra + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # paket fa+en
cargo run --release -p avatype-cli -- download-model de     # bilo koji od 38 paketa
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Stolna računala (na Linuxu je potreban WebKitGTK, vidi bilješke o platformama)
cd apps/desktop && npm ci && npm run tauri dev
```

Android zahtijeva NDK i `cargo-ndk`; iOS zahtijeva Xcode i XcodeGen.
Vidi [arhitekturu](architecture.md) i
[bilješke o platformama](platforms.md).

## 📚 Dokumentacija

Potpuna dokumentacija na **svih 73 jezika** — otvorite svoj jezik gore
ili počnite s engleskim:

- [Istraživanje: usporedivi projekti](research.md)
- [Arhitektura](architecture.md)
- [Validacija TinyASR-a](tinyasr-validation.md)
- [Bilješke o platformama i ograničenja](platforms.md)
- [Privatnost](privacy.md)
- [Rješavanje problema](troubleshooting.md)
- [Inženjersko izvješće](engineering-report.md)

## 🔒 Privatnost

Bez računa, bez oblaka, bez API ključeva, bez telemetrije ili
analitike, bez slanja zvuka, bez umrežavanja u pozadini. Jedina mrežna
aktivnost jest jednokratno preuzimanje modela koje sami pokrenete.
Vidi [privatnost](privacy.md).

## 📄 Licenca

Apache-2.0 (vidi [LICENSE](../../LICENSE)). Kôd i modeli TinyASR-a
su Apache-2.0; Silero VAD je MIT; podaci za obuku TinyASR-a
(YODAS v3) su CC BY 3.0. Potpuno navođenje izvora u
[NOTICE](../../NOTICE).

## 🤝 Doprinosi

Vidi [CONTRIBUTING.md](../../CONTRIBUTING.md). Poboljšanja prijevoda za
bilo koji od 73 jezika vrlo su dobrodošla; tvrdnje o platformama
zahtijevaju označene dokaze o testiranju (kompilirano / jedinično /
integracijsko / emulator / fizički uređaj).

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._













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
