# Tyrimas: esami projektai ir TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Būsena: viešų README failų, licencijų, repozitorijų struktūros ir darbo eigų procesų sąrašų patikrinimas šaltinio kodo lygmeniu. Joks trečiųjų šalių kodas nebuvo vykdomas ar kopijuojamas.

## Atraminiai projektai

| Projektas | Technologijos | Platformos | ASR | Licencija | Ką tai įrodo / apribojimai |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobilioji + darbalaukio + įmonių + CLI | macOS/Windows/Linux, mobiliosios | Vietinis Whisper (nebūtinas GPU) arba debesijos teikėjai, DI valymas, žodynėlio sinchronizavimas | AGPL-3.0 | Visas produkto paviršius egzistuoja, tačiau apimtis (įmonės, sinchronizavimas, debesija) yra daug sunkesnė nei lengvo neprisijungus veikiančio įrankio. |
| Handy | Tauri (Rust + React), Nix paketavimas | Windows/macOS/Linux darbalaukis | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Artimiausia darbalaukio UX nuoroda: laikomas / perjungiamas spartusis klavišas, įklijavimas į bet kurį lauką, CLI nuotolinio valdymo vėliavėlės (`--toggle-transcription`, `--cancel`) — Wayland apėjimo modelis. Nėra mobiliųjų, modeliai siekia šimtus MB. |
| OpenWhispr | Electron + React, Expo mobilioji | macOS/Windows/Linux, mobiliosios | Vietinis Whisper/Parakeet/CoreML + debesija BYOK, susitikimai, diarizacija, agentai | MIT | Plačiausias funkcijų rinkinys ir laidų matrica (dmg/exe/AppImage/deb/rpm), tačiau Electron dydis ir debesijos / agentų apimtis prieštarauja lengvumo tikslui. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux darbalaukis | Vietinis Whisper (148 MB–1.6 GB) arba debesija BYOK, LLM perrašymas, profiliai kiekvienai programėlei | MIT | Geri modeliai: modelio įkėlimas paspaudus spartųjį klavišą / iškėlimas po neveikimo, iškarpinės atsarginis variantas, kai Accessibility leidimas nesuteiktas, sąžininga lentelė „kur keliauja mano balsas“. Nėra mobiliųjų. |
| TinyASR (dkaraush) | Rust biblioteka be priklausomybių, C API, WASM | Mobiliosios / darbalaukis / naršyklė (teigiama) | INT4 Zipformer/Zapformer, 38 paketai / 75 kalbos, srautinis + antras apdorojimas, skyryba, laiko žymos, Silero VAD, tinylid LID, tinypar pastraipos | GPL-3.0-or-later (kodas **ir** modeliai) | Išskirtinumas: ~30–38 MiB vienam paketui, ~40–46 MB RAM. Persų paketas egzistuoja; taip pat egzistuoja bendras `en-fa` paketas. |

## TinyASR faktai, patikrinti iš oficialių šaltinių

- Rust crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, funkcijos `std` (numatytoji) ir `c-api`, **jokių priklausomybių**. Natyvus kūrimas: `cargo build --release --features c-api` → `libtinyasr.a`, antraštės `include/tinyasr.h`, `include/tinylid.h`.
- SIMD branduoliai: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Tik CPU.
- Modeliai Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 paketai), `tinylid.bin.gz` (~4 MiB, 78 kalbos), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32 kontrolinių taškų (checkpoints), esančių `checkpoints/float32/`, galutiniai naudotojai niekada neturi atsisiųsti.
- Persų kalba: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (kūrėjų testas, paketas 34.2 MiB). Anglų kalba: 7.8/3.4 FLEURS, 13.5/6.6 CV17. Tai kūrėjų skaičiai, o ne mūsų matavimai.
- Egzistuoja `en-fa` paketas, todėl numatytasis persų + anglų diegimas gali būti vienas ~35 MiB atsisiuntimas, o ne du paketai.
- Licencija: GPL-3.0-or-later bibliotekai ir modeliams; kūrėjai aiškiai prašo platintojų išleisti programėlės šaltinio kodą. Silero VAD yra MIT; mokymo duomenys YODAS v3 yra CC BY 3.0 (būtinas priskyrimas).

## Kuo šis projektas skiriasi

1. Pirmiausia TinyASR, o ne Whisper: vienas ~35 MiB paketas apima fa+en, palyginti su 148 MB–1.6 GB Whisper atsisiuntimais atraminiuose projektuose.
2. Jokios debesijos, jokios paskyros, jokio API rakto, jokios telemetrijos — visai, o ne kaip režimas.
3. Persų / anglų kalbos pirmailės: RTL sąsaja, mišrus fa/en diktavimas, fa žodynas.
4. Tikra Android IME (InputMethodService) ir reikalavimus atitinkanti iOS sandara (klaviatūros plėtiniai neturi prieigos prie mikrofono; įrašymas vyksta pagrindinėje programėlėje, tekstą įterpia plėtinys per App Group).
5. GPL-3.0-or-later visam produktui, atitinkanti TinyASR įsipareigojimus, o ne apsimetanti leidžiančiąja licencija.

## Atviri klausimai, kuriuos reikia patikrinti kuriant (ne darant prielaidas)

- Tikslus `tinyasr` 0.1.0 Rust API paviršius (srautinės sesijos tipas, garso formatas: tikėtinas atrankos dažnis / kanalai, gijų modelis, atšaukimas).
- Ar crate paskelbtas crates.io, ar turi būti užfiksuota git priklausomybė; bet kuriuo atveju užfiksuoti pagal commit'ą.
- Modelio failo įkėlimas: `.tzf.gz` srautinis įkėlimas, palyginti su išskleistu `.tzf`.
- Elgsena Linux ARM64, Windows ARM64, macOS Intel sistemose (SIMD atsarginiai variantai).
- iOS klaviatūros plėtinio atminties ribos, palyginti su ~46 MB modelio RAM: modelis greičiausiai negali gyventi plėtinyje; jis turi gyventi pagrindinėje programėlėje.

## Pavadinimas

Pradinis darbinis pavadinimas „VoxType“ susikerta su bent trimis viešais balso rašymo projektais (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Projektas 2026-12-28 pervadintas į **AvaType** (آواتایپ).

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._
