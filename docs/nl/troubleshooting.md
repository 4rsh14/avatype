# Problemen oplossen

**Modeldownload mislukt**
Controleer de verbinding en probeer opnieuw — downloads hervatten waar ze
stopten en worden met checksum geverifieerd. Achter een proxy, stel `HTTPS_PROXY` in.
Offline alternatief: kopieer de `.gz`-bestanden van
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` naar een andere
machine en installeer ze lokaal; checksums in `models/manifest.json`
moeten overeenkomen.

**`avatype doctor` zegt MISSING**
Voer `avatype download-model` uit. De modelmap die het print is waar
bestanden moeten staan (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Sneltoets doet niets op Linux**
Je zit waarschijnlijk op Wayland. Bind een compositor-sneltoets aan
`avatype-desktop --toggle`. Op X11, controleer dat niets anders Alt+Space bezit.

**Tekst wordt niet ingevoegd**
Sommige apps/compositors blokkeren synthetische invoer. AvaType valt terug op
klembord + plakken; als dat ook geblokkeerd is, kopieer uit het app-venster
of de geschiedenis. Op macOS, verleen Toegankelijkheidstoestemming.

**Verkeerde taal in auto-modus**
Zeer korte clips zijn moeilijk te identificeren. Spreek een volledige zin, of kies
فارسی / English expliciet.

**Android-toetsenbord verschijnt niet**
Schakel AvaType in via Instellingen → Talen en invoer → Schermtoetsenbord,
wissel dan van toetsenbord met de globe-toets. Open eerst één keer de AvaType-app
zodat het model downloadt.

**iOS-toetsenbord kan niet opnemen**
Klopt — Apple staat toetsenbord-extensies niet toe de microfoon te gebruiken.
Neem op in de AvaType-app en voeg dan in vanaf het toetsenbord.
Schakel "Volledige toegang toestaan" in zodat de overdracht werkt.

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._
