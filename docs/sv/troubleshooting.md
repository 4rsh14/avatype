# Felsökning

**Modellnedladdningen misslyckas**
Kontrollera anslutningen och försök igen — nedladdningar återupptas
där de stannade och är kontrollsummeverifierade. Bakom en proxy,
ställ in `HTTPS_PROXY`. Offline-alternativ: kopiera `.gz`-filerna från
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` till en
annan maskin och installera dem lokalt; kontrollsummorna i
`models/manifest.json` måste stämma.

**`avatype doctor` säger MISSING**
Kör `avatype download-model`. Modellkatalogen den skriver ut är där
filerna måste ligga (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Genvägen gör ingenting på Linux**
Du är förmodligen på Wayland. Bind en kompositörgenväg till
`avatype-desktop --toggle`. På X11, kontrollera att ingenting annat äger
Alt+Space.

**Text infogas inte**
Vissa appar/kompositörer blockerar syntetisk inmatning. AvaType faller
tillbaka till urklipp + inklistring; om även det blockeras, kopiera
från appfönstret eller historiken. På macOS, ge behörighet för
Hjälpmedel (Accessibility).

**Fel språk i autoläge**
Mycket korta klipp är svåra att identifiera. Säg en hel mening, eller
välj فارسی / English uttryckligen.

**Android-tangentbordet visas inte**
Aktivera AvaType i Inställningar → Språk och inmatning →
Skärmtangentbord, växla sedan tangentbord med globtangenten. Öppna
AvaType-appen en gång först så att modellen laddas ned.

**iOS-tangentbordet kan inte spela in**
Korrekt — Apple tillåter inte tangentbordstillägg att använda
mikrofonen. Spela in i AvaType-appen och infoga sedan från
tangentbordet. Aktivera "Tillåt full åtkomst" (Allow Full Access) för
att överlämningen ska fungera.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*
