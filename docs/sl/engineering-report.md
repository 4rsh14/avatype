# Inženirsko poročilo — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Pošteno stanje AvaType 0.2.0 (še ni izdano). Oznake dokazov: compiled / unit / integration / emulator / physical.

## Izvedeno

- **Raziskava** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text in TinyASR z licencami (`docs/en/research.md`). Ime spremenjeno iz VoxType (trčilo z ≥3 projekti) v AvaType.
- **Jedro Rust** (`avatype-core`): pripet manifest modelov, atomarni prenosi modelov z možnostjo nadaljevanja in preverjanjem SHA-256 (+ ročna namestitev brez povezave, obravnava proxy/NO_PROXY), pomočniki zvočnega cevovoda, normalizacija besedila fa/en, slovar po meri s pristranskostjo prepoznavanja, lokalne nastavitve/zgodovina, lastnost `AsrEngine` + izvedba TinyASR s pretočnimi sejami in zaznavanjem jezika.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. Binarna datoteka 4.1 MB.
- **Namizje** (Tauri 2 + React/TS, fa RTL + en): zajem mikrofona (cpal), pretočno narekovanje z delnimi rezultati v živo, samodejno prepoznavanje jezika, vstavljanje z rezervnim odložiščem, sistemska vrstica, globalna bližnjica Alt+Space, daljinsko upravljanje enega primerka `--toggle`/`--cancel` za Wayland, zgodovina.
- **Android** (Kotlin): aplikacija s prenosom modela in narekovanjem, prava glasovna tipkovnica IME, ki vnese besedilo v katero koli polje, prek FFI JNI.
- **iOS** (SwiftUI + razširitev UIKit): vsebujoča aplikacija snema in prepisuje; razširitev tipkovnice vstavi prek App Group (razširitve nimajo dostopa do mikrofona — dokumentirano, ne obideno).
- **FFI** (`avatype-ffi`): ABI C + vezave JNI nad jedrom.
- **CI/CD:** CI (fmt/clippy/testi na Linux/Windows/macOS, gradnja čelnega dela, validacija manifesta), namizni paketi (AppImage/DEB/RPM, MSI/NSIS, DMG), mobilno (APK/AAB prek cargo-ndk, simulator iOS), označene izdaje s SHA256SUMS, poteki kakovosti kode in varnosti, dependabot, predloge za težave/PR.
- **Dokumentacija:** dvojezični README, raziskava, arhitektura, validacija, platforme, zasebnost, odpravljanje težav; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Dejansko testirano

| Test | Dokaz |
|---|---|
| Prepis TinyASR fa/en, LID, pretakanje, časovni žigi | integration, Linux x86_64, sintetični govor Piper, brez napak v besedah |
| Kontrolne vsote manifesta modelov proti pravim prenosom | integration |
| Nadaljevanje prenosa (Range), ponovitev kratkega branja, zavrnitev kontrolne vsote, atomarna namestitev | unit (lokalni strežnik HTTP) |
| Zvok mono/ponovno vzorčenje/krožni medpomnilnik/tišina, besedilni slovar/razmiki/RTL, povratni izlet shrambe | unit (8 testov jedra) |
| Nabor testov TinyASR pri viru | unit (32 testov) |
| CLI od začetka do konca: namestitev → doctor → prepis fa/en auto | integration, Linux |
| Gradnja namiznega čelnega dela (tsc + vite) | compiled |
| Lupina Rust namizja `cargo check` + izdajna binarna datoteka (21 MB) | compiled, Linux |
| Zaboj FFI s funkcijo JNI | compiled, Linux |
| Veljavnost YAML potekov | parsed |

## Izmerjena zmogljivost (ta računalnik: navidezni stroj Linux x86_64, 4 vCPU)

- fa 8.19 s: prehod datoteke 318 ms (RTF 0.039); CLI od začetka do konca 0.78–1.17 s stenskega časa vključno z zagonom procesa + nalaganjem modela; največ RSS 96 MB.
- en 6.80 s: prehod datoteke 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Pretočni sunek RTF 0.30–0.39 z 20–23 delnimi rezultati na posnetek.
- LID ~105–114 ms, p ≈ 0.95 v obeh jezikih.
- Prenos paketa modela 36.6 MB; nameščeno 41 MB; nalaganje 0.3–0.9 s.
- Ponovite z `benchmarks/run.sh`.

Opozorilo: sintetični čisti govor TTS. Natančnost s pravim mikrofonom, hrupna okolja, dolgi posnetki in toplotno vedenje telefona so neizmerjeni.

## Še ni preverjeno / nepopolno

- **Potisk GitHub:** repozitorij `4rsh14/avatype` obstaja, vendar ima povezovalnik Muse GitHub trenutno dostop samo za branje (403 ob pisanju); nič še ni potisnjeno, zato CI nikoli ni tekel. Prvi potisk bo prava vrata prevajanja za Windows/macOS/Android/iOS.
- **Android:** ni prevedeno lokalno (brez SDK/NDK v razvojnem okolju); Kotlin + Gradle + JNI so napisani po dokumentiranih API-jih. Testiranje na emulatorju in fizično (Galaxy A52s) čaka.
- **iOS:** ni prevedeno lokalno (brez Xcode); nepodpisana gradnja za simulator je v CI. Podpisan IPA zahteva podpisne skrivnosti.
- **Prava uporaba namizja:** zajem mikrofona, globalna bližnjica in vstavljanje besedila potrebujejo fizično testiranje na Arch/Wayland, Windows in macOS. Prekrivno okno in nastavitve za vsako aplikacijo še niso zgrajene; vmesnik nastavitev je minimalen (jezik + zgodovina).
- **Prenos modela prek pravega HTTPS** ni bil izveden iz razvojnega peskovnika (izhodni posrednik zavrne odjemalca HTTP); ista kodna pot je pokrita s testi nadaljevanja na lokalnem strežniku in namestitvami iz vnaprej pripravljenih datotek.
- **Pripinjanje revizije HF:** manifest pripne kontrolne vsote in revizijo `main`; pred prvo izdajo pripnite na SHA commita.
- Blagovna znamka je generirana nadomestna ikona; še brez posnetkov zaslona.
- Brez objave v trgovinah (Play/App Store) — po zasnovi, potrebuje izrecno dovoljenje in poverilnice.

## Licenčne obveznosti

- Celoten izdelek GPL-3.0-or-later (koda + modeli TinyASR to zahtevajo).
- Vključeni vir TinyASR je nespremenjen razen polj pakiranja; `crates/tinyasr/VENDORED.md` beleži pripeti commit. Crates.io `tinyasr` 0.1.0 je API v9, zato vključevanje API v10.
- NOTICE nosi navedbo Silero VAD (MIT) in YODAS v3 (CC BY 3.0). Licence odvisnosti se preverjajo v varnostnem poteku; izhod `cargo license` je treba pregledati za vsako izdajo.

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._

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
