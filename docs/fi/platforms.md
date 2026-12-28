# Alustahuomiot ja rajoitukset

Testinäyttö merkitään: käännetty / yksikkö / integraatio / emulaattori / fyysinen. Alusta on "tuettu" vain väitetyn tason näytöllä.

## Linux (x86_64 testattu; ARM64 CI:n kautta)

- Työpöytäsovellus: Tauri 2 + WebKitGTK. Rakennusriippuvuudet (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: yleinen pikanäppäin (Alt+Space) ja synteettinen kirjoittaminen toimivat.
- Wayland (Hyprland/KDE/GNOME): kompositorit hallitsevat yleisiä pikanäppäimiä ja synteettistä syötettä. Sido kompositorin pikanäppäin komentoon `avatype-desktop --toggle` (yksi instanssi välittää sen käynnissä olevalle sovellukselle). Tekstin lisäys voi turvautua leikepöytään + liittämiseen; jotkin kompositorit rajoittavat jopa sitä — litterointi pysyy näkyvissä sovelluksessa ja historiassa manuaalista kopiointia varten. Tämä on alustaraja, dokumentoitu eikä kierretty.
- Mallit: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI:n kautta; ARM64 suunniteltu)

- Yleinen pikanäppäin, ilmoitusalue, synteettinen kirjoittaminen leikepöytävaralla.
- Mallit: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-paketit CI:stä; allekirjoittamattomia, kunnes allekirjoitus määritetään.

## macOS (Apple Silicon + Intel CI:n kautta)

- Yleinen pikanäppäin, valikkopalkin ilmoitusalue. Synteettinen kirjoittaminen vaatii esteettömyysoikeuden; ilman sitä käytetään leikepöytävaraa.
- Mikrofonioikeus pyydetään ensimmäisellä sanelulla.
- Mallit: `~/Library/Application Support/AvaType/models/`.
- DMG CI:stä; notarisointi vain, kun allekirjoitussalaisuudet on määritetty.

## Android (ARM64 ensisijainen; armv7 + x86_64 mukana)

- Natiivi Kotlin-sovellus + oikea IME (`InputMethodService`), valittavissa kohdassa Asetukset → Kielet ja syöttö → Näytön näppäimistö.
- Mikrofonioikeus vaaditaan; malli tallennetaan sovelluksen yksityiseen tallennustilaan.
- Debug-APK, julkaisu-APK ja AAB CI:stä. Julkaisun allekirjoitus vain keystore-salaisuuksilla; ei Play Store -julkaisua ilman nimenomaista valtuutusta.

## iOS / iPadOS (ARM64)

- Näppäimistölaajennuksilla **ei ole mikrofonioikeutta** (Applen sääntö). AvaType ei kierrä tätä: nauhoita sisältävässä sovelluksessa, litteroi laitteella, ja näppäimistölaajennus lisää tekstin jaetusta App Groupista. Kopioi/jako-vara mukana.
- Näppäimistö tarvitsee "Salli täysi käyttöoikeus" -asetuksen App Group -luovutusta varten.
- Allekirjoittamattomat simulaattorirakennukset CI:ssä; allekirjoitettu IPA vain allekirjoitussalaisuuksilla. Ei App Store -julkaisua ilman nimenomaista valtuutusta.

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._
