# Architektūra (sprendimo įrašas, 2026-12-28)

## Sprendimas

- **Bendras Rust branduolys** (`crates/`): ASR abstrakcija virš TinyASR, modelių tvarkyklė, garso vamzdynas (pakartotinis atrinkimas / mono / žiedinis buferis), VAD / pasisakymo pabaiga, teksto apdorojimas po atpažinimo (žodynas, fa/en skyrybos tarpai), saugykla (nustatymai / istorija, tik vietinė), platformų požymiai (traits).
- **Darbalaukio + mobilioji apvalkalo dalis: Tauri 2** su viena React + TypeScript sąsaja (fa/en, RTL). Tauri suteikia mažus diegimo paketus (sistemos WebView), sistemos dėklą, visuotinio sparčiojo klavišo, automatinio paleidimo ir iškarpinės papildinius darbalaukyje bei Android/iOS taikinius iš tos pačios kodo bazės.
- **Natyvūs tiltai ten, kur Tauri negali pasiekti**:
  - Android: Kotlin `InputMethodService` klaviatūra + priekinio plano paslauga, kviečianti Rust branduolį per JNI/UniFFI stiliaus susiejimus.
  - iOS: Swift pagrindinė programėlė įrašo (mikrofonas), klaviatūros plėtinys tik įterpia tekstą, bendrinamą per App Group. Nebandoma apeiti dokumentuoto mikrofono prieigos trūkumo klaviatūros plėtiniuose.
  - Linux Wayland: programėlės negali registruoti visuotinių sparčiųjų klavišų; programėlė pateikia CLI nuotolinį valdymą (`--toggle`, `--cancel`, Handy stiliumi), kad naudotojai susietų su juo kompozitoriaus spartųjį klavišą (Hyprland/KDE/GNOME). X11 naudoja visuotinio sparčiojo klavišo papildinį. Teksto įterpimas: iškarpinė + sintetinis įklijavimas, kur leidžiama, tik iškarpinės atsarginis variantas, visada dokumentuotas kiekvienai sesijai.
- **Modelių tvarkyklė**: versijuotas manifestas (`models/manifest.json`) su užfiksuota Hugging Face revizija, kiekvieno paketo dydžiu ir SHA-256, tęsiamu atsisiuntimu, atominiu diegimu (atsisiųsti → patikrinti → pervadinti), atšaukimu, rankiniu / neprisijungus atliekamu diegimu. Numatytasis paketas: `en-fa`. Tik `.tzf.gz` vykdymo paketai, niekada float32 kontroliniai taškai.
- **Licencija**: GPL-3.0-or-later visam produktui (TinyASR kodas + modeliai). NOTICE faile pateikiamas TinyASR, Silero VAD (MIT) ir YODAS v3 (CC BY 3.0) priskyrimas.

## Kodėl ne alternatyvos

- Electron (OpenWhispr): dydis prieštarauja lengvumo tikslui.
- Atskiros natyvios programėlės kiekvienai platformai: penkios kodo bazės, jokio bendro branduolio.
- Whisper.cpp: modelių dydžiai (≥148 MB) ir silpnesnė persų kalbos istorija, palyginti su specialiu 34 MiB fa paketu; išlaikoma galimybė už ASR abstrakcijos.

## Platformų sąžiningumo taisyklės

- „Palaikoma“ reiškia: tikras įėjimo taškas + išbandytas integravimas, pažymėtas kaip sukompiliuota / išbandyta vienetų testais / išbandyta integravimo testais / emuliatorius / fizinis įrenginys.
- iOS IPA tik su pasirašymo kredencialais; priešingu atveju simuliatoriaus / nepasirašytas archyvas, taip pažymėtas.
- Wayland įterpimo ir sparčiųjų klavišų ribos dokumentuojamos, o ne slepiamos.

## Kūrimo tvarka

1. Patikrinti TinyASR: sukurti Linux x86_64 sistemoje, transkribuoti fa+en pavyzdžius, išmatuoti RAM / vėlavimą / RTF.
2. Rust branduolys + modelių tvarkyklė + CLI diktavimo įrodymas.
3. Tauri darbalaukis (pirmiausia Linux: Arch yra prižiūrėtojo sistema).
4. Android programėlė + IME.
5. iOS programėlė + klaviatūros plėtinys.
6. CI matrica, paketavimas, laidų automatizavimas, dokumentacija fa/en visą laiką.

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._
