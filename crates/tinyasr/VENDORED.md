# Vendored TinyASR

Source of dkaraush/tinyasr at commit 39021c5372df3d311c9968583c60331e03ab097b
(API version 10), vendored unmodified except Cargo.toml packaging fields.
Vendored because the crates.io release (0.1.0) is API version 9 with a
different interface, and a git dependency clones ~1.5 GB of models.
Licence of this snapshot: GPL-3.0-or-later (see LICENSE). Models are
NOT vendored; they are downloaded and verified by avatype-core's
model manager.

## PENDING: update to the post-relicense upstream

Upstream relicensed TinyASR (code, quantized weights, float32
checkpoints) from GPL-3.0-or-later to Apache-2.0 on 2026-12-29
(commit ded454f, "License update from GPL-v3 to Apache 2.0", after
8bdecc4 "license exception for app stores"; later HEAD c2e03f2 was
a README mention). AvaType's own code moved to Apache-2.0 for
0.5.1 on that basis.

This vendored tree has **not** been updated yet: the upstream
fetch for the 0.5.1 licence work failed a security
execution-risk check, so the new upstream content was not checked
out, copied, built or diffed locally. Public reporting of
ded454f describes a licence-only change (LICENSE rewritten,
LICENSE-EXCEPTION.md removed, Cargo.toml licence field flipped),
but that has **not** been verified against the actual diff here —
do not treat it as verified.

Before any 0.5.1 build is distributed as Apache-2.0, someone with
approval to process the upstream content must:

1. Fetch upstream and diff 39021c5 against the chosen
   post-relicense commit (ded454f or later); record the exact
   commit here and whether code/API changed or only licence
   files.
2. Replace this tree with that snapshot (keeping AvaType
   packaging fields such as `publish = false`), so `LICENSE`
   here becomes Apache-2.0 and preserve upstream
   copyright/NOTICE attributions.
3. Flip the TinyASR entries in `NOTICE`,
   `THIRD_PARTY_LICENSES.md`, `scripts/generate-license-inventory.py`,
   `models/manifest.json` (`engine.commit`/`engine.license`) and
   `scripts/update-manifest.py`, and remove the PENDING notes.
4. Run the tinyasr crate tests / workspace tests and the CI
   licence gate (which fails on this GPL snapshot by design).

Until then, a combined AvaType build still carries this GPL
snapshot and must not be described or distributed as Apache-2.0.
