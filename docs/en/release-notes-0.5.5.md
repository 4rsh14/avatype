# AvaType 0.5.5 release notes

Status: in development, not yet published. v0.5.3 remains the
current published release; download links stay on v0.5.3 until
0.5.5 is tagged and released. The in-flight 0.5.4 work is not in
this branch yet and must be merged before 0.5.5 ships (Android
versionCode 12 / iOS build 12 leave 11 for 0.5.4).

## Why this release

Voice typing is the product, and the weakest link was what
happens between a streaming hypothesis and the editor: shells
rewrote the whole provisional text on every partial, a user edit
mid-dictation could be overwritten, and a failed final decode
could lose text the user had already seen. 0.5.5 makes that
path a tested core component with editor-safe semantics, and
gives Android dictation the states, preview and recovery it
was missing. Patterns were studied from PixelBoard's TinyASR
integration as technical/UX reference only — no code copied,
no Google dependency, AvaType stays independent and offline.

## What is new in 0.5.5

- **Core text synchronization.** A prefix-diff synchronizer
  turns each partial/final hypothesis into one minimal range
  update (grapheme-safe: combining marks, Arabic harakat,
  ZWNJ/ZWJ and emoji are never split), with committed vs
  provisional tracking, duplicate suppression and stale
  rejection. When the shell reads the editor region back, user
  appends/prepends are protected, an inside edit freezes the
  region (later text is preview-only, the final remainder is
  appended as a new insertion), and a cleared editor restarts
  cleanly. Every fallback carries the text still to deliver —
  recognized text is never silently discarded.
- **Android IME uses it.** The keyboard tracks the region
  start, reads the region text before each hypothesis and
  applies the core decision as a UTF-16 range edit; builds
  without the native symbols fall back to the pure-Kotlin
  provisional sync with the same safety rules. Live preview in
  the recording bar, labelled listening/paused/processing/
  completed/error states, speech/silence indicator, best-partial
  recovery on final-decode failure, and "nothing heard" is no
  longer shown as an error.
- **Session, VAD and decode configuration.** One serializable
  session config (VAD hysteresis, pause vs end-of-speech,
  no-speech timeout, long-speech segmentation, pre-roll) with
  a pure `VadTracker` state machine, and two-stage decoding
  with a configurable final beam (presets low_end / balanced /
  accurate; beam 4 is only the documented upstream default, to
  be benchmarked per device — partials stay greedy).
  `streamCreateConfigured` exposes it to Android with the
  default beam.
- **Paragraph segmentation.** Deterministic, decoder-independent
  paragraphing (TinyPar remains the in-decoder path when a
  `.tpar` ships) that respects existing breaks and fa/en
  discourse markers and never rewrites sentence text, so
  punctuation, ZWNJ and RTL order survive verbatim.
- **Model management.** Download progress + cancel,
  partial-download state with explicit Resume (one bounded
  attempt per tap; no auto-download, no uncontrolled retries),
  storage usage/free space and integrity notes. Bundling the
  default Persian model into the APK was evaluated against APK
  size and not adopted — the decision and sizes are documented;
  downloading stays explicit and consented.
- **Persian quality.** A regression suite over the public API
  pins punctuation spacing, ZWNJ preservation/repair, fa/ar
  normalization without destroying distinctions (گچ‌پژ, آ/ؤ/ئ/ء),
  mixed fa/en technical terms, numbers/dates in all three digit
  sets, sentence boundaries and RTL streaming insertion. It
  caught a real bug: a space was kept before … (ellipsis).
- **Benchmarks, honestly.** `scripts/benchmark-dictation.py`
  measures pack sizes, editor-sync rewrite cost and batch CLI
  wall/RSS without a device. Time-to-first-partial, final
  latency and CPU/RAM on a phone are planned device metrics —
  not invented here.

## Honest limits

- Physical-device testing is still pending (Galaxy A52s +
  Linux); Android evidence for 0.5.5 is compiled/unit level
  until the maintainer tests dictation in real editors.
- Nothing is published to Google Play or the App Store; the
  Android signed APK is self-signed and hosted on the project
  page, macOS is ad-hoc signed/not notarized, Windows is
  unsigned, iOS is a labelled simulator build whose keyboard
  extension cannot access the microphone (Apple restriction).
- Recognition quality is not claimed equal for all 73
  languages; GPU execution does not exist yet (detection and
  reporting only, from 0.5.3).
