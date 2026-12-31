#!/usr/bin/env python3
"""Collect exactly the desktop installers Tauri produced, nothing else.

Usage:
    collect-desktop-artifacts.py --bundle-root DIR --label LABEL \
        --version X.Y.Z --out DIR

LABEL is one of linux-x86_64, windows-x86_64, macos-arm64,
macos-x86_64. For each label the expected installer set is fixed
(Linux: AppImage+DEB+RPM, Windows: MSI+NSIS exe, macOS: DMG).
Exactly one file per extension must exist, its filename must carry
an architecture token matching the label, and it must be non-empty.

macOS labels additionally collect the Tauri updater artifact
AvaType-<version>-<label>.app.tar.gz: the bundler's own
.app.tar.gz when it produced one (signed build with
createUpdaterArtifacts), otherwise a tar.gz of the exactly-one
.app bundle with the .app at the archive root, which is the
layout the updater plugin extracts. CI builds unsigned (the
updater private key never enters CI), so the archive is made
here and signed locally in the release step. Linux/Windows
updater artifacts need no extra file: the AppImage and the NSIS
setup exe are themselves the updater artifacts.

Bundler helpers are never installers and are excluded by name:
linuxdeploy and its plugins / appimagetool AppImages that Tauri's
Linux bundler drops next to the real AppImage. Anything else
(tarballs, .app bundles, temp files) is ignored by extension.

Output names are canonical and unique:
AvaType-<version>-<label>.<ext> (NSIS: ...-setup.exe).
Fails closed on missing, duplicate, mis-architectured or colliding
artifacts instead of shipping whatever a glob happened to match.
"""
import argparse
import pathlib
import shutil
import sys
import tarfile
import tempfile

EXPECTED = {
    "linux-x86_64": [".AppImage", ".deb", ".rpm"],
    "windows-x86_64": [".msi", ".exe"],
    "macos-arm64": [".dmg"],
    "macos-x86_64": [".dmg"],
}
ARCH_TOKENS = {
    "linux-x86_64": {"amd64", "x86_64"},
    "windows-x86_64": {"x64", "x86_64"},
    "macos-arm64": {"aarch64", "arm64"},
    "macos-x86_64": {"x64", "x86_64"},
}
ALL_ARCH_TOKENS = {"amd64", "x86_64", "x64", "aarch64", "arm64", "i386", "i686"}
HELPER_PREFIXES = ("linuxdeploy", "appimagetool", "linuxdeploy-plugin")


def is_helper(path):
    name = path.name.lower()
    return name.startswith(HELPER_PREFIXES) or "linuxdeploy" in name


def collect_macos_updater(root, label, version, out):
    """Return an error string, or None after collecting the
    .app.tar.gz updater artifact for a macOS label."""
    dest = out / f"AvaType-{version}-{label}.app.tar.gz"
    if dest.exists():
        return f"name collision: {dest} already exists"
    archives = [p for p in root.rglob("*.app.tar.gz") if p.is_file()]
    if len(archives) > 1:
        return (f"{label} updater: expected at most 1 .app.tar.gz, "
                f"found {len(archives)}: {[str(a) for a in archives]}")
    if archives:
        if archives[0].stat().st_size == 0:
            return f"{archives[0]}: empty file"
        shutil.copy2(archives[0], dest)
        print(f"{archives[0]} -> {dest} ({dest.stat().st_size} bytes)")
        return None
    apps = [p for p in root.rglob("*.app") if p.is_dir()]
    if len(apps) != 1:
        return (f"{label} updater: expected exactly 1 .app bundle, "
                f"found {len(apps)}: {[str(a) for a in apps]}")
    app = apps[0]
    # .app at the archive root, symlinks and modes preserved:
    # the layout the Tauri updater extracts and swaps in.
    with tarfile.open(dest, "w:gz") as tar:
        tar.add(app, arcname=app.name, recursive=True)
    if dest.stat().st_size == 0:
        return f"{dest}: empty updater archive"
    print(f"{app} -> {dest} ({dest.stat().st_size} bytes)")
    return None


def self_test():
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp, "bundle")
        app = root / "macos" / "AvaType.app" / "Contents" / "MacOS"
        app.mkdir(parents=True)
        (app / "avatype-desktop").write_bytes(b"binary")
        (root / "dmg" / "AvaType_9.9.9_aarch64.dmg").parent.mkdir(
            parents=True)
        (root / "dmg" / "AvaType_9.9.9_aarch64.dmg").write_bytes(b"dmg")
        out = pathlib.Path(tmp, "out")
        out.mkdir()
        err = collect_macos_updater(root, "macos-arm64", "9.9.9", out)
        assert err is None, err
        archive = out / "AvaType-9.9.9-macos-arm64.app.tar.gz"
        assert archive.is_file() and archive.stat().st_size > 0
        with tarfile.open(archive) as tar:
            names = tar.getnames()
        assert "AvaType.app/Contents/MacOS/avatype-desktop" in names, names
        # Collision and missing-.app both fail closed.
        assert collect_macos_updater(
            root, "macos-arm64", "9.9.9", out) is not None
        empty = pathlib.Path(tmp, "empty")
        empty.mkdir()
        assert collect_macos_updater(
            empty, "macos-x86_64", "9.9.9", out) is not None
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bundle-root")
    ap.add_argument("--label", choices=sorted(EXPECTED))
    ap.add_argument("--version")
    ap.add_argument("--out")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    for required in ("bundle_root", "label", "version", "out"):
        if getattr(args, required) is None:
            ap.error(f"--{required.replace('_', '-')} is required")
    version = args.version.lstrip("v")
    root = pathlib.Path(args.bundle_root)
    out = pathlib.Path(args.out)
    if not root.is_dir():
        print(f"error: bundle root {root} does not exist", file=sys.stderr)
        return 1
    out.mkdir(parents=True, exist_ok=True)

    errors = []
    for ext in EXPECTED[args.label]:
        candidates = [p for p in root.rglob(f"*{ext}")
                      if p.is_file() and not is_helper(p)]
        helpers = [p for p in root.rglob(f"*{ext}")
                   if p.is_file() and is_helper(p)]
        for h in helpers:
            print(f"excluded bundler helper (not an installer): {h}")
        if len(candidates) != 1:
            errors.append(
                f"{args.label} {ext}: expected exactly 1 installer, "
                f"found {len(candidates)}: {[str(c) for c in candidates]}")
            continue
        src = candidates[0]
        if src.stat().st_size == 0:
            errors.append(f"{src}: empty file")
            continue
        tokens = {t for t in ALL_ARCH_TOKENS
                  if t in src.name.lower().replace("-", "_").split("_")
                  or f"_{t}" in src.name.lower() or f".{t}." in src.name.lower()
                  or f"-{t}" in src.name.lower()}
        if not tokens & ARCH_TOKENS[args.label]:
            errors.append(
                f"{src}: filename carries no {args.label} architecture "
                f"token (found {sorted(tokens) or 'none'}, expected one of "
                f"{sorted(ARCH_TOKENS[args.label])})")
            continue
        suffix = "-setup.exe" if ext == ".exe" else ext
        dest = out / f"AvaType-{version}-{args.label}{suffix}"
        if dest.exists():
            errors.append(f"name collision: {dest} already exists")
            continue
        shutil.copy2(src, dest)
        print(f"{src} -> {dest} ({dest.stat().st_size} bytes)")

    if args.label.startswith("macos-"):
        err = collect_macos_updater(root, args.label, version, out)
        if err:
            errors.append(err)

    if errors:
        print("artifact collection FAILED:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
