# Úrræðaleit

**Niðurhal líkans mistekst**
Athugaðu tenginguna og reyndu aftur — niðurhöl halda áfram þar sem þau stöðvuðust og eru staðfest með gátsummu. Á bak við millilið (proxy), stilltu `HTTPS_PROXY`. Valkostur án nets: afritaðu `.gz`-skrárnar frá `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` á aðra vél og settu þær upp staðbundið; gátsummur í `models/manifest.json` verða að stemma.

**`avatype doctor` segir MISSING**
Keyrðu `avatype download-model`. Líkanamappan sem það prentar er þar sem skrárnar verða að vera (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Flýtilykill gerir ekkert á Linux**
Þú ert líklega á Wayland. Bindu flýtivís gluggastjórans við `avatype-desktop --toggle`. Á X11, athugaðu að ekkert annað eigi Alt+Space.

**Texti er ekki settur inn**
Sum forrit/gluggastjórar loka á tilbúið inntak. AvaType fellur aftur á klippiborð + límingu; ef það er líka lokað, afritaðu úr forritsglugganum eða ferlinum. Á macOS, veittu aðgengisleyfi (Accessibility).

**Rangt tungumál í sjálfvirkri stillingu**
Mjög stuttar klippur eru erfiðar að greina. Talaðu heila setningu, eða veldu فارسی / English sérstaklega.

**Android-lyklaborðið birtist ekki**
Virkjaðu AvaType í Stillingar → Tungumál og inntak → Lyklaborð á skjá, skiptu síðan um lyklaborð með hnatt-lyklinum. Opnaðu AvaType-forritið einu sinni fyrst svo líkanið sæki.

**iOS-lyklaborðið getur ekki tekið upp**
Rétt — Apple leyfir lyklaborðsviðbótum ekki að nota hljóðnemann. Taktu upp í AvaType-forritinu og settu síðan inn frá lyklaborðinu. Virkjaðu „Leyfa fullan aðgang“ (Allow Full Access) svo afhendingin virki.

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._
