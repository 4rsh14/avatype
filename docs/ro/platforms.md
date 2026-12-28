# Note de platformă și limitări

Dovezile de testare sunt etichetate: compilat / unitar / integrare / emulator /
fizic. O platformă este „suportată” doar cu dovezi la nivelul afirmat.

## Linux (x86_64 testat; ARM64 prin CI)

- Aplicație desktop: Tauri 2 + WebKitGTK. Dependențe de compilare (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: scurtătura globală (Alt+Space) și tastarea sintetică funcționează.
- Wayland (Hyprland/KDE/GNOME): compositoarele controlează scurtăturile
  globale și intrarea sintetică. Leagă o scurtătură a compositorului de
  `avatype-desktop --toggle` (instanța unică o transmite aplicației în
  rulare). Inserarea textului poate recurge la clipboard + lipire; unele
  compositoare restricționează chiar și asta — transcrierea rămâne vizibilă
  în aplicație și în istoric pentru copiere manuală. Aceasta este o limită a
  platformei, documentată mai degrabă decât ocolită.
- Modele: `~/.local/share/avatype/models/`.

## Windows (x86_64 prin CI; ARM64 planificat)

- Scurtătură globală, zonă de notificare (tray), tastare sintetică cu rezervă prin clipboard.
- Modele: `%LOCALAPPDATA%\AvaType\models\`.
- Pachete MSI + NSIS din CI; nesemnate până când semnarea este configurată.

## macOS (Apple Silicon + Intel prin CI)

- Scurtătură globală, zonă de notificare în bara de meniu. Tastarea sintetică
  necesită permisiunea Accesibilitate; fără ea, se folosește rezerva prin clipboard.
- Permisiunea pentru microfon este cerută la prima dictare.
- Modele: `~/Library/Application Support/AvaType/models/`.
- DMG din CI; notarizare doar cu secrete de semnare configurate.

## Android (ARM64 principal; armv7 + x86_64 incluse)

- Aplicație Kotlin nativă + IME real (`InputMethodService`) selectabil în
  Setări → Limbi și introducere → Tastatură pe ecran.
- Permisiune pentru microfon necesară; modelul este stocat în stocarea privată a aplicației.
- APK de depanare, APK de lansare și AAB din CI. Semnarea lansării doar cu
  secrete de keystore; fără publicare în Play Store fără autorizare explicită.

## iOS / iPadOS (ARM64)

- Extensiile de tastatură **nu au acces la microfon** (regulă Apple).
  AvaType nu ocolește acest lucru: înregistrează în aplicația gazdă,
  transcrie pe dispozitiv, iar extensia de tastatură inserează textul din
  App Group-ul partajat. Rezervă copiere/partajare inclusă.
- Tastatura are nevoie de „Permite acces complet” pentru transferul App Group.
- Compilări nesemnate pentru simulator în CI; IPA semnat doar cu secrete de
  semnare. Fără publicare în App Store fără autorizare explicită.

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._
