# Uuring: olemasolevad projektid ja TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Olek: avalike README-de, litsentside, repositooriumide struktuuri ja
töövoogude loendite lähtekooditaseme kontroll. Ühtki kolmanda osapoole
koodi ei käivitatud ega kopeeritud.

## Võrdlusprojektid

| Projekt | Tehnoloogiapakk | Platvormid | ASR | Litsents | Mida see tõestab / piirangud |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScripti monorepo, mobiil + töölaud + ettevõte + CLI | macOS/Windows/Linux, mobiil | Kohalik Whisper (valikuline GPU) või pilveteenuse pakkujad, tehisintellektiga puhastamine, sõnastiku sünkroonimine | AGPL-3.0 | Täielik toote pind on olemas, kuid ulatus (ettevõte, sünkroonimine, pilv) on palju raskem kui kerge võrguühenduseta tööriist. |
| Handy | Tauri (Rust + React), Nix-pakendamine | Windows/macOS/Linuxi töölaud | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Lähim töölaua kasutuskogemuse võrdlus: hoidmis-/ümberlülituskiirklahv, kleepimine igasse väljale, CLI kaugjuhtimislipud (`--toggle-transcription`, `--cancel`) — Waylandi lahenduse muster. Mobiili pole, mudelid on sadu MB. |
| OpenWhispr | Electron + React, Expo mobiil | macOS/Windows/Linux, mobiil | Kohalik Whisper/Parakeet/CoreML + pilve BYOK, koosolekud, diariseerimine, agendid | MIT | Laiem funktsioonide komplekt ja väljalaskemaatriks (dmg/exe/AppImage/deb/rpm), kuid Electroni jalajälg ja pilve/agentide ulatus on vastuolus kerge eesmärgiga. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linuxi töölaud | Kohalik Whisper (148 MB–1.6 GB) või pilve BYOK, LLM-ümberkirjutus, rakendusepõhised profiilid | MIT | Head mustrid: mudeli laadimine kiirklahviga / mahalaadimine pärast jõudeolekut, lõikelaua varuvariant, kui juurdepääsetavus on keelatud, aus tabel „kuhu mu hääl läheb“. Mobiili pole. |
| TinyASR (dkaraush) | Sõltuvusteta Rusti teek, C API, WASM | Mobiil/töölaud/brauser (väidetavalt) | INT4 Zipformer/Zapformer, 38 pakki / 75 keelt, voogedastus + teine käik, kirjavahemärgid, ajatemplid, Silero VAD, tinylid LID, tinypar lõigud | GPL-3.0-or-later (kood **ja** mudelid) | Erinevus: ~30–38 MiB paki kohta, ~40–46 MB RAM-i. Pärsia keele pakk on olemas; olemas on ka `en-fa` ühine pakk. |

## Ametlikest allikatest kontrollitud TinyASR-i faktid

- Rusti crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`,
  funktsioonid `std` (vaikimisi) ja `c-api`, **sõltuvused puuduvad**.
  Natiivne ehitus: `cargo build --release --features c-api` →
  `libtinyasr.a`, päised `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-tuumad: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Ainult protsessor.
- Mudelid Hugging Face'is `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pakki), `tinylid.bin.gz` (~4 MiB, 78 keelt), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32 kontrollpunkte kaustas
  `checkpoints/float32/` ei tohi lõppkasutajad kunagi alla laadida.
- Pärsia keel: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (ülesvoolu
  võrdlustest, pakk 34.2 MiB). Inglise keel: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Need on ülesvoolu arvud, mitte meie mõõtmised.
- `en-fa` pakk on olemas, seega võib vaikimisi pärsia+inglise paigaldus olla
  üks ~35 MiB allalaadimine kahe paki asemel.
- Litsents: GPL-3.0-or-later teegile ja mudelitele; ülesvool palub
  levitajatel sõnaselgelt rakenduse lähtekood avaldada. Silero VAD on MIT;
  treeningandmed YODAS v3 on CC BY 3.0 (viitamine nõutav).

## Mida see projekt teeb teisiti

1. TinyASR esikohal Whisperi asemel: üks ~35 MiB pakk katab fa+en, võrreldes
   võrdlusprojektide 148 MB–1.6 GB Whisperi allalaadimistega.
2. Pilve pole, kontot pole, API-võtit pole, telemeetriat pole — üldse mitte,
   mitte režiimina.
3. Pärsia/inglise keel esiklassina: RTL kasutajaliides, segatud fa/en
   dikteerimine, fa sõnastik.
4. Tõeline Androidi IME (InputMethodService) ja nõuetele vastav iOSi disain
   (klaviatuurilaiendustel pole juurdepääsu mikrofonile; salvestamine toimub
   sisaldavas rakenduses, tekst sisestatakse laienduse poolt App Groupi kaudu).
5. GPL-3.0-or-later kogu tootele, vastavuses TinyASR-i kohustustega, selle
   asemel et teeselda lubavat litsentsi.

## Avatud küsimused, mida ehitamisega valideerida (mitte eeldada)

- `tinyasr` 0.1.0 täpne Rusti API pind (voogedastusseansi tüüp, heli
  vorming: eeldatav diskreetimissagedus/kanalid, lõimede mudel, tühistamine).
- Kas crate on avaldatud crates.io-s või peab see olema kinnitatud giti
  sõltuvus; kinnitage igal juhul commit'i järgi.
- Mudelifaili laadimine: `.tzf.gz` vooglaadimine vs lahtipakitud `.tzf`.
- Käitumine Linux ARM64-l, Windows ARM64-l, macOS Intelil (SIMD varuvariandid).
- iOSi klaviatuurilaienduse mälupiirangud vs ~46 MB mudeli RAM: mudel ei saa
  tõenäoliselt laienduses elada; see peab elama sisaldavas rakenduses.

## Nimi

Algne tööpealkiri „VoxType“ põrkub vähemalt kolme avaliku
häälkirjutamisprojektiga (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Projekt nimetati 2026-12-28 ümber **AvaType**'iks (آواتایپ).

_See on esialgne/masintõlge ja selle parandamine on teretulnud._
