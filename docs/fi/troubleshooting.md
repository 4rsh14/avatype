# Vianmääritys

**Mallin lataus epäonnistuu**
Tarkista yhteys ja yritä uudelleen — lataukset jatkuvat siitä, mihin ne pysähtyivät, ja ne varmennetaan tarkistussummalla. Välityspalvelimen takana aseta `HTTPS_PROXY`. Offline-vaihtoehto: kopioi `.gz`-tiedostot osoitteesta `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` toiselle koneelle ja asenna ne paikallisesti; tiedoston `models/manifest.json` tarkistussummien on täsmättävä.

**`avatype doctor` sanoo MISSING**
Aja `avatype download-model`. Sen tulostama mallihakemisto on paikka, jossa tiedostojen on oltava (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Pikanäppäin ei tee mitään Linuxilla**
Olet todennäköisesti Waylandilla. Sido kompositorin pikanäppäin komentoon `avatype-desktop --toggle`. X11:llä tarkista, ettei mikään muu omista Alt+Space-yhdistelmää.

**Tekstiä ei lisätä**
Jotkin sovellukset/kompositorit estävät synteettisen syötteen. AvaType turvautuu leikepöytään + liittämiseen; jos sekin on estetty, kopioi sovellusikkunasta tai historiasta. macOSilla myönnä esteettömyysoikeus.

**Väärä kieli automaattitilassa**
Hyvin lyhyitä klippejä on vaikea tunnistaa. Puhu kokonainen lause tai valitse فارسی / English nimenomaisesti.

**Android-näppäimistö ei ilmesty**
Ota AvaType käyttöön kohdassa Asetukset → Kielet ja syöttö → Näytön näppäimistö, vaihda sitten näppäimistöä maapallonäppäimellä. Avaa AvaType-sovellus ensin kerran, jotta malli latautuu.

**iOS-näppäimistö ei voi nauhoittaa**
Oikein — Apple ei salli näppäimistölaajennusten käyttää mikrofonia. Nauhoita AvaType-sovelluksessa ja lisää sitten näppäimistöstä. Ota "Salli täysi käyttöoikeus" käyttöön, jotta luovutus toimii.

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._
