# Licensing

AvaType is free software, licensed under the **GNU General Public
License, version 3 or later (GPL-3.0-or-later)**. The full text is in
[`LICENSE`](../../LICENSE) at the repository root, and attribution for
third-party components is in [`NOTICE`](../../NOTICE) and
[`THIRD_PARTY_LICENSES.md`](../../THIRD_PARTY_LICENSES.md).

This page explains what that means in practice. It is a summary, not
legal advice; the licence texts themselves govern. The detailed audit
behind this page is
[`LICENSE_COMPATIBILITY_REPORT.md`](../../LICENSE_COMPATIBILITY_REPORT.md).

## What GPL-3.0-or-later means for you

- You may use AvaType for any purpose, study how it works, modify it,
  and share copies — including commercially.
- If you distribute AvaType (modified or not), you must pass on the
  same freedoms: license the whole under GPL-3.0-or-later, provide the
  corresponding source code, keep the copyright and licence notices,
  and add no extra restrictions on recipients.
- There is no warranty. See sections 15–16 of the GPL.

## Why AvaType is GPL (and not MIT/Apache)

AvaType's speech engine is [TinyASR](https://github.com/dkaraush/tinyasr),
vendored in `crates/tinyasr` and linked into the app. TinyASR is
GPL-3.0-or-later, and so are its model weights. When GPL code is
combined into a program, the program as distributed must be GPL too.
That is why AvaType — the app, the binaries, the whole distribution —
is GPL-3.0-or-later, even though many of its smaller dependencies use
permissive licences (MIT, Apache-2.0, BSD, ISC). Those components keep
their own licences; they do not relicense AvaType, and AvaType's GPL
does not relicense them.

Anyone who tells you a build of AvaType containing TinyASR is
"MIT-licensed" is wrong, whoever they are.

## The pieces and their licences

| Piece | Licence | Notes |
|---|---|---|
| AvaType's own code | GPL-3.0-or-later | Copyright (C) 2026 Arshia Sadat and contributors |
| TinyASR engine (`crates/tinyasr`, vendored) | GPL-3.0-or-later | Upstream: dkaraush/tinyasr; vendored unmodified except packaging fields |
| TinyASR model weights (38 packs, 73 language codes) | GPL-3.0-or-later | Not bundled; downloaded at runtime from a pinned, checksum-verified manifest (TelegramMessenger on Hugging Face) |
| Silero VAD model | MIT | Downloaded at runtime with each model pack |
| YODAS v3 training data | CC BY 3.0 | The TinyASR models were trained primarily on YODAS v3 (ESPnet); attribution in `NOTICE` |
| Rust and frontend dependencies | Mostly MIT / Apache-2.0, plus BSD, ISC, MPL-2.0 and similar, per package | Full list generated from the lockfiles: `python3 scripts/generate-license-inventory.py` |
| FFmpeg / FFprobe (media features) | Depends on your build — see below | External system programs; not bundled with AvaType |
| MCP server SDK (`rmcp`, if used) | Apache-2.0 | Optional STDIO MCP server, off by default |
| Optional translation providers | The provider's terms | Off by default; you configure the endpoint and any key; no keys ship with AvaType |

Two shared model files (`tinylid.bin`, `tinypar.tpar`) arrive with each
pack from the same pinned source as the weights; their licence is not
yet recorded in `NOTICE` and is being verified. Until it is, do not
redistribute model packs assuming they are licence-free — they are not.

## Models are downloaded, not bundled

The installer does not contain model weights. On first use AvaType
downloads the pack you choose from the pinned manifest and verifies its
SHA-256. Downloading does not make the weights licence-free: they are
GPL-3.0-or-later (Silero VAD: MIT), and if you mirror or bundle a pack
for others, the GPL obligations for that pack become yours.

## FFmpeg: your system copy, your build's licence

Media features (transcribing audio/video files, subtitles) use FFmpeg
and FFprobe as **external programs installed on your system**. AvaType
does not bundle, link, or download FFmpeg.

FFmpeg has no single licence: a default build is LGPL-2.1-or-later,
while a build with `--enable-gpl` (needed for encoders such as libx264
and libx265) is GPL-2.0-or-later or GPL-3.0-or-later, and
`--enable-nonfree` builds may not be redistributed at all. Which one
you have depends on your operating system or package source; check
with `ffmpeg -version` and `ffmpeg -buildconf`. Because AvaType only
runs FFmpeg as a separate process, FFmpeg's licence does not change
AvaType's, and AvaType's GPL does not change FFmpeg's.

Note that codec patents (for example around H.264/H.265 and AAC) are
separate from copyright licences; neither AvaType's GPL nor FFmpeg's
licence grants patent rights.

## Optional online features

Core dictation and transcription are offline: no account, no cloud, no
API key, no telemetry (see [Privacy](privacy.md)). Two optional
features can involve other software or services, only if you turn them
on:

- **MCP STDIO server** (off by default): lets an MCP client on your own
  machine call AvaType's transcription as a tool. It runs locally over
  standard input/output; your transcripts are your data.
- **Translation providers** (off by default): if you configure one,
  the text you choose to translate is sent to that provider under
  *their* terms of service. AvaType ships no provider account or key.

## App stores

AvaType is distributed directly (for example via GitHub Releases) with
its source. Store terms — Apple's in particular — impose restrictions
that conflict with the GPL's rule against additional restrictions, and
AvaType cannot waive TinyASR's rights on its authors' behalf. Do not
assume an app-store copy is officially licensed just because it exists;
check that it states GPL-3.0-or-later and links its source.

## Getting the source and the full inventory

- Source: the repository this documentation ships with; each release
  corresponds to a tagged commit.
- Third-party summary: [`THIRD_PARTY_LICENSES.md`](../../THIRD_PARTY_LICENSES.md)
- Machine-readable inventory (from the committed lockfiles and model
  manifest): `python3 scripts/generate-license-inventory.py`
- SBOM (CycloneDX): `python3 scripts/generate-sbom.py`
- Compatibility audit and open questions:
  [`LICENSE_COMPATIBILITY_REPORT.md`](../../LICENSE_COMPATIBILITY_REPORT.md)
