# Rješavanje problema

**Preuzimanje modela ne uspijeva**
Provjerite vezu i pokušajte ponovno — preuzimanja se nastavljaju od
mjesta na kojem su stala i provjeravaju se kontrolnim zbrojem. Iza
posredničkog poslužitelja postavite `HTTPS_PROXY`.
Izvanmrežna alternativa: kopirajte datoteke `.gz` s
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na drugo
računalo i instalirajte ih lokalno; kontrolni zbrojevi u
`models/manifest.json` moraju se podudarati.

**`avatype doctor` kaže MISSING**
Pokrenite `avatype download-model`. Direktorij modela koji ispiše jest
mjesto na kojem datoteke moraju živjeti (`en-fa.tzf`,
`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Prečac ne radi ništa na Linuxu**
Vjerojatno ste na Waylandu. Povežite prečac kompozitora s
`avatype-desktop --toggle`. Na X11 provjerite da ništa drugo ne
posjeduje Alt+Space.

**Tekst se ne umeće**
Neke aplikacije/kompozitori blokiraju sintetički unos. AvaType se
vraća na međuspremnik + lijepljenje; ako je i to blokirano, kopirajte
iz prozora aplikacije ili povijesti. Na macOS-u dodijelite dopuštenje
pristupačnosti.

**Pogrešan jezik u automatskom načinu rada**
Vrlo kratke isječke teško je prepoznati. Izgovorite cijelu rečenicu
ili izričito odaberite فارسی / English.

**Tipkovnica na Androidu se ne pojavljuje**
Omogućite AvaType u Postavke → Jezici i unos → Tipkovnica na zaslonu,
zatim mijenjajte tipkovnice tipkom s globusom. Najprije jednom
otvorite aplikaciju AvaType kako bi se model preuzeo.

**Tipkovnica na iOS-u ne može snimati**
Točno — Apple ne dopušta proširenjima tipkovnice korištenje mikrofona.
Snimajte u aplikaciji AvaType, zatim umetnite s tipkovnice. Omogućite
„Allow Full Access" kako bi prijenos radio.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
