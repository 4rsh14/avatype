# Platvormimärkmed ja piirangud

Testitõendid on märgistatud: kompileeritud / ühik / integratsioon /
emulaator / füüsiline. Platvorm on „toetatud“ ainult väidetud taseme
tõenditega.

## Linux (x86_64 testitud; ARM64 CI kaudu)

- Töölauarakendus: Tauri 2 + WebKitGTK. Ehitussõltuvused (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globaalne kiirklahv (Alt+Space) ja sünteetiline tippimine töötavad.
- Wayland (Hyprland/KDE/GNOME): kompositorid kontrollivad globaalseid
  kiirklahve ja sünteetilist sisendit. Siduge kompositori kiirklahv käsuga
  `avatype-desktop --toggle` (üksik eksemplar edastab selle töötavale
  rakendusele). Teksti sisestamine võib langeda tagasi lõikelaua +
  kleepimise juurde; mõned kompositorid piiravad isegi seda — transkriptsioon
  jääb rakenduses ja ajaloos käsitsi kopeerimiseks nähtavale. See on
  platvormi piirang, dokumenteeritud, mitte möödutud.
- Mudelid: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI kaudu; ARM64 planeeritud)

- Globaalne kiirklahv, süsteemisalv, sünteetiline tippimine lõikelaua
  varuvariandiga.
- Mudelid: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS paketid CI-st; allkirjastamata, kuni allkirjastamine on
  seadistatud.

## macOS (Apple Silicon + Intel CI kaudu)

- Globaalne kiirklahv, menüüriba süsteemisalv. Sünteetiline tippimine nõuab
  juurdepääsetavuse luba; ilma selleta kasutatakse lõikelaua varuvarianti.
- Mikrofoni luba küsitakse esimesel dikteerimisel.
- Mudelid: `~/Library/Application Support/AvaType/models/`.
- DMG CI-st; notariseerimine ainult seadistatud allkirjastamissaladustega.

## Android (ARM64 esmane; armv7 + x86_64 kaasas)

- Natiivne Kotlin rakendus + tõeline IME (`InputMethodService`), valitav
  jaotises Sätted → Keeled ja sisend → Ekraaniklaviatuur.
- Mikrofoni luba nõutav; mudel salvestatakse rakenduse privaatsesse salvestusse.
- Debug APK, release APK ja AAB CI-st. Väljalaske allkirjastamine ainult
  keystore'i saladustega; Play Store'i avaldamist ilma selgesõnalise
  loata ei toimu.

## iOS / iPadOS (ARM64)

- Klaviatuurilaiendustel **pole juurdepääsu mikrofonile** (Apple'i reegel).
  AvaType ei möödu sellest: salvestage sisaldavas rakenduses, transkribeerige
  seadmes ja klaviatuurilaiendus sisestab teksti jagatud App Groupist.
  Kopeerimise/jagamise varuvariant on kaasas.
- Klaviatuur vajab App Groupi üleandmiseks valikut „Allow Full Access“.
- Allkirjastamata simulaatori ehitused CI-s; allkirjastatud IPA ainult
  allkirjastamissaladustega. App Store'i avaldamist ilma selgesõnalise
  loata ei toimu.

_See on esialgne/masintõlge ja selle parandamine on teretulnud._
