# TinyASR:n validointi (2026-12-28, Linux x86_64 VM, 4 vCPU)

Moottori: dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b`, crate `tinyasr` 0.1.0, API-versio 10, nolla riippuvuutta, edition 2024. Rakennettu rustc 1.101.0:lla: `cargo build --release --features c-api` 29,5 s:ssa, `libtinyasr.a` 29 MB. Käytetty myös suoraan Rust-polku-riippuvuutena.

## API lähdekoodista varmennettuna

- Ääni: mono f32 [-1,1] 16 kHz:llä (`SAMPLE_RATE`).
- `Models::load_file(asr.tzf, silero_vad.onnx)` suoratoistaa .tzf:n levyltä; `Models::load(Files{asr, vad})` tavuista. Isännän on gunzipattava `.tzf.gz`.
- Tarkalleen yksi kieli tunnistusta kohden (`Session::new(&models, "fa", opts)`, `Transcription::new(&models, lang, beam)`); valitse tinylidillä (`lid::Model::detect(audio, &models.langs())`), kun tuntematon.
- `Session::push(&[f32]) -> Vec<Event>` (Commit/Replace/Partial/Eou), `finish()`. `Transcription` on `Vec<Word>`-palojen iteraattori.
- `Word { text, start, end, join }` — välimerkit mukana, aikaleimat sekunteina.
- `set_threads(n)`, `set_context_phrases(&[&str], score)` (sanakirjan vinouma), `set_para(tinypar)` kappaleille, `Options { beam, low_cpu, .. }`.
- Suoratoistopala 320 ms en-fa:lle. `langs()` = ["en", "fa"].

## Mitattu (synteettinen puhdas puhe: Piper fa_IR-ganji / en_US-lessac)

| | Persia 8,19 s | Englanti 6,80 s |
|---|---|---|
| LID | fa, p=0,955, 114 ms | en, p=0,952, 105 ms |
| Tiedostovaihe, 4 säiettä | 318 ms, RTF 0,039 | 383 ms, RTF 0,056 |
| Tiedostovaihe, 1 säie | 362 ms, RTF 0,044 | — |
| Suoratoisto (pursketyöntö) | 3,18 s, RTF 0,39, 23 osittaista | 2,04 s, RTF 0,30, 20 osittaista |
| Mallin lataus | 0,33–0,87 s | |
| RSS latauksen jälkeen | ~50 MB | |
| RSS ASR+LID:n aikana/jälkeen | 79–95 MB | |

Litterointi oli sanantarkka molemmilla näytteillä, mukaan lukien persian ZWNJ (می‌خواهم), välimerkit ja isojen kirjainten käyttö. Varaus: synteettinen TTS-puhe on helpompaa kuin oikean mikrofonin puhe; tarkkuus oikeilla fa/en-tallenteilla ja fyysisellä Android-/työpöytälaitteistolla on vielä mitattava.

RSS on korkeampi kuin ylävirran ~46 MB:n väite, kun VAD + LID + ajonaikapuskurit sisällytetään; varaa ~100 MB:n huippu työpöydällä, mittaa uudelleen Androidilla.

## Mallitiedostot (Hugging Face TelegramMessenger/TinyASR, main, 2026-12-28)

| Tiedosto | Tavua | SHA-256 (gz) |
|---|---|---|
| models/en-fa.tzf.gz | 30,111,631 | 026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411 |
| models/silero_vad.onnx.gz | 1,936,861 | 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13 |
| models/tinylid.bin.gz | 3,877,996 | 40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876 |
| models/tinypar.tpar.gz | 714,826 | cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50 |

Oletusarvoinen fa+en-asennus ≈ 36,6 MB:n lataus yhteensä. Kiinnitä HF-revisio ja nämä tarkistussummat tiedostoon `models/manifest.json`; varmenna uudelleen jokaisessa manifestin päivityksessä.

_Tämä on alustava/konekäännös, ja parannukset ovat tervetulleita._
