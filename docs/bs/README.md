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
<summary>🌍 Pročitajte ovu stranicu na svom jeziku (73 jezika)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType je besplatna aplikacija otvorenog koda za **glasovno tipkanje prvenstveno bez interneta (offline-first)** za
Linux, Windows, macOS, Android i iOS, koju pokreću Telegramovi
[TinyASR](https://github.com/dkaraush/tinyasr) INT4 modeli. Odaberite svoj
jezik, jednom preuzmite njegov paket modela (**36.6–46.3 MB**, provjeren SHA-256 kontrolnim zbrojem),
i diktirajte bilo gdje — bez interneta, bez računa i bez praćenja.
Perzijski i engleski dolaze u jednom kombiniranom paketu i imaju punu podršku,
uz potpunu podršku za RTL (pisanje zdesna nalijevo).

## ✨ Istaknute značajke

- **73 jezika, 38 paketa modela** — od perzijskog i arapskog do
  japanskog, hindija, ukrajinskog i kantonskog. Preuzima se samo paket koji
  odaberete.
- **Zaista bez interneta** — prepoznavanje, detekcija glasovne aktivnosti, identifikacija
  jezika i podjela u odlomke, sve radi na uređaju, na CPU-u.
- **Brzo i malo** — izmjereno ~25× brže od stvarnog vremena na CPU-u prijenosnog računala,
  80–95 MB RAM-a, 4 MB CLI, 21 MB binarna datoteka za desktop.
- **Diktiranje u cijelom sistemu** — globalna prečica i umetanje teksta na
  desktopu, prava glasovna tastatura (IME) na Androidu i usklađen
  tok aplikacije + proširenja tastature na iOS-u.
- **Tekst uživo** — djelomični rezultati u toku (streaming) s interpunkcijom,
  velikim slovima, vremenskim oznakama riječi i detekcijom kraja izgovora.
- **Privatno po arhitekturi** — bez telemetrije, bez analitike, bez otpremanja
  zvuka, bez trajnih snimaka po zadanom.

## 📊 Izmjerene performanse

Linux x86_64, sintetički čist govor (tačnost sa stvarnim mikrofonom tek
treba izmjeriti — sintetički govor je lakši):

| Test | Rezultat |
|---|---|
| Perzijski, isječak od 8.2 s | bez greške u riječima za 318 ms (RTF 0.039), identifikacija jezika p = 0.955 |
| Engleski, isječak od 6.8 s | bez greške u riječima za 383 ms (RTF 0.056) |
| Učitavanje modela | 0.3–0.9 s |
| Najveća potrošnja RAM-a (uključujući VAD + LID) | 80–95 MB |
| Preuzimanje paketa perzijski + engleski | ukupno 36.6 MB |

Benchmarkovi uzvodnog (upstream) TinyASR-a (nisu naši): perzijski FLEURS WER 5.5,
engleski FLEURS WER 7.8. Detalji:
[Validacija TinyASR-a](tinyasr-validation.md).

## 🖥️ Platforme i status

Rani razvoj (0.2.0, još neobjavljeno). Dokazi iz testiranja označeni su
pošteno — kompilirano nije isto što i fizički testirano.

| Dio | Stanje |
|---|---|
| Validacija TinyASR enginea (fa/en) | ✅ izmjereno na Linuxu x86_64 |
| Rust jezgro (upravitelj modela, zvuk, tekst, pohrana) | ✅ jedinični + integracioni testovi |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ od početka do kraja na Linuxu |
| Desktop aplikacija (Tauri 2, tamni fa/en RTL korisnički interfejs, odabir svih jezika) | ✅ gradi se u CI-ju; testiranje sa stvarnim mikrofonom/umetanjem tek predstoji |
| Android aplikacija + glasovna IME tastatura | 🟡 kod je završen, kapija kompiliranja u CI-ju |
| iOS aplikacija + proširenje tastature | 🟡 kod je završen, nepotpisana izgradnja za simulator u CI-ju |
| CI/CD (testovi, paketi, APK/AAB, označena izdanja) | ✅ workflowi su aktivni |

Ništa nije objavljeno na Google Playu ni u App Storeu.

## 🏗️ Kako radi

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>identifikacija jezika"]
    LID --> ASR["TinyASR INT4<br/>streaming + završni prolaz"]
    ASR --> Text["Interpunkcija · vremenske oznake<br/>rječnik · normalizacija"]
    Text --> Out["⌨️ Umetni u bilo koju aplikaciju"]
    Models["📦 Paket modela 36.6–46.3 MB<br/>fiksiran + SHA-256"] -.-> ASR
```

- **Engine:** TinyASR (uključen u repozitorij, Apache-2.0). Tačno jedan
  jezik po prepoznavanju; „auto“ prvo pokreće identifikaciju jezika.
- **Modeli:** jednom se preuzimaju s Hugging Facea
  (`TelegramMessenger/TinyASR`), fiksirani na jedan commit u
  [`models/manifest.json`](../../models/manifest.json), mogu se nastaviti nakon prekida,
  provjeravaju se kontrolnim zbrojem i instaliraju atomski. Podržana je i ručna/offline instalacija
  iz lokalnih datoteka.
- **Desktop:** globalna prečica (Alt+Space) gdje to platforma dopušta,
  sistemska traka (tray), umetanje s rezervnim rješenjem putem međuspremnika (clipboard). Na **Waylandu** globalne
  prečice kontrolira kompozitor — umjesto toga povežite prečicu kompozitora
  s naredbom `avatype --toggle`.
- **Android:** izvorna (native) aplikacija plus prava glasovna tastatura koju birate u
  postavkama sistema; diktirani tekst se upisuje u bilo koje polje.
- **iOS:** proširenja tastature ne mogu pristupiti mikrofonu (Appleovo
  ograničenje, nikada se ne zaobilazi). Snimajte u aplikaciji AvaType; proširenje
  tastature umeće tekst putem dijeljene App Group.

## 🚀 Izgradnja iz izvornog koda

```sh
# Jezgro + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en paket
cargo run --release -p avatype-cli -- download-model de     # bilo koji od 38 paketa
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (na Linuxu je potreban WebKitGTK, pogledajte bilješke o platformama)
cd apps/desktop && npm ci && npm run tauri dev
```

Za Android su potrebni NDK i `cargo-ndk`; za iOS su potrebni Xcode i XcodeGen.
Pogledajte [arhitekturu](architecture.md) i
[bilješke o platformama](platforms.md).

## 📚 Dokumentacija

Potpuna dokumentacija na **svih 73 jezika** — otvorite svoj jezik iznad,
ili počnite od engleskog:

- [Istraživanje: uporedivi projekti](research.md)
- [Arhitektura](architecture.md)
- [Validacija TinyASR-a](tinyasr-validation.md)
- [Bilješke o platformama i ograničenja](platforms.md)
- [Privatnost](privacy.md)
- [Rješavanje problema](troubleshooting.md)
- [Inženjerski izvještaj](engineering-report.md)

## 🔒 Privatnost

Bez računa, bez oblaka, bez API ključeva, bez telemetrije ili analitike, bez
otpremanja zvuka, bez mrežne aktivnosti u pozadini. Jedina mrežna aktivnost je
jednokratno preuzimanje modela koje vi pokrenete. Pogledajte [privatnost](privacy.md).

## 📄 Licenca

Apache-2.0 (pogledajte [LICENSE](../../LICENSE)). Kod i modeli TinyASR-a
su Apache-2.0; Silero VAD je MIT; podaci za obuku TinyASR-a
(YODAS v3) su CC BY 3.0. Potpuno navođenje zasluga u [NOTICE](../../NOTICE).

## 🤝 Doprinos

Pogledajte [CONTRIBUTING.md](../../CONTRIBUTING.md). Poboljšanja prijevoda za
bilo koji od 73 jezika veoma su dobrodošla; tvrdnje o platformama trebaju
označene dokaze iz testiranja (kompilirano / jedinično / integraciono / emulator /
fizičko).

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._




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
