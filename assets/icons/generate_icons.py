#!/usr/bin/env python3
"""Regenerate the Envelist icon set from the design's own logo.

The mark is the rail logo from the FigCraft file, drawn at any size:
a #5865F2 rounded square (22 px, radius 4) with the Lucide "check" path
scaled into a 14 px box, 2 px white stroke with round caps and joins.

Outputs:
  envelist-{16,24,32,48,64,128,256,512,1024}.png
  envelist.ico   (16..256, multi-image)
  envelist.icns  (PNG payloads, read by macOS 10.7+)

Usage: python generate_icons.py
"""

import io
from pathlib import Path

from PIL import Image, ImageDraw

PRIMARY = (0x58, 0x65, 0xF2, 0xFF)
WHITE = (0xFF, 0xFF, 0xFF, 0xFF)

# Design units: the logo square is 22 px with radius 4; the check is the
# Lucide path M20 6 L9 17 L4 12 fitted into a 14 px box at (4, 4).
SQUARE = 22.0
RADIUS = 4.0
CHECK = ((15.667, 7.5), (9.25, 13.917), (6.333, 11.0))
STROKE = 2.0

SUPERSAMPLE = 4


def draw(size: int) -> Image.Image:
    px = size * SUPERSAMPLE
    scale = px / SQUARE
    image = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)

    draw.rounded_rectangle((0, 0, px - 1, px - 1), radius=RADIUS * scale, fill=PRIMARY)

    points = [(x * scale, y * scale) for x, y in CHECK]
    width = max(1, round(STROKE * scale))
    draw.line(points, fill=WHITE, width=width, joint="curve")
    for x, y in (points[0], points[-1]):
        r = width / 2.0
        draw.ellipse((x - r, y - r, x + r, y + r), fill=WHITE)

    return image.resize((size, size), Image.LANCZOS)


def write_icns(path: Path, pngs: dict[str, bytes]) -> None:
    body = b"".join(
        kind.encode("ascii") + (len(data) + 8).to_bytes(4, "big") + data
        for kind, data in pngs.items()
    )
    path.write_bytes(b"icns" + (len(body) + 8).to_bytes(4, "big") + body)


def main() -> None:
    out = Path(__file__).parent
    sizes = [16, 24, 32, 48, 64, 128, 256, 512, 1024]
    images = {size: draw(size) for size in sizes}

    for size, image in images.items():
        image.save(out / f"envelist-{size}.png")

    images[256].save(
        out / "envelist.ico",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )

    def png(size: int) -> bytes:
        buffer = io.BytesIO()
        images[size].save(buffer, format="PNG")
        return buffer.getvalue()

    write_icns(
        out / "envelist.icns",
        {
            "icp4": png(16),
            "icp5": png(32),
            "icp6": png(64),
            "ic07": png(128),
            "ic08": png(256),
            "ic09": png(512),
            "ic10": png(1024),
            "ic11": png(32),
            "ic12": png(64),
            "ic13": png(256),
            "ic14": png(512),
        },
    )

    print("wrote", len(sizes), "pngs, envelist.ico, envelist.icns")


if __name__ == "__main__":
    main()
