# Third-party licences

AvaType's own code is **Apache-2.0** from 0.5.1 (see `LICENSE`);
releases ≤0.5.0 were GPL-3.0-or-later and copies already
distributed remain so. This file lists the third-party components
AvaType contains, downloads, or invokes, the licence each one
keeps, and where its source lives. Components keep their own
licences; see `LICENSE_COMPATIBILITY_REPORT.md` for the analysis,
including the 0.5.1 copyleft audit summarised below.

The vendored TinyASR snapshot in this tree is upstream commit
`c2e03f2` (2026-12-29), after upstream relicensed to Apache-2.0
on 2026-12-29 (`ded454f`). Diffing the previous vendored commit
`39021c5` against `c2e03f2` shows licence/README changes only —
no code or API changes. See `crates/tinyasr/VENDORED.md`.

This is a summary, not a substitute for the licence texts. The
machine-readable inventory is generated from the committed
lockfiles and the pinned model manifest:

```sh
python3 scripts/generate-license-inventory.py                 # JSON
python3 scripts/generate-license-inventory.py --format markdown
python3 scripts/generate-sbom.py                              # CycloneDX SBOM
```

At the time of writing (0.5.1 licence audit, 2026-12-30) the
inventory contains 832 entries: 701 Cargo packages across the two
`Cargo.lock` files (180 in the root lockfile, 521 in
`apps/desktop/src-tauri/Cargo.lock`; many crates appear in both),
85 npm packages, 38 TinyASR model packs plus 3 shared model files
and the engine entry, and 4 components that appear in no lockfile
(FFmpeg, YODAS, the conditional rmcp SDK, and optional translation
providers). Regenerate after any dependency change; do not
hand-edit counts into release notes without regenerating.

## Copyleft audit for Apache-2.0 distribution (2026-12-30)

Checked against the locked dependency sets; the CI licence gate
(`security.yml`, cargo-license over both lockfiles) now fails on
any copyleft-only Rust dependency, so this cannot silently regress.

- **Rust, root workspace** (`Cargo.lock`, 180 locked): no
  third-party GPL/LGPL/AGPL/EPL/EUPL/CDDL-only crate. Licences are
  MIT/Apache-2.0 duals, MIT, Apache-2.0, ISC, BSD-3-Clause, Zlib,
  Unlicense, 0BSD, Unicode-3.0, CDLA-Permissive-2.0 — plus
  `r-efi` (MIT OR Apache-2.0 OR LGPL-2.1-or-later; AvaType takes
  it under MIT/Apache-2.0) and the vendored TinyASR snapshot
  (Apache-2.0 @ `c2e03f2`). AvaType's own crates are Apache-2.0.
- **Rust, desktop** (`apps/desktop/src-tauri/Cargo.lock`, 521
  locked): same permissive picture, plus five **MPL-2.0** crates —
  `cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`,
  `option-ext` — pulled in via `tauri-utils`/`wry` → `dom_query`
  and `dirs` → `dirs-sys`, so MPL code **is** linked into the
  desktop binary (`cssparser-macros` is a proc-macro, build-time
  only). MPL-2.0 is file-level copyleft: §3.2/§3.3 allow
  distributing the executable form as part of a larger work under
  other terms (here Apache-2.0), provided recipients are informed
  how to obtain the MPL source and notices are kept. The locked
  crates.io versions in the lockfile plus this file/inventory are
  that mechanism. Source headers in the local registry copies
  carry the Exhibit A notice only; no Exhibit B "Incompatible
  With Secondary Licenses" marking was found attached to their
  source files (the phrase appears only inside the MPL licence
  text itself, as the Exhibit B template).
- **Desktop npm** (`package-lock.json`, 85 locked): MIT (34),
  Apache-2.0 (23), Apache-2.0 OR MIT (13), MIT OR Apache-2.0 (1),
  MPL-2.0 (12), ISC (1), BSD-3-Clause (1). All 12 MPL-2.0 entries
  are `lightningcss` 1.33.0 plus its 11 platform binaries, reached
  only through `vite`, and every one is marked `dev: true` in the
  lockfile: build-time CSS transformation only, **not bundled**
  into the shipped frontend. (Their Exhibit B marking was not
  inspected because the packages are not installed here and are
  not distributed; check before ever shipping them.)
- **Android Gradle**: only `androidx.core:core-ktx` and
  `androidx.appcompat:appcompat` ship (Apache-2.0, with their
  AndroidX transitives); `junit:junit:4.13.2` is EPL-1.0 and
  test-only, not in the APK. No committed Gradle lockfile yet —
  a known inventory gap.
- **iOS**: no third-party Swift dependencies; Apple system
  frameworks plus AvaType's own FFI library only.
