#!/usr/bin/env python3
"""The return measured (26 December 2026): do they go back where food was left?

Reads the vivarium's `gather_ends` rows (docs/10-vivarium-data.md, « The return
measured ») and the walks file of one or more runs, adults only (16 and over),
the runs summed, by season (blocks of 16 journées) and in all:

  1. the share of gatherings made at a place of the previous gathering journée
     (within 16 m and within 50 m), by count and by food (kJ);
  2. of the places of a gathering journée, the share gone back to on the next
     one, when something was left there against when it was emptied: by the
     mind's own belief (plants it holds as holding food, the place not closed),
     and by the world's fact (at least as much food left on the plants there
     as the gathering took, or less);
  3. distinct places per person per season (median, clusters of 16 m);
  4. the share of a person's food gathered at its three most used places;
  5. the median distance from where it stood at dawn (where it slept);
  6. why they quit a place, in shares.

    retour.py RUN_DIR [RUN_DIR ...]              the table
    retour.py --person BODY FROM TO RUN_DIR      one body's gatherings, day by day

A RUN_DIR holds `marches.json` and `marches.walks.jsonl`. Distances are game
metres (a tile); a walked distance is also given ×3.5, its real-day equivalent.
"""
import json
import math
import statistics
import sys
from collections import Counter, defaultdict

NEAR = (16, 50)
SEASON_DAYS = 16
DAYS_PER_AGE_YEAR = 8
ADULT_YEARS = 16
REAL = 3.5

# Why a gathering at a place ended, from the row's `corner_end`, `work_end` and
# `next` (first match).
def reason(row):
    end, work, nxt = row["corner_end"], row["work_end"], row["next"] or ""
    if nxt in ("died", "end"):
        return None
    if end == "no_room" or work == "full":
        return "full hands"
    if end in ("store_met", "hunger", "fed_by_hearth"):
        return "enough (store met, sated)"
    if end in ("dark", "sleep", "asleep_or_resting") or nxt.startswith(("sleep", "walk:night")):
        return "night"
    if end in ("no_plant", "no_plant_read", "aim_lost", "place_closed"):
        return "emptied (no plant left to pick)"
    if end == "zero_line":
        return "the next plant not worth its step"
    if end in ("going_home", "hour_out") or nxt.startswith("walk:home"):
        return "time to go home"
    if nxt.startswith(("walk:gather", "walk:hunger")):
        return "a thought chose another place"
    return "other (thirst, a child, a call, hands...)"


def load(run):
    data = json.load(open(f"{run}/marches.json"))
    cols = data["gather_end_columns"]
    people = {p["id"]: p for p in data["people"]}
    dawn = {}  # (day, body) -> (x, y)
    with open(f"{run}/marches.walks.jsonl") as f:
        f.readline()
        for line in f:
            o = json.loads(line)
            for b, a in o.get("people", {}).items():
                dawn[(o["day"], int(b))] = (a[1], a[2])
    rows = []
    for r in data["gather_ends"]:
        row = dict(zip(cols, r))
        p = people.get(row["body"])
        if not p or row["kj"] <= 0:
            continue
        day = row["day"]
        if p["born"] == "start":
            age = (p["age_days_at_start"] + day - 1) / DAYS_PER_AGE_YEAR
        else:
            age = (day - p["born_day"]) / DAYS_PER_AGE_YEAR
        if age < ADULT_YEARS:
            continue
        row["run"], row["name"] = run, p.get("name")
        row["season"] = (day - 1) // SEASON_DAYS
        row["dawn"] = dawn.get((day, row["body"]))
        held = row["held_holding"]
        row["left_mind"] = bool(held) and row["held_closed"] is None
        row["left_world"] = row["world_kj"] >= row["kj"]
        rows.append(row)
    return rows


def dist(a, b):
    return math.hypot(a["x"] - b["x"], a["y"] - b["y"])


def pct(a, b):
    return f"{100 * a / b:.0f} %" if b else "–"


def med(values):
    return statistics.median(values) if values else None


def clusters(rows):
    """Greedy clusters of 16 m: [x, y, kJ]."""
    out = []
    for r in rows:
        for c in out:
            if math.hypot(c[0] - r["x"], c[1] - r["y"]) <= NEAR[0]:
                c[2] += r["kj"]
                break
        else:
            out.append([r["x"], r["y"], r["kj"]])
    return out


