#!/usr/bin/env python3
"""Generate latest.json (Tauri updater manifest) for a release.

Published on gh-pages at
https://4rsh14.github.io/avatype/latest.json — the endpoint the
desktop Tauri updater plugin checks (apps/desktop/src-tauri/
tauri.conf.json, plugins.updater). Format is Tauri v2's static
manifest: version, notes, pub_date (RFC 3339) and per-platform
{url, signature}, where signature is the *contents* of the
artifact's .sig file (minisign, produced by `tauri signer sign`
with the maintainer's private updater key).

CI has no updater signing key by design, so this runs in the
local signing step of the release, after the release artifacts
are downloaded and each updater artifact is signed locally:

  for f in AvaType-0.5.6-linux-x86_64.AppImage \\
           AvaType-0.5.6-windows-x86_64-setup.exe \\
           AvaType-0.5.6-macos-arm64.app.tar.gz \\
           AvaType-0.5.6-macos-x86_64.app.tar.gz; do
    npx tauri signer sign -k "$TAURI_SIGNING_PRIVATE_KEY" \\
        -p "$TAURI_SIGNING_PRIVATE_KEY_PASSWORD" "$f"
    # writes "$f.sig" next to the artifact
  done
  python3 scripts/generate-latest-json.py --version 0.5.6 \\
      --assets-dir /path/to/release-assets \\
      --notes-file release-notes.md \\
      --published-at 2026-12-31T00:00:00Z --out latest.json

Updater artifacts (Tauri v2): Linux = the AppImage itself,
Windows = the NSIS setup exe, macOS = the .app.tar.gz bundle
archive collected by scripts/collect-desktop-artifacts.py.
deb/rpm/MSI/DMG installs are not in this manifest: deb/rpm
installs use the version.json guidance path in-app, and the
MSI/DMG remain manual downloads.

Fail-closed: every artifact and every .sig must exist, be
non-empty, and the .sig must look like a minisign signature
(base64 of the two-line "untrusted comment:" document the Tauri
signer emits) — a partial or unsigned latest.json must never
publish, because clients would offer an update they then
refuse (or worse, one signed by the wrong key). Stdlib only.
``--self-test`` checks generation against temp files.
"""

import argparse
import base64
import binascii
import datetime
import json
import os
import pathlib
import sys
import tempfile

REPO = "4rsh14/avatype"

# Tauri updater platform key -> release asset filename template.
PLATFORMS = {
    "linux-x86_64": "AvaType-{version}-linux-x86_64.AppImage",
    "windows-x86_64": "AvaType-{version}-windows-x86_64-setup.exe",
    "darwin-aarch64": "AvaType-{version}-macos-arm64.app.tar.gz",
    "darwin-x86_64": "AvaType-{version}-macos-x86_64.app.tar.gz",
}


def read_signature(sig_path):
    """Return the .sig file contents, validated as minisign.

    `tauri signer sign` writes base64 text; decoding it yields
    the minisign document whose first line starts with
    "untrusted comment:". Anything else (empty file, HTML error
    page saved by mistake, a truncated paste) fails closed.
    """
    if not os.path.isfile(sig_path):
        raise SystemExit(f"missing signature file: {sig_path}")
    text = pathlib.Path(sig_path).read_text(encoding="utf-8").strip()
    if not text:
        raise SystemExit(f"empty signature file: {sig_path}")
    try:
        decoded = base64.b64decode(text, validate=True)
    except (binascii.Error, ValueError):
        raise SystemExit(
            f"signature is not valid base64: {sig_path}") from None
    if not decoded.startswith(b"untrusted comment:"):
        raise SystemExit(
            f"signature does not look like minisign output: {sig_path}")
    return text


def build(version, assets_dir, notes, published_rfc3339):
    base = f"https://github.com/{REPO}/releases/download/v{version}"
    a = pathlib.Path(assets_dir)
    platforms = {}
    for key, template in PLATFORMS.items():
        name = template.format(version=version)
        artifact = a / name
        if not artifact.is_file():
            raise SystemExit(f"missing updater artifact: {artifact}")
        if artifact.stat().st_size == 0:
            raise SystemExit(f"empty updater artifact: {artifact}")
        platforms[key] = {
            "url": f"{base}/{name}",
            "signature": read_signature(str(artifact) + ".sig"),
        }
    return {
        "version": version,
        "notes": notes,
        "pub_date": published_rfc3339,
        "platforms": platforms,
    }


