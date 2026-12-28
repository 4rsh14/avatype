# Näsazlyklary düzetmek

**Model ýüklemesi başa barmady**
Baglanyşygy barlaň we gaýtadan synanyşyň — ýüklemeler duran ýerinden dowam edýär we barlag jemli barlanýar. Proksiň aňyrsynda `HTTPS_PROXY` goýuň. Oflaýn wariant: `.gz` faýllaryny `huggingface.co/TelegramMessenger/TinyASR/tree/main/models`-dan başga maşyna göçüriň we ýerli gurnaň; `models/manifest.json`-daky barlag jemleri gabat gelmeli.

**`avatype doctor` MISSING diýýär**
`avatype download-model` işlediň. Çap edýän model katalogyny faýllar ýaşamaly (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Linux-da gysga ýol hiç zat etmeýär**
Ähtimal Wayland-da. Kompozitor gysga ýoluny `avatype-desktop --toggle`-a baglaň. X11-de başga zadyň Alt+Space-e eýe däldigini barlaň.

**Tekst goýulmaýar**
Käbir programmalar/kompozitorlar emeli girişi ýapýar. AvaType alyş-çalyş buferi + ýelmä gaýdýar; ol hem ýapylsa, programma penjiresinden ýa-da taryhdan göçüriň. macOS-da Elýeterlilik rugsadyny beriň.

**Awto režimde nädogry dil**
Örän gysga klipleri kesgitlemek kyn. Doly sözlem aýdyň, ýa-da فارسی / English-i açyk saýlaň.

**Android klawiaturasy görünmeýär**
AvaType-y Sazlamalar → Diller we giriş → Ekran klawiaturasynda işjeňleşdiriň, soň globus açary bilen klawiaturalary çalyşyň. Model ýüklenmegi üçin ilki bir gezek AvaType programmasyny açyň.

**iOS klawiaturasy ýazyp bilmeýär**
Dogry — Apple klawiatura giňeltmelerine mikrofony ulanmaga rugsat bermeýär. AvaType programmasynda ýazyň, soň klawiaturadan goýuň. Gowşurma işläri ýaly "Doly girişe rugsat ber"-i işjeňleşdiriň.

_Bu ilkin/maşyn terjimesidir; gowulandyrmalar hoş garşylanýar._
