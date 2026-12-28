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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bundle-root", required=True)
    ap.add_argument("--label", required=True, choices=sorted(EXPECTED))
    ap.add_argument("--version", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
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

    if errors:
        print("artifact collection FAILED:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
