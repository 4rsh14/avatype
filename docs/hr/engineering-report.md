# Inženjersko izvješće — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Pošteno stanje AvaTypea 0.2.0 (još nije objavljeno). Oznake dokaza:
kompilirano / jedinično / integracijsko / emulator / fizički uređaj.

## Implementirano

- **Istraživanje** Voquilla, Handyja, OpenWhispra,
  JDrechsler/speech-to-text i TinyASR-a s licencama
  ([research.md](research.md)). Naziv promijenjen iz VoxType
  (sudarao se s ≥3 projekta) u AvaType.
- **Jezgra u Rustu** (`avatype-core`): pričvršćeni manifest modela,
  atomska preuzimanja modela s mogućnošću nastavka i provjerom
  SHA-256 (+ ručna izvanmrežna instalacija, rukovanje
  proxy/NO_PROXY), pomoćnici zvučnog cjevovoda, normalizacija teksta
  fa/en, prilagođeni rječnik s pristranosti prepoznavanja, lokalne
  postavke/povijest, svojstvo `AsrEngine` + implementacija TinyASR-a
  sa sesijama u strujanju i otkrivanjem jezika.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binarna datoteka od 4,1 MB.
- **Stolna računala** (Tauri 2 + React/TS, fa RTL + en): snimanje
  mikrofona (cpal), diktiranje u strujanju s djelomičnim rezultatima
  uživo, automatsko prepoznavanje jezika, umetanje s pričuvnim
  kopiranjem u međuspremnik, sistemska traka, globalni prečac
  Alt+Space, daljinsko upravljanje jedne instance
  `--toggle`/`--cancel` za Wayland, povijest.
- **Android** (Kotlin): aplikacija s preuzimanjem modela i
  diktiranjem, prava IME glasovna tipkovnica koja upisuje tekst u bilo
  koje polje, preko JNI FFI-ja.
- **iOS** (SwiftUI + UIKit proširenje): aplikacija koja sadrži
  proširenje snima i transkribira; proširenje tipkovnice umeće putem
  App Group (proširenja nemaju pristup mikrofonu — dokumentirano, ne
  zaobilaženo).
- **FFI** (`avatype-ffi`): C ABI + JNI povezivanja nad jezgrom.
- **CI/CD:** CI (fmt/clippy/testovi na Linuxu/Windowsu/macOS-u,
  gradnja sučelja, validacija manifesta), paketi za stolna računala
  (AppImage/DEB/RPM, MSI/NSIS, DMG), mobilno (APK/AAB putem
  cargo-ndk, iOS simulator), označena izdanja sa SHA256SUMS,
  tijekovi rada za kvalitetu koda i sigurnost, dependabot,
  predlošci za issue/PR.
- **Dokumentacija:** dvojezični README, istraživanje, arhitektura,
  validacija, platforme, privatnost, rješavanje problema;
  CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Doista testirano

| Test | Dokaz |
|---|---|
| Transkripcija TinyASR fa/en, LID, strujanje, vremenske oznake | integracijsko, Linux x86_64, sintetički Piper govor, savršeno po riječima |
| Kontrolni zbrojevi manifesta modela naspram stvarnih preuzimanja | integracijsko |
| Nastavak preuzimanja (Range), ponovni pokušaj nakon kratkog čitanja, odbijanje kontrolnog zbroja, atomska instalacija | jedinično (lokalni HTTP poslužitelj) |
| Zvuk mono/ponovno uzorkovanje/kružni međuspremnik/tišina, tekstualni rječnik/razmaci/RTL, povratno putovanje pohrane | jedinično (8 testova jezgre) |
| Skup testova TinyASR-a uzvodno | jedinično (32 testa) |
| CLI od početka do kraja: instaliraj → doctor → transkribiraj fa/en auto | integracijsko, Linux |
| Gradnja sučelja za stolna računala (tsc + vite) | kompilirano |
| Rust ljuska za stolna računala `cargo check` + binarna datoteka izdanja (21 MB) | kompilirano, Linux |
| FFI crate sa značajkom JNI | kompilirano, Linux |
| Valjanost YAML-a tijekova rada | parsirano |

