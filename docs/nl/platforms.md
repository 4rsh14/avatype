# Platformnotities en beperkingen

Testbewijs wordt gelabeld: gecompileerd / unit / integratie / emulator /
fysiek. Een platform is alleen "ondersteund" met bewijs op het beweerde
niveau.

## Linux (x86_64 getest; ARM64 via CI)

- Desktop-app: Tauri 2 + WebKitGTK. Bouwafhankelijkheden (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: globale sneltoets (Alt+Space) en synthetisch typen werken.
- Wayland (Hyprland/KDE/GNOME): compositors beheren globale sneltoetsen
  en synthetische invoer. Bind een compositor-sneltoets aan
  `avatype-desktop --toggle` (single-instance stuurt het door naar de
  draaiende app). Tekstinvoeging kan terugvallen op klembord + plakken;
  sommige compositors beperken zelfs dat — het transcript blijft zichtbaar
  in de app en geschiedenis om handmatig te kopiëren. Dit is een platformlimiet,
  gedocumenteerd in plaats van omzeild.
- Modellen: `~/.local/share/avatype/models/`.

## Windows (x86_64 via CI; ARM64 gepland)

- Globale sneltoets, systeemvak, synthetisch typen met klembord-fallback.
- Modellen: `%LOCALAPPDATA%\AvaType\models\`.
- MSI- + NSIS-bundels uit CI; ongesigneerd totdat signeren is geconfigureerd.

## macOS (Apple Silicon + Intel via CI)

- Globale sneltoets, menubalk-systeemvak. Synthetisch typen vereist
  Toegankelijkheidstoestemming; zonder die wordt klembord-fallback gebruikt.
- Microfoontoestemming wordt bij het eerste dicteren gevraagd.
- Modellen: `~/Library/Application Support/AvaType/models/`.
- DMG uit CI; notarisatie alleen met geconfigureerde signeergeheimen.

## Android (ARM64 primair; armv7 + x86_64 inbegrepen)

- Native Kotlin-app + echte IME (`InputMethodService`) selecteerbaar in
  Instellingen → Talen en invoer → Schermtoetsenbord.
- Microfoontoestemming vereist; model opgeslagen in app-private opslag.
- Debug-APK, release-APK en AAB uit CI. Release-signeren alleen met
  keystore-geheimen; geen Play Store-publicatie zonder expliciete
  toestemming.

## iOS / iPadOS (ARM64)

- Toetsenbord-extensies hebben **geen microfoontoegang** (Apple-regel).
  AvaType omzeilt dit niet: neem op in de bevattende app,
  transcribeer op het apparaat, en de toetsenbord-extensie voegt de tekst in
  vanuit de gedeelde App Group. Kopieer/deel-fallback inbegrepen.
- Het toetsenbord heeft "Volledige toegang toestaan" nodig voor de App Group-overdracht.
- Ongesigneerde simulator-builds in CI; gesigneerde IPA alleen met signeer-
  geheimen. Geen App Store-publicatie zonder expliciete toestemming.

_Dit is een eerste/automatische vertaling; verbeteringen zijn welkom._
