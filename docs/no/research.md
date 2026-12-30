# Forskning: eksisterende prosjekter og TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: undersøkelse på kildenivå av offentlige README-er, lisenser,
repositoriestruktur og arbeidsflytlister. Ingen tredjepartskode ble
kjørt eller kopiert.

## Referanseprosjekter

| Prosjekt | Stack | Plattformer | ASR | Lisens | Hva det beviser / begrensninger |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript-monorepo, mobil + skrivebord + enterprise + CLI | macOS/Windows/Linux, mobil | Lokal Whisper (valgfri GPU) eller skyleverandører, AI-opprydding, ordlistesynk | AGPL-3.0 | En fullstendig produktflate finnes, men omfanget (enterprise, synk, sky) er langt tyngre enn et lettvekts offline-verktøy. |
| Handy | Tauri (Rust + React), Nix-pakking | Windows/macOS/Linux-skrivebord | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Nærmeste referansen for skrivebords-UX: hold-/vekslehurtigtast, lim inn i ethvert felt, CLI-flagg for fjernstyring (`--toggle-transcription`, `--cancel`) — mønsteret for Wayland-løsningen. Ingen mobil, modellene er hundrevis av MB. |
| OpenWhispr | Electron + React, Expo-mobil | macOS/Windows/Linux, mobil | Lokal Whisper/Parakeet/CoreML + sky-BYOK, møter, diarisering, agenter | MIT | Bredeste funksjonssettet og utgivelsesmatrisen (dmg/exe/AppImage/deb/rpm), men Electrons fotavtrykk og sky-/agentomfanget motsier lettvektsmålet. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux-skrivebord | Lokal Whisper (148 MB–1,6 GB) eller sky-BYOK, LLM-omskriving, profiler per app | MIT | Gode mønstre: modelllasting ved hurtigtast/avlasting etter inaktivitet, utklippstavlereserve når Tilgjengelighet nektes, ærlig tabell over «hvor tar stemmen min veien». Ingen mobil. |
| TinyASR (dkaraush) | Rust-bibliotek uten avhengigheter, C API, WASM | Mobil/skrivebord/nettleser (påstått) | INT4 Zipformer/Zapformer, 38 pakker / 75 språk, strømming + andre passering, tegnsetting, tidsstempler, Silero VAD, tinylid LID, tinypar-avsnitt | GPL-3.0-or-later (kode **og** modeller) | Det som skiller ut: ~30–38 MiB per pakke, ~40–46 MB RAM. Persisk pakke finnes; en kombinert `en-fa`-pakke finnes også. |

## TinyASR-fakta verifisert fra offisielle kilder

- Rust-craten `tinyasr` 0.1.0, edition 2024,
  `crate-type = ["rlib", "staticlib"]`, funksjoner `std` (standard) og
  `c-api`, **null avhengigheter**. Innebygd bygg:
  `cargo build --release --features c-api` → `libtinyasr.a`, headere
  `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kjerner: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/
  AVX2/AVX, WASM SIMD128. Kun CPU.
- Modeller på Hugging Face `TelegramMessenger/TinyASR`:
  `models/*.tzf.gz` (38 pakker), `tinylid.bin.gz` (~4 MiB, 78 språk),
  `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32-
  sjekkpunkter under `checkpoints/float32/` må aldri lastes ned av
  sluttbrukere.
- Persisk: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1
  (referansetall oppstrøms, pakke 34,2 MiB). Engelsk: 7,8/3,4 FLEURS,
  13,5/6,6 CV17. Dette er tall oppstrøms, ikke våre målinger.
- En `en-fa`-pakke finnes, så standardinstallasjonen persisk+engelsk
  kan være én enkelt nedlasting på ~35 MiB i stedet for to pakker.
- Lisens: GPL-3.0-or-later for bibliotek og modeller; oppstrøms ber
  uttrykkelig distributører om å frigi appens kildekode. Silero VAD er
  MIT; treningsdataene YODAS v3 er CC BY 3.0 (attribusjon kreves).

## Hva dette prosjektet gjør annerledes

1. TinyASR først i stedet for Whisper: én pakke på ~35 MiB dekker
   fa+en, mot Whisper-nedlastinger på 148 MB–1,6 GB i referansene.
2. Ingen sky, ingen konto, ingen API-nøkkel, ingen telemetri — i det
   hele tatt, ikke som en modus.
3. Persisk/engelsk førsteklasses: RTL-grensesnitt, blandet
   fa/en-diktering, fa-ordbok.
4. Ekte Android-IME (InputMethodService) og et regelrett iOS-design
   (tastaturutvidelser har ingen mikrofongang; opptak skjer i den
   inneholdende appen, tekst settes inn av utvidelsen via App Group).
5. GPL-3.0-or-later for hele produktet, i tråd med TinyASRs
   forpliktelser i stedet for å late som det har en tillatende lisens.

## Åpne spørsmål å validere ved å bygge (ikke antatt)

- Nøyaktig Rust-API-flate for `tinyasr` 0.1.0 (type for strømmende
  økt, lydformat: forventet samplingsfrekvens/kanaler, trådmodell,
  avbryting).
- Om craten er publisert på crates.io eller må være en festet
  git-avhengighet; fest ved commit i begge tilfeller.
- Modellfillasting: strømmende lasting av `.tzf.gz` mot dekomprimert
  `.tzf`.
- Oppførsel på Linux ARM64, Windows ARM64, macOS Intel
  (SIMD-reserver).
- Minnegrenser for iOS-tastaturutvidelser mot ~46 MB modell-RAM:
  modellen kan sannsynligvis ikke bo i utvidelsen; den må bo i den
  inneholdende appen.

## Navn

Det opprinnelige arbeidsnavnet «VoxType» kolliderer med minst tre
offentlige taletiltekst-prosjekter (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Prosjektet ble omdøpt til **AvaType** (آواتایپ)
den 2026-12-28.

---
*Dette er en første/maskinell oversettelse; forbedringer er velkomne.*
