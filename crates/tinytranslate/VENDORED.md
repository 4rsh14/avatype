# Vendored TinyTranslate

Source of dkaraush/tinytranslate at commit
7a5531ca12c0712394664dd7dc9f94d888c9a6c5, vendored unmodified
except Cargo.toml packaging fields (`publish = false`, lint
allowances, `cdylib` dropped from crate types; upstream's
`include`/`profile.release` fields are not carried over).
Vendored because a git dependency clones ~1.45 GB of model packs.
Licence of this snapshot: Apache-2.0 for code and models (see
LICENSE). Models are NOT vendored; they are optional downloads
verified by avatype-core's model manager against
`models/tinytranslate-manifest.json`, fetched from
raw.githubusercontent.com at the same pinned commit. The
upstream `web/` directory (prebuilt wasm blobs) is deliberately
NOT vendored or shipped.

Attribution / model provenance (upstream README at the pinned
commit): models and datasets used throughout training include
Tencent Hy-MT3 and Qwen3.8 (teacher models), and the FineWeb,
FineWeb2, HPLT, Wikipedia, Aya and OpenAssistant datasets.
Upstream ships no NOTICE file; attribution is kept in AvaType's
root `NOTICE` and `THIRD_PARTY_LICENSES.md`.
