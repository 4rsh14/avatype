# Uppbygging (ákvörðunarskrá, 2026-12-28)

## Ákvörðun

- **Sameiginlegur Rust-kjarni** (`crates/`): ASR-útdráttur yfir TinyASR, líkanastjóri, hljóðleiðsla (endursýnataka/einhljóma/hringbiðminni), VAD/lok tals, textavinnsla eftir á (orðabók, fa/en-bilsetning greinarmerkja), geymsla (stillingar/ferill, aðeins staðbundið), kerfisviðmót (platform traits).
- **Skjáborðs- og farsímaskel: Tauri 2** með einu React + TypeScript viðmóti (fa/en, RTL). Tauri gefur litla uppsetningarpakka (kerfis-WebView), bakka, almenna flýtivísa, sjálfræsingu og klippiborðsviðbætur á skjáborði, og Android/iOS-mörk úr sama kóðagrunni.
- **Innbyggðar brýr þar sem Tauri nær ekki til**:
  - Android: Kotlin `InputMethodService` lyklaborð + forgrunnsþjónusta, sem kallar á Rust-kjarnann í gegnum JNI/UniFFI-líkar tengingar.
  - iOS: Swift-aðalforrit tekur upp (hljóðnemi), lyklaborðsviðbót setur aðeins inn texta sem deilt er í gegnum App Group. Engin tilraun til að sniðganga skráðan skort á aðgangi að hljóðnema í lyklaborðsviðbótum.
  - Linux Wayland: forrit geta ekki skráð almenna flýtivísa; forritið býður upp á CLI-fjarstýringu (`--toggle`, `--cancel`, í stíl Handy) svo notendur geti bundið flýtivís gluggastjórans (Hyprland/KDE/GNOME) við hana. X11 notar viðbótina fyrir almenna flýtivísa. Textainnsetning: klippiborð + tilbúin líming þar sem leyft er, aðeins klippiborð sem varaúrræði, alltaf skráð fyrir hverja lotu.
- **Líkanastjóri**: útgáfustýrt yfirlit (`models/manifest.json`) með fastri endurskoðun á Hugging Face, stærð og SHA-256 fyrir hvern pakka, niðurhal sem hægt er að halda áfram, atómísk uppsetning (sækja → staðfesta → endurnefna), afturköllun, handvirk uppsetning án nets. Sjálfgefinn pakki: `en-fa`. Aðeins `.tzf.gz` keyrslupakkar, aldrei float32-gátpunktar.
- **Leyfi**: GPL-3.0-or-later fyrir alla vöruna (kóði+líkön TinyASR). NOTICE ber heimildatilvísanir fyrir TinyASR, Silero VAD (MIT) og YODAS v3 (CC BY 3.0).

## Af hverju ekki valkostirnir

- Electron (OpenWhispr): fótsporið stangast á við markmiðið um léttleika.
- Aðskilin innbyggð forrit fyrir hvert kerfi: fimm kóðagrunnar, enginn sameiginlegur kjarni.
- Whisper.cpp: líkanastærðir (≥148 MB) og veikari persnesk saga en sérstakur 34 MiB fa-pakki; haldið mögulegu á bak við ASR-útdráttinn.

## Reglur um heiðarleika gagnvart kerfum

- „Stutt“ þýðir: raunverulegur inngangspunktur + prófuð samþætting, merkt sem þýtt / einingaprófað / samþættingarprófað / hermi / raunverulegt tæki.
- iOS IPA aðeins með undirritunarskilríkjum; annars hermi-/óundirritað skjalasafn, merkt sem slíkt.
- Takmörk Wayland-innsetningar og flýtilykla eru skráð, ekki falin.

## Byggingarröð

1. Staðfesta TinyASR: byggja á Linux x86_64, skrifa upp fa+en-sýni, mæla RAM/töf/RTF.
2. Rust-kjarni + líkanastjóri + CLI-uppskriftarsönnun.
3. Tauri-skjáborð (Linux fyrst: Arch er kerfi viðhaldara).
4. Android-forrit + IME.
5. iOS-forrit + lyklaborðsviðbót.
6. CI-fylki, pökkun, sjálfvirkni útgáfa, fa/en-skjöl allan tímann.

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._
