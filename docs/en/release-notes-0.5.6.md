# AvaType 0.5.6 release notes

In-app updater release. Android versionCode 13 / iOS build 13.

## What is new

- **Android updates itself.** On launch (at most once every
  6 hours, opt-out in settings) AvaType checks
  `version.json` on the project page. If a newer signed
  release exists, a small banner offers Update / Later /
  Skip this version. Updating downloads the signed APK
  in-app with progress, verifies its SHA-256 and signing
  certificate against the installed app, then hands it to
  Android's own installer, which shows the native
  update/cancel prompt. Nothing installs silently.
- **Desktop updates itself.** AppImage, Windows and macOS
  builds use the Tauri updater with minisign-verified
  download and install, progress, and a relaunch prompt.
  deb/rpm and other package-manager Linux installs are never
  overwritten: they get the version check plus verified
  download guidance instead.
- **iOS tells you honestly.** The main app checks and shows
  a notice with a link; iOS does not allow self-update
  outside the App Store. The keyboard extension makes no
  network requests.

No account, no telemetry: the check is a plain HTTPS GET of
a static file, sends no identifiers, and can be turned off.

## Signing honesty

Android APK/AAB are signed with the same self-signed
certificate as every release since 0.2.1 and install over
the previous signed version. macOS is ad-hoc signed and
unnotarized, Windows relies on checksums plus the updater
signature, iOS is simulator-only. Nothing is on any store.