## Izmjerene performanse (ovo računalo: Linux x86_64 VM, 4 vCPU)

- fa 8,19 s: prolaz datoteke 318 ms (RTF 0,039); CLI od početka do
  kraja 0,78–1,17 s zidnog vremena uključujući pokretanje procesa +
  učitavanje modela; najveći RSS 96 MB.
- en 6,80 s: prolaz datoteke 383 ms (RTF 0,056); CLI 0,63–0,67 s;
  RSS ~91 MB.
- RTF strujanja u naletu 0,30–0,39 s 20–23 djelomična rezultata po
  isječku.
- LID ~105–114 ms, p ≈ 0,95 za oba jezika.
- Preuzimanje paketa modela 36,6 MB; instalirano 41 MB; učitavanje
  0,3–0,9 s.
- Ponovite s `benchmarks/run.sh`.

Upozorenje: sintetički čist TTS govor. Točnost sa stvarnim mikrofonom,
bučna okruženja, duge snimke i toplinsko ponašanje telefona nisu
izmjereni.

## Još nije provjereno / nepotpuno

- **Slanje na GitHub:** repozitorij `4rsh14/avatype` postoji, ali
  Museov priključak za GitHub trenutačno ima pristup samo za čitanje
  (403 pri pisanju); još ništa nije poslano, pa CI nikada nije radio.
  Prvo slanje bit će prava vrata kompilacije za
  Windows/macOS/Android/iOS.
- **Android:** nije kompiliran lokalno (bez SDK/NDK u razvojnom
  okruženju); Kotlin + Gradle + JNI napisani su prema dokumentiranim
  API-jima. Testiranje na emulatoru i fizičkom uređaju (Galaxy A52s)
  tek slijedi.
- **iOS:** nije kompiliran lokalno (bez Xcodea); nepotpisana gradnja
  za simulator je u CI-ju. Potpisani IPA zahtijeva tajne za
  potpisivanje.
- **Stvarna upotreba na stolnim računalima:** snimanje mikrofona,
  globalni prečac i umetanje teksta trebaju fizičko testiranje na
  Arch/Waylandu, Windowsu i macOS-u. Prozor preklapanja i postavke po
  aplikaciji još nisu izgrađeni; sučelje postavki je minimalno (jezik
  + povijest).
- **Preuzimanje modela preko stvarnog HTTPS-a** nije izvedeno iz
  razvojnog sandboxa (izlazni posrednik odbija HTTP klijent); ista
  putanja koda pokrivena je testovima nastavka na lokalnom
  poslužitelju i instalacijama iz pripremljenih datoteka.
- **Pričvršćivanje revizije HF-a:** manifest pričvršćuje kontrolne
  zbrojeve i reviziju `main`; pričvrstite na SHA commita prije prvog
  izdanja.
- Brendiranje je generirana privremena ikona; još nema snimaka
  zaslona.
- Bez objavljivanja u trgovinama (Play/App Store) — po dizajnu,
  zahtijeva izričito odobrenje i vjerodajnice.

## Obveze licenciranja

- Cijeli proizvod GPL-3.0-or-later (kôd + modeli TinyASR-a to
  zahtijevaju).
- Uključeni izvorni kôd TinyASR-a neizmijenjen je osim polja
  pakiranja; `crates/tinyasr/VENDORED.md` bilježi pričvršćeni commit.
  TinyASR 0.1.0 na crates.io je API v9, stoga uključivanje API-ja v10.
- NOTICE sadrži navođenje izvora za Silero VAD (MIT) i YODAS v3
  (CC BY 3.0). Licence ovisnosti provjeravaju se u sigurnosnom tijeku
  rada; izlaz `cargo license` treba pregledati za svako izdanje.

_Ovo je početni/strojni prijevod; poboljšanja su dobrodošla._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
