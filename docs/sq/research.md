# Kërkimi: projektet ekzistuese dhe TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Gjendja: shqyrtim në nivel burimi i README-ve publike, licencave,
strukturës së repo-ve dhe listave të rrjedhave të punës. Asnjë kod i
palëve të treta nuk u ekzekutua apo u kopjua.

## Projektet e referencës

| Projekti | Stack-u | Platformat | ASR | Licenca | Çfarë provon / kufijtë |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, celular + desktop + ndërmarrje + CLI | macOS/Windows/Linux, celular | Whisper lokal (GPU opsionale) ose ofrues cloud, pastrim me AI, sinkronizim fjalori | AGPL-3.0 | Sipërfaqja e plotë e produktit ekziston, por qëllimi (ndërmarrje, sinkronizim, cloud) është shumë më i rëndë se një mjet i lehtë jashtë linje. |
| Handy | Tauri (Rust + React), paketim Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Referenca më e afërt e UX për desktop: shkurtore tastiere me mbajtje/ndërrim, ngjitje në çdo fushë, flamuj CLI për kontroll në distancë (`--toggle-transcription`, `--cancel`) — modeli i zgjidhjes anësore për Wayland. Pa celular, modelet janë qindra MB. |
| OpenWhispr | Electron + React, celular Expo | macOS/Windows/Linux, celular | Whisper/Parakeet/CoreML lokal + cloud BYOK, takime, diarizim, agjentë | MIT | Bashkësia më e gjerë e veçorive dhe matrica e publikimeve (dmg/exe/AppImage/deb/rpm), por gjurma e Electron dhe qëllimi cloud/agjentë bien ndesh me synimin për lehtësi. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper lokal (148 MB–1.6 GB) ose cloud BYOK, rishkrim me LLM, profile për çdo aplikacion | MIT | Modele të mira: ngarkimi i modelit me shkurtore tastiere/shkarkimi pas pasivitetit, alternativë clipboard kur Accessibility mohohet, tabelë e ndershme «ku shkon zëri im». Pa celular. |
| TinyASR (dkaraush) | Bibliotekë Rust pa varësi, C API, WASM | Celular/desktop/shfletues (i pretenduar) | INT4 Zipformer/Zapformer, 38 paketa / 75 gjuhë, transmetim + kalim i dytë, pikësim, vula kohore, Silero VAD, LID tinylid, paragrafë tinypar | GPL-3.0-or-later (kodi **dhe** modelet) | Dalluesi: ~30–38 MiB për paketë, ~40–46 MB RAM. Paketa persiane ekziston; ekziston edhe një paketë e kombinuar `en-fa`. |

## Fakte për TinyASR të verifikuara nga burime zyrtare

- Crate Rust `tinyasr` 0.1.0, edicioni 2024,
  `crate-type = ["rlib", "staticlib"]`, veçoritë `std` (parazgjedhje)
  dhe `c-api`, **zero varësi**. Ndërtimi vendas:
  `cargo build --release --features c-api` → `libtinyasr.a`, header-at
  `include/tinyasr.h`, `include/tinylid.h`.
- Bërthamat SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512
  VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Vetëm CPU.
- Modelet në Hugging Face `TelegramMessenger/TinyASR`:
  `models/*.tzf.gz` (38 paketa), `tinylid.bin.gz` (~4 MiB, 78 gjuhë),
  `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Checkpoint-et
  float32 nën `checkpoints/float32/` nuk duhet të shkarkohen kurrë nga
  përdoruesit përfundimtarë.
- Persisht: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (matje e
  rrjedhës së sipërme, paketa 34.2 MiB). Anglisht: 7.8/3.4 FLEURS,
  13.5/6.6 CV17. Këta janë numra të rrjedhës së sipërme, jo matjet tona.
- Një paketë `en-fa` ekziston, kështu që instalimi i parazgjedhur
  persisht+anglisht mund të jetë një shkarkim i vetëm ~35 MiB në vend
  të dy paketave.
- Licenca: GPL-3.0-or-later për bibliotekën dhe modelet; rrjedha e
  sipërme u kërkon shprehimisht shpërndarësve të publikojnë kodin
  burimor të aplikacionit. Silero VAD është MIT; të dhënat e trajnimit
  YODAS v3 janë CC BY 3.0 (atribuimi kërkohet).

## Çfarë bën ky projekt ndryshe

1. TinyASR në radhë të parë në vend të Whisper: një paketë ~35 MiB
   mbulon fa+en, kundrejt shkarkimeve Whisper 148 MB–1.6 GB në
   referenca.
2. Pa cloud, pa llogari, pa çelës API, pa telemetri — fare, jo si një
   mënyrë funksionimi.
3. Persishtja/anglishtja të klasit të parë: UI RTL, diktim i përzier
   fa/en, fjalor fa.
4. IME e vërtetë Android (InputMethodService) dhe një projektim iOS në
   përputhje me rregullat (zgjerimet e tastierës nuk kanë qasje në
   mikrofon; regjistrimi ndodh në aplikacionin përmbajtës, teksti futet
   nga zgjerimi përmes App Group).
5. GPL-3.0-or-later për të gjithë produktin, në përputhje me
   detyrimet e TinyASR, në vend që të shtiret një licencë lejuese.

## Pyetje të hapura për t'u vërtetuar duke ndërtuar (jo të supozuara)

- Sipërfaqja e saktë e API-së Rust të `tinyasr` 0.1.0 (lloji i
  seancës së transmetimit, formati i audios: shpejtësia e pritur e
  kampionimit/kanalet, modeli i fijeve, anulimi).
- Nëse crate-i është i publikuar në crates.io apo duhet të jetë një
  varësi git e fiksuar; fiksojeni sipas commit-it në të dy rastet.
- Ngarkimi i skedarit të modelit: ngarkim në transmetim i `.tzf.gz`
  kundrejt `.tzf` të dekompresuar.
- Sjellja në Linux ARM64, Windows ARM64, macOS Intel (alternativat
  SIMD).
- Kufijtë e memories së zgjerimit të tastierës iOS kundrejt ~46 MB RAM
  të modelit: modeli me gjasë nuk mund të jetojë në zgjerim; duhet të
  jetojë në aplikacionin përmbajtës.

## Emri

Emri fillestar i punës «VoxType» përplaset me të paktën tre projekte
publike shkrimi me zë (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Projekti u riemërtua në **AvaType** (آواتایپ) më
2026-12-28.

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._
