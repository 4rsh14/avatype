# Forskning: befintliga projekt och TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: granskning på källnivå av offentliga README-filer, licenser,
repositorystruktur och arbetsflödeslistor. Ingen tredjepartskod kördes
eller kopierades.

## Referensprojekt

| Projekt | Stack | Plattformar | ASR | Licens | Vad det bevisar / begränsningar |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript-monorepo, mobil + skrivbord + enterprise + CLI | macOS/Windows/Linux, mobil | Lokal Whisper (valfri GPU) eller molnleverantörer, AI-rensning, ordlistesynk | AGPL-3.0 | En fullständig produktyta finns, men omfattningen (enterprise, synk, moln) är långt tyngre än ett lättviktigt offline-verktyg. |
| Handy | Tauri (Rust + React), Nix-paketering | Windows/macOS/Linux-skrivbord | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Närmaste referensen för skrivbords-UX: håll-/växlingsgenväg, klistra in i vilket fält som helst, CLI-flaggor för fjärrstyrning (`--toggle-transcription`, `--cancel`) — mönstret för Wayland-lösningen. Ingen mobil, modellerna är hundratals MB. |
| OpenWhispr | Electron + React, Expo-mobil | macOS/Windows/Linux, mobil | Lokal Whisper/Parakeet/CoreML + moln-BYOK, möten, diarisering, agenter | MIT | Bredaste funktionsuppsättningen och releasematrisen (dmg/exe/AppImage/deb/rpm), men Electrons fotavtryck och moln-/agentomfattningen motsäger lättviktsmålet. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux-skrivbord | Lokal Whisper (148 MB–1,6 GB) eller moln-BYOK, LLM-omskrivning, profiler per app | MIT | Bra mönster: modellinläsning vid genväg/avlastning efter inaktivitet, urklippsreserv när Hjälpmedel nekas, ärlig tabell över "vart tar min röst vägen". Ingen mobil. |
| TinyASR (dkaraush) | Rust-bibliotek utan beroenden, C API, WASM | Mobil/skrivbord/webbläsare (påstått) | INT4 Zipformer/Zapformer, 38 paket / 75 språk, strömning + andra passage, interpunktion, tidsstämplar, Silero VAD, tinylid LID, tinypar-stycken | GPL-3.0-or-later (kod **och** modeller) | Det som skiljer ut: ~30–38 MiB per paket, ~40–46 MB RAM. Persiskt paket finns; ett kombinerat `en-fa`-paket finns också. |

## TinyASR-fakta verifierade från officiella källor

- Rust-craten `tinyasr` 0.1.0, edition 2024,
  `crate-type = ["rlib", "staticlib"]`, funktioner `std` (standard) och
  `c-api`, **noll beroenden**. Inbyggd byggnad:
  `cargo build --release --features c-api` → `libtinyasr.a`, headers
  `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kärnor: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/
  AVX2/AVX, WASM SIMD128. Endast CPU.
- Modeller på Hugging Face `TelegramMessenger/TinyASR`:
  `models/*.tzf.gz` (38 paket), `tinylid.bin.gz` (~4 MiB, 78 språk),
  `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32-
  kontrollpunkter under `checkpoints/float32/` får aldrig laddas ned
  av slutanvändare.
- Persiska: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1
  (riktmärke uppströms, paket 34,2 MiB). Engelska: 7,8/3,4 FLEURS,
  13,5/6,6 CV17. Dessa är siffror uppströms, inte våra mätningar.
- Ett `en-fa`-paket finns, så standardinstallationen persiska+engelska
  kan vara en enda nedladdning på ~35 MiB i stället för två paket.
- Licens: GPL-3.0-or-later för bibliotek och modeller; uppströms ber
  uttryckligen distributörer att släppa appens källkod. Silero VAD är
  MIT; träningsdatan YODAS v3 är CC BY 3.0 (attribution krävs).

## Vad detta projekt gör annorlunda

1. TinyASR först i stället för Whisper: ett paket på ~35 MiB täcker
   fa+en, mot Whisper-nedladdningar på 148 MB–1,6 GB i referenserna.
2. Inget moln, inget konto, ingen API-nyckel, ingen telemetri — alls,
   inte som ett läge.
3. Persiska/engelska förstklassigt: RTL-gränssnitt, blandad
   fa/en-diktering, fa-ordbok.
4. Riktig Android-IME (InputMethodService) och en regelrätt
   iOS-design (tangentbordstillägg har ingen mikrofonåtkomst;
   inspelning sker i den innehållande appen, text infogas av
   tillägget via App Group).
5. GPL-3.0-or-later för hela produkten, i linje med TinyASR:s
   skyldigheter i stället för att låtsas ha en tillåtande licens.

## Öppna frågor att validera genom att bygga (inte antagna)

- Exakt Rust-API-yta för `tinyasr` 0.1.0 (typ för strömmande session,
  ljudformat: förväntad samplingsfrekvens/kanaler, trådmodell,
  avbrytning).
- Om craten är publicerad på crates.io eller måste vara ett fastnålat
  git-beroende; nåla fast vid commit i båda fallen.
- Modellfilladdning: strömmande laddning av `.tzf.gz` mot dekomprimerad
  `.tzf`.
- Beteende på Linux ARM64, Windows ARM64, macOS Intel
  (SIMD-reserver).
- Minnesgränser för iOS-tangentbordstillägg mot ~46 MB modell-RAM:
  modellen kan sannolikt inte bo i tillägget; den måste bo i den
  innehållande appen.

## Namn

Det ursprungliga arbetsnamnet "VoxType" kolliderar med minst tre
offentliga röstskrivningsprojekt (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Projektet döptes om till **AvaType** (آواتایپ)
den 2026-12-28.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*
