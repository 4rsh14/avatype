# Depanare

**Descărcarea modelului eșuează**
Verifică conexiunea și reîncearcă — descărcările se reiau de unde s-au oprit
și sunt verificate prin sumă de control. În spatele unui proxy, setează
`HTTPS_PROXY`. Alternativă offline: copiază fișierele `.gz` de la
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` pe altă mașină și
instalează-le local; sumele de control din `models/manifest.json` trebuie să corespundă.

**`avatype doctor` spune MISSING**
Rulează `avatype download-model`. Directorul de modele pe care îl afișează
este locul unde trebuie să se afle fișierele (`en-fa.tzf`, `silero_vad.onnx`,
`tinylid.bin`, `tinypar.tpar`).

**Tasta rapidă nu face nimic pe Linux**
Probabil ești pe Wayland. Leagă o scurtătură a compositorului de
`avatype-desktop --toggle`. Pe X11, verifică dacă altceva deține Alt+Space.

**Textul nu este inserat**
Unele aplicații/compozitoare blochează intrarea sintetică. AvaType recurge la
clipboard + lipire; dacă și asta este blocată, copiază din fereastra
aplicației sau din istoric. Pe macOS, acordă permisiunea Accesibilitate.

**Limbă greșită în modul auto**
Clipurile foarte scurte sunt greu de identificat. Vorbește o propoziție
întreagă sau alege explicit فارسی / English.

**Tastatura Android nu apare**
Activează AvaType în Setări → Limbi și introducere → Tastatură pe ecran,
apoi schimbă tastaturile cu tasta glob. Deschide mai întâi aplicația AvaType
o dată, ca modelul să se descarce.

**Tastatura iOS nu poate înregistra**
Corect — Apple nu permite extensiilor de tastatură să folosească microfonul.
Înregistrează în aplicația AvaType, apoi inserează din tastatură.
Activează „Permite acces complet” pentru ca transferul să funcționeze.

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._
