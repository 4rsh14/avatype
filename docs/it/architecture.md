# Architettura (record decisionale, 2026-12-28)

## Decisione

- **Core Rust condiviso** (`crates/`): astrazione ASR sopra TinyASR,
  gestore dei modelli, pipeline audio (ricampionamento/mono/buffer
  circolare), VAD/fine dell'enunciato, post-elaborazione del testo
  (dizionario, spaziatura della punteggiatura fa/en), archiviazione
  (impostazioni/cronologia, solo locale), trait di piattaforma.
- **Shell desktop + mobile: Tauri 2** con un'unica UI React + TypeScript
  (fa/en, RTL). Tauri offre installer piccoli (WebView di sistema), tray,
  scorciatoia globale, avvio automatico e plugin per gli appunti su
  desktop, e target Android/iOS dalla stessa codebase.
- **Bridge nativi dove Tauri non può arrivare**:
  - Android: tastiera Kotlin `InputMethodService` + servizio in primo
    piano, che chiama il core Rust tramite binding in stile JNI/UniFFI.
  - iOS: l'app contenitore Swift registra (microfono), l'estensione
    tastiera inserisce solo il testo condiviso tramite un App Group.
    Nessun tentativo di aggirare la documentata mancanza di accesso al
    microfono nelle estensioni tastiera.
  - Linux Wayland: le scorciatoie globali non possono essere registrate
    dalle app; l'app espone un controllo remoto CLI (`--toggle`,
    `--cancel`, in stile Handy) in modo che gli utenti associno a esso una
    scorciatoia del compositor (Hyprland/KDE/GNOME). X11 usa il plugin
    global-shortcut. Inserimento del testo: appunti + incolla sintetico
    dove consentito, fallback solo appunti, sempre documentato per
    sessione.
- **Gestore dei modelli**: manifest versionato (`models/manifest.json`)
  con revisione Hugging Face fissata, dimensione e SHA-256 per pacchetto,
  download riprendibile, installazione atomica (scarica → verifica →
  rinomina), annullamento, installazione manuale/offline. Pacchetto
  predefinito: `en-fa`. Solo pacchetti runtime `.tzf.gz`, mai checkpoint
  float32.
- **Licenza**: GPL-3.0-or-later per l'intero prodotto (codice+modelli
  TinyASR). NOTICE contiene l'attribuzione di TinyASR, Silero VAD (MIT) e
  YODAS v3 (CC BY 3.0).

## Perché non le alternative

- Electron (OpenWhispr): l'impronta contraddice l'obiettivo di leggerezza.
- App native separate per piattaforma: cinque codebase, nessun core
  condiviso.
- Whisper.cpp: dimensioni dei modelli (≥148 MB) e storia del persiano più
  debole di un pacchetto fa dedicato da 34 MiB; mantenuto possibile dietro
  l'astrazione ASR.

## Regole di onestà sulle piattaforme

- "Supportato" significa: punto di ingresso reale + integrazione testata,
  etichettato come compilato / test unitari / test di integrazione /
  emulatore / dispositivo fisico.
- IPA iOS solo con credenziali di firma; altrimenti archivio
  simulatore/non firmato, etichettato come tale.
- I limiti di inserimento e scorciatoia su Wayland sono documentati, non
  nascosti.

## Ordine di compilazione

1. Validare TinyASR: compilare su Linux x86_64, trascrivere campioni
   fa+en, misurare RAM/latenza/RTF.
2. Core Rust + gestore dei modelli + prova di dettatura CLI.
3. Desktop Tauri (Linux prima: Arch è il sistema del manutentore).
4. App Android + IME.
5. App iOS + estensione tastiera.
6. Matrice CI, packaging, automazione delle release, documentazione fa/en
   per tutto il percorso.

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._
