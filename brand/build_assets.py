#!/usr/bin/env python3
"""Build AvaType brand assets from one geometry definition.

Motif: "voiceprint" — five vertical waveform bars whose heights rise to
an A-like peak, resolving into a transcript line with a cursor dot
(speech becoming text). No icon-library microphone.

Requires Pillow for PNG rendering. SVG/Android-vector outputs are plain
text generated from the same constants. Run from anywhere:

    python3 brand/build_assets.py

Outputs: brand/*.svg, brand/png/*.png, desktop Tauri icons, Android
adaptive-icon resources, and the iOS AppIcon asset catalog.
"""
import json
import pathlib
import struct
import zlib

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
BRAND = ROOT / "brand"

# --- Geometry (512-unit canvas) -------------------------------------------
CANVAS = 512
TILE_RADIUS = 112
BAR_CENTERS_X = [116, 186, 256, 326, 396]
BAR_HEIGHTS = [120, 208, 304, 208, 120]  # A-like peak, centre tallest
BAR_WIDTH = 52
BAR_CENTER_Y = 232
LINE_X, LINE_Y, LINE_W, LINE_H = 90, 408, 210, 30  # transcript line
DOT_CX, DOT_CY, DOT_R = 345, 423, 17  # cursor dot

# --- Palette (see docs/en/design-system.md) --------------------------------
DARK_BG = "#101117"
DARK_SURFACE = "#191A24"
ACCENT = "#A78BFA"
ACCENT_STRONG_DARK = "#C4B5FD"
MINT = "#5EEAD4"
MUTED_DARK = "#8B87A3"
LIGHT_BG = "#F8F7FB"
ACCENT_LIGHT = "#7657C8"
ACCENT_STRONG_LIGHT = "#5E3FA8"
MINT_ON_LIGHT = "#0F766E"
MUTED_LIGHT = "#6E6A85"


def bars():
    for cx, h in zip(BAR_CENTERS_X, BAR_HEIGHTS):
        yield cx - BAR_WIDTH / 2, BAR_CENTER_Y - h / 2, BAR_WIDTH, h


def svg_symbol(bar, center_bar, line, dot, tile=None, tile_radius=TILE_RADIUS):
    parts = []
    if tile:
        parts.append(
            f'<rect width="512" height="512" rx="{tile_radius}" fill="{tile}"/>'
        )
    for i, (x, y, w, h) in enumerate(bars()):
        fill = center_bar if i == 2 else bar
        parts.append(
            f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" '
            f'rx="{w / 2:g}" fill="{fill}"/>'
        )
    parts.append(
        f'<rect x="{LINE_X}" y="{LINE_Y}" width="{LINE_W}" height="{LINE_H}" '
        f'rx="{LINE_H / 2:g}" fill="{line}"/>'
    )
    parts.append(f'<circle cx="{DOT_CX}" cy="{DOT_CY}" r="{DOT_R}" fill="{dot}"/>')
    return "\n  ".join(parts)


def write_svg(name, body, view_box="0 0 512 512", title="AvaType logo", extra=""):
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_box}" '
        f'role="img" aria-label="{title}">\n  <title>{title}</title>\n'
        f"{extra}  {body}\n</svg>\n"
    )
    (BRAND / name).write_text(svg, encoding="utf-8")
    print("wrote", BRAND / name)


