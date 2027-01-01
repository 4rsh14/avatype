# AvaType — آواتایپ

**Svenska** | [English](../../README.md)

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

Gratis, öppen källkod, **röstskrivning som fungerar offline först**
för Linux, Windows, macOS, Android och iOS. Persiska och engelska är
förstklassiga. Drivs av Telegrams TinyASR INT4-modeller: hela paketet
för persiska + engelska — igenkänning, röstaktivitetsdetektering,
språkidentifiering och styckeindelning — är en engångsnedladdning på
**36,6 MB**. Därefter fungerar allt offline.

Inget konto. Inget moln. Ingen API-nyckel. Ingen prenumeration. Ingen
telemetri. Din röst lämnar aldrig din enhet.

## Status

Tidig utveckling (0.2.0, ännu inte släppt). Det som finns i dag, med
testbevis ärligt märkta:

| Del | Tillstånd |
|---|---|
| Validering av TinyASR-motorn (fa/en) | ✅ uppmätt på Linux x86_64 — [rapport](tinyasr-validation.md) |
| Rust-kärna (modellhanterare, ljud, text, lagring) | ✅ enhets- + integrationstester |
| CLI (`download-model`, `transcribe`, `doctor`) | ✅ änd-till-änd på Linux |
| Skrivbordsapp (Tauri 2, fa/en RTL) | ✅ frontend bygger, Rust kompilerar, Linux-releasebinär byggd; verklig testning av mikrofon/infogning återstår |
| Android-app + röst-IME-tangentbord | 🟡 koden komplett, kompileringsgrinden är CI (ingen SDK i utvecklingsmiljön ännu) |
| iOS-app + tangentbordstillägg | 🟡 koden komplett, osignerad simulatorbyggnad i CI |
| CI/CD (tester, paket, APK/AAB, releaser) | ✅ arbetsflöden skrivna |

Ingenting är publicerat på Google Play eller App Store.

## Hur det fungerar

- **Motor:** TinyASR (inbäddad, Apache-2.0), strömmande sessioner
  med live-deltext, detektering av turens slut, interpunktion,
  versalisering och ordtidsstämplar. Exakt ett språk per igenkänning;
  "auto" kör först språkidentifieringen tinylid.
- **Modeller:** laddas ned en gång från Hugging Face
  (`TelegramMessenger/TinyASR`), fastnålade i `models/manifest.json`,
  SHA-256-verifierade, återupptagbara, atomärt installerade. Manuell/
  offline-installation från lokala `.gz`-filer stöds.
- **Skrivbord:** global genväg (Alt+Space) där plattformen tillåter
  det, systemfält, textinfogning med urklippsreserv. På **Wayland**
  styrs globala genvägar och syntetisk inmatning av kompositören, så
  bind i stället en kompositörgenväg till `avatype --toggle`.
- **Android:** inbyggd app plus ett riktigt rösttangentbord (IME) som
  du kan välja i systeminställningarna; dikterad text infogas i vilket
  fält som helst.
- **iOS:** tangentbordstillägg kan inte komma åt mikrofonen (Apples
  begränsning, som inte kringgås). Du spelar in i AvaType-appen;
  tangentbordstillägget infogar texten via den delade App Groupen.
  Reserv för kopiering/delning ingår.

## Uppmätt prestanda (Linux x86_64, syntetiskt rent tal)

- Persiskt klipp på 8,2 s: transkriberat ordperfekt på 318 ms
  (RTF 0,039, ~25× realtid), språk-ID p = 0,955.
- Engelskt klipp på 6,8 s: ordperfekt, 383 ms (RTF 0,056).
- Modellinläsning 0,3–0,9 s; topp-RSS 80–95 MB inklusive VAD + LID.
- CLI-binär 4,1 MB; skrivbordsbinär 21 MB.

Noggrannhet med verklig mikrofon och telefonprestanda återstår att
mäta; syntetiskt tal är lättare än verkligt tal. TinyASR:s egna
riktmärken uppströms (inte våra): persiska FLEURS WER 5,5.

## Bygg från källkod

```sh
# Kärna + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Skrivbord (behöver WebKitGTK på Linux, se dokumentationen)
cd apps/desktop && npm ci && npm run tauri dev
```

Android behöver NDK och `cargo-ndk`; iOS behöver Xcode och XcodeGen.
Se [arkitektur](architecture.md) och
[plattformanteckningar](platforms.md).

## Dokumentation

- [Forskning: jämförbara projekt](research.md)
- [Arkitektur](architecture.md)
- [Validering av TinyASR](tinyasr-validation.md)
- [Plattformanteckningar och begränsningar](platforms.md)
- [Integritet](privacy.md)
- [Felsökning](troubleshooting.md)

## Licens

Apache-2.0 (se [LICENSE](../../LICENSE)). TinyASR-kod och
-modeller är Apache-2.0; Silero VAD är MIT; TinyASR:s
träningsdata (YODAS v3) är CC BY 3.0. Fullständig attribution i
[NOTICE](../../NOTICE).

## Bidra

Se [CONTRIBUTING.md](../../CONTRIBUTING.md). Dokumentationen levereras
på engelska och persiska tillsammans; plattformspåståenden behöver
märkta testbevis.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*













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
