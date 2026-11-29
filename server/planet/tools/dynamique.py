#!/usr/bin/env python3
"""The plates' dynamics read from `bilan --dynamics` (the audit of 29
November 2026), and its figures.

    tools/dynamique.py resume DYN.json
        the budgets, the forces' shares, the plates' inconsistencies, the
        trenches, the pairs' edges, the collisions, the margins: means of
        the planets of the file, as JSON on the standard output.

    tools/dynamique.py bande FRAMES OUT.png --plaque N [--pas 0,5,10]
                       [--centre LAT,LON] [--large DEG] [--titre T]
        a strip of one seed's history (`bilan --dynamics --frames
        FRAMES`): the plates, the continents darker, the edges by kind,
        the trenches' hinges with their teeth on the riding plate; one
        plate lit (`--plaque`: its name at each step, `t:name,...`, or
        one name), its turn drawn as arrows.

    tools/dynamique.py courbes DYN.json OUT.png [--graine 44] [--lignee N]
        one plate's life as curves: its area and what makes it change,
        its forces and its speed.

    tools/dynamique.py budget DYN.json OUT.png
        the surface made and destroyed at each step, mean of the planets.

    tools/dynamique.py schema OUT.png
        the plate as a conveyor, in nature and in the model (a drawing).

Needs Pillow and numpy.
"""
import argparse
import json
import math
import sys


def mean(v):
    v = list(v)
    return sum(v) / len(v) if v else 0.0


