#!/bin/sh
# AvaType installer (Linux/macOS) — download, verify SHA-256, install.
#
# Preferred usage is download-then-run so you can inspect this
# script first (see docs/en/install.md). It downloads the matching
# artifact AND SHA256SUMS.txt from the GitHub Release and refuses
# to install anything whose checksum does not verify.
#
# Usage:
#   sh install.sh [--version X.Y.Z] [--agent] [--format FMT]
#                 [--prefix DIR] [--dry-run]
#   --version   release version (default: latest published)
#   --agent     also install avatype-agent (needs a release that
#               contains agent archives, i.e. 0.5.0+; older
#               releases report that honestly)
#   --format    linux: appimage (default) | deb | rpm
#   --prefix    install dir for AppImage/agent (default ~/.local)
#   --dry-run   print the plan, download/install nothing
#
# Environment overrides (used by tests): AVATYPE_OS, AVATYPE_ARCH,
# AVATYPE_INSTALL_FIXTURE_DIR (local dir standing in for the
# release download area; no network is used then).
set -eu

REPO="4rsh14/avatype"
VERSION=""
WANT_AGENT=0
FORMAT="appimage"
PREFIX="${HOME}/.local"
DRY_RUN=0

while [ $# -gt 0 ]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --agent) WANT_AGENT=1; shift ;;
    --format) FORMAT="$2"; shift 2 ;;
    --prefix) PREFIX="$2"; shift 2 ;;
    --dry-run) DRY_RUN=1; shift ;;
    -h|--help) sed -n '2,24p' "$0"; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; exit 2 ;;
  esac
done

OS="${AVATYPE_OS:-$(uname -s)}"
ARCH="${AVATYPE_ARCH:-$(uname -m)}"
case "$OS" in
  Linux) OS_KEY="linux" ;;
  Darwin) OS_KEY="macos" ;;
  *) echo "error: unsupported OS: $OS (Windows: use scripts/install.ps1)" >&2; exit 1 ;;
esac
case "$ARCH" in
  x86_64|amd64) ARCH_KEY="x86_64" ;;
  arm64|aarch64) ARCH_KEY="arm64" ;;
  *) echo "error: unsupported architecture: $ARCH" >&2; exit 1 ;;
esac
if [ "$OS_KEY" = "linux" ] && [ "$ARCH_KEY" != "x86_64" ]; then
  echo "error: no published Linux $ARCH_KEY build exists yet" >&2; exit 1
fi

resolve_version() {
  if [ -n "$VERSION" ]; then echo "$VERSION"; return; fi
  if [ -n "${AVATYPE_INSTALL_FIXTURE_DIR:-}" ]; then
    echo "error: --version is required with AVATYPE_INSTALL_FIXTURE_DIR" >&2
    exit 1
  fi
  api="https://api.github.com/repos/${REPO}/releases/latest"
  tag=$(curl -fsSL "$api" | sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' | head -1)
  if [ -z "$tag" ]; then
    echo "error: could not resolve latest release; pass --version X.Y.Z" >&2
    exit 1
  fi
  echo "${tag#v}"
}

if [ "$DRY_RUN" = "1" ] && [ -z "$VERSION" ]; then
  VERSION="<latest published>"
else
  VERSION=$(resolve_version)
fi

case "$OS_KEY" in
  linux)
    case "$FORMAT" in
      appimage) DESKTOP="AvaType-${VERSION}-linux-x86_64.AppImage" ;;
      deb) DESKTOP="AvaType-${VERSION}-linux-x86_64.deb" ;;
      rpm) DESKTOP="AvaType-${VERSION}-linux-x86_64.rpm" ;;
      *) echo "error: --format must be appimage|deb|rpm on Linux" >&2; exit 2 ;;
    esac
    AGENT="AvaType-Agent-${VERSION}-linux-x86_64.tar.gz"
    ;;
  macos)
    DESKTOP="AvaType-${VERSION}-macos-${ARCH_KEY}.dmg"
    AGENT="AvaType-Agent-${VERSION}-macos-${ARCH_KEY}.tar.gz"
    ;;
