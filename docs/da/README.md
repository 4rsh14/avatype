# AvaType — آواتایپ

**Dansk** | [English](../../README.md)

[Afrikaans](../af/README.md) · [አማርኛ](../am/README.md) · [العربية](../ar/README.md) · [অসমীয়া](../as/README.md) · [Azərbaycan](../az/README.md) · [Башҡорт](../ba/README.md) · [Беларуская](../be/README.md) · [Български](../bg/README.md) · [বাংলা](../bn/README.md) · [Bosanski](../bs/README.md) · [Čeština](../cs/README.md) · [Dansk](README.md) · [Deutsch](../de/README.md) · [Ελληνικά](../el/README.md) · [English](../../README.md) · [Español](../es/README.md) · [Eesti](../et/README.md) · [فارسی](../fa/README.md) · [Suomi](../fi/README.md) · [Français](../fr/README.md) · [ગુજરાતી](../gu/README.md) · [עברית](../he/README.md) · [हिन्दी](../hi/README.md) · [Hrvatski](../hr/README.md) · [Magyar](../hu/README.md) · [Հայերեն](../hy/README.md) · [Bahasa Indonesia](../id/README.md) · [Íslenska](../is/README.md) · [Italiano](../it/README.md) · [日本語](../ja/README.md) · [ქართული](../ka/README.md) · [Қазақша](../kk/README.md) · [ខ្មែរ](../km/README.md) · [ಕನ್ನಡ](../kn/README.md) · [한국어](../ko/README.md) · [کوردی](../ku/README.md) · [Кыргызча](../ky/README.md) · [ລາວ](../lo/README.md) · [Lietuvių](../lt/README.md) · [Latviešu](../lv/README.md) · [Македонски](../mk/README.md) · [മലയാളം](../ml/README.md) · [Монгол](../mn/README.md) · [मराठी](../mr/README.md) · [Bahasa Melayu](../ms/README.md) · [မြန်မာ](../my/README.md) · [Nederlands](../nl/README.md) · [Norsk](../no/README.md) · [ଓଡ଼ିଆ](../or/README.md) · [ਪੰਜਾਬੀ](../pa/README.md) · [Polski](../pl/README.md) · [Português](../pt/README.md) · [Română](../ro/README.md) · [Русский](../ru/README.md) · [සිංහල](../si/README.md) · [Slovenčina](../sk/README.md) · [Slovenščina](../sl/README.md) · [Shqip](../sq/README.md) · [Српски](../sr/README.md) · [Svenska](../sv/README.md) · [தமிழ்](../ta/README.md) · [తెలుగు](../te/README.md) · [Тоҷикӣ](../tg/README.md) · [ไทย](../th/README.md) · [Türkmen](../tk/README.md) · [Türkçe](../tr/README.md) · [Татарча](../tt/README.md) · [Українська](../uk/README.md) · [اردو](../ur/README.md) · [Oʻzbek](../uz/README.md) · [Tiếng Việt](../vi/README.md) · [粵語](../yue/README.md) · [中文](../zh/README.md)

Gratis, open source, **stemmeskrivning der fungerer offline først**
til Linux, Windows, macOS, Android og iOS. Persisk og engelsk er
førsteklasses. Drevet af Telegrams TinyASR INT4-modeller: hele pakken
til persisk + engelsk — genkendelse, detektion af taleaktivitet,
sprogidentifikation og afsnitsinddeling — er en engangsdownload på
**36,6 MB**. Derefter virker alt offline.

Ingen konto. Ingen cloud. Ingen API-nøgle. Intet abonnement. Ingen
telemetri. Din stemme forlader aldrig din enhed.

## Status

Tidlig udvikling (0.2.0, endnu ikke udgivet). Det, der findes i dag,
med testbevis ærligt mærket:

| Del | Tilstand |
|---|---|
| Validering af TinyASR-motoren (fa/en) | ✅ målt på Linux x86_64 — [rapport](tinyasr-validation.md) |
| Rust-kerne (modelhåndtering, lyd, tekst, lagring) | ✅ enheds- + integrationstest |
| CLI (`download-model`, `transcribe`, `doctor`) | ✅ ende-til-ende på Linux |
| Skrivebordsapp (Tauri 2, fa/en RTL) | ✅ frontend bygger, Rust kompilerer, Linux-udgivelsesbinær bygget; ægte test af mikrofon/indsættelse udestår |
| Android-app + stemme-IME-tastatur | 🟡 koden komplet, kompileringsporten er CI (ingen SDK i udviklingsmiljøet endnu) |
| iOS-app + tastaturudvidelse | 🟡 koden komplet, usigneret simulatorbygning i CI |
| CI/CD (test, pakker, APK/AAB, udgivelser) | ✅ workflows skrevet |

Intet er udgivet på Google Play eller App Store.

## Sådan virker det

- **Motor:** TinyASR (indlejret, Apache-2.0), streamende sessioner
  med deltekst i realtid, detektion af turens slutning, tegnsætning,
  stort begyndelsesbogstav og ordtidsstempler. Præcis ét sprog pr.
  genkendelse; "auto" kører sprogidentifikationen tinylid først.
