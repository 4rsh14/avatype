# Platformnotas en beperkings

Toetsbewyse word gemerk: saamgestel / eenheid / integrasie / emulator /
fisies. 'n Platform is slegs "ondersteun" met bewyse op die beweerde vlak.

## Linux (x86_64 getoets; ARM64 via CI)

- Rekenaartoepassing: Tauri 2 + WebKitGTK. Bou-afhanklikhede (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globale sneltoets (Alt+Space) en sintetiese tik werk.
- Wayland (Hyprland/KDE/GNOME): compositors beheer globale sneltoetse
  en sintetiese invoer. Bind 'n compositor-sneltoets aan
  `avatype-desktop --toggle` (enkel-instansie stuur dit na die
  lopende toepassing). Teksinvoeging kan terugval na knipbord + plak;
  sommige compositors beperk selfs dit — die transkrip bly sigbaar
  in die toepassing en geskiedenis vir handmatige kopiëring. Dit is 'n
  platformbeperking, gedokumenteer eerder as omseil.
- Modelle: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 beplan)

- Globale sneltoets, stelselbalk, sintetiese tik met knipbord-terugval.
- Modelle: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-bondels uit CI; ongeteken totdat tekenwerk gekonfigureer is.

## macOS (Apple Silicon + Intel via CI)

- Globale sneltoets, kieslysbalk-stelselbalk. Sintetiese tik vereis
  Toeganklikheidstoestemming; daarsonder word knipbord-terugval gebruik.
- Mikrofoontoestemming word by eerste diktering gevra.
- Modelle: `~/Library/Application Support/AvaType/models/`.
- DMG uit CI; notarisering slegs met tekengeheime gekonfigureer.

## Android (ARM64 primêr; armv7 + x86_64 ingesluit)

- Inheemse Kotlin-toepassing + werklike IME (`InputMethodService`) kiesbaar in
  Instellings → Tale en invoer → Op-skerm-sleutelbord.
- Mikrofoontoestemming vereis; model in toepassing-private berging gestoor.
- Foutopsporings-APK, vrystellings-APK en AAB uit CI. Vrystellingstekenwerk
  slegs met sleutelbewaarplek-geheime; geen Play Store-publikasie sonder
  uitdruklike magtiging nie.

## iOS / iPadOS (ARM64)

- Sleutelbord-uitbreidings het **geen mikrofoontoegang** nie (Apple-reël).
  AvaType omseil dit nie: neem in die bevattende toepassing op,
  transkribeer op die toestel, en die sleutelbord-uitbreiding voeg die teks
  uit die gedeelde App Group in. Kopieer/deel-terugval ingesluit.
- Die sleutelbord het "Laat volle toegang toe" nodig vir die App Group-oordrag.
- Ongetekende simulatorbouwerk in CI; getekende IPA slegs met
  tekengeheime. Geen App Store-publikasie sonder uitdruklike magtiging nie.

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._