def parse_published(value):
    """ISO-8601 or unix seconds -> RFC 3339 UTC (Tauri pub_date)."""
    if value is None:
        dt = datetime.datetime.now(datetime.timezone.utc)
    else:
        try:
            dt = datetime.datetime.fromtimestamp(
                int(value), datetime.timezone.utc)
        except ValueError:
            dt = datetime.datetime.fromisoformat(
                value.replace("Z", "+00:00"))
            if dt.tzinfo is None:
                dt = dt.replace(tzinfo=datetime.timezone.utc)
            dt = dt.astimezone(datetime.timezone.utc)
    return dt.strftime("%Y-%m-%dT%H:%M:%SZ")


def fake_sig(label):
    doc = (f"untrusted comment: signature from tauri secret key\n"
           f"RWQ{label}\n"
           f"trusted comment: timestamp:0\tfile:{label}\n"
           f"global{label}\n")
    return base64.b64encode(doc.encode()).decode()


def self_test():
    with tempfile.TemporaryDirectory() as tmp:
        for key, template in PLATFORMS.items():
            name = template.format(version="9.9.9")
            pathlib.Path(tmp, name).write_bytes(b"x" * 123)
            pathlib.Path(tmp, name + ".sig").write_text(fake_sig(key))
        doc = build("9.9.9", tmp, "notes here",
                    parse_published("2026-12-31T00:00:00Z"))
        assert doc["version"] == "9.9.9"
        assert doc["notes"] == "notes here"
        assert doc["pub_date"] == "2026-12-31T00:00:00Z"
        assert set(doc["platforms"]) == {
            "linux-x86_64", "windows-x86_64",
            "darwin-aarch64", "darwin-x86_64"}
        for key, entry in doc["platforms"].items():
            assert entry["url"].startswith(
                "https://github.com/4rsh14/avatype/releases/download/v9.9.9/")
            assert base64.b64decode(entry["signature"]).startswith(
                b"untrusted comment:")
        assert parse_published("1767225600") == "2026-01-01T00:00:00Z"
        # Missing artifact must fail closed.
        os.unlink(pathlib.Path(
            tmp, PLATFORMS["linux-x86_64"].format(version="9.9.9")))
        try:
            build("9.9.9", tmp, "", doc["pub_date"])
        except SystemExit:
            pass
        else:
            raise AssertionError("missing artifact did not fail")
        # Missing / bogus signature must fail closed.
        name = PLATFORMS["windows-x86_64"].format(version="9.9.9")
        pathlib.Path(tmp, PLATFORMS["linux-x86_64"].format(
            version="9.9.9")).write_bytes(b"x")
        pathlib.Path(tmp, PLATFORMS["linux-x86_64"].format(
            version="9.9.9") + ".sig").write_text(fake_sig("linux-x86_64"))
        os.unlink(pathlib.Path(tmp, name + ".sig"))
        try:
            build("9.9.9", tmp, "", doc["pub_date"])
        except SystemExit:
            pass
        else:
            raise AssertionError("missing .sig did not fail")
        pathlib.Path(tmp, name + ".sig").write_text("not a signature!!")
        try:
            build("9.9.9", tmp, "", doc["pub_date"])
        except SystemExit:
            pass
        else:
            raise AssertionError("bogus .sig did not fail")
    print("self-test ok")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--version")
    ap.add_argument("--assets-dir")
    ap.add_argument("--notes", default="")
    ap.add_argument("--notes-file",
                    help="read release notes from this file instead")
    ap.add_argument("--published-at",
                    help="ISO-8601 or unix seconds (default: now)")
    ap.add_argument("--out", default="latest.json")
    args = ap.parse_args(argv)
    if args.self_test:
        self_test()
        return 0
    for required in ("version", "assets_dir"):
        if getattr(args, required) is None:
            ap.error(f"--{required.replace('_', '-')} is required")
    notes = args.notes
    if args.notes_file:
        notes = pathlib.Path(args.notes_file).read_text(
            encoding="utf-8").strip()
    doc = build(args.version, args.assets_dir, notes,
                parse_published(args.published_at))
    pathlib.Path(args.out).write_text(
        json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8")
    print(f"wrote {args.out}: version {args.version}, "
          f"{len(doc['platforms'])} platforms")
    return 0


if __name__ == "__main__":
    sys.exit(main())