def build_svgs():
    # Primary: dark tile, for app icons / avatars / dark surfaces.
    write_svg(
        "logo-primary.svg",
        svg_symbol(ACCENT, ACCENT_STRONG_DARK, MUTED_DARK, ACCENT_STRONG_DARK, DARK_BG),
        title="AvaType — آواتایپ",
    )
    # Symbol only: transparent, accent bars.
    write_svg(
        "logo-symbol.svg",
        svg_symbol(ACCENT, ACCENT_STRONG_DARK, MUTED_DARK, ACCENT_STRONG_DARK),
        title="AvaType symbol",
    )
    # For dark backgrounds (transparent, light bars).
    write_svg(
        "logo-dark.svg",
        svg_symbol(ACCENT, ACCENT_STRONG_DARK, MUTED_DARK, MINT),
        title="AvaType logo for dark backgrounds",
    )
    # For light backgrounds (transparent, deeper violet for contrast).
    write_svg(
        "logo-light.svg",
        svg_symbol(ACCENT_LIGHT, ACCENT_STRONG_LIGHT, MUTED_LIGHT, MINT_ON_LIGHT),
        title="AvaType logo for light backgrounds",
    )
    # Monochrome: inherits currentColor (print, embossing, themed icons).
    write_svg(
        "logo-mono.svg",
        svg_symbol("currentColor", "currentColor", "currentColor", "currentColor"),
        title="AvaType logo, monochrome",
    )
    # Recording state: mint centre bar + dot, bars breathe. CSS animation
    # so prefers-reduced-motion can still it; SMIL-free.
    style = """<style>
    .bar { transform-origin: center; transform-box: fill-box; animation: vp 1.2s ease-in-out infinite; }
    .b1 { animation-delay: 0s; } .b2 { animation-delay: .12s; }
    .b3 { animation-delay: .24s; } .b4 { animation-delay: .36s; }
    .b5 { animation-delay: .48s; }
    .dot { animation: pulse 1.2s ease-in-out infinite; }
    @keyframes vp { 0%,100% { transform: scaleY(.72); } 50% { transform: scaleY(1); } }
    @keyframes pulse { 0%,100% { opacity: .35; } 50% { opacity: 1; } }
    @media (prefers-reduced-motion: reduce) { .bar, .dot { animation: none; } }
  </style>
  """
    rec_parts = [f'<rect width="512" height="512" rx="{TILE_RADIUS}" fill="{DARK_BG}"/>']
    for i, (x, y, w, h) in enumerate(bars()):
        fill = MINT if i == 2 else ACCENT
        rec_parts.append(
            f'<rect class="bar b{i + 1}" x="{x:g}" y="{y:g}" width="{w:g}" '
            f'height="{h:g}" rx="{w / 2:g}" fill="{fill}"/>'
        )
    rec_parts.append(
        f'<rect x="{LINE_X}" y="{LINE_Y}" width="{LINE_W}" height="{LINE_H}" '
        f'rx="{LINE_H / 2:g}" fill="{MUTED_DARK}"/>'
    )
    rec_parts.append(
        f'<circle class="dot" cx="{DOT_CX}" cy="{DOT_CY}" r="{DOT_R}" fill="{MINT}"/>'
    )
    write_svg(
        "logo-recording.svg",
        "\n  ".join(rec_parts),
        title="AvaType recording",
        extra=style,
    )
    # Wordmarks. Text uses the brand font stacks (Vazirmatn / Inter) with
    # system fallbacks; convert to outlines before print use.
    for name, text_fill, sub_fill, bar, center, line, dot in [
        ("wordmark-dark.svg", "#F4F2FA", "#B6B3C6", ACCENT, ACCENT_STRONG_DARK, MUTED_DARK, MINT),
        ("wordmark-light.svg", "#1B1A24", "#55536B", ACCENT_LIGHT, ACCENT_STRONG_LIGHT, MUTED_LIGHT, MINT_ON_LIGHT),
    ]:
        body = (
            f'<g transform="translate(0,44) scale(0.82)">'
            f"{svg_symbol(bar, center, line, dot)}</g>\n  "
            f'<text x="470" y="238" font-family="Inter, system-ui, sans-serif" '
            f'font-size="150" font-weight="700" letter-spacing="-3" '
            f'fill="{text_fill}">AvaType</text>\n  '
            f'<text x="474" y="368" font-family="Vazirmatn, Tahoma, sans-serif" '
            f'font-size="96" font-weight="600" fill="{sub_fill}">آواتایپ</text>'
        )
        write_svg(name, body, view_box="0 0 1240 512", title="AvaType — آواتایپ")


