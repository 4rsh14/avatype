# Platforma bellikleri we çäklendirmeler

Synag subutnamasy bellikli: kompilirlenen / birlik / integrasiýa / emulýator / fiziki. Platforma diňe talap edilýän derejede subutnama bilen "goldanýar".

## Linux (x86_64 synag edildi; ARM64 CI arkaly)

- Iş stoly programmasy: Tauri 2 + WebKitGTK. Gurluş garaşlylyklary (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: global gysga ýol (Alt+Space) we emeli ýazuw işleýär.
- Wayland (Hyprland/KDE/GNOME): kompozitorlar global gysga ýollary we emeli girişi dolandyrýar. Kompozitor gysga ýoluny `avatype-desktop --toggle`-a baglaň (ýeke nusga ony işleýän programma iberýär). Tekst goýma alyş-çalyş buferi + ýelmä gaýdyp biler; käbir kompozitorlar ony hem çäklendirýär — göçürme el bilen göçürmek üçin programmada we taryhda görünýän bolup galýar. Bu platforma çäklendirmesi, aýlanyp geçilmän resminamalaşdyrylan.
- Modeller: `~/.local/share/avatype/models/`.

## Windows (x86_64 CI arkaly; ARM64 meýilleşdirilen)

- Global gysga ýol, treý, alyş-çalyş buferi ätiýaçlygy bilen emeli ýazuw.
- Modeller: `%LOCALAPPDATA%\AvaType\models\`.
- CI-dan MSI + NSIS paketleri; gol çekme sazlanýança gol çekilmedik.

## macOS (Apple Silicon + Intel CI arkaly)

- Global gysga ýol, menýu zolagy treýi. Emeli ýazuw Elýeterlilik rugsadyny talap edýär; onsuz alyş-çalyş buferi ätiýaçlygy ulanylýar.
- Mikrofon rugsady ilkinji diktirmede soralýar.
- Modeller: `~/Library/Application Support/AvaType/models/`.
- CI-dan DMG; notarial tassyklama diňe gol çekme syrlary sazlananda.

## Android (ARM64 esasy; armv7 + x86_64 goşulan)

- Ýerli Kotlin programmasy + hakyky IME (`InputMethodService`) Sazlamalar → Diller we giriş → Ekran klawiaturasynda saýlanyp bilýär.
- Mikrofon rugsady gerek; model programma hususy saklawynda saklanýar.
- CI-dan debug APK, çykaryş APK we AAB. Çykaryş gol çekmesi diňe açar ammary syrlary bilen; açyk rugsatsyz Play Store çap etme ýok.

## iOS / iPadOS (ARM64)

- Klawiatura giňeltmelerinde **mikrofon girişi ýok** (Apple düzgüni). AvaType muny aýlanyp geçmeýär: saklaýjy programda ýazyň, enjamda göçüriň, klawiatura giňeltmesi teksti paýlaşylan App Group-dan goýýar. Göçürme/paýlaşma ätiýaçlygy goşulan.
- Klawiatura App Group gowşurmasy üçin "Doly girişe rugsat ber" gerek.
- CI-da gol çekilmedik simulator gurluşlary; gol çekilen IPA diňe gol çekme syrlary bilen. Açyk rugsatsyz App Store çap etme ýok.

_Bu ilkin/maşyn terjimesidir; gowulandyrmalar hoş garşylanýar._
