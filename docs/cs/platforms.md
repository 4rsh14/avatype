# Poznámky k platformám a omezení

Důkazy z testování jsou označovány: compiled / unit / integration /
emulator / physical. Platforma je „podporována“ pouze s důkazy na
uváděné úrovni.

## Linux (x86_64 otestováno; ARM64 prostřednictvím CI)

- Desktopová aplikace: Tauri 2 + WebKitGTK. Závislosti pro sestavení
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globální zkratka (Alt+Space) a syntetické psaní fungují.
- Wayland (Hyprland/KDE/GNOME): kompozitory řídí globální zkratky a
  syntetický vstup. Navažte zkratku kompozitoru na
  `avatype-desktop --toggle` (jediná instance ji předá běžící aplikaci).
  Vkládání textu může spadnout zpět na schránku + vložení; některé
  kompozitory omezují i to — přepis zůstane viditelný v aplikaci a
  historii pro ruční kopírování. Jde o limit platformy, dokumentovaný
  místo obcházení.
- Modely: `~/.local/share/avatype/models/`.

## Windows (x86_64 prostřednictvím CI; ARM64 plánováno)

- Globální zkratka, tray, syntetické psaní se zálohou přes schránku.
- Modely: `%LOCALAPPDATA%\AvaType\models\`.
- Balíčky MSI + NSIS z CI; nepodepsané, dokud nebude nakonfigurováno
  podepisování.

## macOS (Apple Silicon + Intel prostřednictvím CI)

- Globální zkratka, tray v menu baru. Syntetické psaní vyžaduje oprávnění
  Accessibility; bez něj se použije záloha přes schránku.
- Oprávnění k mikrofonu je vyžádáno při prvním diktování.
- Modely: `~/Library/Application Support/AvaType/models/`.
- DMG z CI; notarizace pouze s nakonfigurovanými podpisovými secrets.

## Android (primárně ARM64; zahrnuto armv7 + x86_64)

- Nativní aplikace v Kotlinu + skutečné IME (`InputMethodService`)
  volitelné v Nastavení → Jazyky a vstup → Klávesnice na obrazovce.
- Vyžadováno oprávnění k mikrofonu; model uložen v soukromém úložišti
  aplikace.
- Debug APK, release APK a AAB z CI. Podepisování release pouze se
  secrets keystore; žádná publikace na Play Store bez výslovného
  oprávnění.

## iOS / iPadOS (ARM64)

- Rozšíření klávesnice **nemají přístup k mikrofonu** (pravidlo Applu).
  AvaType to neobchází: nahrávejte v obsahující aplikaci, přepisujte v
  zařízení a rozšíření klávesnice vloží text ze sdílené App Group.
  Zahrnuta je záloha kopírování/sdílení.
- Klávesnice potřebuje „Allow Full Access“ pro předání přes App Group.
- Nepodepsaná sestavení pro simulátor v CI; podepsaná IPA pouze s
  podpisovými secrets. Žádná publikace v App Store bez výslovného
  oprávnění.

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._
