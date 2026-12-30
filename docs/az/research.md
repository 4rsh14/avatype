# Tədqiqat: mövcud layihələr və TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Vəziyyət: ictimai README-lərin, lisenziyaların, repozitoriya strukturunun
və iş axını siyahılarının mənbə səviyyəsində yoxlanılması. Heç bir üçüncü
tərəf kodu icra edilmədi və ya kopyalanmadı.

## İstinad layihələri

| Layihə | Stek | Platformalar | ASR | Lisenziya | Nəyi sübut edir / məhdudiyyətləri |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript monorepo, mobil + masaüstü + müəssisə + CLI | macOS/Windows/Linux, mobil | Yerli Whisper (istəyə görə GPU) və ya bulud provayderləri, AI təmizləmə, qlossari sinxronizasiyası | AGPL-3.0 | Tam məhsul səthi mövcuddur, lakin əhatə dairəsi (müəssisə, sinxronizasiya, bulud) yüngül oflayn alətdən qat-qat ağırdır. |
| Handy | Tauri (Rust + React), Nix qablaşdırması | Windows/macOS/Linux masaüstü | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Ən yaxın masaüstü UX istinadı: basıb-saxlama/keçid qısayolu, istənilən sahəyə yapışdırma, CLI uzaqdan idarəetmə bayraqları (`--toggle-transcription`, `--cancel`) — Wayland həlli nümunəsi. Mobil yoxdur, modellər yüzlərlə MB-dir. |
| OpenWhispr | Electron + React, Expo mobil | macOS/Windows/Linux, mobil | Yerli Whisper/Parakeet/CoreML + bulud BYOK, görüşlər, diarizasiya, agentlər | MIT | Ən geniş funksiya dəsti və buraxılış matrisi (dmg/exe/AppImage/deb/rpm), lakin Electron-un ölçüsü və bulud/agent əhatəsi yüngüllük məqsədinə ziddir. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux masaüstü | Yerli Whisper (148 MB–1.6 GB) və ya bulud BYOK, LLM yenidən yazma, tətbiqə görə profillər | MIT | Yaxşı nümunələr: modelin qısayolla yüklənməsi/boş qaldıqdan sonra boşaldılması, Accessibility rədd edildikdə mübadilə buferi ehtiyatı, dürüst "səsim hara gedir" cədvəli. Mobil yoxdur. |
| TinyASR (dkaraush) | Asılılığı olmayan Rust kitabxanası, C API, WASM | Mobil/masaüstü/brauzer (iddia olunur) | INT4 Zipformer/Zapformer, 38 paket / 75 dil, axın + ikinci keçid, durğu işarələri, vaxt nişanları, Silero VAD, tinylid LID, tinypar abzasları | GPL-3.0-or-later (kod **və** modellər) | Fərqləndirici cəhət: hər paket üçün ~30–38 MiB, ~40–46 MB RAM. Fars paketi mövcuddur; `en-fa` birləşdirilmiş paketi də mövcuddur. |

## Rəsmi mənbələrdən yoxlanılmış TinyASR faktları

- Rust crate-i `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`,
  `std` (standart) və `c-api` xüsusiyyətləri, **sıfır asılılıq**.
  Yerli yığım: `cargo build --release --features c-api` →
  `libtinyasr.a`, başlıqlar `include/tinyasr.h`, `include/tinylid.h`.
- SIMD nüvələri: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Yalnız CPU.
- Modellər Hugging Face-də `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 paket), `tinylid.bin.gz` (~4 MiB, 78 dil), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. `checkpoints/float32/` altındakı
  Float32 yoxlama nöqtələri son istifadəçilər tərəfindən heç vaxt
  yüklənməməlidir.
- Fars dili: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (yuxarı axın
  bençmarkı, paket 34.2 MiB). İngilis dili: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Bunlar yuxarı axın rəqəmləridir, bizim ölçmələrimiz deyil.
- `en-fa` paketi mövcuddur, buna görə standart fars+ingilis quraşdırması iki
  paket əvəzinə tək ~35 MiB yükləmə ola bilər.
- Lisenziya: kitabxana və modellər üçün GPL-3.0-or-later; yuxarı axın
  yayımçılardan tətbiqin mənbə kodunu buraxmağı açıq şəkildə xahiş edir.
  Silero VAD MIT-dir; təlim məlumatları YODAS v3 CC BY 3.0-dır (istinad tələb olunur).

## Bu layihə nəyi fərqli edir

1. Whisper əvəzinə TinyASR-first: bir ~35 MiB paket fa+en dillərini əhatə
   edir, istinadlardakı 148 MB–1.6 GB Whisper yükləmələri ilə müqayisədə.
2. Bulud yoxdur, hesab yoxdur, API açarı yoxdur, telemetriya yoxdur —
   ümumiyyətlə, rejim kimi deyil.
3. Fars/ingilis birinci dərəcəli: RTL interfeys, qarışıq fa/en diktəsi,
   fa lüğəti.
4. Real Android IME (InputMethodService) və qaydalara uyğun iOS dizaynı
   (klaviatura genişlənmələrinin mikrofona girişi yoxdur; yazma ehtiva
   edən tətbiqdə baş verir, mətn genişlənmə tərəfindən App Group
   vasitəsilə daxil edilir).
5. Bütün məhsul üçün GPL-3.0-or-later, icazəverici lisenziya kimi göstərmək
   əvəzinə TinyASR öhdəliklərinə uyğun olaraq.

## Yığaraq yoxlanılacaq açıq suallar (fərz edilmir)

- `tinyasr` 0.1.0-ın dəqiq Rust API səthi (axın sessiyası tipi, səs
  formatı: gözlənilən nümunə tezliyi/kanallar, axın modeli, ləğv etmə).
- Crate-in crates.io-da yayımlanıb-yayımlanmadığı və ya sabitləşdirilmiş
  git asılılığı olmalı olduğu; hər iki halda commit-ə sabitləşdirin.
- Model faylının yüklənməsi: `.tzf.gz` axınla yükləmə və sıxılması
  açılmış `.tzf` müqayisəsi.
- Linux ARM64, Windows ARM64, macOS Intel-də davranış (SIMD ehtiyatları).
- iOS klaviatura genişlənməsinin yaddaş məhdudiyyətləri və ~46 MB model
  RAM-ı müqayisəsi: model çox güman ki, genişlənmədə yaşaya bilməz;
  ehtiva edən tətbiqdə yaşamalıdır.

## Ad

İlkin iş adı "VoxType" ən azı üç ictimai səsli yazı layihəsi ilə toqquşur
(zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype).
Layihə 2026-12-28 tarixində **AvaType** (آواتایپ) olaraq yenidən adlandırıldı.

_Bu ilkin/maşın tərcüməsidir; təkmilləşdirmələr xoş qarşılanır._
