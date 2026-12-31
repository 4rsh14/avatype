#!/usr/bin/env python3
"""Generate version.json (update metadata, schema v1) for a release.

The file is published on gh-pages at
https://4rsh14.github.io/avatype/version.json and is the document
the in-app updater checks (client wiring ships after 0.5.5; the
metadata itself goes live with 0.5.5 so the pipeline is proven
before any client depends on it). Format matches
crates/avatype-update (see docs/en/updates.md): schema_version 1,
one stable release, per-platform artifacts with HTTPS URL, exact
size and SHA-256 computed from the actual artifact files — never
hand-typed, so it cannot drift from the release it describes.

Usage (release pipeline, after artifacts + signed Android exist):
  python3 scripts/generate-version-json.py \
      --version 0.5.5 --assets-dir /path/to/release-assets \
      --android-apk /path/to/AvaType-0.5.5-android.apk \
      --published-at 2026-12-31T00:00:00Z --out version.json

Release artifacts are expected in --assets-dir with their release
names; the signed Android APK is hosted on gh-pages (not in the
GitHub release), so it is passed separately. Any missing artifact
is a hard failure: a partial version.json must never publish.
Stdlib only. ``--self-test`` checks generation against temp files.
"""

import argparse
import hashlib
import json
import os
import pathlib
import sys
import tempfile
import time

REPO = "4rsh14/avatype"
PAGES = "https://4rsh14.github.io/avatype"
# First release whose signed Android installs upgrade in place and
# which the updater may offer upgrades from.
MIN_SUPPORTED = "0.5.1"
ANDROID_CERT_SHA256 = (
    "775d4726737bbe1adb89e470739a3fefceae6d05154f76ab646f8a3b2d1edb50"
)


def sha256_size(path):
    h = hashlib.sha256()
    size = 0
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
            size += len(chunk)
    return h.hexdigest(), size


def artifact(platform, arch, fmt, url, path, extra=None):
    if not os.path.isfile(path):
        raise SystemExit(f"missing artifact file: {path}")
    digest, size = sha256_size(path)
    if size == 0:
        raise SystemExit(f"empty artifact file: {path}")
    entry = {
        "platform": platform,
        "arch": arch,
        "format": fmt,
        "url": url,
        "size_bytes": size,
        "sha256": digest,
    }
    if extra:
        entry.update(extra)
    return entry


def build(version, assets_dir, android_apk, android_version_code,
          published_unix, generated_unix, notes):
    base = f"https://github.com/{REPO}/releases/download/v{version}"
    a = pathlib.Path(assets_dir)

    def rel(name):
        return str(a / name)

    artifacts = [
        artifact("linux", "x86_64", "app_image",
                 f"{base}/AvaType-{version}-linux-x86_64.AppImage",
                 rel(f"AvaType-{version}-linux-x86_64.AppImage")),
        artifact("linux", "x86_64", "deb",
                 f"{base}/AvaType-{version}-linux-x86_64.deb",
                 rel(f"AvaType-{version}-linux-x86_64.deb")),
        artifact("linux", "x86_64", "rpm",
                 f"{base}/AvaType-{version}-linux-x86_64.rpm",
                 rel(f"AvaType-{version}-linux-x86_64.rpm")),
        artifact("windows", "x86_64", "nsis",
                 f"{base}/AvaType-{version}-windows-x86_64-setup.exe",
                 rel(f"AvaType-{version}-windows-x86_64-setup.exe")),
        artifact("windows", "x86_64", "msi",
                 f"{base}/AvaType-{version}-windows-x86_64.msi",
                 rel(f"AvaType-{version}-windows-x86_64.msi")),
        artifact("macos", "aarch64", "dmg",
                 f"{base}/AvaType-{version}-macos-arm64.dmg",
                 rel(f"AvaType-{version}-macos-arm64.dmg")),
        artifact("macos", "x86_64", "dmg",
                 f"{base}/AvaType-{version}-macos-x86_64.dmg",
                 rel(f"AvaType-{version}-macos-x86_64.dmg")),
        artifact("linux", "x86_64", "archive",
                 f"{base}/AvaType-Agent-{version}-linux-x86_64.tar.gz",
                 rel(f"AvaType-Agent-{version}-linux-x86_64.tar.gz")),
        artifact("windows", "x86_64", "archive",
                 f"{base}/AvaType-Agent-{version}-windows-x86_64.zip",
                 rel(f"AvaType-Agent-{version}-windows-x86_64.zip")),
        artifact("macos", "aarch64", "archive",
                 f"{base}/AvaType-Agent-{version}-macos-arm64.tar.gz",
                 rel(f"AvaType-Agent-{version}-macos-arm64.tar.gz")),
        artifact("macos", "x86_64", "archive",
                 f"{base}/AvaType-Agent-{version}-macos-x86_64.tar.gz",
                 rel(f"AvaType-Agent-{version}-macos-x86_64.tar.gz")),
        # Signed Android APK lives on gh-pages next to version.json.
        # iOS has no downloadable artifact (simulator build only;
        # notice + notes_url is the honest iOS update path).
        artifact("android", "universal", "apk",
                 f"{PAGES}/AvaType-{version}-android.apk",
                 android_apk,
                 {"package_id": "app.avatype",
                  "signing_cert_sha256": ANDROID_CERT_SHA256,
                  "version_code": android_version_code}),
    ]
    return {
        "schema_version": 1,
        "generated_at_unix": generated_unix,
        "releases": [
            {
                "version": version,
                "channel": "stable",
                "notes": notes,
                "notes_url": (
                    f"https://github.com/{REPO}/blob/main/"
                    f"docs/en/release-notes-{version}.md"
                ),
                "published_at_unix": published_unix,
                "rollout_percent": 100,
                "withdrawn": False,
                "rollback": None,
                "critical": False,
                "min_supported_version": MIN_SUPPORTED,
                "artifacts": artifacts,
            }
        ],
    }


