# Sorun giderme

**Model indirme başarısız oluyor**
Bağlantıyı denetleyin ve yeniden deneyin — indirmeler kaldıkları yerden
sürer ve sağlama toplamıyla doğrulanır. Bir vekil sunucunun arkasındaysanız
`HTTPS_PROXY` ayarlayın. Çevrimdışı alternatif: `.gz` dosyalarını
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` adresinden başka
bir makineye kopyalayın ve yerel olarak kurun; `models/manifest.json`
içindeki sağlama toplamları eşleşmelidir.

**`avatype doctor` MISSING diyor**
`avatype download-model` komutunu çalıştırın. Yazdırdığı model dizini,
dosyaların yaşaması gereken yerdir (`en-fa.tzf`, `silero_vad.onnx`,
`tinylid.bin`, `tinypar.tpar`).

**Linux'ta kısayol tuşu hiçbir şey yapmıyor**
Muhtemelen Wayland üzerindesiniz. Bir birleştirici (compositor) kısayolunu
`avatype-desktop --toggle` komutuna bağlayın. X11'de, Alt+Space'e başka
hiçbir şeyin sahip olmadığını denetleyin.

**Metin eklenmiyor**
Bazı uygulamalar/birleştiriciler sentetik girdiyi engeller. AvaType pano +
yapıştırmaya geri döner; bu da engellenirse uygulama penceresinden veya
geçmişten kopyalayın. macOS'ta Erişilebilirlik iznini verin.

**Otomatik kipte yanlış dil**
Çok kısa klipleri tanımlamak zordur. Tam bir cümle söyleyin ya da
فارسی / English seçeneğini açıkça seçin.

**Android klavyesi görünmüyor**
AvaType'ı Ayarlar → Diller ve giriş → Ekran klavyesi bölümünde etkinleştirin,
ardından küre tuşuyla klavyeler arasında geçiş yapın. Modelin indirilmesi
için önce AvaType uygulamasını bir kez açın.

**iOS klavyesi kaydedemiyor**
Doğru — Apple, klavye uzantılarının mikrofonu kullanmasına izin vermiyor.
AvaType uygulamasında kaydedin, ardından klavyeden ekleyin. Aktarımın
çalışması için "Tam Erişime İzin Ver" seçeneğini etkinleştirin.

---

_Bu çeviri ilk/makine çevirisidir; iyileştirme katkılarınız memnuniyetle karşılanır._
