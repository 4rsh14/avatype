# Hibaelhárítás

**A modell letöltése sikertelen**
Ellenőrizd a kapcsolatot, és próbáld újra — a letöltések onnan folytatódnak,
ahol abbamaradtak, és ellenőrzőösszeggel vannak ellenőrizve. Proxy mögött
állítsd be a `HTTPS_PROXY` változót. Offline alternatíva: másold a `.gz`
fájlokat a `huggingface.co/TelegramMessenger/TinyASR/tree/main/models`
címről egy másik gépre, és telepítsd őket helyben; a
`models/manifest.json` fájlban szereplő ellenőrzőösszegeknek egyezniük kell.

**Az `avatype doctor` MISSING-et mond**
Futtasd az `avatype download-model` parancsot. Az általa kiírt
modellkönyvtár az, ahol a fájloknak lenniük kell (`en-fa.tzf`,
`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**A gyorsbillentyű nem csinál semmit Linuxon**
Valószínűleg Waylanden vagy. Köss egy compositor-gyorsbillentyűt az
`avatype-desktop --toggle` parancshoz. X11-en ellenőrizd, hogy semmi más
nem birtokolja az Alt+Space kombinációt.

**A szöveg nem illeszkedik be**
Egyes alkalmazások/compositorok blokkolják a szintetikus bemenetet. Az
AvaType vágólap + beillesztésre esik vissza; ha az is blokkolva van,
másolj az alkalmazás ablakából vagy az előzményekből. macOS-en adj
Accessibility engedélyt.

**Rossz nyelv auto módban**
A nagyon rövid klipeket nehéz felismerni. Mondj egy teljes mondatot,
vagy válaszd ki kifejezetten a فارسی / English lehetőséget.

**Az Android-billentyűzet nem jelenik meg**
Engedélyezd az AvaType-ot a Beállítások → Nyelvek és bevitel →
Képernyő-billentyűzet menüben, majd válts billentyűzetet a földgömb
billentyűvel. Először nyisd meg egyszer az AvaType alkalmazást, hogy a
modell letöltődjön.

**Az iOS-billentyűzet nem tud felvenni**
Helyes — az Apple nem engedi, hogy a billentyűzetbővítmények használják a
mikrofont. Vegyél fel az AvaType alkalmazásban, majd illeszd be a
billentyűzetről. Engedélyezd a „Teljes hozzáférés engedélyezése”
(„Allow Full Access”) lehetőséget, hogy az átadás működjön.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._
