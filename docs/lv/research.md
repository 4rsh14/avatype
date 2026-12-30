# Pētījums: esošie projekti un TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Statuss: publisko README failu, licenču, krātuves struktūras un
darbplūsmu sarakstu pārbaude pirmkoda līmenī. Trešo pušu kods netika
izpildīts vai kopēts.

## Atsauces projekti

| Projekts | Tehnoloģiju kopums | Platformas | ASR | Licence | Ko tas pierāda / ierobežojumi |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobilais + darbvirsma + uzņēmumu + CLI | macOS/Windows/Linux, mobilais | Vietējais Whisper (pēc izvēles GPU) vai mākoņa nodrošinātāji, AI tīrīšana, glosārija sinhronizācija | AGPL-3.0 | Pilna produkta virsma pastāv, bet tvērums (uzņēmumu, sinhronizācija, mākonis) ir daudz smagāks nekā viegls bezsaistes rīks. |
| Handy | Tauri (Rust + React), Nix iepakošana | Windows/macOS/Linux darbvirsma | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Tuvākā darbvirsmas UX atsauce: turēšanas/pārslēgšanas īsinājumtaustiņš, ielīmēšana jebkurā laukā, CLI tālvadības karogi (`--toggle-transcription`, `--cancel`) — Wayland apiešanas raksts. Nav mobilās versijas, modeļi ir simtiem MB lieli. |
| OpenWhispr | Electron + React, Expo mobilais | macOS/Windows/Linux, mobilais | Vietējais Whisper/Parakeet/CoreML + mākoņa BYOK, sanāksmes, diarizācija, aģenti | MIT | Plašākais funkciju kopums un izlaidumu matrica (dmg/exe/AppImage/deb/rpm), bet Electron nospiedums un mākoņa/aģentu tvērums ir pretrunā ar viegluma mērķi. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux darbvirsma | Vietējais Whisper (148 MB–1.6 GB) vai mākoņa BYOK, LLM pārrakstīšana, profili katrai lietotnei | MIT | Labi raksti: modeļa ielāde pēc īsinājumtaustiņa/izlāde pēc dīkstāves, starpliktuves rezerves variants, kad Accessibility ir liegta, godīga tabula “kurp dodas mana balss”. Nav mobilās versijas. |
| TinyASR (dkaraush) | Rust bibliotēka bez atkarībām, C API, WASM | Mobilais/darbvirsma/pārlūks (apgalvots) | INT4 Zipformer/Zapformer, 38 pakotnes / 75 valodas, straumēšana + otrā kārta, interpunkcija, laika zīmogi, Silero VAD, tinylid LID, tinypar rindkopas | GPL-3.0-or-later (kods **un** modeļi) | Atšķirības faktors: ~30–38 MiB katrai pakotnei, ~40–46 MB RAM. Persiešu pakotne pastāv; pastāv arī kopīgā `en-fa` pakotne. |

## TinyASR fakti, pārbaudīti oficiālos avotos

- Rust crate `tinyasr` 0.1.0, izdevums 2024, `crate-type = ["rlib", "staticlib"]`,
  funkcijas `std` (noklusējuma) un `c-api`, **nulle atkarību**.
  Vietējais būvējums: `cargo build --release --features c-api` →
  `libtinyasr.a`, galvenes `include/tinyasr.h`, `include/tinylid.h`.
- SIMD kodoli: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Tikai centrālais procesors.
- Modeļi Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 pakotnes), `tinylid.bin.gz` (~4 MiB, 78 valodas), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Float32 kontrolpunktus zem
  `checkpoints/float32/` galalietotāji nekad nedrīkst lejupielādēt.
- Persiešu valoda: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1
  (augšupējais etalonuzdevums, pakotne 34.2 MiB). Angļu valoda: 7.8/3.4
  FLEURS, 13.5/6.6 CV17. Tie ir augšupējie skaitļi, nevis mūsu
  mērījumi.
- Pastāv `en-fa` pakotne, tāpēc noklusējuma persiešu+angļu instalācija
  var būt viena ~35 MiB lejupielāde divu pakotņu vietā.
- Licence: GPL-3.0-or-later bibliotēkai un modeļiem; augšupējais
  projekts skaidri lūdz izplatītājus publicēt lietotnes pirmkodu.
  Silero VAD ir MIT; apmācības dati YODAS v3 ir CC BY 3.0 (nepieciešama
  atribūcija).

## Ar ko šis projekts atšķiras

1. TinyASR vispirms, nevis Whisper: viena ~35 MiB pakotne aptver fa+en,
   salīdzinot ar 148 MB–1.6 GB Whisper lejupielādēm atsaucēs.
2. Bez mākoņa, bez konta, bez API atslēgas, bez telemetrijas — vispār,
   nevis kā režīms.
3. Persiešu/angļu valoda pirmajā šķirā: RTL saskarne, jaukta fa/en
   diktēšana, fa vārdnīca.
4. Īsts Android IME (InputMethodService) un prasībām atbilstošs iOS
   dizains (tastatūras paplašinājumiem nav piekļuves mikrofonam;
   ierakstīšana notiek ietverošajā lietotnē, tekstu ievieto
   paplašinājums caur App Group).
5. GPL-3.0-or-later visam produktam, atbilstoši TinyASR saistībām,
   nevis izliekoties par atļaujošu licenci.

## Atklāti jautājumi, kas jāvalidē būvējot (nevis jāpieņem)

- Precīzā Rust API virsma `tinyasr` 0.1.0 versijai (straumēšanas
  sesijas tips, audio formāts: gaidāmais iztveršanas ātrums/kanāli,
  pavedienu modelis, atcelšana).
- Vai crate ir publicēts crates.io vai tam jābūt piespraustai git
  atkarībai; jebkurā gadījumā piespraust pie komita.
- Modeļa faila ielāde: `.tzf.gz` straumēta ielāde pret atspiestu
  `.tzf`.
- Uzvedība Linux ARM64, Windows ARM64, macOS Intel vidē (SIMD rezerves
  varianti).
- iOS tastatūras paplašinājuma atmiņas ierobežojumi pret ~46 MB modeļa
  RAM: modelis, visticamāk, nevar dzīvot paplašinājumā; tam jādzīvo
  ietverošajā lietotnē.

## Nosaukums

Sākotnējais darba nosaukums “VoxType” saduras ar vismaz trim publiskiem
balss rakstīšanas projektiem (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Projekts tika pārdēvēts par **AvaType**
(آواتایپ) 2026-12-28.

_Šis ir sākotnējs mašīntulkojums, un tā uzlabojumi ir ļoti gaidīti._
