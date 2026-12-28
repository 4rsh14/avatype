# Poznámky a obmedzenia platforiem

Dôkazy z testovania sú označené: skompilované / jednotkové / integračné /
emulátor / fyzické zariadenie. Platforma je „podporovaná“ len s dôkazmi na
úrovni, ktorá sa tvrdí.

## Linux (x86_64 otestované; ARM64 cez CI)

- Desktopová aplikácia: Tauri 2 + WebKitGTK. Závislosti na zostavenie
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globálna skratka (Alt+Space) a syntetické písanie fungujú.
- Wayland (Hyprland/KDE/GNOME): kompozitory ovládajú globálne skratky
  a syntetický vstup. Naviažte skratku kompozitora na
  `avatype-desktop --toggle` (jedna inštancia ju prepošle bežiacej
  aplikácii). Vkladanie textu môže prejsť na záložné riešenie schránka +
  vloženie; niektoré kompozitory obmedzujú aj to — prepis zostáva viditeľný
  v aplikácii a histórii na manuálne skopírovanie. Je to obmedzenie platformy,
  zdokumentované namiesto obchádzania.
- Modely: `~/.local/share/avatype/models/`.

## Windows (x86_64 cez CI; ARM64 plánované)

- Globálna skratka, systémová lišta, syntetické písanie so záložným použitím
  schránky.
- Modely: `%LOCALAPPDATA%\AvaType\models\`.
- Balíky MSI + NSIS z CI; nepodpísané, kým sa nenakonfiguruje podpisovanie.

## macOS (Apple Silicon + Intel cez CI)

- Globálna skratka, lišta ponuky. Syntetické písanie vyžaduje povolenie
  Accessibility; bez neho sa použije záložné riešenie cez schránku.
- Povolenie pre mikrofón sa vyžiada pri prvom diktovaní.
- Modely: `~/Library/Application Support/AvaType/models/`.
- DMG z CI; notarizácia len s nakonfigurovanými podpisovými tajomstvami.

## Android (primárne ARM64; zahrnuté armv7 + x86_64)

- Natívna aplikácia v Kotline + skutočné IME (`InputMethodService`)
  vyberateľné v Nastavenia → Jazyky a vstup → Klávesnica na obrazovke.
- Vyžaduje sa povolenie pre mikrofón; model je uložený v súkromnom úložisku
  aplikácie.
- Debug APK, release APK a AAB z CI. Podpisovanie vydania len s tajomstvami
  úložiska kľúčov; žiadne zverejnenie v Play Store bez výslovného oprávnenia.

## iOS / iPadOS (ARM64)

- Rozšírenia klávesnice **nemajú prístup k mikrofónu** (pravidlo Apple).
  AvaType to neobchádza: nahrávajte v obsahujúcej aplikácii, prepíšte
  v zariadení a rozšírenie klávesnice vloží text zo zdieľanej App Group.
  Zahrnuté je aj záložné riešenie kopírovanie/zdieľanie.
- Klávesnica potrebuje „Allow Full Access“ (Povoliť úplný prístup) na
  odovzdanie cez App Group.
- Nepodpísané zostavenia pre simulátor v CI; podpísaný IPA len s podpisovými
  tajomstvami. Žiadne zverejnenie v App Store bez výslovného oprávnenia.

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._
