# Arkkitehtuuri (päätösasiakirja, 2026-12-28)

## Päätös

- **Jaettu Rust-ydin** (`crates/`): ASR-abstraktio TinyASR:n päällä, mallien hallinta, ääniputki (uudelleennäytteistys/mono/rengaspuskuri), VAD/lauseen loppu, tekstin jälkikäsittely (sanakirja, fa/en-välimerkkien välitys), tallennus (asetukset/historia, vain paikallinen), alustapiirteet.
- **Työpöytä- + mobiilikuori: Tauri 2** yhdellä React + TypeScript -käyttöliittymällä (fa/en, RTL). Tauri antaa pienet asennusohjelmat (järjestelmän WebView), ilmoitusalueen, yleisen pikanäppäimen, automaattikäynnistyksen ja leikepöytäliitännäiset työpöydällä sekä Android/iOS-kohteet samasta koodipohjasta.
- **Natiivisillat sinne, minne Tauri ei pääse**:
  - Android: Kotlin `InputMethodService` -näppäimistö + etualan palvelu, joka kutsuu Rust-ydintä JNI/UniFFI-tyylisten sidosten kautta.
  - iOS: Swift-sisältävä sovellus nauhoittaa (mikrofoni), näppäimistölaajennus vain lisää App Groupin kautta jaettua tekstiä. Ei yritystä kiertää dokumentoitua mikrofonioikeuden puuttumista näppäimistölaajennuksissa.
  - Linux Wayland: sovellukset eivät voi rekisteröidä yleisiä pikanäppäimiä; sovellus tarjoaa CLI-etäohjauksen (`--toggle`, `--cancel`, Handy-tyylisesti), jotta käyttäjät sitovat kompositorin pikanäppäimen (Hyprland/KDE/GNOME) siihen. X11 käyttää yleisen pikanäppäimen liitännäistä. Tekstin lisäys: leikepöytä + synteettinen liittäminen, missä sallittua, pelkkä leikepöytä varana, aina dokumentoituna istuntokohtaisesti.
- **Mallien hallinta**: versioitu manifesti (`models/manifest.json`), jossa on kiinnitetty Hugging Face -revisio, pakettikohtainen koko ja SHA-256, jatkettava lataus, atominen asennus (lataa → varmenna → nimeä uudelleen), peruutus, manuaalinen/offline-asennus. Oletuspaketti: `en-fa`. Vain `.tzf.gz`-ajonaikapaketit, ei koskaan float32-tarkistuspisteitä.
- **Lisenssi**: GPL-3.0-or-later koko tuotteelle (TinyASR-koodi+mallit). NOTICE sisältää TinyASR:n, Silero VAD:n (MIT) ja YODAS v3:n (CC BY 3.0) tekijämaininnat.

## Miksi ei vaihtoehtoja

- Electron (OpenWhispr): jalanjälki on ristiriidassa keveystavoitteen kanssa.
- Erilliset natiivisovellukset alustaa kohden: viisi koodipohjaa, ei jaettua ydintä.
- Whisper.cpp: mallikoot (≥148 MB) ja heikompi persian tarina kuin omistetulla 34 MiB:n fa-paketilla; pidetään mahdollisena ASR-abstraktion takana.

## Alustarehellisyyden säännöt

- "Tuettu" tarkoittaa: oikea sisääntulokohta + testattu integraatio, merkittyinä käännetty / yksikkötestattu / integraatiotestattu / emulaattori / fyysinen laite.
- iOS IPA vain allekirjoitusvaltuuksilla; muuten simulaattori/allekirjoittamaton arkisto, sellaisena merkittyinä.
- Waylandin lisäys- ja pikanäppäinrajat dokumentoidaan, ei piiloteta.

## Rakennusjärjestys

1. Validoi TinyASR: rakenna Linux x86_64:llä, litteroi fa+en-näytteet, mittaa RAM/viive/RTF.
2. Rust-ydin + mallien hallinta + CLI-sanelun todiste.
3. Tauri-työpöytä (Linux ensin: Arch on ylläpitäjän järjestelmä).
4. Android-sovellus + IME.
5. iOS-sovellus + näppäimistölaajennus.
6. CI-matriisi, paketointi, julkaisuautomaatio, fa/en-dokumentaatio koko ajan.

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._
