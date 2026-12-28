# Plattformhinweise und Einschränkungen

Testnachweise sind gekennzeichnet: kompiliert / Unit / Integration / Emulator / physisch. Eine Plattform ist nur mit Nachweisen auf dem behaupteten Niveau „unterstützt“.

## Linux (x86_64 getestet; ARM64 über CI)

- Desktop-App: Tauri 2 + WebKitGTK. Build-Abhängigkeiten (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: Globales Kürzel (Alt+Space) und synthetisches Tippen funktionieren.
- Wayland (Hyprland/KDE/GNOME): Compositoren steuern globale Kürzel und synthetische Eingaben. Binden Sie ein Compositor-Kürzel an `avatype-desktop --toggle` (die Einzelinstanz leitet es an die laufende App weiter). Die Texteingabe kann auf Zwischenablage + Einfügen zurückfallen; manche Compositoren beschränken selbst das — das Transkript bleibt in der App und im Verlauf zum manuellen Kopieren sichtbar. Dies ist eine Plattformgrenze, die dokumentiert statt umgangen wird.
- Modelle: `~/.local/share/avatype/models/`.

## Windows (x86_64 über CI; ARM64 geplant)

- Globales Kürzel, Tray, synthetisches Tippen mit Zwischenablage-Fallback.
- Modelle: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-Bundles aus CI; unsigniert, bis die Signierung konfiguriert ist.

## macOS (Apple Silicon + Intel über CI)

- Globales Kürzel, Menüleisten-Tray. Synthetisches Tippen erfordert die Barrierefreiheitsberechtigung; ohne sie wird der Zwischenablage-Fallback verwendet.
- Die Mikrofonberechtigung wird beim ersten Diktat angefordert.
- Modelle: `~/Library/Application Support/AvaType/models/`.
- DMG aus CI; Notarisierung nur mit konfigurierten Signaturgeheimnissen.

## Android (ARM64 primär; armv7 + x86_64 enthalten)

- Native Kotlin-App + echte IME (`InputMethodService`), auswählbar unter Einstellungen → Sprachen & Eingabe → Bildschirmtastatur.
- Mikrofonberechtigung erforderlich; Modell im app-privaten Speicher abgelegt.
- Debug-APK, Release-APK und AAB aus CI. Release-Signierung nur mit Keystore-Geheimnissen; keine Play-Store-Veröffentlichung ohne ausdrückliche Genehmigung.

## iOS / iPadOS (ARM64)

- Tastaturerweiterungen haben **keinen Mikrofonzugriff** (Apple-Regel). AvaType umgeht dies nicht: in der enthaltenden App aufnehmen, auf dem Gerät transkribieren, und die Tastaturerweiterung fügt den Text aus der gemeinsamen App Group ein. Kopier-/Teilen-Fallback enthalten.
- Die Tastatur braucht „Vollen Zugriff erlauben“ für die App-Group-Übergabe.
- Unsignierte Simulator-Builds in CI; signierte IPA nur mit Signaturgeheimnissen. Keine App-Store-Veröffentlichung ohne ausdrückliche Genehmigung.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._
