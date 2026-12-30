# Raziskava: obstoječi projekti in TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Stanje: pregled javnih datotek README, licenc, strukture repozitorijev in seznamov potekov na ravni vira. Nobena koda tretjih oseb ni bila izvedena ali kopirana.

## Referenčni projekti

| Projekt | Sklad | Platforme | ASR | Licenca | Kaj dokazuje / omejitve |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mobilno + namizno + podjetniško + CLI | macOS/Windows/Linux, mobilno | Lokalni Whisper (izbirni GPU) ali ponudniki v oblaku, čiščenje z umetno inteligenco, sinhronizacija glosarja | AGPL-3.0 | Celotna površina izdelka obstaja, vendar je obseg (podjetniško, sinhronizacija, oblak) veliko težji od lahkega orodja brez povezave. |
| Handy | Tauri (Rust + React), pakiranje Nix | Namizje Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Najbližja referenca za namizni uporabniški vmesnik: bližnjica za držanje/preklop, lepljenje v katero koli polje, zastavice CLI za daljinsko upravljanje (`--toggle-transcription`, `--cancel`) — vzorec rešitve za Wayland. Brez mobilnega, modeli so stotine MB. |
| OpenWhispr | Electron + React, mobilno Expo | macOS/Windows/Linux, mobilno | Lokalni Whisper/Parakeet/CoreML + oblak BYOK, sestanki, diarizacija, agenti | MIT | Najširši nabor funkcij in matrika izdaj (dmg/exe/AppImage/deb/rpm), vendar odtis Electrona ter obseg oblaka/agentov nasprotujeta lahkemu cilju. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Namizje macOS/Windows/Linux | Lokalni Whisper (148 MB–1.6 GB) ali oblak BYOK, prepis z LLM, profili za vsako aplikacijo | MIT | Dobri vzorci: nalaganje modela ob bližnjici/razbremenitev po mirovanju, rezervno odložišče, ko je dostopnost zavrnjena, poštena tabela »kam gre moj glas«. Brez mobilnega. |
| TinyASR (dkaraush) | Knjižnica Rust brez odvisnosti, API C, WASM | Mobilno/namizno/brskalnik (trditev) | INT4 Zipformer/Zapformer, 38 paketov / 75 jezikov, pretakanje + drugi prehod, ločila, časovni žigi, Silero VAD, prepoznavanje jezika tinylid, odstavki tinypar | GPL-3.0-or-later (koda **in** modeli) | Razlikovalnik: ~30–38 MiB na paket, ~40–46 MB RAM-a. Perzijski paket obstaja; obstaja tudi kombinirani paket `en-fa`. |

## Dejstva o TinyASR, preverjena iz uradnih virov

- Zaboj Rust `tinyasr` 0.1.0, izdaja 2024, `crate-type = ["rlib", "staticlib"]`, funkcije `std` (privzeto) in `c-api`, **nič odvisnosti**. Izvorna gradnja: `cargo build --release --features c-api` → `libtinyasr.a`, glave `include/tinyasr.h`, `include/tinylid.h`.
- Jedra SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Samo procesor.
- Modeli na Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 paketov), `tinylid.bin.gz` (~4 MiB, 78 jezikov), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Kontrolne točke Float32 pod `checkpoints/float32/` končni uporabniki nikoli ne smejo prenesti.
- Perzijščina: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (primerjalni test pri viru, paket 34.2 MiB). Angleščina: 7.8/3.4 FLEURS, 13.5/6.6 CV17. To so številke pri viru, ne naše meritve.
- Paket `en-fa` obstaja, zato je privzeta namestitev perzijščina+angleščina lahko en sam prenos ~35 MiB namesto dveh paketov.
- Licenca: GPL-3.0-or-later za knjižnico in modele; vir izrecno prosi distributerje, naj objavijo izvorno kodo aplikacije. Silero VAD je MIT; podatki za učenje YODAS v3 so CC BY 3.0 (navedba obvezna).

## Kaj ta projekt dela drugače

1. Najprej TinyASR namesto Whisperja: en paket ~35 MiB pokriva fa+en, v primerjavi s prenosi Whisperja 148 MB–1.6 GB v referencah.
2. Brez oblaka, brez računa, brez ključa API, brez telemetrije — sploh, ne kot način.
3. Perzijščina/angleščina prvorazredni: vmesnik RTL, mešano narekovanje fa/en, slovar fa.
4. Pravi Android IME (InputMethodService) in skladna zasnova za iOS (razširitve tipkovnice nimajo dostopa do mikrofona; snemanje poteka v vsebujoči aplikaciji, besedilo vstavi razširitev prek App Group).
5. GPL-3.0-or-later za celoten izdelek, v skladu z obveznostmi TinyASR, namesto pretvarjanja o permisivni licenci.

## Odprta vprašanja za validacijo z gradnjo (ne predpostavljena)

- Natančna površina API Rust `tinyasr` 0.1.0 (vrsta pretočne seje, zvočni format: pričakovana frekvenca vzorčenja/kanali, model niti, preklic).
- Ali je zaboj objavljen na crates.io ali mora biti pripeta odvisnost git; v obeh primerih pripnite po commitu.
- Nalaganje datotek modela: pretočno nalaganje `.tzf.gz` proti razpakiranemu `.tzf`.
- Vedenje na Linux ARM64, Windows ARM64, macOS Intel (rezervne možnosti SIMD).
- Omejitve pomnilnika razširitve tipkovnice iOS proti ~46 MB RAM-a modela: model verjetno ne more živeti v razširitvi; živeti mora v vsebujoči aplikaciji.

## Ime

Izvirno delovno ime »VoxType« trči z vsaj tremi javnimi projekti glasovnega tipkanja (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Projekt je bil 2026-12-28 preimenovan v **AvaType** (آواتایپ).

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._
