#!/usr/bin/env python3
"""A strip of a seed's history as the lead watches it on the page: the
plates coloured, the boundaries drawn over them, a frame every few steps.

    tools/histoire.py DIR SEED OUT.png [--every 5] [--from 0] [--to 40]
                      [--crop x0,y0,x1,y1] [--cols 3] [--scale 1]
                      [--steps 40] [--step-my 5] [--title v22]

DIR holds `couches/` (what `tools/page.py --out DIR` fills). Each frame is
the step's plates (one colour a plate, as the page's "plaques" layer),
darker where the crust is a continent's, with the boundaries of the
"frontieres" layer over them, labelled with its age. `--every 1` with
`--from`/`--to` and `--crop` follows one place step by step: births and
deaths of plates happen in one step and a frame every 25 My hides them.
Needs Pillow.

An agent reads its own strips with this before it reports: the history
is what is judged, not only today's map.
"""
import argparse

from PIL import Image, ImageDraw, ImageFont


def frame(folder, seed, t):
    name = f"{folder}/couches/h{seed}-{t:02d}"
    plates = Image.open(f"{name}-plaques.png").convert("RGBA")
    crust = Image.open(f"{name}-croute.png").convert("RGBA")
    # Continental crust darkens its plate's colour.
    shade = Image.new("RGBA", plates.size, (0, 0, 0, 0))
    shade.putalpha(crust.getchannel("A").point(lambda a: 110 if a else 0))
    out = Image.alpha_composite(plates, shade)
    return Image.alpha_composite(out, Image.open(f"{name}-frontieres.png").convert("RGBA"))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dir")
    parser.add_argument("seed")
    parser.add_argument("out")
    parser.add_argument("--every", type=int, default=5)
    parser.add_argument("--from", dest="first", type=int, default=0)
    parser.add_argument("--to", dest="last", type=int)
    parser.add_argument("--crop")
    parser.add_argument("--cols", type=int, default=3)
    parser.add_argument("--scale", type=int, default=1)
    parser.add_argument("--steps", type=int, default=40)
    parser.add_argument("--step-my", type=int, default=5)
    parser.add_argument("--title", default="")
    args = parser.parse_args()
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 20)
    except OSError:
        font = ImageFont.load_default()
    crop = tuple(int(v) for v in args.crop.split(",")) if args.crop else None
    last = args.steps if args.last is None else args.last
    tiles = []
    for t in range(args.first, last + 1, args.every):
        tile = frame(args.dir, args.seed, t)
        if crop:
            tile = tile.crop(crop)
        if args.scale > 1:
            tile = tile.resize((tile.width * args.scale, tile.height * args.scale), Image.NEAREST)
        draw = ImageDraw.Draw(tile)
        label = f"{args.title} graine {args.seed}, il y a {(args.steps - t) * args.step_my} Ma".strip()
        draw.rectangle([0, 0, draw.textlength(label, font=font) + 12, 28], fill=(255, 255, 255, 230))
        draw.text((6, 3), label, font=font, fill=(0, 0, 0, 255))
        tiles.append(tile.convert("RGB"))
    w, h = tiles[0].size
    rows = (len(tiles) + args.cols - 1) // args.cols
    sheet = Image.new("RGB", (w * args.cols + 6 * (args.cols - 1), h * rows + 6 * (rows - 1)), (250, 248, 243))
    for k, tile in enumerate(tiles):
        sheet.paste(tile, (k % args.cols * (w + 6), k // args.cols * (h + 6)))
    sheet.save(args.out)
    print(args.out, sheet.size)


if __name__ == "__main__":
    main()
