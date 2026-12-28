# Platforma qeydləri və məhdudiyyətlər

Test sübutları etiketlənir: kompilyasiya olunmuş / vahid / inteqrasiya /
emulator / fiziki. Platforma yalnız iddia olunan səviyyədə sübut olduqda
"dəstəklənir".

## Linux (x86_64 test edilib; ARM64 CI vasitəsilə)

- Masaüstü tətbiq: Tauri 2 + WebKitGTK. Yığım asılılıqları (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: qlobal qısayol (Alt+Space) və sintetik yazma işləyir.
- Wayland (Hyprland/KDE/GNOME): kompozitorlar qlobal qısayolları və
  sintetik girişi idarə edir. Kompozitor qısayolunu
  `avatype-desktop --toggle` əmrinə bağlayın (tək nümunə onu işləyən
  tətbiqə ötürür). Mətnin daxil edilməsi mübadilə buferi + yapışdırmaya
  qayıda bilər; bəzi kompozitorlar hətta onu da məhdudlaşdırır —
  transkript əl ilə kopyalamaq üçün tətbiqdə və tarixçədə görünən qalır.
  Bu, platforma məhdudiyyətidir, yan keçilmək əvəzinə sənədləşdirilir.
- Modellər: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI vasitəsilə; ARM64 planlaşdırılır)

- Qlobal qısayol, tray, mübadilə buferi ehtiyatı ilə sintetik yazma.
- Modellər: `%LOCALAPPDATA%\AvaType\models\`.
- CI-dan MSI + NSIS paketləri; imzalama konfiqurasiya olunana qədər imzasız.

## macOS (Apple Silicon + Intel CI vasitəsilə)

- Qlobal qısayol, menyu çubuğu tray-i. Sintetik yazma Accessibility
  icazəsi tələb edir; onsuz mübadilə buferi ehtiyatı istifadə olunur.
- Mikrofon icazəsi ilk diktədə istənilir.
- Modellər: `~/Library/Application Support/AvaType/models/`.
- CI-dan DMG; notarizasiya yalnız imzalama sirləri konfiqurasiya olunduqda.

## Android (ARM64 əsas; armv7 + x86_64 daxildir)

- Yerli Kotlin tətbiqi + Parametrlər → Dillər və giriş → Ekran
  klaviaturasında seçilə bilən real IME (`InputMethodService`).
- Mikrofon icazəsi tələb olunur; model tətbiqə məxsus yaddaşda saxlanılır.
- CI-dan debug APK, buraxılış APK-sı və AAB. Buraxılış imzalaması yalnız
  keystore sirləri ilə; açıq icazə olmadan Play Store-da yayımlama yoxdur.

## iOS / iPadOS (ARM64)

- Klaviatura genişlənmələrinin **mikrofona girişi yoxdur** (Apple qaydası).
  AvaType bunu yan keçmir: ehtiva edən tətbiqdə yazın, cihazda
  transkripsiya edin və klaviatura genişlənməsi mətni paylaşılan App
  Group-dan daxil edir. Kopyalama/paylaşma ehtiyatı daxildir.
- Klaviaturanın App Group ötürməsi üçün "Allow Full Access" lazımdır.
- CI-da imzasız simulyator yığımları; imzalı IPA yalnız imzalama sirləri
  ilə. Açıq icazə olmadan App Store-da yayımlama yoxdur.

_Bu ilkin/maşın tərcüməsidir; təkmilləşdirmələr xoş qarşılanır._
