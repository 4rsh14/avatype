# Platformu piezīmes un ierobežojumi

Testu pierādījumi ir apzīmēti: kompilēts / vienību / integrācijas /
emulators / fizisks. Platforma ir “atbalstīta” tikai ar pierādījumiem
apgalvotajā līmenī.

## Linux (x86_64 pārbaudīts; ARM64 caur CI)

- Darbvirsmas lietotne: Tauri 2 + WebKitGTK. Būvēšanas atkarības
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globālais īsinājumtaustiņš (Alt+Space) un sintētiskā rakstīšana
  darbojas.
- Wayland (Hyprland/KDE/GNOME): kompozitori kontrolē globālos
  īsinājumtaustiņus un sintētisko ievadi. Piesaistiet kompozitora
  īsinājumtaustiņu komandai `avatype-desktop --toggle` (viena
  instance to pārsūta darbojošajai lietotnei). Teksta ievietošana var
  atgriezties pie starpliktuves + ielīmēšanas; daži kompozitori ierobežo
  pat to — transkripts paliek redzams lietotnē un vēsturē manuālai
  kopēšanai. Tas ir platformas ierobežojums, dokumentēts, nevis apiets.
- Modeļi: `~/.local/share/avatype/models/`.

## Windows (x86_64 caur CI; ARM64 plānots)

- Globālais īsinājumtaustiņš, sistēmas tekne, sintētiskā rakstīšana ar
  starpliktuves rezerves variantu.
- Modeļi: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS pakotnes no CI; neparakstītas, līdz parakstīšana ir
  konfigurēta.

## macOS (Apple Silicon + Intel caur CI)

- Globālais īsinājumtaustiņš, izvēļņu joslas tekne. Sintētiskajai
  rakstīšanai nepieciešama Accessibility atļauja; bez tās tiek
  izmantots starpliktuves rezerves variants.
- Mikrofona atļauja tiek pieprasīta pirmajā diktēšanā.
- Modeļi: `~/Library/Application Support/AvaType/models/`.
- DMG no CI; notarizācija tikai ar konfigurētiem parakstīšanas
  noslēpumiem.

## Android (ARM64 primārais; iekļauti armv7 + x86_64)

- Vietējā Kotlin lietotne + īsts IME (`InputMethodService`), izvēlams
  sadaļā Settings → Languages & input → On-screen keyboard.
- Nepieciešama mikrofona atļauja; modelis tiek glabāts lietotnei
  privātā krātuvē.
- Atkļūdošanas APK, izlaiduma APK un AAB no CI. Izlaiduma parakstīšana
  tikai ar keystore noslēpumiem; bez Play Store publicēšanas bez
  skaidras atļaujas.

## iOS / iPadOS (ARM64)

- Tastatūras paplašinājumiem **nav piekļuves mikrofonam** (Apple
  noteikums). AvaType to neapiet: ierakstiet ietverošajā lietotnē,
  transkribējiet ierīcē, un tastatūras paplašinājums ievieto tekstu no
  kopīgā App Group. Iekļauts kopēšanas/kopīgošanas rezerves variants.
- Tastatūrai App Group nodošanai nepieciešams “Allow Full Access”.
- Neparakstīti simulatora būvējumi CI; parakstīts IPA tikai ar
  parakstīšanas noslēpumiem. Bez App Store publicēšanas bez skaidras
  atļaujas.

_Šis ir sākotnējs mašīntulkojums, un tā uzlabojumi ir ļoti gaidīti._
