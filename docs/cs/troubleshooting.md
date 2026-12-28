# Řešení problémů

**Stažení modelu selhává**
Zkontrolujte připojení a zkuste to znovu — stahování pokračují tam, kde
skončila, a jsou ověřována kontrolním součtem. Za proxy nastavte
`HTTPS_PROXY`. Offline alternativa: zkopírujte soubory `.gz` z
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` na jiný
počítač a nainstalujte je místně; kontrolní součty v
`models/manifest.json` se musí shodovat.

**`avatype doctor` říká MISSING**
Spusťte `avatype download-model`. Adresář modelu, který vypíše, je místo,
kde soubory musí žít (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`,
`tinypar.tpar`).

**Klávesová zkratka na Linuxu nic nedělá**
Pravděpodobně jste na Waylandu. Navažte zkratku kompozitoru na
`avatype-desktop --toggle`. Na X11 zkontrolujte, že Alt+Space nevlastní
nic jiného.

**Text se nevkládá**
Některé aplikace/kompozitory blokují syntetický vstup. AvaType spadne
zpět na schránku + vložení; pokud je blokováno i to, kopírujte z okna
aplikace nebo z historie. Na macOS udělte oprávnění Accessibility.

**Špatný jazyk v režimu auto**
Velmi krátké klipy je těžké identifikovat. Mluvte celou větu, nebo
výslovně zvolte فارسی / English.

**Klávesnice Android se nezobrazuje**
Povolte AvaType v Nastavení → Jazyky a vstup → Klávesnice na obrazovce a
poté přepínejte klávesnice klávesou s glóbem. Nejprve jednou otevřete
aplikaci AvaType, aby se stáhl model.

**Klávesnice iOS nemůže nahrávat**
Správně — Apple nedovoluje rozšířením klávesnice používat mikrofon.
Nahrávejte v aplikaci AvaType a poté vkládejte z klávesnice. Aby předání
fungovalo, povolte „Allow Full Access“.

_Tento překlad je předběžný/strojový a jeho vylepšení je vítáno._
