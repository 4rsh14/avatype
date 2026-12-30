# Barlag: bar bolan taslamalar we TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Ýagdaý: köpçülik README-leri, ygtyýarnamalar, repozitoriýa gurluşy we iş akymy sanawlarynyň çeşme derejesinde barlagy. Üçünji tarap kody işledilmedi ýa-da göçürilmedi.

## Salgylanma taslamalar

| Taslama | Stek | Platformalar | ASR | Ygtyýarnama | Näme subut edýär / çäklendirmeler |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobil + iş stoly + kärhana + CLI | macOS/Windows/Linux, mobil | Ýerli Whisper (islege görä GPU) ýa-da bulut üpjünçileri, AI arassalama, sözlük sinhronlaşdyrma | AGPL-3.0 | Doly önüm ýüzi bar, ýöne gerim (kärhana, sinhronlaşdyrma, bulut) ýeňil oflaýn guraldan has agyr. |
| Handy | Tauri (Rust + React), Nix paketleme | Windows/macOS/Linux iş stoly | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Iň ýakyn iş stoly UX salgylanmasy: basyp sakla/çalşyr gysga ýol, islendik meýdana ýelme, CLI uzak dolandyryş baýdaklary (`--toggle-transcription`, `--cancel`) — Wayland aýlanyp geçme nusgasy. Mobil ýok, modeller ýüzlerçe MB. |
| OpenWhispr | Electron + React, Expo mobil | macOS/Windows/Linux, mobil | Ýerli Whisper/Parakeet/CoreML + bulut BYOK, ýygnaklar, diarizasiýa, agentler | MIT | Iň giň aýratynlyk toplumy we çykaryş matrisasy (dmg/exe/AppImage/deb/rpm), ýöne Electron yzy we bulut/agent gerimi ýeňil maksada garşy. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux iş stoly | Ýerli Whisper (148 MB–1.6 GB) ýa-da bulut BYOK, LLM gaýtadan ýazma, programma boýunça profiller | MIT | Gowy nusgalar: gysga ýolda model ýükleme/boş wagtdan soň boşatma, elýeterlilik ret edilende alyş-çalyş buferi ätiýaçlygy, dogruçyl "sesim nirä gidýär" tablisasy. Mobil ýok. |
| TinyASR (dkaraush) | Garaşsyz Rust kitaphanasy, C API, WASM | Mobil/iş stoly/brauzer (talap edilýär) | INT4 Zipformer/Zapformer, 38 paket / 75 dil, akym + ikinji geçiş, dyngy, wagt bellikleri, Silero VAD, tinylid LID, tinypar abzaslar | GPL-3.0-or-later (kod **we** modeller) | Tapawutlandyryjy: paket başyna ~30–38 MiB, ~40–46 MB RAM. Pars paketi bar; `en-fa` bitewi paketi hem bar. |

## Resmi çeşmelerden barlanan TinyASR hakykatlary

- Rust kreýti `tinyasr` 0.1.0, neşir 2024, `crate-type = ["rlib", "staticlib"]`, aýratynlyklar `std` (deslapky) we `c-api`, **garaşsyz**. Ýerli gurluş: `cargo build --release --features c-api` → `libtinyasr.a`, sözbaşylar `include/tinyasr.h`, `include/tinylid.h`.
- SIMD ýadrolary: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Diňe CPU.
- Hugging Face `TelegramMessenger/TinyASR`-da modeller: `models/*.tzf.gz` (38 paket), `tinylid.bin.gz` (~4 MiB, 78 dil), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` astyndaky Float32 barlag nokatlaryny soňky ulanyjylar hiç haçan ýüklemeli däl.
- Pars: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (ýokary akym bençmarky, paket 34.2 MiB). Iňlis: 7.8/3.4 FLEURS, 13.5/6.6 CV17. Bular ýokary akym sanlary, biziň ölçeglerimiz däl.
- `en-fa` paketi bar, şonuň üçin deslapky pars+iňlis gurnamasy iki paket däl-de bir ~35 MiB ýükleme bolup biler.
- Ygtyýarnama: kitaphanа we modeller üçin GPL-3.0-or-later; ýokary akym ýaýradyjylardan programma çeşmesini çykarmagy aç-açan soraýar. Silero VAD MIT; türgenlik maglumatlary YODAS v3 CC BY 3.0 (salgylanma gerek).

## Bu taslama näme tapawutly edýär

1. Whisper-iň ýerine TinyASR-birinji: bir ~35 MiB paket fa+en-i ýapýar, salgylanmalardaky 148 MB–1.6 GB Whisper ýüklemelerine garşy.
2. Bulut ýok, hasap ýok, API açary ýok, telemetriýa ýok — asla, režim hökmünde däl.
3. Pars/iňlis birinji derejeli: RTL UI, garyşyk fa/en diktirme, fa sözlügi.
4. Hakyky Android IME (InputMethodService) we laýyk iOS dizaýny (klawiatura giňeltmelerinde mikrofon girişi ýok; ýazgy saklaýjy programda, tekst App Group arkaly giňeltme bilen goýulýar).
5. Bütin önüm üçin GPL-3.0-or-later, rugsat beriji ygtyýarnama ýasamaýdan TinyASR borçlaryna laýyk.

## Gurmak arkaly barlanmaly açyk soraglar (çak edilmeýär)

- `tinyasr` 0.1.0-yň takyk Rust API ýüzi (akym sessiýa görnüşi, ses formaty: garaşylýan nusga ýygylygy/kanallar, sapak modeli, ýatyrmak).
- Kreýtiň crates.io-da çap edilendigi ýa-da berkidilen git garaşlylygy bolmalydygy; her iki ýagdaýda commit bilen berkidiň.
- Model faýl ýükleme: `.tzf.gz` akymlaýyn ýükleme garşy gysylmadyk `.tzf`.
- Linux ARM64, Windows ARM64, macOS Intel-de özüni alyp baryş (SIMD ätiýaçlyklary).
- iOS klawiatura giňeltmesi ýat çäklendirmeleri garşy ~46 MB model RAM: model ähtimal giňeltmede ýaşap bilmez; saklaýjy programda ýaşamaly.

## At

Asyl iş ady "VoxType" azyndan üç köpçülik ses ýazuwy taslamasy bilen çaknyşýar (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Taslama 2026-12-28-de **AvaType** (آواتایپ) diýip üýtgedildi.

_Bu ilkin/maşyn terjimesidir; gowulandyrmalar hoş garşylanýar._
