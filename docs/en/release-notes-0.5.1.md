# AvaType 0.5.1 release notes

Status: in development, not yet published. v0.5.0 remains the
current published release until 0.5.1 is tagged and released by
the maintainer.

## What is new in 0.5.1

- **Apache-2.0.** Upstream TinyASR relicensed its code, quantized
  model weights and float32 checkpoints from GPL-3.0-or-later to
  Apache-2.0 on 2026-12-29. AvaType's own code is relicensed to
  Apache-2.0 from 0.5.1; releases up to 0.5.0 remain
  GPL-3.0-or-later for copies already distributed. The vendored
  TinyASR snapshot was updated to post-relicense commit `c2e03f2`
  (licence/README-only diff, no code or API changes). Silero VAD
  (MIT) and YODAS v3 (CC BY 3.0) attributions are unchanged;
  FFmpeg stays an external, unbundled system dependency.
- **Android updates install in place.** Debug builds are now a
  separate testing app (`app.avatype.debug`, "AvaType Debug")
  that installs alongside the signed release (`app.avatype`,
  versionCode 8) and never blocks signed updates. If a pre-0.5.1
  debug build is installed as `app.avatype`, uninstall it once
  before installing the signed build (its local data is removed);
  after that, signed updates keep your data. CI guards the
  install path (package separation, versionCode increase, pinned
  signing certificate).
- **Gboard-grade Android keyboard.** Material You dynamic color
  on Android 12+ with a near-black dark fallback, real key
  surfaces with pressed states and a key preview popup, one smart
  suggestion/toolbar strip, vector icons, and a modern bottom
  row with a dedicated Persian ZWNJ key. Every existing feature
  is preserved: fa/en layouts, symbols, shift/caps, long-press
  shifted forms, suggestions and personal dictionary, clipboard
  history with password-field exclusion, emoji picker, cursor
  controls, spacebar gestures, voice dictation primary.
- **Premium design system.** Material-3-aligned design tokens
  across Android, desktop Voice Studio/Mini Studio and iOS; a
  standardized voiceprint logo/icon set (Android adaptive +
  monochrome themed icon, desktop, iOS, favicon/OG); and a
  premium mobile-first project page with a segmented platform
  selector and clean install rows.

## Honest limits

- No physical-device claim yet: keyboard preview popup, dynamic
  color and install-over-previous still need maintainer testing
  on a Galaxy A52s; evidence so far is compiled/unit/rendered
  (labelled replicas), not on-device.
- iOS remains a labelled simulator build; iOS keyboard
  extensions cannot access the microphone (Apple restriction).
- macOS is ad-hoc signed/not notarized; Windows is unsigned;
  Android's signed APK is self-signed and hosted on the project
  page. Nothing is published to Google Play or the App Store.
- The model-manifest Hugging Face revision pinned on 2026-12-28
  predates the TinyASR relicense; it will only be repinned after
  hash verification. The weights are Apache-2.0 upstream.
