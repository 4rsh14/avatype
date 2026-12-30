# Mérnöki jelentés — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Az AvaType 0.2.0 őszinte állapota (még nem jelent meg).
Bizonyítékcímkék: lefordítva / egység / integráció / emulátor / fizikai.

## Megvalósítva

- **Kutatás** a Voquillről, a Handyről, az OpenWhisprről, a
  JDrechsler/speech-to-textről és a TinyASR-ről licencekkel együtt
  (`docs/en/research.md`). A név VoxType-ról (≥3 projekttel ütközött)
  AvaType-ra változott.
- **Rust-mag** (`avatype-core`): rögzített modell-manifest, folytatható,
  SHA-256-tal ellenőrzött atomi modellletöltések (+ kézi offline
  telepítés, proxy/NO_PROXY kezelés), hangfeldolgozó segédeszközök, fa/en
  szövegnormalizálás, egyéni szótár felismerési torzítással, helyi
  beállítások/előzmények, `AsrEngine` trait + TinyASR megvalósítás
  streaming munkamenetekkel és nyelvfelismeréssel.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. 4.1 MB-os bináris.
- **Asztali** (Tauri 2 + React/TS, fa RTL + en): mikrofonrögzítés (cpal),
  streaming diktálás élő részeredményekkel, automatikus nyelvfelismerés,
  beillesztés vágólapos tartalékkal, tálca, Alt+Space globális
  gyorsbillentyű, `--toggle`/`--cancel` egyetlen példányos távirányítás
  Waylandhez, előzmények.
- **Android** (Kotlin): alkalmazás modellletöltéssel és diktálással,
  valódi IME hangbillentyűzet, amely bármely mezőbe beírja a szöveget,
  JNI FFI-n keresztül.
- **iOS** (SwiftUI + UIKit bővítmény): a befoglaló alkalmazás vesz fel és
  ír át; a billentyűzetbővítmény App Groupon keresztül illeszt be (a
  bővítményeknek nincs mikrofonhozzáférésük — dokumentálva, nem megkerülve).
- **FFI** (`avatype-ffi`): C ABI + JNI kötések a mag fölött.
- **CI/CD:** CI (fmt/clippy/tesztek Linuxon/Windowson/macOS-en, frontend
  fordítás, manifest-validáció), asztali csomagok (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobil (APK/AAB cargo-ndk-n keresztül, iOS szimulátor),
  címkézett kiadások SHA256SUMS-szal, kódminőségi és biztonsági
  workflow-k, dependabot, issue/PR sablonok.
- **Dokumentáció:** kétnyelvű README, kutatás, architektúra, validáció,
  platformok, adatvédelem, hibaelhárítás; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Ténylegesen tesztelve

| Teszt | Bizonyíték |
|---|---|
| TinyASR fa/en átírás, LID, streaming, időbélyegek | integráció, Linux x86_64, szintetikus Piper-beszéd, szóra pontos |
| Modell-manifest ellenőrzőösszegek vs. valódi letöltések | integráció |
| Letöltés folytatása (Range), rövid olvasás újrapróbálása, ellenőrzőösszeg elutasítása, atomi telepítés | egység (helyi HTTP-szerver) |
| Hang mono/újramintavételezés/gyűrűpuffer/csend, szövegszótár/térköz/RTL, tárolás körbeutazása | egység (8 magteszt) |
| TinyASR upstream tesztcsomag | egység (32 teszt) |
| CLI végponttól végpontig: telepítés → doctor → fa/en auto átírás | integráció, Linux |
| Asztali frontend fordítása (tsc + vite) | lefordítva |
| Asztali Rust-héj `cargo check` + release bináris (21 MB) | lefordítva, Linux |
| FFI crate JNI funkcióval | lefordítva, Linux |
| Workflow YAML érvényessége | feldolgozva (parsed) |

## Mért teljesítmény (ez a gép: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: fájlátfutás 318 ms (RTF 0.039); CLI végponttól végpontig
  0.78–1.17 s falióra-idő, beleértve a folyamatindítást + modellbetöltést;
  max. RSS 96 MB.
- en 6.80 s: fájlátfutás 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Streaming burst RTF 0.30–0.39, klipenként 20–23 részeredménnyel.
- LID ~105–114 ms, p ≈ 0.95 mindkét nyelven.
- Modellcsomag-letöltés 36.6 MB; telepítve 41 MB; betöltés 0.3–0.9 s.
- Ismétlés a `benchmarks/run.sh` segítségével.

Figyelmeztetés: szintetikus tiszta TTS-beszéd. A valódi mikrofonos
pontosság, a zajos környezetek, a hosszú felvételek és a telefonok
hőviselkedése nincs mérve.

## Még nem ellenőrzött / hiányos

- **GitHub push:** a `4rsh14/avatype` tároló létezik, de a Muse
  GitHub-konnektorának jelenleg csak olvasási hozzáférése van (403 íráskor);
  még semmi nincs pusholva, így a CI soha nem futott. Az első push lesz a
  valódi fordítási kapu Windows/macOS/Android/iOS számára.
- **Android:** helyben nem fordult le (nincs SDK/NDK a fejlesztői
  környezetben); a Kotlin + Gradle + JNI dokumentált API-kra épül.
  Emulátoros és fizikai (Galaxy A52s) tesztelés hátravan.
- **iOS:** helyben nem fordult le (nincs Xcode); az aláíratlan szimulátoros
  fordítás CI-ban van. Az aláírt IPA-hoz aláíró titkok kellenek.
- **Asztali valódi használat:** a mikrofonrögzítésnek, a globális
  gyorsbillentyűnek és a szövegbeillesztésnek fizikai tesztelésre van
  szüksége Arch/Waylanden, Windowson és macOS-en. Az overlay ablak és az
  alkalmazásonkénti beállítások még nincsenek megépítve; a beállítási
  felület minimális (nyelv + előzmények).
- **Modellletöltés valódi HTTPS-en** nem lett kipróbálva a fejlesztői
  sandboxból (a kilépő proxy elutasítja a HTTP-klienst); ugyanazt a
  kódutat helyi szerveres folytatási tesztek és előre betöltött fájlok
  telepítései fedik le.
- **HF-revízió rögzítése:** a manifest rögzíti az ellenőrzőösszegeket és a
  `main` revíziót; az első kiadás előtt rögzítsd commit SHA-ra.
- A márkajelzés generált helyőrző ikon; még nincsenek képernyőképek.
- Nincs áruházi közzététel (Play/App Store) — tervezés szerint, kifejezett
  engedély és hitelesítő adatok kellenek hozzá.

## Licenckötelezettségek

- Az egész termék GPL-3.0-or-later (a TinyASR kódja + modelljei megkövetelik).
- A vendored TinyASR-forrás módosítatlan, kivéve a csomagolási mezőket;
  a `crates/tinyasr/VENDORED.md` rögzíti a rögzített commitot. A crates.io
  `tinyasr` 0.1.0 API v9, ezért vendored az API v10.
- A NOTICE tartalmazza a Silero VAD (MIT) és a YODAS v3 (CC BY 3.0)
  attribúcióját. A függőségi licenceket a biztonsági workflow ellenőrzi;
  a `cargo license` kimenetét kiadásonként át kell tekinteni.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._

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
