# Inžinerinė ataskaita — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Sąžininga AvaType 0.2.0 būsena (dar neišleista). Įrodymų žymos: sukompiliuota / vienetų / integravimo / emuliatorius / fizinis įrenginys.

## Įgyvendinta

- **Tyrimas** apie Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text ir TinyASR su licencijomis (`docs/en/research.md`). Pavadinimas pakeistas iš VoxType (susikirto su ≥3 projektais) į AvaType.
- **Rust branduolys** (`avatype-core`): užfiksuotas modelio manifestas, tęsiami, SHA-256 patikrinti, atominiai modelio atsisiuntimai (+ rankinis diegimas neprisijungus, proxy/NO_PROXY tvarkymas), garso vamzdyno pagalbinės priemonės, fa/en teksto normalizavimas, pasirinktinis žodynas su atpažinimo poslinkiu, vietiniai nustatymai / istorija, `AsrEngine` požymis + TinyASR įgyvendinimas su srautinėmis sesijomis ir kalbos aptikimu.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB dvejetainis failas.
- **Darbalaukis** (Tauri 2 + React/TS, fa RTL + en): mikrofono įrašymas (cpal), srautinis diktavimas su daliniais rezultatais gyvai, automatinis kalbos ID, įterpimas su iškarpinės atsarginiu variantu, sistemos dėklas, Alt+Space visuotinis spartusis klavišas, `--toggle`/`--cancel` vienintelio egzemplioriaus nuotolinis valdymas Wayland aplinkai, istorija.
- **Android** (Kotlin): programėlė su modelio atsisiuntimu ir diktavimu, tikra IME balso klaviatūra, įrašanti tekstą į bet kurį lauką, per JNI FFI.
- **iOS** (SwiftUI + UIKit plėtinys): pagrindinė programėlė įrašo ir transkribuoja; klaviatūros plėtinys įterpia per App Group (plėtiniai neturi prieigos prie mikrofono — dokumentuota, neapeinama).
- **FFI** (`avatype-ffi`): C ABI + JNI susiejimai virš branduolio.
- **CI/CD:** CI (fmt/clippy/testai Linux/Windows/macOS sistemose, sąsajos kūrimas, manifesto patikrinimas), darbalaukio paketai (AppImage/DEB/RPM, MSI/NSIS, DMG), mobiliosios (APK/AAB per cargo-ndk, iOS simuliatorius), žymėtos laidos su SHA256SUMS, kodo kokybės ir saugumo darbo eigų procesai, dependabot, issue/PR šablonai.
- **Dokumentacija:** dvikalbis README, tyrimas, architektūra, patikrinimas, platformos, privatumas, problemų sprendimas; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Iš tiesų išbandyta

| Testas | Įrodymai |
|---|---|
| TinyASR fa/en transkripcija, LID, srautinis apdorojimas, laiko žymos | integravimo, Linux x86_64, sintetinė Piper kalba, be žodžių klaidų |
| Modelio manifesto kontrolinės sumos, palyginti su tikrais atsisiuntimais | integravimo |
| Atsisiuntimo tęsimas (Range), pakartojimas po trumpo skaitymo, kontrolinės sumos atmetimas, atominis diegimas | vienetų (vietinis HTTP serveris) |
| Garso mono / pakartotinis atrinkimas / žiedinis buferis / tyla, teksto žodynas / tarpai / RTL, saugyklos grįžtamasis patikrinimas | vienetų (8 branduolio testai) |
| TinyASR kūrėjų testų rinkinys | vienetų (32 testai) |
| CLI nuo pradžios iki galo: diegimas → doctor → fa/en auto transkripcija | integravimo, Linux |
| Darbalaukio sąsajos kūrimas (tsc + vite) | sukompiliuota |
| Darbalaukio Rust apvalkalo `cargo check` + laidos dvejetainis failas (21 MB) | sukompiliuota, Linux |
| FFI crate su JNI funkcija | sukompiliuota, Linux |
| Darbo eigų procesų YAML galiojimas | išanalizuota |

