#!/usr/bin/env python3
"""The marsh's tiles read as moss and open water (D71, 26 December 2026).

Reads the six marsh tiles the client lays (`content/art/ground/
ground_marsh_NN_summer.webp`, 2048 px for 16 m) and writes
`content/marsh.ron`: for each tile, 64 x 64 cells of 25 cm, each one hex
digit: 0 for open water, otherwise how deep in its island of moss the
cell lies, in cells from the island's edge (1 at the edge, 15 for 15 and
more).

A cell is moss when most of its pixels are yellow-green (a hue under
HUE_MOSS degrees) and water when most are blue-green: the tiles' hues
fall in two heaps, 72-96 and 102-150 degrees, with the gap at 100. The
depth is the straight distance to the nearest water cell, rounded up,
the tile read as repeating (the six share one border).

    marsh_masks.py            writes content/marsh.ron
    marsh_masks.py --sheet F  also draws the six masks side by side in F

Run by hand when a tile changes; the game never runs it.
"""
import argparse
import math
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
TILES = [f"ground_marsh_{n:02d}_summer" for n in range(1, 7)]
CELLS = 64
HUE_MOSS = 100.0
DEEPEST = 15


def moss(path: Path) -> np.ndarray:
    """Which of the tile's CELLS x CELLS cells are moss."""
    image = Image.open(path).convert("HSV")
    side = image.size[0]
    assert image.size == (side, side) and side % CELLS == 0, image.size
    # Pillow's hue is 0-255 for 0-360 degrees.
    hue = np.asarray(image)[:, :, 0].astype(np.float64) * 360.0 / 255.0
    px = side // CELLS
    share = (hue < HUE_MOSS).reshape(CELLS, px, CELLS, px).mean(axis=(1, 3))
    return share > 0.5


def depths(is_moss: np.ndarray) -> np.ndarray:
    """Each cell's depth in its island: 0 on water, else the distance to
    the nearest water cell, rounded up, DEEPEST at most."""
    out = np.zeros((CELLS, CELLS), dtype=np.int64)
    reach = [
        (dy, dx, math.hypot(dx, dy))
        for dy in range(-DEEPEST, DEEPEST + 1)
        for dx in range(-DEEPEST, DEEPEST + 1)
        if 0 < math.hypot(dx, dy) <= DEEPEST
    ]
    reach.sort(key=lambda r: r[2])
    for y in range(CELLS):
        for x in range(CELLS):
            if not is_moss[y, x]:
                continue
            out[y, x] = DEEPEST
            for dy, dx, far in reach:
                if not is_moss[(y + dy) % CELLS, (x + dx) % CELLS]:
                    out[y, x] = min(DEEPEST, math.ceil(far))
                    break
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--sheet", type=Path, help="draw the masks in this image")
    args = parser.parse_args()
    lines = [
        "// The marsh's tiles as the world knows them (D71, amended 26 December",
        "// 2026): where moss lies and where open water lies on each of the six",
        "// tiles the client lays on waterlogged ground.",
        "//",
        "// Written by tools/marsh-masks/marsh_masks.py from the tiles' images;",
        "// never edited by hand. The ORDER of the tiles is law of the world: a",
        "// square of the map takes the tile whose place in this list its hash",
        "// gives, and the client's list (client/world/ground.json, \"marsh\")",
        "// is the same in the same order.",
        "//",
        "// image: the tile's image in content/art/ground/, without its extension.",
        "// rows:  64 rows of 64 cells of 25 cm, north to south, each west to",
        "//        east; a cell is one hex digit: 0 open water, otherwise its",
        "//        depth in its island of moss, in cells from the island's edge",
        "//        (1 at the edge, f for 15 and more).",
        "(",
        "    tiles: [",
    ]
    masks = []
    for name in TILES:
        mask = depths(moss(ROOT / "content/art/ground" / f"{name}.webp"))
        masks.append(mask)
        lines.append(f'        (image: "{name}", rows: [')
        for row in mask:
            lines.append('            "' + "".join(f"{d:x}" for d in row) + '",')
        lines.append("        ]),")
        print(f"{name}: moss {100 * (mask > 0).mean():.0f} %, deepest {mask.max()}")
    lines += ["    ],", ")", ""]
    (ROOT / "content/marsh.ron").write_text("\n".join(lines))
    if args.sheet:
        sheet = np.concatenate(masks, axis=1)
        grey = np.where(sheet == 0, 40, 100 + sheet * 10).astype(np.uint8)
        Image.fromarray(grey).resize((CELLS * 6 * 4, CELLS * 4), Image.NEAREST).save(args.sheet)


if __name__ == "__main__":
    main()
