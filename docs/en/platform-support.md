# Platform support (0.3.0 media/MCP, 0.4.0 redesign/updates)

What AvaType supports where, with evidence labels: **compiled /
unit / integration / emulator / physical**. A feature is only
"supported" at the level actually evidenced. General platform notes
and dictation limits remain in [platforms.md](platforms.md); this
page covers the 0.3.0 media/subtitle/MCP scope and the 0.4.0
redesign/update scope below.

## Scope by platform

| Capability | Linux | Windows | macOS | Android | iOS |
|---|---|---|---|---|---|
| Dictation (pre-0.3.0) | yes | yes | yes | yes (IME) | yes (app + keyboard) |
| Media Studio UI | yes | yes | yes | **no** | **no** |
| CLI media/subtitle/job commands | yes | yes | yes | no | no |
| `avatype-mcp` STDIO server | yes | yes | yes | no | no |
| Subtitle engine (library) | yes | yes | yes | not exposed | not exposed |

Android and iOS keep dictation only in 0.3.0. There is no mobile
media studio, no mobile MCP server, and no claim otherwise.

## FFmpeg availability, honestly

Media decoding/muxing uses the user's own FFmpeg/FFprobe; AvaType
bundles neither.

- **Linux**: usually one package away (`ffmpeg` in every mainstream
  distro; Arch: `sudo pacman -S ffmpeg`). If absent, media features
  show the typed "FFmpeg not found" error; dictation is unaffected.
- **Windows**: FFmpeg is not part of Windows and is not in the
  AvaType installer; the user installs it and it must be findable
  (on `PATH` or configured). Until then, media features report the
  missing-FFmpeg error rather than failing obscurely.
- **macOS**: same story — user-installed (for example via Homebrew),
  not bundled, not notarized by us. Media features degrade to the
  typed error when it is absent.
- **Android / iOS**: no FFmpeg story in 0.3.0 because there is no
  media studio; bundling FFmpeg mobile builds is future work with
  its own licence review.

Format support is therefore "what your FFmpeg build supports",
within the intended set in
[media-processing.md](media-processing.md). Codec gaps in a
particular build surface as FFmpeg errors, not silent failures.

## Standing platform limits (unchanged by 0.3.0)

- **Wayland**: global shortcuts and synthetic input are
  compositor-controlled. Bind a compositor shortcut to the desktop
  app's toggle; insertion uses `wl-copy`/`wtype`/`ydotool` when
  present, else clipboard-only with an explicit notice. Media
  Studio itself is ordinary windowed UI and is not affected.
- **iOS**: keyboard extensions have no microphone access (Apple
  rule, never bypassed); record in the containing app, keyboard
  inserts via App Group. Batch transcription only. Simulator builds
  are labelled simulator; no signed IPA without Apple Developer
  credentials.
- **Android**: voice IME, no foreground service, no overlay
  permission; recording only while activity/IME is visible. Signed
  APK only — unsigned APKs cannot install and are never shipped.
- **macOS**: ad-hoc signed, not notarized without a paid Apple
  Developer account; Accessibility permission gates synthetic
  typing, clipboard fallback otherwise.
- **Windows**: unsigned installer (no fake self-signing),
  SmartScreen warning expected; verify against `SHA256SUMS.txt`.

## Evidence expectations for 0.3.0

- Desktop media pipeline: unit + integration (with FFmpeg) on Linux
  CI; compiled on Windows/macOS CI. Physical-device claims only
  where a human actually ran it, labelled physical.
- MCP server: integration-tested over STDIO; experimental until
  exercised against multiple real MCP clients.
- Anything not listed here or in release notes at a stated level
  should be assumed untested, not working.

## 0.4.0 scope by platform

| Capability | Linux | Windows | macOS | Android | iOS |
|---|---|---|---|---|---|
| Voice Studio redesign + onboarding | yes | yes | yes | yes (native) | yes (native) |
| Floating Mini Studio | yes | yes | yes | no | no |
| Interface fa/en/ar | yes | yes | yes | yes | yes |
| Manual update check (configured metadata URL) | yes (desktop + CLI) | yes (desktop + CLI) | yes (desktop + CLI) | no (logic only) | no (logic only) |
| Automatic update checks / in-app install | **no** | **no** | **no** | **no** | **no** |

Evidence: desktop compiled + unit (shell tests run in CI);
Android phase compile/JVM tests with Gradle in CI; iOS strings/
syntax with simulator compile in CI, never launched. No emulator
or physical evidence for 0.4.0 yet. Mini Studio placement and
always-on-top on Wayland are compositor decisions. See
[engineering-report-0.4.0.md](engineering-report-0.4.0.md).

## 0.5.0 scope by platform (in development, unpublished)

| Capability | Linux | Windows | macOS | Android | iOS |
|---|---|---|---|---|---|
| Multilingual pack registry (one pack, many languages) | yes | yes | yes | yes | yes |
| Code-switching post-processing (fa/en) | yes | yes | yes | yes | yes |
| Intent-aware formatting | yes | yes | yes | yes | yes |
| Full keyboard (QWERTY + Persian, clipboard, emoji, suggestions) | n/a | n/a | n/a | yes (IME) | no (extension limits) |
| Long/streaming recording (no fixed 120 s cap) | yes | yes | yes | yes | batch, app-side |
| `avatype-agent` (MCP stdio + CLI, no GUI) | yes | yes | yes | no | no |
| Local HTTP API | **not built** (MCP+CLI suffice; see agent docs) | — | — | — | — |

Evidence labels at draft time: core/agent unit+integration tests
on Linux; Android CI compile/lint/unit (emulator where run);
Windows/macOS/iOS CI-compiled only. No physical-device evidence
for 0.5.0 yet. FFmpeg remains an optional system dependency,
never bundled; Android/iOS remain media-free in 0.5.0.
