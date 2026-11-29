#!/usr/bin/env python3
"""A close-up of a page's "today" view as a picture, without a browser.

    tools/gros_plan.py DIR SEED LAT LON KM OUT.png [--zoom 2] [--title T]

DIR holds `atlas/SEED` (what `tools/atlas.py --out DIR` wrote). The
window is centred on LAT, LON (degrees, north and east positive) and KM
wide at the equator; it shows the relief's tiles of the deepest level
with the plates' boundaries drawn over them as the page draws them: one
colour a kind, and a trench's teeth on the side of the plate that rides
(pages older than version 22 have no teeth, and an orange line where the
riding plate was ocean floor). A scale bar of 500 km. Needs Pillow.

An agent reads its own close-ups with this before it reports: a figure
of the lines' shape does not show what the eye sees on the page.
"""
import argparse
import base64
import json
import pathlib
import re
import struct
import zlib

from PIL import Image, ImageDraw, ImageFont

TILE = 256
# The lines' classes and their colours, the page's (tools/carte.html).
COLOURS = {4: "#3ce678", 3: "#ffe646", 1: "#ff961e", 2: "#eb2323", 0: "#c83ce6"}
DARK = "#0b0b0d"


def lines_of(folder):
    """The sets of lines of a seed: name:class -> [(x0, y0, x1, y1)]."""
    text = (folder / "v.js").read_text()
    data = zlib.decompress(base64.b64decode(re.search(r',\s*"([^"]+)"\)', text).group(1)))
    try:
        data = zlib.decompress(data)
    except zlib.error:
        pass
    (count,) = struct.unpack_from("<I", data, 0)
    at, sets = 4, {}
    for _ in range(count):
        size = data[at]
        name = data[at + 1 : at + 1 + size].decode()
        at += 1 + size
        cls = data[at]
        (n,) = struct.unpack_from("<I", data, at + 1)
        at += 5
        sets[f"{name}:{cls}"] = list(struct.iter_unpack("<4H", data[at : at + 8 * n]))
        at += 8 * n
    return sets


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dir", type=pathlib.Path)
    parser.add_argument("seed")
    parser.add_argument("lat", type=float)
    parser.add_argument("lon", type=float)
    parser.add_argument("km", type=float)
    parser.add_argument("out")
    parser.add_argument("--zoom", type=float, default=2)
    parser.add_argument("--title", default="")
    args = parser.parse_args()
    folder = args.dir / "atlas" / args.seed
    index = json.loads(re.search(r"=(\{.*\});?\s*$", (folder / "index.js").read_text(), re.S).group(1))
    top, lon0 = index["top"], index["lon0"]
    width, height = (2 * TILE) << top, TILE << top
    px_km = 40030 / width
    cx = ((args.lon - lon0 / 10 + 180) % 360) / 360 * width
    cy = (90 - args.lat) / 180 * height
    w = int(args.km / px_km)
    h = w * 3 // 4
    x0, y0 = int(cx - w / 2), int(cy - h / 2)
    z = args.zoom
    picture = Image.new("RGB", (w, h), (20, 20, 30))
    for ty in range(max(0, y0 // TILE), min(height - 1, y0 + h) // TILE + 1):
        for tx in range(x0 // TILE, (x0 + w) // TILE + 1):
            tile = folder / "t" / f"relief-{top}-{tx % (width // TILE)}-{ty}.png"
            if tile.exists():
                picture.paste(Image.open(tile).convert("RGB"), (tx * TILE - x0, ty * TILE - y0))
    picture = picture.resize((int(w * z), int(h * z)), Image.LANCZOS)
    draw = ImageDraw.Draw(picture)
    sets = lines_of(folder)

    # The map goes round: a window across its seam reads the lines on
    # both sides of it.
    turn = round((x0 + w / 2 - width / 2) / width) * 2 * width

    def wrapped(segments):
        for a, b, c, d in segments:
            for shift in (turn - 2 * width, turn, turn + 2 * width):
                if inside(a + shift, b) or inside(c + shift, d):
                    yield a + shift, b, c + shift, d

    def place(x, y):
        return (x / 2 - x0) * z, (y / 2 - y0) * z

    def inside(x, y):
        return -8 <= x / 2 - x0 <= w + 8 and -8 <= y / 2 - y0 <= h + 8

    for casing in (True, False):
        for cls, colour in COLOURS.items():
            for a, b, c, d in wrapped(sets.get(f"frontieres:{cls}", [])):
                if abs(a - c) < 8:
                    draw.line([place(a, b), place(c, d)], fill=DARK if casing else colour, width=6 if casing else 3)
        # The teeth: one where the line crosses a lattice some 26 points
        # of the picture wide, as the page does.
        step = 2
        while step * z / 2 < 26:
            step *= 2
        size, more = 6, 2 if casing else 0
        for a, b, c, d in wrapped(sets.get("dents:0", [])):
            if (b - 1) % step if b == d else (a - turn - 1) % step:
                continue
            x, y = place(a, b)
            dx, dy = c - a, d - b
            t = size + more
            draw.polygon(
                [
                    (x - dy * t - dx * more, y + dx * t - dy * more),
                    (x + dy * t - dx * more, y - dx * t - dy * more),
                    (x + dx * (1.5 * size + more), y + dy * (1.5 * size + more)),
                ],
                fill=DARK if casing else COLOURS[2],
            )
    try:
        font = ImageFont.truetype("DejaVuSans-Bold.ttf", 18)
    except OSError:
        font = ImageFont.load_default()
    bar = 500 / px_km * z
    draw.rectangle([14, h * z - 26, 14 + bar, h * z - 18], fill="white", outline="black")
    draw.text((14, h * z - 50), "500 km", font=font, fill="white", stroke_width=2, stroke_fill="black")
    if args.title:
        draw.text((14, 10), args.title, font=font, fill="white", stroke_width=2, stroke_fill="black")
    picture.save(args.out)


if __name__ == "__main__":
    main()