## Išmatuotas našumas (šis kompiuteris: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: failo apdorojimas 318 ms (RTF 0.039); CLI nuo pradžios iki galo 0.78–1.17 s realaus laiko, įskaitant proceso paleidimą + modelio įkėlimą; didžiausias RSS 96 MB.
- en 6.80 s: failo apdorojimas 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Srautinio staigaus pateikimo RTF 0.30–0.39, 20–23 daliniai rezultatai vienam įrašui.
- LID ~105–114 ms, p ≈ 0.95 abiem kalboms.
- Modelio paketo atsisiuntimas 36.6 MB; įdiegtas 41 MB; įkėlimas 0.3–0.9 s.
- Pakartokite naudodami `benchmarks/run.sh`.

Įspėjimas: sintetinė švari TTS kalba. Tikslumas su tikru mikrofonu, triukšmingoje aplinkoje, ilgi įrašai ir telefonų kaitimas neišmatuoti.

## Dar nepatikrinta / nebaigta

- **GitHub įkėlimas (push):** repozitorija `4rsh14/avatype` egzistuoja, tačiau Muse GitHub jungtis šiuo metu turi tik skaitymo prieigą (403 rašant); dar nieko neįkelta, todėl CI niekada nebuvo paleista. Pirmasis įkėlimas bus tikri kompiliavimo vartai Windows/macOS/Android/iOS sistemoms.
- **Android:** vietoje nesukompiliuota (kūrimo aplinkoje nėra SDK/NDK); Kotlin + Gradle + JNI parašyti pagal dokumentuotus API. Emuliatoriaus ir fizinio įrenginio (Galaxy A52s) bandymai dar laukia.
- **iOS:** vietoje nesukompiliuota (nėra Xcode); nepasirašyta simuliatoriaus versija yra CI. Pasirašytam IPA reikalingos pasirašymo paslaptys.
- **Tikras darbalaukio naudojimas:** mikrofono įrašymą, visuotinį spartųjį klavišą ir teksto įterpimą reikia fiziškai išbandyti Arch/Wayland, Windows ir macOS sistemose. Perdangos langas ir nustatymai kiekvienai programėlei dar nesukurti; nustatymų sąsaja minimali (kalba + istorija).
- **Modelio atsisiuntimas per tikrą HTTPS** nebuvo išbandytas iš kūrimo smėlio dėžės (išėjimo tarpinis serveris atmeta HTTP klientą); tas pats kodo kelias apimamas vietinio serverio tęsimo testais ir iš anksto pateiktų failų diegimais.
- **HF revizijos užfiksavimas:** manifestas užfiksuoja kontrolines sumas ir `main` reviziją; prieš pirmąją laidą užfiksuokite pagal commit SHA.
- Prekės ženklas yra sugeneruota laikinoji piktograma; ekrano nuotraukų dar nėra.
- Jokio paskelbimo parduotuvėse (Play/App Store) — pagal sumanymą, reikalingas aiškus leidimas ir kredencialai.

## Licencijavimo įsipareigojimai

- Visas produktas GPL-3.0-or-later (TinyASR kodas + modeliai to reikalauja).
- Į repozitoriją įtrauktas TinyASR šaltinio kodas nepakeistas, išskyrus paketavimo laukus; `crates/tinyasr/VENDORED.md` įrašo užfiksuotą commit'ą. Crates.io `tinyasr` 0.1.0 yra API v9, todėl įtraukiama API v10.
- NOTICE faile pateikiamas Silero VAD (MIT) ir YODAS v3 (CC BY 3.0) priskyrimas. Priklausomybių licencijos tikrinamos saugumo darbo eigų procese; `cargo license` išvestį reikėtų peržiūrėti kiekvienai laidai.

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
