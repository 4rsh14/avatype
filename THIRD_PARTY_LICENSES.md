# Third-party licences

AvaType as distributed is **GPL-3.0-or-later** (see `LICENSE`). This file
lists the third-party components AvaType contains, downloads, or invokes,
the licence each one keeps, and where its source lives. The presence of
permissively licensed components does **not** relicense the distribution
as MIT/Apache-2.0 or anything else; see
`LICENSE_COMPATIBILITY_REPORT.md` for the analysis.

This is a summary, not a substitute for the licence texts. The
machine-readable inventory is generated from the committed lockfiles and
the pinned model manifest:

```sh
python3 scripts/generate-license-inventory.py                 # JSON
python3 scripts/generate-license-inventory.py --format markdown
python3 scripts/generate-sbom.py                              # CycloneDX SBOM
```

At the time of writing (pre-0.3.0 lockfiles) the inventory contains 774
entries: 643 Cargo packages across the two `Cargo.lock` files (125 in
the root lockfile, 518 in `apps/desktop/src-tauri/Cargo.lock`; many
crates appear in both), 85 npm packages, 38 TinyASR model packs plus
3 shared model files and the engine entry, and 4 components that appear
in no lockfile (FFmpeg, YODAS, the conditional rmcp SDK, and optional
translation providers). Regenerate after any dependency change; do not
hand-edit counts into release notes without regenerating.

## Components

