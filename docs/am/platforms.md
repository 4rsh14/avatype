# የመድረክ ማስታወሻዎች እና ገደቦች

የሙከራ ማስረጃ ይሰየማል፦ የተገነባ / ክፍል / ውህደት / ኢሙሌተር / አካላዊ።
አንድ መድረክ «ይደገፋል» የሚሆነው በተጠየቀው ደረጃ ማስረጃ ሲኖር ብቻ ነው።

## Linux (x86_64 ተሞክሯል፤ ARM64 በCI በኩል)

- የዴስክቶፕ መተግበሪያ፦ Tauri 2 + WebKitGTK። የግንባታ ጥገኝነቶች (Debian/Ubuntu)፦
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`።
  Arch፦ `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`።
- X11፦ ዓለም አቀፍ አቋራጭ (Alt+Space) እና ሰው ሠራሽ መጻፍ ይሠራሉ።
- Wayland (Hyprland/KDE/GNOME)፦ ኮምፖዚተሮች ዓለም አቀፍ አቋራጮችን
  እና ሰው ሠራሽ ግብዓትን ይቆጣጠራሉ። የኮምፖዚተር አቋራጭን ከ
  `avatype-desktop --toggle` ጋር ያስሩ (አንድ ምሳሌ ወደ ሚሠራው
  መተግበሪያ ያስተላልፈዋል)። ጽሑፍ ማስገባት ወደ ቅንጥብ ሰሌዳ + መለጠፍ ሊወድቅ
  ይችላል፤ አንዳንድ ኮምፖዚተሮች ይህንንም ይገድባሉ — ግልባጩ ለእጅ መቅዳት
  በመተግበሪያው እና በታሪክ ውስጥ ይታያል። ይህ የመድረክ ገደብ ነው፣ ከመሻገር
  ይልቅ የተመዘገበ።
- ሞዴሎች፦ `~/.local/share/avatype/models/`።

## Windows (x86_64 በCI በኩል፤ ARM64 ታቅዷል)

- ዓለም አቀፍ አቋራጭ፣ ትሬይ፣ የቅንጥብ ሰሌዳ አማራጭ ጋር ሰው ሠራሽ መጻፍ።
- ሞዴሎች፦ `%LOCALAPPDATA%\AvaType\models\`።
- ከCI MSI + NSIS ጥቅሎች፤ መፈረም እስኪዋቀር ድረስ ያልተፈረሙ።

## macOS (Apple Silicon + Intel በCI በኩል)

- ዓለም አቀፍ አቋራጭ፣ የምናሌ አሞሌ ትሬይ። ሰው ሠራሽ መጻፍ የAccessibility
  ፈቃድ ያስፈልገዋል፤ ያለ እሱ የቅንጥብ ሰሌዳ አማራጭ ጥቅም ላይ ይውላል።
- የማይክሮፎን ፈቃድ በመጀመሪያ መናገር ላይ ይጠየቃል።
- ሞዴሎች፦ `~/Library/Application Support/AvaType/models/`።
- ከCI DMG፤ ኖታራይዜሽን የመፈረም ምስጢሮች ሲዋቀሩ ብቻ።

## Android (ARM64 ቀዳሚ፤ armv7 + x86_64 ተካትተዋል)

- ተወላጅ Kotlin መተግበሪያ + እውነተኛ IME (`InputMethodService`) በቅንብሮች →
  ቋንቋዎች እና ግብዓት → በማያ ገጽ ላይ ኪቦርድ ውስጥ የሚመረጥ።
- የማይክሮፎን ፈቃድ ያስፈልጋል፤ ሞዴሉ በመተግበሪያ-የግል ማከማቻ ውስጥ ይቀመጣል።
- የፍተሻ APK፣ የልቀት APK እና AAB ከCI። የልቀት መፈረም በቁልፍ ማከማቻ
  ምስጢሮች ብቻ፤ ያለ ግልጽ ፈቃድ የPlay Store ህትመት የለም።

## iOS / iPadOS (ARM64)

- የኪቦርድ ቅጥያዎች **የማይክሮፎን መዳረሻ የላቸውም** (የApple ደንብ)።
  AvaType ይህን አይሻገርም፦ በተያዘው መተግበሪያ ውስጥ ይቅረጹ፣ በመሣሪያው ላይ
  ይገልብጡ፣ እና የኪቦርድ ቅጥያው ጽሑፉን ከተጋራው App Group ያስገባል።
  የመቅዳት/የማጋራት አማራጭ ተካቷል።
- ኪቦርዱ ለApp Group ርክክብ «ሙሉ መዳረሻ ፍቀድ» ያስፈልገዋል።
- ያልተፈረሙ የሲሙሌተር ግንባታዎች በCI፤ የተፈረመ IPA በመፈረም ምስጢሮች ብቻ።
  ያለ ግልጽ ፈቃድ የApp Store ህትመት የለም።

_ይህ የመጀመሪያ/የማሽን ትርጉም ነው፤ ማሻሻያዎች እንኳን ደህና መጡ።_
