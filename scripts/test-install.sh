#!/bin/sh
# Fixture tests for scripts/install.sh — no network, no real
# release. Builds a fake release area (AppImage + agent archive +
# SHA256SUMS.txt) and exercises: dry-run plan, verified install,
# checksum-mismatch refusal, missing-agent honesty, macOS plan.
set -eu
cd "$(dirname "$0")/.."
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT INT TERM
FIX="$TMP/release"
mkdir -p "$FIX" "$TMP/agent-src" "$TMP/prefix"

printf 'fake-appimage\n' > "$FIX/AvaType-9.9.9-linux-x86_64.AppImage"
printf '#!/bin/sh\necho avatype-agent 9.9.9\n' > "$TMP/agent-src/avatype-agent"
chmod +x "$TMP/agent-src/avatype-agent"
tar -czf "$FIX/AvaType-Agent-9.9.9-linux-x86_64.tar.gz" \
  -C "$TMP/agent-src" avatype-agent
(cd "$FIX" && sha256sum AvaType-9.9.9-linux-x86_64.AppImage \
  AvaType-Agent-9.9.9-linux-x86_64.tar.gz > SHA256SUMS.txt)

pass=0
ok() { pass=$((pass + 1)); echo "ok $pass - $1"; }

# 1. dry-run plan, no version (no network)
out=$(sh scripts/install.sh --dry-run)
echo "$out" | grep -q "dry-run: nothing downloaded" || { echo "FAIL dry-run"; exit 1; }
ok "dry-run plan"

# 2. verified install of desktop + agent from fixture
AVATYPE_INSTALL_FIXTURE_DIR="$FIX" sh scripts/install.sh \
  --version 9.9.9 --agent --prefix "$TMP/prefix" > "$TMP/install.log"
test -x "$TMP/prefix/bin/avatype" || { echo "FAIL desktop install"; cat "$TMP/install.log"; exit 1; }
test -x "$TMP/prefix/bin/avatype-agent" || { echo "FAIL agent install"; cat "$TMP/install.log"; exit 1; }
grep -q "verified SHA-256: AvaType-9.9.9-linux-x86_64.AppImage" "$TMP/install.log"
grep -q "avatype-agent 9.9.9" "$TMP/install.log"
ok "verified fixture install (desktop + agent)"

# 3. checksum mismatch must refuse
printf 'tampered\n' >> "$FIX/AvaType-9.9.9-linux-x86_64.AppImage"
if AVATYPE_INSTALL_FIXTURE_DIR="$FIX" sh scripts/install.sh \
     --version 9.9.9 --prefix "$TMP/prefix2" > "$TMP/tamper.log" 2>&1; then
  echo "FAIL: tampered artifact was installed"; exit 1
fi
grep -q "SHA-256 mismatch" "$TMP/tamper.log"
test ! -e "$TMP/prefix2/bin/avatype"
ok "checksum mismatch refused"

# restore good fixture
printf 'fake-appimage\n' > "$FIX/AvaType-9.9.9-linux-x86_64.AppImage"

# 4. agent requested but absent from release -> honest error
grep -v Agent "$FIX/SHA256SUMS.txt" > "$TMP/sums" && mv "$TMP/sums" "$FIX/SHA256SUMS.txt"
if AVATYPE_INSTALL_FIXTURE_DIR="$FIX" sh scripts/install.sh \
     --version 9.9.9 --agent --prefix "$TMP/prefix3" > "$TMP/noagent.log" 2>&1; then
  echo "FAIL: missing agent archive was accepted"; exit 1
fi
grep -q "Agent archives ship from 0.5.0" "$TMP/noagent.log"
ok "missing agent archive reported honestly"

# 5. macOS arm64 plan via overrides
out=$(AVATYPE_OS=Darwin AVATYPE_ARCH=arm64 sh scripts/install.sh \
  --dry-run --version 0.4.0 --agent)
echo "$out" | grep -q "AvaType-0.4.0-macos-arm64.dmg"
echo "$out" | grep -q "AvaType-Agent-0.4.0-macos-arm64.tar.gz"
ok "macOS arm64 plan"

# 6. unsupported arch refused
if AVATYPE_OS=Linux AVATYPE_ARCH=arm64 sh scripts/install.sh \
     --dry-run --version 0.4.0 > /dev/null 2>&1; then
  echo "FAIL: linux arm64 plan accepted"; exit 1
fi
ok "unsupported linux/arm64 refused"

echo "install.sh fixture tests: $pass passed"
