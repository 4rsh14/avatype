# Cercetare: proiecte existente și TinyASR (2026-12-28)

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Stare: inspecție la nivel de sursă a README-urilor publice, licențelor,
structurii depozitelor și listelor de fluxuri de lucru. Niciun cod terț nu a
fost executat sau copiat.

## Proiecte de referință

| Proiect | Stack | Platforme | ASR | Licență | Ce dovedește / limite |
|---|---|---|---|---|---|
| Voquill | Monorepo Tauri + TypeScript, mobil + desktop + enterprise + CLI | macOS/Windows/Linux, mobil | Whisper local (GPU opțional) sau furnizori cloud, curățare cu AI, sincronizarea glosarului | AGPL-3.0 | Suprafața completă de produs există, dar domeniul (enterprise, sincronizare, cloud) este mult mai greu decât un instrument offline ușor. |
| Handy | Tauri (Rust + React), împachetare Nix | Desktop Windows/macOS/Linux | Whisper Small/Medium/Turbo/Large + Parakeet V3, Silero VAD | MIT | Cea mai apropiată referință UX desktop: tastă rapidă apăsat/comutare, lipire în orice câmp, indicatoare CLI de control de la distanță (`--toggle-transcription`, `--cancel`) — tiparul soluției de ocolire pentru Wayland. Fără mobil, modelele au sute de MB. |
| OpenWhispr | Electron + React, mobil Expo | macOS/Windows/Linux, mobil | Whisper/Parakeet/CoreML local + cloud BYOK, ședințe, diarizare, agenți | MIT | Cel mai larg set de funcții și matrice de lansare (dmg/exe/AppImage/deb/rpm), dar amprenta Electron și domeniul cloud/agenți contrazic obiectivul de ușurință. |
| JDrechsler/speech-to-text | Tauri (Svelte) | Desktop macOS/Windows/Linux | Whisper local (148 MB–1.6 GB) sau cloud BYOK, rescriere cu LLM, profile per aplicație | MIT | Tipare bune: încărcarea modelului la tasta rapidă/descărcarea după inactivitate, rezervă prin clipboard când Accesibilitatea este refuzată, tabel onest „unde merge vocea mea”. Fără mobil. |
| TinyASR (dkaraush) | Bibliotecă Rust fără dependențe, API C, WASM | Mobil/desktop/browser (declarat) | INT4 Zipformer/Zapformer, 38 de pachete / 75 de limbi, flux + a doua trecere, punctuație, marcaje temporale, Silero VAD, tinylid LID, paragrafe tinypar | GPL-3.0-or-later (cod **și** modele) | Elementul diferențiator: ~30–38 MiB per pachet, ~40–46 MB RAM. Există un pachet pentru persană; există și un pachet combinat `en-fa`. |

## Fapte TinyASR verificate din surse oficiale

- Crate Rust `tinyasr` 0.1.0, ediția 2024, `crate-type = ["rlib", "staticlib"]`,
  funcțiile `std` (implicit) și `c-api`, **zero dependențe**.
  Compilare nativă: `cargo build --release --features c-api` →
  `libtinyasr.a`, anteturile `include/tinyasr.h`, `include/tinylid.h`.
- Nucleele SIMD: ARM i8mm/dotprod/NEON, x86_64 AVX-512 VNNI/AVX-VNNI/AVX2/AVX,
  WASM SIMD128. Doar CPU.
- Modele pe Hugging Face `TelegramMessenger/TinyASR`: `models/*.tzf.gz`
  (38 de pachete), `tinylid.bin.gz` (~4 MiB, 78 de limbi), `tinypar.tpar.gz`
  (~700 KB), `silero_vad.onnx.gz`. Punctele de control float32 de sub
  `checkpoints/float32/` nu trebuie descărcate niciodată de utilizatorii finali.
- Persană: FLEURS WER/CER 5.5/1.9, Common Voice 17 11.7/3.1 (benchmark din
  amonte, pachet de 34.2 MiB). Engleză: 7.8/3.4 FLEURS, 13.5/6.6 CV17.
  Acestea sunt numere din amonte, nu măsurătorile noastre.
- Există un pachet `en-fa`, astfel încât instalarea implicită
  persană+engleză poate fi o singură descărcare de ~35 MiB în loc de două pachete.
- Licență: GPL-3.0-or-later pentru bibliotecă și modele; proiectul din amonte
  cere explicit distribuitorilor să publice sursa aplicației. Silero VAD este
  MIT; datele de antrenare YODAS v3 sunt CC BY 3.0 (atribuire necesară).

## Ce face acest proiect diferit

1. TinyASR mai întâi în loc de Whisper: un pachet de ~35 MiB acoperă fa+en,
   față de descărcări Whisper de 148 MB–1.6 GB în referințe.
2. Fără cloud, fără cont, fără cheie API, fără telemetrie — deloc, nu ca mod.
3. Persană/engleză de prim rang: interfață RTL, dictare mixtă fa/en, dicționar fa.
4. IME Android real (InputMethodService) și un design iOS conform
   (extensiile de tastatură nu au acces la microfon; înregistrarea are loc în
   aplicația gazdă, textul este inserat de extensie prin App Group).
5. GPL-3.0-or-later pentru întregul produs, în acord cu obligațiile TinyASR,
   în loc să pretindă o licență permisivă.

## Întrebări deschise de validat prin construire (nu presupuse)

- Suprafața exactă a API-ului Rust al `tinyasr` 0.1.0 (tipul sesiunii în flux,
  formatul audio: rată de eșantionare/canale așteptate, modelul de fire,
  anularea).
- Dacă crate-ul este publicat pe crates.io sau trebuie să fie o dependență git
  fixată; fixare prin commit în ambele cazuri.
- Încărcarea fișierului model: încărcare în flux `.tzf.gz` față de `.tzf` decomprimat.
- Comportamentul pe Linux ARM64, Windows ARM64, macOS Intel (rezerve SIMD).
- Limitele de memorie ale extensiei de tastatură iOS față de ~46 MB RAM ai
  modelului: modelul probabil nu poate trăi în extensie; trebuie să trăiască
  în aplicația gazdă.

## Nume

Numele de lucru inițial „VoxType” intră în coliziune cu cel puțin trei
proiecte publice de tastare vocală (zkwi/VoxType, melody0709/VoxType,
prskid1000/voxtype). Proiectul a fost redenumit **AvaType** (آواتایپ) pe
2026-12-28.

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._
