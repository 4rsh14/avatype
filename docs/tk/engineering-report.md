# Inženerçilik hasabaty — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0-yň dogruçyl ýagdaýy (çykarylmadyk). Subutnama bellikleri: kompilirlenen / birlik / integrasiýa / emulýator / fiziki.

## Amala aşyryldy

- Ygtyýarnamalar bilen Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text we TinyASR **barlagy** ([research.md](research.md)). At VoxType-dan (≥3 taslama bilen çaknyşyk) AvaType-a üýtgedildi.
- **Rust özen** (`avatype-core`): berkidilen model manifesti, dowam etdirilýän SHA-256 barlanan atomik model ýüklemeleri (+ el bilen oflaýn gurnama, proksi/NO_PROXY işleme), ses turba geçirijisi kömekçileri, fa/en tekst kadalaşdyrmasy, tanama ýykgynlygy bilen ýörite sözlük, ýerli sazlamalar/taryh, `AsrEngine` häsiýeti + akym sessiýalary we dil kesgitleme bilen TinyASR amala aşyrylyşy.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB ikilik.
- **Iş stoly** (Tauri 2 + React/TS, fa RTL + en): mikrofon tutma (cpal), janly bölekler bilen akym diktirme, awto dil kesgitleme, alyş-çalyş buferi ätiýaçlygy bilen goýma, treý, Alt+Space global gysga ýol, Wayland üçin `--toggle`/`--cancel` ýeke nusga uzak dolandyryşy, taryh.
- **Android** (Kotlin): model ýükleme we diktirme bilen programma, islendik meýdana tekst girizýän hakyky IME ses klawiaturasy, JNI FFI üstünde.
- **iOS** (SwiftUI + UIKit giňeltmesi): saklaýjy programmasy ýazýar we göçürýär; klawiatura giňeltmesi App Group arkaly goýýar (giňeltmelerde mikrofon girişi ýok — resminamalaşdyrylan, aýlanyp geçilmedik).
- **FFI** (`avatype-ffi`): özen üstünde C ABI + JNI baglanyşyklary.
- **CI/CD:** CI (Linux/Windows/macOS-da fmt/clippy/synaglar, öň ujy gurluşy, manifest barlagy), iş stoly paketleri (AppImage/DEB/RPM, MSI/NSIS, DMG), mobil (cargo-ndk arkaly APK/AAB, iOS simulator), SHA256SUMS bilen belliklenen çykaryşlar, kod hili we howpsuzlyk iş akymlary, dependabot, mesele/PR şablonlary.
- **Resminamalar:** iki dilli README, barlag, arhitektura, barlag, platformalar, gizlinlik, näsazlyk düzetme; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Hakykatdan synag edildi

| Synag | Subutnama |
|---|---|
| TinyASR fa/en göçürme, LID, akym, wagt bellikleri | integrasiýa, Linux x86_64, emeli Piper gepleşigi, sözme-söz kämil |
| Hakyky ýüklemelere garşy model manifest barlag jemleri | integrasiýa |
| Ýükleme dowamy (Range), gysga okama gaýtadan synanyşyk, barlag jemi ret etme, atomik gurnama | birlik (ýerli HTTP serweri) |
| Ses mono/gaýtadan nusgalama/halka buferi/ümsümlik, tekst sözlügi/aralyk/RTL, saklama aýlaw syýahaty | birlik (8 özen synagy) |
| TinyASR ýokary akym synag toplumy | birlik (32 synag) |
| CLI başdan aýaga: gurnama → doctor → fa/en auto göçürme | integrasiýa, Linux |
| Iş stoly öň ujy gurluşy (tsc + vite) | kompilirlenen |
| Iş stoly Rust gabygy `cargo check` + çykaryş ikiligi (21 MB) | kompilirlenen, Linux |
| JNI aýratynlygy bilen FFI kreýti | kompilirlenen, Linux |
| Iş akymy YAML dogrulygy | seljerilen |

## Ölçelen öndürijilik (bu maşyn: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: faýl geçişi 318 ms (RTF 0.039); CLI başdan aýaga proses başlama + model ýükleme bilen 0.78–1.17 s diwar; iň ýokary RSS 96 MB.
- en 6.80 s: faýl geçişi 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- Klip başyna 20–23 bölek bilen akym partlama RTF 0.30–0.39.
- LID ~105–114 ms, iki dilde-de p ≈ 0.95.
- Model paket ýüklemesi 36.6 MB; gurnalan 41 MB; ýükleme 0.3–0.9 s.
- `benchmarks/run.sh` bilen gaýtalaň.

Duýduryş: emeli arassa TTS gepleşigi. Hakyky mikrofon takyklygy, galmagally gurşawlar, uzyn ýazgylar we telefon gyzgynlygy ölçelmedik.

## Heniz barlanmadyk / doly däl

- **GitHub itekleme:** repozitoriýa `4rsh14/avatype` bar, ýöne Muse GitHub birikdirijisi häzir diňe okama girişine eýe (ýazmada 403); heniz hiç zat iteklenmedi, şonuň üçin CI hiç haçan işlemedi. Ilkinji itekleme Windows/macOS/Android/iOS üçin hakyky kompilirleme derwezesi bolar.
- **Android:** ýerli kompilirlenmedi (ösüş gurşawynda SDK/NDK ýok); Kotlin + Gradle + JNI resminamalaşdyrylan API-lara garşy ýazyldy. Emulýator we fiziki (Galaxy A52s) synagy garaşýar.
- **iOS:** ýerli kompilirlenmedi (Xcode ýok); gol çekilmedik simulator gurluşy CI-da. Gol çekilen IPA gol çekme syrlaryny talap edýär.
- **Iş stoly hakyky ulanyş:** mikrofon tutma, global gysga ýol we tekst goýma Arch/Wayland, Windows we macOS-da fiziki synagy talap edýär. Üst penjire we programma boýunça sazlamalar heniz gurulmady; sazlamalar UI-sy iň az (dil + taryh).
- **Hakyky HTTPS üstünden model ýüklemesi** ösüş gum gutusyndan synalmady (çykyş proksisi HTTP müşderisini ret edýär); şol bir kod ýoly ýerli serwer dowam synaglary we tohum faýl gurnamalary bilen ýapylýar.
- **HF rewiziya berkidilişi:** manifest barlag jemlerini we `main` rewiziyasyny berkidýär; ilkinji çykaryşdan öň commit SHA-a berkidiň.
- Marka döredilen ýer tutujy nyşan; heniz ekran suratlary ýok.
- Dükan çap etmegi ýok (Play/App Store) — dizaýn boýunça, açyk rugsat we maglumatlar gerek.

## Ygtyýarnama borçlary

- Bütin önüm GPL-3.0-or-later (TinyASR kod + modeller ony talap edýär).
- Içine alnan TinyASR çeşmesi paketleme meýdanlaryndan başga üýtgedilmedik; `crates/tinyasr/VENDORED.md` berkidilen commit-i ýazýar. Crates.io `tinyasr` 0.1.0 API v9, şonuň üçin API v10-y içine alma.
- NOTICE Silero VAD (MIT) we YODAS v3 (CC BY 3.0) salgylanmasyny göterýär. Garaşlylyk ygtyýarnamalary howpsuzlyk iş akymynda barlanýar; `cargo license` çykyşy çykaryş başyna gözden geçirilmelidir.

_Bu ilkin/maşyn terjimesidir; gowulandyrmalar hoş garşylanýar._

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
