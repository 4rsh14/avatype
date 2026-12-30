# Kutatás: meglévő projektek és a TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Állapot: nyilvános README-k, licencek, tárolószerkezet és workflow-listák
forrás szintű átvizsgálása. Semmilyen harmadik féltől származó kódot nem
futtattunk vagy másoltunk.

## Referenciaprojektek

| Projekt | Stack | Platformok | ASR | Licenc | Mit bizonyít / korlátok |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobil + asztali + vállalati + CLI | macOS/Windows/Linux, mobil | Helyi Whisper (opcionális GPU) vagy felhőszolgáltatók, MI-tisztítás, szószedet-szinkron | AGPL-3.0 | Létezik teljes termékfelület, de a terjedelem (vállalati, szinkron, felhő) jóval nehezebb egy könnyű offline eszköznél. |
| Handy | Tauri (Rust + React), Nix-csomagolás | Windows/macOS/Linux asztali | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | A legközelebbi asztali UX-referencia: nyomva tartós/átkapcsolós gyorsbillentyű, beillesztés bármely mezőbe, CLI távirányító kapcsolók (`--toggle-transcription`, `--cancel`) — a Wayland-megkerülő minta. Nincs mobil, a modellek több száz MB-osak. |
| OpenWhispr | Electron + React, Expo mobil | macOS/Windows/Linux, mobil | Helyi Whisper/Parakeet/CoreML + felhős BYOK, megbeszélések, diarizáció, ágensek | MIT | A legszélesebb funkciókészlet és kiadási mátrix (dmg/exe/AppImage/deb/rpm), de az Electron lábnyoma és a felhő/ágens terjedelem ellentmond a könnyű célkitűzésnek. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux asztali | Helyi Whisper (148 MB–1.6 GB) vagy felhős BYOK, LLM-átírás, alkalmazásonkénti profilok | MIT | Jó minták: modell betöltése gyorsbillentyűre / kiürítése tétlenség után, vágólapos tartalék, ha az Accessibility megtagadott, őszinte „hová megy a hangom” táblázat. Nincs mobil. |
| TinyASR (dkaraush) | Függőségmentes Rust-könyvtár, C API, WASM | Mobil/asztali/böngésző (állított) | INT4 Zipformer/Zapformer, 38 csomag / 75 nyelv, streaming + második átfutás, írásjelek, időbélyegek, Silero VAD, tinylid LID, tinypar bekezdések | GPL-3.0-or-later (kód **és** modellek) | A megkülönböztető tényező: ~30–38 MiB csomagonként, ~40–46 MB RAM. Van perzsa csomag; létezik `en-fa` közös csomag is. |

## Hivatalos forrásokból ellenőrzött TinyASR-tények

- Rust crate `tinyasr` 0.1.0, 2024-es kiadás, `crate-type = ["rlib", "staticlib"]`,
  `std` (alapértelmezett) és `c-api` funkciók, **nulla függőség**.
  Natív fordítás: `cargo build --release --features c-api` →
  `libtinyasr.a`, fejlécek: `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kernelék: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Csak CPU.
- Modellek a Hugging Face-en, `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 csomag), `tinylid.bin.gz` (~4 MiB, 78 nyelv), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. A `checkpoints/float32/` alatti Float32
  ellenőrzőpontokat a végfelhasználóknak soha nem szabad letölteniük.
- Perzsa: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (upstream
  benchmark, a csomag 34.2 MiB). Angol: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Ezek upstream számok, nem a mi méréseink.
- Létezik `en-fa` csomag, így az alapértelmezett perzsa+angol telepítés
  egyetlen ~35 MiB-os letöltés lehet két csomag helyett.
- Licenc: GPL-3.0-or-later a könyvtárra és a modellekre; az upstream
  kifejezetten arra kéri a terjesztőket, hogy tegyék közzé az alkalmazás
  forráskódját. A Silero VAD MIT licencű; a YODAS v3 tanítóadatok
  CC BY 3.0 licencűek (attribúció szükséges).

## Mit csinál ez a projekt másképp

1. TinyASR-először a Whisper helyett: egyetlen ~35 MiB-os csomag fedi le a
   fa+en nyelveket, szemben a referenciák 148 MB–1.6 GB-os Whisper-letöltéseivel.
2. Nincs felhő, nincs fiók, nincs API-kulcs, nincs telemetria — egyáltalán,
   nem üzemmódként.
3. Perzsa/angol elsőrangúan: RTL-felület, vegyes fa/en diktálás, fa szótár.
4. Valódi Android IME (InputMethodService) és szabályos iOS-kialakítás
   (a billentyűzetbővítményeknek nincs mikrofonhozzáférésük; a felvétel a
   befoglaló alkalmazásban történik, a szöveget a bővítmény illeszti be
   App Groupon keresztül).
5. GPL-3.0-or-later az egész termékre, a TinyASR-kötelezettségeknek
   megfelelően, ahelyett hogy megengedő licencet tettetnénk.

## Építéssel validálandó nyitott kérdések (nem feltételezések)

- A `tinyasr` 0.1.0 pontos Rust API-felülete (streaming munkamenet típusa,
  hangformátum: várt mintavételi frekvencia/csatornák, szálkezelési modell,
  megszakítás).
- Hogy a crate közzé van-e téve a crates.io-n, vagy rögzített git-függőségnek
  kell lennie; mindkét esetben commitra rögzítjük.
- Modellfájl betöltése: `.tzf.gz` streamelt betöltés vs. kicsomagolt `.tzf`.
- Viselkedés Linux ARM64-en, Windows ARM64-en, macOS Intel-en (SIMD-tartalékok).
- Az iOS-billentyűzetbővítmény memóriakorlátai vs. ~46 MB modell-RAM: a modell
  valószínűleg nem élhet a bővítményben; a befoglaló alkalmazásban kell élnie.

## Név

Az eredeti munkacím, a „VoxType” legalább három nyilvános hangalapú
gépelő projekttel ütközik (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). A projektet 2026-12-28-án **AvaType**-ra
(آواتایپ) nevezték át.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._
