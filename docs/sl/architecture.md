# Arhitektura (zapis odločitve, 2026-12-28)

## Odločitev

- **Skupno jedro v Rustu** (`crates/`): abstrakcija ASR nad TinyASR, upravljalnik modelov, zvočni cevovod (ponovno vzorčenje/mono/krožni medpomnilnik), VAD/konec izjave, naknadna obdelava besedila (slovar, razmiki ločil fa/en), shranjevanje (nastavitve/zgodovina, samo lokalno), lastnosti platform.
- **Namizna + mobilna lupina: Tauri 2** z enim vmesnikom React + TypeScript (fa/en, RTL). Tauri daje majhne namestitvene programe (sistemski WebView), sistemsko vrstico, vtičnike za globalne bližnjice, samodejni zagon in odložišče na namizju ter cilja Android/iOS iz iste kodne baze.
- **Izvorni mostovi, kjer Tauri ne more**:
  - Android: tipkovnica Kotlin `InputMethodService` + storitev v ospredju, ki kliče jedro Rust prek vezav v slogu JNI/UniFFI.
  - iOS: vsebujoča aplikacija Swift snema (mikrofon), razširitev tipkovnice samo vstavi besedilo, deljeno prek App Group. Brez poskusa obhoda dokumentiranega pomanjkanja dostopa do mikrofona v razširitvah tipkovnice.
  - Linux Wayland: aplikacije ne morejo registrirati globalnih bližnjic; aplikacija izpostavi daljinsko upravljanje CLI (`--toggle`, `--cancel`, v slogu Handy), tako da uporabniki nanj vežejo bližnjico skladalnika (Hyprland/KDE/GNOME). X11 uporablja vtičnik za globalne bližnjice. Vstavljanje besedila: odložišče + sintetično lepljenje, kjer je dovoljeno, rezervna možnost samo odložišče, vedno dokumentirano za vsako sejo.
- **Upravljalnik modelov**: manifest z različicami (`models/manifest.json`) s pripeto revizijo Hugging Face, velikostjo in SHA-256 za vsak paket, prenos z možnostjo nadaljevanja, atomarna namestitev (prenos → preverjanje → preimenovanje), preklic, ročna/namestitev brez povezave. Privzeti paket: `en-fa`. Samo izvajalni paketi `.tzf.gz`, nikoli kontrolne točke float32.
- **Licenca**: GPL-3.0-or-later za celoten izdelek (koda+modeli TinyASR). NOTICE nosi navedbo TinyASR, Silero VAD (MIT) in YODAS v3 (CC BY 3.0).

## Zakaj ne alternative

- Electron (OpenWhispr): odtis nasprotuje lahkemu cilju.
- Ločene izvorne aplikacije za vsako platformo: pet kodnih baz, brez skupnega jedra.
- Whisper.cpp: velikosti modelov (≥148 MB) in šibkejša perzijska zgodba od namenskega paketa fa 34 MiB; ostaja mogoč za abstrakcijo ASR.

## Pravila poštenosti glede platform

- »Podprto« pomeni: prava vstopna točka + testirana integracija, označeno kot compiled / unit-tested / integration-tested / emulator / physical device.
- IPA za iOS samo s podpisnimi poverilnicami; sicer arhiv za simulator/nepodpisan, označen kot tak.
- Omejitve vstavljanja in bližnjic v Waylandu so dokumentirane, ne skrite.

## Vrstni red gradnje

1. Validirajte TinyASR: zgradite na Linuxu x86_64, prepišite vzorce fa+en, izmerite RAM/zakasnitev/RTF.
2. Jedro Rust + upravljalnik modelov + dokaz narekovanja CLI.
3. Namizje Tauri (najprej Linux: Arch je sistem vzdrževalca).
4. Aplikacija za Android + IME.
5. Aplikacija za iOS + razširitev tipkovnice.
6. Matrika CI, pakiranje, avtomatizacija izdaj, dokumentacija fa/en skozi vse.

---
_Ta prevod je začetni/strojni prevod in izboljšave so dobrodošle._