def resume(path):
    data = json.load(open(path))
    out = {}
    n = len(data)
    tot = lambda key: mean(sum(s[key] for s in g["pas"][1:]) for g in data.values())
    made, lost_o, lost_c = tot("fabrique_km2"), tot("perdu_ocean_km2"), tot("perdu_continent_km2")
    re_o, re_c, nameless = tot("remontre_ocean_km2"), tot("remontre_continent_km2"), tot("sans_nom_net_km2")
    lines = tot("englouti_aux_lignes_km2")
    handed = {}
    for g in data.values():
        for s in g["pas"]:
            for k, v in s["change_de_plaque_km2"].items():
                handed[k] = handed.get(k, 0) + v / n
    out["budget, M km2 par planete sur 200 Ma"] = {
        "plancher fabrique (age 0)": round(made / 1e6, 1),
        "ocean sorti de la vue": round(lost_o / 1e6, 1),
        "ocean remontre (cache puis montre)": round(re_o / 1e6, 1),
        "ocean detruit net": round((lost_o - re_o) / 1e6, 1),
        "englouti d'apres les lignes de fosse (vitesse x longueur)": round(lines / 1e6, 1),
        "continent sorti de la vue": round(lost_c / 1e6, 1),
        "continent remontre": round(re_c / 1e6, 1),
        "continent net (remontre - sorti)": round((re_c - lost_c) / 1e6, 1),
        "cases redessinees sans nom, net": round(nameless / 1e6, 1),
        "loin des fosses (plus de 550 km): ocean sorti, remontre": [
            round(tot("loin_des_fosses_perdu_ocean_km2") / 1e6, 1),
            round(tot("loin_des_fosses_remontre_ocean_km2") / 1e6, 1),
        ],
        "croute qui change de plaque, par cause": {k: round(v / 1e6, 1) for k, v in sorted(handed.items(), key=lambda x: -x[1])},
        "plisse au-dessus d'une fosse": round(tot("plisse_km2") / 1e6, 2),
        "passe dessous (collision, accostage)": round(tot("passe_dessous_km2") / 1e6, 2),
    }
    # Forces: shares along the real motion, weighted by area.
    names = ["traction", "succion", "dorsales", "manteau"]
    share = {"toutes": [0.0] * 4, "plus de moitie continent": [0.0] * 4, "moins d'un dixieme continent": [0.0] * 4}
    agree, speed_err, weight = 0.0, 0.0, 0.0
    flags = {k: 0.0 for k in [
        "pas-plaques (plus de 1 M km2)", "sans dorsale", "sans dorsale et grandit de plus de 1 % par pas",
        "plonge quelque part", "s'eloigne de sa propre fosse", "tractions opposees (moins de 0,5)",
        "tractions opposees et grandit", "chevauche et recule (s'eloigne de la fosse qu'elle chevauche)",
        "plonge sur plus du tiers de son tour", "sans aucune force motrice (moins de 2 mm/an) mais bouge a plus de 10",
    ]}
    toward = [0.0, 0.0]
    for g in data.values():
        for p in g["plaques"]:
            steps = p["pas"]
            for k, s in enumerate(steps):
                a = s["km2"]
                if a < 1e6:
                    continue
                comp = s["dans_le_sens_du_mouvement_mm"]
                kinds = ["toutes"]
                if 2 * s["continent_km2"] >= a:
                    kinds.append("plus de moitie continent")
                if 10 * s["continent_km2"] < a:
                    kinds.append("moins d'un dixieme continent")
                for kind in kinds:
                    for i in range(4):
                        share[kind][i] += max(comp[i], 0) * a
                agree += s["accord_prevu_reel"] * a
                speed_err += s["ecart_mm"] * a
                weight += a
                flags["pas-plaques (plus de 1 M km2)"] += 1
                ridge = sum(c["natures"][0] + c["natures"][1] for c in s["cotes"])
                edge = sum(c["cases"] for c in s["cotes"])
                sink = sum(c["natures"][3] for c in s["cotes"])
                grows = k + 1 < len(steps) and steps[k + 1]["km2"] > 1.01 * a
                if ridge < 5:
                    flags["sans dorsale"] += 1
                    flags["sans dorsale et grandit de plus de 1 % par pas"] += grows
                if s["fosse_ou_elle_plonge_km"] > 500:
                    flags["plonge quelque part"] += 1
                    flags["s'eloigne de sa propre fosse"] += s["va_vers_sa_fosse_mm"] < 0
                    opp = 0 <= s["tractions_opposees"] < 0.5
                    flags["tractions opposees (moins de 0,5)"] += opp
                    flags["tractions opposees et grandit"] += opp and grows
                    toward[0] += s["va_vers_sa_fosse_mm"] * s["fosse_ou_elle_plonge_km"]
                    toward[1] += s["fosse_ou_elle_plonge_km"]
                if s["fosse_ou_elle_chevauche_km"] > 500 and s["avance_sur_sa_fosse_mm"] < 0:
                    flags["chevauche et recule (s'eloigne de la fosse qu'elle chevauche)"] += 1
                if edge and 3 * sink > edge:
                    flags["plonge sur plus du tiers de son tour"] += 1
                if s["forces_mm"]["somme"] < 2 and s["vitesse_reelle_mm"] > 10:
                    flags["sans aucune force motrice (moins de 2 mm/an) mais bouge a plus de 10"] += 1
    out["part du mouvement par force, % (dans le sens du mouvement reel, pondere par la surface)"] = {
        kind: {names[i]: round(100 * v[i] / max(sum(v), 1e-9), 1) for i in range(4)} for kind, v in share.items()
    }
    out["accord entre le mouvement refait par l'outil et le mouvement reel (1 = meme sens), ecart moyen mm/an"] = [
        round(agree / weight, 3), round(speed_err / weight, 1)]
    out["vitesse vers sa fosse, mm/an (moyenne ponderee par la longueur de fosse)"] = round(toward[0] / max(toward[1], 1), 1)
    out["incoherences, pas-plaques par planete"] = {k: round(v / n, 1) for k, v in flags.items()}
    # Trenches.
    st = lambda key: mean(mean(s[key] for s in g["pas"]) for g in data.values())
    ch = lambda key: mean(sum(s["charnieres"][key] for s in g["pas"]) for g in data.values())
    lives = [t["dernier_pas"] - t["premier_pas"] + 1 for g in data.values() for t in g["fosses"]]
    births = {}
    for g in data.values():
        for t in g["fosses"]:
            births[t["naissance"]] = births.get(t["naissance"], 0) + 1 / n
    lives.sort()
    out["fosses"] = {
        "km de fosse, moyenne des pas": round(st("fosse_km")),
        "troncons separes (charnieres qui se touchent), moyenne des pas": round(st("lignes_de_fosse"), 1),
        "numeros de fosse vivants, moyenne des pas": round(st("numeros_de_fosse"), 1),
        "fosses nees par planete, par cause": {k: round(v, 1) for k, v in births.items()},
        "vie d'un numero de fosse, pas: mediane, 9e decile, max": [lives[len(lives) // 2], lives[9 * len(lives) // 10], lives[-1]],
        "numeros vus un seul pas, %": round(100 * sum(1 for x in lives if x == 1) / len(lives), 1),
        "fosses qui se rejoignent (deux numeros separes au pas d'avant), par planete": round(mean(sum(s["fosses_qui_se_rejoignent"] for s in g["pas"]) for g in data.values()), 1),
        "km de fosse doublee (une autre a 150-400 km en travers), moyenne des pas": round(st("fosse_doublee_km")),
        "charnieres ajoutees au bout d'une fosse (prolongees), par planete": round(ch("prolongees")),
        "charnieres nees d'un front, fosses": round(ch("nees_front")),
        "recul de la charniere vers la plaque qui plonge, mm/an, moyenne": round(st("recul_charniere_mm"), 1),
        "part de la fosse qui avance vers la plaque du dessus, %": round(100 * st("fosse_qui_avance_km") / st("fosse_km"), 1),
        "age du plancher englouti, Ma, moyenne": round(st("age_englouti_ma"), 1),
        "front serre, km, moyenne des pas": round(mean(mean(s["charnieres"]["front_km"] for s in g["pas"]) for g in data.values())),
    }
    fam = None
    trans = [[0.0] * 5 for _ in range(5)]
    dur = [[] for _ in range(4)]
    births_r = [0.0] * 4
    for g in data.values():
        b = g["bords_par_paire"]
        fam = b["familles"]
        key = [k for k in b if k.startswith("transitions")][0]
        for i in range(5):
            for j in range(5):
                trans[i][j] += b[key][i][j] / n
        for i in range(4):
            dur[i] += b["durees_pas"][i]
        kb = [k for k in b if k.startswith("dorsales_nees")][0]
        for i in range(4):
            births_r[i] += b[kb][i] / n
    out["bords par paire de plaques (nature dominante)"] = {
        "familles": fam + ["absent"],
        "passages par planete (ligne avant, colonne apres)": [[round(x, 1) for x in row] for row in trans],
        "duree d'un episode, pas: mediane, moyenne, nombre par planete": {
            fam[i]: [sorted(dur[i])[len(dur[i]) // 2] if dur[i] else 0, round(mean(dur[i]), 1), round(len(dur[i]) / n, 1)] for i in range(4)},
        "dorsales nees par planete: au depart; avec un rift; paire nouvelle sans rift; par changement de nature": [round(x, 1) for x in births_r],
    }
    # The crust's volume as the pieces hold it (version 24).
    if all("volume_croute_km3" in g["pas"][0] for g in data.values()):
        ch = lambda i: mean(100 * (g["pas"][-1]["volume_croute_km3"][i] / max(g["pas"][0]["volume_croute_km3"][i], 1) - 1) for g in data.values())
        out["volume de croute dans les pieces, variation du depart a aujourd'hui, %: continents, iles et arcs accretes"] = [round(ch(0), 1), round(ch(1), 1)]
    # The ridges as objects (version 24).
    if all("dorsales" in g for g in data.values()):
        rsum = lambda key: mean(sum(s["dorsales_modele"][key] for s in g["pas"][1:]) for g in data.values())
        rvec = lambda key, i: mean(sum(s["dorsales_modele"][key][i] for s in g["pas"][1:]) for g in data.values())
        lives = sorted(o[3] - o[2] + 1 for g in data.values() for o in g["dorsales"]["objets"])
        flives = sorted(f[1] - f[0] + 1 for g in data.values() for f in g["dorsales"]["failles"])
        out["dorsales comme objets (v24), par planete"] = {
            "nees: au depart, d'un rift, le long d'un bord": [round(rvec("nees_depart_rift_bord", i), 1) for i in range(3)],
            "nees le long d'un bord qui etait: faille, rien (front, paire nouvelle), fosse, collision": [round(rvec("bord_faille_rien_fosse_collision", i), 1) for i in range(4)],
            "mortes: leurs plaques se rapprochent": round(rsum("fermees"), 1),
            "cretes avalees par une fosse, perdues (tenue de comptes)": [round(rsum("cretes_avalees")), round(rsum("cretes_perdues"))],
            "cretes ajoutees au bout": round(rsum("crêtes_allongees")),
            "cases de plancher neuf: par la ligne, par vote": [round(rsum("cases_par_la_ligne")), round(rsum("cases_par_vote"))],
            "vie d'une dorsale, pas: mediane, 9e decile": [lives[len(lives) // 2], lives[9 * len(lives) // 10]] if lives else [],
            "vie d'une faille de dorsale, pas: mediane, 9e decile, nombre": [flives[len(flives) // 2], flives[9 * len(flives) // 10], round(len(flives) / n, 1)] if flives else [],
            "dorsales vivantes, cretes de segment, cretes de faille, moyenne des pas": [round(mean(mean(s["dorsales_modele"][k] for s in g["pas"]) for g in data.values()), 1) for k in ["dorsales_vivantes", "cretes_segment", "cretes_faille"]],
        }
    asym = []
    for g in data.values():
        key = [k for k in g if k.startswith("plancher_fabrique_par_paire")][0]
        for a, b, ma, mb in g[key]:
            asym.append(abs(ma - mb) / (ma + mb))
    asym.sort()
    out["dorsales: partage du plancher neuf entre les deux plaques, ecart |a-b|/(a+b): mediane, 9e decile, paires"] = [
        round(asym[len(asym) // 2], 2), round(asym[9 * len(asym) // 10], 2), len(asym)] if asym else []
    out["jonctions triples, moyenne des pas; quadruples"] = [round(st("jonctions_triples"), 1), round(st("jonctions_quadruples"), 2)]
    m = lambda key: mean(mean(s["marge_sur_fosse"][key] for s in g["pas"]) for g in data.values())
    out["marge de continent au-dessus d'une fosse, cases par pas"] = {
        "toutes": round(m("cases")), "avance reelle > 10 mm/an": round(m("avance_reelle_plus_de_10")),
        "poussee hors succion > 10 mm/an": round(m("poussee_hors_succion_plus_de_10")), "les deux (elle plisse)": round(m("les_deux")),
        "raccourcissement du, mm/an, moyenne sur toutes": round(m("raccourcissement_du_mm"), 2),
        "croute de plus de 45 km, cases aujourd'hui": round(mean(g["pas"][-1]["croute_plus_de_45_km_cases"] for g in data.values())),
        "croute de plus de 60 km, cases aujourd'hui": round(mean(g["pas"][-1]["croute_plus_de_60_km_cases"] for g in data.values()), 1),
    }
    cols = [c for g in data.values() for c in g["collisions"]]
    big = [c for c in cols if min(c["km2"]) > 1e6]
    ends = {0: "en cours", 1: "les plaques s'ecartent le long du front", 2: "les continents ne se touchent plus (l'un passe dessous en entier, ou glisse)", 3: "plaque prise par une autre"}
    by_end = {}
    for c in cols:
        key = (ends.get(c["fin"], str(c["fin"])) if c["fin_ma"] is not None else "en cours") + (" (1 pas)" if c["pas"] <= 1 else "")
        by_end[key] = by_end.get(key, 0) + 1 / n
    out["collisions"] = {
        "commencees par planete": round(len(cols) / n, 1), "entre deux vrais continents": round(len(big) / n, 1),
        "par fin": {k: round(v, 1) for k, v in sorted(by_end.items())},
        "rapprochement total, km: mediane, max": [sorted(c["rapproche_km"] for c in cols)[len(cols) // 2], max(c["rapproche_km"] for c in cols)] if cols else [],
        "front, cases: mediane, max": [sorted(c["front_cases"] for c in cols)[len(cols) // 2], max(c["front_cases"] for c in cols)] if cols else [],
        "detail": [[c["km2"][0] // 1000, c["km2"][1] // 1000, c["debut_ma"], c["fin_ma"], c["pas"], c["fin"], c["epaisseur_km"], c["rapproche_km"], c["front_cases"]] for c in cols],
    }
    json.dump(out, sys.stdout, ensure_ascii=False, indent=1)
    print()


# The colours of a strip. Plates: one muted colour a name; the kinds of
# edge: ridge, rift, fault, the side that sinks, the side that rides,
# collision.
PLATES = [
    (126, 176, 213), (232, 196, 120), (150, 205, 160), (214, 160, 190), (170, 160, 215), (224, 170, 130),
    (140, 200, 200), (205, 205, 130), (190, 150, 150), (130, 170, 150), (220, 190, 220), (160, 185, 120),
    (200, 170, 100), (120, 150, 200), (230, 150, 150), (170, 210, 230),
]
KINDS = {1: (12, 163, 12), 2: (120, 210, 120), 3: (237, 161, 0), 4: (208, 59, 59), 5: (235, 104, 52), 6: (98, 80, 214)}
KIND_NAMES = [
    (1, "dorsale (les plaques s'écartent)"), (3, "faille (elles glissent)"),
    (4, "fosse, côté qui plonge"), (5, "fosse, côté qui chevauche"), (6, "collision"), (2, "déchirure de continent"),
]
INK = (11, 11, 11)


def load_frames(folder):
    import numpy as np

    lines = json.load(open(f"{folder}/lignes.json"))
    cells = lines["cases"]
    raster = np.fromfile(f"{folder}/raster.bin", dtype="<u4").reshape(720, 1440)
    centres = np.array(lines["centres"], dtype=float) / 10.0

    def layer(t):
        raw = open(f"{folder}/pas-{t:02d}.bin", "rb").read()
        u8 = np.frombuffer(raw, dtype=np.uint8, count=3 * cells).reshape(3, cells)
        rest = np.frombuffer(raw, dtype="<u2", offset=3 * cells, count=2 * cells).reshape(2, cells)
        return {"plate": u8[0], "class": u8[1], "kind": u8[2], "thick": rest[0], "age": rest[1]}

    return lines, raster, centres, layer


def xyz(lat, lon):
    import numpy as np

    la, lo = np.radians(lat), np.radians(lon)
    return np.stack([np.cos(la) * np.cos(lo), np.cos(la) * np.sin(lo), np.sin(la)], axis=-1)


def view(centre, radius_deg, size):
    """An orthographic view: each pixel's place (lat, lon), and the way
    back from a place to a pixel."""
    import numpy as np

    c = xyz(*centre)
    east = np.cross([0, 0, 1.0], c)
    east = east / (np.linalg.norm(east) or 1)
    north = np.cross(c, east)
    r = math.sin(math.radians(radius_deg))
    u = (np.arange(size) + 0.5) / size * 2 - 1
    uu, vv = np.meshgrid(u * r, -u * r)
    inside = uu**2 + vv**2 <= 1.0
    ww = np.sqrt(np.clip(1 - uu**2 - vv**2, 0, 1))
    p = uu[..., None] * east + vv[..., None] * north + ww[..., None] * c
    lat = np.degrees(np.arcsin(np.clip(p[..., 2], -1, 1)))
    lon = np.degrees(np.arctan2(p[..., 1], p[..., 0]))

    def to_pixel(points):
        points = np.atleast_2d(points)
        x = points @ east / r
        y = points @ north / r
        front = points @ c > 0.02
        return (x + 1) / 2 * size, (1 - y) / 2 * size, front & (x**2 + y**2 < 1)

    return lat, lon, inside, to_pixel


def tile(frames, t, centre, radius, size, plate=None, trenches=False, arrows=True, thick=False):
    import numpy as np
    from PIL import Image, ImageDraw

    lines, raster, centres, layer = frames
    lay = layer(t)
    lat, lon, inside, to_pixel = view(centre, radius, size)
    j = np.clip(((90 - lat) / 180 * 720).astype(int), 0, 719)
    i = np.clip(((lon + 180) / 360 * 1440).astype(int), 0, 1439)
    cell = raster[j, i]
    pl = lay["plate"][cell]
    rgb = np.array(PLATES, dtype=float)[pl % len(PLATES)]
    cont = lay["class"][cell] != 0
    if thick:
        # The crust's thickness on the continents: plain, then darker.
        th = lay["thick"][cell].astype(float) / 10.0
        shade = np.clip((th - 35) / 25, 0, 1)[..., None]
        rgb = np.where(cont[..., None], np.array([225, 215, 190.0]) * (1 - shade) + np.array([110, 40, 20.0]) * shade, np.array([205, 222, 235.0]))
        thin = (th < 30) & cont
        rgb = np.where(thin[..., None], np.array([180, 205, 170.0]), rgb)
    else:
        if plate is not None:
            mine = pl == plate
            rgb = np.where(mine[..., None], rgb * 0.92, rgb * 0.35 + 255 * 0.65 * 0.97)
        rgb = np.where(cont[..., None], rgb * 0.68, rgb)
    kind = lay["kind"][cell]
    for k, colour in KINDS.items():
        on = kind == k
        if trenches and k in (4, 5):
            # The hinges themselves show the trenches.
            rgb = np.where(on[..., None], rgb * 0.8 + np.array(colour, dtype=float) * 0.2, rgb)
            continue
        if plate is not None and not thick:
            strong = on & (pl == plate)
            rgb = np.where(strong[..., None], np.array(colour, dtype=float), rgb)
            weak = on & (pl != plate)
            rgb = np.where(weak[..., None], rgb * 0.45 + np.array(colour, dtype=float) * 0.55, rgb)
        else:
            rgb = np.where(on[..., None], rgb * (0.55 if thick else 0.2) + np.array(colour, dtype=float) * (0.45 if thick else 0.8), rgb)
    rgb = np.where(inside[..., None], rgb, 252.0)
    img = Image.fromarray(rgb.astype(np.uint8), "RGB")
    draw = ImageDraw.Draw(img)
    hinges = lines["charnieres"][t]
    if hinges:
        h = np.array([row[:10] for row in hinges], dtype=float)
        at, to = xyz(h[:, 0] / 10, h[:, 1] / 10), xyz(h[:, 2] / 10, h[:, 3] / 10)
        x0, y0, ok = to_pixel(at)
        x1, y1, _ = to_pixel(to)
        scale = max(1.0, 0.6 * size / 420 * (90 / radius) ** 0.5)
        for k in range(len(hinges)):
            if not ok[k]:
                continue
            dx, dy = x0[k] - x1[k], y0[k] - y1[k]
            n = math.hypot(dx, dy) or 1
            colour = INK
            if trenches:
                colour = [(208, 59, 59), (42, 120, 214), (0, 131, 0), (98, 80, 214), (235, 104, 52), (27, 175, 122), (150, 60, 120), (90, 90, 90)][int(h[k, 4]) % 8]
            r = 2.6 * scale if trenches else 1.0 * scale
            tick = (6.0 if trenches else 3.0) * scale
            draw.line([x0[k], y0[k], x0[k] + dx / n * tick, y0[k] + dy / n * tick], fill=colour, width=max(1, int(scale)))
            draw.ellipse([x0[k] - r, y0[k] - r, x0[k] + r, y0[k] + r], fill=colour)
    if plate is not None and arrows:
        w = np.array(lines["tours"][t][plate], dtype=float) / 1000.0
        mine = np.nonzero(lay["plate"] == plate)[0]
        if len(mine) and np.linalg.norm(w) > 0.5:
            pick = mine[:: max(1, len(mine) // 28)]
            pts = xyz(centres[pick, 0], centres[pick, 1])
            v = np.cross(w, pts)
            ahead = pts + v * 0.0022
            ahead /= np.linalg.norm(ahead, axis=1)[:, None]
            x0, y0, ok = to_pixel(pts)
            x1, y1, ok1 = to_pixel(ahead)
            for k in range(len(pick)):
                if not (ok[k] and ok1[k]):
                    continue
                dx, dy = x1[k] - x0[k], y1[k] - y0[k]
                n = math.hypot(dx, dy)
                if n < 2:
                    continue
                draw.line([x0[k], y0[k], x1[k], y1[k]], fill=(255, 255, 255), width=4)
                draw.line([x0[k], y0[k], x1[k], y1[k]], fill=INK, width=2)
                ux, uy = dx / n, dy / n
                head = [(x1[k] + ux * 5, y1[k] + uy * 5), (x1[k] - uy * 4, y1[k] + ux * 4), (x1[k] + uy * 4, y1[k] - ux * 4)]
                draw.polygon(head, fill=INK, outline=(255, 255, 255))
    return img


def font(size, bold=False):
    from PIL import ImageFont

    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    try:
        return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{name}", size)
    except OSError:
        return ImageFont.load_default()


def bande(args):
    from PIL import Image, ImageDraw

    frames = load_frames(args.frames)
    steps = [int(x) for x in args.pas.split(",")]
    names, notes = {}, {}
    if args.dyn:
        plates = json.load(open(args.dyn))[f"graine {args.graine}"]["plaques"]
        for s in plates[args.lignee]["pas"]:
            names[s["t"]] = s["nom"]
            notes[s["t"]] = f"{s['km2'] / 1e6:.0f} M km², {s['vitesse_du_pas_mm']:.0f} mm/an"
    elif args.plaque is not None:
        names = {t: args.plaque for t in steps}
    centre = tuple(float(x) for x in args.centre.split(","))
    size, cols = args.taille, args.cols
    rows = (len(steps) + cols - 1) // cols
    head, foot, gap = 34, 64, 8
    sheet = Image.new("RGB", (cols * size + (cols - 1) * gap, rows * (size + head) + foot + (44 if args.titre else 0)), (252, 252, 251))
    draw = ImageDraw.Draw(sheet)
    top = 0
    if args.titre:
        draw.text((6, 8), args.titre, font=font(22, True), fill=INK)
        top = 44
    last = len(frames[0]["charnieres"]) - 1
    for k, t in enumerate(steps):
        x, y = k % cols * (size + gap), top + k // cols * (size + head)
        img = tile(frames, t, centre, args.large, size, names.get(t), args.fosses, not args.sans_fleches, args.epaisseur)
        sheet.paste(img, (x, y + head))
        label = f"il y a {(last - t) * 5} Ma"
        if t in notes:
            label += f" : {notes[t]}"
        elif names and t not in names:
            label += " : la plaque n'existe pas"
        draw.text((x + 4, y + 8), label, font=font(16, True), fill=INK)
    y = sheet.height - foot + 10
    x = 6
    if args.epaisseur:
        items = [((225, 215, 190), "croûte normale (35 km)"), ((168, 128, 105), "50 km"), ((110, 40, 20), "60 km et plus"), ((180, 205, 170), "amincie (moins de 30 km)")]
        for colour, name in items:
            draw.rectangle([x, y, x + 18, y + 14], fill=colour)
            draw.text((x + 24, y - 1), name, font=font(14), fill=INK)
            x += 34 + draw.textlength(name, font=font(14))
        x, y = 6, y + 24
    for code, name in KIND_NAMES:
        draw.rectangle([x, y, x + 18, y + 14], fill=KINDS[code])
        draw.text((x + 24, y - 1), name, font=font(14), fill=INK)
        x += 34 + draw.textlength(name, font=font(14))
        if x > sheet.width - 260:
            x, y = 6, y + 22
    note = "points : la ligne de fosse que le modèle garde, trait du côté qui chevauche"
    if not args.sans_fleches and names:
        note += " ; flèches : mouvement de la plaque"
    draw.text((x, y - 1), note, font=font(14), fill=(82, 81, 78))
    sheet.save(args.out)
    print(args.out, sheet.size)


SERIES = ["#2a78d6", "#eb6834", "#1baf7a", "#eda100"]


def chart(draw, box, xs, series, title, zero=True):
    """A small line chart drawn with Pillow: `series` is a list of (name,
    values, colour, dashed); the x axis is millions of years before
    today, the oldest on the left. One scale; a legend under the title."""
    x0, y0, x1, y1 = box
    grid, soft = (230, 229, 224), (82, 81, 78)
    draw.text((x0, y0), title, font=font(16, True), fill=INK)
    lx = x0
    for name, _, colour, dashed in series:
        draw.line([lx, y0 + 34, lx + 22, y0 + 34], fill=colour, width=3)
        if dashed:
            draw.line([lx + 8, y0 + 34, lx + 14, y0 + 34], fill=(252, 252, 251), width=3)
        draw.text((lx + 28, y0 + 25), name, font=font(13), fill=INK)
        lx += 44 + draw.textlength(name, font=font(13))
        if lx > x1 - 250:
            lx, y0 = x0, y0 + 20
    top, left = y0 + 52, x0 + 56
    values = [v for _, vs, _, _ in series for v in vs]
    lo, hi = min(values + ([0] if zero else [])), max(values + ([0] if zero else []))
    if hi == lo:
        hi = lo + 1
    span = hi - lo
    unit = 10 ** math.floor(math.log10(span / 4))
    unit = next(u for u in (unit, 2 * unit, 5 * unit, 10 * unit) if span / u <= 6)
    lo, hi = math.floor(lo / unit) * unit, math.ceil(hi / unit) * unit
    px = lambda x: left + (max(xs) - x) / (max(xs) - min(xs) or 1) * (x1 - left - 10)
    py = lambda v: y1 - 24 - (v - lo) / (hi - lo) * (y1 - 24 - top)
    v = lo
    while v <= hi + 1e-9:
        draw.line([left, py(v), x1 - 10, py(v)], fill=(150, 149, 142) if abs(v) < 1e-9 else grid, width=1)
        label = f"{v:g}"
        draw.text((left - 8 - draw.textlength(label, font=font(12)), py(v) - 7), label, font=font(12), fill=soft)
        v += unit
    for x in range(0, int(max(xs)) + 1, 25):
        if x >= min(xs):
            label = f"{x} Ma" if x else "aujourd'hui"
            draw.text((px(x) - (20 if x else 62), y1 - 20), label, font=font(12), fill=soft)
    for _, vs, colour, dashed in series:
        pts = [(px(x), py(v)) for x, v in zip(xs, vs)]
        if dashed:
            for a, b in list(zip(pts, pts[1:]))[::2]:
                draw.line([a, b], fill=colour, width=3)
        else:
            draw.line(pts, fill=colour, width=3, joint="curve")


def courbes(args):
    from PIL import Image, ImageDraw

    plates = json.load(open(args.dyn))[f"graine {args.graine}"]["plaques"]
    steps = plates[args.lignee]["pas"]
    ma = [s["ma"] for s in steps]
    w, h = 1000, 1010
    img = Image.new("RGB", (w, h), (252, 252, 251))
    draw = ImageDraw.Draw(img)
    top = 0
    if args.titre:
        draw.text((16, 12), args.titre, font=font(20, True), fill=INK)
        top = 44
    each = (h - top) // 3
    chart(draw, (16, top + 6, w - 10, top + each - 8), ma, [("surface de la plaque", [s["km2"] / 1e6 for s in steps], (11, 11, 11), False)], "Surface, millions de km²")
    net = [(sum(v for _, v in s["recu"]) - sum(v for _, v in s["donne"])) / 1e6 for s in steps]
    chart(draw, (16, top + each + 6, w - 10, top + 2 * each - 8), ma[1:], [
        ("plancher fabriqué à ses dorsales", [s["fabrique_km2"] / 1e6 for s in steps][1:], SERIES[0], False),
        ("plancher détruit (compté en négatif)", [-(s["perdu_ocean_km2"] - s["remontre_ocean_km2"]) / 1e6 for s in steps][1:], SERIES[1], False),
        ("croûte reçue d'une autre plaque moins croûte donnée", [max(-12, min(12, v)) for v in net][1:], SERIES[2], False),
    ], "Ce qui change sa surface, millions de km² par pas de 5 Ma (échanges coupés à ± 12)")
    comp = list(zip(*[s["dans_le_sens_du_mouvement_mm"] for s in steps]))
    chart(draw, (16, top + 2 * each + 6, w - 10, top + 3 * each - 8), ma, [
        ("traction de ce qui pend à ses fosses", comp[0], SERIES[0], False),
        ("succion vers une fosse qu'elle chevauche", comp[1], SERIES[1], False),
        ("poussée des dorsales", comp[2], SERIES[2], False),
        ("manteau qui porte le continent", comp[3], SERIES[3], False),
        ("vitesse réelle (après le frein du manteau)", [s["vitesse_reelle_mm"] for s in steps], (11, 11, 11), True),
    ], "Ce qui la pousse dans le sens où elle va, mm par an (forces comptées avant le frein)")
    img.save(args.out)
    print(args.out)


def budget(args):
    """The surface made and destroyed at each step, mean of the planets."""
    from PIL import Image, ImageDraw

    data = json.load(open(args.dyn))
    seeds = list(data.values())
    n = len(seeds[0]["pas"])
    avg = lambda fn: [sum(fn(g["pas"][t]) for g in seeds) / len(seeds) / 1e6 for t in range(1, n)]
    ma = [seeds[0]["pas"][t]["ma"] for t in range(1, n)]
    img = Image.new("RGB", (1000, 700), (252, 252, 251))
    draw = ImageDraw.Draw(img)
    chart(draw, (16, 10, 990, 340), ma, [
        ("plancher fabriqué (croûte neuve)", avg(lambda s: s["fabrique_km2"]), SERIES[0], False),
        ("plancher détruit, net", avg(lambda s: s["perdu_ocean_km2"] - s["remontre_ocean_km2"]), SERIES[1], False),
        ("détruit d'après les lignes de fosse (vitesse × longueur)", avg(lambda s: s["englouti_aux_lignes_km2"]), SERIES[2], False),
    ], "Surface fabriquée et détruite, millions de km² par pas de 5 Ma (moyenne des six planètes)")
    hand = lambda s: sum(v for k, v in s["change_de_plaque_km2"].items() if k.startswith("seuils") or k.startswith("aucun"))
    chart(draw, (16, 360, 990, 690), ma, [
        ("croûte passée d'une plaque à l'autre par un seuil de taille ou sans événement", avg(hand), SERIES[3], False),
        ("plancher détruit à plus de 550 km de toute fosse, net", avg(lambda s: s["loin_des_fosses_perdu_ocean_km2"] - s["loin_des_fosses_remontre_ocean_km2"]), SERIES[1], False),
        ("cases redessinées sans croûte à elles, net", avg(lambda s: s["sans_nom_net_km2"]), SERIES[2], False),
    ], "Ce que la tenue de comptes déplace, millions de km² par pas de 5 Ma")
    img.save(args.out)
    print(args.out)


def schema(args):
    """The plate as a conveyor, in nature and in the model: a section."""
    from PIL import Image, ImageDraw

    w, h = 1300, 760
    img = Image.new("RGB", (w, h), (252, 252, 251))
    d = ImageDraw.Draw(img)
    mantle, floor, cont, water, soft = (238, 214, 190), (90, 110, 135), (190, 160, 110), (205, 222, 235), (82, 81, 78)

    def arrow(x0, y0, x1, y1, colour=INK, width=3):
        d.line([x0, y0, x1, y1], fill=colour, width=width)
        a = math.atan2(y1 - y0, x1 - x0)
        d.polygon([(x1, y1), (x1 - 12 * math.cos(a - 0.4), y1 - 12 * math.sin(a - 0.4)), (x1 - 12 * math.cos(a + 0.4), y1 - 12 * math.sin(a + 0.4))], fill=colour)

    def text(x, y, lines, size=14, bold=False, colour=INK):
        for k, line in enumerate(lines.split("\n")):
            d.text((x, y + k * (size + 4)), line, font=font(size, bold), fill=colour)

    def section(top, model):
        y = top + 150
        d.rectangle([20, y, w - 20, top + 330], fill=mantle)
        d.rectangle([20, y - 26, w - 20, y], fill=water)
        # The sinking plate: thin at the ridge, thick at the trench.
        d.polygon([(330, y - 4), (880, y - 4), (880, y + 34), (330, y + 6)], fill=floor)
        # Its slab.
        d.polygon([(880, y - 4), (905, y + 10), (1040, y + 170), (1010, y + 180), (880, y + 34)], fill=floor)
        # The plate on the other side of the ridge.
        d.polygon([(20, y + 30), (20, y - 4), (310, y - 4), (310, y + 6)], fill=(120, 140, 160))
        # The riding continent, its range, the far plate.
        d.polygon([(890, y - 40), (1280, y - 40), (1280, y + 50), (960, y + 50), (890, y - 2)], fill=cont)
        d.polygon([(930, y - 40), (975, y - 78 if not model else y - 56), (1030, y - 40)], fill=(150, 110, 70))
        d.polygon([(310, y - 4), (320, y - 16), (330, y - 4)], fill=(208, 59, 59))
        arrow(380, y + 16, 520, y + 19)
        arrow(640, y + 20, 800, y + 24)
        arrow(250, y + 10, 120, y + 10)
        arrow(960, y + 90, 1010, y + 150, (42, 120, 214), 4)
        return y

    text(20, 12, "Une plaque, d'un bord à l'autre", 22, True)
    text(20, 46, "DANS LA NATURE", 15, True, soft)
    y = section(60, False)
    text(232, y - 110, "DORSALE\nle plancher neuf se fabrique,\nla plaque grandit ici\n(20 à 150 mm par an)", 13)
    text(470, y - 92, "le plancher vieillit, refroidit,\ns'alourdit, s'enfonce (2 600 → 5 500 m)", 13)
    text(770, y - 128, "FOSSE\nla plaque se plie et descend ;\nelle rétrécit ici", 13)
    text(1050, y - 112, "chaîne et volcans\nsur la plaque du dessus", 13)
    text(1020, y + 96, "ce qui pend TIRE toute la plaque :\nc'est le moteur (traction)", 13, False, (42, 120, 214))
    text(400, y + 60, "la plaque va de sa dorsale vers sa fosse, d'un bloc.\nCe qui est détruit d'un côté est fabriqué de l'autre :\nla dorsale s'ouvre PARCE QUE la fosse tire.", 14, True)
    arrow(870, y - 46, 840, y - 46, (208, 59, 59))
    text(700, y - 62, "la charnière recule", 12, False, (208, 59, 59))
    text(20, 60 + 350, "DANS NOTRE MODÈLE (v23)", 15, True, soft)
    y = section(60 + 360, True)
    text(232, y - 110, "DORSALE : relue à chaque pas.\nLe plancher neuf remplit les cases\nvides, là où la grille en laisse", 13)
    text(470, y - 76, "juste : l'âge, le poids, la profondeur", 13)
    text(735, y - 128, "FOSSE : des points qui se souviennent,\nmais recalés à chaque pas sur le bord\nque les cases dessinent", 13)
    text(1050, y - 112, "chaîne : seulement si un\ncontinent est poussé d'ailleurs", 13)
    text(1020, y + 96, "juste : la traction, par km de\nligne, selon la longueur qui pend", 13, False, (42, 120, 214))
    text(400, y + 60, "juste : la plaque va de sa dorsale vers sa fosse (38 mm par an en moyenne).\nFaux : la charnière ne recule pas d'elle-même ; elle est collée\nà la plaque du dessus, que la succion tire vers la fosse.", 14, True)
    img.save(args.out)
    print(args.out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("resume")
    p.add_argument("dyn")
    p = sub.add_parser("bande")
    p.add_argument("frames")
    p.add_argument("out")
    p.add_argument("--pas", default="0,5,10,15,20,25,30,35,40")
    p.add_argument("--centre", default="0,0")
    p.add_argument("--large", type=float, default=90.0, help="the view's radius, degrees")
    p.add_argument("--taille", type=int, default=420)
    p.add_argument("--cols", type=int, default=4)
    p.add_argument("--plaque", type=int)
    p.add_argument("--dyn")
    p.add_argument("--graine", default="44")
    p.add_argument("--lignee", type=int, default=0)
    p.add_argument("--fosses", action="store_true", help="hinges coloured by their trench's number")
    p.add_argument("--sans-fleches", action="store_true")
    p.add_argument("--epaisseur", action="store_true", help="the continents by their crust's thickness")
    p.add_argument("--titre", default="")
    p = sub.add_parser("courbes")
    p.add_argument("dyn")
    p.add_argument("out")
    p.add_argument("--graine", default="44")
    p.add_argument("--lignee", type=int, default=0)
    p.add_argument("--titre", default="")
    p = sub.add_parser("budget")
    p.add_argument("dyn")
    p.add_argument("out")
    p = sub.add_parser("schema")
    p.add_argument("out")
    args = parser.parse_args()
    if args.cmd == "resume":
        resume(args.dyn)
    elif args.cmd == "bande":
        bande(args)
    elif args.cmd == "budget":
        budget(args)
    elif args.cmd == "schema":
        schema(args)
    else:
        courbes(args)


if __name__ == "__main__":
    main()