esac

BASE="https://github.com/${REPO}/releases/download/v${VERSION}"
echo "AvaType installer plan:"
echo "  os/arch : ${OS_KEY}/${ARCH_KEY}"
echo "  version : ${VERSION}"
echo "  desktop : ${DESKTOP}"
[ "$WANT_AGENT" = "1" ] && echo "  agent   : ${AGENT}"
echo "  source  : ${BASE}/ (+ SHA256SUMS.txt, verified before install)"
echo "  prefix  : ${PREFIX}"
if [ "$DRY_RUN" = "1" ]; then
  echo "dry-run: nothing downloaded or installed."
  exit 0
fi

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT INT TERM

fetch() { # file
  if [ -n "${AVATYPE_INSTALL_FIXTURE_DIR:-}" ]; then
    cp "${AVATYPE_INSTALL_FIXTURE_DIR}/$1" "${WORK}/$1"
  else
    curl -fSL --retry 3 -o "${WORK}/$1" "${BASE}/$1"
  fi
}

sha256_of() { # file -> hash
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

verify() { # file
  expected=$(awk -v f="$1" '$2 == f || $2 == "*" f {print $1}' "${WORK}/SHA256SUMS.txt" | head -1)
  if [ -z "$expected" ]; then
    echo "error: $1 is not listed in SHA256SUMS.txt of release v${VERSION}." >&2
    if [ "$1" = "$AGENT" ]; then
      echo "       Agent archives ship from 0.5.0; v${VERSION} does not contain one." >&2
    fi
    exit 1
  fi
  actual=$(sha256_of "${WORK}/$1")
  if [ "$actual" != "$expected" ]; then
    echo "error: SHA-256 mismatch for $1" >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    echo "Refusing to install." >&2
    exit 1
  fi
  echo "verified SHA-256: $1"
}

fetch "SHA256SUMS.txt"
fetch "$DESKTOP"
verify "$DESKTOP"
if [ "$WANT_AGENT" = "1" ]; then
  fetch "$AGENT"
  verify "$AGENT"
fi

# --- install desktop ---
case "$DESKTOP" in
  *.AppImage)
    mkdir -p "${PREFIX}/bin"
    install -m 755 "${WORK}/${DESKTOP}" "${PREFIX}/bin/avatype"
    echo "installed: ${PREFIX}/bin/avatype (ensure ${PREFIX}/bin is on PATH)"
    ;;
  *.deb)
    echo "installing .deb (sudo may ask for your password)..."
    sudo apt install -y "${WORK}/${DESKTOP}"
    ;;
  *.rpm)
    echo "installing .rpm (sudo may ask for your password)..."
    sudo dnf install -y "${WORK}/${DESKTOP}" || sudo rpm -i "${WORK}/${DESKTOP}"
    ;;
  *.dmg)
    echo "macOS: opening the DMG — drag AvaType to Applications."
    echo "First launch: right-click -> Open (ad-hoc signed, not notarized)."
    open "${WORK}/${DESKTOP}"
    ;;
esac

# --- install agent ---
if [ "$WANT_AGENT" = "1" ]; then
  mkdir -p "${PREFIX}/bin" "${WORK}/agent"
  tar -xzf "${WORK}/${AGENT}" -C "${WORK}/agent"
  found=$(find "${WORK}/agent" -name avatype-agent -type f | head -1)
  if [ -z "$found" ]; then
    echo "error: avatype-agent binary not found inside ${AGENT}" >&2; exit 1
  fi
  install -m 755 "$found" "${PREFIX}/bin/avatype-agent"
  echo "installed: ${PREFIX}/bin/avatype-agent"
  "${PREFIX}/bin/avatype-agent" --version || true
  echo "MCP config example: docs/en/agent-integration/README.md"
fi

echo "done. AvaType ${VERSION} (${OS_KEY}/${ARCH_KEY})."
