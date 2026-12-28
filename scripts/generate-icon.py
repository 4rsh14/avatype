#!/usr/bin/env python3
"""Generate the AvaType placeholder icons (no dependencies).

Writes icon.png (512x512), icon.ico (256x256 PNG-in-ICO, required by the
Windows bundler/resource compiler) and icon.icns (512x512 PNG, macOS).
Real branding will replace these; CI runs this before packaging because
binary assets are not committed yet."""
import struct, zlib, pathlib

def png(size):
    c = size / 2
    rows = []
    for y in range(size):
        row = bytearray([0])
        for x in range(size):
            dx, dy = x - c, y - c
            d = (dx * dx + dy * dy) ** 0.5
            if d < size * 150 / 512:
                r, g, b, a = 124, 92, 255, 255
            elif d < size * 190 / 512:
                r, g, b, a = 0, 194, 168, 255
            else:
                r, g, b, a = 16, 16, 20, 255
            row += bytes([r, g, b, a])
        rows.append(bytes(row))

    def chunk(t, data):
        return struct.pack(">I", len(data)) + t + data + struct.pack(">I", zlib.crc32(t + data) & 0xFFFFFFFF)

    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows)))
            + chunk(b"IEND", b""))

def ico(png256):
    # ICONDIR + one ICONDIRENTRY (width/height 0 means 256) + PNG payload.
    header = struct.pack("<HHH", 0, 1, 1)
    entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(png256), len(header) + 16)
    return header + entry + png256

def icns(png512):
    # 'ic09' is the 512x512 PNG element.
    element = b"ic09" + struct.pack(">I", len(png512) + 8) + png512
    return b"icns" + struct.pack(">I", len(element) + 8) + element

# Resolve from the script location, not the CWD: release CI runs this
# from apps/desktop, desktop-build CI from the repo root.
out_dir = pathlib.Path(__file__).resolve().parent.parent / "apps/desktop/src-tauri/icons"
out_dir.mkdir(parents=True, exist_ok=True)
for name, data in [("icon.png", png(512)), ("icon.ico", ico(png(256))), ("icon.icns", icns(png(512)))]:
    out = out_dir / name
    out.write_bytes(data)
    print(f"wrote {out} ({len(data)} bytes)")
