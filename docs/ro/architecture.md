# Arhitectură (înregistrare de decizie, 2026-12-28)

## Decizie

- **Nucleu Rust partajat** (`crates/`): abstractizare ASR peste TinyASR,
  manager de modele, canal audio (reeșantionare/mono/buffer inelar),
  VAD/sfârșitul enunțului, post-procesare text (dicționar, spații de
  punctuație fa/en), stocare (setări/istoric, doar local), trăsături de platformă.
- **Înveliș desktop + mobil: Tauri 2** cu o singură interfață React +
  TypeScript (fa/en, RTL). Tauri oferă instalatoare mici (WebView de sistem),
  zonă de notificare (tray), scurtătură globală, pornire automată și
  pluginuri de clipboard pe desktop, plus ținte Android/iOS din aceeași bază de cod.
- **Punți native acolo unde Tauri nu poate ajunge**:
  - Android: tastatură Kotlin `InputMethodService` + serviciu în prim-plan,
    care apelează nucleul Rust prin legături în stil JNI/UniFFI.
  - iOS: aplicația gazdă Swift înregistrează (microfon), extensia de tastatură
    inserează doar textul partajat printr-un App Group. Nicio încercare de a
    ocoli lipsa documentată a accesului la microfon în extensiile de tastatură.
  - Linux Wayland: scurtăturile globale nu pot fi înregistrate de aplicații;
    aplicația expune control de la distanță prin CLI (`--toggle`, `--cancel`,
    în stil Handy), astfel încât utilizatorii să lege de el o scurtătură a
    compositorului (Hyprland/KDE/GNOME). X11 folosește pluginul de scurtătură
    globală. Inserarea textului: clipboard + lipire sintetică unde este permis,
    rezervă doar prin clipboard, întotdeauna documentată per sesiune.
- **Manager de modele**: manifest versionat (`models/manifest.json`) cu
  revizie Hugging Face fixată, dimensiune și SHA-256 per pachet, descărcare
  reluabilă, instalare atomică (descărcare → verificare → redenumire),
  anulare, instalare manuală/offline. Pachet implicit: `en-fa`. Doar pachete
  de rulare `.tzf.gz`, niciodată puncte de control float32.
- **Licență**: GPL-3.0-or-later pentru întregul produs (cod+modele TinyASR).
  NOTICE poartă atribuirea TinyASR, Silero VAD (MIT) și YODAS v3 (CC BY 3.0).

## De ce nu alternativele

- Electron (OpenWhispr): amprenta contrazice obiectivul de ușurință.
- Aplicații native separate per platformă: cinci baze de cod, fără nucleu partajat.
- Whisper.cpp: dimensiunile modelelor (≥148 MB) și o poveste mai slabă pentru
  persană decât un pachet fa dedicat de 34 MiB; păstrat posibil în spatele
  abstractizării ASR.

## Reguli de onestitate privind platformele

- „Suportat” înseamnă: punct de intrare real + integrare testată, etichetată
  ca compilat / testat unitar / testat de integrare / emulator / dispozitiv fizic.
- IPA iOS doar cu credențiale de semnare; altfel arhivă
  simulator/nesemnată, etichetată ca atare.
- Limitele de inserare și tastă rapidă pe Wayland sunt documentate, nu ascunse.

## Ordinea construirii

1. Validarea TinyASR: compilare pe Linux x86_64, transcrierea eșantioanelor
   fa+en, măsurarea RAM/latenței/RTF.
2. Nucleu Rust + manager de modele + dovadă de dictare prin CLI.
3. Desktop Tauri (Linux mai întâi: Arch este sistemul maintainerului).
4. Aplicație Android + IME.
5. Aplicație iOS + extensie de tastatură.
6. Matrice CI, împachetare, automatizarea lansărilor, documentație fa/en pe tot parcursul.

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._