def draw_symbol(size, bar, center_bar, line, dot, tile=None, square=False):
    """Render at 4x and downscale for clean edges."""
    ss = 4
    img = Image.new("RGBA", (size * ss, size * ss), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    s = size * ss / CANVAS
    if tile:
        if square:  # iOS: full-bleed, system applies the mask
            d.rectangle([0, 0, size * ss, size * ss], fill=tile)
        else:
            d.rounded_rectangle(
                [0, 0, size * ss - 1, size * ss - 1],
                radius=TILE_RADIUS * s,
                fill=tile,
            )
    for i, (x, y, w, h) in enumerate(bars()):
        d.rounded_rectangle(
            [x * s, y * s, (x + w) * s, (y + h) * s],
            radius=w / 2 * s,
            fill=center_bar if i == 2 else bar,
        )
    d.rounded_rectangle(
        [LINE_X * s, LINE_Y * s, (LINE_X + LINE_W) * s, (LINE_Y + LINE_H) * s],
        radius=LINE_H / 2 * s,
        fill=line,
    )
    d.ellipse(
        [(DOT_CX - DOT_R) * s, (DOT_CY - DOT_R) * s,
         (DOT_CX + DOT_R) * s, (DOT_CY + DOT_R) * s],
        fill=dot,
    )
    return img.resize((size, size), Image.LANCZOS)


def primary(size, square=False):
    return draw_symbol(size, ACCENT, ACCENT_STRONG_DARK, MUTED_DARK,
                       ACCENT_STRONG_DARK, tile=DARK_BG, square=square)


def build_pngs():
    out = BRAND / "png"
    out.mkdir(exist_ok=True)
    for size in (16, 24, 48, 128, 256, 512, 1024):
        primary(size).save(out / f"logo-primary-{size}.png")
    for size in (128, 512):
        draw_symbol(size, ACCENT, ACCENT_STRONG_DARK, MUTED_DARK,
                    ACCENT_STRONG_DARK).save(out / f"logo-symbol-{size}.png")
        draw_symbol(size, ACCENT_LIGHT, ACCENT_STRONG_LIGHT, MUTED_LIGHT,
                    MINT_ON_LIGHT).save(out / f"logo-light-{size}.png")
    print("wrote brand PNGs")


def ico_bytes(images):
    """PNG-in-ICO with several sizes."""
    payloads = []
    for img in images:
        import io

        buf = io.BytesIO()
        img.save(buf, format="PNG")
        payloads.append((img.width, buf.getvalue()))
    header = struct.pack("<HHH", 0, 1, len(payloads))
    offset = len(header) + 16 * len(payloads)
    entries, blobs = b"", b""
    for size, data in payloads:
        entries += struct.pack(
            "<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset
        )
        blobs += data
        offset += len(data)
    return header + entries + blobs


def icns_bytes(sized_pngs):
    """ICNS container; types: ic07=128, ic08=256, ic09=512, ic10=1024."""
    types = {128: b"ic07", 256: b"ic08", 512: b"ic09", 1024: b"ic10"}
    elements = b""
    for size, data in sized_pngs:
        elements += types[size] + struct.pack(">I", len(data) + 8) + data
    return b"icns" + struct.pack(">I", len(elements) + 8) + elements


def png_bytes(img):
    import io

    buf = io.BytesIO()
    img.save(buf, format="PNG")
    return buf.getvalue()


def build_desktop_icons():
    icons = ROOT / "apps/desktop/src-tauri/icons"
    icons.mkdir(parents=True, exist_ok=True)
    primary(512).save(icons / "icon.png")
    primary(32).save(icons / "32x32.png")
    primary(128).save(icons / "128x128.png")
    primary(256).save(icons / "128x128@2x.png")
    (icons / "icon.ico").write_bytes(
        ico_bytes([primary(s) for s in (16, 24, 32, 48, 64, 128, 256)])
    )
    (icons / "icon.icns").write_bytes(
        icns_bytes([(s, png_bytes(primary(s))) for s in (128, 256, 512, 1024)])
    )
    print("wrote desktop icons")


def rounded_rect_path(x, y, w, h, r):
    return (
        f"M{x + r:.2f},{y:.2f} h{w - 2 * r:.2f} a{r:.2f},{r:.2f} 0 0 1 {r:.2f},{r:.2f} "
        f"v{h - 2 * r:.2f} a{r:.2f},{r:.2f} 0 0 1 -{r:.2f},{r:.2f} "
        f"h-{w - 2 * r:.2f} a{r:.2f},{r:.2f} 0 0 1 -{r:.2f},-{r:.2f} "
        f"v-{h - 2 * r:.2f} a{r:.2f},{r:.2f} 0 0 1 {r:.2f},-{r:.2f} z"
    )


def android_vector(mono=False):
    """108dp adaptive-icon layer; symbol scaled into the 66dp safe zone."""
    # Worst symbol point (transcript-line corner) is ~246 units from
    # centre; 0.126 keeps it inside the 66dp safe-zone circle.
    scale = 0.126
    ox = 54 - 256 * scale
    oy = 54 - 256 * scale

    def tx(v):
        return ox + v * scale

    def ty(v):
        return oy + v * scale

    def fill(color):
        return "#000000" if mono else color

    paths = []
    for i, (x, y, w, h) in enumerate(bars()):
        color = ACCENT_STRONG_DARK if i == 2 else ACCENT
        paths.append(
            f'    <path android:fillColor="{fill(color)}" '
            f'android:pathData="{rounded_rect_path(tx(x), ty(y), w * scale, h * scale, w * scale / 2)}"/>'
        )
    paths.append(
        f'    <path android:fillColor="{fill(MUTED_DARK)}" '
        f'android:pathData="{rounded_rect_path(tx(LINE_X), ty(LINE_Y), LINE_W * scale, LINE_H * scale, LINE_H * scale / 2)}"/>'
    )
    r = DOT_R * scale
    cx, cy = tx(DOT_CX), ty(DOT_CY)
    paths.append(
        f'    <path android:fillColor="{fill(ACCENT_STRONG_DARK)}" '
        f'android:pathData="M{cx - r:.2f},{cy:.2f} a{r:.2f},{r:.2f} 0 1,0 {2 * r:.2f},0 '
        f'a{r:.2f},{r:.2f} 0 1,0 -{2 * r:.2f},0 z"/>'
    )
    return (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        "<!-- Generated by brand/build_assets.py; do not edit by hand. -->\n"
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="108dp" android:height="108dp"\n'
        '    android:viewportWidth="108" android:viewportHeight="108">\n'
        + "\n".join(paths)
        + "\n</vector>\n"
    )


def build_android_icons():
    res = ROOT / "apps/android/app/src/main/res"
    (res / "drawable").mkdir(parents=True, exist_ok=True)
    (res / "mipmap-anydpi-v26").mkdir(parents=True, exist_ok=True)
    (res / "values").mkdir(parents=True, exist_ok=True)
    (res / "drawable/ic_launcher_foreground.xml").write_text(
        android_vector(), encoding="utf-8"
    )
    (res / "drawable/ic_launcher_monochrome.xml").write_text(
        android_vector(mono=True), encoding="utf-8"
    )
    (res / "values/ic_launcher_background.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n<resources>\n'
        f'    <color name="ic_launcher_background">{DARK_BG}</color>\n'
        "</resources>\n",
        encoding="utf-8",
    )
    adaptive = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        "<!-- Generated by brand/build_assets.py; do not edit by hand. -->\n"
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@color/ic_launcher_background"/>\n'
        '    <foreground android:drawable="@drawable/ic_launcher_foreground"/>\n'
        '    <monochrome android:drawable="@drawable/ic_launcher_monochrome"/>\n'
        "</adaptive-icon>\n"
    )
    (res / "mipmap-anydpi-v26/ic_launcher.xml").write_text(adaptive, encoding="utf-8")
    (res / "mipmap-anydpi-v26/ic_launcher_round.xml").write_text(adaptive, encoding="utf-8")
    print("wrote Android adaptive icon")


def build_ios_icon():
    catalog = ROOT / "apps/ios/AvaType/Assets.xcassets"
    appicon = catalog / "AppIcon.appiconset"
    appicon.mkdir(parents=True, exist_ok=True)
    (catalog / "Contents.json").write_text(
        json.dumps({"info": {"author": "xcode", "version": 1}}, indent=2) + "\n"
    )
    primary(1024, square=True).convert("RGB").save(appicon / "icon-1024.png")
    (appicon / "Contents.json").write_text(
        json.dumps(
            {
                "images": [
                    {
                        "filename": "icon-1024.png",
                        "idiom": "universal",
                        "platform": "ios",
                        "size": "1024x1024",
                    }
                ],
                "info": {"author": "xcode", "version": 1},
            },
            indent=2,
        )
        + "\n"
    )
    print("wrote iOS AppIcon")


if __name__ == "__main__":
    build_svgs()
    build_pngs()
    build_desktop_icons()
    build_android_icons()
    build_ios_icon()
