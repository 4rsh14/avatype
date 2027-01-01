<div align="center">

# 🎙️ AvaType

### Dettatura vocale offline per 73 lingue — gratuita, open source, privata per progettazione

[![CI](https://github.com/4rsh14/avatype/actions/workflows/ci.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/ci.yml)
[![Desktop build](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/desktop-build.yml)
[![Mobile build](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/mobile-build.yml)
[![Security](https://github.com/4rsh14/avatype/actions/workflows/security.yml/badge.svg)](https://github.com/4rsh14/avatype/actions/workflows/security.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../../LICENSE)

**Nessun account · Nessun cloud · Nessuna chiave API · Nessun abbonamento · Nessuna telemetria**

La tua voce non lascia mai il tuo dispositivo.

</div>

<details>
<summary>🌍 Leggi questa pagina nella tua lingua (73 lingue)</summary>

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](../da/README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

</details>

---

AvaType è un'app gratuita e open source di **dettatura vocale
offline-first** per Linux, Windows, macOS, Android e iOS, basata sui
modelli INT4 [TinyASR](https://github.com/dkaraush/tinyasr) di Telegram.
Scegli la tua lingua, scarica una sola volta il suo pacchetto di modelli
(**36.6–46.3 MB**, verificato con SHA-256) e detta ovunque — senza internet,
senza account e senza tracciamento. Persiano e inglese sono distribuiti
in un unico pacchetto combinato e sono supportati in modo completo, con
pieno supporto RTL.

## ✨ Punti di forza

- **73 lingue, 38 pacchetti di modelli** — dal persiano e dall'arabo al
  giapponese, all'hindi, all'ucraino e al cantonese. Viene scaricato solo
  il pacchetto che scegli.
- **Davvero offline** — riconoscimento, rilevamento dell'attività vocale,
  identificazione della lingua e suddivisione in paragrafi funzionano
  tutti sul dispositivo, su CPU.
- **Veloce e leggera** — circa 25× il tempo reale misurato su una CPU da
  laptop, 80–95 MB di RAM, CLI da 4 MB, binario desktop da 21 MB.
- **Dettatura in tutto il sistema** — scorciatoia globale e inserimento
  del testo su desktop, una vera tastiera vocale (IME) su Android e un
  flusso conforme app + estensione tastiera su iOS.
- **Testo in tempo reale** — risultati parziali in streaming con
  punteggiatura, maiuscole, timestamp per parola e rilevamento della fine
  del turno di parola.
- **Privata per architettura** — nessuna telemetria, nessuna analisi,
  nessun caricamento dell'audio, nessuna registrazione persistente per
  impostazione predefinita.

## 📊 Prestazioni misurate

Linux x86_64, parlato sintetico pulito (la precisione con microfono reale
è ancora da misurare — il parlato sintetico è più facile):

| Test | Risultato |
|---|---|
| Persiano, clip di 8.2 s | perfetto parola per parola in 318 ms (RTF 0.039), ID lingua p = 0.955 |
| Inglese, clip di 6.8 s | perfetto parola per parola in 383 ms (RTF 0.056) |
| Caricamento del modello | 0.3–0.9 s |
| RAM di picco (incl. VAD + LID) | 80–95 MB |
| Download del pacchetto persiano + inglese | 36.6 MB totali |

Benchmark TinyASR a monte (non nostri): persiano FLEURS WER 5.5,
inglese FLEURS WER 7.8. Dettagli:
[validazione di TinyASR](tinyasr-validation.md).

## 🖥️ Piattaforme e stato

Sviluppo iniziale (0.2.0, non rilasciato). Le evidenze dei test sono
etichettate onestamente — compilato non è lo stesso che testato
fisicamente.

| Componente | Stato |
|---|---|
| Validazione del motore TinyASR (fa/en) | ✅ misurato su Linux x86_64 |
| Core Rust (gestore modelli, audio, testo, archiviazione) | ✅ test unitari + di integrazione |
| CLI (`download-model`, `languages`, `transcribe`, `doctor`) | ✅ end-to-end su Linux |
| App desktop (Tauri 2, UI scura fa/en RTL, selettore di tutte le lingue) | ✅ compila in CI; test reali di microfono/inserimento in attesa |
| App Android + tastiera IME vocale | 🟡 codice completo, gate di compilazione CI |
| App iOS + estensione tastiera | 🟡 codice completo, build simulatore non firmata in CI |
| CI/CD (test, bundle, APK/AAB, release con tag) | ✅ workflow attivi |

Nulla è pubblicato su Google Play o sull'App Store.

## 🏗️ Come funziona

```mermaid
flowchart LR
    Mic["🎤 Microfono<br/>16 kHz mono"] --> VAD["Silero VAD"]
    VAD --> LID["tinylid<br/>ID lingua"]
    LID --> ASR["TinyASR INT4<br/>streaming + passaggio finale"]
    ASR --> Text["Punteggiatura · timestamp<br/>dizionario · normalizzazione"]
    Text --> Out["⌨️ Inserisci in qualsiasi app"]
    Models["📦 Pacchetto modelli 36.6–46.3 MB<br/>fissato + SHA-256"] -.-> ASR
```

- **Motore:** TinyASR (vendorizzato, Apache-2.0). Esattamente una
  lingua per riconoscimento; "auto" esegue prima l'identificazione della
  lingua.
- **Modelli:** scaricati una sola volta da Hugging Face
  (`TelegramMessenger/TinyASR`), fissati a un commit in
  [`models/manifest.json`](../../models/manifest.json), riprendibili,
  verificati con checksum, installati atomicamente. È supportata
  l'installazione manuale/offline da file locali.
- **Desktop:** scorciatoia globale (Alt+Space) dove la piattaforma lo
  consente, tray, inserimento con fallback sugli appunti. Su **Wayland**
  le scorciatoie globali sono controllate dal compositor — associa invece
  una scorciatoia del compositor a `avatype --toggle`.
- **Android:** app nativa più una vera tastiera vocale che selezioni nelle
  impostazioni di sistema; il testo dettato viene inserito in qualsiasi
  campo.
- **iOS:** le estensioni tastiera non possono accedere al microfono
  (restrizione Apple, mai aggirata). Registra nell'app AvaType;
  l'estensione tastiera inserisce il testo tramite l'App Group condiviso.

## 🚀 Compilare dai sorgenti

```sh
# Core + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- languages
cargo run --release -p avatype-cli -- download-model        # pacchetto fa+en
cargo run --release -p avatype-cli -- download-model de     # uno qualsiasi dei 38 pacchetti
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Desktop (serve WebKitGTK su Linux, vedi le note sulle piattaforme)
cd apps/desktop && npm ci && npm run tauri dev
```

Android richiede l'NDK e `cargo-ndk`; iOS richiede Xcode e XcodeGen.
Vedi [architettura](architecture.md) e
[note sulle piattaforme](platforms.md).

## 📚 Documentazione

Documentazione completa in **tutte le 73 lingue** — apri la tua lingua
qui sopra, oppure inizia dall'inglese:

- [Ricerca: progetti comparabili](research.md)
- [Architettura](architecture.md)
- [Validazione di TinyASR](tinyasr-validation.md)
- [Note e limitazioni delle piattaforme](platforms.md)
- [Privacy](privacy.md)
- [Risoluzione dei problemi](troubleshooting.md)
- [Rapporto ingegneristico](engineering-report.md)

## 🔒 Privacy

Nessun account, nessun cloud, nessuna chiave API, nessuna telemetria o
analisi, nessun caricamento dell'audio, nessuna attività di rete in
background. L'unica attività di rete è il download una tantum del modello
che avvii tu. Vedi [privacy](privacy.md).

## 📄 Licenza

Apache-2.0 (vedi [LICENSE](../../LICENSE)). Il codice e i modelli
TinyASR sono Apache-2.0; Silero VAD è MIT; i dati di addestramento
TinyASR (YODAS v3) sono CC BY 3.0. Attribuzione completa in
[NOTICE](../../NOTICE).

## 🤝 Contribuire

Vedi [CONTRIBUTING.md](../../CONTRIBUTING.md). I miglioramenti delle
traduzioni per qualsiasi delle 73 lingue sono molto graditi; le
affermazioni sulle piattaforme richiedono evidenze di test etichettate
(compilato / unitario / integrazione / emulatore / fisico).

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._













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
