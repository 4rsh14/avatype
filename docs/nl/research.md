# Onderzoek: bestaande projecten en TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: inspectie op broncodeniveau van publieke README's, licenties,
repositorystructuur en workflowlijsten. Er is geen code van derden
uitgevoerd of gekopieerd.

## Referentieprojecten

| Project | Stack | Platforms | ASR | Licentie | Wat het bewijst / beperkingen |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript-monorepo, mobiel + desktop + enterprise + CLI | macOS/Windows/Linux, mobiel | Lokale Whisper (optionele GPU) of cloudproviders, AI-opschoning, glossarium-sync | AGPL-3.0 | Er bestaat een volledig productoppervlak, maar de scope (enterprise, sync, cloud) is veel zwaarder dan een licht offline hulpmiddel. |
| Handy | Tauri (Rust + React), Nix-packaging | Windows/macOS/Linux-desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Dichtstbijzijnde desktop-UX-referentie: ingedrukt-houden/schakel-sneltoets, plakken in elk veld, CLI-flags voor afstandsbediening (`--toggle-transcription`, `--cancel`) — het Wayland-workaroundpatroon. Geen mobiel, modellen zijn honderden MB. |
| OpenWhispr | Electron + React, Expo-mobiel | macOS/Windows/Linux, mobiel | Lokale Whisper/Parakeet/CoreML + cloud-BYOK, vergaderingen, diarisatie, agents | MIT | Breedste functieset en releasematrix (dmg/exe/AppImage/deb/rpm), maar de Electron-voetafdruk en cloud/agent-scope spreken het lichtgewichtdoel tegen. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux-desktop | Lokale Whisper (148 MB–1.6 GB) of cloud-BYOK, LLM-herschrijving, profielen per app | MIT | Goede patronen: model laden bij sneltoets/ontladen na inactiviteit, klembord-fallback als Toegankelijkheid wordt geweigerd, eerlijke tabel "waar gaat mijn stem heen". Geen mobiel. |
| TinyASR (dkaraush) | Rust-bibliotheek zonder afhankelijkheden, C-API, WASM | Mobiel/desktop/browser (beweerd) | INT4 Zipformer/Zapformer, 38 pakketten / 75 talen, streaming + tweede passage, interpunctie, tijdstempels, Silero VAD, tinylid-LID, tinypar-alinea's | GPL-3.0-or-later (code **en** modellen) | De onderscheidende factor: ~30–38 MiB per pakket, ~40–46 MB RAM. Er bestaat een Perzisch pakket; er bestaat ook een gecombineerd `en-fa`-pakket. |

## TinyASR-feiten geverifieerd uit officiële bronnen

- Rust-crate `tinyasr` 0.1.0, editie 2024, `crate-type = ["rlib", "staticlib"]`,
  features `std` (standaard) en `c-api`, **nul afhankelijkheden**.
  Native build: `cargo build --release --features c-api` →
  `libtinyasr.a`, headers `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kernels: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Alleen CPU.
- Modellen op Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pakketten), `tinylid.bin.gz` (~4 MiB, 78 talen), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32-checkpoints onder
  `checkpoints/float32/` mogen nooit door eindgebruikers worden gedownload.
- Perzisch: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (upstream-
  benchmark, pakket 34.2 MiB). Engels: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Dit zijn upstream-cijfers, niet onze metingen.
- Er bestaat een `en-fa`-pakket, dus de standaardinstallatie Perzisch+Engels
  kan één download van ~35 MiB zijn in plaats van twee pakketten.
- Licentie: GPL-3.0-or-later voor bibliotheek en modellen; upstream vraagt
  distributeurs expliciet om de app-broncode vrij te geven. Silero VAD is
  MIT; trainingsdata YODAS v3 is CC BY 3.0 (attributie vereist).

## Wat dit project anders doet

1. TinyASR-eerst in plaats van Whisper: één pakket van ~35 MiB dekt fa+en,
   tegenover Whisper-downloads van 148 MB–1.6 GB in de referenties.
2. Geen cloud, geen account, geen API-sleutel, geen telemetrie — helemaal
   niet, niet als modus.
3. Perzisch/Engels volwaardig: RTL-UI, gemengd fa/en-dicteren, fa-woordenboek.
4. Echte Android-IME (InputMethodService) en een conform iOS-ontwerp
   (toetsenbord-extensies hebben geen microfoontoegang; opname gebeurt in de
   bevattende app, tekst wordt door de extensie via App Group ingevoegd).
5. GPL-3.0-or-later voor het hele product, passend bij de TinyASR-
   verplichtingen in plaats van een permissieve licentie te veinzen.

## Open vragen om te valideren door te bouwen (niet aangenomen)

- Exacte Rust-API van `tinyasr` 0.1.0 (type streaming-sessie, audioformaat:
  verwachte samplerate/kanalen, threadingmodel, annulering).
- Of de crate op crates.io is gepubliceerd of een vastgepinde git-
  afhankelijkheid moet zijn; pin in beide gevallen op commit.
- Modelbestand laden: streaming laden van `.tzf.gz` versus gedecomprimeerde
  `.tzf`.
- Gedrag op Linux ARM64, Windows ARM64, macOS Intel (SIMD-fallbacks).
- Geheugenlimieten van iOS-toetsenbord-extensie versus ~46 MB model-RAM: het
  model kan waarschijnlijk niet in de extensie leven; het moet in de
  bevattende app leven.

## Naam

De oorspronkelijke werknaam "VoxType" botst met minstens drie publieke
stemtypeprojecten (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Het project is op 2026-12-28 hernoemd naar **AvaType** (آواتایپ).

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._
