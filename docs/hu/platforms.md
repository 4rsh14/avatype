# Platformjegyzetek és korlátozások

A tesztbizonyíték fel van címkézve: lefordítva / egység / integráció /
emulátor / fizikai. Egy platform csak az állított szintű bizonyítékkal
„támogatott”.

## Linux (x86_64 tesztelve; ARM64 CI-n keresztül)

- Asztali alkalmazás: Tauri 2 + WebKitGTK. Fordítási függőségek
  (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: a globális gyorsbillentyű (Alt+Space) és a szintetikus gépelés működik.
- Wayland (Hyprland/KDE/GNOME): a compositorok vezérlik a globális
  gyorsbillentyűket és a szintetikus bemenetet. Köss egy
  compositor-gyorsbillentyűt az `avatype-desktop --toggle` parancshoz
  (az egyetlen példány továbbítja a futó alkalmazáshoz). A szövegbeillesztés
  visszaeshet vágólap + beillesztésre; egyes compositorok még azt is
  korlátozzák — az átirat látható marad az alkalmazásban és az
  előzményekben kézi másoláshoz. Ez platformkorlát, dokumentálva, nem
  megkerülve.
- Modellek: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI-n keresztül; ARM64 tervezve)

- Globális gyorsbillentyű, tálca, szintetikus gépelés vágólapos tartalékkal.
- Modellek: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS csomagok CI-ból; aláíratlanok, amíg az aláírás nincs beállítva.

## macOS (Apple Silicon + Intel CI-n keresztül)

- Globális gyorsbillentyű, menüsor-tálca. A szintetikus gépeléshez
  Accessibility engedély kell; nélküle vágólapos tartalékot használ.
- A mikrofonengedélyt az első diktáláskor kéri.
- Modellek: `~/Library/Application Support/AvaType/models/`.
- DMG CI-ból; közjegyzői hitelesítés (notarization) csak beállított
  aláíró titkokkal.

## Android (ARM64 elsődleges; armv7 + x86_64 is szerepel)

- Natív Kotlin-alkalmazás + valódi IME (`InputMethodService`), amely a
  Beállítások → Nyelvek és bevitel → Képernyő-billentyűzet menüben
  választható ki.
- Mikrofonengedély szükséges; a modell az alkalmazás privát tárhelyén van.
- Debug APK, release APK és AAB CI-ból. Release-aláírás csak keystore
  titkokkal; nincs Play Áruház-beli közzététel kifejezett engedély nélkül.

## iOS / iPadOS (ARM64)

- A billentyűzetbővítményeknek **nincs mikrofonhozzáférésük** (Apple-szabály).
  Az AvaType ezt nem kerüli meg: vegyél fel a befoglaló alkalmazásban,
  írd át az eszközön, és a billentyűzetbővítmény a megosztott App Groupból
  illeszti be a szöveget. Másolás/megosztás tartalék is szerepel.
- A billentyűzetnek „Teljes hozzáférés engedélyezése” („Allow Full Access”)
  kell az App Group átadáshoz.
- Aláíratlan szimulátoros fordítások CI-ban; aláírt IPA csak aláíró
  titkokkal. Nincs App Store-beli közzététel kifejezett engedély nélkül.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._
