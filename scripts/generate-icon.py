#!/usr/bin/env python3
"""Generate the AvaType placeholder icon (512x512 PNG, no dependencies).
Real branding will replace this; CI runs it before packaging because
binary assets are not committed yet."""
import struct, zlib, pathlib

w = h = 512
rows = []
for y in range(h):
    row = bytearray([0])
    for x in range(w):
        dx, dy = x - 256, y - 256
        d = (dx * dx + dy * dy) ** 0.5
        if d < 150:
            r, g, b, a = 124, 92, 255, 255
        elif d < 190:
            r, g, b, a = 0, 194, 168, 255
        else:
            r, g, b, a = 16, 16, 20, 255
        row += bytes([r, g, b, a])
    rows.append(bytes(row))

def chunk(t, data):
    return struct.pack(">I", len(data)) + t + data + struct.pack(">I", zlib.crc32(t + data) & 0xFFFFFFFF)

png = (b"\x89PNG\r\n\x1a\n"
       + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
       + chunk(b"IDAT", zlib.compress(b"".join(rows)))
       + chunk(b"IEND", b""))
out = pathlib.Path("apps/desktop/src-tauri/icons/icon.png")
out.parent.mkdir(parents=True, exist_ok=True)
out.write_bytes(png)
print(f"wrote {out} ({len(png)} bytes)")
