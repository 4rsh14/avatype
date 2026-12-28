# Muammolarni bartaraf etish

**Model yuklab olish muvaffaqiyatsiz boʻladi**
Ulanishni tekshiring va qayta urining — yuklab olishlar toʻxtagan joyidan davom etadi va nazorat summasi tekshiriladi. Proksi orqasida `HTTPS_PROXY` ni oʻrnating. Oflayn alternativa: `.gz` fayllarni `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` dan boshqa mashinaga nusxalang va ularni mahalliy oʻrnating; `models/manifest.json` dagi nazorat summalari mos kelishi kerak.

**`avatype doctor` MISSING deydi**
`avatype download-model` ni ishga tushiring. U chop etadigan model katalogi fayllar boʻlishi kerak boʻlgan joydir (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Linuxda tezkor tugma hech narsa qilmaydi**
Ehtimol siz Waylanddasiz. Kompozitor tezkor tugmasini `avatype-desktop --toggle` ga bogʻlang. X11 da boshqa hech narsa Alt+Space ga egalik qilmasligini tekshiring.

**Matn kiritilmaydi**
Baʼzi ilovalar/kompozitorlar sintetik kiritishni bloklaydi. AvaType almashish buferi + joylashtirishga qaytadi; agar bu ham bloklangan boʻlsa, ilova oynasidan yoki tarixdan nusxalang. macOSda Accessibility ruxsatini bering.

**Avtomatik rejimda notoʻgʻri til**
Juda qisqa kliplarni aniqlash qiyin. Toʻliq gap ayting yoki فارسی / English ni aniq tanlang.

**Android klaviaturasi koʻrinmaydi**
AvaTypeni Sozlamalar → Tillar va kiritish → Ekrandagi klaviatura da yoqing, soʻng globus tugmasi bilan klaviaturalarni almashtiring. Avval AvaType ilovasini bir marta oching, shunda model yuklab olinadi.

**iOS klaviaturasi yozib ololmaydi**
Toʻgʻri — Apple klaviatura kengaytmalariga mikrofondan foydalanishga ruxsat bermaydi. AvaType ilovasida yozib oling, soʻng klaviaturadan kiriting. Uzatish ishlashi uchun "Allow Full Access" ni yoqing.

_Bu dastlabki/mashina tarjimasi; uni yaxshilash boʻyicha takliflar mamnuniyat bilan qabul qilinadi._
