# Odpravljanje težav

**Prenos modela ne uspe**
Preverite povezavo in poskusite znova — prenosi se nadaljujejo od tam, kjer so se ustavili, in so preverjeni s kontrolno vsoto. Za posredniškim strežnikom nastavite `HTTPS_PROXY`. Alternativa brez povezave: kopirajte datoteke `.gz` s `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na drug računalnik in jih namestite lokalno; kontrolne vsote v `models/manifest.json` se morajo ujemati.

**`avatype doctor` pravi MISSING**
Zaženite `avatype download-model`. Imenik modelov, ki ga izpiše, je kraj, kjer morajo živeti datoteke (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Bližnjica v Linuxu ne naredi ničesar**
Verjetno ste v Waylandu. Vežite bližnjico skladalnika na `avatype-desktop --toggle`. V X11 preverite, da nič drugega ni lastnik Alt+Space.

**Besedilo se ne vstavi**
Nekatere aplikacije/skladalniki blokirajo sintetični vnos. AvaType pade nazaj na odložišče + lepljenje; če je tudi to blokirano, kopirajte iz okna aplikacije ali zgodovine. V macOS-u dodelite dovoljenje Accessibility.

**Napačen jezik v samodejnem načinu**
Zelo kratke posnetke je težko prepoznati. Izgovorite cel stavek ali izrecno izberite فارسی / English.

**Tipkovnica Android se ne prikaže**
Omogočite AvaType v Settings → Languages & input → On-screen keyboard, nato preklopite tipkovnice s tipko globus. Najprej enkrat odprite aplikacijo AvaType, da se model prenese.

**Tipkovnica iOS ne more snemati**
Drži — Apple razširitvam tipkovnice ne dovoljuje uporabe mikrofona. Snemajte v aplikaciji AvaType, nato vstavite s tipkovnico. Omogočite »Allow Full Access«, da predaja deluje.

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._
