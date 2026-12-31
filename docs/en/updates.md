# App and model updates

AvaType is offline-first. Updates follow the same rule as everything
else: **no telemetry, no account, no hidden network activity.**
The update system lives in `crates/avatype-update`; the shells
(desktop, Android, iOS) present it, and model bytes keep moving
through the verified model manager in `avatype-core`
(see [model-management.md](model-management.md)).

## Privacy defaults

| Setting | Default | Meaning |
|---|---|---|
| Automatic update check | **off** (opt-in) | No update network requests at all until the user enables this or presses "check now" |
| Check interval | 24 h | Only applies once automatic checks are enabled |
| Automatic download | **off** | An offered update waits for approval; even when enabled it is bounded by a size cap and never installs silently |
| Notify on update | on | Can only fire after a check the user enabled or requested; once per version |
| Notify when up to date | **off** | No nagging after automatic checks |
| Model auto-download | **off** | 36–46 MB packs are never fetched silently |
| Channel | stable | Beta/nightly are explicit choices |

Staged rollout uses an opaque seed generated and stored **only on
the device**. It is hashed locally to bucket the install; it is
never transmitted — there is no server-side identity to transmit it
to. Logs and diagnostics redact URL query strings (signed-URL
tokens), userinfo and the rollout seed.

## How a check works

1. The shell invokes a check only when preferences allow it
   (opt-in automatic check that is due, or a manual "check now").
2. The metadata document is fetched over HTTPS (size-capped) and
   fully validated before it can influence anything.
3. Pure decision logic picks the newest eligible release:
   channel rules (stable users never see beta/nightly; prereleases
   never ride the stable channel), platform/architecture matching
   (exact arch preferred, `universal` accepted), minimum OS
   version, skipped-version suppression (critical security fixes
   bypass a skip), and staged-rollout bucketing. Manual checks
   bypass staging only.
4. A withdrawn release is never offered. If the running version
   itself was withdrawn and names a rollback target, the decision
   is a rollback offer instead of an update.
5. "A newer version exists but is not offered yet" (rollout,
   skipped, min-OS) is reported as its own state with a reason —
   never disguised as "up to date", and never notified.

Download is a separate, approved step: resumable (`.part` file +
HTTP Range), size-capped, SHA-256-verified, then signature-checked
through a verifier interface, and only then renamed to its final
name. A checksum or signature failure discards the bytes. Install
is a per-platform **handoff plan** executed by the shell through
the platform's own consent UI; the update crate executes no
installer and nothing installs silently.

### Signatures, honestly

Every downloadable artifact must publish a SHA-256; that is always
verified. Detached signatures are supported in the format
(`signature` + `signature_algorithm`), but this build ships **no
configured public key and no signature crypto of its own**: the
default verifier reports `UnverifiedNoKey`/`UnverifiedNoSignature`,
and the default policy then refuses automatic install handoff. The
user may explicitly approve an unverified install in the shell;
that choice is never the default and never silent. Real signature
verification is delegated to the platform mechanisms below (Tauri
updater minisign, Android signing-certificate checks, OS package
signing), which is where the keys actually live. **No private
signing key is ever stored in this repository or shipped in a
bundle** — release signing happens in CI/release tooling with
secrets only the maintainer holds.

## Metadata format

One JSON document published next to the release artifacts
(schema version 1). Example (trimmed):

```json
{
  "schema_version": 1,
  "generated_at_unix": 1767225600,
  "releases": [
    {
      "version": "0.4.0",
      "channel": "stable",
      "notes": "What changed, in plain text/Markdown.",
      "notes_url": "https://example.test/releases/0.4.0",
      "published_at_unix": 1767225600,
      "rollout_percent": 25,
      "withdrawn": false,
      "rollback": null,
      "critical": false,
      "artifacts": [
        {
          "platform": "linux", "arch": "x86_64",
          "format": "tauri_bundle",
          "url": "https://example.test/AvaType_0.4.0_amd64.AppImage.tar.gz",
          "size_bytes": 12345678,
          "sha256": "<64 hex chars>",
          "signature": "<contents of the .sig file>",
          "signature_algorithm": "minisign",
          "min_os_version": null
        },
        {
          "platform": "android", "arch": "aarch64",
          "format": "apk",
          "url": "https://example.test/avatype-0.4.0.apk",
          "size_bytes": 23456789,
          "sha256": "<64 hex chars>",
          "package_id": "app.avatype",
          "signing_cert_sha256": "<certificate fingerprint hex>"
        },
        {
          "platform": "ios", "arch": "aarch64",
          "format": "app_store",
          "url": "https://apps.apple.com/app/avatype/id000000000"
        }
      ]
    }
  ]
}
```

