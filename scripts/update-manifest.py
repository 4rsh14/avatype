#!/usr/bin/env python3
"""Regenerate models/manifest.json from the Hugging Face TinyASR repo.

Pins the current HF commit revision and every pack's size + SHA-256
(LFS oid). Run when upstream publishes new models, then review the diff.
"""
import json
import urllib.request

REPO = "TelegramMessenger/TinyASR"
API = f"https://huggingface.co/api/models/{REPO}"


def get(url):
    with urllib.request.urlopen(url, timeout=60) as r:
        return json.load(r)


def main():
    meta = get(API)
    revision = meta["sha"]
    tree = get(f"{API}/tree/{revision}/models")
    files = {f["path"]: f for f in tree}

    def pack_file(path, install_as, optional=False):
        f = files[path]
        return {
            "path": path,
            "bytes": f["size"],
            "sha256": f["lfs"]["oid"],
            "install_as": install_as,
            **({"optional": True} if optional else {}),
        }

    shared = [
        pack_file("models/silero_vad.onnx.gz", "silero_vad.onnx"),
        pack_file("models/tinylid.bin.gz", "tinylid.bin"),
        pack_file("models/tinypar.tpar.gz", "tinypar.tpar", optional=True),
    ]

    packs = []
    for path in sorted(files):
        if not path.endswith(".tzf.gz"):
            continue
        pack_id = path[len("models/"):-len(".tzf.gz")]
        packs.append({
            "id": pack_id,
            "languages": pack_id.split("-"),
            **({"default": True} if pack_id == "en-fa" else {}),
            "files": [pack_file(path, f"{pack_id}.tzf")] + shared,
        })

    manifest = {
        "manifest_version": 1,
        "source": {
            "provider": "huggingface",
            "repo": REPO,
            "revision": revision,
            "pinned_at": "2026-12-28",
            "note": "Checksums are authoritative; revision is a pinned HF commit.",
            "license_note": "Pinned revision predates upstream TinyASR relicense to "
  "Apache-2.0 (2026-12-29); weights are Apache-2.0 upstream. Repin only after "
  "verifying post-relicense file hashes against this manifest.",
        },
        "engine": {
            "name": "tinyasr",
            "repo": "https://github.com/dkaraush/tinyasr",
            "commit": "39021c5372df3d311c9968583c60331e03ab097b",
            "api_version": 10,
            # Flip to Apache-2.0 only together with updating the
            # vendored tree/commit above to a post-relicense
            # upstream commit (ded454f or later).
            "license": "GPL-3.0-or-later",
            "license_note": "Vendored snapshot @39021c5 is pre-relicense GPL-3.0-or-later; "
  "upstream relicensed to Apache-2.0 on 2026-12-29 (ded454f). Update vendored "
  "tree before distributing 0.5.1 as Apache-2.0.",
        },
        "packs": packs,
    }
    with open("models/manifest.json", "w") as fh:
        json.dump(manifest, fh, indent=2, ensure_ascii=False)
        fh.write("\n")
    langs = sorted({lang for p in packs for lang in p["languages"]})
    print(f"revision {revision}")
    print(f"{len(packs)} packs, {len(langs)} languages: {' '.join(langs)}")


if __name__ == "__main__":
    main()
