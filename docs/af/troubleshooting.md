# Probleemoplossing

**Modelaflaai misluk**
Kontroleer die verbinding en probeer weer — aflaaie hervat van waar hulle
gestop het en word met kontrolesomme geverifieer. Agter 'n proxy, stel
`HTTPS_PROXY`. Vanlyn alternatief: kopieer die `.gz`-lêers vanaf
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na 'n ander
masjien en installeer hulle plaaslik; kontrolesomme in `models/manifest.json`
moet ooreenstem.

**`avatype doctor` sê MISSING**
Voer `avatype download-model` uit. Die modelgids wat dit druk, is waar
lêers moet leef (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Sneltoets doen niks op Linux**
Jy is waarskynlik op Wayland. Bind 'n compositor-sneltoets aan
`avatype-desktop --toggle`. Op X11, kontroleer dat niks anders Alt+Space besit nie.

**Teks word nie ingevoeg nie**
Sommige toepassings/compositors blokkeer sintetiese invoer. AvaType val terug na
knipbord + plak; as dit ook geblokkeer word, kopieer uit die toepassingsvenster
of geskiedenis. Op macOS, gee Toeganklikheidstoestemming.

**Verkeerde taal in auto-modus**
Baie kort snitte is moeilik om te identifiseer. Praat 'n volledige sin, of kies
فارسی / English uitdruklik.

**Android-sleutelbord verskyn nie**
Aktiveer AvaType in Instellings → Tale en invoer → Op-skerm-sleutelbord,
wissel dan sleutelborde met die aardbol-toets. Maak eers die AvaType-toepassing
een keer oop sodat die model aflaai.

**iOS-sleutelbord kan nie opneem nie**
Korrek — Apple laat nie toe dat sleutelbord-uitbreidings die
mikrofoon gebruik nie. Neem in die AvaType-toepassing op, voeg dan uit die
sleutelbord in. Aktiveer "Laat volle toegang toe" sodat die oordrag werk.

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._