Validation rejects, among other things: non-HTTPS artifact URLs,
missing/short checksums, zero or absurd sizes, duplicate
releases/artifacts, rollout over 100%, rollback to a newer
version, Android APKs without a package id, iOS artifacts that are
not an `apps.apple.com` store link, malformed versions (semver,
including prerelease precedence) and malformed minimum-OS values.
Formats: `tauri_bundle`, `app_image`, `deb`, `rpm`, `msi`, `nsis`,
`dmg`, `apk`, `app_store`, `archive`, `binary`.

## Per-platform install flows

### Desktop (Tauri 2)

Assessment: the desktop shell does **not** yet include the Tauri
updater plugin (checked `apps/desktop/src-tauri/Cargo.toml`), so
in-app desktop install is **architecture-ready, not wired**. This
crate is compatible with it:

- `to_tauri_updater_json()` renders a release as the Tauri v2
  static-endpoint document (`latest.json` with `version`, `notes`,
  `pub_date`, `platforms: {"linux-x86_64": {signature, url}}`),
  refusing unsigned bundles exactly like Tauri does. Release
  tooling publishes that file per channel; the plugin endpoint can
  also be the dynamic `{{target}}/{{arch}}/{{current_version}}`
  form if a server ever exists.
- The handoff plan for `tauri_bundle` artifacts carries the
  verified bundle path, signature and Tauri target
  (`linux-x86_64`, `darwin-aarch64`, `windows-x86_64`, …) for the
  shell to pass to the plugin, which re-verifies the minisign
  signature against the public key in `tauri.conf.json` before
  installing.
- Package formats (AppImage/deb/rpm/msi/nsis/dmg) hand off to the
  OS/package manager with its own confirmation UI.

Release-side setup the maintainer must do (see checklist below):
generate the updater keypair, put only the **public** key in
`tauri.conf.json`, keep the private key + password in CI secrets,
enable updater artifacts in the bundler, add the plugin +
capability permission in the desktop shell phase, and publish
`latest.json` per channel after the artifacts exist.

### Android

- **Direct APK** (current distribution): download with consent,
  SHA-256 verification, then the shell must verify package id,
  signing certificate (installed app vs APK vs the metadata
  fingerprint) and a greater `versionCode`, and launch the system
  package installer where the user confirms. Silent install is
  impossible for a normal app and is never attempted; the
  "install unknown apps" permission flow is the system's.
- **Play In-App Updates** (investigated, not implemented): only
  exists for Play-distributed builds via the Play Core library
  (flexible/immediate flows, store-managed download and install,
  staged rollout in Play Console). It cannot update sideloaded/
  direct APK installs, and adopting it means a Play listing,
  Play signing and the Play Core dependency in the Android shell.
  If AvaType ships on Play later, Play becomes the update channel
  for those installs and this metadata flow remains for direct
  APK users; the two must not fight over the same install.

### iOS

Version, notes and the App Store destination only. No download,
no checksum, no install attempt: the shell shows the notes and,
with user approval, opens the store page. Metadata validation
enforces `apps.apple.com` URLs for iOS artifacts.

## Model updates

The catalog view lists every pack with languages, installed state
(`Installed` / `NotInstalled` / `PartialOrCorrupt`), installed vs
available version identity (the pinned manifest revision — packs
have no separate version number), total size, and the bytes an
install/update would actually download (only files not already
verified against the available manifest; unchanged shared assets
such as VAD/TinyLID are not re-downloaded).

Applying a plan requires explicit consent covering its byte size.
Downloads reuse core's resumable, SHA-256-verified, atomic install:
a working model file is replaced only after its replacement is
downloaded, verified and decompressed to a temp file, so a failed
or interrupted update leaves the old model intact and resumable
(`.part` files are listed, and deleting them requires
confirmation). A multi-file pack can be part-updated if it fails
midway; that state is reported and repaired by re-running.
Cleanup (removing a pack) shows a plan first, requires
confirmation, and keeps shared assets another installed pack
still needs. Archive-shaped payloads, if ever added, must pass
the path-traversal/link/zip-bomb guard in `paths.rs`; today's
packs are single gzip files with manifest-validated names.

CLI (explicit invocation only; nothing runs in the background):

```sh
avatype update-check --metadata <path|https-url> [--channel stable|beta|nightly]
avatype model-status [--available-manifest <path>]
avatype model-cleanup <pack> [--confirm]
```

## Signing / release checklist (maintainer must supply)

Nothing below exists in the repo; install flows stay unverified
until these are provided and a real signed release is tested:

