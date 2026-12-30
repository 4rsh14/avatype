# Rannsókn: fyrirliggjandi verkefni og TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Staða: skoðun á opinberum README-skrám, leyfum, uppbyggingu geymslna (repositories) og listum yfir vinnuflæði á frumkóðastigi. Enginn kóði þriðja aðila var keyrður eða afritaður.

## Viðmiðunarverkefni

| Verkefni | Tæknistafla | Kerfi | ASR | Leyfi | Hvað það sýnir / takmarkanir |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript einheild (monorepo), farsímar + skjáborð + fyrirtæki + CLI | macOS/Windows/Linux, farsímar | Staðbundið Whisper (valkvætt GPU) eða skýþjónustur, hreinsun með gervigreind, samstilling orðalista | AGPL-3.0 | Fullt vöruyfirborð er til, en umfangið (fyrirtæki, samstilling, ský) er mun þyngra en létt verkfæri án nets. |
| Handy | Tauri (Rust + React), Nix-pökkun | Windows/macOS/Linux skjáborð | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Næsta viðmið fyrir notendaupplifun á skjáborði: halda/slökkva-kveikja flýtilykill, líma inn í hvaða reit sem er, CLI-fjarstýriflagg (`--toggle-transcription`, `--cancel`) — mynstrið fyrir Wayland-úrræðið. Engir farsímar, líkön eru hundruð MB. |
| OpenWhispr | Electron + React, Expo farsímar | macOS/Windows/Linux, farsímar | Staðbundið Whisper/Parakeet/CoreML + ský með eigin lykli (BYOK), fundir, talaskipting (diarization), umboðsmenn (agents) | MIT | Breiðasta eiginleikasettið og útgáfufylkið (dmg/exe/AppImage/deb/rpm), en fótspor Electron og umfang skýs/umboðsmanna stangast á við markmiðið um léttleika. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux skjáborð | Staðbundið Whisper (148 MB–1.6 GB) eða ský með eigin lykli (BYOK), endurritun með LLM, snið fyrir hvert forrit | MIT | Góð mynstur: hlaða líkani við flýtilykil/afhlaða eftir óvirkni, klippiborð sem varaúrræði þegar aðgengi (Accessibility) er hafnað, heiðarleg tafla um „hvert fer röddin mín“. Engir farsímar. |
| TinyASR (dkaraush) | Rust-safn án ósjálfstæðra pakka (zero-dependency), C API, WASM | Farsímar/skjáborð/vafri (fullyrt) | INT4 Zipformer/Zapformer, 38 pakkar / 75 tungumál, streymi + önnur umferð, greinarmerki, tímasetningar, Silero VAD, tinylid LID, tinypar-málsgreinar | GPL-3.0-or-later (kóði **og** líkön) | Aðgreiningaratriðið: ~30–38 MiB á pakka, ~40–46 MB RAM. Persneskur pakki er til; sameinaður `en-fa` pakki er líka til. |

## Staðreyndir um TinyASR staðfestar úr opinberum heimildum

- Rust-pakkinn (crate) `tinyasr` 0.1.0, útgáfa (edition) 2024, `crate-type = ["rlib", "staticlib"]`, eiginleikarnir `std` (sjálfgefinn) og `c-api`, **engin ósjálfstæð tengsl (zero dependencies)**. Innbyggð (native) bygging: `cargo build --release --features c-api` → `libtinyasr.a`, hausskrár `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-kjarnar: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Aðeins örgjörvi (CPU).
- Líkön á Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 pakkar), `tinylid.bin.gz` (~4 MiB, 78 tungumál), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32-gátpunktar undir `checkpoints/float32/` mega aldrei vera sóttir af endanotendum.
- Persneska: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (viðmið upprunaaðila, pakki 34.2 MiB). Enska: 7.8/3.4 FLEURS, 13.5/6.6 CV17. Þetta eru tölur upprunaaðila, ekki okkar mælingar.
- `en-fa` pakki er til, svo sjálfgefin uppsetning persnesku+ensku getur verið eitt ~35 MiB niðurhal í stað tveggja pakka.
- Leyfi: GPL-3.0-or-later fyrir safn og líkön; upprunaaðili biður dreifingaraðila sérstaklega um að gefa út frumkóða forritsins. Silero VAD er MIT; þjálfunargögnin YODAS v3 eru CC BY 3.0 (heimildatilvísun krafist).

## Hvað þetta verkefni gerir öðruvísi

1. TinyASR fyrst í stað Whisper: einn ~35 MiB pakki nær yfir fa+en, á móti 148 MB–1.6 GB Whisper-niðurhölum í viðmiðunum.
2. Ekkert ský, enginn reikningur, enginn API-lykill, engin fjarvöktun — alls ekki, ekki sem stilling.
3. Persneska/enska í forgangi: RTL-viðmót, blönduð fa/en-uppskrift, fa-orðabók.
4. Raunverulegt Android IME (InputMethodService) og samhæf iOS-hönnun (lyklaborðsviðbætur hafa engan aðgang að hljóðnema; upptaka fer fram í aðalforritinu, texti er settur inn af viðbótinni í gegnum App Group).
5. GPL-3.0-or-later fyrir alla vöruna, í samræmi við skyldur TinyASR í stað þess að þykjast hafa frjálslyndara leyfi.

## Opnar spurningar sem á að staðfesta með byggingu (ekki gefnar)

- Nákvæmt Rust API-yfirborð `tinyasr` 0.1.0 (tegund streymislotu, hljóðsnið: væntanleg sýnatökutíðni/rásir, þráðalíkan, afturköllun).
- Hvort pakkinn er gefinn út á crates.io eða verður að vera fastur git-ósjálfstæður pakki; festu við ákveðna endurskoðun (commit) hvort sem er.
- Hleðsla líkanskráa: streymishleðsla `.tzf.gz` á móti afþjöppuðu `.tzf`.
- Hegðun á Linux ARM64, Windows ARM64, macOS Intel (SIMD-varaúrræði).
- Minnismörk iOS-lyklaborðsviðbótar á móti ~46 MB RAM líkansins: líkanið getur líklega ekki búið í viðbótinni; það verður að búa í aðalforritinu.

## Nafn

Upphaflega vinnuheitið „VoxType“ rekst á að minnsta kosti þrjú opinber talinnsláttarverkefni (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Verkefninu var endurnefnt **AvaType** (آواتایپ) þann 2026-12-28.

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._
