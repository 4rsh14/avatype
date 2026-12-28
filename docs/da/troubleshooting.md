# Fejlfinding

**Modeldownloaden mislykkes**
Tjek forbindelsen og prøv igen — downloads genoptages, hvor de
stoppede, og er kontrolsumverificerede. Bag en proxy skal du sætte
`HTTPS_PROXY`. Offline-alternativ: kopier `.gz`-filerne fra
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` til en
anden maskine og installer dem lokalt; kontrolsummerne i
`models/manifest.json` skal stemme.

**`avatype doctor` siger MISSING**
Kør `avatype download-model`. Modelmappen, den udskriver, er der,
filerne skal ligge (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Genvejen gør ingenting på Linux**
Du er sandsynligvis på Wayland. Bind en kompositorgenvej til
`avatype-desktop --toggle`. På X11 skal du tjekke, at intet andet ejer
Alt+Space.

**Tekst indsættes ikke**
Nogle apps/kompositorer blokerer syntetisk input. AvaType falder
tilbage til udklipsholder + indsættelse; hvis også det blokeres,
kopier fra appvinduet eller historikken. På macOS skal du give adgang
til Tilgængelighed (Accessibility).

**Forkert sprog i autotilstand**
Meget korte klip er svære at identificere. Sig en hel sætning, eller
vælg فارسی / English udtrykkeligt.

**Android-tastaturet vises ikke**
Aktiver AvaType i Indstillinger → Sprog og input → Skærmtastatur,
skift derefter tastatur med globustasten. Åbn AvaType-appen én gang
først, så modellen downloades.

**iOS-tastaturet kan ikke optage**
Korrekt — Apple tillader ikke tastaturudvidelser at bruge mikrofonen.
Optag i AvaType-appen, og indsæt derefter fra tastaturet. Aktiver
"Tillad fuld adgang" (Allow Full Access), for at overdragelsen virker.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*
