#!/usr/bin/env python3
"""Ensure the AvaType desktop logo icons exist (no dependencies).

The committed icons in apps/desktop/src-tauri/icons/ are the real
"voiceprint" logo rendered by brand/build_assets.py (see
brand/README.md) and are what ships. This script is only a fallback:
CI runs it before packaging, and if the committed icons are present
it leaves them untouched. Only when they are missing (or with
--force) does it redraw the same geometry with a tiny pure-Python
rasterizer, because Pillow is not guaranteed in CI. The fallback
render is the same shape but not byte-identical to the committed
artwork, which is exactly why it must not overwrite it.
"""
import pathlib
import struct
import sys
import zlib

# Geometry on a 512-unit canvas; keep in sync with brand/build_assets.py.
TILE_RADIUS = 112
BAR_CENTERS_X = [116, 186, 256, 326, 396]
BAR_HEIGHTS = [132, 220, 316, 220, 132]
BAR_WIDTH = 58
BAR_CENTER_Y = 228
LINE = (88, 412, 216, 34)  # x, y, w, h transcript line
DOT = (350, 429, 20)  # cx, cy, r cursor dot

BG = (8, 8, 13)  # #08080D (flat; committed art has a subtle lift)
ACCENT = (167, 139, 250)  # #A78BFA
ACCENT_STRONG = (196, 181, 253)  # #C4B5FD
MUTED = (142, 138, 163)  # #8E8AA3


def _in_rounded_rect(x, y, rx, ry, w, h, r):
    cx = min(max(x, rx + r), rx + w - r)
    cy = min(max(y, ry + r), ry + h - r)
    dx, dy = x - cx, y - cy
    return dx * dx + dy * dy <= r * r


def _shapes():
    shapes = [(0, 0, 512, 512, TILE_RADIUS, BG)]
    for i, (cx, h) in enumerate(zip(BAR_CENTERS_X, BAR_HEIGHTS)):
        color = ACCENT_STRONG if i == 2 else ACCENT
        shapes.append(
            (cx - BAR_WIDTH / 2, BAR_CENTER_Y - h / 2, BAR_WIDTH, h,
             BAR_WIDTH / 2, color)
        )
    shapes.append((*LINE, LINE[3] / 2, MUTED))
    shapes.append((DOT[0] - DOT[2], DOT[1] - DOT[2], DOT[2] * 2, DOT[2] * 2,
                   DOT[2], ACCENT_STRONG))
    return shapes


def png(size):
    ss = 2  # supersample for antialiased edges
    scale = 512 / (size * ss)
    shapes = _shapes()
    rows = []
    for py in range(size):
        row = bytearray([0])
        for px in range(size):
            r = g = b = a = 0
            for sy in range(ss):
                y = (py * ss + sy + 0.5) * scale
                for sx in range(ss):
                    x = (px * ss + sx + 0.5) * scale
                    color = None
                    for rx, ry, w, h, rad, c in reversed(shapes):
                        if (rx <= x <= rx + w and ry <= y <= ry + h
                                and _in_rounded_rect(x, y, rx, ry, w, h, rad)):
                            color = c
                            break
                    if color is not None:
                        r += color[0]
                        g += color[1]
                        b += color[2]
                        a += 255
            n = ss * ss
            if a:
                # Un-premultiply so edge pixels keep the true hue.
                row += bytes([r * 255 // a, g * 255 // a, b * 255 // a, a // n])
            else:
                row += bytes([0, 0, 0, 0])
        rows.append(bytes(row))

    def chunk(t, data):
        return (struct.pack(">I", len(data)) + t + data
                + struct.pack(">I", zlib.crc32(t + data) & 0xFFFFFFFF))

    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows)))
            + chunk(b"IEND", b""))


def ico(png256):
    header = struct.pack("<HHH", 0, 1, 1)
    entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32,
                        len(png256), len(header) + 16)
    return header + entry + png256


def icns(png512):
    element = b"ic09" + struct.pack(">I", len(png512) + 8) + png512
    return b"icns" + struct.pack(">I", len(element) + 8) + element


# Resolve from the script location, not the CWD: release CI runs this
# from apps/desktop, desktop-build CI from the repo root.
out_dir = (pathlib.Path(__file__).resolve().parent.parent
           / "apps/desktop/src-tauri/icons")
out_dir.mkdir(parents=True, exist_ok=True)
targets = ["icon.png", "icon.ico", "icon.icns"]
if "--force" not in sys.argv and all((out_dir / n).exists() for n in targets):
    print(f"committed logo icons present in {out_dir}; keeping them "
          "(pass --force to redraw with the fallback rasterizer)")
    raise SystemExit(0)
for name, data in [("icon.png", png(512)), ("icon.ico", ico(png(256))),
                   ("icon.icns", icns(png(512)))]:
    out = out_dir / name
    out.write_bytes(data)
    print(f"wrote {out} ({len(data)} bytes)")
