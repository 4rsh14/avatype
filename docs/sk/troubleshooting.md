# Riešenie problémov

**Stiahnutie modelu zlyhá**
Skontrolujte pripojenie a skúste to znova — sťahovania pokračujú tam, kde sa
zastavili, a overujú sa kontrolným súčtom. Za proxy nastavte `HTTPS_PROXY`.
Offline alternatíva: skopírujte súbory `.gz` z
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na iný počítač
a nainštalujte ich lokálne; kontrolné súčty v `models/manifest.json` sa musia
zhodovať.

**`avatype doctor` hovorí MISSING**
Spustite `avatype download-model`. Adresár modelu, ktorý vypíše, je miesto,
kde musia súbory žiť (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Klávesová skratka na Linuxe nič nerobí**
Pravdepodobne ste na Waylande. Naviažte skratku kompozitora na
`avatype-desktop --toggle`. Na X11 skontrolujte, či Alt+Space nevlastní nič
iné.

**Text sa nevkladá**
Niektoré aplikácie/kompozitory blokujú syntetický vstup. AvaType prejde na
záložné riešenie schránka + vloženie; ak je zablokované aj to, skopírujte
z okna aplikácie alebo z histórie. Na macOS udeľte povolenie Accessibility.

**Nesprávny jazyk v automatickom režime**
Veľmi krátke klipy sa ťažko identifikujú. Povedzte celú vetu, alebo výslovne
vyberte فارسی / English.

**Klávesnica Android sa nezobrazuje**
Povoľte AvaType v Nastavenia → Jazyky a vstup → Klávesnica na obrazovke,
potom prepínajte klávesnice klávesom glóbusu. Najprv raz otvorte aplikáciu
AvaType, aby sa model stiahol.

**Klávesnica iOS nemôže nahrávať**
Správne — Apple nedovoľuje rozšíreniam klávesnice používať mikrofón.
Nahrávajte v aplikácii AvaType a potom vložte z klávesnice. Aby odovzdanie
fungovalo, povoľte „Allow Full Access“ (Povoliť úplný prístup).

---

_Tento preklad je počiatočný/strojový a jeho vylepšenia sú vítané._