| Component | Licence | How AvaType uses it | Source / attribution |
|---|---|---|---|
| TinyASR engine | GPL-3.0-or-later | Vendored unmodified (except `Cargo.toml` packaging fields), statically linked into core/CLI/FFI/desktop/Android/iOS builds | `crates/tinyasr/` in this repo; upstream https://github.com/dkaraush/tinyasr @ `39021c5372df3d311c9968583c60331e03ab097b` (API version 10); see `crates/tinyasr/VENDORED.md` and its `LICENSE` |
| TinyASR INT4 model weights (38 packs, 73 language codes) | GPL-3.0-or-later | **Not bundled.** Downloaded at runtime from the pinned manifest (`models/manifest.json`, SHA-256 verified) | Published by TelegramMessenger on Hugging Face (`TelegramMessenger/TinyASR`, revision pinned in the manifest) |
| `tinylid.bin`, `tinypar.tpar` (shared auxiliary model files) | **Not stated** in `NOTICE` or the manifest — verify before redistribution | Downloaded at runtime with each pack, same pinned source as above | Same Hugging Face repo/revision as the model packs; flagged as unverified by the inventory script |
| Silero VAD model | MIT | Downloaded at runtime with each pack (`silero_vad.onnx`) | https://github.com/snakers4/silero-vad (Silero Team) |
| YODAS v3 (ESPnet) | CC BY 3.0 | Training corpus for the TinyASR models; not shipped in AvaType | Attribution in `NOTICE`; keep it wherever the models are described or redistributed |
| Rust dependencies (crates.io) | Mostly MIT and/or Apache-2.0, some BSD/ISC/Unicode-DFS/Zlib etc. — **per crate** | Linked into the Rust binaries/libraries | `Cargo.lock` and `apps/desktop/src-tauri/Cargo.lock` (name, version, checksum). `Cargo.lock` records no licence field, so the inventory honestly reports "see crate metadata"; resolve real licences from crate metadata (e.g. the CI cargo-license step) and each crate's licence files |
| Tauri 2 and plugins (`tauri`, `tauri-plugin-global-shortcut`, `tauri-plugin-single-instance`, `tauri-build`) | MIT OR Apache-2.0 (per upstream crate metadata; verify at pin time) | Desktop shell (Rust side) | crates.io via `apps/desktop/src-tauri/Cargo.lock` |
| Desktop frontend dependencies (React, ReactDOM, `@tauri-apps/api`, `@tauri-apps/plugin-global-shortcut`; dev: Vite, TypeScript, `@tauri-apps/cli`, `@vitejs/plugin-react`, `@types/*`) | Per `package-lock.json` licence fields: MIT (34), Apache-2.0 (23), Apache-2.0 OR MIT (13), MIT OR Apache-2.0 (1), MPL-2.0 (12), ISC (1), BSD-3-Clause (1) across all 85 locked npm packages including transitive and platform-specific optional packages | Bundled into the desktop frontend (runtime deps) or build-time only (dev deps) | `apps/desktop/package-lock.json` (resolved URL, integrity hash, and licence per package) |
| FFmpeg / FFprobe (0.3.0 media features) | **Depends on the build**: LGPL-2.1-or-later for a default build; GPL-2.0-or-later / GPL-3.0-or-later if built with `--enable-gpl` (required by e.g. libx264/libx265); `--enable-nonfree` builds are not redistributable | **External system binaries only.** Invoked as separate processes; not bundled, not linked, not downloaded by AvaType | The user's own system installation. Verify a given build with `ffmpeg -version` and `ffmpeg -buildconf`. See the FFmpeg section of `LICENSE_COMPATIBILITY_REPORT.md` before ever bundling it |
| rmcp — MCP Rust SDK (0.3.0 STDIO MCP server, *if* used) | Apache-2.0 (per upstream crate metadata; verify at pin time) | Optional, off-by-default STDIO MCP server library, if adopted | crates.io; once added it appears in `Cargo.lock` and in the generated inventory like every other crate. If the protocol is implemented by hand instead, this row must be removed |
| Optional translation providers (0.3.0) | Provider terms of service (user's own agreement with the provider) | Disabled by default; user-configured endpoint/key; no keys shipped, no provider SDK bundled | The user's chosen provider. AvaType grants and needs no licence for this; if a provider SDK is ever bundled it must be added here and to the lockfiles |
| App icon | AvaType's own (generated placeholder) | Shipped in the app | `scripts/generate-icon.py`; not third-party artwork (see `NOTICE`) |
| Vazirmatn font | Not bundled | Referenced as a system-font preference only | No font files ship in this release (see `NOTICE`) |
| Android/iOS system frameworks, WebKitGTK and other system libraries, Rust/Node toolchains | Their own licences | Platform/runtime libraries provided by the OS or build environment | Not in any lockfile; the SBOM states this exclusion explicitly. Android Gradle dependencies have no committed lockfile yet (versions pinned in build files only) — a known inventory gap |

## Attribution and redistribution notes

- Keep `LICENSE` (GPL-3.0) and `NOTICE` with every distribution,
  including binary-only releases, and keep the corresponding source
  available as the GPL requires. A link to the exact source tag/commit
  used for the build is the practical way to satisfy this.
- MIT/Apache-2.0/BSD/ISC components require their copyright and licence
  notices to be preserved. Apache-2.0 additionally requires preserving
  any upstream `NOTICE` file contents and marking changed files.
  Shipping this file plus the generated inventory with a release, and
  keeping crate/package licence files available from the locked
  sources, is the intended mechanism; whether notices must also be
  embedded in-app is an open question in the compatibility report.
- MPL-2.0 npm packages (12 in the current lockfile, build-tooling
  transitive deps) are file-level copyleft. MPL-2.0 §3.3 permits
  combination with GPL-3.0 as a "Secondary License" unless the MPL
  code is marked "Incompatible With Secondary Licenses". Verify none
  of the locked MPL packages carries that marking before relying on
  this (open question in the report).
- Model weights are downloaded, not bundled, but that does not make
  them licence-free: they are GPL-3.0-or-later, and anyone
  redistributing a pack (mirror, offline bundle, store asset) takes on
  the GPL obligations for it, plus the CC BY 3.0 attribution for YODAS
  and the MIT notice for Silero VAD.
- Nothing in this file grants rights in any third-party component
  beyond that component's own licence.

## Keeping this file current

1. After any dependency, model-manifest, or external-tool change,
   regenerate the inventory and update the table/counts above.
2. When a new component appears in no lockfile (external binary,
   service, dataset, font, artwork), add a row here and an entry in
   `scripts/generate-license-inventory.py`'s external list.
3. Keep `NOTICE` consistent with this file. `NOTICE` is the short
   attribution shipped with the code; this file is the long form. If
   they ever disagree, that is a bug — fix both in the same change.
