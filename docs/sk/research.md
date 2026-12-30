# Výskum: existujúce projekty a TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Stav: kontrola verejných README, licencií, štruktúry repozitárov a zoznamov
pracovných postupov na úrovni zdrojového kódu. Žiadny kód tretej strany nebol
spustený ani skopírovaný.

## Referenčné projekty

| Projekt | Technologický zásobník | Platformy | ASR | Licencia | Čo dokazuje / obmedzenia |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobil + desktop + podnikové + CLI | macOS/Windows/Linux, mobil | Lokálny Whisper (voliteľné GPU) alebo cloudoví poskytovatelia, čistenie pomocou AI, synchronizácia glosára | AGPL-3.0 | Úplný povrch produktu existuje, ale rozsah (podnikové funkcie, synchronizácia, cloud) je oveľa ťažší než ľahký offline nástroj. |
| Handy | Tauri (Rust + React), balenie Nix | desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Najbližšia referencia pre používateľské prostredie na desktope: klávesová skratka drž/prepni, vloženie do ľubovoľného poľa, príznaky CLI na diaľkové ovládanie (`--toggle-transcription`, `--cancel`) — vzor náhradného riešenia pre Wayland. Žiadny mobil, modely majú stovky MB. |
| OpenWhispr | Electron + React, mobil Expo | macOS/Windows/Linux, mobil | Lokálne Whisper/Parakeet/CoreML + cloud BYOK, schôdze, diarizácia, agenti | MIT | Najširšia sada funkcií a matica vydaní (dmg/exe/AppImage/deb/rpm), ale stopa Electronu a rozsah cloudu/agentov odporujú cieľu ľahkosti. |
| JDrechsler/speech-to-text | Tauri (Svelte) | desktop macOS/Windows/Linux | Lokálny Whisper (148 MB–1.6 GB) alebo cloud BYOK, prepisovanie pomocou LLM, profily pre jednotlivé aplikácie | MIT | Dobré vzory: načítanie modelu pri klávesovej skratke/uvolnenie po nečinnosti, záložné použitie schránky pri zamietnutí Accessibility, poctivá tabuľka „kam ide môj hlas“. Žiadny mobil. |
| TinyASR (dkaraush) | Knižnica v Ruste bez závislostí, C API, WASM | Mobil/desktop/prehliadač (tvrdené) | INT4 Zipformer/Zapformer, 38 balíkov / 75 jazykov, priebežné spracovanie + druhý prechod, interpunkcia, časové značky, Silero VAD, identifikácia jazyka tinylid, odseky tinypar | GPL-3.0-or-later (kód **aj** modely) | Rozlišujúci prvok: ~30–38 MiB na balík, ~40–46 MB RAM. Existuje perzský balík; existuje aj kombinovaný balík `en-fa`. |

## Fakty o TinyASR overené z oficiálnych zdrojov

- Rust crate `tinyasr` 0.1.0, edícia 2024, `crate-type = ["rlib", "staticlib"]`,
  funkcie `std` (predvolená) a `c-api`, **nulové závislosti**.
  Natívne zostavenie: `cargo build --release --features c-api` →
  `libtinyasr.a`, hlavičkové súbory `include/tinyasr.h`, `include/tinylid.h`.
- Jadrá SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Len CPU.
- Modely na Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 balíkov), `tinylid.bin.gz` (~4 MiB, 78 jazykov), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Kontrolné body float32 pod
  `checkpoints/float32/` si koncoví používatelia nikdy nesmú sťahovať.
- Perzština: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (benchmark
  pôvodného projektu, balík 34.2 MiB). Angličtina: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Sú to čísla pôvodného projektu, nie naše merania.
- Balík `en-fa` existuje, takže predvolená inštalácia perzštiny+angličtiny
  môže byť jedno stiahnutie ~35 MiB namiesto dvoch balíkov.
- Licencia: GPL-3.0-or-later pre knižnicu aj modely; pôvodný projekt výslovne
  žiada distribútorov, aby zverejnili zdrojový kód aplikácie. Silero VAD je MIT;
  trénovacie dáta YODAS v3 sú CC BY 3.0 (vyžaduje sa uvedenie autorstva).

## Čo tento projekt robí inak

1. Najprv TinyASR namiesto Whisper: jeden balík ~35 MiB pokrýva fa+en, oproti
   sťahovaniam Whisper 148 MB–1.6 GB v referenciách.
2. Žiadny cloud, žiadny účet, žiadny kľúč API, žiadna telemetria — vôbec, nie
   ako režim.
3. Perzština/angličtina plnohodnotne: používateľské rozhranie RTL, zmiešané
   diktovanie fa/en, slovník fa.
4. Skutočné Android IME (InputMethodService) a vyhovujúci návrh pre iOS
   (rozšírenia klávesnice nemajú prístup k mikrofónu; nahrávanie prebieha
   v obsahujúcej aplikácii, text vkladá rozšírenie prostredníctvom App Group).
5. GPL-3.0-or-later pre celý produkt, v súlade s povinnosťami TinyASR namiesto
   predstierania permisívnej licencie.

## Otvorené otázky, ktoré treba overiť zostavením (nie predpokladať)

- Presný povrch Rust API `tinyasr` 0.1.0 (typ priebežnej relácie, formát zvuku:
  očakávaná vzorkovacia frekvencia/kanály, model vlákien, zrušenie).
- Či je crate zverejnený na crates.io, alebo musí byť pripnutou závislosťou
  z gitu; v oboch prípadoch pripnúť ku commitu.
- Načítavanie súborov modelu: priebežné načítanie `.tzf.gz` oproti
  dekomprimovanému `.tzf`.
- Správanie na Linux ARM64, Windows ARM64, macOS Intel (záložné riešenia SIMD).
- Limity pamäte rozšírenia klávesnice iOS oproti ~46 MB RAM modelu: model
  pravdepodobne nemôže žiť v rozšírení; musí žiť v obsahujúcej aplikácii.

## Názov

Pôvodný pracovný názov „VoxType“ koliduje s najmenej tromi verejnými projektmi
hlasového písania (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Projekt bol 2026-12-28 premenovaný na **AvaType** (آواتایپ).

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._
