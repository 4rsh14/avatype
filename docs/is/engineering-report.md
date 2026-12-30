# Verkfræðiskýrsla — 2026-12-28

> **Licence update (2026-12-30):** upstream TinyASR relicensed
> to Apache-2.0 on 2026-12-29 and AvaType's own code is
> Apache-2.0 from 0.5.1 (releases ≤0.5.0 were
> GPL-3.0-or-later). Licence statements below describe the
> situation when this report was written; see
> `../en/licensing.md` for the current position.

Heiðarlegt ástand AvaType 0.2.0 (ekki gefið út). Merkingar gagna: þýtt / eininga / samþætting / hermi / raunverulegur búnaður.

## Útfært

- **Rannsókn** á Voquill, Handy, OpenWhispr, JDrechsler/speech-to-text og TinyASR með leyfum (`docs/en/research.md`). Nafni breytt úr VoxType (rakst á ≥3 verkefni) í AvaType.
- **Rust-kjarni** (`avatype-core`): fast yfirlit líkana, atómísk niðurhöl líkana sem hægt er að halda áfram og eru staðfest með SHA-256 (+ handvirk uppsetning án nets, meðhöndlun proxy/NO_PROXY), hjálpartól fyrir hljóðleiðslu, fa/en-textastöðlun, sérsniðin orðabók með hlutdrægni í greiningu, staðbundnar stillingar/ferill, `AsrEngine`-viðmót (trait) + TinyASR-útfærsla með streymislotum og tungumálagreiningu.
- **CLI** (`avatype`): `download-model`, `transcribe` (fa/en/auto), `doctor`. 4.1 MB keyrsluskrá.
- **Skjáborð** (Tauri 2 + React/TS, fa RTL + en): hljóðnemataka (cpal), streymandi uppskrift með bráðabirgðaniðurstöðum í rauntíma, sjálfvirk tungumálagreining, innsetning með klippiborði sem varaúrræði, bakki, Alt+Space almennur flýtivísir, `--toggle`/`--cancel` fjarstýring með einu tilviki fyrir Wayland, ferill.
- **Android** (Kotlin): forrit með niðurhali líkans og uppskrift, raunverulegt IME-tal-lyklaborð sem setur texta inn í hvaða reit sem er, í gegnum JNI FFI.
- **iOS** (SwiftUI + UIKit-viðbót): aðalforrit tekur upp og skrifar upp; lyklaborðsviðbót setur inn í gegnum App Group (viðbætur hafa engan aðgang að hljóðnema — skráð, ekki sniðgengið).
- **FFI** (`avatype-ffi`): C ABI + JNI-tengingar yfir kjarnann.
- **CI/CD:** CI (fmt/clippy/próf á Linux/Windows/macOS, bygging framenda, staðfesting yfirlits), skjáborðspakkar (AppImage/DEB/RPM, MSI/NSIS, DMG), farsímar (APK/AAB í gegnum cargo-ndk, iOS-hermi), merktar útgáfur með SHA256SUMS, vinnuflæði fyrir kóðagæði og öryggi, dependabot, sniðmát fyrir mál/PR.
- **Skjöl:** tvítyngd README, rannsókn, uppbygging, staðfesting, kerfi, friðhelgi, úrræðaleit; CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, CHANGELOG, LICENSE, NOTICE.

## Raunverulega prófað

| Próf | Gögn |
|---|---|
| TinyASR fa/en-uppskrift, LID, streymi, tímasetningar | samþætting, Linux x86_64, tilbúið Piper-tal, orðrétt |
| Gátsummur yfirlits líkana á móti raunverulegum niðurhölum | samþætting |
| Áframhald niðurhals (Range), endurtilraun við stuttan lestur, höfnun gátsummu, atómísk uppsetning | eininga (staðbundinn HTTP-þjónn) |
| Hljóð einhljóma/endursýnataka/hringbiðminni/þögn, textaorðabók/bilsetning/RTL, fram og til baka geymslu | eininga (8 kjarnapróf) |
| Prófasett uppruna TinyASR | eininga (32 próf) |
| CLI heildarpróf: uppsetning → doctor → transcribe fa/en auto | samþætting, Linux |
| Bygging framenda skjáborðs (tsc + vite) | þýtt |
| Rust-skel skjáborðs `cargo check` + útgáfukeyrsluskrá (21 MB) | þýtt, Linux |
| FFI-pakki með JNI-eiginleika | þýtt, Linux |
| Gildi YAML vinnuflæðis | þáttað (parsed) |

