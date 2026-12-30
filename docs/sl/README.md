<div align="center">

# 🎙️ AvaType

### Glasovno tipkanje brez povezave za 73 jezikov — brezplačno, odprtokodno, zasebno že po zasnovi

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Brez računa · Brez oblaka · Brez ključa API · Brez naročnine · Brez telemetrije**

Vaš glas nikoli ne zapusti vaše naprave.

</div>

<details>
<summary>🌍 Preberite to stran v svojem jeziku (73 jezikov)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType je brezplačna, odprtokodna aplikacija za **glasovno tipkanje, ki deluje najprej brez povezave** za Linux, Windows, macOS, Android in iOS, ki jo poganjajo Telegramovi modeli INT4 [TinyASR](https://github.com/dkaraush/tinyasr). Izberite svoj jezik, enkrat prenesite njegov paket modela (**36.6–46.3 MB**, preverjeno s SHA-256) in narekujte kjer koli — brez interneta, brez računa in brez sledenja. Perzijščina in angleščina sta v enem skupnem paketu in sta prvorazredni, s polno podporo za RTL.

## ✨ Poudarki

- **73 jezikov, 38 paketov modelov** — od perzijščine in arabščine do japonščine, hindujščine, ukrajinščine in kantonščine. Prenese se le paket, ki ga izberete.
- **Resnično brez povezave** — prepoznavanje, zaznavanje glasovne dejavnosti, prepoznavanje jezika in razdelitev na odstavke tečejo na napravi, na procesorju.
- **Hitro in majhno** — izmerjeno ~25× realnega časa na procesorju prenosnika, 80–95 MB RAM-a, 4 MB CLI, 21 MB namizna binarna datoteka.
- **Narekovanje po vsem sistemu** — globalna bližnjica in vstavljanje besedila na namizju, prava glasovna tipkovnica (IME) v Androidu ter skladen potek aplikacije in razširitve tipkovnice v iOS-u.
- **Besedilo v živo** — pretočni delni rezultati z ločili, velikimi začetnicami, časovnimi žigi besed in zaznavanjem konca izjave.
- **Zasebno po arhitekturi** — brez telemetrije, brez analitike, brez nalaganja zvoka, brez trajnih posnetkov privzeto.

## 📊 Izmerjena zmogljivost

Linux x86_64, sintetični čisti govor (natančnost s pravim mikrofonom je še treba izmeriti — sintetični govor je lažji):

| Test | Rezultat |
|---|---|
| Perzijščina, posnetek 8.2 s | brez napak v besedah v 318 ms (RTF 0.039), prepoznavanje jezika p = 0.955 |
| Angleščina, posnetek 6.8 s | brez napak v besedah v 383 ms (RTF 0.056) |
| Nalaganje modela | 0.3–0.9 s |
| Največ RAM-a (vklj. VAD + LID) | 80–95 MB |
| Prenos paketa perzijščina + angleščina | skupaj 36.6 MB |

Primerjalni testi TinyASR pri viru (niso naši): perzijščina FLEURS WER 5.5, angleščina FLEURS WER 7.8. Podrobnosti: [Validacija TinyASR](tinyasr-validation.md).

## 🖥️ Platforme in stanje

Zgodnji razvoj (0.2.0, še ni izdano). Dokazi o testiranju so označeni pošteno — prevedeno ni isto kot fizično testirano.

| Del | Stanje |
|---|---|
| Validacija mehanizma TinyASR (fa/en) | ✅ izmerjeno na Linuxu x86_64 |
| Jedro v Rustu (upravljanje modelov, zvok, besedilo, shranjevanje) | ✅ testi enot + integracijski testi |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ od začetka do konca na Linuxu |
| Namizna aplikacija (Tauri 2, temen vmesnik fa/en RTL, izbirnik vseh jezikov) | ✅ se zgradi v CI; testiranje s pravim mikrofonom/vstavljanjem še čaka |
| Aplikacija za Android + glasovna tipkovnica IME | 🟡 koda končana, vrata prevajanja v CI |
| Aplikacija za iOS + razširitev tipkovnice | 🟡 koda končana, nepodpisana gradnja za simulator v CI |
| CI/CD (testi, paketi, APK/AAB, označene izdaje) | ✅ poteki delujejo |

Nič ni objavljeno v Google Play ali App Store.

## 🏗️ Kako deluje

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>prepoznavanje jezika"]
    LID --> ASR["TinyASR INT4<br/>pretakanje + končni prehod"]
    ASR --> Text["Ločila · časovni žigi<br/>slovar · normalizacija"]
    Text --> Out["⌨️ Vstavljanje v katero koli aplikacijo"]
    Models["📦 Paket modela 36.6–46.3 MB<br/>pripet + SHA-256"] -.-> ASR
```

- **Mehanizem:** TinyASR (vendored, Apache-2.0). Natanko en jezik na prepoznavanje; »auto« najprej zažene prepoznavanje jezika.
- **Modeli:** enkrat preneseni s Hugging Face (`TelegramMessenger/TinyASR`), pripeti na commit v [`models/manifest.json`](../../models/manifest.json), z možnostjo nadaljevanja, preverjeni s kontrolno vsoto, nameščeni atomarno. Podprta je ročna/namestitev brez povezave iz lokalnih datotek.
- **Namizje:** globalna bližnjica (Alt+Space), kjer platforma to dovoljuje, sistemska vrstica, vstavljanje z rezervno možnostjo odložišča. V **Waylandu** globalne bližnjice nadzoruje skladalnik — namesto tega vežite bližnjico skladalnika na `avatype --toggle`.
- **Android:** izvorna aplikacija in prava glasovna tipkovnica, ki jo izberete v sistemskih nastavitvah; narekovano besedilo se vnese v katero koli polje.
- **iOS:** razširitve tipkovnice ne morejo dostopati do mikrofona (omejitev Appla, ki se nikoli ne obide). Snemajte v aplikaciji AvaType; razširitev tipkovnice vstavi besedilo prek skupne skupine App Group.

## 🚀 Gradnja iz izvorne kode

```sh
# Jedro + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # paket fa+en
cargo run --release -p avatype-cli -- download-model de     # kateri koli od 38 paketov
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Namizje (na Linuxu je potreben WebKitGTK, glejte opombe o platformah)
cd apps/desktop && npm ci && npm run tauri dev
```

Android potrebuje NDK in `cargo-ndk`; iOS potrebuje Xcode in XcodeGen. Glejte [arhitekturo](architecture.md) in [opombe o platformah](platforms.md).

## 📚 Dokumentacija

Celotna dokumentacija v **vseh 73 jezikih** — odprite svoj jezik zgoraj ali začnite z angleščino:

- [Raziskava: primerljivi projekti](research.md)
- [Arhitektura](architecture.md)
- [Validacija TinyASR](tinyasr-validation.md)
- [Opombe o platformah in omejitve](platforms.md)
- [Zasebnost](privacy.md)
- [Odpravljanje težav](troubleshooting.md)
- [Inženirsko poročilo](engineering-report.md)

## 🔒 Zasebnost

Brez računa, brez oblaka, brez ključev API, brez telemetrije ali analitike, brez nalaganja zvoka, brez omrežnega delovanja v ozadju. Edina omrežna dejavnost je enkratni prenos modela, ki ga zaženete vi. Glejte [zasebnost](privacy.md).

## 📄 Licenca

Apache-2.0 (glejte [LICENSE](../../LICENSE)). Koda in modeli TinyASR so Apache-2.0; Silero VAD je MIT; podatki za učenje TinyASR (YODAS v3) so CC BY 3.0. Celotna navedba v [NOTICE](../../NOTICE).

## 🤝 Sodelovanje

Glejte [CONTRIBUTING.md](../../CONTRIBUTING.md). Izboljšave prevodov za kateri koli od 73 jezikov so zelo dobrodošle; trditve o platformah potrebujejo označene dokaze o testiranju (compiled / unit / integration / emulator / physical).

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._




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
