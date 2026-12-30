# Istraživanje: postojeći projekti i TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: pregled na razini izvornog koda javnih README datoteka, licenci,
strukture repozitorija i popisa tijekova rada. Nijedan kôd treće strane
nije izvršen ni kopiran.

## Referentni projekti

| Projekt | Skup tehnologija | Platforme | ASR | Licenca | Što dokazuje / ograničenja |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobilno + stolno + poslovno + CLI | macOS/Windows/Linux, mobilno | Lokalni Whisper (opcionalni GPU) ili pružatelji u oblaku, AI čišćenje, sinkronizacija pojmovnika | AGPL-3.0 | Potpuna površina proizvoda postoji, ali je opseg (poslovno, sinkronizacija, oblak) daleko teži od laganog izvanmrežnog alata. |
| Handy | Tauri (Rust + React), pakiranje Nix | stolna računala Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Najbliža referenca za UX na stolnim računalima: prečac za držanje/prebacivanje, lijepljenje u bilo koje polje, zastavice za daljinsko upravljanje CLI-jem (`--toggle-transcription`, `--cancel`) — obrazac zaobilaznog rješenja za Wayland. Bez mobilne verzije, modeli su stotine MB. |
| OpenWhispr | Electron + React, Expo mobilno | macOS/Windows/Linux, mobilno | Lokalni Whisper/Parakeet/CoreML + oblak BYOK, sastanci, diarizacija, agenti | MIT | Najširi skup značajki i matrica izdanja (dmg/exe/AppImage/deb/rpm), ali Electronov otisak i opseg oblaka/agenata proturječe cilju lakoće. |
| JDrechsler/speech-to-text | Tauri (Svelte) | stolna računala macOS/Windows/Linux | Lokalni Whisper (148 MB–1,6 GB) ili oblak BYOK, LLM prepisivanje, profili po aplikaciji | MIT | Dobri obrasci: učitavanje modela na prečac/istovar nakon mirovanja, pričuvno kopiranje u međuspremnik kad je pristupačnost odbijena, poštena tablica „kamo ide moj glas". Bez mobilne verzije. |
| TinyASR (dkaraush) | Rust biblioteka bez ovisnosti, C API, WASM | Mobilno/stolno/preglednik (tvrdi se) | INT4 Zipformer/Zapformer, 38 paketa / 75 jezika, strujanje + drugi prolaz, interpunkcija, vremenske oznake, Silero VAD, tinylid LID, tinypar odlomci | GPL-3.0-or-later (kôd **i** modeli) | Razlikovna značajka: ~30–38 MiB po paketu, ~40–46 MB RAM-a. Perzijski paket postoji; postoji i zajednički paket `en-fa`. |

## Činjenice o TinyASR-u provjerene iz službenih izvora

- Rust crate `tinyasr` 0.1.0, izdanje 2024, `crate-type = ["rlib", "staticlib"]`,
  značajke `std` (zadano) i `c-api`, **bez ovisnosti**.
  Izvorna gradnja: `cargo build --release --features c-api` →
  `libtinyasr.a`, zaglavlja `include/tinyasr.h`, `include/tinylid.h`.
- SIMD jezgre: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Samo CPU.
- Modeli na Hugging Faceu `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 paketa), `tinylid.bin.gz` (~4 MiB, 78 jezika), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32 kontrolne točke pod
  `checkpoints/float32/` krajnji korisnici nikada ne smiju preuzimati.
- Perzijski: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1 (mjerilo
  uzvodno, paket 34,2 MiB). Engleski: 7,8/3,4 FLEURS, 13,5/6,6 CV17.
  To su brojke uzvodno, a ne naša mjerenja.
- Paket `en-fa` postoji, pa zadana instalacija perzijski+engleski može
  biti jedno preuzimanje od ~35 MiB umjesto dvaju paketa.
- Licenca: GPL-3.0-or-later za biblioteku i modele; uzvodno izričito
  traži od distributera da objave izvorni kôd aplikacije. Silero VAD
  je MIT; podaci za obuku YODAS v3 su CC BY 3.0 (potrebno navođenje
  izvora).

## Što ovaj projekt radi drugačije

1. TinyASR na prvom mjestu umjesto Whispera: jedan paket od ~35 MiB
   pokriva fa+en, naspram preuzimanja Whispera od 148 MB–1,6 GB u
   referencama.
2. Bez oblaka, bez računa, bez API ključa, bez telemetrije — uopće,
   a ne kao način rada.
3. Perzijski/engleski kao prvorazredni: RTL sučelje, mješovito
   diktiranje fa/en, rječnik za fa.
4. Pravi Android IME (InputMethodService) i usklađen dizajn za iOS
   (proširenja tipkovnice nemaju pristup mikrofonu; snimanje se odvija
   u aplikaciji koja sadrži proširenje, tekst umeće proširenje putem
   App Group).
5. GPL-3.0-or-later za cijeli proizvod, u skladu s obvezama TinyASR-a,
   umjesto pretvaranja da je licenca permisivna.

## Otvorena pitanja koja treba provjeriti gradnjom (ne pretpostavljati)

- Točna površina Rust API-ja `tinyasr` 0.1.0 (tip sesije u strujanju,
  zvučni format: očekivana frekvencija uzorkovanja/kanali, model
  niti, otkazivanje).
- Je li crate objavljen na crates.io ili mora biti pričvršćena git
  ovisnost; u oba slučaja pričvrstiti po commitu.
- Učitavanje datoteke modela: učitavanje `.tzf.gz` u strujanju naspram
  dekomprimiranog `.tzf`.
- Ponašanje na Linuxu ARM64, Windowsu ARM64, macOS-u Intel (SIMD
  pričuvna rješenja).
- Ograničenja memorije proširenja tipkovnice na iOS-u naspram ~46 MB
  RAM-a modela: model vjerojatno ne može živjeti u proširenju; mora
  živjeti u aplikaciji koja ga sadrži.

## Naziv

Izvorni radni naziv „VoxType" sudara se s najmanje tri javna projekta
glasovnog tipkanja (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Projekt je 2026-12-28 preimenovan u **AvaType**
(آواتایپ).

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
