# Raport de inginerie — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Starea onestă a AvaType 0.2.0 (nelansat). Etichete de dovezi:
compilat / unitar / integrare / emulator / fizic.

## Implementat

- **Cercetarea** Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text
  și TinyASR cu licențe (`docs/en/research.md`). Numele schimbat din
  VoxType (în coliziune cu ≥3 proiecte) în AvaType.
- **Nucleul Rust** (`avatype-core`): manifest de modele fixat, descărcări
  atomice ale modelelor, reluabile și verificate prin SHA-256 (+ instalare
  manuală offline, gestionare proxy/NO_PROXY), ajutoare pentru canalul audio,
  normalizarea textului fa/en, dicționar personalizat cu polarizarea
  recunoașterii, setări/istoric locale, trăsătura `AsrEngine` + implementarea
  TinyASR cu sesiuni în flux și detectarea limbii.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto),
  `doctor`. Binar de 4.1 MB.
- **Desktop** (Tauri 2 + React/TS, fa RTL + en): captură microfon (cpal),
  dictare în flux cu parțiale în timp real, identificarea automată a limbii,
  inserare cu rezervă prin clipboard, zonă de notificare (tray), scurtătură
  globală Alt+Space, control de la distanță cu instanță unică
  `--toggle`/`--cancel` pentru Wayland, istoric.
- **Android** (Kotlin): aplicație cu descărcarea modelului și dictare,
  tastatură vocală IME reală care confirmă textul în orice câmp, prin FFI JNI.
- **iOS** (SwiftUI + extensie UIKit): aplicația gazdă înregistrează și
  transcrie; extensia de tastatură inserează prin App Group (extensiile nu au
  acces la microfon — documentat, nu ocolit).
- **FFI** (`avatype-ffi`): ABI C + legături JNI peste nucleu.
- **CI/CD:** CI (fmt/clippy/teste pe Linux/Windows/macOS, compilarea
  frontendului, validarea manifestului), pachete desktop (AppImage/DEB/RPM,
  MSI/NSIS, DMG), mobil (APK/AAB prin cargo-ndk, simulator iOS),
  lansări etichetate cu SHA256SUMS, fluxuri de lucru pentru calitatea codului
  și securitate, dependabot, șabloane pentru probleme/PR.
- **Documentație:** README bilingv, cercetare, arhitectură, validare,
  platforme, confidențialitate, depanare; CONTRIBUTING, SECURITY,
  CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Testat efectiv

| Test | Dovadă |
|---|---|
| Transcriere TinyASR fa/en, LID, flux, marcaje temporale | integrare, Linux x86_64, vorbire sintetică Piper, perfect cuvânt cu cuvânt |
| Sumele de control ale manifestului de modele față de descărcările reale | integrare |
| Reluarea descărcării (Range), reîncercarea la citire scurtă, respingerea sumei de control, instalarea atomică | unitar (server HTTP local) |
| Audio mono/reeșantionare/buffer inelar/tăcere, dicționar/spațiere/RTL text, dus-întors stocare | unitar (8 teste de nucleu) |
| Suita de teste din amonte TinyASR | unitar (32 de teste) |
| CLI cap-coadă: instalare → doctor → transcriere fa/en auto | integrare, Linux |
| Compilarea frontendului desktop (tsc + vite) | compilat |
| `cargo check` pentru învelișul Rust desktop + binar de lansare (21 MB) | compilat, Linux |
| Crate FFI cu funcția JNI | compilat, Linux |
| Valabilitatea YAML a fluxurilor de lucru | analizat |

## Performanță măsurată (această mașină: VM Linux x86_64, 4 vCPU)

- fa 8.19 s: trecere fișier 318 ms (RTF 0.039); CLI cap-coadă 0.78–1.17 s
  timp de perete, inclusiv pornirea procesului + încărcarea modelului; RSS maxim 96 MB.
- en 6.80 s: trecere fișier 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF în rafală în flux 0.30–0.39 cu 20–23 de parțiale per clip.
- LID ~105–114 ms, p ≈ 0.95 pentru ambele limbi.
- Descărcarea pachetului de model 36.6 MB; instalat 41 MB; încărcare 0.3–0.9 s.
- Repetă cu `benchmarks/run.sh`.

Avertisment: vorbire TTS sintetică curată. Acuratețea cu microfon real,
mediile zgomotoase, înregistrările lungi și termica telefoanelor sunt nemăsurate.

## Încă neverificat / incomplet

- **Împingerea pe GitHub:** depozitul `4rsh14/avatype` există, dar
  conectorul GitHub Muse are în prezent acces doar pentru citire (403 la
  scriere); nimic nu este împins încă, deci CI nu a rulat niciodată. Prima
  împingere va fi adevărata poartă de compilare pentru Windows/macOS/Android/iOS.
- **Android:** necompilat local (fără SDK/NDK în mediul de dezvoltare);
  Kotlin + Gradle + JNI sunt scrise pe baza API-urilor documentate. Testarea
  pe emulator și fizică (Galaxy A52s) este în așteptare.
- **iOS:** necompilat local (fără Xcode); compilarea nesemnată pentru
  simulator este în CI. IPA semnat necesită secrete de semnare.
- **Utilizarea reală desktop:** captura microfonului, scurtătura globală și
  inserarea textului au nevoie de testare fizică pe Arch/Wayland, Windows și
  macOS. Fereastra de suprapunere și setările per aplicație nu sunt încă
  construite; interfața de setări este minimă (limbă + istoric).
- **Descărcarea modelului prin HTTPS real** nu a fost exercitată din
  sandboxul de dezvoltare (proxyul de ieșire respinge clientul HTTP); aceeași
  cale de cod este acoperită de testele de reluare cu server local și de
  instalările cu fișiere preîncărcate.
- **Fixarea reviziei HF:** manifestul fixează sumele de control și revizia
  `main`; fixează la un SHA de commit înainte de prima lansare.
- Identitatea vizuală este o pictogramă substituent generată; încă fără capturi de ecran.
- Fără publicare în magazine (Play/App Store) — prin design, necesită
  autorizare explicită și credențiale.

## Obligații de licențiere

- Întregul produs GPL-3.0-or-later (codul + modelele TinyASR o cer).
- Sursa TinyASR inclusă în depozit este nemodificată, cu excepția câmpurilor
  de împachetare; `crates/tinyasr/VENDORED.md` înregistrează commitul fixat.
  Crates.io `tinyasr` 0.1.0 este API v9, de aceea includerea API v10 în depozit.
- NOTICE poartă atribuirea Silero VAD (MIT) și YODAS v3 (CC BY 3.0).
  Licențele dependențelor sunt verificate în fluxul de lucru de securitate;
  ieșirea `cargo license` ar trebui revizuită la fiecare lansare.

_Această traducere este inițială/automată; îmbunătățirile sunt binevenite._

---

> **AvaType 0.2.0 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** 73 language codes across 38 model packs,
> 36.6-46.3 MB per pack download. Desktop dictation is streaming;
> mobile dictation is batch mode (record, then transcribe) with
> voice-dictation keyboards, not full QWERTY keyboards. iOS keyboard
> extensions cannot access the microphone (Apple restriction):
> record in the app, insert from the keyboard. Recognition quality
> is not claimed to be equal for all 73 languages; measured evidence
> covers Persian/English synthetic speech. Without signing secrets,
> Android artifacts are unsigned/debug, iOS is a labelled simulator
> build only, and desktop bundles are unsigned/unnotarized. Nothing
> is published to Google Play or the App Store. The icon is a
> generated placeholder; there are no screenshots yet.
