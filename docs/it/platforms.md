# Note e limitazioni delle piattaforme

Le evidenze dei test sono etichettate: compilato / unitario / integrazione / emulatore /
fisico. Una piattaforma è "supportata" solo con evidenze al livello
dichiarato.

## Linux (x86_64 testato; ARM64 tramite CI)

- App desktop: Tauri 2 + WebKitGTK. Dipendenze di build (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: la scorciatoia globale (Alt+Space) e la digitazione sintetica funzionano.
- Wayland (Hyprland/KDE/GNOME): i compositor controllano le scorciatoie globali
  e l'input sintetico. Associa una scorciatoia del compositor a
  `avatype-desktop --toggle` (l'istanza singola la inoltra all'app
  in esecuzione). L'inserimento del testo può ripiegare su appunti + incolla;
  alcuni compositor limitano anche quello — la trascrizione resta visibile
  nell'app e nella cronologia per la copia manuale. Questo è un limite della piattaforma,
  documentato anziché aggirato.
- Modelli: `~/.local/share/avatype/models/`.

## Windows (x86_64 tramite CI; ARM64 pianificato)

- Scorciatoia globale, tray, digitazione sintetica con fallback sugli appunti.
- Modelli: `%LOCALAPPDATA%\AvaType\models\`.
- Bundle MSI + NSIS da CI; non firmati finché la firma non è configurata.

## macOS (Apple Silicon + Intel tramite CI)

- Scorciatoia globale, tray nella barra dei menu. La digitazione sintetica richiede
  il permesso di Accessibilità; senza di esso, si usa il fallback sugli appunti.
- Il permesso per il microfono viene richiesto alla prima dettatura.
- Modelli: `~/Library/Application Support/AvaType/models/`.
- DMG da CI; notarizzazione solo con segreti di firma configurati.

## Android (ARM64 primario; armv7 + x86_64 inclusi)

- App Kotlin nativa + vero IME (`InputMethodService`) selezionabile in
  Impostazioni → Lingue e immissione → Tastiera su schermo.
- Permesso per il microfono richiesto; modello archiviato nello storage privato dell'app.
- APK di debug, APK di release e AAB da CI. Firma di release solo con
  segreti del keystore; nessuna pubblicazione su Play Store senza esplicita
  autorizzazione.

## iOS / iPadOS (ARM64)

- Le estensioni tastiera **non hanno accesso al microfono** (regola Apple).
  AvaType non aggira questo: registra nell'app contenitore,
  trascrivi sul dispositivo, e l'estensione tastiera inserisce il testo
  dall'App Group condiviso. Fallback copia/condivisione incluso.
- La tastiera ha bisogno di "Consenti accesso completo" per il passaggio tramite App Group.
- Build simulatore non firmate in CI; IPA firmato solo con segreti di
  firma. Nessuna pubblicazione su App Store senza esplicita autorizzazione.

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._
