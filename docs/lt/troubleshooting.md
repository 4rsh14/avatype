# Problemų sprendimas

**Modelio atsisiuntimas nepavyksta**
Patikrinkite ryšį ir bandykite dar kartą — atsisiuntimai tęsiami nuo tos vietos, kur sustojo, ir patikrinami pagal kontrolinę sumą. Už tarpinio serverio (proxy) nustatykite `HTTPS_PROXY`. Neprisijungus naudojama alternatyva: nukopijuokite `.gz` failus iš `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` į kitą kompiuterį ir įdiekite juos vietoje; kontrolinės sumos faile `models/manifest.json` turi sutapti.

**`avatype doctor` sako MISSING**
Paleiskite `avatype download-model`. Jo išspausdintas modelio katalogas yra vieta, kurioje failai turi būti (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Spartusis klavišas Linux sistemoje nieko nedaro**
Tikriausiai naudojate Wayland. Susiekite kompozitoriaus spartųjį klavišą su `avatype-desktop --toggle`. X11 aplinkoje patikrinkite, ar niekas kitas nevaldo Alt+Space.

**Tekstas neįterpiamas**
Kai kurios programėlės / kompozitoriai blokuoja sintetinę įvestį. AvaType grįžta prie iškarpinės + įklijavimo; jei ir tai užblokuota, nukopijuokite iš programėlės lango arba istorijos. macOS sistemoje suteikite Accessibility leidimą.

**Netinkama kalba automatiniame režime**
Labai trumpus įrašus sunku identifikuoti. Ištarkite visą sakinį arba aiškiai pasirinkite فارسی / English.

**Android klaviatūra nepasirodo**
Įjunkite AvaType per Settings → Languages & input → On-screen keyboard, tada perjunkite klaviatūras gaublio klavišu. Pirmiausia vieną kartą atidarykite AvaType programėlę, kad modelis būtų atsisiųstas.

**iOS klaviatūra negali įrašyti**
Teisingai — Apple neleidžia klaviatūros plėtiniams naudoti mikrofono. Įrašykite AvaType programėlėje, tada įterpkite iš klaviatūros. Įjunkite „Allow Full Access“, kad perdavimas veiktų.

---

_Tai preliminarus / mašininis vertimas; patobulinimai labai laukiami._
