# AvaType 0.5.0 release notes — DRAFT, UNPUBLISHED

> **Status: in development.** 0.5.0 is not tagged or published; no
> 0.5.0 downloads, checksums, or store listings exist. The current
> published release is **v0.4.0**. This draft is completed as each
> phase lands and finalized only at publish time, after the
> maintainer's merge/publish approval. Physical-device testing
> (maintainer's Galaxy A52s + Linux) is still pending; evidence
> below is labelled compiled/unit/integration/emulator/physical.

## Highlights (planned scope, honesty-labelled per item)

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
  status. Until publish, the page keeps pointing at real v0.4.0
  artifacts labelled as such.
- **Docs** — all 73+1 READMEs updated for 0.5.0; agent-integration
  guide (EN/FA full, stubs elsewhere); install guide; platform
  matrix updated.

## Signing & stores (unchanged)

Android self-signed APK on the project page (same certificate);
macOS ad-hoc signed, not notarized; Windows unsigned; iOS
simulator-only, no signed IPA; nothing on Google Play/App Store.
GPL-3.0-or-later throughout (TinyASR).

## Known limitations

Recognition quality measured for fa/en synthetic speech only;
Windows/macOS/iOS not physically tested; updater signing keys,
Android CI signing secrets, and the ydotool decision remain
pending the maintainer.