- **Modeller:** downloades én gang fra Hugging Face
  (`TelegramMessenger/TinyASR`), fastlåst i `models/manifest.json`,
  SHA-256-verificeret, kan genoptages, atomart installeret. Manuel/
  offline-installation fra lokale `.gz`-filer understøttes.
- **Skrivebord:** global genvej (Alt+Space), hvor platformen tillader
  det, systembakke, tekstindsættelse med udklipsholder som reserve. På
  **Wayland** styres globale genveje og syntetisk input af
  kompositoren, så bind i stedet en kompositorgenvej til
  `avatype --toggle`.
- **Android:** indbygget app plus et ægte stemmetastatur (IME), du kan
  vælge i systemindstillingerne; dikteret tekst indsættes i ethvert
  felt.
- **iOS:** tastaturudvidelser kan ikke få adgang til mikrofonen (Apples
  begrænsning, som ikke omgås). Du optager i AvaType-appen;
  tastaturudvidelsen indsætter teksten via den delte App Group.
  Reserve til kopiering/deling er inkluderet.

## Målt ydelse (Linux x86_64, syntetisk ren tale)

- Persisk klip på 8,2 s: transskriberet ordperfekt på 318 ms
  (RTF 0,039, ~25× realtid), sprog-ID p = 0,955.
- Engelsk klip på 6,8 s: ordperfekt, 383 ms (RTF 0,056).
- Modelindlæsning 0,3–0,9 s; top-RSS 80–95 MB inklusive VAD + LID.
- CLI-binær 4,1 MB; skrivebordsbinær 21 MB.

Nøjagtighed med ægte mikrofon og telefonydeevne udestår at måle;
syntetisk tale er lettere end ægte tale. TinyASR's egne benchmarks
opstrøms (ikke vores): persisk FLEURS WER 5,5.

## Byg fra kildekode

```sh
# Kerne + CLI
cargo test --workspace --release
cargo run --release -p avatype-cli -- download-model
cargo run --release -p avatype-cli -- transcribe sample.wav auto

# Skrivebord (kræver WebKitGTK på Linux, se dokumentationen)
cd apps/desktop && npm ci && npm run tauri dev
```

Android kræver NDK og `cargo-ndk`; iOS kræver Xcode og XcodeGen.
Se [arkitektur](architecture.md) og
[platformnoter](platforms.md).

## Dokumentation

- [Forskning: sammenlignelige projekter](research.md)
- [Arkitektur](architecture.md)
- [Validering af TinyASR](tinyasr-validation.md)
- [Platformnoter og begrænsninger](platforms.md)
- [Privatliv](privacy.md)
- [Fejlfinding](troubleshooting.md)

## Licens

Apache-2.0 (se [LICENSE](../../LICENSE)). TinyASR-kode og
-modeller er Apache-2.0; Silero VAD er MIT; TinyASR's
træningsdata (YODAS v3) er CC BY 3.0. Fuld attribution i
[NOTICE](../../NOTICE).

## Bidrag

Se [CONTRIBUTING.md](../../CONTRIBUTING.md). Dokumentationen leveres på
engelsk og persisk sammen; platformpåstande kræver mærkede testbevis.

---
*Dette er en første/maskinel oversættelse; forbedringer er velkomne.*




---

> **AvaType 0.5.1 status note (English; this translation is
> preliminary/machine-translated and may lag the maintained English
> and Persian docs):** **v0.5.0 is the current published release**
> (2026-12-30, GPL-3.0-or-later) — download it from
> <https://github.com/4rsh14/avatype/releases> or the project
> page <https://4rsh14.github.io/avatype/>. **0.5.1 is in
> development** (not yet published): it relicenses AvaType to
> Apache-2.0 after upstream TinyASR relicensed its code and model
> weights, makes Android debug builds a separate testing app
> (`app.avatype.debug`) so they never block signed updates, and
> redesigns the Android keyboard and project page with a premium
> Material-3-aligned design system. 0.5.0 features: multilingual
> model packs registered once for all their languages (73 language
> codes across 38 packs, 36.6-46.3 MB per pack), mixed
> Persian/English code-switching preserved in one sentence,
> intent-aware local formatting (no cloud LLM), a full Android
> keyboard (English QWERTY + Persian layout, clipboard, emoji,
> suggestions) with voice dictation still primary, long/streaming
> recording without the old fixed 120-second cap, and
> `avatype-agent`, a standalone no-GUI binary exposing AvaType
> over MCP (stdio) and a CLI for AI agents. Desktop installs get
> three paths on the download page: a copyable AI-agent install
> prompt, a verified one-line installer, and direct release
> downloads with SHA-256 checksums. Honest limits: recognition
> quality is not claimed equal for all 73 languages (measured
> evidence covers Persian/English synthetic speech); iOS keyboard
> extensions cannot access the microphone (Apple restriction) and
> iOS ships as a labelled simulator build only; Android's signed
> APK is self-signed and hosted on the project page; macOS is
> ad-hoc signed/not notarized and Windows is unsigned; nothing is
> published to Google Play or the App Store; physical-device
> testing is still pending (Galaxy A52s + Linux).
> Maintained docs: [English](../../README.md) ·
> [Persian](../fa/README.md).
