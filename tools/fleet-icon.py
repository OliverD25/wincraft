"""Renders the icons of Fleet and of WinCraft Chats from their logos.

Usage (from the repo root):
    python tools/fleet-icon.py [--sheet <file.png>]

Reads design/fleet/logo-rows.svg ("Rows", the Fleet app) and writes, into
assets/:
  - fleet.ico: 16, 20, 24, 32, 40, 48, 64 and 256 px, the icon of fleet.exe
    and of its window's taskbar button;
  - fleet-tray.ico: 16, 20, 24 and 32 px, the exe's second icon;
  - fleet-64.rgba: 64 x 64 raw RGBA, the picture egui gives the windows and
    the tray icon is made from.

Reads design/fleet/logo-chats.svg (the same rows on WinCraft's tile, for the
chat list inside WinCraft) and writes, into src/plugins/fleet/icon/, a
fleet.ico and a fleet-64.rgba of the same kinds.

--sheet also writes one picture with every size, small ones enlarged, to
check them by eye on a dark and a light taskbar.

Each size is drawn from the SVG's shapes at that size (eight times larger,
then averaged down), never scaled from another size. Every shape is first moved
to whole pixels of that size, and a bar stays level with the dot before it,
so 16 px stays sharp. Needs Pillow. The SVGs hold only <rect> and <circle>
elements with a plain fill, and one <rect> that is only a line; that is all
this script reads. The line's x, y, width and height are its outer side, and
it is in the middle of the tile.
"""
import argparse
import math
import os
import re

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DESIGN = os.path.join(ROOT, "design", "fleet")
OUT = os.path.join(ROOT, "assets")
CHATS_OUT = os.path.join(ROOT, "src", "plugins", "fleet", "icon")
GRID = 64.0
SIZES = [16, 20, 24, 32, 40, 48, 64, 256]
TRAY_SIZES = [16, 20, 24, 32]
SUPER = 8


def shapes(svg):
    """Every shape as (left, top, width, height, corner radius, colour, line
    width); a line width of 0 is a filled shape."""
    for name, text in re.findall(r"<(rect|circle)\b([^>]*)>", svg):
        attrs = dict(re.findall(r'([\w-]+)="([^"]*)"', text))
        line = float(attrs.get("stroke-width", "0"))
        fill = attrs["stroke" if line else "fill"].lstrip("#")
        colour = tuple(int(fill[i : i + 2], 16) for i in (0, 2, 4)) + (255,)
        if name == "circle":
            r = float(attrs["r"])
            left, top = float(attrs["cx"]) - r, float(attrs["cy"]) - r
            yield left, top, 2 * r, 2 * r, r, colour, line
        else:
            left, top = float(attrs.get("x", "0")), float(attrs.get("y", "0"))
            width, height = float(attrs["width"]), float(attrs["height"])
            yield left, top, width, height, float(attrs.get("rx", "0")), colour, line


def snap(middle, length, like=None):
    """A side on whole pixels around `middle`: where it starts, and its
    length. `like` is the length of the dot in the same row: both are odd or
    both even, or the bar sits half a pixel beside its dot."""
    size = max(1, round(length))
    if like is not None and size % 2 != like % 2:
        size += 1 if length > size else -1
    return math.floor(middle - size / 2 + 0.5), size


def render(svg, size):
    big = size * SUPER
    scale = size / GRID
    image = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    dots = {}
    for left, top, width, height, radius, colour, line in shapes(svg):
        middle = top + height / 2
        if line:
            # The same gap on all four sides, or the frame sits off centre.
            left, top = (math.floor(side * scale + 0.5) for side in (left, top))
            width, height = size - 2 * left, size - 2 * top
        else:
            if width == height == 2 * radius:
                dots[middle] = snap(middle * scale, height * scale)[1]
                left, width = snap((left + radius) * scale, width * scale)
            else:
                right = round((left + width) * scale)
                left = math.floor(left * scale + 0.5)
                width = right - left
            top, height = snap(middle * scale, height * scale, dots.get(middle))
        layer = Image.new("RGBA", (big, big), (0, 0, 0, 0))
        ImageDraw.Draw(layer).rounded_rectangle(
            [
                left * SUPER,
                top * SUPER,
                (left + width) * SUPER - 1,
                (top + height) * SUPER - 1,
            ],
            radius=round(min(radius * scale, width / 2, height / 2) * SUPER),
            fill=None if line else colour,
            outline=colour if line else None,
            width=max(1, round(line * scale)) * SUPER if line else 0,
        )
        image = Image.alpha_composite(image, layer)
    # Averaged with the alpha multiplied in, or the corners get a dark rim.
    return image.convert("RGBa").resize((size, size), Image.Resampling.BOX).convert("RGBA")


def save_ico(folder, name, images):
    largest = images[-1]
    largest.save(
        os.path.join(folder, name),
        format="ICO",
        sizes=[image.size for image in images],
        append_images=images[:-1],
    )


def sheet(images, path):
    tiles = []
    for back in [(32, 32, 32, 255), (238, 238, 238, 255)]:
        for image in images:
            zoom = max(1, 256 // image.width)
            tile = Image.new("RGBA", (272, 272), back)
            shown = image.resize((image.width * zoom,) * 2, Image.Resampling.NEAREST)
            tile.alpha_composite(shown, (8, 8))
            tiles.append(tile)
    across = len(images)
    whole_sheet = Image.new("RGBA", (272 * across, 272 * 2))
    for at, tile in enumerate(tiles):
        whole_sheet.paste(tile, (272 * (at % across), 272 * (at // across)))
    whole_sheet.save(path)


def read(name):
    with open(os.path.join(DESIGN, name), encoding="utf-8") as f:
        return f.read()


def write(folder, svg):
    images = [render(svg, size) for size in SIZES]
    save_ico(folder, "fleet.ico", images)
    with open(os.path.join(folder, "fleet-64.rgba"), "wb") as f:
        f.write(render(svg, 64).tobytes())
    print(f"wrote fleet.ico ({', '.join(map(str, SIZES))} px) and fleet-64.rgba to {folder}")
    return images


def main():
    args = argparse.ArgumentParser(description="Renders the icons of Fleet and of WinCraft Chats.")
    args.add_argument("--sheet", help="also write every size of both to this PNG")
    args = args.parse_args()
    rows, chats = read("logo-rows.svg"), read("logo-chats.svg")
    images = write(OUT, rows) + write(CHATS_OUT, chats)
    save_ico(OUT, "fleet-tray.ico", [render(rows, size) for size in TRAY_SIZES])
    print(f"wrote fleet-tray.ico to {OUT}")
    if args.sheet:
        sheet(images, args.sheet)


if __name__ == "__main__":
    main()
