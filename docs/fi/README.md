<div align="center">

# 🎙️ AvaType

### Offline-äänikirjoitus 73 kielelle — ilmainen, avoimen lähdekoodin, yksityinen jo suunnittelultaan

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Ei tiliä · Ei pilveä · Ei API-avainta · Ei tilausta · Ei telemetriaa**

Äänesi ei koskaan poistu laitteeltasi.

</div>

<details>
<summary>🌍 Lue tämä sivu omalla kielelläsi (73 kieltä)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType on ilmainen, avoimen lähdekoodin, **offline-ensin-periaatteella toimiva äänikirjoitussovellus** Linuxille, Windowsille, macOSille, Androidille ja iOSille, ja sen voimanlähteenä ovat Telegramin [TinyASR](https://github.com/dkaraush/tinyasr) INT4 -mallit. Valitse kielesi, lataa sen mallipaketti kerran (**36.6–46.3 MB**, SHA-256-tarkistettu), ja sanele missä tahansa — ilman internetiä, ilman tiliä ja ilman seurantaa. Persia ja englanti toimitetaan yhdessä yhdistetyssä paketissa ja ovat ensiluokkaisia, täydellä RTL-tuella.

## ✨ Kohokohdat

- **73 kieltä, 38 mallipakettia** — persiasta ja arabiasta japaniin, hindiin, ukrainaan ja kantoninkiinaan. Vain valitsemasi paketti ladataan.
- **Aidosti offline** — tunnistus, ääniaktiivisuuden tunnistus, kielen tunnistus ja kappalejakaminen toimivat kaikki laitteella suorittimella.
- **Nopea ja pieni** — mitattuna ~25× reaaliaika kannettavan suorittimella, 80–95 MB RAM-muistia, 4 MB:n CLI, 21 MB:n työpöytäbinääri.
- **Järjestelmänlaajuinen sanelu** — yleinen pikanäppäin ja tekstin lisäys työpöydällä, oikea ääninäppäimistö (IME) Androidilla ja sääntöjenmukainen sovellus + näppäimistölaajennus -kulku iOSilla.
- **Reaaliaikainen teksti** — suoratoistetut osittaiset tulokset välimerkkeineen, isojen kirjainten käytön, sanojen aikaleimojen ja puheenvuoron päättymisen tunnistuksen kanssa.
- **Yksityinen arkkitehtuuriltaan** — ei telemetriaa, ei analytiikkaa, ei äänen latausta palvelimelle, ei pysyviä tallenteita oletuksena.

## 📊 Mitattu suorituskyky

Linux x86_64, synteettinen puhdas puhe (oikean mikrofonin tarkkuus on vielä mitattava — synteettinen puhe on helpompaa):

| Testi | Tulos |
|---|---|
| Persia, 8,2 s:n klippi | sanantarkka 318 ms:ssa (RTF 0,039), kielentunnistus p = 0,955 |
| Englanti, 6,8 s:n klippi | sanantarkka 383 ms:ssa (RTF 0,056) |
| Mallin lataus | 0,3–0,9 s |
| RAM-huippu (sis. VAD + LID) | 80–95 MB |
| Persia + englanti -paketin lataus | 36,6 MB yhteensä |

TinyASR:n ylävirran vertailuarvot (eivät meidän): persian FLEURS WER 5,5, englannin FLEURS WER 7,8. Tarkemmin: [TinyASR:n validointi](tinyasr-validation.md).

## 🖥️ Alustat ja tila

Varhainen kehitys (0.2.0, julkaisematon). Testinäyttö merkitään rehellisesti — käännetty ei ole sama asia kuin fyysisesti testattu.

| Osa | Tila |
|---|---|
| TinyASR-moottorin validointi (fa/en) | ✅ mitattu Linux x86_64:llä |
| Rust-ydin (mallien hallinta, ääni, teksti, tallennus) | ✅ yksikkö- + integraatiotestit |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ päästä päähän Linuxilla |
| Työpöytäsovellus (Tauri 2, tumma fa/en RTL-käyttöliittymä, kaikkien kielten valitsin) | ✅ rakentuu CI:ssä; oikean mikrofonin/lisäyksen testaus odottaa |
| Android-sovellus + ääni-IME-näppäimistö | 🟡 koodi valmis, CI-käännösportti |
| iOS-sovellus + näppäimistölaajennus | 🟡 koodi valmis, allekirjoittamaton simulaattorirakennus CI:ssä |
| CI/CD (testit, paketit, APK/AAB, merkityt julkaisut) | ✅ työnkulut toiminnassa |

Mitään ei ole julkaistu Google Playssa tai App Storessa.

## 🏗️ Miten se toimii

```mermaid
flowchart LR
    Mic["🎤 Mikrofoni<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>kielentunnistus"]
    LID --> ASR["TinyASR INT4<br/>suoratoisto + lopullinen vaihe"]
    ASR --> Text["Välimerkit · aikaleimat<br/>sanakirja · normalisointi"]
    Text --> Out["⌨️ Lisää mihin tahansa sovellukseen"]
    Models["📦 Mallipaketti 36.6–46.3 MB<br/>kiinnitetty + SHA-256"] -.-> ASR
```

- **Moottori:** TinyASR (sisällytetty, Apache-2.0). Tarkalleen yksi kieli tunnistusta kohden; "auto" ajaa kielentunnistuksen ensin.
- **Mallit:** ladataan kerran Hugging Facesta (`TelegramMessenger/TinyASR`), kiinnitetty committiin tiedostossa [`models/manifest.json`](../../models/manifest.json), jatkettavissa, tarkistussummalla varmennettu, asennetaan atomisesti. Manuaalinen/offline-asennus paikallisista tiedostoista on tuettu.
- **Työpöytä:** yleinen pikanäppäin (Alt+Space), missä alusta sen sallii, ilmoitusalue, lisäys leikepöytävaralla. **Waylandilla** yleiset pikanäppäimet ovat kompositorin hallinnassa — sido sen sijaan kompositorin pikanäppäin komentoon `avatype --toggle`.
- **Android:** natiivi sovellus sekä oikea ääninäppäimistö, jonka valitset järjestelmäasetuksista; saneltu teksti vahvistetaan mihin tahansa kenttään.
- **iOS:** näppäimistölaajennukset eivät voi käyttää mikrofonia (Applen rajoitus, jota ei koskaan kierretä). Nauhoita AvaType-sovelluksessa; näppäimistölaajennus lisää tekstin jaetun App Groupin kautta.

## 🚀 Rakentaminen lähdekoodista

```sh
# Ydin + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en-paketti
cargo run --release -p avatype-cli -- download-model de     # mikä tahansa 38 paketista
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Työpöytä (WebKitGTK tarvitaan Linuxilla, katso alustahuomiot)
cd apps/desktop && npm ci && npm run tauri dev
```

Android tarvitsee NDK:n ja `cargo-ndk`:n; iOS tarvitsee Xcoden ja XcodeGenin. Katso [arkkitehtuuri](architecture.md) ja [alustahuomiot](platforms.md).

## 📚 Dokumentaatio

Täydellinen dokumentaatio **kaikilla 73 kielellä** — avaa kielesi yllä, tai aloita englannista:

- [Tutkimus: vertailukelpoiset projektit](research.md)
- [Arkkitehtuuri](architecture.md)
- [TinyASR:n validointi](tinyasr-validation.md)
- [Alustahuomiot ja rajoitukset](platforms.md)
- [Yksityisyys](privacy.md)
- [Vianmääritys](troubleshooting.md)
- [Tekninen raportti](engineering-report.md)

## 🔒 Yksityisyys

Ei tiliä, ei pilveä, ei API-avaimia, ei telemetriaa tai analytiikkaa, ei äänen latausta palvelimelle, ei taustaverkkoliikennettä. Ainoa verkkotoiminta on kertaluonteinen mallin lataus, jonka käynnistät itse. Katso [yksityisyys](privacy.md).

## 📄 Lisenssi

Apache-2.0 (katso [LICENSE](../../LICENSE)). TinyASR:n koodi ja mallit ovat Apache-2.0; Silero VAD on MIT; TinyASR:n koulutusdata (YODAS v3) on CC BY 3.0. Täydellinen tekijämaininta tiedostossa [NOTICE](../../NOTICE).

## 🤝 Osallistuminen

Katso [CONTRIBUTING.md](../../CONTRIBUTING.md). Käännösparannukset mihin tahansa 73 kielestä ovat erittäin tervetulleita; alustaväitteet tarvitsevat merkittyä testinäyttöä (käännetty / yksikkö / integraatio / emulaattori / fyysinen).

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._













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
