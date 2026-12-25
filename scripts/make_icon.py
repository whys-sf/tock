#!/usr/bin/env python3
"""Renders Tock's app icon at every size macOS asks for.

The icon follows the macOS Big Sur grid: an 824 px rounded tile centred on a
1024 px transparent canvas with a soft drop shadow. The artwork matches the
brand mark in the app: a warm pine-green tile with a single confident check.

Run from the repository root:

    python3 scripts/make_icon.py

Outputs:
    assets/icon-1024.png         master artwork with transparency
    assets/icon-256.png          small copy used for the window icon
    assets/AppIcon.icns          compiled icon for the .app bundle
    assets/AppIcon.iconset/      the PNG set iconutil compiles

The finished icon is a pine-green tile with a bold warm-white check and a small
clay seal (a second check) at the top right. Pass --plain for the seal-free
variant, or --preview OUT to compare both side by side.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"

# Artwork is drawn at three times the final resolution, then scaled down with
# Lanczos filtering so every curve and gradient stays smooth.
DESIGN = 1024
SCALE = 3
CANVAS = DESIGN * SCALE


def sc(*values: float) -> tuple[int, ...]:
    """Design-space coordinates to working-resolution pixels."""
    return tuple(int(round(v * SCALE)) for v in values)


def gradient(width: int, height: int, c1, c2, p0, p1) -> np.ndarray:
    """Linear gradient between two RGB colours along p0 -> p1."""
    yy, xx = np.mgrid[0:height, 0:width].astype(np.float32)
    dx, dy = p1[0] - p0[0], p1[1] - p0[1]
    t = ((xx - p0[0]) * dx + (yy - p0[1]) * dy) / (dx * dx + dy * dy)
    t = np.clip(t, 0.0, 1.0)[..., None]
    a = np.array(c1, dtype=np.float32)
    b = np.array(c2, dtype=np.float32)
    return a[None, None, :] + (b - a)[None, None, :] * t


def rgba_from(rgb: np.ndarray, alpha: Image.Image) -> Image.Image:
    """Combines an RGB float array with an L alpha mask into an RGBA image."""
    rgb = np.clip(rgb, 0.0, 255.0).astype(np.uint8)
    image = Image.fromarray(rgb, "RGB").convert("RGBA")
    image.putalpha(alpha)
    return image


def solid(size: tuple[int, int], color, alpha: Image.Image) -> Image.Image:
    layer = Image.new("RGBA", size, (*color, 255))
    layer.putalpha(alpha)
    return layer


def rounded_mask(rect, radius) -> Image.Image:
    mask = Image.new("L", (CANVAS, CANVAS), 0)
    ImageDraw.Draw(mask).rounded_rectangle(rect, radius=radius, fill=255)
    return mask


def stroke_mask(points, width: float) -> Image.Image:
    """A thick polyline with round caps and joins, as an L mask."""
    mask = Image.new("L", (CANVAS, CANVAS), 0)
    draw = ImageDraw.Draw(mask)
    pts = [sc(x, y) for x, y in points]
    w = int(round(width * SCALE))
    draw.line(pts, fill=255, width=w, joint="curve")
    for x, y in pts:
        r = w / 2
        draw.ellipse((x - r, y - r, x + r, y + r), fill=255)
    return mask


def blur_alpha(mask: Image.Image, radius: float, opacity: float, dx: float = 0, dy: float = 0) -> Image.Image:
    shifted = Image.new("L", mask.size, 0)
    shifted.paste(mask, (int(round(dx * SCALE)), int(round(dy * SCALE))))
    blurred = shifted.filter(ImageFilter.GaussianBlur(radius * SCALE))
    return blurred.point(lambda v: int(v * opacity))


# ---------------------------------------------------------------------------
# Pieces of the artwork (all in 1024 design coordinates)
# ---------------------------------------------------------------------------

BODY = sc(100, 100, 924, 924)
BODY_RADIUS = 186 * SCALE


def background(size=(CANVAS, CANVAS)) -> Image.Image:
    return Image.new("RGBA", size, (0, 0, 0, 0))


def add_body_shadow(canvas: Image.Image, mask: Image.Image) -> None:
    # A wide, soft ambient shadow and a tighter contact shadow beneath the tile.
    wide = blur_alpha(mask, 30, 0.20, dy=24)
    tight = blur_alpha(mask, 12, 0.26, dy=10)
    canvas.alpha_composite(solid(mask.size, (18, 40, 32), wide))
    canvas.alpha_composite(solid(mask.size, (12, 30, 24), tight))


def tile_rgb() -> np.ndarray:
    # Pine green, lit from the top left and settling into a deeper green.
    rgb = gradient(
        CANVAS,
        CANVAS,
        (84, 186, 148),
        (38, 124, 94),
        (170 * SCALE, 100 * SCALE),
        (900 * SCALE, 960 * SCALE),
    )
    yy, xx = np.mgrid[0:CANVAS, 0:CANVAS].astype(np.float32)
    # Soft light pooling in the upper-left corner.
    d = np.sqrt((xx - 330 * SCALE) ** 2 + (yy - 250 * SCALE) ** 2) / (520 * SCALE)
    glow = np.clip(1.0 - d, 0.0, 1.0) ** 2.2
    rgb = rgb + (np.array([214, 246, 232], np.float32) - rgb) * (glow * 0.34)[..., None]
    # Gentle darkening toward the bottom edge gives the tile weight.
    depth = np.clip((yy - 720 * SCALE) / (204 * SCALE), 0.0, 1.0) ** 1.6
    rgb = rgb * (1.0 - 0.16 * depth)[..., None]
    # Fine paper grain, kept inside the tile.
    rng = np.random.default_rng(20261223)
    grain = rng.normal(0.0, 1.0, (CANVAS, CANVAS, 1)).astype(np.float32)
    rgb = rgb + grain * 2.1
    return rgb


def top_edge_highlight(mask: Image.Image) -> Image.Image:
    """A soft lighter rim along the top of the tile."""
    rim = rounded_mask((BODY[0] + 5 * SCALE, BODY[1] + 5 * SCALE, BODY[2] - 5 * SCALE, BODY[3] - 5 * SCALE), BODY_RADIUS - 5 * SCALE)
    inner = rounded_mask((BODY[0] + 9 * SCALE, BODY[1] + 9 * SCALE, BODY[2] - 9 * SCALE, BODY[3] - 9 * SCALE), BODY_RADIUS - 9 * SCALE)
    rim = Image.fromarray(np.clip(np.asarray(rim, np.float32) - np.asarray(inner, np.float32), 0, 255).astype(np.uint8))
    # Only the upper part catches the light; fade it out by mid-tile.
    yy = np.mgrid[0:CANVAS, 0:CANVAS][0].astype(np.float32)
    fade = np.clip(1.0 - (yy - 130 * SCALE) / (470 * SCALE), 0.0, 1.0) ** 1.5
    alpha = (np.asarray(rim, np.float32) * fade * 0.55).astype(np.uint8)
    layer = solid((CANVAS, CANVAS), (236, 252, 244), Image.fromarray(alpha))
    # Keep the rim inside the tile.
    alpha_inner = Image.fromarray((np.asarray(layer.getchannel("A"), np.float32) * (np.asarray(mask, np.float32) / 255.0)).astype(np.uint8))
    layer.putalpha(alpha_inner)
    return layer


CHECK_POINTS = [(330, 520), (455, 646), (700, 384)]
CHECK_WIDTH = 90


def check_mark(scale: float = 1.0, shift=(0.0, 0.0), points=CHECK_POINTS, width=CHECK_WIDTH) -> Image.Image:
    """The check as a mask, optionally scaled about the tile centre and shifted."""
    cx, cy = 512.0, 512.0
    pts = [(cx + (x - cx) * scale + shift[0], cy + (y - cy) * scale + shift[1]) for x, y in points]
    return stroke_mask(pts, width * scale)


def add_check(canvas: Image.Image, body: Image.Image, variant: str) -> None:
    if variant == "badge":
        mask = check_mark(scale=0.93, shift=(-16, 14))
    else:
        mask = check_mark()
    # A soft shadow makes the check sit above the tile.
    shadow = blur_alpha(mask, 11, 0.42, dy=10)
    clipped = Image.fromarray((np.asarray(shadow, np.float32) * (np.asarray(body, np.float32) / 255.0)).astype(np.uint8))
    canvas.alpha_composite(solid((CANVAS, CANVAS), (14, 66, 48), clipped))
    # Warm white, a touch brighter at the top.
    rgb = gradient(CANVAS, CANVAS, (255, 255, 253), (240, 238, 230), (0, 330 * SCALE), (0, 700 * SCALE))
    canvas.alpha_composite(rgba_from(rgb, mask))


def add_badge(canvas: Image.Image, body: Image.Image) -> None:
    """A small clay-orange seal with a tiny check, overlapping the tile's top right."""
    cx, cy = 806.0, 220.0
    outer, inner = 74.0, 56.0
    ring = Image.new("L", (CANVAS, CANVAS), 0)
    draw = ImageDraw.Draw(ring)
    draw.ellipse(sc(cx - outer, cy - outer, cx + outer, cy + outer), fill=255)
    fill = Image.new("L", (CANVAS, CANVAS), 0)
    ImageDraw.Draw(fill).ellipse(sc(cx - inner, cy - inner, cx + inner, cy + inner), fill=255)
    # Shadow under the badge.
    shadow = blur_alpha(ring, 10, 0.38, dy=8)
    clipped = Image.fromarray((np.asarray(shadow, np.float32) * (np.asarray(body, np.float32) / 255.0)).astype(np.uint8))
    canvas.alpha_composite(solid((CANVAS, CANVAS), (78, 24, 12), clipped))
    # Cream ring.
    canvas.alpha_composite(solid((CANVAS, CANVAS), (252, 250, 245), ring))
    # Warm clay fill.
    rgb = gradient(
        CANVAS,
        CANVAS,
        (236, 138, 104),
        (196, 82, 58),
        ((cx - 50) * SCALE, (cy - 56) * SCALE),
        ((cx + 60) * SCALE, (cy + 60) * SCALE),
    )
    canvas.alpha_composite(rgba_from(rgb, fill))
    # A tiny cream check in the badge.
    tiny = stroke_mask([(cx - 21, cy + 1), (cx - 5, cy + 17), (cx + 24, cy - 15)], 14.5)
    clipped_tiny = Image.fromarray((np.asarray(tiny, np.float32) * (np.asarray(fill, np.float32) / 255.0)).astype(np.uint8))
    canvas.alpha_composite(solid((CANVAS, CANVAS), (255, 252, 248), clipped_tiny))


