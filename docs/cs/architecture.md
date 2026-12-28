# Architektura (záznam rozhodnutí, 2026-12-28)

## Rozhodnutí

- **Sdílené jádro v Rustu** (`crates/`): abstrakce ASR nad TinyASR, správce
  modelů, zvukový pipeline (převzorkování/mono/kruhový buffer),
  VAD/konec promluvy, následné zpracování textu (slovník, mezery u
  interpunkce fa/en), úložiště (nastavení/historie, pouze místně), traity
  platforem.
- **Desktopová + mobilní schránka: Tauri 2** s jedním UI v React +
  TypeScript (fa/en, RTL). Tauri poskytuje malé instalační balíčky
  (systémový WebView), tray, globální zkratku, pluginy pro automatické
  spouštění a schránku na desktopu a cíle Android/iOS ze stejné kódové
  základny.
- **Nativní můstky tam, kam Tauri nemůže**:
  - Android: klávesnice Kotlin `InputMethodService` + služba na popředí,
    volající jádro v Rustu prostřednictvím vazeb ve stylu JNI/UniFFI.
  - iOS: obsahující aplikace ve Swiftu nahrává (mikrofon), rozšíření
    klávesnice pouze vkládá text sdílený prostřednictvím App Group. Žádný
    pokus o obcházení dokumentované absence přístupu k mikrofonu v
    rozšířeních klávesnice.
  - Linux Wayland: globální zkratky nemohou aplikace registrovat; aplikace
    vystavuje dálkové ovládání přes CLI (`--toggle`, `--cancel`, ve stylu
    Handy), aby si uživatelé na ně navázali zkratku kompozitoru
    (Hyprland/KDE/GNOME). X11 používá plugin globální zkratky. Vkládání
    textu: schránka + syntetické vložení, kde je to dovoleno, záloha pouze
    přes schránku, vždy dokumentováno pro danou relaci.
- **Správce modelů**: verzovaný manifest (`models/manifest.json`) s
  připnutou revizí Hugging Face, velikostí a SHA-256 pro každý balíček,
  stahováním s možností pokračování, atomickou instalací (stáhnout →
  ověřit → přejmenovat), rušením, ruční/offline instalací. Výchozí
  balíček: `en-fa`. Pouze runtime balíčky `.tzf.gz`, nikdy checkpointy
  float32.
- **Licence**: GPL-3.0-or-later pro celý produkt (kód+modely TinyASR).
  NOTICE nese uvedení autorství TinyASR, Silero VAD (MIT) a YODAS v3
  (CC BY 3.0).

## Proč ne alternativy

- Electron (OpenWhispr): stopa odporuje cíli lehkosti.
- Samostatné nativní aplikace pro každou platformu: pět kódových základen,
  žádné sdílené jádro.
- Whisper.cpp: velikosti modelů (≥148 MB) a slabší příběh pro perštinu než
  vyhrazený balíček fa o 34 MiB; ponecháno jako možné za abstrakcí ASR.

## Pravidla poctivosti ohledně platforem

- „Podporováno“ znamená: skutečný vstupní bod + otestovaná integrace,
  označená jako compiled / unit-tested / integration-tested / emulator /
  physical device.
- IPA pro iOS pouze s podpisovými přihlašovacími údaji; jinak
  simulátorový/nepodepsaný archiv, takto označený.
- Limity vkládání a klávesových zkratek na Waylandu jsou dokumentovány, ne
  skrývány.

## Pořadí sestavování

1. Ověřit TinyASR: sestavit na Linuxu x86_64, přepsat vzorky fa+en, změřit
   RAM/latenci/RTF.
2. Jádro v Rustu + správce modelů + důkaz diktování přes CLI.
3. Desktop Tauri (nejprve Linux: Arch je systém správce).
4. Aplikace pro Android + IME.
5. Aplikace pro iOS + rozšíření klávesnice.
6. Matice CI, balíčkování, automatizace vydání, dokumentace fa/en po celou
   dobu.

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._
