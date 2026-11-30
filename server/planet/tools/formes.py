#!/usr/bin/env python3
"""The table of the edges' shapes (study of 29 November 2026).

    tools/formes.py formes.json
    tools/formes.py --resume repere/formes-v21.json formes-v22.json [...]

reads what `bilan --shapes` wrote and prints, as markdown, the Earth
beside the mean of the planets: the page's drawn line and the model's
grid. `--resume`: the short table that compares versions (one column a
file, the mean of its planets), against the baseline kept in
`tools/repere/`.
"""
import json
import statistics
import sys



def resume(paths):
    """The few rows a version is compared on, one column a file."""
    files = [json.load(open(p)) for p in paths]
    S = "sinuosite (chemin sur corde)"
    C = "changements de nature sur le trait"
    N = "par nature dessinee"
    M = "mouvement reel lu sur 100 km de trait, pour mille de la longueur de chaque nature"
    T = "trait de la page"
    rev = [k for k in files[0][[s for s in files[0] if s != "Terre"][0]] if k.startswith("sens de plongee")][0]
    jou = [k for k in files[0][[s for s in files[0] if s != "Terre"][0]] if k.startswith("journal")][0]

    def col(d, f):
        xs = [f(d[s]) for s in d if s != "Terre"]
        xs = [x for x in xs if x is not None]
        return statistics.mean(xs) if xs else None

    def page(*path, idx=None):
        def f(v):
            x = get(v[T], path)
            return x if idx is None or x is None else x[idx]
        return f

    def changes(v):
        c = v[T][C]
        return c["changements par 1000 km"] - sum(x[0] for k, x in c.items() if k.startswith("dorsale <-> faille"))

    def share(*kinds):
        return lambda v: sum(get(v[T], (N, k, "pour mille des bords")) or 0 for k in kinds) / 10

    def speed(*kinds):
        def f(v):
            xs = [(get(v[T], (M, k, "vitesse relative, mm par an", "mediane")), get(v[T], (N, k, "km")) or 0) for k in kinds]
            xs = [(a, w) for a, w in xs if a is not None and w > 0]
            return sum(a * w for a, w in xs) / sum(w for _, w in xs) if xs else None
        return f

    sub = ("fosse-rouge", "arc-orange")
    rows = [
        ("retournements du sens de plongée, par planète", lambda v: v[rev][1], 1),
        ("paires-pas où le sens est net", lambda v: v[rev][0], 0),
        ("fosse, chemin sur corde, 500 km : médiane", page(S, "troncon 500 km, regle 100 km", "subduction", "mediane"), 2),
        ("fosse, 500 km : la plus tordue sur dix", page(S, "troncon 500 km, regle 100 km", "subduction", "dixieme-haut"), 2),
        ("fosse près d'îles, 500 km : médiane", page(S, "troncon 500 km, regle 100 km", "subduction / iles", "mediane"), 2),
        ("fosse près d'îles, 500 km : la plus tordue sur dix", page(S, "troncon 500 km, regle 100 km", "subduction / iles", "dixieme-haut"), 2),
        ("fosse, chemin sur corde, 2 000 km : médiane", page(S, "troncon 2000 km, regle 100 km", "subduction", "mediane"), 2),
        ("fosse, 2 000 km : la plus tordue sur dix", page(S, "troncon 2000 km, regle 100 km", "subduction", "dixieme-haut"), 2),
        ("fosse près d'îles, 2 000 km : médiane", page(S, "troncon 2000 km, regle 100 km", "subduction / iles", "mediane"), 2),
        ("dorsale, chemin sur corde, 500 km : médiane", page(S, "troncon 500 km, regle 100 km", "dorsale", "mediane"), 2),
        ("dorsale, 500 km : la plus tordue sur dix", page(S, "troncon 500 km, regle 100 km", "dorsale", "dixieme-haut"), 2),
        ("dorsale, chemin sur corde, 2 000 km : médiane", page(S, "troncon 2000 km, regle 100 km", "dorsale", "mediane"), 2),
        ("dorsale, 2 000 km : la plus tordue sur dix", page(S, "troncon 2000 km, regle 100 km", "dorsale", "dixieme-haut"), 2),
        ("tout le trait, 2 000 km : la plus tordue sur dix", page(S, "troncon 2000 km, regle 100 km", "tous", "dixieme-haut"), 2),
        ("trait, d'une jonction à la suivante, km : médiane", page("chaines (d'une jonction a la suivante), km", "mediane"), 0),
        ("dorsale <-> faille par 1 000 km de trait", page(C, "dorsale <-> faille par 1000 km (et sans les bouts < 30 km)", idx=0), 2),
        ("changements de nature par 1 000 km de trait (hors marches dessinées des dorsales)", changes, 2),
        ("dont rouge <-> orange", page(C, "arc-orange <-> fosse-rouge par 1000 km (et sans les bouts < 30 km)", idx=0), 2),
        ("vitesse aux fosses, mm par an (médiane)", speed(*sub), 0),
        ("vitesse aux dorsales, mm par an (médiane)", speed("dorsale"), 0),
        ("longueur des bords, milliers de km", lambda v: v[T][C]["longueur, km"] / 1000, 0),
        ("fosses, % des bords", share(*sub), 1),
        ("dont côté qui chevauche sans croûte (orange)", share("arc-orange"), 1),
        ("dorsales, % des bords", share("dorsale"), 1),
        ("failles, % des bords", share("faille"), 1),
        ("collisions, % des bords", share("collision"), 1),
        ("accostages, par planète", lambda v: v[jou][0], 0),
        ("morceaux de plaque donnés à la voisine, par planète", lambda v: v[jou][2], 0),
    ]
    print("| | " + " | ".join(p.rsplit("/", 1)[-1].removesuffix(".json") for p in paths) + " |")
    print("|---|" + "---|" * len(paths))
    for name, f, digits in rows:
        print(f"| {name} | " + " | ".join(fmt(col(d, f), digits) for d in files) + " |")