def render(variant: str = "plain") -> Image.Image:
    size = (CANVAS, CANVAS)
    body = rounded_mask(BODY, BODY_RADIUS)
    canvas = background()
    add_body_shadow(canvas, body)

    tile = rgba_from(tile_rgb(), body)
    canvas.alpha_composite(tile)
    canvas.alpha_composite(top_edge_highlight(body))

    add_check(canvas, body, variant)
    if variant == "badge":
        add_badge(canvas, body)

    # One more thin inner rim all around, very faint, finishes the edge.
    rim = rounded_mask((BODY[0] + 2 * SCALE, BODY[1] + 2 * SCALE, BODY[2] - 2 * SCALE, BODY[3] - 2 * SCALE), BODY_RADIUS - 2 * SCALE)
    rim_inner = rounded_mask((BODY[0] + 4 * SCALE, BODY[1] + 4 * SCALE, BODY[2] - 4 * SCALE, BODY[3] - 4 * SCALE), BODY_RADIUS - 4 * SCALE)
    ring = np.clip(np.asarray(rim, np.float32) - np.asarray(rim_inner, np.float32), 0, 255)
    ring = ring * (np.asarray(body, np.float32) / 255.0) * 0.30
    canvas.alpha_composite(solid(size, (236, 250, 242), Image.fromarray(ring.astype(np.uint8))))

    return canvas.resize((DESIGN, DESIGN), Image.Resampling.LANCZOS)


