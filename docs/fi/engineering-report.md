# Tekninen raportti — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

AvaType 0.2.0:n rehellinen tila (julkaisematon). Näyttömerkinnät: käännetty / yksikkö / integraatio / emulaattori / fyysinen.

## Toteutettu

- **Tutkimus** Voquillista, Handysta, OpenWhispristä, JDrechsler/speech-to-textistä ja TinyASR:stä lisensseineen (`docs/en/research.md`). Nimi vaihdettiin VoxTypestä (törmäsi ≥3 projektiin) AvaTypeksi.
- **Rust-ydin** (`avatype-core`): kiinnitetty mallimanifesti, jatkettavat SHA-256-varmennetut atomiset mallilataukset (+ manuaalinen offline-asennus, välityspalvelin/NO_PROXY-käsittely), ääniputken apurit, fa/en-tekstin normalisointi, mukautettu sanakirja tunnistusvinoumalla, paikalliset asetukset/historia, `AsrEngine`-piirre + TinyASR-toteutus suoratoistoistunnoilla ja kielentunnistuksella.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4,1 MB:n binääri.
- **Työpöytä** (Tauri 2 + React/TS, fa RTL + en): mikrofonikaappaus (cpal), suoratoistosanelu reaaliaikaisilla osittaisilla tuloksilla, automaattinen kielentunnistus, lisäys leikepöytävaralla, ilmoitusalue, Alt+Space-yleinen pikanäppäin, `--toggle`/`--cancel` yhden instanssin etäohjaus Waylandille, historia.
- **Android** (Kotlin): sovellus mallin latauksella ja sanelulla, oikea IME-ääninäppäimistö, joka vahvistaa tekstin mihin tahansa kenttään, JNI FFI:n yli.
- **iOS** (SwiftUI + UIKit-laajennus): sisältävä sovellus nauhoittaa ja litteroi; näppäimistölaajennus lisää App Groupin kautta (laajennuksilla ei ole mikrofonioikeutta — dokumentoitu, ei kierretty).
- **FFI** (`avatype-ffi`): C ABI + JNI-sidokset ytimen päällä.
- **CI/CD:** CI (fmt/clippy/testit Linuxilla/Windowsilla/macOSilla, käyttöliittymän rakennus, manifestin validointi), työpöytäpaketit (AppImage/DEB/RPM, MSI/NSIS, DMG), mobiili (APK/AAB cargo-ndk:n kautta, iOS-simulaattori), merkityt julkaisut SHA256SUMS-tiedostoilla, koodinlaatu- ja tietoturvatyönkulut, dependabot, issue/PR-mallit.
- **Dokumentaatio:** kaksikielinen README, tutkimus, arkkitehtuuri, validointi, alustat, yksityisyys, vianmääritys; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Oikeasti testattu

| Testi | Näyttö |
|---|---|
| TinyASR fa/en-litterointi, LID, suoratoisto, aikaleimat | integraatio, Linux x86_64, synteettinen Piper-puhe, sanantarkka |
| Mallimanifestin tarkistussummat vs. oikeat lataukset | integraatio |
| Latauksen jatkaminen (Range), lyhyen luvun uudelleenyritys, tarkistussumman hylkäys, atominen asennus | yksikkö (paikallinen HTTP-palvelin) |
| Äänen mono/uudelleennäytteistys/rengaspuskuri/hiljaisuus, tekstisanakirja/välitys/RTL, tallennuksen edestakainen matka | yksikkö (8 ydintestiä) |
| TinyASR:n ylävirran testisarja | yksikkö (32 testiä) |
| CLI päästä päähän: asenna → doctor → litteroi fa/en auto | integraatio, Linux |
| Työpöydän käyttöliittymän rakennus (tsc + vite) | käännetty |
| Työpöydän Rust-kuori `cargo check` + julkaisubinääri (21 MB) | käännetty, Linux |
| FFI-crate JNI-ominaisuudella | käännetty, Linux |
| Työnkulun YAML:n kelvollisuus | jäsennetty |

