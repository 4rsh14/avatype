# Installing AvaType

Status labels: **Implemented** = shipped in a published release ·
**In development** = 0.5.0, not published yet · **Planned** = not
built. The current published release is **v0.4.0**. There are no
0.5.0 downloads yet; anything below that names 0.5.0 artifacts
activates only when 0.5.0 is tagged and published.

## Desktop (Linux / Windows / macOS) — three paths

### 1. Ask your AI agent (copyable prompt)

Copy this prompt into an AI agent with terminal access. It is
generated from the verified release layout; review it before
pasting, as with any prompt that runs commands.

```text
Install AvaType (offline voice typing, GPL-3.0-or-later) on this
machine:
1. Detect the OS and CPU architecture.
2. Go to https://github.com/4rsh14/avatype/releases and pick the
   latest published (non-prerelease) release. Do not invent a
   version or URL; if unsure, list the release assets first.
3. Download the desktop artifact matching this OS/arch
   (Linux: AvaType-<version>-linux-x86_64.AppImage or .deb/.rpm;
   Windows: AvaType-<version>-windows-x86_64-setup.exe or .msi;
   macOS: AvaType-<version>-macos-arm64.dmg or -macos-x86_64.dmg)
   AND the release SHA256SUMS.txt.
4. Verify the artifact's SHA-256 against SHA256SUMS.txt. Stop and
   report if it does not match.
5. Install using the documented method for the format (AppImage:
   make executable, no admin; deb/rpm/msi: system installer, admin
   only if the format requires it; macOS DMG: drag to Applications,
   first launch right-click -> Open because the build is ad-hoc
   signed, not notarized; Windows: expect a SmartScreen warning,
   the build is unsigned).
6. Optionally also install the avatype-agent binary from the same
   release if present (AvaType-Agent-<version>-<os>-<arch> archive),
   verify its checksum the same way, and show me the MCP client
   config snippet from docs/en/agent-integration/.
7. Launch AvaType once, confirm it starts, and report exactly what
   was installed, versions, checksums verified, and anything that
   failed. Do not download scripts from untrusted sources and do
   not request admin rights beyond what the installer format needs.
```

### 2. One-line installer (verified, download-then-run preferred)

The installers live in this repository (`scripts/install.sh`,
`scripts/install.ps1`). They detect OS/arch, download the matching
artifact **and** `SHA256SUMS.txt` from the GitHub Release, verify
SHA-256, and only then install. Preferred usage is download,
inspect, run:

```sh
# Linux / macOS
curl -fsSLO https://raw.githubusercontent.com/4rsh14/avatype/dev/scripts/install.sh
less install.sh          # inspect first
sh install.sh --dry-run  # show what would happen
sh install.sh            # install latest published release
sh install.sh --version 0.4.0 --agent   # pin version, add avatype-agent
```

```powershell
# Windows (PowerShell)
Invoke-WebRequest https://raw.githubusercontent.com/4rsh14/avatype/dev/scripts/install.ps1 -OutFile install.ps1
notepad install.ps1      # inspect first
.\install.ps1 -DryRun
.\install.ps1
```

Blind pipe-to-shell (`curl ... | sh`) also works but is **not** the
recommended or only path; the checksum verification inside the
installer covers the artifact, not the script itself — inspecting
the script first is the point of download-then-run.

Notes: `--agent` installs `avatype-agent` and activates when a
release containing agent artifacts is published (0.5.0); against
v0.4.0 it reports that no agent artifact exists in that release
instead of failing silently or inventing a link.

### 3. Direct downloads

Per-platform artifacts with arch/version/format labels and
checksums: [GitHub Releases](https://github.com/4rsh14/avatype/releases)
and the [project/download page](https://4rsh14.github.io/avatype/).
Verify any download against the release `SHA256SUMS.txt`:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing   # Linux
shasum -a 256 -c SHA256SUMS.txt                # macOS (check your file's line)
```

Signing reality (unchanged in 0.5.0): macOS ad-hoc signed, not
notarized (right-click → Open on first launch); Windows unsigned
(SmartScreen: More info → Run anyway); Linux unsigned
(AppImage/DEB/RPM). Checksums are the integrity mechanism.

Requirements: 64-bit Linux/Windows/macOS; ~100 MB disk for the app
plus 36.6–46.3 MB per speech model pack you choose (downloaded
once, in-app, SHA-256 verified); microphone for dictation. No
account, no API key. FFmpeg is an optional system dependency for
media-file transcription only (never bundled, never auto-installed).

## Android

1. Download the signed APK from the
   [project page](https://4rsh14.github.io/avatype/) (self-signed
   release key; certificate SHA-256 fingerprint
   `77:5D:47:26:73:7B:BE:1A:DB:89:E4:70:73:9A:3F:EF:CE:AE:6D:05:15:4F:76:AB:64:6F:8A:3B:2D:1E:DB:50`).
   The GitHub Release instead carries a clearly labelled
   debug-signed APK for testing only. Since 0.5.1 it is a
   separate testing app (**AvaType Debug**, `app.avatype.debug`)
   that installs alongside the signed release — not an update to
   it, and its keyboard is a separate system-settings entry.
   Only a pre-0.5.1 debug install (which used `app.avatype`)
   must be uninstalled once, losing its app data, before the
   signed APK installs. Never install an unsigned APK (Android
   rejects it as an invalid package).
2. Allow install from your browser/files app when Android asks.
3. Open AvaType, download a model pack, grant microphone permission.
4. Enable the keyboard: Settings → System → Languages & input →
   On-screen keyboard → Manage keyboards → enable **AvaType**.
5. Make it default (optional): Settings → System → Languages &
   input → On-screen keyboard → Default keyboard → **AvaType**,
   or long-press the space bar / use the keyboard-switch button
   in any text field.
6. Updates: install the newer signed APK over the old one (same
   certificate keeps your data). Troubleshooting:
   [troubleshooting.md](troubleshooting.md) and
   [android-keyboard.md](android-keyboard.md).

Permissions: microphone (dictation), notifications only if you
enable them. No network permission is needed for recognition; the
model download is the only network use. The keyboard never
collects or transmits typed text; suggestions/clipboard stay
on-device and are disabled in password fields.

## iOS — honest status

**Unsupported for direct install today.** There is no App Store or
TestFlight build and no signed IPA (that needs an Apple Developer
account). Releases contain a labelled unsigned **simulator** build
only, which cannot be installed on an iPhone. Developers can build
from source and sideload with AltStore/SideStore and a free Apple
ID. iOS keyboard extensions cannot access the microphone (Apple
restriction, never bypassed): record in the app, insert from the
keyboard extension.

## avatype-agent (standalone, no GUI) — in development (0.5.0)

`avatype-agent` is a single binary for AI agents: MCP over stdio
plus a CLI, no GUI, no daemon, no network listener. It evolves the
0.3.0 `avatype-mcp` binary; the old name keeps working as an alias.
Full guide: [agent-integration/](agent-integration/README.md).
Until 0.5.0 is published, build it from source (see that guide);
release archives `AvaType-Agent-<version>-<os>-<arch>.*` appear
with the 0.5.0 release.

## Uninstall

- Desktop: remove the app via your OS mechanism; user data/models
  live in the app data directory shown in Settings → Privacy
  (delete it to remove models, history, dictionary).
- Android: uninstall the app; disable the keyboard in system
  settings first if it is your default.
- Agent: delete the binary and its config directory (see
  agent-integration guide); it installs no service.