## Mæld afköst (þessi vél: Linux x86_64 VM, 4 vCPU)

- fa 8.19 s: skráarumferð 318 ms (RTF 0.039); CLI heildarpróf 0.78–1.17 s veggtími þ.m.t. ræsing ferlis + hleðsla líkans; hámarks-RSS 96 MB.
- en 6.80 s: skráarumferð 383 ms (RTF 0.056); CLI 0.63–0.67 s; RSS ~91 MB.
- RTF streymisskots 0.30–0.39 með 20–23 bráðabirgðaniðurstöðum á klippu.
- LID ~105–114 ms, p ≈ 0.95 bæði tungumálin.
- Niðurhal líkanapakka 36.6 MB; uppsett 41 MB; hleðsla 0.3–0.9 s.
- Endurtaktu með `benchmarks/run.sh`.

Fyrirvari: tilbúið hreint TTS-tal. Nákvæmni með raunverulegum hljóðnema, hávaðasamt umhverfi, langar upptökur og hitamyndun síma eru ómæld.

## Ekki enn staðfest / óklárað

- **GitHub-innsending (push):** geymslan `4rsh14/avatype` er til en Muse GitHub-tengið hefur nú aðeins lesaðgang (403 við skrif); ekkert er sent inn enn, svo CI hefur aldrei keyrt. Fyrsta innsending verður raunverulega þýðingarhliðið fyrir Windows/macOS/Android/iOS.
- **Android:** ekki þýtt staðbundið (ekkert SDK/NDK í þróunarumhverfinu); Kotlin + Gradle + JNI eru skrifuð samkvæmt skráðum API-um. Prófun í hermi og á raunverulegum búnaði (Galaxy A52s) eftir.
- **iOS:** ekki þýtt staðbundið (ekkert Xcode); óundirrituð hermibygging er í CI. Undirritað IPA krefst undirritunarleyndarmála.
- **Raunveruleg notkun á skjáborði:** hljóðnemataka, almennur flýtivísir og textainnsetning þurfa prófun á raunverulegum búnaði á Arch/Wayland, Windows og macOS. Yfirlagsgluggi og stillingar fyrir hvert forrit eru ekki byggð enn; stillingaviðmótið er lágmarks (tungumál + ferill).
- **Niðurhal líkans yfir raunverulegt HTTPS** var ekki reynt úr þróunarsandkassanum (útgangsmilliliður hafnar HTTP-biðlaranum); sama kóðaleið er þakin af áframhaldsprófum með staðbundnum þjóni og uppsetningum með fyrirfram settum skrám.
- **Festing HF-endurskoðunar:** yfirlitið festir gátsummur og `main`-endurskoðunina; festu við ákveðna endurskoðun (commit SHA) fyrir fyrstu útgáfu.
- Vörumerki er tilbúið staðgengils-tákn; engar skjáskot enn.
- Engin útgáfa í verslunum (Play/App Store) — viljandi, þarf skýra heimild og skilríki.

## Leyfisskyldur

- Öll varan GPL-3.0-or-later (kóði + líkön TinyASR krefjast þess).
- Innifalinn frumkóði TinyASR er óbreyttur nema pökkunarreiti; `crates/tinyasr/VENDORED.md` skráir föstu endurskoðunina. Crates.io `tinyasr` 0.1.0 er API v9, þess vegna er API v10 innifalið.
- NOTICE ber heimildatilvísanir fyrir Silero VAD (MIT) og YODAS v3 (CC BY 3.0). Leyfi ósjálfstæðra pakka eru athuguð í öryggisvinnuflæðinu; yfirfara ætti úttak `cargo license` fyrir hverja útgáfu.

_Þessi þýðing er upphafleg/vélþýdd; tillögur til úrbóta eru velkomnar._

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
