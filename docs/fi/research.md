# Tutkimus: olemassa olevat projektit ja TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Tila: julkisten README-tiedostojen, lisenssien, repositoriorakenteen ja työnkulkulistojen lähdekooditason tarkastus. Kolmannen osapuolen koodia ei ajettu eikä kopioitu.

## Vertailuprojektit

| Projekti | Pino | Alustat | ASR | Lisenssi | Mitä se osoittaa / rajat |
|---|---|---|---|---|---|
| Voquill | Tauri + TypeScript -monorepo, mobiili + työpöytä + yritys + CLI | macOS/Windows/Linux, mobiili | Paikallinen Whisper (valinnainen GPU) tai pilvipalveluntarjoajat, tekoälysiivous, sanastosynkronointi | AGPL-3.0 | Täysi tuotealue on olemassa, mutta laajuus (yritys, synkronointi, pilvi) on paljon raskaampi kuin kevyessä offline-työkalussa. |
| Handy | Tauri (Rust + React), Nix-paketointi | Windows/macOS/Linux-työpöytä | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Lähin työpöydän käyttökokemuksen vertailukohta: pidä pohjassa / vaihda pikanäppäimellä, liitä mihin tahansa kenttään, CLI-etäohjausliput (`--toggle-transcription`, `--cancel`) — Wayland-kiertotavan malli. Ei mobiilia, mallit ovat satoja megatavuja. |
| OpenWhispr | Electron + React, Expo-mobiili | macOS/Windows/Linux, mobiili | Paikallinen Whisper/Parakeet/CoreML + pilvi-BYOK, kokoukset, diarisaatio, agentit | MIT | Laajin ominaisuusjoukko ja julkaisumatriisi (dmg/exe/AppImage/deb/rpm), mutta Electronin jalanjälki ja pilvi-/agenttilaajuus ovat ristiriidassa keveystavoitteen kanssa. |
| JDrechsler/speech-to-text | Tauri (Svelte) | macOS/Windows/Linux-työpöytä | Paikallinen Whisper (148 MB–1,6 GB) tai pilvi-BYOK, LLM-uudelleenkirjoitus, sovelluskohtaiset profiilit | MIT | Hyviä malleja: mallin lataus pikanäppäimellä / purku joutenolon jälkeen, leikepöytävara, kun esteettömyysoikeus evätään, rehellinen "minne ääneni menee" -taulukko. Ei mobiilia. |
| TinyASR (dkaraush) | Nollariippuvuuksinen Rust-kirjasto, C API, WASM | Mobiili/työpöytä/selain (väitetty) | INT4 Zipformer/Zapformer, 38 pakettia / 75 kieltä, suoratoisto + toinen vaihe, välimerkit, aikaleimat, Silero VAD, tinylid LID, tinypar-kappaleet | GPL-3.0-or-later (koodi **ja** mallit) | Erottava tekijä: ~30–38 MiB pakettia kohden, ~40–46 MB RAM-muistia. Persian paketti on olemassa; myös `en-fa`-yhdistelmäpaketti on olemassa. |

## Virallisista lähteistä varmennetut TinyASR-faktat

- Rust-crate `tinyasr` 0.1.0, edition 2024, `crate-type = ["rlib", "staticlib"]`, ominaisuudet `std` (oletus) ja `c-api`, **nolla riippuvuutta**. Natiivirakennus: `cargo build --release --features c-api` → `libtinyasr.a`, otsakkeet `include/tinyasr.h`, `include/tinylid.h`.
- SIMD-ytimet: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX, WASM SIMD128. Vain suoritin.
- Mallit Hugging Facessa `TelegramMessenger/TinyASR`: `models/*.tzf.gz` (38 pakettia), `tinylid.bin.gz` (~4 MiB, 78 kieltä), `tinypar.tpar.gz` (~700 KB), `silero_vad.onnx.gz`. Float32-tarkistuspisteitä kohdassa `checkpoints/float32/` loppukäyttäjien ei saa koskaan ladata.
- Persia: FLEURS WER/CER 5,5/1,9, Common Voice 17 11,7/3,1 (ylävirran vertailuarvo, paketti 34,2 MiB). Englanti: 7,8/3,4 FLEURS, 13,5/6,6 CV17. Nämä ovat ylävirran lukuja, eivät meidän mittauksiamme.
- `en-fa`-paketti on olemassa, joten oletusarvoinen persia+englanti-asennus voi olla yksi ~35 MiB:n lataus kahden paketin sijaan.
- Lisenssi: GPL-3.0-or-later kirjastolle ja malleille; ylävirta pyytää nimenomaisesti jakelijoita julkaisemaan sovelluksen lähdekoodin. Silero VAD on MIT; koulutusdata YODAS v3 on CC BY 3.0 (tekijämaininta vaaditaan).

## Mitä tämä projekti tekee toisin

1. TinyASR ensin Whisperin sijaan: yksi ~35 MiB:n paketti kattaa fa+en, verrattuna vertailukohtien 148 MB–1,6 GB:n Whisper-latauksiin.
2. Ei pilveä, ei tiliä, ei API-avainta, ei telemetriaa — ollenkaan, ei tilana.
3. Persia/englanti ensiluokkaisina: RTL-käyttöliittymä, sekakielinen fa/en-sanelu, fa-sanakirja.
4. Oikea Android IME (InputMethodService) ja sääntöjenmukainen iOS-suunnittelu (näppäimistölaajennuksilla ei ole mikrofonioikeutta; nauhoitus tapahtuu sisältävässä sovelluksessa, tekstin lisää laajennus App Groupin kautta).
5. GPL-3.0-or-later koko tuotteelle, TinyASR-velvoitteita vastaavasti sen sijaan, että teeskenneltäisiin sallivaa lisenssiä.

## Avoimet kysymykset, jotka validoidaan rakentamalla (ei oleteta)

- `tinyasr` 0.1.0:n tarkka Rust API -pinta (suoratoistoistunnon tyyppi, äänimuoto: odotettu näytteenottotaajuus/kanavat, säiemalli, peruutus).
- Onko crate julkaistu crates.io:ssa vai pitääkö sen olla kiinnitetty git-riippuvuus; kiinnitä commitilla kummassakin tapauksessa.
- Mallitiedoston lataus: `.tzf.gz`:n suoratoistolataus vs. purettu `.tzf`.
- Käyttäytyminen Linux ARM64:llä, Windows ARM64:llä, macOS Intelillä (SIMD-varamenetelmät).
- iOS-näppäimistölaajennuksen muistirajat vs. ~46 MB:n mallin RAM: malli ei todennäköisesti voi elää laajennuksessa; sen on elettävä sisältävässä sovelluksessa.

## Nimi

Alkuperäinen työnimi "VoxType" törmää vähintään kolmeen julkiseen äänikirjoitusprojektiin (zkwi/VoxType, melody0709/VoxType, prskid1000/voxtype). Projekti nimettiin uudelleen **AvaTypeksi** (آواتایپ) 2026-12-28.

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._
