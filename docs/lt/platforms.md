# Platformų pastabos ir apribojimai

Testų įrodymai žymimi taip: sukompiliuota / vienetų / integravimo / emuliatorius / fizinis įrenginys. Platforma yra „palaikoma“ tik turint įrodymų tuo lygiu, kuris teigiamas.

## Linux (x86_64 išbandyta; ARM64 per CI)

- Darbalaukio programėlė: Tauri 2 + WebKitGTK. Kūrimo priklausomybės (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: visuotinis spartusis klavišas (Alt+Space) ir sintetinis rašymas veikia.
- Wayland (Hyprland/KDE/GNOME): kompozitoriai valdo visuotinius sparčiuosius klavišus ir sintetinę įvestį. Susiekite kompozitoriaus spartųjį klavišą su `avatype-desktop --toggle` (vienintelis egzempliorius jį perduoda veikiančiai programėlei). Teksto įterpimas gali grįžti prie iškarpinės + įklijavimo; kai kurie kompozitoriai riboja net tai — transkripcija lieka matoma programėlėje ir istorijoje, kad ją būtų galima nukopijuoti rankiniu būdu. Tai platformos riba, dokumentuojama, o ne apeinama.
- Modeliai: `~/.local/share/avatype/models/`.

## Windows (x86_64 per CI; ARM64 planuojama)

- Visuotinis spartusis klavišas, sistemos dėklas, sintetinis rašymas su iškarpinės atsarginiu variantu.
- Modeliai: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS paketai iš CI; nepasirašyti, kol nepaskonfigūruotas pasirašymas.

## macOS (Apple Silicon + Intel per CI)

- Visuotinis spartusis klavišas, meniu juostos dėklas. Sintetiniam rašymui reikalingas Accessibility leidimas; be jo naudojamas iškarpinės atsarginis variantas.
- Mikrofono leidimo prašoma pirmą kartą diktuojant.
- Modeliai: `~/Library/Application Support/AvaType/models/`.
- DMG iš CI; notarizavimas tik sukonfigūravus pasirašymo paslaptis.

## Android (ARM64 pagrindinė; armv7 + x86_64 įtrauktos)

- Natyvi Kotlin programėlė + tikra IME (`InputMethodService`), pasirenkama per Settings → Languages & input → On-screen keyboard.
- Reikalingas mikrofono leidimas; modelis saugomas programėlei privačioje saugykloje.
- Derinimo APK, laidos APK ir AAB iš CI. Laidos pasirašymas tik su keystore paslaptimis; jokio paskelbimo Play Store be aiškaus leidimo.

## iOS / iPadOS (ARM64)

- Klaviatūros plėtiniai **neturi prieigos prie mikrofono** (Apple taisyklė). AvaType to neapeina: įrašykite pagrindinėje programėlėje, transkribuokite įrenginyje, o klaviatūros plėtinys įterpia tekstą iš bendros App Group. Įtrauktas kopijavimo / bendrinimo atsarginis variantas.
- Klaviatūrai reikalingas „Allow Full Access“ App Group perdavimui.
- Nepasirašytos simuliatoriaus versijos CI; pasirašytas IPA tik su pasirašymo paslaptimis. Jokio paskelbimo App Store be aiškaus leidimo.

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._
