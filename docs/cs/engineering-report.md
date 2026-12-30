# Technická zpráva — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Poctivý stav AvaType 0.2.0 (nevydáno). Označení důkazů:
compiled / unit / integration / emulator / physical.

## Implementováno

- **Výzkum** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text a
  TinyASR včetně licencí (`docs/en/research.md`). Název změněn z VoxType
  (kolidoval s ≥3 projekty) na AvaType.
- **Jádro v Rustu** (`avatype-core`): připnutý manifest modelu,
  atomická stahování modelů s možností pokračování a ověřením SHA-256
  (+ ruční offline instalace, zpracování proxy/NO_PROXY), pomocné funkce
  zvukového pipeline, normalizace textu fa/en, vlastní slovník se
  zkreslením rozpoznávání, místní nastavení/historie, trait `AsrEngine` +
  implementace TinyASR se streamovacími relacemi a detekcí jazyka.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binární soubor 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): snímání mikrofonu
  (cpal), streamovací diktování s živými částečnými výsledky, automatická
  identifikace jazyka, vkládání se zálohou přes schránku, tray, globální
  zkratka Alt+Space, dálkové ovládání jediné instance `--toggle`/`--cancel`
  pro Wayland, historie.
- **Android** (Kotlin): aplikace se stažením modelu a diktováním,
  skutečná hlasová IME klávesnice vkládající text do libovolného pole,
  přes JNI FFI.
- **iOS** (SwiftUI + rozšíření UIKit): obsahující aplikace nahrává a
  přepisuje; rozšíření klávesnice vkládá prostřednictvím App Group
  (rozšíření nemají přístup k mikrofonu — dokumentováno, neobcházeno).
- **FFI** (`avatype-ffi`): vazby C ABI + JNI nad jádrem.
- **CI/CD:** CI (fmt/clippy/testy na Linux/Windows/macOS, sestavení
  frontendu, ověření manifestu), desktopové balíčky (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobil (APK/AAB prostřednictvím cargo-ndk, simulátor
  iOS), vydání s tagy a SHA256SUMS, workflow kvality kódu a bezpečnosti,
  dependabot, šablony issue/PR.
- **Dokumentace:** dvojjazyčné README, výzkum, architektura, ověření,
  platformy, soukromí, řešení problémů; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Skutečně otestováno

| Test | Důkaz |
|---|---|
| Přepis TinyASR fa/en, LID, streamování, časové značky | integration, Linux x86_64, syntetická řeč Piper, bez jediné chyby ve slovech |
| Kontrolní součty manifestu modelu oproti reálným stažením | integration |
| Pokračování stahování (Range), opakování po krátkém čtení, odmítnutí kontrolního součtu, atomická instalace | unit (místní HTTP server) |
| Zvuk mono/převzorkování/kruhový buffer/ticho, textový slovník/mezery/RTL, roundtrip úložiště | unit (8 testů jádra) |
| Testovací sada upstreamu TinyASR | unit (32 testů) |
| CLI end-to-end: instalace → doctor → přepis fa/en auto | integration, Linux |
| Sestavení desktopového frontendu (tsc + vite) | compiled |
| Desktopová schránka v Rustu `cargo check` + release binární soubor (21 MB) | compiled, Linux |
| Crate FFI s funkcí JNI | compiled, Linux |
| Platnost YAML workflow | parsed |

## Naměřený výkon (tento počítač: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: průchod souborem 318 ms (RTF 0.039); CLI end-to-end
  0.78–1.17 s wall včetně spuštění procesu + načtení modelu; max RSS 96 MB.
- en 6.80 s: průchod souborem 383 ms (RTF 0.056); CLI 0.63–0.67 s;
  RSS ~91 MB.
- Streamovací burst RTF 0.30–0.39 s 20–23 částečnými výsledky na klip.
- LID ~105–114 ms, p ≈ 0.95 v obou jazycích.
- Stažení balíčku modelu 36.6 MB; nainstalováno 41 MB; načtení 0.3–0.9 s.
- Zopakujte pomocí `benchmarks/run.sh`.

Upozornění: syntetická čistá řeč TTS. Přesnost s reálným mikrofonem,
hlučná prostředí, dlouhé nahrávky a tepelné chování telefonu nejsou
změřeny.

## Zatím neověřeno / neúplné

- **Push na GitHub:** repozitář `4rsh14/avatype` existuje, ale konektor
  Muse pro GitHub má v současnosti přístup pouze pro čtení (403 při
  zápisu); zatím není nic pushnuto, takže CI nikdy neběželo. První push
  bude skutečnou kompilační bránou pro Windows/macOS/Android/iOS.
- **Android:** místně nezkompilováno (v dev prostředí žádné SDK/NDK);
  Kotlin + Gradle + JNI jsou napsány proti dokumentovaným API.
  Testování na emulátoru a fyzickém zařízení (Galaxy A52s) čeká.
- **iOS:** místně nezkompilováno (žádné Xcode); nepodepsané sestavení pro
  simulátor je v CI. Podepsaná IPA vyžaduje podpisové secrets.
- **Reálné používání desktopu:** snímání mikrofonu, globální zkratka a
  vkládání textu potřebují fyzické testování na Arch/Wayland, Windows a
  macOS. Překryvné okno a nastavení pro jednotlivé aplikace zatím nejsou
  sestavena; UI nastavení je minimální (jazyk + historie).
- **Stažení modelu přes reálné HTTPS** nebylo z dev sandboxu vyzkoušeno
  (egress proxy odmítá HTTP klienta); stejná cesta kódu je pokryta testy
  pokračování na místním serveru a instalacemi z připravených souborů.
- **Připnutí revize HF:** manifest připíná kontrolní součty a revizi
  `main`; před prvním vydáním připněte na SHA commitu.
- Branding je vygenerovaná zástupná ikona; zatím žádné screenshoty.
- Žádná publikace v obchodech (Play/App Store) — záměrně, vyžaduje
  výslovné oprávnění a přihlašovací údaje.

## Licenční závazky

- Celý produkt GPL-3.0-or-later (kód + modely TinyASR to vyžadují).
- Vendored zdrojový kód TinyASR je nezměněn kromě polí balíčkování;
  `crates/tinyasr/VENDORED.md` zaznamenává připnutý commit. Crates.io
  `tinyasr` 0.1.0 je API v9, proto vendoring API v10.
- NOTICE nese uvedení autorství Silero VAD (MIT) a YODAS v3 (CC BY 3.0).
  Licence závislostí jsou kontrolovány v bezpečnostním workflow; výstup
  `cargo license` by měl být pro každé vydání zkontrolován.

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._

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
