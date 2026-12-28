# Veaotsing

**Mudeli allalaadimine ebaõnnestub**
Kontrollige ühendust ja proovige uuesti — allalaadimised jätkuvad sealt,
kus need peatusid, ja need kontrollitakse kontrollsummaga. Puhverserveri
taga määrake `HTTPS_PROXY`. Võrguühenduseta alternatiiv: kopeerige `.gz`
failid aadressilt `huggingface.co/TelegramMessenger/TinyASR/tree/main/models`
teise masinasse ja paigaldage need kohalikult; kontrollsummad failis
`models/manifest.json` peavad ühtima.

**`avatype doctor` ütleb MISSING**
Käivitage `avatype download-model`. Mudelikataloog, mille see prindib, on
koht, kus failid peavad olema (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Kiirklahv ei tee Linuxil midagi**
Tõenäoliselt olete Waylandil. Siduge kompositori kiirklahv käsuga
`avatype-desktop --toggle`. X11-l kontrollige, et miski muu ei omaks
Alt+Space'i.

**Teksti ei sisestata**
Mõned rakendused/kompositorid blokeerivad sünteetilise sisendi. AvaType
langeb tagasi lõikelaua + kleepimise juurde; kui ka see on blokeeritud,
kopeerige rakenduse aknast või ajaloost. macOSil andke juurdepääsetavuse luba.

**Vale keel automaatrežiimis**
Väga lühikesi klippe on raske tuvastada. Rääkige terve lause või valige
selgesõnaliselt فارسی / English.

**Androidi klaviatuur ei ilmu**
Lubage AvaType jaotises Sätted → Keeled ja sisend → Ekraaniklaviatuur,
seejärel vahetage klaviatuure maakera klahviga. Avage AvaType'i rakendus
esmalt üks kord, et mudel alla laaditaks.

**iOSi klaviatuur ei saa salvestada**
Õige — Apple ei luba klaviatuurilaiendustel mikrofoni kasutada. Salvestage
AvaType'i rakenduses, seejärel sisestage klaviatuurilt. Lubage üleandmise
töötamiseks „Allow Full Access“.

_See on esialgne/masintõlge ja selle parandamine on teretulnud._
