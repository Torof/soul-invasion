#!/usr/bin/env python3
"""The worst drawn trench and the worst drawn ridge of a seed's page.

    tools/pire.py DIR SEED [--km 1000] [--top 3]

DIR holds `atlas/SEED` (what `tools/atlas.py --out DIR` wrote). The lines
the page draws are chained end to end, by kind: a trench (red), a ridge
with its transform faults (green and yellow). Along each chain, every
window KM long is weighed by its path over its chord; the worst windows
(no two within KM of each other) are printed with their place, to frame
close-ups with `tools/gros_plan.py` (`--typique`: from the median
window on, a typical place; `--stats`: the median and the share of
windows over 1.3 and over 2, by kind). As JSON on the standard output:
{"fosse": [[ratio, lat, lon], ...], "dorsale": [...]}.

The drawn picture is what is judged here, not the model's lines.
"""

import argparse
import json
import math
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from gros_plan import TILE, lines_of  # noqa: E402

KINDS = {"fosse": (2,), "dorsale": (3, 4)}


def chains(segments):
    """The segments joined end to end into polylines (at a fork a chain
    stops)."""
    ends = {}
    for k, (a, b, c, d) in enumerate(segments):
        ends.setdefault((a, b), []).append(k)
        ends.setdefault((c, d), []).append(k)
    used = [False] * len(segments)
    out = []
    for k0 in range(len(segments)):
        if used[k0]:
            continue
        used[k0] = True
        a, b, c, d = segments[k0]
        line = [(a, b), (c, d)]
        for forward in (True, False):
            while True:
                tip = line[-1] if forward else line[0]
                nxt = [k for k in ends.get(tip, []) if not used[k]]
                if len(ends.get(tip, [])) > 2 or not nxt:
                    break
                k = nxt[0]
                used[k] = True
                a, b, c, d = segments[k]
                other = (c, d) if (a, b) == tip else (a, b)
                if forward:
                    line.append(other)
                else:
                    line.insert(0, other)
        out.append(line)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dir", type=pathlib.Path)
    parser.add_argument("seed")
    parser.add_argument("--km", type=float, default=1000)
    parser.add_argument("--top", type=int, default=3)
    parser.add_argument("--typique", action="store_true", help="the window at the median instead of the worst (a typical place)")
    parser.add_argument("--stats", action="store_true", help="the windows' median and share over 1.3 and over 2, by kind")
    args = parser.parse_args()
    folder = args.dir / "atlas" / args.seed
    index = json.loads(re.search(r"=(\{.*\});?\s*$", (folder / "index.js").read_text(), re.S).group(1))
    top, lon0 = index["top"], index["lon0"]
    width, height = (2 * TILE) << top, TILE << top
    sets = lines_of(folder)

    def geo(p):
        lon = (p[0] / 2) / width * 360 - 180 + lon0 / 10
        lat = 90 - (p[1] / 2) / height * 180
        return lat, (lon + 180) % 360 - 180

    def xyz(p):
        lat, lon = map(math.radians, geo(p))
        return (math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat))

    def km(u, v):
        return 6371 * math.acos(max(-1.0, min(1.0, sum(x * y for x, y in zip(u, v)))))

    result = {}
    for name, classes in KINDS.items():
        segments = [s for c in classes for s in sets.get(f"frontieres:{c}", []) if abs(s[0] - s[2]) < 8]
        found = []
        for line in chains(segments):
            pts = [xyz(p) for p in line]
            run = [0.0]
            for u, v in zip(pts, pts[1:]):
                run.append(run[-1] + km(u, v))
            j = 0
            for i in range(len(pts)):
                while j < len(pts) - 1 and run[j] - run[i] < args.km:
                    j += 1
                if run[j] - run[i] < args.km:
                    break
                chord = km(pts[i], pts[j])
                ratio = (run[j] - run[i]) / max(chord, 1.0)
                mid = line[(i + j) // 2]
                found.append((ratio, mid))
        found.sort(reverse=True)
        if args.stats:
            rs = [r for r, _ in found]
            n = max(len(rs), 1)
            result[name] = {
                "fenetres": len(rs),
                "mediane": round(rs[len(rs) // 2], 3) if rs else None,
                "part au-dela de 1,3": round(sum(r > 1.3 for r in rs) / n, 3),
                "part au-dela de 2": round(sum(r > 2 for r in rs) / n, 3),
            }
            continue
        if args.typique and found:
            found = found[len(found) // 2:] + found[:len(found) // 2]
        kept = []
        for ratio, mid in found:
            if all(km(xyz(mid), xyz(m)) > args.km for _, m in kept):
                kept.append((ratio, mid))
            if len(kept) == args.top:
                break
        result[name] = [[round(r, 2), *[round(x, 1) for x in geo(m)]] for r, m in kept]
    print(json.dumps(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
