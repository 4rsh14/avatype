# Istraživanje: postojeći projekti i TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Status: inspekcija na nivou izvornog koda javnih README datoteka, licenci, strukture
repozitorija i popisa workflowa. Kod trećih strana nije izvršavan niti kopiran.

## Referentni projekti

| Projekat | Tehnološki skup (stack) | Platforme | ASR | Licenca | Šta dokazuje / ograničenja |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobilno + desktop + enterprise + CLI | macOS/Windows/Linux, mobilno | Lokalni Whisper (opcionalno GPU) ili cloud provajderi, AI čišćenje, sinhronizacija glosara | AGPL-3.0 | Potpuna površina proizvoda postoji, ali je opseg (enterprise, sinhronizacija, oblak) daleko teži od laganog offline alata. |
| Handy | Tauri (Rust + React), Nix pakiranje | Windows/macOS/Linux desktop | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Najbliža referenca za desktop UX: prečica za držanje/prebacivanje, lijepljenje u bilo koje polje, CLI zastavice za daljinsko upravljanje (`--toggle-transcription`, `--cancel`) — obrazac zaobilaznog rješenja za Wayland. Bez mobilnog, modeli su stotine MB. |
| OpenWhispr | Electron + React, Expo mobilno | macOS/Windows/Linux, mobilno | Lokalni Whisper/Parakeet/CoreML + cloud BYOK, sastanci, diarizacija, agenti | MIT | Najširi skup značajki i matrica izdanja (dmg/exe/AppImage/deb/rpm), ali Electronov otisak i opseg oblaka/agenata protivrječe cilju lakoće. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux desktop | Lokalni Whisper (148 MB–1.6 GB) ili cloud BYOK, LLM prepisivanje, profili po aplikaciji | MIT | Dobri obrasci: učitavanje modela na prečicu/iskrcavanje nakon neaktivnosti, rezervno rješenje putem međuspremnika kada je pristupačnost (Accessibility) odbijena, poštena tabela „kuda ide moj glas“. Bez mobilnog. |
| TinyASR (dkaraush) | Rust biblioteka bez zavisnosti, C API, WASM | Mobilno/desktop/preglednik (tvrdi se) | INT4 Zipformer/Zapformer, 38 paketa / 75 jezika, streaming + drugi prolaz, interpunkcija, vremenske oznake, Silero VAD, tinylid LID, tinypar odlomci | GPL-3.0-or-later (kod **i** modeli) | Razlikovna značajka: ~30–38 MiB po paketu, ~40–46 MB RAM-a. Perzijski paket postoji; postoji i kombinirani paket `en-fa`. |

## Činjenice o TinyASR-u provjerene iz službenih izvora

- Rust crate `tinyasr` 0.1.0, izdanje 2024, `crate-type = ["rlib", "staticlib"]`,
  značajke `std` (zadana) i `c-api`, **bez zavisnosti**.
  Izvorna (native) izgradnja: `cargo build --release --features c-api` →
  `libtinyasr.a`, zaglavlja `include/tinyasr.h`, `include/tinylid.h`.
- SIMD kerneli: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Samo CPU.
- Modeli na Hugging Faceu `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 paketa), `tinylid.bin.gz` (~4 MiB, 78 jezika), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32 kontrolne tačke (checkpoints) pod
  `checkpoints/float32/` krajnji korisnici nikada ne smiju preuzimati.
- Perzijski: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (uzvodni
  benchmark, paket 34.2 MiB). Engleski: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  To su uzvodni brojevi, ne naša mjerenja.
- Paket `en-fa` postoji, pa zadana instalacija perzijski+engleski može biti
  jedno preuzimanje od ~35 MiB umjesto dva paketa.
- Licenca: GPL-3.0-or-later za biblioteku i modele; uzvodni projekat izričito traži od
  distributera da objave izvorni kod aplikacije. Silero VAD je MIT; podaci za obuku
  YODAS v3 su CC BY 3.0 (potrebno navođenje zasluga).

## Šta ovaj projekat radi drugačije

1. TinyASR na prvom mjestu umjesto Whispera: jedan paket od ~35 MiB pokriva fa+en, naspram
   Whisper preuzimanja od 148 MB–1.6 GB u referencama.
2. Bez oblaka, bez računa, bez API ključa, bez telemetrije — uopće, ne kao režim.
3. Perzijski/engleski s punom podrškom: RTL korisnički interfejs, miješano fa/en diktiranje, fa rječnik.
4. Prava Android IME (InputMethodService) i usklađen iOS dizajn
   (proširenja tastature nemaju pristup mikrofonu; snimanje se odvija u
   matičnoj aplikaciji, tekst umeće proširenje putem App Group).
5. GPL-3.0-or-later za cijeli proizvod, u skladu s obavezama TinyASR-a
   umjesto pretvaranja da je licenca permisivna.

## Otvorena pitanja koja treba provjeriti izgradnjom (ne pretpostavljati)

- Tačna površina Rust API-ja za `tinyasr` 0.1.0 (tip streaming sesije, format
  zvuka: očekivana frekvencija uzorkovanja/kanali, model niti, otkazivanje).
- Da li je crate objavljen na crates.io ili mora biti fiksirana git
  zavisnost; u oba slučaja fiksirati po commitu.
- Učitavanje datoteke modela: streaming učitavanje `.tzf.gz` naspram dekomprimiranog `.tzf`.
- Ponašanje na Linuxu ARM64, Windowsu ARM64, macOS-u Intel (SIMD rezervna rješenja).
- Ograničenja memorije proširenja iOS tastature naspram ~46 MB RAM-a modela: model
  vjerovatno ne može živjeti u proširenju; mora živjeti u matičnoj aplikaciji.

## Naziv

Izvorni radni naziv „VoxType“ sudara se s najmanje tri javna
projekta glasovnog tipkanja (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Projekat je preimenovan u **AvaType** (آواتایپ) 2026-12-28.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._
