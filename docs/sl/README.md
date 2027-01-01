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