if sys.argv[1] == "--resume":
    def get(v, path):
        for p in path:
            if not isinstance(v, dict) or p not in v or v[p] is None:
                return None
            v = v[p]
        return v

    def fmt(x, digits=2):
        return "–" if x is None else f"{x:.{digits}f}"

    resume(sys.argv[2:])
    sys.exit(0)

d = json.load(open(sys.argv[1]))
seeds = [k for k in d if k != "Terre"]
cols = [("Terre", [d["Terre"]])] if "Terre" in d else []
cols.append(("trait de la page", [d[s]["trait de la page"] for s in seeds]))
cols.append(("grille du modèle", [d[s]["grille du modele (cases)"] for s in seeds]))


def get(v, path):
    for p in path:
        if not isinstance(v, dict) or p not in v or v[p] is None:
            return None
        v = v[p]
    return v


def mean(vs, path, idx=None):
    xs = [get(v, path) for v in vs]
    xs = [x if idx is None else x[idx] for x in xs if x is not None]
    return statistics.mean(xs) if xs else None


def fmt(x, digits=2):
    return "–" if x is None else f"{x:.{digits}f}"


def row(name, path, idx=None, digits=2):
    print(f"| {name} | " + " | ".join(fmt(mean(vs, path, idx), digits) for _, vs in cols) + " |")


print("| | " + " | ".join(n for n, _ in cols) + " |")
print("|---|" + "---|" * len(cols))
L = "longueur des bords selon la regle, km"
for r in ("10", "25", "50", "100", "200", "400", "800"):
    print(f"| longueur à la règle de {r} km, % du trait brut | " + " | ".join(
        fmt(statistics.mean(100 * v[L][f"regle {r} km"] / v[L]["trait brut"] for v in vs), 0) for _, vs in cols) + " |")
S = "sinuosite (chemin sur corde)"
for span in ("500", "2000"):
    for ruler in ("25", "100"):
        key = f"troncon {span} km, regle {ruler} km"
        for fam in ("tous", "subduction", "dorsale", "faille", "collision", "tous / large", "tous / iles",
                    "tous / continent", "subduction / large", "subduction / iles", "subduction / continent",
                    "dorsale / large", "dorsale / iles"):
            for q in ("mediane", "dixieme-haut"):
                row(f"sinuosité {span} km, règle {ruler} : {fam}, {q}", (S, key, fam, q))
C = "changements de nature sur le trait"
for k in sorted({k for _, vs in cols for v in vs for k in v[C]}):
    if "<->" in k:
        row(k + " [tous]", (C, k), 0)
        row(k + " [sans bouts]", (C, k), 1)
    elif k.startswith("contexte"):
        row(k + " [km]", (C, k), 0, 0)
        row(k + " [changements]", (C, k), 1)
    else:
        row(k, (C, k), None, 2)
N = "par nature dessinee"
for k in ("fosse-rouge", "arc-orange", "dorsale", "faille", "collision"):
    for f in ("pour mille des bords", "troncon median, km", "troncons de moins de 100 km", "km dans ces troncons courts", "km"):
        row(f"{k} : {f}", (N, k, f), None, 0)
    for i, c in enumerate(("large", "iles", "continent")):
        row(f"{k} : km {c}", (N, k, "km au large, pres d'iles, pres d'un continent"), i, 0)
M = "mouvement reel lu sur 100 km de trait, pour mille de la longueur de chaque nature"
for k in ("fosse-rouge", "arc-orange", "dorsale", "faille", "collision"):
    for f in ("rapproche de face", "rapproche de biais", "glisse", "ecarte de biais", "ecarte de face", "lent"):
        row(f"mouvement, {k} : {f} ‰", (M, k, f), None, 0)
    for q in ("mediane", "dixieme-haut"):
        row(f"vitesse relative, {k} : {q}", (M, k, "vitesse relative, mm par an", q), None, 0)
for q in ("mediane", "dixieme-haut", "n"):
    row(f"chaînes entre jonctions, km : {q}", ("chaines (d'une jonction a la suivante), km", q), None, 0)
if seeds:
    key = [k for k in d[seeds[0]] if k.startswith("cases du cote")][0]
    print("\n" + key)
    for s in seeds:
        print(s, d[s][key])
    print("\n| grille au fil de l'histoire | " + " | ".join(d[seeds[0]]["grille du modele au fil de l'histoire"].keys()) + " |")
    H = "grille du modele au fil de l'histoire"
    for fam in ("tous", "subduction", "dorsale", "faille"):
        for q in ("mediane", "dixieme-haut"):
            print(f"| sinuosité 500 km règle 100, {fam}, {q} | " + " | ".join(
                fmt(mean([d[s][H][t] for s in seeds], (S, "troncon 500 km, regle 100 km", fam, q)))
                for t in d[seeds[0]][H]) + " |")
    print("| km de bords | " + " | ".join(fmt(mean([d[s][H][t] for s in seeds], (C, "longueur, km")), 0) for t in d[seeds[0]][H]) + " |")
