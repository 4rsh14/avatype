# AvaType 0.5.0 release notes

> **Status: published (2026-12-30).** **v0.5.0 is the current
> release**; downloads and `SHA256SUMS.txt` are on
> [GitHub Releases](https://github.com/4rsh14/avatype/releases) and
> the [project page](https://4rsh14.github.io/avatype/) (the signed
> Android APK is hosted on the project page). Nothing is on Google
> Play or the App Store. Physical-device testing (maintainer's
> Galaxy A52s + Linux), emulator testing and real-client
> (third-party MCP client) testing are still pending; evidence
> below is labelled compiled/unit/integration/emulator/physical
> and none of it is a physical-device claim.

## Highlights (honesty-labelled per item)

- **Multilingual model registry** — one pack, many languages, for
  all 20 multi-language packs (en-fa is only an example): each
  registers/downloads once and serves all its languages in core
  and every shell (desktop/Android/iOS); a language covered by
  any installed pack needs no new download; update/delete syncs
  every dependent language. *(Implemented; unit-tested — see
  engineering report at publish time.)*
- **Code-switching** — mixed Persian/English preserved in one
  sentence, Latin technical terms kept, no forced single language,
  no silent translation; TinyASR limits documented honestly;
  synthetic benchmark labelled synthetic.
- **Intent-aware formatting** — local deterministic pipeline:
  casual/formal/email/technical report/notes/bullets/numbered/
  summary (extractive)/verbatim (byte-identical)/prose; custom
  vocabulary; configurable profiles; no external LLM; never
  invents facts.
- **Full Android keyboard** — English QWERTY + Persian layout,
  fast language switch, clipboard history, emoji picker, basic
  suggestions/spelling, height/themes, RTL/LTR punctuation; voice
  remains primary; password fields get no suggestions/clipboard
  capture. *(CI/emulator evidence only until physical testing.)*
- **Long/streaming recording** — the fixed 120-second cap is gone:
  chunked recording/transcription, bounded memory, pause/resume
  and interruption recovery where the platform supports it.
- **`avatype-agent`** — standalone no-GUI binary (MCP stdio + CLI,
  JSON output, structured errors) evolving `avatype-mcp`, whose
  name keeps working as a deprecated alias. No daemon, no network
  listener; local HTTP API deliberately not built (rationale in
  agent docs). Distinct per-OS release archives with SHA-256.
- **Download page + installers** — platform selector; three
  desktop paths (copyable AI-agent prompt, verified one-line
  installer, direct downloads); Android APK guidance; honest iOS
  status. At publish the page was activated for the real v0.5.0
  artifacts, labelled as such.
- **Docs** — all 74 READMEs updated for 0.5.0; agent-integration
  guide (EN/FA full, stubs elsewhere); install guide; platform
  matrix updated.

## Signing & stores (unchanged)

Android self-signed APK on the project page (same certificate);
macOS ad-hoc signed, not notarized; Windows unsigned; iOS
simulator-only, no signed IPA; nothing on Google Play/App Store.
GPL-3.0-or-later throughout (TinyASR).

## Known limitations

Recognition quality measured for fa/en synthetic speech only
(the code-switching benchmark is synthetic post-processing
evidence, and TinyASR still recognizes one language per session
acoustically); no physical-device, emulator or real-client
testing yet (Galaxy A52s + Linux pending; Windows/macOS/iOS not
physically tested). Planned, not implemented: swipe/gesture
typing, an Arabic typing layout, and incremental/progressive
insertion during recording. Updater signing keys, the
`ANDROID_*` CI signing secrets, and the ydotool decision remain
pending the maintainer. FFmpeg/FFprobe are optional system
dependencies (never bundled); core voice typing never needs
them.
