# Forskning: eksisterende projekter og TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: undersøgelse på kildeniveau af offentlige README'er, licenser,
repositoriestruktur og workflowlister. Ingen tredjepartskode blev kørt
eller kopieret.

## Referenceprojekter

| Projekt | Stack | Platforme | ASR | Licens | Hvad det beviser / begrænsninger |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript-monorepo, mobil + skrivebord + enterprise + CLI | macOS/Windows/Linux, mobil | Lokal Whisper (valgfri GPU) eller cloududbydere, AI-oprydning, ordlistesynk | AGPL-3.0 | En komplet produktflade findes, men omfanget (enterprise, synk, cloud) er langt tungere end et letvægts offline-værktøj. |
| Handy | Tauri (Rust + React), Nix-pakning | Windows/macOS/Linux-skrivebord | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Nærmeste reference for skrivebords-UX: hold-/skiftegenvej, indsæt i ethvert felt, CLI-flag til fjernstyring (`--toggle-transcription`, `--cancel`) — mønsteret til Wayland-løsningen. Ingen mobil, modellerne er hundredvis af MB. |
| OpenWhispr | Electron + React, Expo-mobil | macOS/Windows/Linux, mobil | Lokal Whisper/Parakeet/CoreML + cloud-BYOK, møder, diarisering, agenter | MIT | Bredeste funktionssæt og udgivelsesmatrix (dmg/exe/AppImage/deb/rpm), men Electrons fodaftryk og cloud-/agentomfanget modsiger letvægtsmålet. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux-skrivebord | Lokal Whisper (148 MB–1,6 GB) eller cloud-BYOK, LLM-omskrivning, profiler pr. app | MIT | Gode mønstre: modelindlæsning ved genvej/aflastning efter inaktivitet, udklipsholderreserve, når Tilgængelighed nægtes, ærlig tabel over "hvor går min stemme hen". Ingen mobil. |
| TinyASR (dkaraush) | Rust-bibliotek uden afhængigheder, C API, WASM | Mobil/skrivebord/browser (påstået) | INT4 Zipformer/Zapformer, 38 pakker / 75 sprog, streaming + anden gennemgang, tegnsætning, tidsstempler, Silero VAD, tinylid LID, tinypar-afsnit | GPL-3.0-or-later (kode **og** modeller) | Det, der skiller sig ud: ~30–38 MiB pr. pakke, ~40–46 MB RAM. Persisk pakke findes; en kombineret `en-fa`-pakke findes også. |

## TinyASR-fakta verificeret fra officielle kilder

- Rust-craten `tinyasr` 0.1.0, edition 2024,
  `crate-type = ["rlib", "staticlib"]`, funktioner `std` (standard) og
  `c-api`, **nul afhængigheder**. Indbygget bygning:
  `cargo build --release --features c-api` → `libtinyasr.a`, headere
  `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kerner: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/
  AVX2/AVX, WASM SIMD128. Kun CPU.
- Modeller på Hugging Face `TelegramMessenger/TinyASR`:
  `models/*.tzf.gz` (38 pakker), `tinylid.bin.gz` (~4 MiB, 78 sprog),
  `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32-
  checkpoints under `checkpoints/float32/` må aldrig downloades af
  slutbrugere.
- Persisk: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1
  (benchmark opstrøms, pakke 34,2 MiB). Engelsk: 7,8/3,4 FLEURS,
  13,5/6,6 CV17. Dette er tal opstrøms, ikke vores målinger.
- En `en-fa`-pakke findes, så standardinstallationen persisk+engelsk
  kan være én enkelt download på ~35 MiB i stedet for to pakker.
- Licens: GPL-3.0-or-later til bibliotek og modeller; opstrøms beder
  udtrykkeligt distributører om at frigive appens kildekode. Silero VAD
  er MIT; træningsdataene YODAS v3 er CC BY 3.0 (attribution kræves).

## Hvad dette projekt gør anderledes

1. TinyASR først i stedet for Whisper: én pakke på ~35 MiB dækker
   fa+en, mod Whisper-downloads på 148 MB–1,6 GB i referencerne.
2. Ingen cloud, ingen konto, ingen API-nøgle, ingen telemetri —
   overhovedet, ikke som en tilstand.
3. Persisk/engelsk førsteklasses: RTL-grænseflade, blandet
   fa/en-diktering, fa-ordbog.
4. Ægte Android-IME (InputMethodService) og et regelret iOS-design
   (tastaturudvidelser har ingen mikrofonadgang; optagelse sker i den
   indeholdende app, tekst indsættes af udvidelsen via App Group).
5. GPL-3.0-or-later til hele produktet, i tråd med TinyASR's
   forpligtelser i stedet for at lade som om det har en tilladende
   licens.

## Åbne spørgsmål at validere ved at bygge (ikke antaget)

- Præcis Rust-API-flade for `tinyasr` 0.1.0 (type til streamende
  session, lydformat: forventet samplingsfrekvens/kanaler,
  trådmodel, annullering).
- Om craten er udgivet på crates.io eller skal være en fastlåst
  git-afhængighed; lås fast ved commit i begge tilfælde.
- Modelfilindlæsning: streamende indlæsning af `.tzf.gz` mod
  dekomprimeret `.tzf`.
- Adfærd på Linux ARM64, Windows ARM64, macOS Intel (SIMD-reserver).
- Hukommelsesgrænser for iOS-tastaturudvidelser mod ~46 MB model-RAM:
  modellen kan sandsynligvis ikke bo i udvidelsen; den skal bo i den
  indeholdende app.

## Navn

Det oprindelige arbejdsnavn "VoxType" kolliderer med mindst tre
offentlige stemmeskrivningsprojekter (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Projektet blev omdøbt til **AvaType** (آواتایپ)
den 2026-12-28.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*
