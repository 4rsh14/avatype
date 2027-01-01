# Licensing

AvaType's own code is licensed under the **Apache License, Version
2.0 (Apache-2.0)** from release **0.5.1**. The full text is in
[`LICENSE`](../../LICENSE) at the repository root, and attribution for
third-party components is in [`NOTICE`](../../NOTICE) and
[`THIRD_PARTY_LICENSES.md`](../../THIRD_PARTY_LICENSES.md).

This page explains what that means in practice. It is a summary, not
legal advice; the licence texts themselves govern. The detailed audit
behind this page is
[`LICENSE_COMPATIBILITY_REPORT.md`](../../LICENSE_COMPATIBILITY_REPORT.md).

## What changed, and what did not

- AvaType releases **up to and including 0.5.0** were distributed
  under **GPL-3.0-or-later**. Copies already distributed remain
  under GPL-3.0-or-later; the Apache-2.0 terms apply to 0.5.1 and
  later. Relicensing does not retroactively change the terms of
  old copies, in either direction.
- Why now: AvaType's speech engine is
  [TinyASR](https://github.com/dkaraush/tinyasr), vendored in
  `crates/tinyasr` and linked into the app. TinyASR and its model
  weights were GPL-3.0-or-later, which is why the whole AvaType
  distribution had to be GPL too. On **2026-12-29** upstream
  relicensed the TinyASR code, quantized model weights and float32
  checkpoints to **Apache-2.0** (upstream commit `ded454f`,
  "License update from GPL-v3 to Apache 2.0"; the short-lived
  app-store licence exception was removed in the same change).
  That removed the copyleft obligation that forced AvaType's hand,
  so AvaType's own code moves to Apache-2.0 as well.
- The vendored TinyASR snapshot in this tree is upstream commit
  `c2e03f2` (2026-12-29), taken after the relicense, under
  Apache-2.0 (see `crates/tinyasr/VENDORED.md`). One caveat
  remains: the pinned Hugging Face model revision in
  `models/manifest.json` (pinned 2026-12-28) predates the
  relicense; repinning to a post-relicense revision still needs
  its file hashes verified against the manifest, so the pin has
  not moved. The weights themselves are Apache-2.0 upstream
  since 2026-12-29.

## What Apache-2.0 means for you

- You may use AvaType for any purpose, study how it works, modify
  it, and share copies — including commercially, and including in
  closed-source products.
- If you redistribute AvaType (modified or not), you must include
  the Apache-2.0 licence text, keep copyright and attribution
  notices (including `NOTICE`), and mark files you changed.
  Apache-2.0 does not require you to publish your source code.
- Apache-2.0 includes an express patent grant from contributors,
  with a patent-retaliation clause. It grants no trademark rights.
- There is no warranty. See sections 7–8 of the Apache License.

Third-party components keep their own licences (MIT, Apache-2.0,
BSD, ISC, MPL-2.0, CC BY 3.0, …). They do not relicense AvaType,
and AvaType's Apache-2.0 does not relicense them. A dependency
audit for copyleft that would block Apache-2.0 distribution is in
`LICENSE_COMPATIBILITY_REPORT.md`; the CI licence gate fails on
copyleft-only Rust dependencies.

## The pieces and their licences

| Piece | Licence | Notes |
|---|---|---|
| AvaType's own code | Apache-2.0 (0.5.1+; ≤0.5.0 GPL-3.0-or-later) | Copyright (C) 2026 Arshia Sadat and contributors |
| TinyASR engine (`crates/tinyasr`, vendored) | Apache-2.0 (vendored snapshot @ `c2e03f2`, 2026-12-29) | Upstream: dkaraush/tinyasr; vendored unmodified except packaging fields |
| TinyASR model weights (38 packs, 73 language codes) | Apache-2.0 upstream since 2026-12-29 (pinned HF revision predates it; repin pending hash verification) | Not bundled; downloaded at runtime from a pinned, checksum-verified manifest (TelegramMessenger on Hugging Face) |
| Silero VAD model | MIT | Downloaded at runtime with each model pack |
| YODAS v3 training data | CC BY 3.0 | The TinyASR models were trained primarily on YODAS v3 (ESPnet); attribution in `NOTICE` |
| Rust and frontend dependencies | Mostly MIT / Apache-2.0, plus BSD, ISC, Unicode-3.0, MPL-2.0 (file-level, desktop tree + build-time npm) and similar, per package | Full list generated from the lockfiles: `python3 scripts/generate-license-inventory.py` |
| Android dependencies | AndroidX Apache-2.0; JUnit 4 EPL-1.0 test-only, does not ship | Versions pinned in Gradle build files (no committed lockfile yet) |
| iOS dependencies | Apple system frameworks only | No third-party Swift dependencies |
| FFmpeg / FFprobe (media features) | Depends on your build — see below | External system programs; not bundled with AvaType |
| MCP server SDK (`rmcp`) | Apache-2.0 | Optional STDIO MCP server, off by default |
| TinyTranslate engine (`crates/tinytranslate`, vendored) + model packs (core + 82 languages) | Apache-2.0 (code+models, vendored snapshot @ `7a5531c`) | Upstream: dkaraush/tinytranslate; packs not bundled, optional consent downloads from the pinned commit, SHA-256 verified; provenance Hy-MT3/Qwen3.8 teachers, FineWeb/HPLT/Wikipedia/Aya datasets; upstream `web/` wasm not shipped |
| Bergamot translation models (fa↔en) + `fxtranslate` engine | MPL-2.0 | Models not bundled; optional consent downloads from Mozilla's registry, pinned SHA-256; engine statically linked, unmodified |
| Optional translation providers | The provider's terms | Off by default; you configure the endpoint and any key; no keys ship with AvaType |

The shared model files (`tinylid.bin`, `tinypar.tpar`) arrive with
each pack from the same pinned source as the weights and fall
under upstream's Apache-2.0 statement covering the models in
`models/` (same pinned-revision caveat as above). Silero VAD
remains MIT, and the CC BY 3.0 attribution for YODAS v3 stays
wherever the models are described or redistributed.

## Models are downloaded, not bundled

The installer does not contain model weights. On first use AvaType
downloads the pack you choose from the pinned manifest and verifies
its SHA-256. Downloading does not make the weights licence-free:
they are Apache-2.0 (Silero VAD: MIT), so keep the licence and
attribution notices if you mirror or bundle a pack for others.

## FFmpeg: your system copy, your build's licence

Media features (transcribing audio/video files, subtitles) use
FFmpeg and FFprobe as **external programs installed on your
system**. AvaType does not bundle, link, or download FFmpeg.

FFmpeg has no single licence: a default build is LGPL-2.1-or-later,
while a build with `--enable-gpl` (needed for encoders such as
libx264 and libx265) is GPL-2.0-or-later or GPL-3.0-or-later, and
`--enable-nonfree` builds may not be redistributed at all. Which
one you have depends on your operating system or package source;
check with `ffmpeg -version` and `ffmpeg -buildconf`. Because
AvaType only runs FFmpeg as a separate process, FFmpeg's licence
does not change AvaType's, and AvaType's Apache-2.0 does not change
FFmpeg's. If AvaType ever bundled FFmpeg, that build's licence
obligations would attach to the distribution — which is why it
stays external.

Note that codec patents (for example around H.264/H.265 and AAC)
are separate from copyright licences; neither AvaType's Apache-2.0
nor FFmpeg's licence grants patent rights in the codecs.

## Optional online features

Core dictation and transcription are offline: no account, no
cloud, no API key, no telemetry (see [Privacy](privacy.md)). Two
optional features can involve other software or services, only if
you turn them on:

- **MCP STDIO server** (off by default): lets an MCP client on your
  own machine call AvaType's transcription as a tool. It runs
  locally over standard input/output; your transcripts are your
  data.
- **Translation providers** (off by default): if you configure one,
  the text you choose to translate is sent to that provider under
  *their* terms of service. AvaType ships no provider account or
  key.

## App stores

Apache-2.0 removes the old GPL conflict with store terms (Apple's
in particular) that applied to releases ≤0.5.0. That is a licence
statement, not a distribution promise: AvaType is still
distributed directly (for example via GitHub Releases), and no
store copy should be assumed official just because it exists —
check that it states Apache-2.0 (0.5.1+) and links its source and
`NOTICE` attribution.

## Getting the source and the full inventory

- Source: the repository this documentation ships with; each
  release corresponds to a tagged commit.
- Third-party summary:
  [`THIRD_PARTY_LICENSES.md`](../../THIRD_PARTY_LICENSES.md)
- Machine-readable inventory (from the committed lockfiles and
  model manifest): `python3 scripts/generate-license-inventory.py`
- SBOM (CycloneDX): `python3 scripts/generate-sbom.py`
- Compatibility audit and open questions:
  [`LICENSE_COMPATIBILITY_REPORT.md`](../../LICENSE_COMPATIBILITY_REPORT.md)