1. **Tauri updater keypair** — generate with the Tauri CLI;
   private key + password into CI secrets
   (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`),
   public key into `tauri.conf.json` (`plugins.updater.pubkey`).
   Losing the private key means existing installs can never
   auto-update again; back it up offline.
2. **Metadata hosting + endpoint URL** — where `updates.json`
   (and per-channel Tauri `latest.json`) will be published, over
   HTTPS, updated only after artifacts are uploaded. Decide the
   URL before shells hardcode it.
3. **Windows code signing** (optional but expected for trust):
   OV/EV certificate or Azure Trusted Signing, as CI secrets.
   Unsigned NSIS/MSI still works but triggers SmartScreen.
4. **macOS**: Apple Developer account, Developer ID Application
   certificate, notarization credentials (App Store Connect API
   key) as CI secrets. Without these, Gatekeeper blocks the DMG
   and updater bundles.
5. **Android release keystore** — the existing release signing
   key, its passwords/alias as CI secrets, and its certificate
   SHA-256 fingerprint to publish as `signing_cert_sha256` in
   metadata. Direct-APK updates only install over the same
   signing key.
6. **iOS / App Store**: Apple Developer account, distribution
   certificate + provisioning, App Store Connect app record; the
   store URL then goes into metadata.
7. **Play (only if adopting Play distribution)**: Play Console
   account, Play app signing, upload key, and the decision to add
   Play Core In-App Updates to the Android shell.
8. **Release process decisions**: channel policy (what promotes
   beta → stable), staged-rollout percentages, who can mark a
   release `withdrawn`/set a rollback, and publishing metadata
   last so clients never see artifacts that do not exist yet.

## Dependencies and size

`avatype-update` depends only on crates AvaType already ships
(`serde`, `serde_json`, `sha2`, `ureq` with the same TLS choices,
and `avatype-core` without the TinyASR engine feature). It adds
**no new transitive dependency tree**; a signature-crypto crate
(e.g. Ed25519) was deliberately not added while verification is
delegated to Tauri/Android/OS mechanisms. The crate is a library:
it adds weight only to binaries that link it (CLI and the desktop
shell's manual check today; mobile shells do not link it), never
to the voice-typing core path.

## Limitations / deferred

- Desktop manual check is wired (Settings → Updates →
  `check_for_updates`, metadata URL from Settings or
  `AVATYPE_UPDATE_METADATA_URL`; no URL = no network request),
  but desktop in-app install is not wired (no updater plugin/
  public key yet), automatic checks are not scheduled, and no
  install flow is verified end-to-end until the signing checklist
  above is done and tested with a real signed release on each
  platform. Label: unit-tested logic + wired manual check,
  architecture-only install.
- No built-in signature verification crypto; unverified status is
  explicit and blocks automatic handoff by default.
- Play In-App Updates: investigated and documented, not
  implemented (needs Play distribution first).
- No delta/binary-diff updates; artifacts download whole
  (resumable). No update server; metadata is a static file.
- The shell must supply the OS version for min-OS checks; unknown
  OS version means a min-OS-gated update is not offered.
- Model pack updates are per-file atomic, not whole-pack
  transactional; interruption can leave a part-updated pack that
  a re-run repairs.

## version.json on the project page (0.5.5)

From 0.5.5 this metadata document is published
at <https://4rsh14.github.io/avatype/version.json>, generated by
`scripts/generate-version-json.py` in the local signing step of
the release (the same step that signs the Android APK, since CI
has no signing secrets; `.github/workflows/release.yml` itself
does not generate or deploy it) from the actual release
artifacts and the signed Android APK (sizes and SHA-256 computed
from the files, Android package id + signing-certificate
fingerprint + versionCode included, `min_supported_version`
0.5.1). Generation fails closed if any artifact is missing, so
the document cannot drift from the release it describes. The
in-app updater client that checks it on launch (throttled,
opt-out, no telemetry; Android PackageInstaller prompt after
hash + certificate verification; desktop verified installer
download; iOS notice + link only) ships in the following
release — 0.5.5 itself does not yet check it, and no shell
performs network update checks by default.

Tauri updater signing keypair was generated by the release
tooling itself (2026-12-31): the public key is in
`apps/desktop/src-tauri/tauri.conf.json` (`plugins.updater`,
endpoint `https://4rsh14.github.io/avatype/latest.json`); the
private key and its password live only in the maintainer's
private signing directory outside the repository (0600, same
handling as the Android keystore, never committed or logged).
CI has no authenticated route to receive it as a secret, so
updater artifacts are signed locally in the release step, like
Android signing, and `latest.json` is published to gh-pages
alongside `version.json` starting with the release that wires
the desktop updater plugin (the release after 0.5.5).