- **FFmpeg/FFprobe**: external system binaries, never bundled or
  linked (see table). Their licence does not attach to AvaType
  unless that changes.
- **Models**: TinyASR weights Apache-2.0 upstream since
  2026-12-29 (pinned HF revision predates it — repin pending hash
  verification); Silero VAD MIT; YODAS v3 CC BY 3.0 attribution
  stays.

Conclusion: with the vendored TinyASR snapshot updated to the
post-relicense `c2e03f2`, no locked dependency blocks Apache-2.0
distribution of AvaType's own code; MPL-2.0 components keep their
file-level obligations as noted.

## Components

| Component | Licence | How AvaType uses it | Source / attribution |
|---|---|---|---|
| TinyASR engine | Apache-2.0 (vendored snapshot @ `c2e03f2`, 2026-12-29; upstream relicensed 2026-12-29 in `ded454f`) | Vendored unmodified (except `Cargo.toml` packaging fields), statically linked into core/CLI/FFI/desktop/Android/iOS builds | `crates/tinyasr/` in this repo; upstream https://github.com/dkaraush/tinyasr (API version 10); see `crates/tinyasr/VENDORED.md` and its `LICENSE` |
| TinyASR INT4 model weights (38 packs, 73 language codes) | Apache-2.0 upstream since 2026-12-29; pinned HF revision (2026-12-28) predates the relicense, repin pending hash verification | **Not bundled.** Downloaded at runtime from the pinned manifest (`models/manifest.json`, SHA-256 verified) | Published by TelegramMessenger on Hugging Face (`TelegramMessenger/TinyASR`, revision pinned in the manifest) |
| `tinylid.bin`, `tinypar.tpar` (shared auxiliary model files) | Apache-2.0 per upstream statement covering the models in `models/` (same pinned-revision caveat) | Downloaded at runtime with each pack, same pinned source as above | Same Hugging Face repo/revision as the model packs |
| Silero VAD model | MIT | Downloaded at runtime with each pack (`silero_vad.onnx`) | https://github.com/snakers4/silero-vad (Silero Team) |
| YODAS v3 (ESPnet) | CC BY 3.0 | Training corpus for the TinyASR models; not shipped in AvaType | Attribution in `NOTICE`; keep it wherever the models are described or redistributed |
| Rust dependencies (crates.io) | Mostly MIT and/or Apache-2.0, some BSD/ISC/Unicode-3.0/Zlib/Unlicense/CDLA-Permissive-2.0, MPL-2.0 in the desktop tree — **per crate**, see audit above | Linked into the Rust binaries/libraries | `Cargo.lock` and `apps/desktop/src-tauri/Cargo.lock` (name, version, checksum). `Cargo.lock` records no licence field, so the inventory honestly reports "see crate metadata"; resolve real licences from crate metadata (e.g. the CI cargo-license step) and each crate's licence files |
| Tauri 2 and plugins (`tauri`, `tauri-plugin-global-shortcut`, `tauri-plugin-single-instance`, `tauri-plugin-updater`, `tauri-plugin-process`, `tauri-build`) | MIT OR Apache-2.0 (per upstream crate metadata) | Desktop shell (Rust side) | crates.io via `apps/desktop/src-tauri/Cargo.lock` |
| Desktop frontend dependencies (React, ReactDOM, `@tauri-apps/api`, `@tauri-apps/plugin-global-shortcut`, `@tauri-apps/plugin-updater`, `@tauri-apps/plugin-process`; dev: Vite, TypeScript, `@tauri-apps/cli`, `@vitejs/plugin-react`, `@types/*`) | Per `package-lock.json` licence fields: MIT (34), Apache-2.0 (23), Apache-2.0 OR MIT (13), MIT OR Apache-2.0 (3), MPL-2.0 (12, build-time only — see audit), ISC (1), BSD-3-Clause (1) across all 87 locked npm packages | Bundled into the desktop frontend (runtime deps) or build-time only (dev deps) | `apps/desktop/package-lock.json` (resolved URL, integrity hash, and licence per package) |
| Android dependencies | AndroidX Apache-2.0 (shipped); JUnit 4 EPL-1.0 (test-only) | Android app + IME | Versions pinned in `apps/android` Gradle build files; no committed lockfile yet |
| iOS dependencies | Apple system frameworks only | iOS app + keyboard extension | `apps/ios/project.yml`; no third-party Swift packages |
| FFmpeg / FFprobe (media features) | **Depends on the build**: LGPL-2.1-or-later for a default build; GPL-2.0-or-later / GPL-3.0-or-later if built with `--enable-gpl` (required by e.g. libx264/libx265); `--enable-nonfree` builds are not redistributable | **External system binaries only.** Invoked as separate processes; not bundled, not linked, not downloaded by AvaType | The user's own system installation. Verify a given build with `ffmpeg -version` and `ffmpeg -buildconf`. See the FFmpeg section of `LICENSE_COMPATIBILITY_REPORT.md` before ever bundling it |
| rmcp — MCP Rust SDK | Apache-2.0 | Optional, off-by-default STDIO MCP server library in `avatype-agent` | crates.io via `Cargo.lock` |
| TinyTranslate engine | Apache-2.0 (vendored snapshot @ `7a5531c`) | Vendored unmodified (except `Cargo.toml` packaging fields), statically linked into core/CLI/FFI/desktop/Android/iOS builds; upstream `web/` prebuilt wasm NOT shipped | `crates/tinytranslate/` in this repo; upstream https://github.com/dkaraush/tinytranslate; see `crates/tinytranslate/VENDORED.md` and its `LICENSE` |
| TinyTranslate model packs (core + 82 languages, modular emb/in/out) | Apache-2.0 (code+models upstream) | **Not bundled.** Optional download at runtime after explicit user consent, from raw.githubusercontent.com at the pinned commit, pinned compressed+extracted SHA-256 in `models/tinytranslate-manifest.json` | Upstream https://github.com/dkaraush/tinytranslate @ `7a5531c`; provenance: Hy-MT3/Qwen3.8 teachers, FineWeb/FineWeb2/HPLT/Wikipedia/Aya/OpenAssistant datasets (see `NOTICE`) |
| Bergamot translation models (Mozilla Firefox Translations, fa->en + en->fa) | MPL-2.0 | **Not bundled.** Optional download at runtime after explicit user consent, from Mozilla's public model registry bucket, pinned compressed+extracted SHA-256 in `models/translation-manifest.json` | https://github.com/mozilla/translations (models); registry https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/db/models.json |
| fxtranslate 0.5.1 (translation inference engine) | MPL-2.0 | Statically linked into avatype-core (feature `translation`, on by default; portable scalar kernel + mmap, no C++ shim compiled). File-level copyleft: source is the locked crates.io version; AvaType does not modify it | https://github.com/gregtatum/translations via `Cargo.lock` |
| Optional translation providers | Provider terms of service (user's own agreement with the provider) | Disabled by default; user-configured endpoint/key; no keys shipped, no provider SDK bundled | The user's chosen provider. AvaType grants and needs no licence for this; if a provider SDK is ever bundled it must be added here and to the lockfiles |
| App icon | AvaType's own (generated placeholder) | Shipped in the app | `scripts/generate-icon.py`; not third-party artwork (see `NOTICE`) |
| Vazirmatn font | Not bundled | Referenced as a system-font preference only | No font files ship in this release (see `NOTICE`) |
| Android/iOS system frameworks, WebKitGTK and other system libraries, Rust/Node toolchains | Their own licences | Platform/runtime libraries provided by the OS or build environment | Not in any lockfile; the SBOM states this exclusion explicitly |

## Attribution and redistribution notes

- Keep `LICENSE` (Apache-2.0) and `NOTICE` with every
  distribution, including binary-only releases, and mark changed
  files. For copies of releases ≤0.5.0, the GPL-3.0-or-later terms
  of those copies still apply, including corresponding source.
- MIT/Apache-2.0/BSD/ISC components require their copyright and
  licence notices to be preserved. Apache-2.0 additionally
  requires preserving any upstream `NOTICE` file contents.
  Shipping this file plus the generated inventory with a release,
  and keeping crate/package licence files available from the
  locked sources, is the intended mechanism.
- MPL-2.0 Rust crates in the desktop binary (see audit) keep
  their file-level copyleft: recipients must be informed how to
  obtain their source (locked crates.io versions), and any
  modification to MPL-covered files must be made available under
  MPL-2.0. MPL-2.0 npm packages are build-time only and are not
  distributed.
- Model weights are downloaded, not bundled, but that does not
  make them licence-free: they are Apache-2.0, and anyone
  redistributing a pack (mirror, offline bundle, store asset)
  must keep the licence/attribution notices, plus the CC BY 3.0
  attribution for YODAS and the MIT notice for Silero VAD.
- Nothing in this file grants rights in any third-party component
  beyond that component's own licence.

## Keeping this file current

1. After any dependency, model-manifest, or external-tool change,
   regenerate the inventory and update the table/counts above.
2. When a new component appears in no lockfile (external binary,
   service, dataset, font, artwork), add a row here and an entry
   in `scripts/generate-license-inventory.py`'s external list.
3. Keep `NOTICE` consistent with this file. `NOTICE` is the short
   attribution shipped with the code; this file is the long form.
   If they ever disagree, that is a bug — fix both in the same
   change.
