# Inženjerski izvještaj — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Pošteno stanje AvaTypea 0.2.0 (neobjavljeno). Oznake dokaza:
kompilirano / jedinično / integraciono / emulator / fizičko.

## Implementirano

- **Istraživanje** projekata Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  i TinyASR s licencama (`docs/en/research.md`). Naziv promijenjen iz
  VoxType (sudar s ≥3 projekta) u AvaType.
- **Rust jezgro** (`avatype-core`): fiksirani manifest modela, preuzimanja modela koja se mogu nastaviti,
  provjerena SHA-256 kontrolnim zbrojem i atomska (+ ručna offline instalacija,
  rukovanje proxy/NO_PROXY), pomoćnici cjevovoda zvuka, fa/en normalizacija
  teksta, prilagođeni rječnik s pristranosti prepoznavanja, lokalne
  postavke/historija, trait `AsrEngine` + implementacija TinyASR sa
  streaming sesijama i detekcijom jezika.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binarna datoteka od 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): hvatanje mikrofona (cpal),
  streaming diktiranje s djelomičnim rezultatima uživo, automatska identifikacija jezika, umetanje
  s rezervnim rješenjem putem međuspremnika, sistemska traka, globalna prečica Alt+Space,
  daljinsko upravljanje jednom instancom `--toggle`/`--cancel` za Wayland, historija.
- **Android** (Kotlin): aplikacija s preuzimanjem modela i diktiranjem, prava
  IME glasovna tastatura koja upisuje tekst u bilo koje polje, putem JNI FFI-ja.
- **iOS** (SwiftUI + UIKit proširenje): matična aplikacija snima i
  transkribira; proširenje tastature umeće putem App Group (proširenja
  nemaju pristup mikrofonu — dokumentirano, ne zaobilaženo).
- **FFI** (`avatype-ffi`): C ABI + JNI povezivanja nad jezgrom.
- **CI/CD:** CI (fmt/clippy/testovi na Linuxu/Windowsu/macOS-u, izgradnja
  frontenda, validacija manifesta), desktop paketi (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobilno (APK/AAB putem cargo-ndk, iOS simulator),
  označena izdanja sa SHA256SUMS, workflowi kvalitete koda i sigurnosti,
  dependabot, predlošci za issue/PR.
- **Dokumentacija:** dvojezični README, istraživanje, arhitektura, validacija,
  platforme, privatnost, rješavanje problema; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Zaista testirano

| Test | Dokaz |
|---|---|
| TinyASR fa/en transkripcija, LID, streaming, vremenske oznake | integraciono, Linux x86_64, sintetički Piper govor, bez greške u riječima |
| Kontrolni zbrojevi manifesta modela naspram stvarnih preuzimanja | integraciono |
| Nastavljanje preuzimanja (Range), ponovni pokušaj nakon kratkog čitanja, odbijanje zbog kontrolnog zbroja, atomska instalacija | jedinično (lokalni HTTP server) |
| Zvuk mono/ponovno uzorkovanje/prstenasti međuspremnik/tišina, tekstualni rječnik/razmaci/RTL, povratno putovanje pohrane | jedinično (8 testova jezgra) |
| Uzvodni skup testova TinyASR-a | jedinično (32 testa) |
| CLI od početka do kraja: instaliraj → doctor → transkribiraj fa/en auto | integraciono, Linux |
| Izgradnja desktop frontenda (tsc + vite) | kompilirano |
| Rust ljuska desktopa `cargo check` + release binarna datoteka (21 MB) | kompilirano, Linux |
| FFI crate s JNI značajkom | kompilirano, Linux |
| Validnost YAML workflowa | parsirano |

## Izmjerene performanse (ovaj računar: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: prolaz datoteke 318 ms (RTF 0.039); CLI od početka do kraja 0.78–1.17 s
  ukupnog vremena uključujući pokretanje procesa + učitavanje modela; najveći RSS 96 MB.
- en 6.80 s: prolaz datoteke 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Streaming u naletu RTF 0.30–0.39 s 20–23 djelomična rezultata po isječku.
- LID ~105–114 ms, p ≈ 0.95 za oba jezika.
- Preuzimanje paketa modela 36.6 MB; instalirano 41 MB; učitavanje 0.3–0.9 s.
- Ponovite pomoću `benchmarks/run.sh`.

Upozorenje: sintetički čist TTS govor. Tačnost sa stvarnim mikrofonom, bučna
okruženja, dugi snimci i toplina telefona nisu izmjereni.

## Još nije provjereno / nepotpuno

- **GitHub push:** repozitorij `4rsh14/avatype` postoji, ali Muse
  GitHub konektor trenutno ima pristup samo za čitanje (403 pri pisanju);
  još ništa nije poslano (push), pa CI nikada nije radio. Prvi push bit će
  prava kapija kompiliranja za Windows/macOS/Android/iOS.
- **Android:** nije kompiliran lokalno (bez SDK/NDK u razvojnom okruženju);
  Kotlin + Gradle + JNI napisani su prema dokumentiranim API-jima. Testiranje na emulatoru
  i fizičkom uređaju (Galaxy A52s) tek predstoji.
- **iOS:** nije kompiliran lokalno (bez Xcodea); nepotpisana izgradnja za simulator
  je u CI-ju. Potpisana IPA zahtijeva tajne za potpisivanje.
- **Stvarna upotreba desktopa:** hvatanje mikrofona, globalna prečica i umetanje
  teksta trebaju fizičko testiranje na Arch/Waylandu, Windowsu i macOS-u.
  Prozor prekrivanja (overlay) i postavke po aplikaciji još nisu izgrađeni; korisnički interfejs postavki
  je minimalan (jezik + historija).
- **Preuzimanje modela putem stvarnog HTTPS-a** nije izvršeno iz razvojnog
  sandboxa (izlazni proxy odbija HTTP klijent); ista putanja koda
  pokrivena je testovima nastavljanja na lokalnom serveru i instalacijama iz pripremljenih datoteka.
- **Fiksiranje HF revizije:** manifest fiksira kontrolne zbrojeve i reviziju `main`;
  fiksirajte na SHA commita prije prvog izdanja.
- Brendiranje je generirana privremena ikona; još nema snimaka ekrana.
- Bez objavljivanja u trgovinama (Play/App Store) — po dizajnu, potrebno je izričito
  odobrenje i vjerodajnice.

## Obaveze licenciranja

- Cijeli proizvod GPL-3.0-or-later (kod + modeli TinyASR-a to zahtijevaju).
- Uključeni izvorni kod TinyASR-a neizmijenjen je osim polja pakiranja;
  `crates/tinyasr/VENDORED.md` bilježi fiksirani commit. Crates.io
  `tinyasr` 0.1.0 je API v9, pa se uključuje API v10.
- NOTICE sadrži navođenje zasluga za Silero VAD (MIT) i YODAS v3 (CC BY 3.0).
  Licence zavisnosti provjeravaju se u sigurnosnom
  workflowu; izlaz naredbe `cargo license` treba pregledati pri svakom izdanju.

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
