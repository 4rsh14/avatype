#!/usr/bin/env python3
"""Guard the Android install/upgrade path against signature collisions.

The bug this would have caught: the debug build used the release
applicationId (app.avatype) with a debug certificate, so a debug
install blocked the signed release APK (and vice versa) instead of
upgrading in place. Since 0.5.1 the debug build is a separate
testing app (app.avatype.debug, "AvaType Debug") that installs
alongside the signed release.

Usage (any subset; every supplied artifact is checked):
    python3 scripts/check-android-install-path.py \
        --debug-apk  apps/android/app/build/outputs/apk/debug/*.apk \
        --release-apk apps/android/app/build/outputs/apk/release/*.apk
    python3 scripts/check-android-install-path.py \
        --signed-apk AvaType-<version>-android.apk   # cert check

Checks:
  * release/signed applicationId is exactly app.avatype;
  * debug applicationId is app.avatype.debug (never the release id)
    and its label visibly says Debug;
  * release/signed versionCode > --previous-version-code (default 7,
    the 0.5.0 signed release) so signed-over-signed upgrades;
  * when a signed APK is supplied, its signing-certificate SHA-256
    matches the pinned project certificate (same keystore as every
    signed release since 0.2.1), via apksigner.

aapt2/apksigner are found via --aapt2/--apksigner, $ANDROID_HOME or
$ANDROID_SDK_ROOT build-tools, or PATH.
"""
import argparse
import glob
import os
import pathlib
import re
import shutil
import subprocess
import sys

RELEASE_ID = "app.avatype"
DEBUG_ID = "app.avatype.debug"
PINNED_CERT_SHA256 = (
    "775d4726737bbe1adb89e470739a3fefceae6d05154f76ab646f8a3b2d1edb50"
)


def find_tool(name, explicit):
    if explicit:
        return explicit
    for root in (os.environ.get("ANDROID_HOME"),
                 os.environ.get("ANDROID_SDK_ROOT")):
        if root:
            hits = sorted(glob.glob(
                str(pathlib.Path(root) / "build-tools" / "*" / name)))
            if hits:
                return hits[-1]
    return shutil.which(name)


def badging(aapt2, apk):
    out = subprocess.run([aapt2, "dump", "badging", apk],
                         capture_output=True, text=True)
    if out.returncode != 0:
        raise SystemExit(f"error: aapt2 dump badging failed for {apk}:\n"
                         f"{out.stderr.strip()}")
    pkg = re.search(r"^package: name='([^']+)' versionCode='(\d+)'",
                    out.stdout, re.M)
    label = re.search(r"^application-label:'([^']*)'", out.stdout, re.M)
    if not pkg:
        raise SystemExit(f"error: no package line in badging for {apk}")
    return {"id": pkg.group(1), "version_code": int(pkg.group(2)),
            "label": label.group(1) if label else ""}


def cert_sha256(apksigner, apk):
    out = subprocess.run([apksigner, "verify", "--print-certs", apk],
                         capture_output=True, text=True)
    if out.returncode != 0:
        raise SystemExit(f"error: apksigner verify failed for {apk}:\n"
                         f"{out.stderr.strip() or out.stdout.strip()}")
    m = re.search(r"certificate SHA-256 digest: ([0-9a-fA-F]+)", out.stdout)
    if not m:
        raise SystemExit(f"error: no certificate digest for {apk} "
                         "(unsigned?)")
    return m.group(1).lower()


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--debug-apk")
    ap.add_argument("--release-apk")
    ap.add_argument("--signed-apk",
                    help="signed release APK: id/versionCode + pinned "
                         "certificate fingerprint are asserted")
    ap.add_argument("--previous-version-code", type=int, default=7,
                    help="release versionCode must exceed this "
                         "(default 7 = signed 0.5.0)")
    ap.add_argument("--expected-cert-sha256", default=PINNED_CERT_SHA256)
    ap.add_argument("--aapt2")
    ap.add_argument("--apksigner")
    args = ap.parse_args(argv)
    if not (args.debug_apk or args.release_apk or args.signed_apk):
        ap.error("supply at least one of --debug-apk/--release-apk/"
                 "--signed-apk")

    errors, notes = [], []

    def check(cond, ok, bad):
        (notes if cond else errors).append(("ok  " if cond else "FAIL ")
                                           + (ok if cond else bad))

    aapt2 = find_tool("aapt2", args.aapt2)
    if not aapt2:
        print("error: aapt2 not found (set ANDROID_HOME or pass --aapt2)",
              file=sys.stderr)
        return 2

    debug = badging(aapt2, args.debug_apk) if args.debug_apk else None
    release = (badging(aapt2, args.release_apk)
               if args.release_apk else None)
    signed = badging(aapt2, args.signed_apk) if args.signed_apk else None

    if debug:
        check(debug["id"] == DEBUG_ID,
              f"debug applicationId {debug['id']}",
              f"debug applicationId {debug['id']!r}, expected "
              f"{DEBUG_ID!r} (same id as release + different "
              "certificate blocks install-over-previous)")
        check("debug" in debug["label"].lower(),
              f"debug label {debug['label']!r}",
              f"debug label {debug['label']!r} does not say Debug")
    for name, info in (("release", release), ("signed", signed)):
        if info:
            check(info["id"] == RELEASE_ID,
                  f"{name} applicationId {info['id']}",
                  f"{name} applicationId {info['id']!r}, expected "
                  f"{RELEASE_ID!r}")
            check(info["version_code"] > args.previous_version_code,
                  f"{name} versionCode {info['version_code']} > "
                  f"{args.previous_version_code}",
                  f"{name} versionCode {info['version_code']} must "
                  f"exceed previous signed release "
                  f"{args.previous_version_code} to upgrade in place")
    if debug and (release or signed):
        other = release or signed
        check(debug["id"] != other["id"],
              "debug and release applicationIds differ (coexist, "
              "never block each other)",
              f"debug and release share applicationId {debug['id']!r}")
    if signed:
        apksigner = find_tool("apksigner", args.apksigner)
        if not apksigner:
            print("error: apksigner not found (set ANDROID_HOME or "
                  "pass --apksigner)", file=sys.stderr)
            return 2
        digest = cert_sha256(apksigner, args.signed_apk)
        expected = args.expected_cert_sha256.replace(":", "").lower()
        check(digest == expected,
              f"signed certificate SHA-256 {digest} (pinned)",
              f"signed certificate SHA-256 {digest}, expected pinned "
              f"{expected} (a different keystore cannot upgrade "
              "existing signed installs)")

    for line in notes:
        print(line)
    for line in errors:
        print(line, file=sys.stderr)
    if errors:
        print("\nAndroid install-path check FAILED", file=sys.stderr)
        return 1
    print("\nAndroid install-path check passed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
