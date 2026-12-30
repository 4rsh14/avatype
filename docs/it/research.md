# Ricerca: progetti esistenti e TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Stato: ispezione a livello di sorgente di README pubblici, licenze,
struttura dei repository ed elenchi di workflow. Nessun codice di terze
parti è stato eseguito o copiato.

## Progetti di riferimento

| Progetto | Stack | Piattaforme | ASR | Licenza | Cosa dimostra / limiti |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mobile + desktop + enterprise + CLI | macOS/Windows/Linux, mobile | Whisper locale (GPU opzionale) o provider cloud, pulizia con IA, sincronizzazione del glossario | AGPL-3.0 | Esiste una superficie di prodotto completa, ma l'ambito (enterprise, sincronizzazione, cloud) è molto più pesante di uno strumento offline leggero. |
| Handy | Tauri (Rust + React), packaging Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Riferimento UX desktop più vicino: scorciatoia tieni-premuto/commuta, incolla in qualsiasi campo, flag CLI di controllo remoto (`--toggle-transcription`, `--cancel`) — il pattern di workaround per Wayland. Nessun mobile, i modelli sono centinaia di MB. |
| OpenWhispr | Electron + React, mobile Expo | macOS/Windows/Linux, mobile | Whisper/Parakeet/CoreML locale + BYOK cloud, riunioni, diarizzazione, agenti | MIT | Insieme di funzionalità e matrice di release più ampi (dmg/exe/AppImage/deb/rpm), ma l'impronta di Electron e l'ambito cloud/agenti contraddicono l'obiettivo di leggerezza. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper locale (148 MB–1.6 GB) o BYOK cloud, riscrittura LLM, profili per app | MIT | Buoni pattern: caricamento del modello alla scorciatoia/scaricamento dopo inattività, fallback sugli appunti quando l'Accessibilità è negata, tabella onesta "dove va la mia voce". Nessun mobile. |
| TinyASR (dkaraush) | Libreria Rust senza dipendenze, API C, WASM | Mobile/desktop/browser (dichiarato) | Zipformer/Zapformer INT4, 38 pacchetti / 75 lingue, streaming + secondo passaggio, punteggiatura, timestamp, Silero VAD, LID tinylid, paragrafi tinypar | GPL-3.0-or-later (codice **e** modelli) | L'elemento differenziante: ~30–38 MiB per pacchetto, ~40–46 MB di RAM. Esiste il pacchetto persiano; esiste anche un pacchetto combinato `en-fa`. |

## Fatti su TinyASR verificati da fonti ufficiali

- Crate Rust `tinyasr` 0.1.0, edizione 2024, `crate-type = ["rlib", "staticlib"]`,
  funzionalità `std` (predefinita) e `c-api`, **zero dipendenze**.
  Build nativa: `cargo build --release --features c-api` →
  `libtinyasr.a`, header `include/tinyasr.h`, `include/tinylid.h`.
- Kernel SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Solo CPU.
- Modelli su Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pacchetti), `tinylid.bin.gz` (~4 MiB, 78 lingue), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. I checkpoint float32 sotto
  `checkpoints/float32/` non devono mai essere scaricati dagli utenti finali.
- Persiano: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (benchmark
  a monte, pacchetto da 34.2 MiB). Inglese: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Questi sono numeri a monte, non le nostre misurazioni.
- Esiste un pacchetto `en-fa`, quindi l'installazione predefinita
  persiano+inglese può essere un singolo download di ~35 MiB invece di
  due pacchetti.
- Licenza: GPL-3.0-or-later per libreria e modelli; a monte si chiede
  esplicitamente ai distributori di rilasciare il sorgente dell'app.
  Silero VAD è MIT; i dati di addestramento YODAS v3 sono CC BY 3.0
  (attribuzione richiesta).

## Cosa fa diversamente questo progetto

1. TinyASR prima di Whisper: un pacchetto di ~35 MiB copre fa+en, contro
   download Whisper da 148 MB–1.6 GB nei riferimenti.
2. Nessun cloud, nessun account, nessuna chiave API, nessuna telemetria —
   del tutto, non come modalità.
3. Persiano/inglese di prima classe: UI RTL, dettatura mista fa/en,
   dizionario fa.
4. Vero IME Android (InputMethodService) e un design iOS conforme
   (le estensioni tastiera non hanno accesso al microfono; la registrazione
   avviene nell'app contenitore, il testo viene inserito dall'estensione
   tramite App Group).
5. GPL-3.0-or-later per l'intero prodotto, in linea con gli obblighi di
   TinyASR invece di fingere una licenza permissiva.

## Domande aperte da validare compilando (non assunte)

- Superficie esatta dell'API Rust di `tinyasr` 0.1.0 (tipo di sessione in
  streaming, formato audio: frequenza di campionamento/canali attesi,
  modello di threading, annullamento).
- Se il crate è pubblicato su crates.io o deve essere una dipendenza git
  fissata; in entrambi i casi fissare per commit.
- Caricamento del file del modello: caricamento in streaming `.tzf.gz`
  contro `.tzf` decompresso.
- Comportamento su Linux ARM64, Windows ARM64, macOS Intel (fallback SIMD).
- Limiti di memoria dell'estensione tastiera iOS contro ~46 MB di RAM del
  modello: il modello probabilmente non può vivere nell'estensione; deve
  vivere nell'app contenitore.

## Nome

Il nome di lavoro originale "VoxType" collide con almeno tre progetti
pubblici di dettatura vocale (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Il progetto è stato rinominato **AvaType** (آواتایپ)
il 2026-12-28.

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._
