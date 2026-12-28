# Platform notları ve sınırlamalar

Test kanıtları etiketlenir: derlenmiş / birim / entegrasyon / emülatör /
fiziksel. Bir platform, yalnızca iddia edilen düzeyde kanıt varsa
"destekleniyor"dur.

## Linux (x86_64 test edildi; ARM64 CI üzerinden)

- Masaüstü uygulaması: Tauri 2 + WebKitGTK. Derleme bağımlılıkları (Debian/Ubuntu):
  `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`.
  Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: genel kısayol (Alt+Space) ve sentetik yazma çalışır.
- Wayland (Hyprland/KDE/GNOME): birleştiriciler (compositor) genel kısayolları
  ve sentetik girdiyi denetler. Bir birleştirici kısayolunu
  `avatype-desktop --toggle` komutuna bağlayın (tek örnek, bunu çalışan
  uygulamaya iletir). Metin ekleme pano + yapıştırmaya geri dönebilir;
  bazı birleştiriciler bunu bile kısıtlar — yazıya dökülen metin, elle
  kopyalamak için uygulamada ve geçmişte görünür kalır. Bu bir platform
  sınırıdır; aşılmak yerine belgelenir.
- Modeller: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI üzerinden; ARM64 planlanıyor)

- Genel kısayol, sistem tepsisi, pano yedeğiyle sentetik yazma.
- Modeller: `%LOCALAPPDATA%\AvaType\models\`.
- CI'dan MSI + NSIS paketleri; imzalama yapılandırılana kadar imzasız.

## macOS (Apple Silicon + Intel CI üzerinden)

- Genel kısayol, menü çubuğu tepsisi. Sentetik yazma Erişilebilirlik izni
  gerektirir; onsuz pano yedeği kullanılır.
- Mikrofon izni ilk diktede istenir.
- Modeller: `~/Library/Application Support/AvaType/models/`.
- CI'dan DMG; noter onayı yalnızca imzalama gizli bilgileri yapılandırıldığında.

## Android (ARM64 birincil; armv7 + x86_64 dahil)

- Yerel Kotlin uygulaması + Ayarlar → Diller ve giriş → Ekran klavyesi
  bölümünden seçilebilen gerçek IME (`InputMethodService`).
- Mikrofon izni gerekli; model, uygulamaya özel depolamada saklanır.
- CI'dan hata ayıklama APK'sı, sürüm APK'sı ve AAB. Sürüm imzalama yalnızca
  anahtar deposu gizli bilgileriyle; açık yetki olmadan Play Store yayını yok.

## iOS / iPadOS (ARM64)

- Klavye uzantılarının **mikrofon erişimi yoktur** (Apple kuralı).
  AvaType bunu aşmaz: kapsayan uygulamada kaydedin, cihaz üzerinde yazıya
  dökün ve klavye uzantısı metni paylaşılan App Group'tan eklesin.
  Kopyala/paylaş yedeği dahil.
- Klavye, App Group aktarımı için "Tam Erişime İzin Ver" seçeneğine ihtiyaç duyar.
- CI'da imzasız simülatör derlemeleri; imzalı IPA yalnızca imzalama gizli
  bilgileriyle. Açık yetki olmadan App Store yayını yok.

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._
