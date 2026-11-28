#!/usr/bin/env python3
"""The atlas of the page's "today" view: the detail stage as tiles.

    tools/atlas.py --out DIR --seeds 44,32,31 [--deep 44,31] [--work DIR]

Runs the `atlas` example (release) on each seed, one at a time (it uses
every core), then packs what it wrote into DIR/atlas/SEED, which
`tools/page.py --atlas` and `tools/carte.html` read:

    t/LAYER-Z-X-Y.png   the tiles, compressed again (the example's own
                        encoder is a plain one)
    d/X-Y.js            the readout of a tile of the deepest level
    v.js                the lines
    index.js            which tiles exist, the pieces of land, the figures

--deep  the seeds whose pyramid goes one level deeper (8,192 pixels
        across, 4.9 km a pixel at the equator; the others stop at 4,096).
The map of a seed is centred as the page's history is: on the longitude
DIR/couches/pSEED-donnees.js gives (`lon0`), 0 without that file.

--work  where the example writes before the packing (default: a folder
        beside DIR/atlas, removed afterwards).

A page opened from a file may not fetch a file nor read back a picture:
the numbers travel as scripts, each a call of `ATLAS_BLOC(key, base64)`
with its bytes deflated. A seed's folder is replaced in one move, so a
page that is open keeps working while its atlas is made again.
"""
import argparse
import base64
import json
import multiprocessing
import os
import pathlib
import re
import shutil
import struct
import subprocess
import sys
import time
import zlib

SERVER = pathlib.Path(__file__).resolve().parent.parent.parent


def smaller_png(job):
    """A PNG written again with its pixels deflated for good."""
    source, target = job
    data = source.read_bytes()
    out, pixels, at = [data[:8]], [], 8
    while at < len(data):
        (length,) = struct.unpack_from(">I", data, at)
        kind = data[at + 4 : at + 8]
        body = data[at + 8 : at + 8 + length]
        if kind == b"IDAT":
            pixels.append(body)
        else:
            if kind == b"IEND":
                packed = zlib.compress(zlib.decompress(b"".join(pixels)), 9)
                out.append(struct.pack(">I", len(packed)) + b"IDAT" + packed + struct.pack(">I", zlib.crc32(b"IDAT" + packed)))
            out.append(data[at : at + 12 + length])
        at += 12 + length
    target.write_bytes(b"".join(out))
    return target.stat().st_size


def bloc(job):
    """A file of bytes as a script the page can load."""
    source, target, key = job
    packed = base64.b64encode(zlib.compress(source.read_bytes(), 9)).decode()
    target.write_text(f'ATLAS_BLOC("{key}","{packed}");\n')
    return target.stat().st_size


def pack(seed, work, final):
    """The example's folder `work` packed as the page's folder `final`."""
    fresh = final.with_name(final.name + ".nouveau")
    shutil.rmtree(fresh, ignore_errors=True)
    (fresh / "t").mkdir(parents=True)
    (fresh / "d").mkdir()
    pictures = [(p, fresh / "t" / p.name) for p in sorted((work / "t").iterdir())]
    blocs = [(p, fresh / "d" / (p.stem + ".js"), f"{seed}/d/{p.stem}") for p in sorted((work / "d").iterdir())]
    blocs.append((work / "v.bin", fresh / "v.js", f"{seed}/v"))
    with multiprocessing.Pool() as pool:
        tiles = sum(pool.map(smaller_png, pictures, chunksize=32))
        data = sum(pool.map(bloc, blocs, chunksize=16))
    index = json.loads((work / "index.json").read_text())
    index["poids"] = {"tuiles": tiles, "donnees": data, "fichiers": len(pictures) + len(blocs) + 1}
    text = json.dumps(index, separators=(",", ":"))
    (fresh / "index.js").write_text(f'window.ATLAS=window.ATLAS||{{}};window.ATLAS["{seed}"]={text};\n')
    old = final.with_name(final.name + ".ancien")
    shutil.rmtree(old, ignore_errors=True)
    if final.exists():
        final.rename(old)
    fresh.rename(final)
    shutil.rmtree(old, ignore_errors=True)
    return tiles, data, len(pictures) + len(blocs) + 1


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True, type=pathlib.Path)
    parser.add_argument("--seeds", required=True)
    parser.add_argument("--deep", default="")
    parser.add_argument("--work", type=pathlib.Path)
    args = parser.parse_args()
    out = args.out.resolve()
    seeds = [int(s) for s in args.seeds.split(",")]
    deep = {int(s) for s in args.deep.split(",") if s}
    work = (args.work or out / "atlas-travail").resolve()
    (out / "atlas").mkdir(parents=True, exist_ok=True)
    cage = ["soul-cap"] if shutil.which("soul-cap") else []
    subprocess.run(cage + ["cargo", "build", "--release", "-q", "-p", "planet", "--example", "atlas"], cwd=SERVER, check=True)
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", SERVER / "target"))
    total = 0
    for seed in seeds:
        start = time.time()
        folder = work / str(seed)
        shutil.rmtree(folder, ignore_errors=True)
        top = 4 if seed in deep else 3
        # The map's middle: the longitude the page's history is centred on.
        centre = "0"
        numbers = out / "couches" / f"p{seed}-donnees.js"
        if numbers.exists():
            centre = re.search(r"lon0:(-?\d+)", numbers.read_text()[:200]).group(1)
        subprocess.run(cage + [str(target / "release/examples/atlas"), str(seed), str(folder), str(top), centre], check=True)
        drawn = time.time() - start
        tiles, data, files = pack(seed, folder, out / "atlas" / str(seed))
        shutil.rmtree(folder)
        total += tiles + data
        print(
            f"seed {seed}: level {top}, {files} files, tiles {tiles / 1e6:.1f} MB, readout and lines {data / 1e6:.1f} MB; "
            f"drawn in {drawn:.0f} s, packed in {time.time() - start - drawn:.0f} s",
            flush=True,
        )
    if not args.work and work.exists() and not any(work.iterdir()):
        work.rmdir()
    print(f"{len(seeds)} seeds, {total / 1e6:.0f} MB in all")
    return 0


if __name__ == "__main__":
    sys.exit(main())
