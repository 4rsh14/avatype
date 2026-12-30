# Inžinierska správa — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Poctivý stav AvaType 0.2.0 (zatiaľ nevydané). Označenia dôkazov:
skompilované / jednotkové / integračné / emulátor / fyzické zariadenie.

## Implementované

- **Výskum** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  a TinyASR s licenciami (`research.md`). Názov zmenený z VoxType
  (kolidoval s ≥3 projektmi) na AvaType.
- **Jadro v Ruste** (`avatype-core`): pripnutý manifest modelov, obnoviteľné
  atomické sťahovania modelov overené pomocou SHA-256 (+ manuálna offline
  inštalácia, spracovanie proxy/NO_PROXY), pomocníci zvukového reťazca,
  normalizácia textu fa/en, vlastný slovník so skreslením rozpoznávania,
  lokálne nastavenia/história, vlastnosť `AsrEngine` + implementácia TinyASR
  s priebežnými reláciami a detekciou jazyka.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binárny súbor 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): snímanie mikrofónu (cpal),
  priebežné diktovanie so živými čiastočnými výsledkami, automatická
  identifikácia jazyka, vkladanie so záložným použitím schránky, systémová
  lišta, globálna skratka Alt+Space, diaľkové ovládanie jednej inštancie
  `--toggle`/`--cancel` pre Wayland, história.
- **Android** (Kotlin): aplikácia so sťahovaním modelu a diktovaním, skutočná
  hlasová klávesnica IME vkladajúca text do ľubovoľného poľa, cez JNI FFI.
- **iOS** (SwiftUI + rozšírenie UIKit): obsahujúca aplikácia nahráva
  a prepisuje; rozšírenie klávesnice vkladá cez App Group (rozšírenia nemajú
  prístup k mikrofónu — zdokumentované, neobchádzané).
- **FFI** (`avatype-ffi`): väzby C ABI + JNI nad jadrom.
- **CI/CD:** CI (fmt/clippy/testy na Linux/Windows/macOS, zostavenie
  frontendu, validácia manifestu), desktopové balíky (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobilné (APK/AAB cez cargo-ndk, simulátor iOS), označené
  vydania so SHA256SUMS, pracovné postupy kvality kódu a bezpečnosti,
  dependabot, šablóny issue/PR.
- **Dokumentácia:** dvojjazyčné README, výskum, architektúra, validácia,
  platformy, súkromie, riešenie problémov; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Skutočne otestované

| Test | Dôkaz |
|---|---|
| Prepis fa/en TinyASR, LID, priebežné spracovanie, časové značky | integračné, Linux x86_64, syntetická reč Piper, bezchybné slová |
| Kontrolné súčty manifestu modelov oproti skutočným stiahnutiam | integračné |
| Obnovenie sťahovania (Range), opakovanie po krátkom čítaní, odmietnutie kontrolného súčtu, atomická inštalácia | jednotkové (lokálny HTTP server) |
| Zvuk mono/prevzorkovanie/kruhový buffer/ticho, textový slovník/medzery/RTL, spiatočná cesta úložiska | jednotkové (8 testov jadra) |
| Testovacia sada pôvodného TinyASR | jednotkové (32 testov) |
| CLI od začiatku do konca: inštalácia → doctor → prepis fa/en auto | integračné, Linux |
| Zostavenie desktopového frontendu (tsc + vite) | skompilované |
| `cargo check` desktopového obalu v Ruste + binárny súbor vydania (21 MB) | skompilované, Linux |
| Crate FFI s funkciou JNI | skompilované, Linux |
| Platnosť YAML pracovných postupov | spracované parserom |

## Nameraný výkon (tento počítač: virtuálny počítač Linux x86_64, 4 vCPU)

- fa 8.19 s: spracovanie súboru 318 ms (RTF 0.039); CLI od začiatku do konca
  0.78–1.17 s času na hodinách vrátane spustenia procesu + načítania modelu;
  maximálne RSS 96 MB.
- en 6.80 s: spracovanie súboru 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF dávkového priebežného spracovania 0.30–0.39 s 20–23 čiastočnými
  výsledkami na klip.
- LID ~105–114 ms, p ≈ 0.95 v oboch jazykoch.
- Stiahnutie balíka modelu 36.6 MB; nainštalované 41 MB; načítanie 0.3–0.9 s.
- Zopakujte pomocou `benchmarks/run.sh`.

Upozornenie: syntetická čistá reč TTS. Presnosť so skutočným mikrofónom,
hlučné prostredia, dlhé nahrávky a tepelná záťaž telefónu sú nenamerané.

## Zatiaľ neoverené / neúplné

- **Push na GitHub:** repozitár `4rsh14/avatype` existuje, ale konektor
  Muse GitHub má v súčasnosti prístup len na čítanie (403 pri zápise);
  zatiaľ nič nie je pushnuté, takže CI nikdy nebežalo. Prvý push bude
  skutočnou kompilačnou bránou pre Windows/macOS/Android/iOS.
- **Android:** neskompilované lokálne (žiadne SDK/NDK vo vývojovom prostredí);
  Kotlin + Gradle + JNI sú napísané podľa zdokumentovaných API. Testovanie na
  emulátore a fyzickom zariadení (Galaxy A52s) čaká.
- **iOS:** neskompilované lokálne (žiadne Xcode); nepodpísané zostavenie pre
  simulátor je v CI. Podpísaný IPA vyžaduje podpisové tajomstvá.
- **Skutočné používanie desktopu:** snímanie mikrofónu, globálna skratka
  a vkladanie textu potrebujú fyzické testovanie na Arch/Wayland, Windowse
  a macOS. Prekrývacie okno a nastavenia pre jednotlivé aplikácie zatiaľ nie
  sú zostavené; používateľské rozhranie nastavení je minimálne (jazyk +
  história).
- **Sťahovanie modelu cez skutočné HTTPS** nebolo vyskúšané z vývojového
  sandboxu (odchádzajúca proxy odmieta HTTP klienta); tú istú cestu kódu
  pokrývajú testy obnovenia na lokálnom serveri a inštalácie z pripravených
  súborov.
- **Pripnutie revízie HF:** manifest pripína kontrolné súčty a revíziu `main`;
  pred prvým vydaním pripnite k SHA commitu.
- Značka je vygenerovaná zástupná ikona; zatiaľ žiadne snímky obrazovky.
- Žiadne zverejnenie v obchodoch (Play/App Store) — zámerne, potrebuje
  výslovné oprávnenie a poverenia.

## Licenčné povinnosti

- Celý produkt GPL-3.0-or-later (kód + modely TinyASR to vyžadujú).
- Pripojený zdrojový kód TinyASR je nezmenený okrem polí balenia;
  `crates/tinyasr/VENDORED.md` zaznamenáva pripnutý commit. `tinyasr` 0.1.0
  na crates.io je API v9, preto pripojenie API v10.
- NOTICE nesie uvedenie autorstva Silero VAD (MIT) a YODAS v3 (CC BY 3.0).
  Licencie závislostí sa kontrolujú v bezpečnostnom pracovnom postupe; výstup
  `cargo license` by sa mal skontrolovať pri každom vydaní.

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._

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
