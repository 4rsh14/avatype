<div align="center">

# 🎙️ AvaType

### Offline hangalapú gépelés 73 nyelven — ingyenes, nyílt forráskódú, alapból magánjellegű

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Nincs fiók · Nincs felhő · Nincs API-kulcs · Nincs előfizetés · Nincs telemetria**

A hangod soha nem hagyja el az eszközödet.

</div>

<details>
<summary>🌍 Olvasd el ezt az oldalt a saját nyelveden (73 nyelv)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

Az AvaType ingyenes, nyílt forráskódú, **offline-first hangalapú gépelő**
alkalmazás Linuxra, Windowsra, macOS-re, Androidra és iOS-re, amelyet a
Telegram [TinyASR](https://github.com/dkaraush/tinyasr) INT4 modelljei
hajtanak. Válaszd ki a nyelvedet, töltsd le egyszer a modellcsomagját
(**36.6–46.3 MB**, SHA-256-tal ellenőrizve), és diktálj bárhol — internet,
fiók és követés nélkül. A perzsa és az angol egyetlen közös csomagban
érkezik, és elsőrangú támogatást kap, teljes RTL-támogatással.

## ✨ Főbb jellemzők

- **73 nyelv, 38 modellcsomag** — a perzsától és az arabtól a japánon,
  a hindin és az ukránon át a kantoniig. Csak az általad választott
  csomag töltődik le.
- **Valóban offline** — a felismerés, a hangaktivitás-érzékelés, a
  nyelvfelismerés és a bekezdésekre tagolás mind az eszközön, CPU-n fut.
- **Gyors és kicsi** — mért ~25×-ös valós idő egy laptop CPU-ján,
  80–95 MB RAM, 4 MB-os CLI, 21 MB-os asztali bináris.
- **Rendszerszintű diktálás** — globális gyorsbillentyű és szövegbeillesztés
  asztali gépen, valódi hangbillentyűzet (IME) Androidon, valamint
  szabályos alkalmazás- és billentyűzetbővítmény-folyamat iOS-en.
- **Élő szöveg** — folyamatos részeredmények írásjelekkel,
  nagybetűsítéssel, szószintű időbélyegekkel és fordulózárás-érzékeléssel.
- **Architektúrájában magánjellegű** — nincs telemetria, nincs analitika,
  nincs hangfeltöltés, alapértelmezés szerint nincsenek tartós felvételek.

## 📊 Mért teljesítmény

Linux x86_64, szintetikus tiszta beszéd (a valódi mikrofonos pontosság
még mérendő — a szintetikus beszéd könnyebb):

| Teszt | Eredmény |
|---|---|
| Perzsa, 8.2 s-os klip | szóra pontos 318 ms alatt (RTF 0.039), nyelvfelismerés p = 0.955 |
| Angol, 6.8 s-os klip | szóra pontos 383 ms alatt (RTF 0.056) |
| Modell betöltése | 0.3–0.9 s |
| Csúcs-RAM (VAD + LID is) | 80–95 MB |
| Perzsa + angol csomag letöltése | összesen 36.6 MB |

Felső szintű TinyASR-benchmarkok (nem a mieink): perzsa FLEURS WER 5.5,
angol FLEURS WER 7.8. Részletek:
[TinyASR-validáció](tinyasr-validation.md).

## 🖥️ Platformok és állapot

Korai fejlesztés (0.2.0, még nem jelent meg). A tesztbizonyítékok
őszintén fel vannak címkézve — a lefordítás nem ugyanaz, mint a
fizikai tesztelés.

| Rész | Állapot |
|---|---|
| TinyASR-motor validációja (fa/en) | ✅ mérve Linux x86_64-en |
| Rust-mag (modellkezelő, hang, szöveg, tárolás) | ✅ egység- és integrációs tesztek |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ végponttól végpontig Linuxon |
| Asztali alkalmazás (Tauri 2, sötét fa/en RTL-felület, minden nyelvet tartalmazó választó) | ✅ CI-ban fordul; a valódi mikrofon/beillesztés tesztelése még hátravan |
| Android-alkalmazás + hangos IME-billentyűzet | 🟡 a kód kész, CI fordítási kapu |
| iOS-alkalmazás + billentyűzetbővítmény | 🟡 a kód kész, aláíratlan szimulátoros fordítás CI-ban |
| CI/CD (tesztek, csomagok, APK/AAB, címkézett kiadások) | ✅ a workflow-k élnek |

Semmi sincs közzétéve a Google Playen vagy az App Store-ban.

## 🏗️ Hogyan működik

```mermaid
flowchart LR
    Mic["🎤 Mikrofon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>nyelvfelismerés"]
    LID --> ASR["TinyASR INT4<br/>streaming + végső átfutás"]
    ASR --> Text["Írásjelek · időbélyegek<br/>szótár · normalizálás"]
    Text --> Out["⌨️ Beillesztés bármely alkalmazásba"]
    Models["📦 Modellcsomag 36.6–46.3 MB<br/>rögzítve + SHA-256"] -.-> ASR
```

- **Motor:** TinyASR (vendored, Apache-2.0). Felismerésenként
  pontosan egy nyelv; az „auto” először nyelvfelismerést futtat.
- **Modellek:** egyszer töltődnek le a Hugging Face-ről
  (`TelegramMessenger/TinyASR`), egy commitra rögzítve a
  [`models/manifest.json`](../../models/manifest.json) fájlban,
  folytathatóan, ellenőrzőösszeggel ellenőrizve, atomikusan telepítve.
  A kézi/offline telepítés helyi fájlokból támogatott.
- **Asztali:** globális gyorsbillentyű (Alt+Space), ahol a platform
  megengedi, tálca, beillesztés vágólapos tartalékkal. **Waylanden** a
  globális gyorsbillentyűket a compositor vezérli — ehelyett köss egy
  compositor-gyorsbillentyűt az `avatype --toggle` parancshoz.
- **Android:** natív alkalmazás és egy valódi hangbillentyűzet, amelyet
  a rendszerbeállításokban választasz ki; a diktált szöveg bármely
  mezőbe beíródik.
- **iOS:** a billentyűzetbővítmények nem férnek hozzá a mikrofonhoz
  (Apple-korlátozás, soha nem kerüljük meg). Vegyél fel az AvaType
  alkalmazásban; a billentyűzetbővítmény a megosztott App Groupon
  keresztül illeszti be a szöveget.

## 🚀 Fordítás forráskódból

```sh
# Mag + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # fa+en csomag
cargo run --release -p avatype-cli -- download-model de     # a 38 csomag bármelyike
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Asztali (Linuxon WebKitGTK kell, lásd a platformjegyzeteket)
cd apps/desktop && npm ci && npm run tauri dev
```

Az Androidhoz az NDK és a `cargo-ndk` kell; az iOS-hez Xcode és
XcodeGen. Lásd az [architektúrát](architecture.md) és a
[platformjegyzeteket](platforms.md).

## 📚 Dokumentáció

Teljes dokumentáció **mind a 73 nyelven** — nyisd meg fent a nyelvedet,
vagy kezdd az angollal: [English README](../../README.md).

- [Kutatás: összehasonlítható projektek](research.md)
- [Architektúra](architecture.md)
- [TinyASR-validáció](tinyasr-validation.md)
- [Platformjegyzetek és korlátozások](platforms.md)
- [Adatvédelem](privacy.md)
- [Hibaelhárítás](troubleshooting.md)
- [Mérnöki jelentés](engineering-report.md)

## 🔒 Adatvédelem

Nincs fiók, nincs felhő, nincsenek API-kulcsok, nincs telemetria vagy
analitika, nincs hangfeltöltés, nincs háttérhálózati forgalom. Az
egyetlen hálózati tevékenység az általad elindított egyszeri
modellletöltés. Lásd az [adatvédelmet](privacy.md).

## 📄 Licenc

Apache-2.0 (lásd [LICENSE](../../LICENSE)). A TinyASR kódja és
modelljei Apache-2.0 licencűek; a Silero VAD MIT licencű; a
TinyASR tanítóadatai (YODAS v3) CC BY 3.0 licencűek. A teljes
attribúció a [NOTICE](../../NOTICE) fájlban található.

## 🤝 Közreműködés

Lásd a [CONTRIBUTING.md](../../CONTRIBUTING.md) fájlt. A 73 nyelv
bármelyikének fordítási javításait nagyon szívesen fogadjuk; a
platformokra vonatkozó állításokhoz felcímkézett tesztbizonyíték kell
(lefordítva / egység / integráció / emulátor / fizikai).

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._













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
