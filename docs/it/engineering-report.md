# Rapporto ingegneristico — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Stato onesto di AvaType 0.2.0 (non rilasciato). Etichette delle evidenze:
compilato / unitario / integrazione / emulatore / fisico.

## Implementato

- **Ricerca** su Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  e TinyASR con licenze (`docs/en/research.md`). Nome cambiato da
  VoxType (collideva con ≥3 progetti) ad AvaType.
- **Core Rust** (`avatype-core`): manifest dei modelli fissato, download dei modelli
  atomici, riprendibili e verificati con SHA-256 (+ installazione offline manuale,
  gestione proxy/NO_PROXY), helper della pipeline audio, normalizzazione del testo
  fa/en, dizionario personalizzato con bias del riconoscimento, impostazioni/cronologia locali,
  trait `AsrEngine` + implementazione TinyASR con
  sessioni in streaming e rilevamento della lingua.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binario da 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): acquisizione microfono (cpal),
  dettatura in streaming con parziali in tempo reale, ID lingua automatico, inserimento
  con fallback sugli appunti, tray, scorciatoia globale Alt+Space,
  controllo remoto a istanza singola `--toggle`/`--cancel` per Wayland, cronologia.
- **Android** (Kotlin): app con download del modello e dettatura, vera
  tastiera vocale IME che inserisce il testo in qualsiasi campo, tramite FFI JNI.
- **iOS** (SwiftUI + estensione UIKit): l'app contenitore registra e
  trascrive; l'estensione tastiera inserisce tramite App Group (le estensioni
  non hanno accesso al microfono — documentato, non aggirato).
- **FFI** (`avatype-ffi`): ABI C + binding JNI sopra il core.
- **CI/CD:** CI (fmt/clippy/test su Linux/Windows/macOS, build
  frontend, validazione del manifest), bundle desktop (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobile (APK/AAB tramite cargo-ndk, simulatore iOS),
  release con tag e SHA256SUMS, workflow di qualità del codice e sicurezza,
  dependabot, template issue/PR.
- **Documentazione:** README bilingue, ricerca, architettura, validazione,
  piattaforme, privacy, risoluzione dei problemi; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Effettivamente testato

| Test | Evidenza |
|---|---|
| Trascrizione TinyASR fa/en, LID, streaming, timestamp | integrazione, Linux x86_64, parlato sintetico Piper, perfetto parola per parola |
| Checksum del manifest dei modelli contro download reali | integrazione |
| Ripresa del download (Range), retry su lettura breve, rifiuto del checksum, installazione atomica | unitario (server HTTP locale) |
| Audio mono/ricampionamento/buffer circolare/silenzio, dizionario/spaziatura/RTL del testo, roundtrip di archiviazione | unitario (8 test del core) |
| Suite di test a monte di TinyASR | unitario (32 test) |
| CLI end-to-end: installa → doctor → trascrivi fa/en auto | integrazione, Linux |
| Build del frontend desktop (tsc + vite) | compilato |
| Shell Rust desktop `cargo check` + binario release (21 MB) | compilato, Linux |
| Crate FFI con funzionalità JNI | compilato, Linux |
| Validità YAML dei workflow | analizzato |

## Prestazioni misurate (questa macchina: VM Linux x86_64, 4 vCPU)

- fa 8.19 s: passaggio su file 318 ms (RTF 0.039); CLI end-to-end 0.78–1.17 s
  di tempo totale incluso avvio del processo + caricamento del modello; RSS max 96 MB.
- en 6.80 s: passaggio su file 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF streaming a raffica 0.30–0.39 con 20–23 parziali per clip.
- LID ~105–114 ms, p ≈ 0.95 entrambe le lingue.
- Download del pacchetto modelli 36.6 MB; installato 41 MB; caricamento 0.3–0.9 s.
- Ripetere con `benchmarks/run.sh`.

Avvertenza: parlato TTS sintetico pulito. Precisione con microfono reale, ambienti
rumorosi, registrazioni lunghe e termica del telefono non sono misurati.

## Non ancora verificato / incompleto

- **Push su GitHub:** il repository `4rsh14/avatype` esiste ma il connettore
  GitHub di Muse ha attualmente accesso in sola lettura (403 in scrittura);
  nulla è ancora stato pushato, quindi la CI non è mai stata eseguita. Il primo push sarà il
  vero gate di compilazione per Windows/macOS/Android/iOS.
- **Android:** non compilato localmente (nessun SDK/NDK nell'ambiente di sviluppo);
  Kotlin + Gradle + JNI sono scritti secondo le API documentate. Test su emulatore
  e fisico (Galaxy A52s) in attesa.
- **iOS:** non compilato localmente (nessun Xcode); la build simulatore non firmata
  è in CI. L'IPA firmato richiede segreti di firma.
- **Uso reale desktop:** acquisizione microfono, scorciatoia globale e inserimento
  del testo richiedono test fisici su Arch/Wayland, Windows e macOS.
  Finestra overlay e impostazioni per app non sono ancora costruite; l'UI delle impostazioni
  è minima (lingua + cronologia).
- **Download del modello tramite HTTPS reale** non è stato esercitato dalla
  sandbox di sviluppo (il proxy di uscita rifiuta il client HTTP); lo stesso percorso di codice
  è coperto dai test di ripresa con server locale e dalle installazioni con file pre-caricati.
- **Fissaggio della revisione HF:** il manifest fissa i checksum e la revisione `main`;
  fissare a uno SHA di commit prima della prima release.
- Il branding è un'icona segnaposto generata; ancora nessuno screenshot.
- Nessuna pubblicazione sugli store (Play/App Store) — per progettazione, richiede esplicita
  autorizzazione e credenziali.

## Obblighi di licenza

- Intero prodotto GPL-3.0-or-later (il codice + i modelli TinyASR lo richiedono).
- Il sorgente TinyASR vendorizzato è non modificato eccetto i campi di packaging;
  `crates/tinyasr/VENDORED.md` registra il commit fissato. Su crates.io
  `tinyasr` 0.1.0 è API v9, da qui la vendorizzazione dell'API v10.
- NOTICE contiene l'attribuzione di Silero VAD (MIT) e YODAS v3 (CC BY 3.0).
  Le licenze delle dipendenze sono controllate nel workflow di sicurezza;
  l'output di `cargo license` dovrebbe essere rivisto a ogni release.

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