ICONSET = {
    "icon_16x16.png": 16,
    "icon_16x16@2x.png": 32,
    "icon_32x32.png": 32,
    "icon_32x32@2x.png": 64,
    "icon_128x128.png": 128,
    "icon_128x128@2x.png": 256,
    "icon_256x256.png": 256,
    "icon_256x256@2x.png": 512,
    "icon_512x512.png": 512,
    "icon_512x512@2x.png": 1024,
}


def write_assets(master: Image.Image) -> None:
    ASSETS.mkdir(exist_ok=True)
    master.save(ASSETS / "icon-1024.png")
    master.resize((256, 256), Image.Resampling.LANCZOS).save(ASSETS / "icon-256.png")

    iconset = ASSETS / "AppIcon.iconset"
    iconset.mkdir(exist_ok=True)
    for name, size in ICONSET.items():
        image = master if size == DESIGN else master.resize((size, size), Image.Resampling.LANCZOS)
        image.save(iconset / name)

    icns = ASSETS / "AppIcon.icns"
    subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(icns)], check=True)
    print(f"wrote {icns.relative_to(ROOT)} ({icns.stat().st_size} bytes)")


def preview_sheet(variants: list[str], out: Path) -> None:
    """Side-by-side preview on light and dark backgrounds for choosing a variant."""
    cell = 300
    sheet = Image.new("RGB", (cell * len(variants) + (len(variants) + 1) * 16, 520), (251, 249, 246))
    draw = ImageDraw.Draw(sheet)
    draw.rectangle((0, 260, sheet.width, 520), fill=(24, 22, 20))
    for i, name in enumerate(variants):
        image = render(name).resize((cell, cell), Image.Resampling.LANCZOS)
        x = 16 + i * (cell + 16)
        sheet.paste(image, (x, 10), image)
        sheet.paste(image, (x, 270), image)
    sheet.save(out)
    print(f"wrote {out}")


if __name__ == "__main__":
    args = sys.argv[1:]
    if args and args[0] == "--preview":
        out = Path(args[1]) if len(args) > 1 else Path("/tmp/tock-icon-preview.png")
        preview_sheet(["plain", "badge"], out)
    else:
        master = render("plain" if "--plain" in args else "badge")
        write_assets(master)
