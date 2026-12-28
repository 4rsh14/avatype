# Feilsøking

**Modellnedlastingen mislykkes**
Sjekk tilkoblingen og prøv igjen — nedlastinger gjenopptas der de
stoppet og er sjekksumverifisert. Bak en proxy, sett `HTTPS_PROXY`.
Offline-alternativ: kopier `.gz`-filene fra
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` til en
annen maskin og installer dem lokalt; sjekksummene i
`models/manifest.json` må stemme.

**`avatype doctor` sier MISSING**
Kjør `avatype download-model`. Modellkatalogen den skriver ut, er der
filene må ligge (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Hurtigtasten gjør ingenting på Linux**
Du er sannsynligvis på Wayland. Bind en kompositorhurtigtast til
`avatype-desktop --toggle`. På X11, sjekk at ingenting annet eier
Alt+Space.

**Tekst settes ikke inn**
Noen apper/kompositorer blokkerer syntetisk inndata. AvaType faller
tilbake til utklippstavle + innliming; hvis også det blokkeres, kopier
fra appvinduet eller historikken. På macOS, gi tilgang for
Tilgjengelighet (Accessibility).

**Feil språk i automodus**
Svært korte klipp er vanskelige å identifisere. Si en hel setning,
eller velg فارسی / English uttrykkelig.

**Android-tastaturet vises ikke**
Aktiver AvaType i Innstillinger → Språk og inndata → Skjermtastatur,
bytt deretter tastatur med globustasten. Åpne AvaType-appen én gang
først slik at modellen lastes ned.

**iOS-tastaturet kan ikke ta opp**
Riktig — Apple tillater ikke tastaturutvidelser å bruke mikrofonen.
Ta opp i AvaType-appen og sett deretter inn fra tastaturet. Aktiver
«Tillat full tilgang» (Allow Full Access) for at overleveringen skal
fungere.

---
*Dette er en første/maskinell oversettelse; forbedringer er velkomne.*
