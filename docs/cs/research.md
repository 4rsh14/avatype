# Výzkum: existující projekty a TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Stav: prohlídka veřejných README, licencí, struktury repozitářů a seznamů
workflow na úrovni zdrojového kódu. Žádný kód třetích stran nebyl spuštěn
ani zkopírován.

## Referenční projekty

| Projekt | Stack | Platformy | ASR | Licence | Co dokazuje / omezení |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mobil + desktop + enterprise + CLI | macOS/Windows/Linux, mobil | Místní Whisper (volitelně GPU) nebo cloudoví poskytovatelé, AI čištění, synchronizace glosáře | AGPL-3.0 | Úplný produktový povrch existuje, ale rozsah (enterprise, synchronizace, cloud) je mnohem těžší než lehký offline nástroj. |
| Handy | Tauri (Rust + React), balíčkování Nix | desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Nejbližší reference pro desktopové UX: klávesová zkratka podržet/přepnout, vložení do libovolného pole, příznaky CLI pro dálkové ovládání (`--toggle-transcription`, `--cancel`) — vzor náhradního řešení pro Wayland. Žádný mobil, modely mají stovky MB. |
| OpenWhispr | Electron + React, mobil Expo | macOS/Windows/Linux, mobil | Místní Whisper/Parakeet/CoreML + cloud BYOK, schůzky, diarizace, agenti | MIT | Nejširší sada funkcí a matice vydání (dmg/exe/AppImage/deb/rpm), ale stopa Electronu a rozsah cloudu/agentů odporují cíli lehkosti. |
| JDrechsler/speech-to-text | Tauri (Svelte) | desktop macOS/Windows/Linux | Místní Whisper (148 MB–1.6 GB) nebo cloud BYOK, přepis pomocí LLM, profily pro jednotlivé aplikace | MIT | Dobré vzory: načtení modelu při zkratce/uvolnění po nečinnosti, záloha přes schránku při odepření Accessibility, poctivá tabulka „kam jde můj hlas“. Žádný mobil. |
| TinyASR (dkaraush) | Knihovna v Rustu bez závislostí, C API, WASM | Mobil/desktop/prohlížeč (uváděno) | INT4 Zipformer/Zapformer, 38 balíčků / 75 jazyků, streamování + druhý průchod, interpunkce, časové značky, Silero VAD, tinylid LID, tinypar odstavce | GPL-3.0-or-later (kód **i** modely) | Rozlišovací prvek: ~30–38 MiB na balíček, ~40–46 MB RAM. Existuje perský balíček; existuje i kombinovaný balíček `en-fa`. |

## Fakta o TinyASR ověřená z oficiálních zdrojů

- Rust crate `tinyasr` 0.1.0, edice 2024, `crate-type = ["rlib", "staticlib"]`,
  funkce `std` (výchozí) a `c-api`, **nulové závislosti**.
  Nativní sestavení: `cargo build --release --features c-api` →
  `libtinyasr.a`, hlavičkové soubory `include/tinyasr.h`, `include/tinylid.h`.
- SIMD jádra: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Pouze CPU.
- Modely na Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 balíčků), `tinylid.bin.gz` (~4 MiB, 78 jazyků), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Checkpointy float32 v
  `checkpoints/float32/` nesmějí koncoví uživatelé nikdy stahovat.
- Perština: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (benchmark
  upstreamu, balíček 34.2 MiB). Angličtina: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Jde o čísla upstreamu, nikoli o naše měření.
- Existuje balíček `en-fa`, takže výchozí instalace perštiny+angličtiny může
  být jediné stažení o velikosti ~35 MiB místo dvou balíčků.
- Licence: GPL-3.0-or-later pro knihovnu i modely; upstream výslovně žádá
  distributory, aby zveřejnili zdrojový kód aplikace. Silero VAD je MIT;
  trénovací data YODAS v3 jsou CC BY 3.0 (vyžadováno uvedení autorství).

## Čím se tento projekt liší

1. TinyASR na prvním místě místo Whisperu: jeden balíček o ~35 MiB pokrývá
   fa+en, oproti stahování Whisperu o 148 MB–1.6 GB v referencích.
2. Žádný cloud, žádný účet, žádný API klíč, žádná telemetrie — vůbec, ne
   jako režim.
3. Perština/angličtina s plnou podporou: RTL UI, smíšené diktování fa/en,
   slovník fa.
4. Skutečné Android IME (InputMethodService) a vyhovující návrh pro iOS
   (rozšíření klávesnice nemají přístup k mikrofonu; nahrávání probíhá v
   obsahující aplikaci, text vkládá rozšíření prostřednictvím App Group).
5. GPL-3.0-or-later pro celý produkt, v souladu se závazky TinyASR, místo
   předstírání permisivní licence.

## Otevřené otázky k ověření sestavením (nepředpokládané)

- Přesný povrch Rust API `tinyasr` 0.1.0 (typ streamovací relace, formát
  zvuku: očekávaná vzorkovací frekvence/kanály, model vláken, rušení).
- Zda je crate publikován na crates.io, nebo musí být připnutou git
  závislostí; v obou případech připnout podle commitu.
- Načítání souborů modelu: streamované načtení `.tzf.gz` oproti
  dekomprimovanému `.tzf`.
- Chování na Linux ARM64, Windows ARM64, macOS Intel (záložní SIMD).
- Limity paměti rozšíření klávesnice iOS oproti ~46 MB RAM modelu: model
  pravděpodobně nemůže žít v rozšíření; musí žít v obsahující aplikaci.

## Název

Původní pracovní název „VoxType“ koliduje s nejméně třemi veřejnými
projekty hlasového psaní (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Projekt byl 2026-12-28 přejmenován na **AvaType**
(آواتایپ).

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._
