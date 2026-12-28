# Risoluzione dei problemi

**Il download del modello fallisce**
Controlla la connessione e riprova — i download riprendono da dove si sono
interrotti e sono verificati con checksum. Dietro un proxy, imposta `HTTPS_PROXY`.
Alternativa offline: copia i file `.gz` da
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` su un'altra
macchina e installali localmente; i checksum in `models/manifest.json`
devono corrispondere.

**`avatype doctor` dice MISSING**
Esegui `avatype download-model`. La directory dei modelli che stampa è dove
i file devono trovarsi (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**La scorciatoia non fa nulla su Linux**
Probabilmente sei su Wayland. Associa una scorciatoia del compositor a
`avatype-desktop --toggle`. Su X11, controlla che nient'altro possieda Alt+Space.

**Il testo non viene inserito**
Alcune app/compositor bloccano l'input sintetico. AvaType ripiega su
appunti + incolla; se anche quello è bloccato, copia dalla finestra dell'app
o dalla cronologia. Su macOS, concedi il permesso di Accessibilità.

**Lingua sbagliata in modalità auto**
Le clip molto brevi sono difficili da identificare. Pronuncia una frase completa, oppure scegli
فارسی / English esplicitamente.

**La tastiera Android non appare**
Abilita AvaType in Impostazioni → Lingue e immissione → Tastiera su schermo,
poi cambia tastiera con il tasto globo. Apri prima l'app AvaType una volta
in modo che il modello venga scaricato.

**La tastiera iOS non può registrare**
Corretto — Apple non consente alle estensioni tastiera di usare il
microfono. Registra nell'app AvaType, poi inserisci dalla tastiera.
Abilita "Consenti accesso completo" perché il passaggio funzioni.

_Questa è una traduzione iniziale/automatica; i miglioramenti sono benvenuti._