## Mitattu suorituskyky (tämä kone: Linux x86_64 VM, 4 vCPU)

- fa 8,19 s: tiedostovaihe 318 ms (RTF 0,039); CLI päästä päähän 0,78–1,17 s seinäkelloaikaa prosessin käynnistys + mallin lataus mukaan lukien; maksimi-RSS 96 MB.
- en 6,80 s: tiedostovaihe 383 ms (RTF 0,056); CLI 0,63–0,67 s; RSS ~91 MB.
- Suoratoistopurskeen RTF 0,30–0,39, 20–23 osittaista tulosta klippiä kohden.
- LID ~105–114 ms, p ≈ 0,95 molemmilla kielillä.
- Mallipaketin lataus 36,6 MB; asennettuna 41 MB; lataus 0,3–0,9 s.
- Toista komennolla `benchmarks/run.sh`.

Varaus: synteettinen puhdas TTS-puhe. Oikean mikrofonin tarkkuus, meluisat ympäristöt, pitkät tallenteet ja puhelimen lämpötilat ovat mittaamatta.

## Ei vielä varmennettu / keskeneräinen

- **GitHub-työntö:** repositorio `4rsh14/avatype` on olemassa, mutta Musen GitHub-liittimellä on tällä hetkellä vain lukuoikeus (403 kirjoituksessa); mitään ei ole vielä työnnetty, joten CI ei ole koskaan ajanut. Ensimmäinen työntö on oikea käännösportti Windowsille/macOSille/Androidille/iOSille.
- **Android:** ei käännetty paikallisesti (ei SDK:ta/NDK:ta kehitysympäristössä); Kotlin + Gradle + JNI on kirjoitettu dokumentoituja API:ita vasten. Emulaattori- ja fyysinen (Galaxy A52s) testaus odottaa.
- **iOS:** ei käännetty paikallisesti (ei Xcodea); allekirjoittamaton simulaattorirakennus on CI:ssä. Allekirjoitettu IPA vaatii allekirjoitussalaisuudet.
- **Työpöydän oikea käyttö:** mikrofonikaappaus, yleinen pikanäppäin ja tekstin lisäys tarvitsevat fyysistä testausta Arch/Waylandilla, Windowsilla ja macOSilla. Peittoikkunaa ja sovelluskohtaisia asetuksia ei ole vielä rakennettu; asetuskäyttöliittymä on minimaalinen (kieli + historia).
- **Mallin latausta oikean HTTPS:n yli** ei harjoitettu kehityshiekkalaatikosta (poistumisvälityspalvelin hylkää HTTP-asiakkaan); sama koodipolku katetaan paikallisen palvelimen jatkamistesteillä ja siemennettyjen tiedostojen asennuksilla.
- **HF-revision kiinnitys:** manifesti kiinnittää tarkistussummat ja `main`-revision; kiinnitä commit-SHA:han ennen ensimmäistä julkaisua.
- Brändäys on generoitu paikkamerkkikuvake; ei vielä kuvakaappauksia.
- Ei kauppa-julkaisua (Play/App Store) — suunnittelultaan, vaatii nimenomaisen valtuutuksen ja valtuudet.

## Lisenssivelvoitteet

- Koko tuote GPL-3.0-or-later (TinyASR-koodi + mallit vaativat sen).
- Sisällytetty TinyASR-lähdekoodi on muokkaamaton paketointikenttiä lukuun ottamatta; `crates/tinyasr/VENDORED.md` kirjaa kiinnitetyn commitin. Crates.io:n `tinyasr` 0.1.0 on API v9, siksi API v10 sisällytetään.
- NOTICE sisältää Silero VAD:n (MIT) ja YODAS v3:n (CC BY 3.0) tekijämaininnat. Riippuvuuslisenssit tarkistetaan tietoturvatyönkulussa; `cargo license` -tuloste tulisi tarkistaa julkaisua kohden.

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._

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