def parse_published(value):
    if value is None:
        return int(time.time())
    try:
        return int(value)
    except ValueError:
        pass
    import datetime

    dt = datetime.datetime.fromisoformat(value.replace("Z", "+00:00"))
    if dt.tzinfo is None:
        dt = dt.replace(tzinfo=datetime.timezone.utc)
    return int(dt.timestamp())


def self_test():
    with tempfile.TemporaryDirectory() as tmp:
        names = [
            "AvaType-9.9.9-linux-x86_64.AppImage",
            "AvaType-9.9.9-linux-x86_64.deb",
            "AvaType-9.9.9-linux-x86_64.rpm",
            "AvaType-9.9.9-windows-x86_64-setup.exe",
            "AvaType-9.9.9-windows-x86_64.msi",
            "AvaType-9.9.9-macos-arm64.dmg",
            "AvaType-9.9.9-macos-x86_64.dmg",
            "AvaType-Agent-9.9.9-linux-x86_64.tar.gz",
            "AvaType-Agent-9.9.9-windows-x86_64.zip",
            "AvaType-Agent-9.9.9-macos-arm64.tar.gz",
            "AvaType-Agent-9.9.9-macos-x86_64.tar.gz",
        ]
        for name in names:
            pathlib.Path(tmp, name).write_bytes(b"x" * 123)
        apk = pathlib.Path(tmp, "AvaType-9.9.9-android.apk")
        apk.write_bytes(b"y" * 456)
        doc = build("9.9.9", tmp, str(apk), 99, 1767225600,
                    1767225600, "notes")
        rel = doc["releases"][0]
        assert doc["schema_version"] == 1
        assert rel["version"] == "9.9.9"
        assert len(rel["artifacts"]) == 12
        android = [a for a in rel["artifacts"]
                   if a["platform"] == "android"][0]
        assert android["size_bytes"] == 456
        assert android["sha256"] == hashlib.sha256(b"y" * 456).hexdigest()
        assert android["package_id"] == "app.avatype"
        assert all(a["url"].startswith("https://")
                   for a in rel["artifacts"])
        # Missing artifact must fail closed.
        os.unlink(pathlib.Path(tmp, names[0]))
        try:
            build("9.9.9", tmp, str(apk), 99, 0, 0, "")
        except SystemExit:
            pass
        else:
            raise AssertionError("missing artifact did not fail")
    print("self-test ok")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--version")
    ap.add_argument("--assets-dir")
    ap.add_argument("--android-apk")
    ap.add_argument("--android-version-code", type=int)
    ap.add_argument("--published-at",
                    help="ISO-8601 or unix seconds (default: now)")
    ap.add_argument("--notes", default="")
    ap.add_argument("--out", default="version.json")
    args = ap.parse_args(argv)
    if args.self_test:
        self_test()
        return 0
    for required in ("version", "assets_dir", "android_apk",
                     "android_version_code"):
        if getattr(args, required) is None:
            ap.error(f"--{required.replace('_', '-')} is required")
    published = parse_published(args.published_at)
    doc = build(args.version, args.assets_dir, args.android_apk,
                args.android_version_code, published,
                int(time.time()), args.notes)
    pathlib.Path(args.out).write_text(
        json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8")
    print(f"wrote {args.out}: version {args.version}, "
          f"{len(doc['releases'][0]['artifacts'])} artifacts")
    return 0


if __name__ == "__main__":
    sys.exit(main())