def table(runs):
    rows = [r for run in runs for r in load(run)]
    by_body = defaultdict(lambda: defaultdict(list))  # (run, body) -> day -> rows
    for r in rows:
        by_body[(r["run"], r["body"])][r["day"]].append(r)
    seasons = sorted({r["season"] for r in rows})
    keys = seasons + ["all"]
    tally = defaultdict(lambda: defaultdict(lambda: [0, 0]))  # name -> season -> [num, den]

    def add(name, season, num, den):
        for k in (season, "all"):
            tally[name][k][0] += num
            tally[name][k][1] += den

    for days in by_body.values():
        order = sorted(days)
        for prev, day in zip(order, order[1:]):
            before, now = days[prev], days[day]
            s = now[0]["season"]
            for t in NEAR:
                for g in now:
                    back = any(dist(g, b) <= t for b in before)
                    add(f"1 back ≤ {t} m, by count", s, back, 1)
                    add(f"1 back ≤ {t} m, by food (kJ)", s, back * g["kj"], g["kj"])
                for b in before:
                    back = any(dist(g, b) <= t for g in now)
                    for label, left in (("its mind holds food left", b["left_mind"]),
                                        ("its mind holds none left", not b["left_mind"]),
                                        ("the world holds as much as it took or more", b["left_world"]),
                                        ("the world holds less than it took", not b["left_world"])):
                        if left:
                            add(f"2 gone back to ≤ {t} m when {label}", s, back, 1)
    print(f"runs: {', '.join(runs)}; adult gatherings with food: {len(rows)}; "
          f"food {sum(r['kj'] for r in rows)} kJ")
    print("| measure | " + " | ".join(f"s{k + 1}" if k != "all" else "all" for k in keys) + " |")
    print("|---|" + "---|" * len(keys))
    for name in sorted(tally):
        cells = [pct(*tally[name][k]) for k in keys]
        print(f"| {name} (n={tally[name]['all'][1]}) | " + " | ".join(cells) + " |")

    places, top3, far = defaultdict(list), defaultdict(list), defaultdict(list)
    per = defaultdict(list)  # (season, run, body) -> rows
    for r in rows:
        for k in (r["season"], "all"):
            per[(k, r["run"], r["body"])].append(r)
            if r["dawn"]:
                far[k].append(math.hypot(r["x"] - r["dawn"][0], r["y"] - r["dawn"][1]))
    for (k, _, _), mine in per.items():
        if len(mine) < 5:
            continue
        cl = sorted((c[2] for c in clusters(mine)), reverse=True)
        places[k].append(len(cl))
        top3[k].append(sum(cl[:3]) / sum(cl))
    line = lambda name, f: print(f"| {name} | " + " | ".join(f(k) for k in keys) + " |")
    line("3 distinct places a person (median; 'all' = the whole run)", lambda k: f"{med(places[k]):.0f}")
    line("4 food at its three most used places (median)", lambda k: f"{100 * med(top3[k]):.0f} %")
    line("5 from where it stood at dawn (median, game m)", lambda k: f"{med(far[k]):.0f}")
    line("5 the same ×3.5 (real km)", lambda k: f"{med(far[k]) * REAL / 1000:.1f}")
    why = defaultdict(Counter)
    for r in rows:
        w = reason(r)
        if w:
            why[r["season"]][w] += 1
            why["all"][w] += 1
    for w, _ in why["all"].most_common():
        line(f"6 quit: {w}", lambda k: pct(why[k][w], sum(why[k].values())))
    left = [r for r in rows if reason(r)]
    print(f"quitting, its mind holding food left there: {pct(sum(r['left_mind'] for r in left), len(left))}; "
          f"the world holding as much as it took or more: {pct(sum(r['left_world'] for r in left), len(left))}; "
          f"its mind holding no place there: {pct(sum(r['held_plants'] is None for r in left), len(left))}; "
          f"median food a gathering {med([r['kj'] for r in rows])} kJ, "
          f"median left by the world {med([r['world_kj'] for r in rows])} kJ")


def person(body, first, last, run):
    for r in load(run):
        if r["body"] == body and first <= r["day"] <= last:
            hour = r["tick"] * 24 // 16200
            held = "no place held" if r["held_plants"] is None else f"holds {r['held_holding']}/{r['held_plants']} plants with food"
            print(f"j{r['day']} h{hour:02} ({r['x']},{r['y']}) {r['kind']} {r['kj']} kJ in {r['hand_min']} min; "
                  f"{held}, world {r['world_kj']} kJ left; {reason(r)}; dawn {r['dawn']} {r['name']}")


if __name__ == "__main__":
    args = sys.argv[1:]
    if args and args[0] == "--person":
        person(int(args[1]), int(args[2]), int(args[3]), args[4])
    elif args:
        table(args)
    else:
        sys.exit(__doc__)
