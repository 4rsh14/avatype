# Athugasemdir um kerfi og takmarkanir

Prófunargögn eru merkt: þýtt / eininga / samþætting / hermi / raunverulegur búnaður. Kerfi er aðeins „stutt“ með gögnum á því stigi sem fullyrt er.

## Linux (x86_64 prófað; ARM64 í gegnum CI)

- Skjáborðsforrit: Tauri 2 + WebKitGTK. Byggingarósjálfstæðir pakkar (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: almennur flýtivísir (Alt+Space) og tilbúin innsláttur virka.
- Wayland (Hyprland/KDE/GNOME): gluggastjórar stjórna almennum flýtivísum og tilbúnu inntaki. Bindu flýtivís gluggastjórans við `avatype-desktop --toggle` (eitt tilvik áframsendir hann til keyrandi forritsins). Textainnsetning getur fallið aftur á klippiborð + límingu; sumir gluggastjórar takmarka jafnvel það — uppskriftin helst sýnileg í forritinu og ferlinum til handvirkrar afritunar. Þetta er takmörkun kerfisins, skráð frekar en sniðgengin.
- Líkön: `~/.local/share/avatype/models/`.

## Windows (x86_64 í gegnum CI; ARM64 fyrirhugað)

- Almennur flýtivísir, bakki, tilbúin innsláttur með klippiborði sem varaúrræði.
- Líkön: `%LOCALAPPDATA%\AvaType\models\`.
- MSI + NSIS pakkar frá CI; óundirritaðir þar til undirritun er stillt.

## macOS (Apple Silicon + Intel í gegnum CI)

- Almennur flýtivísir, bakki á valmyndastikunni. Tilbúin innsláttur krefst aðgengisleyfis (Accessibility); án þess er klippiborð notað sem varaúrræði.
- Leyfi fyrir hljóðnema er beðið um við fyrstu uppskrift.
- Líkön: `~/Library/Application Support/AvaType/models/`.
- DMG frá CI; staðfesting (notarization) aðeins með stilltum undirritunarleyndarmálum.

## Android (ARM64 aðal; armv7 + x86_64 innifalið)

- Innbyggt Kotlin-forrit + raunverulegt IME (`InputMethodService`) sem hægt er að velja í Stillingar → Tungumál og inntak → Lyklaborð á skjá.
- Leyfi fyrir hljóðnema krafist; líkan geymt í einkageymslu forritsins.
- Villuleitar-APK, útgáfu-APK og AAB frá CI. Undirritun útgáfu aðeins með leyndarmálum lykilsafns (keystore); engin útgáfa á Play Store án skýrrar heimildar.

## iOS / iPadOS (ARM64)

- Lyklaborðsviðbætur hafa **engan aðgang að hljóðnema** (regla Apple). AvaType sniðgengur þetta ekki: taktu upp í aðalforritinu, skrifaðu upp á tækinu og lyklaborðsviðbótin setur textann inn úr sameiginlegum App Group. Afritun/deiling sem varaúrræði innifalið.
- Lyklaborðið þarf „Leyfa fullan aðgang“ (Allow Full Access) fyrir App Group-afhendinguna.
- Óundirritaðar hermibyggingar í CI; undirritað IPA aðeins með undirritunarleyndarmálum. Engin útgáfa á App Store án skýrrar heimildar.

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._
