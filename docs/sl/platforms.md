# Opombe o platformah in omejitve

Dokazi o testiranju so označeni: compiled / unit / integration / emulator / physical. Platforma je »podprta« le z dokazi na trdjeni ravni.

## Linux (x86_64 testirano; ARM64 prek CI)

- Namizna aplikacija: Tauri 2 + WebKitGTK. Odvisnosti gradnje (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globalna bližnjica (Alt+Space) in sintetično tipkanje delujeta.
- Wayland (Hyprland/KDE/GNOME): skladalniki nadzorujejo globalne bližnjice in sintetični vnos. Vežite bližnjico skladalnika na `avatype-desktop --toggle` (en primerek jo posreduje delujoči aplikaciji). Vstavljanje besedila lahko pade nazaj na odložišče + lepljenje; nekateri skladalniki omejujejo celo to — prepis ostane viden v aplikaciji in zgodovini za ročno kopiranje. To je omejitev platforme, dokumentirana namesto obidena.
- Modeli: `~/.local/share/avatype/models/`.

## Windows (x86_64 prek CI; ARM64 načrtovano)

- Globalna bližnjica, sistemska vrstica, sintetično tipkanje z rezervnim odložiščem.
- Modeli: `%LOCALAPPDATA%\AvaType\models\`.
- Paketa MSI + NSIS iz CI; nepodpisana, dokler podpisovanje ni konfigurirano.

## macOS (Apple Silicon + Intel prek CI)

- Globalna bližnjica, vrstica menija. Sintetično tipkanje zahteva dovoljenje Accessibility; brez njega se uporabi rezervno odložišče.
- Dovoljenje za mikrofon se zahteva ob prvem narekovanju.
- Modeli: `~/Library/Application Support/AvaType/models/`.
- DMG iz CI; notarizacija samo s konfiguriranimi podpisnimi skrivnostmi.

## Android (ARM64 primarno; vključena armv7 + x86_64)

- Izvorna aplikacija Kotlin + pravi IME (`InputMethodService`), izbirljiv v Settings → Languages & input → On-screen keyboard.
- Zahtevano dovoljenje za mikrofon; model shranjen v zasebnem shrambi aplikacije.
- Razhroščevalni APK, izdajni APK in AAB iz CI. Podpisovanje izdaje samo s skrivnostmi shrambe ključev; brez objave v Play Store brez izrecnega dovoljenja.

## iOS / iPadOS (ARM64)

- Razširitve tipkovnice **nimajo dostopa do mikrofona** (pravilo Appla). AvaType tega ne obide: snemajte v vsebujoči aplikaciji, prepišite na napravi in razširitev tipkovnice vstavi besedilo iz skupne skupine App Group. Vključena rezervna možnost kopiranja/deljenja.
- Tipkovnica potrebuje »Allow Full Access« za predajo App Group.
- Nepodpisane gradnje za simulator v CI; podpisan IPA samo s podpisnimi skrivnostmi. Brez objave v App Store brez izrecnega dovoljenja.

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._
