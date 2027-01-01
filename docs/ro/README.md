<div align="center">

# 🎙️ AvaType

### Tastare vocală offline pentru 73 de limbi — gratuită, open source, privată prin design

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Fără cont · Fără cloud · Fără cheie API · Fără abonament · Fără telemetrie**

Vocea ta nu părăsește niciodată dispozitivul tău.

</div>

<details>
<summary>🌍 Citește această pagină în limba ta (73 de limbi)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType este o aplicație gratuită, open source, de **tastare vocală
offline-first** pentru Linux, Windows, macOS, Android și iOS, bazată pe
modelele INT4 [TinyASR](https://github.com/dkaraush/tinyasr) ale Telegram.
Alege-ți limba, descarcă o singură dată pachetul ei de model (**36.6–46.3 MB**,
verificat prin SHA-256) și dictează oriunde — fără internet, fără cont și
fără urmărire. Persana și engleza sunt livrate într-un singur pachet
combinat și sunt tratate ca limbi de prim rang, cu suport RTL complet.

## ✨ Puncte forte

- **73 de limbi, 38 de pachete de modele** — de la persană și arabă până la
  japoneză, hindi, ucraineană și cantoneză. Se descarcă doar pachetul pe
  care îl alegi.
- **Cu adevărat offline** — recunoașterea, detectarea activității vocale,
  identificarea limbii și împărțirea în paragrafe rulează toate pe
  dispozitiv, pe CPU.
- **Rapidă și mică** — măsurată la ~25× timpul real pe CPU-ul unui laptop,
  80–95 MB RAM, CLI de 4 MB, binar desktop de 21 MB.
- **Dictare la nivel de sistem** — tastă rapidă globală și inserare de text
  pe desktop, o tastatură vocală reală (IME) pe Android și un flux conform
  aplicație + extensie de tastatură pe iOS.
- **Text în timp real** — rezultate parțiale în flux, cu punctuație,
  majuscule, marcaje temporale pe cuvinte și detectarea sfârșitului de tur.
- **Privată prin arhitectură** — fără telemetrie, fără analiză, fără
  încărcare audio, fără înregistrări persistente în mod implicit.

## 📊 Performanță măsurată

Linux x86_64, vorbire sintetică curată (acuratețea cu microfon real urmează
să fie măsurată — vorbirea sintetică este mai ușoară):

| Test | Rezultat |
|---|---|
| Persană, clip de 8.2 s | perfect cuvânt cu cuvânt în 318 ms (RTF 0.039), identificarea limbii p = 0.955 |
| Engleză, clip de 6.8 s | perfect cuvânt cu cuvânt în 383 ms (RTF 0.056) |
| Încărcarea modelului | 0.3–0.9 s |
| RAM de vârf (incl. VAD + LID) | 80–95 MB |
| Descărcarea pachetului persană + engleză | 36.6 MB în total |

Benchmarkuri TinyASR din amonte (nu ale noastre): persană FLEURS WER 5.5,
engleză FLEURS WER 7.8. Detalii:
[Validarea TinyASR](tinyasr-validation.md).

## 🖥️ Platforme și stare

Dezvoltare timpurie (0.2.0, nelansat). Dovezile de testare sunt etichetate
onest — compilat nu este același lucru cu testat fizic.

| Componentă | Stare |
|---|---|
| Validarea motorului TinyASR (fa/en) | ✅ măsurată pe Linux x86_64 |
| Nucleul Rust (manager de modele, audio, text, stocare) | ✅ teste unitare + de integrare |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ cap-coadă pe Linux |
| Aplicația desktop (Tauri 2, interfață întunecată fa/en RTL, selector pentru toate limbile) | ✅ se compilează în CI; testarea cu microfon/inserare reale este în așteptare |
| Aplicația Android + tastatura vocală IME | 🟡 cod complet, poartă de compilare în CI |
| Aplicația iOS + extensia de tastatură | 🟡 cod complet, compilare nesemnată pentru simulator în CI |
| CI/CD (teste, pachete, APK/AAB, lansări etichetate) | ✅ fluxurile de lucru sunt active |

Nimic nu este publicat pe Google Play sau în App Store.

## 🏗️ Cum funcționează

```mermaid
flowchart LR
    Mic["🎤 Microfon<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>identificarea limbii"]
    LID --> ASR["TinyASR INT4<br/>flux + trecere finală"]
    ASR --> Text["Punctuație · marcaje temporale<br/>dicționar · normalizare"]
    Text --> Out["⌨️ Inserare în orice aplicație"]
    Models["📦 Pachet de model 36.6–46.3 MB<br/>fixat + SHA-256"] -.-> ASR
```

- **Motor:** TinyASR (inclus în depozit, Apache-2.0). Exact o limbă
  per recunoaștere; „auto” rulează mai întâi identificarea limbii.
- **Modele:** descărcate o singură dată de pe Hugging Face
  (`TelegramMessenger/TinyASR`), fixate la un commit în
  [`models/manifest.json`](../../models/manifest.json), reluabile,
  verificate prin sumă de control, instalate atomic. Instalarea
  manuală/offline din fișiere locale este suportată.
- **Desktop:** tastă rapidă globală (Alt+Space) unde platforma o permite,
  zonă de notificare (tray), inserare cu rezervă prin clipboard. Pe
  **Wayland** scurtăturile globale sunt controlate de compositor — leagă în
  schimb o scurtătură a compositorului de `avatype --toggle`.
- **Android:** aplicație nativă plus o tastatură vocală reală pe care o
  selectezi în setările sistemului; textul dictat se confirmă în orice câmp.
- **iOS:** extensiile de tastatură nu pot accesa microfonul (restricție
  Apple, niciodată ocolită). Înregistrează în aplicația AvaType; extensia
  de tastatură inserează textul prin App Group-ul partajat.

## 🚀 Compilare din surse

```sh
# Nucleu + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # pachetul fa+en
cargo run --release -p avatype-cli -- download-model de     # oricare dintre cele 38 de pachete
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (WebKitGTK necesar pe Linux, vezi notele de platformă)
cd apps/desktop && npm ci && npm run tauri dev
```

Android are nevoie de NDK și `cargo-ndk`; iOS are nevoie de Xcode și
XcodeGen. Vezi [arhitectura](architecture.md) și
[notele de platformă](platforms.md).

## 📚 Documentație

Documentație completă în **toate cele 73 de limbi** — deschide limba ta mai
sus sau începe cu engleza:

- [Cercetare: proiecte comparabile](research.md)
- [Arhitectură](architecture.md)
- [Validarea TinyASR](tinyasr-validation.md)
- [Note de platformă și limitări](platforms.md)
- [Confidențialitate](privacy.md)
- [Depanare](troubleshooting.md)
- [Raport de inginerie](engineering-report.md)

## 🔒 Confidențialitate

Fără cont, fără cloud, fără chei API, fără telemetrie sau analiză, fără
încărcare audio, fără rețea în fundal. Singura activitate de rețea este
descărcarea unică a modelului, pe care o pornești tu. Vezi
[confidențialitatea](privacy.md).

## 📄 Licență

Apache-2.0 (vezi [LICENSE](../../LICENSE)). Codul și modelele TinyASR
sunt Apache-2.0; Silero VAD este MIT; datele de antrenare TinyASR
(YODAS v3) sunt CC BY 3.0. Atribuirea completă în [NOTICE](../../NOTICE).

## 🤝 Contribuții

Vezi [CONTRIBUTING.md](../../CONTRIBUTING.md). Îmbunătățirile de traducere
pentru oricare dintre cele 73 de limbi sunt foarte binevenite; afirmațiile
despre platforme au nevoie de dovezi de testare etichetate (compilat /
unitar / integrare / emulator / fizic).

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._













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
