# Zgjidhja e problemeve

**Shkarkimi i modelit dështon**
Kontrolloni lidhjen dhe riprovoni — shkarkimet rifillojnë nga aty ku
ndaluan dhe verifikohen me checksum. Pas një proxy-je, vendosni
`HTTPS_PROXY`. Alternativa jashtë linje: kopjoni skedarët `.gz` nga
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` në një
makinë tjetër dhe instalojini lokalisht; checksum-et në
`models/manifest.json` duhet të përputhen.

**`avatype doctor` thotë MISSING**
Ekzekutoni `avatype download-model`. Drejtoria e modeleve që ai
shtyp është aty ku duhet të jetojnë skedarët (`en-fa.tzf`,
`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Shkurtorja e tastierës nuk bën asgjë në Linux**
Me gjasë jeni në Wayland. Lidhni një shkurtore të kompozitorit me
`avatype-desktop --toggle`. Në X11, kontrolloni që asgjë tjetër nuk
zotëron Alt+Space.

**Teksti nuk futet**
Disa aplikacione/kompozitorë bllokojnë hyrjen sintetike. AvaType bie
në clipboard + ngjitje; nëse edhe kjo bllokohet, kopjoni nga dritarja
e aplikacionit ose nga historia. Në macOS, jepni lejen Accessibility.

**Gjuhë e gabuar në mënyrën auto**
Klipet shumë të shkurtra janë të vështira për t'u identifikuar. Flisni
një fjali të plotë, ose zgjidhni shprehimisht فارسی / English.

**Tastiera Android nuk shfaqet**
Aktivizoni AvaType në Settings → Languages & input → On-screen
keyboard, pastaj ndërroni tastierat me tastin glob. Hapni së pari një
herë aplikacionin AvaType që modeli të shkarkohet.

**Tastiera iOS nuk mund të regjistrojë**
Saktë — Apple nuk i lejon zgjerimet e tastierës të përdorin
mikrofonin. Regjistroni në aplikacionin AvaType, pastaj futeni nga
tastiera. Aktivizoni «Allow Full Access» që dorëzimi të funksionojë.

_Ky është një përkthim fillestar/makinor; përmirësimet e tij janë të mirëpritura._
