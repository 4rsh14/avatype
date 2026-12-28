# Platforma izohlari va cheklovlar

Test dalillari belgilanadi: kompilyatsiya qilingan / birlik / integratsiya / emulyator / jismoniy. Platforma faqat daʼvo qilingan darajada dalillar bilan "qoʻllab-quvvatlanadi".

## Linux (x86_64 tekshirilgan; ARM64 CI orqali)

- Ish stoli ilovasi: Tauri 2 + WebKitGTK. Yigʻish bogʻliqliklari (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global tezkor tugma (Alt+Space) va sintetik yozish ishlaydi.
- Wayland (Hyprland/KDE/GNOME): kompozitorlar global tezkor tugmalar va sintetik kiritishni boshqaradi. Kompozitor tezkor tugmasini `avatype-desktop --toggle` ga bogʻlang (bitta nusxa uni ishlayotgan ilovaga uzatadi). Matn kiritish almashish buferi + joylashtirishga qaytishi mumkin; baʼzi kompozitorlar hatto shuni ham cheklaydi — transkript qoʻlda nusxalash uchun ilovada va tarixda koʻrinib turadi. Bu platforma chegarasi boʻlib, chetlab oʻtilmasdan hujjatlashtirilgan.
- Modellar: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI orqali; ARM64 rejalashtirilgan)

- Global tezkor tugma, tray, almashish buferi zaxira varianti bilan sintetik yozish.
- Modellar: `%LOCALAPPDATA%\AvaType\models\`.
- CI dan MSI + NSIS paketlari; imzolash sozlanmaguncha imzolanmagan.

## macOS (Apple Silicon + Intel CI orqali)

- Global tezkor tugma, menyu paneli trayi. Sintetik yozish Accessibility ruxsatini talab qiladi; usiz almashish buferi zaxira varianti ishlatiladi.
- Mikrofon ruxsati birinchi diktovkada soʻraladi.
- Modellar: `~/Library/Application Support/AvaType/models/`.
- CI dan DMG; notarizatsiya faqat imzolash sirlari sozlangan boʻlsa.

## Android (ARM64 asosiy; armv7 + x86_64 kiritilgan)

- Mahalliy Kotlin ilovasi + haqiqiy IME (`InputMethodService`), Sozlamalar → Tillar va kiritish → Ekrandagi klaviatura da tanlanadi.
- Mikrofon ruxsati talab qilinadi; model ilovaning shaxsiy saqlash joyida saqlanadi.
- CI dan debug APK, reliz APK va AAB. Reliz imzolash faqat keystore sirlari bilan; aniq ruxsatsiz Play Storega chiqarish yoʻq.

## iOS / iPadOS (ARM64)

- Klaviatura kengaytmalarida **mikrofonga kirish yoʻq** (Apple qoidasi). AvaType buni chetlab oʻtmaydi: oʻz ichiga olgan ilovada yozib oling, qurilmada transkripsiya qiling va klaviatura kengaytmasi matnni umumiy App Groupdan kiritadi. Nusxalash/ulashish zaxira varianti kiritilgan.
- Klaviaturaga App Group uzatish uchun "Allow Full Access" kerak.
- CI da imzolanmagan simulyator yigʻimlari; imzolangan IPA faqat imzolash sirlari bilan. Aniq ruxsatsiz App Storega chiqarish yoʻq.

_Bu dastlabki/mashina tarjimasi; uni yaxshilash boʻyicha takliflar mamnuniyat bilan qabul qilinadi._
