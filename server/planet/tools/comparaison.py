#!/usr/bin/env python3
"""Two windows of the `detail` example side by side, with a scale bar, a
north arrow and a 100 km square (the detail stage's first trial).

    comparaison.py avant.png apres.png KM out.png

`KM` is the width of each window on the ground.
"""
import sys

from PIL import Image, ImageDraw, ImageFont


def font(size):
    for name in ("DejaVuSans-Bold.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default()


def marks(image, km, title):
    draw = ImageDraw.Draw(image)
    w, h = image.size
    px = w / km
    big, small = font(20), font(15)
    white, black = (255, 255, 255), (15, 15, 15)

    def text(xy, s, f=small):
        draw.text(xy, s, font=f, fill=white, stroke_width=2, stroke_fill=black)

    text((14, 10), title, big)
    # The scale bar: 500 km, a tick every 100.
    x0, y0 = 16, h - 26
    bar = 500 * px
    draw.rectangle([x0 - 1, y0 - 1, x0 + bar + 1, y0 + 6], fill=black)
    for k in range(5):
        fill = white if k % 2 == 0 else black
        draw.rectangle([x0 + k * 100 * px, y0, x0 + (k + 1) * 100 * px, y0 + 5], fill=fill)
    text((x0, y0 - 22), "0")
    text((x0 + bar - 34, y0 - 22), "500 km")
    # A square of 100 km a side.
    sx, side = x0 + bar + 40, 100 * px
    draw.rectangle([sx - 1, y0 + 6 - side - 1, sx + side + 1, y0 + 7], outline=black)
    draw.rectangle([sx, y0 + 6 - side, sx + side, y0 + 6], outline=white)
    text((sx + side + 8, y0 - 12), "100 × 100 km")
    # North: up.
    ax, ay = w - 34, 74
    draw.line([ax, ay, ax, ay - 46], fill=black, width=5)
    draw.polygon([(ax - 10, ay - 38), (ax + 10, ay - 38), (ax, ay - 60)], fill=black)
    draw.line([ax, ay, ax, ay - 44], fill=white, width=2)
    draw.polygon([(ax - 6, ay - 40), (ax + 6, ay - 40), (ax, ay - 55)], fill=white)
    text((ax - 7, ay + 2), "N", big)


def main():
    before, after, km, out = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4]
    a, b = Image.open(before).convert("RGB"), Image.open(after).convert("RGB")
    marks(a, km, "Avant : le modèle, cases de 92 km")
    marks(b, km, "Après : l'étage de détail")
    gap = 12
    sheet = Image.new("RGB", (a.width + gap + b.width, max(a.height, b.height)), (255, 255, 255))
    sheet.paste(a, (0, 0))
    sheet.paste(b, (a.width + gap, 0))
    sheet.save(out)


if __name__ == "__main__":
    main()
