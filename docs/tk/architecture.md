# Arhitektura (karar ýazgysy, 2026-12-28)

## Karar

- **Paýlaşylan Rust özen** (`crates/`): TinyASR üstünde ASR abstrakasiýasy, model dolandyryjy, ses turba geçirijisi (gaýtadan nusgalama/mono/halka buferi), VAD/gepleşik soňy, tekst soňky işleme (sözlük, fa/en dyngy aralygy), saklama (sazlamalar/taryh, diňe ýerli), platforma häsiýetleri.
- **Iş stoly + mobil gabyk: Tauri 2** bir React + TypeScript UI bilen (fa/en, RTL). Tauri kiçi gurnaýjylar (ulgam WebView), treý, global gysga ýol, awtomatik başlama we alyş-çalyş buferi goşundylaryny iş stolynda, şol bir kod bazasyndan Android/iOS maksatlaryny berýär.
- **Tauri baryp bilmeýän ýerinde ýerli köprüler**:
  - Android: Kotlin `InputMethodService` klawiaturasy + öň hatar hyzmaty, JNI/UniFFI görnüşli baglanyşyklar arkaly Rust özenini çagyrýar.
  - iOS: Swift saklaýjy programmasy ýazýar (mikrofon), klawiatura giňeltmesi diňe App Group arkaly paýlaşylan teksti goýýar. Klawiatura giňeltmelerinde mikrofon girişiniň resminamalaşdyrylan ýoklugyny aýlanyp geçmek synanyşygy ýok.
  - Linux Wayland: global gysga ýollary programmalar hasaba alyp bilmeýär; programma CLI uzak dolandyryşyny (`--toggle`, `--cancel`, Handy görnüşli) görkezýär, şonuň üçin ulanyjylar kompozitor gysga ýoluny (Hyprland/KDE/GNOME) oňa baglaýar. X11 global gysga ýol goşundysyny ulanýar. Tekst goýma: rugsat berilýän ýerinde alyş-çalyş buferi + emeli ýelme, diňe alyş-çalyş buferi ätiýaçlygy, hemişe sessiýa boýunça resminamalaşdyrylan.
- **Model dolandyryjy**: wersiýalaşdyrylan manifest (`models/manifest.json`) berkidilen Hugging Face rewiziyasy, paket başyna ululyk we SHA-256, dowam etdirilýän ýükleme, atomik gurnama (ýükle → barla → adyny üýtget), ýatyrmak, el bilen/oflaýn gurnama. Deslapky paket: `en-fa`. Diňe `.tzf.gz` iş wagty paketleri, hiç haçan float32 barlag nokatlary däl.
- **Ygtyýarnama**: bütin önüm üçin GPL-3.0-or-later (TinyASR kod+modeller). NOTICE TinyASR, Silero VAD (MIT) we YODAS v3 (CC BY 3.0) salgylanmasyny göterýär.

## Näme üçin beýleki wariantlar däl

- Electron (OpenWhispr): yzy ýeňil maksada garşy.
- Platforma başyna aýratyn ýerli programmalar: bäş kod bazasy, paýlaşylan özen ýok.
- Whisper.cpp: model ululyklary (≥148 MB) we ýörite 34 MiB fa paketinden gowşak pars hekaýasy; ASR abstrakasiýasynyň aňyrsynda mümkin saklandy.

## Platforma dogruçyllyk düzgünleri

- "Goldanýar" diýmek: hakyky giriş nokady + synag edilen integrasiýa, kompilirlenen / birlik synag edilen / integrasiýa synag edilen / emulýator / fiziki enjam bellikli.
- iOS IPA diňe gol çekme maglumatlary bilen; bolmasa simulator/gol çekilmedik arhiw, şeýle bellikli.
- Wayland goýma we gysga ýol çäklendirmeleri resminamalaşdyrylan, gizlenmedik.

## Gurluş tertibi

1. TinyASR-i barla: Linux x86_64-da gur, fa+en nusgalaryny göçür, RAM/gijikme/RTF ölçä.
2. Rust özen + model dolandyryjy + CLI diktirme subutnamasy.
3. Tauri iş stoly (Linux ilki: Arch saklaýjynyň ulgamy).
4. Android programmasy + IME.
5. iOS programmasy + klawiatura giňeltmesi.
6. CI matrisasy, paketleme, çykaryş awtomatlaşdyrmasy, bütin dowamynda fa/en resminamalary.

_Bu ilkin/maşyn terjimesidir; gowulandyrmalar hoş garşylanýar._
