# Rješavanje problema

**Preuzimanje modela ne uspijeva**
Provjerite vezu i pokušajte ponovo — preuzimanja se nastavljaju tamo gdje su
stala i provjeravaju se kontrolnim zbrojem. Iza proxyja postavite `HTTPS_PROXY`.
Alternativa bez interneta: kopirajte `.gz` datoteke s adrese
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na drugi
računar i instalirajte ih lokalno; kontrolni zbrojevi u `models/manifest.json`
moraju se podudarati.

**`avatype doctor` kaže MISSING**
Pokrenite `avatype download-model`. Direktorij modela koji ispiše mjesto je gdje
datoteke moraju živjeti (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Prečica ne radi ništa na Linuxu**
Vjerovatno ste na Waylandu. Povežite prečicu kompozitora s naredbom
`avatype-desktop --toggle`. Na X11 provjerite da ništa drugo ne posjeduje Alt+Space.

**Tekst se ne umeće**
Neke aplikacije/kompozitori blokiraju sintetički unos. AvaType se vraća na
međuspremnik + lijepljenje; ako je i to blokirano, kopirajte iz prozora aplikacije
ili historije. Na macOS-u dodijelite dozvolu za pristupačnost (Accessibility).

**Pogrešan jezik u automatskom režimu**
Vrlo kratke isječke teško je identificirati. Izgovorite cijelu rečenicu ili izričito odaberite
فارسی / English.

**Android tastatura se ne pojavljuje**
Omogućite AvaType u Postavke → Jezici i unos → Tastatura na ekranu,
zatim mijenjajte tastature tipkom s globusom. Prvo jednom otvorite aplikaciju AvaType
da se model preuzme.

**iOS tastatura ne može snimati**
Tačno — Apple ne dopušta proširenjima tastature da koriste
mikrofon. Snimajte u aplikaciji AvaType, zatim umetnite s tastature.
Omogućite „Allow Full Access“ (Dozvoli puni pristup) da primopredaja radi.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
