# Problemlərin həlli

**Model yükləməsi uğursuz olur**
Bağlantını yoxlayın və yenidən cəhd edin — yükləmələr dayandıqları yerdən
davam edir və yoxlama cəmi ilə yoxlanılır. Proksi arxasında `HTTPS_PROXY`
təyin edin. Oflayn alternativ: `.gz` fayllarını
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` ünvanından
başqa bir maşına kopyalayın və onları yerli olaraq quraşdırın;
`models/manifest.json` faylındakı yoxlama cəmləri uyğun gəlməlidir.

**`avatype doctor` MISSING deyir**
`avatype download-model` əmrini işlədin. Onun çap etdiyi model qovluğu
faylların yaşamalı olduğu yerdir (`en-fa.tzf`, `silero_vad.onnx`,
`tinylid.bin`, `tinypar.tpar`).

**Qısayol Linux-da heç nə etmir**
Çox güman ki, Wayland-dasınız. Kompozitor qısayolunu
`avatype-desktop --toggle` əmrinə bağlayın. X11-də başqa heç nəyin
Alt+Space-ə sahib olmadığını yoxlayın.

**Mətn daxil edilmir**
Bəzi tətbiqlər/kompozitorlar sintetik girişi bloklayır. AvaType mübadilə
buferi + yapışdırmaya qayıdır; bu da bloklanarsa, tətbiq pəncərəsindən
və ya tarixçədən kopyalayın. macOS-da Accessibility icazəsi verin.

**Avtomatik rejimdə yanlış dil**
Çox qısa klipləri müəyyənləşdirmək çətindir. Tam cümlə danışın və ya
فارسی / English-i açıq şəkildə seçin.

**Android klaviaturası görünmür**
AvaType-ı Parametrlər → Dillər və giriş → Ekran klaviaturasında
aktivləşdirin, sonra qlobus düyməsi ilə klaviaturaları dəyişin. Modelin
yüklənməsi üçün əvvəlcə AvaType tətbiqini bir dəfə açın.

**iOS klaviaturası yaza bilmir**
Doğrudur — Apple klaviatura genişlənmələrinə mikrofondan istifadə etməyə
icazə vermir. AvaType tətbiqində yazın, sonra klaviaturadan daxil edin.
Ötürmənin işləməsi üçün "Allow Full Access"i aktivləşdirin.

_Bu ilkin/maşın tərcüməsidir; təkmilləşdirmələr xoş qarşılanır._
