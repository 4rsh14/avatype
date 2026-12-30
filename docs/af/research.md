# Navorsing: bestaande projekte en TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: inspeksie op bronniveau van openbare README's, lisensies,
bewaarplekstruktuur en werkstroomlyste. Geen derdeparty-kode is uitgevoer
of gekopieer nie.

## Verwysingsprojekte

| Projek | Stapel | Platforms | ASR | Lisensie | Wat dit bewys / beperkings |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript-monorepo, mobiel + rekenaar + onderneming + CLI | macOS/Windows/Linux, mobiel | Plaaslike Whisper (opsionele GPU) of wolkverskaffers, KI-skoonmaak, glossariumsinkronisering | AGPL-3.0 | 'n Volledige produkoppervlak bestaan, maar die omvang (onderneming, sinkronisering, wolk) is baie swaarder as 'n liggewig vanlyn hulpmiddel. |
| Handy | Tauri (Rust + React), Nix-verpakking | Windows/macOS/Linux-rekenaar | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Naaste verwysing vir rekenaar-gebruikerservaring: hou-/wissel-sneltoets, plak in enige veld, CLI-afstandbeheervlae (`--toggle-transcription`, `--cancel`) — die Wayland-omseilpatroon. Geen mobiel nie, modelle is honderde MB. |
| OpenWhispr | Electron + React, Expo-mobiel | macOS/Windows/Linux, mobiel | Plaaslike Whisper/Parakeet/CoreML + wolk-BYOK, vergaderings, diarisation, agente | MIT | Breedste kenmerkstel en vrystellingsmatriks (dmg/exe/AppImage/deb/rpm), maar Electron-voetspoor en wolk-/agentomvang weerspreek die liggewigdoel. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux-rekenaar | Plaaslike Whisper (148 MB–1.6 GB) of wolk-BYOK, LLM-herskryf, profiele per toepassing | MIT | Goeie patrone: model laai by sneltoets / ontlaai na ledigheid, knipbord-terugval wanneer Toeganklikheid geweier word, eerlike "waarheen gaan my stem"-tabel. Geen mobiel nie. |
| TinyASR (dkaraush) | Rust-biblioteek sonder afhanklikhede, C API, WASM | Mobiel/rekenaar/blaaier (beweer) | INT4 Zipformer/Zapformer, 38 pakkette / 75 tale, stroming + tweede deurgang, leestekens, tydstempels, Silero VAD, tinylid LID, tinypar-paragrawe | GPL-3.0-or-later (kode **en** modelle) | Die onderskeider: ~30–38 MiB per pakket, ~40–46 MB RAM. 'n Persiese pakket bestaan; 'n gekombineerde `en-fa`-pakket bestaan ook. |

## TinyASR-feite wat uit amptelike bronne geverifieer is

- Rust-crate `tinyasr` 0.1.0, uitgawe 2024, `crate-type = ["rlib", "staticlib"]`,
  kenmerke `std` (verstek) en `c-api`, **nul afhanklikhede**.
  Inheemse bou: `cargo build --release --features c-api` →
  `libtinyasr.a`, koptekste `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kerns: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Slegs CPU.
- Modelle op Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pakkette), `tinylid.bin.gz` (~4 MiB, 78 tale), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32-kontrolepunte onder
  `checkpoints/float32/` mag nooit deur eindgebruikers afgelaai word nie.
- Persies: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (stroomop-
  maatstaf, pakket 34.2 MiB). Engels: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Dit is stroomop-syfers, nie ons metings nie.
- 'n `en-fa`-pakket bestaan, sodat die verstek Persies+Engels-installasie 'n
  enkele ~35 MiB-aflaai kan wees in plaas van twee pakkette.
- Lisensie: GPL-3.0-or-later vir biblioteek en modelle; stroomop vra
  verspreiders uitdruklik om toepassingsbronkode vry te stel. Silero VAD is
  MIT; opleidingsdata YODAS v3 is CC BY 3.0 (erkenning vereis).

## Wat hierdie projek anders doen

1. TinyASR-eerste in plaas van Whisper: een ~35 MiB-pakket dek fa+en, teenoor
   148 MB–1.6 GB Whisper-aflaaie in die verwysings.
2. Geen wolk, geen rekening, geen API-sleutel, geen telemetrie nie — glad
   nie, nie as 'n modus nie.
3. Persies/Engels eersteklas: RTL-koppelvlak, gemengde fa/en-diktering,
   fa-woordeboek.
4. Werklike Android-IME (InputMethodService) en 'n reëlgehoorsame
   iOS-ontwerp (sleutelbord-uitbreidings het geen mikrofoontoegang nie;
   opname gebeur in die bevattende toepassing, teks word deur die
   uitbreiding via App Group ingevoeg).
5. GPL-3.0-or-later vir die hele produk, wat by TinyASR-verpligtinge pas
   in plaas daarvan om 'n permissiewe lisensie voor te gee.

## Oop vrae om deur bou te valideer (nie aanvaar nie)

- Presiese Rust-API-oppervlak van `tinyasr` 0.1.0 (stromingsessietipe,
  klankformaat: verwagte steekproeftempo/kanale, draadmodel, kansellasie).
- Of die crate op crates.io gepubliseer is of 'n vasgespelde
  git-afhanklikheid moet wees; speld in elk geval per commit vas.
- Modellêer laai: `.tzf.gz`-stromingslaai teenoor gedekomprimeerde `.tzf`.
- Gedrag op Linux ARM64, Windows ARM64, macOS Intel (SIMD-terugvalle).
- Geheuebeperkings van iOS-sleutelbord-uitbreiding teenoor ~46 MB
  model-RAM: die model kan waarskynlik nie in die uitbreiding leef nie; dit
  moet in die bevattende toepassing leef.

## Naam

Die oorspronklike werknaam "VoxType" bots met ten minste drie openbare
stemtikprojekte (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Die projek is op 2026-12-28 na **AvaType** (آواتایپ) hernoem.

_Hierdie is 'n aanvanklike/masjienvertaling; verbeterings is welkom._
