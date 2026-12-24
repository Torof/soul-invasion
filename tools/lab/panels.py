"""The run page's panels of lab 6, and the home's series cards (D52, the brief lab 6).

The lead, 23 November 2026: the factors as cards, not lines; several maps, interactive; the
curves as small multiples, never lines over lines; a home page where each series says what it
is for, when it ran and what it found. Everything here is read from the run's data file
(`docs/10-vivarium-data.md`); the heavy parts (the maps, the curves) are sent by the lab when the
page asks (`/morceau/…?quoi=…`), never carried in the page. Standard library only.
"""

import base64
import html
import json
import math
import os
import statistics
import threading

import reading

h = html.escape
fmt = reading.fmt


# --- the factors as cards ------------------------------------------------------------------

# The needs' rates (`meta.rates[].name`, as content/needs.ron names them for the vivarium's page):
# a French name, the theme, the unit and one sentence. A rate the lab does not know shows its own
# name under "Les corps", never dropped.
RATE_FR = {
    "hunger a day": ("La faim", "food", "points / journée", "monte de tant sur 100 chaque journée sans manger"),
    "thirst a day": ("La soif", "bodies", "points / journée", "monte de tant sur 100 chaque journée sans boire"),
    "cold a day of night": ("Le froid", "bodies", "points / journée de nuit", "monte la nuit dehors, loin du camp"),
    "fatigue a day awake": ("La fatigue", "bodies", "points / journée éveillé", "il faut dormir chaque journée"),
    "vitality lost a day starving, the fat reserve spent": ("La famine", "food", "vie / journée",
                                                            "la vie perdue chaque journée quand la réserve de graisse est vide"),
    "fat reserve, kJ": ("La réserve de graisse", "food", "kJ", "ce qu’un corps brûle avant d’affamer"),
    "a day's eating at most, % of the need": ("Manger au plus", "food", "% du besoin / journée",
                                             "la réserve se refait lentement, jamais d’un repas"),
    "vitality lost a day at full thirst": ("La soif tue", "bodies", "vie / journée", "la vie perdue chaque journée à pleine soif"),
    "vitality lost a day at full cold": ("Le froid tue", "bodies", "vie / journée", "la vie perdue chaque journée à plein froid"),
}
# The factors of content/needs.ron the cards show (`meta.factors[].key`, since lab 6): theme, French
# name, unit, one sentence. Every other key is in the folded list, by its own name.
FACTOR_FR = {
    "thin_percent": ("bodies", "Maigre sous", "% de la réserve", "en dessous, on compte la personne maigre"),
    "weak_percent": ("bodies", "Faible sous", "% de la réserve", "en dessous, faible : elle marche moins vite"),
    "weak_pace_percent": ("bodies", "Le pas d’un faible", "% du pas", "ce qu’il reste du pas quand on est faible"),
    "life.pregnancy_quarters": ("bodies", "La grossesse", "quarts d’année d’âge", "de la conception à la naissance"),
    "life.old_age_from_years": ("bodies", "La vieillesse", "ans", "l’âge où la mort de vieillesse commence"),
    "life.childbirth_death_percent": ("bodies", "Mourir en couches", "%", "la part des naissances où la mère meurt"),
    "meal_g": ("food", "Un repas", "g", "ce qu’on mange d’un coup"),
    "kj_per_hunger_point": ("food", "Un point de faim", "kJ", "ce que vaut un point de faim en énergie"),
    "thought.fed_under": ("food", "Rassasié sous", "points de faim", "on ne repense pas au repas à chaque bouchée"),
    "thought.plant_sight_tiles": ("food", "La vue des plantes", "m", "on voit d’aussi loin un arbre ou une plante qui porte"),
    "thought.place_tiles": ("thought", "Un lieu", "m de côté", "on retient la nourriture par coin, pas par buisson"),
    "thought.places_remembered": ("thought", "Lieux retenus", "lieux", "ceux qui valent le plus depuis le dernier regard"),
    "thought.plant_choice_hours": ("thought", "Choisir une plante", "heures", "on s’en tient à la plante choisie tant de temps"),
    "trials.trial_after_days": ("thought", "Avant d’essayer", "journées de détresse", "il faut souffrir tant de journées pour essayer autre chose"),
    "trials.trial_days": ("thought", "Un essai dure", "journées", "puis le monde le juge : gardé ou abandonné"),
    "trials.imitate_percent": ("thought", "Copier", "%", "la chance de copier le camarade qui va le mieux"),
    "trials.lived_keep_permille": ("thought", "Mémoire des nuits", "‰ par journée", "ce qu’un lieu où l’on a dormi garde d’une journée à l’autre"),
    "fire.told_per_night": ("fire", "Récits par soir", "souvenirs", "ce qu’un conteur dit au feu en une soirée"),
    "fire.heard_max": ("fire", "Retenus au plus", "souvenirs", "ce qu’une personne garde de ce qu’elle a entendu"),
    "fire.hearth_nights": ("fire", "Mémoire du foyer", "soirs", "les soirs que le foyer garde en mémoire"),
    "fire.hearth_seasons": ("fire", "Mémoire du foyer", "saisons", "les saisons de soirs que le foyer garde en mémoire"),
}

THEMES = [("world", "Le monde"), ("bodies", "Les corps"), ("food", "La nourriture"), ("thought", "La pensée"), ("fire", "Le feu")]


def factor(name, value, unit, sentence, off=False):
    return {"name": name, "value": value, "unit": unit, "sentence": sentence, "off": off}


def factors(d):
    """The run's factors by theme, `{theme: [factor, …]}`, read from `meta` only."""
    m = d.get("meta") or {}
    s = m.get("settings") or {}
    out = {k: [] for k, _ in THEMES}
    tiles = m.get("map_tiles") or [0, 0]
    yd = m.get("days_per_year") or 50
    days = s.get("days") or 0
    world = "le vivarium, une zone de l’atlas" if s.get("world") == "vivarium" else f"un carré de {fmt(s.get('side'))} m"
    out["world"].append(factor("La carte", f"{tiles[0] / 1000:.1f} km".replace(".", ","), f"{fmt(tiles[0])} × {fmt(tiles[1])} m",
                               f"{world} ; petite exprès, pour que les runs soient courts"))
    out["world"].append(factor("Le cycle des saisons", fmt(yd), "journées", f"quatre saisons serrées dans {fmt(yd)} journées au lieu de 365"))
    ad = m.get("days_per_age_year") or yd
    if ad != yd:
        out["world"].append(factor("L’année d’âge", fmt(ad), "journées", "on vieillit d’un an tous les " + fmt(ad) + " journées"))
    out["world"].append(factor("La durée", fmt(days), "journées", f"{fmt(days // yd if yd else 0)} cycles de {fmt(yd)} journées" if yd else ""))
    tribes = s.get("tribes") or len(m.get("camps") or [])
    out["world"].append(factor("Les tribus", fmt(tribes), "camps",
                               "chacune née à son camp, de part et d’autre de la rivière" if tribes > 1 else "une seule bande"))
    out["world"].append(factor("La graine", fmt(s.get("seed")), "", "le hasard du run ; même graine, même run"))
    out["world"].append(factor("La cadence", fmt(s.get("ticks_per_second")), "tick / seconde",
                               "le jeu tourne à 10 ; une pensée prend un tick, le résultat en dépend un peu"))
    ages = s.get("adult_years") or [None, None]
    out["bodies"].append(factor("Les grands", fmt(s.get("people")), "par camp", f"de {fmt(ages[0])} à {fmt(ages[1])} ans au départ, en couples"))
    out["bodies"].append(factor("Les enfants", fmt(s.get("children")), "par camp", "de 3 à 11 ans, une mère et un père chacun"))
    out["bodies"].append(factor("Les nourrissons", fmt(s.get("infants")), "par camp", "portés et allaités par une femme de la tribu"))
    out["bodies"].append(factor("La vie", "oui", "", "on naît, on s’unit, on meurt de maladie et de vieillesse (D49)"))
    for r in m.get("rates") or []:
        name, theme, unit, sentence = RATE_FR.get(r.get("name"), (r.get("name", "?"), "bodies", "", "taux de content/needs.ron"))
        out[theme].append(factor(name, fmt(r.get("rate")), unit, sentence))
    fed = bool(s.get("fed"))
    out["food"].insert(0, factor("Nourriture sans limite", "oui" if fed else "non", "",
                                 "personne n’a faim : les naissances se lisent sans la nourriture" if fed
                                 else "il faut cueillir ce que les plantes portent, en saison"))
    out["food"].append(factor("Un besoin", fmt(reading.KJ_PER_PERSON_DAY), "kJ / journée", "ce qu’une personne mange en une journée"))
    brain = s.get("brain", True)
    out["thought"].append(factor("Le cerveau", "oui" if brain else "non", "",
                                 "il pense quand quelque chose change pour son corps" if brain else "le témoin : ils restent où ils sont nés",
                                 off=not brain))
    trials = s.get("trials", True)
    out["thought"].append(factor("Les essais", "oui" if trials else "non", "",
                                 "en détresse, un corps essaie une autre manière, le monde la juge (D50)" if trials
                                 else "le témoin : personne n’essaie ni ne copie", off=not trials))
    fire = s.get("fire", True)
    out["fire"].append(factor("Le feu du soir", "oui" if fire else "non", "",
                              "le soir au camp on raconte ce qu’on a vu (D55)" if fire else "le témoin : pas de récits au camp", off=not fire))
    have = {f.get("key"): f.get("value") for f in m.get("factors") or [] if isinstance(f, dict)}
    for key, (theme, name, unit, sentence) in FACTOR_FR.items():
        if key in have:
            out[theme].append(factor(name, value_fr(have[key]), unit, sentence))
    mem = m.get("memory") or {}
    if mem.get("written") is not None:
        out["fire"].append(factor("La mémoire commune", fmt(mem.get("held")), "souvenirs à la fin",
                                  f"{fmt(mem.get('written'))} écrits, {fmt(mem.get('freed'))} oubliés en route"))
    return out


def value_fr(v):
    """A factor's value in French: a number, `a–b` for a pair, `a→b · c→d` for a list of pairs."""
    if isinstance(v, bool):
        return "oui" if v else "non"
    if isinstance(v, (int, float)):
        return fmt(v)
    if isinstance(v, list) and len(v) == 2 and all(isinstance(x, (int, float)) for x in v):
        return f"{fmt(v[0])}–{fmt(v[1])}"
    if isinstance(v, list) and all(isinstance(x, list) and len(x) == 2 for x in v):
        return " · ".join(f"{fmt(a)}→{fmt(b)}" for a, b in v)
    return str(v)


def factors_html(d):
    """The factors as cards, a row of cards per theme; a switched-off factor greyed."""
    fs = factors(d)
    rows = []
    for key, title in THEMES:
        cards = "".join(
            f'<div class="fcard{" off" if f["off"] else ""}"><div class=fn>{h(f["name"])}</div>'
            f'<div class=fv>{h(f["value"])}<small>{h(f["unit"])}</small></div><div class=fs>{h(f["sentence"])}</div></div>'
            for f in fs[key])
        if cards:
            rows.append(f'<h3 class=fth>{h(title)}</h3><div class=fcards>{cards}</div>')
    every = [f for f in ((d.get("meta") or {}).get("factors") or []) if isinstance(f, dict)]
    if every:
        items = "".join(f'<li><code>{h(str(f.get("key")))}</code><span>{h(value_fr(f.get("value")))}</span></li>' for f in every)
        rows.append(f'<details class=allf><summary>Tous les réglages du contenu ({len(every)}), tels que le run les a lus '
                    f'(<code>content/needs.ron</code>)</summary><ul class=allf>{items}</ul></details>')
    else:
        rows.append('<p class=muted>Les autres réglages du contenu ne sont pas dans ce run (relancer avec le vivarium récent).</p>')
    return "".join(rows)


# --- the maps' data, sent on demand ------------------------------------------------------------

def map_png(d):
    """The map's picture as PNG bytes, or None."""
    uri = (d.get("map") or {}).get("data_uri") or ""
    prefix = "data:image/png;base64,"
    if not uri.startswith(prefix):
        return None
    try:
        return base64.b64decode(uri[len(prefix):], validate=True)
    except ValueError:
        return None


def map_base(d):
    """What both maps need for the whole run: the size, the tribes, the frames, the camps' stays,
    the presence of every year (small: a few hundred cells a tribe a year), the people's tribe."""
    m = d.get("map") or {}
    tiles = m.get("tiles") or (d.get("meta") or {}).get("map_tiles") or [0, 0]
    W, Hh = tiles
    ts = reading.tribes(d)
    stays = {t: reading.camp_stays(d, t) for t in ts}
    places = {t: reading.known_places(d, t) for t in ts}
    boxes = {"all": [0, 0, W, Hh]}
    boxes.update({t: reading.tribe_box(d, t, W, Hh, stays[t], places[t]) for t in ts})
    presence = {}
    peak = {}
    for p in d.get("presence") or []:
        t, cells = p.get("tribe"), p.get("cells") or []
        presence.setdefault(str(p.get("year")), {})[t] = cells
        peak[t] = max([peak.get(t, 1)] + [c[2] for c in cells])
    cell = next((p.get("cell_tiles") for p in d.get("presence") or [] if p.get("cell_tiles")), 32)
    return {"tiles": [W, Hh], "scale": m.get("tiles_per_pixel") or 1, "pixels": m.get("pixels"),
            "marks": [v for v in ((m.get("legend") or {}).get(k) for k in ("camp", "alive", "dead")) if isinstance(v, list)],
            "years": reading.last_year(d) or 1, "dpy": reading.year_days(d), "tribes": ts,
            "sides": {t: reading.tribe_side(d, t) for t in ts}, "boxes": boxes,
            "stays": {t: camp_sites(stays[t]) for t in ts},
            "cell": cell, "presence": presence, "peak": peak,
            "people": {str(p.get("id")): p.get("tribe") for p in d.get("people", [])}, "life": life_of(d), "lives": lives_of(d),
            "cmp": campements_map(d)}


def campements_map(d):
    """The campements for the map (D64), when the run has them, else None:
    `{"camps": {id: {"first", "last", "tribe", "at": {cycle: [fire_x, fire_y, living, by_tribe, homes, lived, solitaire_id]}}},
    "events": [[cycle, kind, camp, other]]}`; `lived` counts everyone seen living there at a
    cycle's end up to that cycle."""
    c = d.get("campements") or {}
    if not c.get("cycles"):
        return None
    ts = reading.tribes(d)
    yd = reading.year_days(d)
    camps, people = {}, {}
    for cy in sorted(c["cycles"], key=lambda x: x.get("cycle") or 0):
        y = cy.get("cycle") or 1
        for k in cy.get("camps") or []:
            i = k.get("id")
            info = camps.setdefault(i, {"first": y, "last": y, "at": {}, "sum": [0] * len(ts)})
            ps = k.get("people") or []
            people.setdefault(i, set()).update(ps)
            bt = (k.get("by_tribe") or []) + [0] * (len(ts) - len(k.get("by_tribe") or []))
            info["sum"] = [a + b for a, b in zip(info["sum"], bt)]
            info["last"] = y
            info["at"][y] = [(k.get("fire") or [0, 0])[0], (k.get("fire") or [0, 0])[1], len(ps), bt[:len(ts)],
                             k.get("homes") or [], len(people[i]), ps[0] if len(ps) == 1 else None]
    for info in camps.values():
        best = max(range(len(ts)), key=lambda j: info["sum"][j]) if ts else 0
        info["tribe"] = ts[best] if ts else "?"
        del info["sum"]
    events = []
    for e in c.get("events") or []:
        other = e.get("other", e.get("new", e.get("from")))
        day = e.get("day") or 0
        events.append([max(1, (day - 1) // yd + 1) if day else 1, e.get("kind"), e.get("camp"), other])
    return {"camps": {str(i): v for i, v in camps.items()}, "events": events}


SITE_TILES = 100   # a camp that drifts less than this from where it settled is the same camp


def camp_sites(stays):
    """A tribe's camps for the map: the yearly stays merged while the camp drifts less than
    `SITE_TILES` from the first place of the site, each at the mean of its places:
    `[[first_year, last_year, [x, y]]]`."""
    sites = []
    for a, b, c in stays:
        if sites and math.hypot(c[0] - sites[-1][3][0][0], c[1] - sites[-1][3][0][1]) < SITE_TILES:
            sites[-1][1] = b
            sites[-1][3].append(c)
        else:
            sites.append([a, b, None, [c]])
    return [[a, b, [round(sum(p[0] for p in ps) / len(ps)), round(sum(p[1] for p in ps) / len(ps))]] for a, b, _, ps in sites]


def lives_of(d):
    """Every person's span for the camps' counts: `[id, tribe, born_day, died_day]`, founders born
    on day 0, the living with no death day."""
    out = []
    for p in d.get("people", []):
        born = p.get("born_day") if p.get("born") != "start" and isinstance(p.get("born_day"), int) else 0
        died = (p.get("died") or {}).get("day")
        out.append([p.get("id"), p.get("tribe"), born, died if isinstance(died, int) else None])
    return out


def life_of(d):
    """Every death and birth with a place, for the map of deaths and births: deaths as
    `[id, x, y, day, cause, want, tribe]`, births as `[id, x, y, day, tribe]`."""
    deaths, births = [], []
    for p in d.get("people", []):
        died = p.get("died")
        if died and died.get("at"):
            deaths.append([p.get("id"), died["at"][0], died["at"][1], died.get("day") or 1, died.get("cause"),
                           reading.is_want(died.get("cause")), p.get("tribe")])
        born = p.get("born_day")
        if p.get("born") != "start" and isinstance(born, int) and p.get("born_at"):
            births.append([p.get("id"), p["born_at"][0], p["born_at"][1], born, p.get("tribe")])
    return {"deaths": deaths, "births": births}


def map_year(d, year):
    """What the maps show of one year: the noons day by day, the year's deaths and births, the
    places the tribes know at its end, the homes moved."""
    yd = reading.year_days(d)
    first, last = (year - 1) * yd + 1, year * yd
    days = [p for p in reading.positions_of(d) if first <= p[0] <= last]
    deaths, births = [], []
    for p in d.get("people", []):
        died = p.get("died")
        if died and died.get("at") and first <= (died.get("day") or 0) <= last:
            deaths.append([p.get("id"), died["at"][0], died["at"][1], died.get("day"), died.get("cause"),
                           reading.is_want(died.get("cause"))])
        born = p.get("born_day")
        if p.get("born") != "start" and isinstance(born, int) and first <= born <= last and p.get("born_at"):
            births.append([p.get("id"), p["born_at"][0], p["born_at"][1], born])
    known = {}
    moves = []
    for y in d.get("years", []):
        if y.get("year") != year:
            continue
        k = y.get("knowledge") or {}
        if isinstance(k.get("where"), list):
            known[y.get("tribe")] = [[w[0], w[1], 1 if w[2] else 0] for w in k["where"] if len(w) == 3]
        for mv in y.get("home_moves") or []:
            moves.append([y.get("tribe"), mv.get("body"), mv.get("day"), mv.get("from"), mv.get("to"), mv.get("how")])
    return {"year": year, "first": first, "last": last, "days": days, "deaths": deaths, "births": births,
            "known": known, "moves": moves}


# --- the curves as small multiples ------------------------------------------------------------

def seasons(d):
    """The seasons as `[first_day, last_day, season index]` (spring 0 … winter 3), for the charts'
    backgrounds."""
    days = max(reading.run_days(d) or 0, (reading.last_year(d) or 0) * reading.year_days(d))
    return [[a, b, si] for _c, si, a, b in reading.season_spans(days, reading.year_days(d))]


NONE_FR = {"births": "aucune naissance sur tout le run", "want": "aucune mort de manque sur tout le run",
           "background": "aucune mort de fond sur tout le run", "trials": "aucun essai sur tout le run",
           "kept": "aucun essai gardé sur tout le run", "told": "aucun récit au feu sur tout le run (le feu est éteint)",
           "dispelled": "aucune rumeur dissipée sur tout le run", "places": "aucun lieu compté"}


def curves(d):
    """The measures of the small multiples: one row a measure, a column a tribe, the same time
    axis (days) for every chart. `kind` is `line` (sampled through the day) or `bars` (a value a
    year); `split` false for a measure of all the living together."""
    c = d.get("curves") or {}
    ts = reading.tribes(d)
    days = c.get("days") or []
    yd = reading.year_days(d)
    rows = []

    def line(key, title, unit, what, by_tribe=True, digits=0, smooth=0):
        vals = c.get(key)
        if not isinstance(vals, list) or not vals:
            return
        series = vals if by_tribe else [vals]
        if smooth:
            series = [[None if v is None else statistics.fmean(x for x in s[max(0, i - smooth + 1):i + 1] if x is not None)
                       for i, v in enumerate(s)] for s in series]
        rows.append({"key": key, "title": title, "unit": unit, "what": what, "kind": "line", "split": by_tribe, "digits": digits,
                     "values": [[round(v, digits) if isinstance(v, (int, float)) else None for v in s] for s in series]})

    def bars(key, title, unit, what, fn, color=None, digits=0):
        vals = []
        for t in ts:
            ys = {y.get("year"): y for y in reading.years_of(d, t)}
            row = []
            for yr in range(1, (reading.last_year(d) or 0) + 1):
                y = ys.get(yr)
                v = fn(y) if y else None
                row.append(None if v is None else round(v, digits))
            vals.append(row)
        rows.append({"key": key, "title": title, "unit": unit, "what": what, "kind": "bars", "split": True, "digits": digits,
                     "color": color, "values": vals, "empty": not any(v for s in vals for v in s if v),
                     "none": NONE_FR.get(key, "rien sur tout le run")})

    def stored_days(y):
        st = ((y.get("food") or {}).get("stored_kj") or {}).get("noon_mean")
        pop = y.get("population") or y.get("population_before")
        return st / pop / reading.KJ_PER_PERSON_DAY if st is not None and pop else None

    def want(y):
        return sum((y.get("deaths") or {}).get(k) or 0 for k in reading.WANT_CAUSES)

    def background(y):
        return sum(v or 0 for k, v in (y.get("deaths") or {}).items() if k not in reading.WANT_CAUSES)

    line("alive_by_tribe", "Les vivants", "personnes", "vivants, journée après journée")
    bars("births", "Les naissances", "par cycle", "naissances du cycle", lambda y: y.get("births"), "birth")
    bars("want", "Morts de manque", "par cycle", "morts de faim, de soif ou de froid dans le cycle", want, "want")
    bars("background", "Morts de fond", "par cycle", "morts de maladie, de vieillesse ou en couches dans le cycle", background, "bg-death")
    bars("stored", "Nourriture portée", "journées / personne", "ce que portent les vivants à midi, en journées de nourriture par personne, "
         "moyenne du cycle", stored_days, digits=1)
    bars("gathered", "Cueilli", "kJ / personne / journée", "cueilli dans le cycle, par vivant et par journée",
         lambda y: ((y.get("food") or {}).get("gathered_kj") or 0) / max(1, y.get("population_before") or y.get("population") or 1) / yd)
    line("thin_by_tribe", "Les maigres", "personnes", "vivants dont la réserve de graisse est sous la moitié")
    line("weak_by_tribe", "Les faibles", "personnes", "vivants dont la réserve est sous le cinquième")
    line("reserve_by_tribe", "La réserve de graisse", "% du plein", "réserve moyenne des vivants")
    bars("trials", "Essais commencés", "par cycle", "essais d’une autre manière commencés dans le cycle", lambda y: y.get("trials"))
    bars("kept", "Essais gardés", "par cycle", "essais jugés et gardés dans le cycle", lambda y: y.get("kept"), "kept")
    bars("places", "Lieux connus", "lieux", "lieux que les vivants de la tribu ont en tête à la fin du cycle",
         lambda y: (y.get("knowledge") or {}).get("places"))
    bars("told", "Récits au feu", "par cycle", "souvenirs racontés au feu du soir dans le cycle", lambda y: (y.get("fire") or {}).get("told"), "fire")
    bars("dispelled", "Rumeurs dissipées", "par cycle", "on va où un conteur a dit, on ne trouve rien",
         lambda y: (y.get("fire") or {}).get("dispelled"), "rumour")
    line("hunger", "La faim", "points sur 100", "faim moyenne des vivants, les deux tribus ensemble, moyenne glissante sur une semaine", by_tribe=False, smooth=8)
    line("thirst", "La soif", "points sur 100", "soif moyenne des vivants, les deux tribus ensemble, moyenne glissante sur une semaine", by_tribe=False, smooth=8)
    line("fatigue", "La fatigue", "points sur 100", "fatigue moyenne des vivants, les deux tribus ensemble, moyenne glissante sur une semaine", by_tribe=False, smooth=8)
    return {"days": days, "dpy": yd, "last": reading.run_days(d), "tribes": ts, "sides": {t: reading.tribe_side(d, t) for t in ts},
            "seasons": seasons(d), "rows": rows}


# --- the pieces the page asks for ---------------------------------------------------------------

def piece(d, what, year=None):
    """A piece of the lab 6 panels: `(bytes or text, content type)`, or None when unknown."""
    js = "application/json; charset=utf-8"
    if what == "fond":
        png = map_png(d)
        return (png, "image/png") if png else None
    if what == "carte-base":
        return json.dumps(map_base(d), ensure_ascii=False, separators=(",", ":")), js
    if what == "carte-an":
        if year is None or not 1 <= year <= (reading.last_year(d) or 0):
            return None
        return json.dumps(map_year(d, year), ensure_ascii=False, separators=(",", ":")), js
    if what == "annees":
        return reading.years_table(d), "text/html; charset=utf-8"
    if what == "relief":
        r = d.get("relief") or {"cell_tiles": 1, "size": [0, 0], "known": False, "dm": []}
        return json.dumps({"cell": r.get("cell_tiles") or 1, "size": r.get("size") or [0, 0], "known": bool(r.get("known")),
                           "dm": r.get("dm") or []}, separators=(",", ":")), js
    if what == "nourriture":
        b = d.get("bearers") or {}
        return json.dumps({"chunk_tiles": b.get("chunk_tiles") or 32, "margin_chunks": b.get("margin_chunks") or 0,
                           "kinds": b.get("kinds") or [], "cells": b.get("cells") or []}, ensure_ascii=False, separators=(",", ":")), js
    if what == "courbes":
        return json.dumps(curves(d), ensure_ascii=False, separators=(",", ":")), js
    return None


def walk_measures(d):
    """What the walks add up to (4 December 2026), from the run's `walks` block and the scarcity
    chain's nights away: the share of the map seen, the metres a grown body walks a journée, the
    walks planned with no way found, the nights lain away with no way home. Each value None when
    the run has not got it."""
    w = d.get("walks") if isinstance(d.get("walks"), dict) else {}
    m = {"seen": w.get("seen_chunks"), "chunks": w.get("chunks"), "chunk_tiles": w.get("chunk_tiles"),
         "searches": w.get("path_searches"), "failed": w.get("path_searches_failed"),
         "in_sight": w.get("path_searches_in_sight"), "in_sight_failed": w.get("path_searches_in_sight_failed"),
         "grown_days": w.get("grown_days")}
    m["seen_pct"] = round(100 * m["seen"] / m["chunks"], 1) if m["seen"] is not None and m["chunks"] else None
    m["grown_km"] = (round(w["grown_walked_m"] / w["grown_days"] / 1000, 1)
                     if w.get("grown_walked_m") is not None and w.get("grown_days") else None)
    m["failed_pct"] = round(100 * m["failed"] / m["searches"], 1) if m["failed"] is not None and m["searches"] else None
    m["in_sight_failed_pct"] = (round(100 * m["in_sight_failed"] / m["in_sight"], 1)
                                if m["in_sight_failed"] is not None and m["in_sight"] else None)
    aw = (d.get("chain") or {}).get("away") if isinstance(d.get("chain"), dict) else None
    if isinstance(aw, list):
        num = lambda v: v if isinstance(v, (int, float)) else 0  # noqa: E731
        m["no_way_nights"] = sum(num(x.get("no_way")) + num(x.get("stopped")) for x in aw)
        m["no_way_by"] = {k: sum(num((x.get("no_way_by") or x.get("stopped_by") or {}).get(k)) for x in aw)
                          for k in ("water", "rock", "no_way", "none")}
    else:
        m["no_way_nights"], m["no_way_by"] = None, None
    no = d.get("nights_out")
    m["away_nights"] = sum(x.get("away") or 0 for x in no) if isinstance(no, list) else None
    return m


def walks_cards(d):
    """« Les marches » on the run page, above the map: four cards, each one figure and one plain
    sentence; a run made before the walks were measured says so."""
    m = walk_measures(d)
    none = "—"

    def num(x, unit=""):
        return f"{h(fmt(x))}<small>{h(unit)}</small>" if x is not None else none

    def card(key, title, big, unit, line, detail=""):
        more = f"<details><summary>détails</summary><p>{detail}</p></details>" if detail else ""
        return (f'<article class="wcard {key}"><h3>{h(title)}</h3><div class=big>{num(big, unit)}</div>'
                f'<p class=line>{line}</p>{more}</article>')

    b = lambda x, unit="": f"<b>{h(fmt(x))}{h(unit)}</b>" if x is not None else f"<b>{none}</b>"  # noqa: E731
    old = " (pas dans ce run : il a été fait avant le 4 décembre 2026)" if m["seen"] is None else ""
    side = m["chunk_tiles"] or 32
    cards = [
        card("seen", "La carte vue", m["seen_pct"], " %", f"des carrés de {side} m de la carte vus par au moins une personne{h(old)}",
             f"{b(m['seen'])} carrés vus sur {b(m['chunks'])}, mer et terres hors d’atteinte comprises : "
             "un carré compte dès qu’il entre dans la vue de quelqu’un (à l’aube, à midi, et chaque fois qu’il entre dans un autre carré)."),
        card("walk", "Marcher", m["grown_km"], " km", "par grand (16 ans et plus) et par journée, le long de leurs vrais chemins",
             f"Sur {b(m['grown_days'])} journées de grands. La chaîne du manque compte aussi les enfants qui marchent."),
        card("paths", "Chemins introuvables", m["in_sight_failed_pct"], " %",
             f"des {b(m['in_sight'])} marches vers un but en vue n’ont pas trouvé de chemin jusqu’à lui",
             f"{b(m['in_sight_failed'])} marches vers un but qu’elle voyait sans chemin trouvé : la personne part tout droit, "
             f"contourne ou longe l’obstacle, ou renonce. En tout, {b(m['searches'])} marches prévues, dont {b(m['failed'])} sans chemin "
             f"({b(m['failed_pct'], ' %')}) : un but hors de vue n’a jamais de chemin cherché, on part tout droit et on regarde de nouveau en route."),
    ]
    by = m["no_way_by"] or {}
    words = {"water": "l’eau", "rock": "la falaise", "no_way": "pas de chemin vu", "none": "rien de dit"}
    cards.append(card("noway", "Nuits sans chemin", m["no_way_nights"], "",
                      "couchés loin de chez eux, leur marche du retour arrêtée sans chemin"
                      + (f", sur {b(m['away_nights'])} nuits dehors" if m["away_nights"] is not None else ""),
                      ("Ce qui a barré leur dernière marche : " + ", ".join(f"{words[k]} {b(n)}" for k, n in by.items() if n) + ".")
                      if any(by.values()) else ""))
    return f'<h3 class=walkh>Les marches</h3><div class=wcards>{"".join(cards)}</div>'


def maps_html():
    """The map's frame: the cycle's controls above, one map with its layers to tick beside it, the
    frieze of the camps and the legend under it; the script loads the data when the section comes
    into view."""
    return ('<div class=maps6 data-maps6><div class=mbar6><span class=lbl6>Cycle</span><button type=button class=step6 data-prev6 aria-label="cycle précédent">‹</button>'
            '<span class=seg role=group aria-label="cycle montré" data-cycles6></span><button type=button class=step6 data-next6 aria-label="cycle suivant">›</button>'
            '<span class=yr6 aria-live=polite></span><span class=lbl6>Tribus</span><span class=seg role=group aria-label="tribus montrées" data-frames6></span></div>'
            '<div class=mgrid6><figure class=m6 data-m6><div class=cv6><canvas></canvas><div class=tip6 hidden></div><div class=zoom6>'
            '<button type=button data-z=1 aria-label="zoomer">+</button><button type=button data-z=-1 aria-label="dézoomer">−</button></div></div>'
            '<div class=frise6 data-frise6></div></figure>'
            '<aside class=side6><div class=lay6 data-lay6 aria-label="calques"></div>'
            '<div class=walk6 data-walk6 hidden><div class=wrow6><span class=lbl6>Journée</span>'
            '<button type=button class=step6 data-wprev aria-label="journée précédente">‹</button><input type=number data-wday min=1 aria-label="journée">'
            '<button type=button class=step6 data-wnext aria-label="journée suivante">›</button></div>'
            '<div class=wrow6><select data-wwho aria-label="la personne"></select><button type=button data-wall aria-pressed=false>tout le monde</button></div>'
            '<p class=wsum6 aria-live=polite></p></div>'
            '<div class=leg6 data-leg6></div></aside></div>'
            '<p class="caption">Une seule carte : les calques cochés à droite se superposent ; la légende à droite dit ce que montre chacun. '
            'Sous la carte, la frise : chaque campement (sur les runs d’avant le 2 décembre, chaque camp) de son premier à son dernier cycle ; cliquer la frise choisit le cycle, les flèches ← → du clavier aussi. '
            'Glisser pour déplacer, molette ou + − pour zoomer. Survoler : ce qu’il y a ; cliquer une naissance ou une mort : sa fiche. '
            'Le calque « marches d’une journée » montre le vrai chemin d’une personne, tournant après tournant, avec l’heure et la raison de chaque départ.</p></div>')


def curves_html():
    return ('<div class=sm6 data-sm6><p class=muted>les courbes se chargent…</p></div>'
            '<p class=caption>Une petite courbe par mesure, une colonne par tribu, même axe du temps partout ; les hivers en bandes pâles. '
            'Survoler une courbe : la valeur exacte de cette journée sur toutes. Cliquer une mesure : elle s’agrandit.</p>')


# --- the home's series cards: what each run found, read once and kept -----------------------------

_BRIEFS = {}
_BRIEFS_LOCK = threading.Lock()


def run_brief(path):
    """A run's one line of result, read from its data file once and kept by mtime: alive, deaths of
    want and of background, births, food carried at the end (days a person); None without data."""
    try:
        mtime = os.path.getmtime(path)
    except OSError:
        return None
    with _BRIEFS_LOCK:
        hit = _BRIEFS.get(path)
    if hit and hit[0] == mtime:
        return hit[1]
    try:
        with open(path, encoding="utf-8") as f:
            d = json.load(f)
    except (OSError, ValueError):
        return None
    if not isinstance(d, dict) or not isinstance(d.get("meta"), dict):
        return None
    sm = reading.summary(d)
    st = sm.get("stock") or {}
    brief = {"alive": sm["alive"], "want": sm["want"], "background": sm["background"], "births": sm["births"],
             "start": sm["start"], "food_days": st.get("days_per_person"), "years": sm["years"],
             "trials": (d["meta"].get("settings") or {}).get("trials", True), "fire": (d["meta"].get("settings") or {}).get("fire", True)}
    del d
    with _BRIEFS_LOCK:
        _BRIEFS[path] = (mtime, brief)
    return brief


def variant_fr(trials, fire):
    return ("avec essais" if trials else "sans essais") + (", avec le feu" if fire else ", sans le feu")


def mean_fr(xs, digits=1):
    if not xs:
        return "-"
    m = statistics.fmean(xs)
    return fmt(round(m)) if abs(m - round(m)) < 0.05 else fmt(round(m, digits))


def series_results(runs_dir, s):
    """A series' results: one sentence, two or three points and a line per run, from the runs' data."""
    briefs = {}
    for r in s.get("runs", []):
        b = run_brief(os.path.join(runs_dir, s["name"], r["name"] + ".json"))
        if b:
            briefs[r["name"]] = b
    if not briefs:
        return {"verdict": "", "points": [], "runs": {}}
    groups = {}
    for name, b in briefs.items():
        groups.setdefault((b["trials"], b["fire"]), []).append(b)
    keys = sorted(groups, key=lambda k: (not k[0], not k[1]))
    total = len(s.get("runs", []))
    points = []
    if len(keys) == 2:
        (ka, ga), (kb, gb) = (keys[0], groups[keys[0]]), (keys[1], groups[keys[1]])
        diff = [x for x in ("essais" if ka[0] != kb[0] else "", "le feu" if ka[1] != kb[1] else "") if x]
        word = " et ".join(diff) or "la variante"
        a_al, b_al = statistics.fmean(b["alive"] for b in ga), statistics.fmean(b["alive"] for b in gb)
        gap = a_al - b_al
        verdict = (f"Avec {word}, {mean_fr([b['alive'] for b in ga])} vivants à la fin ; sans, {mean_fr([b['alive'] for b in gb])}"
                   + (f" : {'+' if gap > 0 else '−'}{mean_fr([abs(gap)])}." if abs(gap) >= 0.5 else " : pas de différence."))
        for label, fn in (("morts de manque", lambda b: b["want"]), ("naissances", lambda b: b["births"]),
                          ("journées de nourriture portée par personne à la fin", lambda b: b["food_days"])):
            xa = [fn(b) for b in ga if fn(b) is not None]
            xb = [fn(b) for b in gb if fn(b) is not None]
            if xa and xb:
                points.append(f"<b>{mean_fr(xa)}</b> {label} avec {word}, <b>{mean_fr(xb)}</b> sans")
    elif len(keys) > 2:
        short = {(True, True): "essais et feu", (True, False): "essais seuls", (False, True): "feu seul", (False, False): "ni l’un ni l’autre"}
        means = {k: statistics.fmean(b["alive"] for b in groups[k]) for k in keys}
        hi, lo = max(keys, key=means.get), min(keys, key=means.get)
        verdict = (f"Le plus de vivants à la fin : {short[hi]} ({mean_fr([means[hi]])} en moyenne) ; "
                   f"le moins : {short[lo]} ({mean_fr([means[lo]])}).")
        for label, fn in (("vivants", lambda b: b["alive"]), ("morts de manque", lambda b: b["want"]),
                          ("journées de nourriture portée par personne", lambda b: b["food_days"])):
            parts = []
            for k in keys:
                xs = [fn(b) for b in groups[k] if fn(b) is not None]
                if xs:
                    parts.append(f"<b>{mean_fr(xs)}</b> {short[k]}")
            if parts:
                points.append(f"{label} : " + " · ".join(parts))
    else:
        al = [b["alive"] for g in groups.values() for b in g]
        verdict = f"{mean_fr(al)} vivants à la fin en moyenne" + (f" (de {fmt(min(al))} à {fmt(max(al))})" if len(al) > 1 else "") + "."
        bs = [b for g in groups.values() for b in g]
        points.append(f"<b>{mean_fr([b['want'] for b in bs])}</b> morts de manque, <b>{mean_fr([b['background'] for b in bs])}</b> de fond")
        points.append(f"<b>{mean_fr([b['births'] for b in bs])}</b> naissances")
    points = points[:3]
    if len(briefs) < total:   # said even when three points are already there
        points = points[:2] + [f"<b>{len(briefs)}</b> runs lus sur {total}"]
    runs = {}
    for name, b in briefs.items():
        food = "" if b["food_days"] is None else f" · {fmt(round(b['food_days'], 1))} j de nourriture portée"
        runs[name] = f"{fmt(b['alive'])} vivants · {fmt(b['want'])} morts de manque · {fmt(b['births'])} naissances{food}"
    return {"verdict": verdict, "points": points, "runs": runs}


# --- the page's style and scripts -------------------------------------------------------------

PANELS_CSS = """
.fth{margin:1.1em 0 .4em;font-size:.82em;text-transform:uppercase;letter-spacing:.06em;color:var(--muted);font-weight:650}
.fcards{display:grid;grid-template-columns:repeat(auto-fill,minmax(12.5em,1fr));gap:.6em}
.fcard{background:var(--surface);border:1px solid var(--edge);border-radius:10px;padding:.6em .8em .7em;box-shadow:var(--shadow)}
.fcard .fn{font-size:.85em;color:var(--ink2);font-weight:600}
.fcard .fv{font-size:1.6em;font-weight:700;line-height:1.15;font-variant-numeric:tabular-nums;margin:.1em 0}
.fcard .fv small{font-size:.5em;font-weight:500;color:var(--muted);margin-left:.35em}
.fcard .fs{font-size:.82em;color:var(--muted);line-height:1.35}
.fcard.off{background:var(--zebra)}
details.allf{margin:1em 0 0}ul.allf{columns:2 22em;list-style:none;padding:0;margin:.5em 0;font-size:.85em}
ul.allf li{display:flex;justify-content:space-between;gap:1em;padding:.15em 0;border-bottom:1px solid var(--line);break-inside:avoid}
ul.allf code{color:var(--ink2)}ul.allf span{font-variant-numeric:tabular-nums;text-align:right}.fcard.off .fv{color:var(--muted)}
.maps6 .mbar6{display:flex;flex-wrap:wrap;gap:.5em 1em;align-items:center;margin:.4em 0 .8em;position:sticky;top:0;z-index:3;
 background:var(--page);padding:.4em 0}
.maps6 .yr6{color:var(--muted);font-size:.88em;min-width:9em;font-variant-numeric:tabular-nums}
.maps6 .lbl6{font-size:.78em;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);font-weight:650}
.maps6 .step6{width:2em;height:2em;padding:0;font-size:1.2em;line-height:1}.maps6 .step6:disabled{opacity:.35}
.maps6 [data-cycles6]{flex-wrap:wrap}.maps6 [data-cycles6] button{min-width:2.2em;font-variant-numeric:tabular-nums;font-weight:650}
.maps6 .seg button:not([aria-pressed=true]):hover{background:var(--zebra)}
.maps6 .seg{display:inline-flex;border:1px solid var(--line);border-radius:8px;overflow:hidden}
.maps6 .seg button{border:0;border-radius:0;padding:.2em .7em;font-size:.88em}.maps6 .seg button[aria-pressed=true]{background:var(--ink);color:var(--page)}
.maps6 .chk{font-size:.9em;color:var(--ink2)}
.mgrid6{display:flex;gap:1em;align-items:flex-start}
figure.m6{box-sizing:border-box;flex:none;width:min(calc(100% - 17em),calc(80vh * var(--ar,1) + 1.4em));margin:0;background:var(--surface);border-radius:12px;padding:.7em;box-shadow:var(--shadow);border:1px solid var(--edge);min-width:0}
.cv6{position:relative;width:100%;aspect-ratio:var(--ar,1);border-radius:6px;overflow:hidden;background:var(--zebra)}
.cv6 canvas{display:block;width:100%;height:100%;cursor:grab;touch-action:none}.cv6 canvas.drag{cursor:grabbing}
.cv6 canvas[data-person],.cv6 canvas[data-walker]{cursor:pointer}
.walk6{background:var(--surface);border:1px solid var(--edge);border-radius:10px;padding:.5em .75em .55em;box-shadow:var(--shadow);font-size:.9em;
 display:flex;flex-direction:column;gap:.45em}
.walk6 .wrow6{display:flex;flex-wrap:wrap;gap:.4em;align-items:center}
.walk6 input[type=number]{width:5.5em;font-size:1em;padding:.15em .3em;border:1px solid var(--edge);border-radius:6px;background:var(--surface);color:var(--ink);font-variant-numeric:tabular-nums}
.walk6 select{flex:1;min-width:10em;font-size:.95em;padding:.15em .3em;border:1px solid var(--edge);border-radius:6px;background:var(--surface);color:var(--ink)}
.walk6 button[data-wall]{padding:.2em .7em;font-size:.9em}.walk6 button[aria-pressed=true]{background:var(--ink);color:var(--page)}
.walk6 .wsum6{margin:0;color:var(--ink2);line-height:1.45}.walk6 .wsum6 .m{color:var(--muted)}
.tip6{position:absolute;pointer-events:none;background:var(--surface);color:var(--ink);border:1px solid var(--line);border-radius:8px;
 padding:.45em .65em;font-size:.82em;line-height:1.4;box-shadow:0 2px 8px rgba(0,0,0,.18);max-width:19em;z-index:2}
.tip6 b{font-weight:700}.tip6 .m{color:var(--muted)}
.zoom6{position:absolute;right:.5em;top:.5em;display:flex;flex-direction:column;gap:.25em}
.zoom6 button{width:2em;height:2em;padding:0;font-size:1.1em;line-height:1;opacity:.92}
.side6{flex:1;min-width:16em;display:flex;flex-direction:column;gap:.8em}
@media (max-width:900px){.mgrid6{flex-direction:column}figure.m6{width:100%}.side6{min-width:0;width:100%}}
.lay6{display:grid;grid-template-columns:repeat(auto-fill,minmax(14em,1fr));gap:.6em;font-size:.9em;align-items:start}
.span6{display:flex;border:1px solid var(--line);border-radius:8px;overflow:hidden;margin:.15em 0 .35em 1.9em}
.span6 label{flex:1;justify-content:center;padding:.15em .5em;font-size:.85em;position:relative}.span6 label+label{border-left:1px solid var(--line)}
.span6 input{position:absolute;opacity:0;pointer-events:none}.span6 label:has(input:checked){background:var(--ink);color:var(--page)}
.span6 label:has(input:focus-visible){outline:2px solid var(--ink);outline-offset:-2px}
.lay6 fieldset{margin:0;padding:.35em .75em .55em;border:1px solid var(--edge);border-radius:10px;background:var(--surface);box-shadow:var(--shadow)}
.lay6 legend{font-size:.78em;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);font-weight:650;padding:0 .3em}
.lay6 label{display:flex;align-items:center;gap:.45em;padding:.15em 0;cursor:pointer}
.lay6 select{margin:.1em 0 .2em 1.9em;font-size:.95em;padding:.1em .3em;border:1px solid var(--edge);border-radius:6px;background:var(--surface);color:var(--ink)}
.sw6{display:inline-block;width:1.1em;height:1.1em;vertical-align:-.2em;flex:none}
.chip6{display:inline-block;width:1.6em;height:.8em;border-radius:.4em;vertical-align:-.05em;margin:0 .3em 0 .5em}
.frise6{margin:.6em 0 .2em;cursor:pointer}.frise6 svg{display:block;max-width:100%}.frise6 text{font-size:11px;fill:var(--muted)}
.leg6{font-size:.85em;color:var(--ink2);display:flex;flex-direction:column;gap:.45em;line-height:1.45}
.leg6 .ramp{display:inline-block;width:7em;height:.7em;border-radius:3px;vertical-align:middle;margin:0 .4em}
.sm6 .now6{position:sticky;top:0;z-index:2;background:var(--page);padding:.35em 0;font-weight:650;font-variant-numeric:tabular-nums;
 border-bottom:1px solid var(--line);margin-bottom:.4em;min-height:1.5em}
.row6{margin:0 0 .5em;padding:.4em 0;border-bottom:1px solid var(--line)}
.row6 .rh{display:flex;gap:.6em;align-items:baseline;cursor:pointer;flex-wrap:wrap}
.row6 .rh b{font-size:.98em}.row6 .rh span{color:var(--muted);font-size:.82em}
.row6 .rh::after{content:"agrandir";margin-left:auto;font-size:.75em;color:var(--muted)}.row6.big .rh::after{content:"réduire"}
.cols6{display:grid;gap:.9em;margin-top:.25em}
.ch6{min-width:0}.ch6 .ct{display:flex;justify-content:space-between;align-items:baseline;font-size:.8em;color:var(--ink2)}
.ch6 .ct .v{font-size:1.25em;font-weight:700;color:var(--ink);font-variant-numeric:tabular-nums}
.ch6 svg{display:block;width:100%;overflow:visible}.ch6 svg text{fill:var(--muted);font-size:10px}
"""

MAPS6_JS = r"""
(() => {
  const box = document.querySelector('[data-maps6]'), page = document.querySelector('.runpage');
  if (!box || !page) return;
  const url = q => page.dataset.morceau + '?quoi=' + q;
  const css = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
  const tc = t => css('--t' + t) || '#888';
  const nf = n => String(Math.round(n)).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
  const esc = s => String(s).replace(/[&<>"]/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;'}[c]));
  const CAUSE = {hunger: 'faim', thirst: 'soif', cold: 'froid', illness: 'maladie', old_age: 'vieillesse', childbirth: 'couches'};
  const SEASON = ['printemps', 'été', 'automne', 'hiver'];
  // A camp's state at the cycle shown: founded in it, established before it, abandoned.
  const STATE = {new: '#2e9a4f', old: '#2f6db5', gone: '#c9c3b6'};
  const STATE_FR = {new: 'fondé à ce cycle', old: 'établi', gone: 'abandonné'};
  // The terrain's colours in the vivarium's picture (server/vivarium `picture`), exact.
  const GROUNDS = [[[120, 160, 70], 'prairie'], [[50, 100, 45], 'forêt'], [[60, 110, 170], 'eau (rivière, lac)'], [[120, 150, 180], 'gué'],
    [[90, 140, 190], 'ruisseau'], [[130, 125, 115], 'roche, falaise']];
  let B = null, terrain = null, tpix = null, Y = 1, V = null, years = {}, cum = {}, FR = null, T = null;   // T: the one tribe shown, or all
  let R = null, shade = null, alt = null, F = null, waterCv = null;
  const fig = box.querySelector('[data-m6]');
  const m = {fig, cv: fig.querySelector('canvas'), tip: fig.querySelector('.tip6'), on: {}, season: 1, hover: null, camps: []};
  const lay = box.querySelector('[data-lay6]'), leg = box.querySelector('[data-leg6]'), frise = fig.querySelector('[data-frise6]');
  const yrLabel = box.querySelector('.yr6'), chips = box.querySelector('[data-cycles6]');
  const TS = () => T ? [T] : B.tribes, shown = t => !T || t === T;
  const sw = (inner) => `<svg class=sw6 viewBox="0 0 16 16" aria-hidden=true>${inner}</svg>`;
  const GROUPS = () => {
    const ts = B.tribes.length > 1 ? B.tribes.map(tc) : [tc(B.tribes[0]), tc(B.tribes[0])];
    return [
      ['Le pays', [['pale', true, 'fond pâli'],
        ['shade', true, sw('<path d="M1 14L6 5L9 9L11 6L15 14Z" fill="#777"/>') + ' relief'],
        ['alt', false, `<i class=sw6 style="background:linear-gradient(90deg,#efe6cf,#6b4b2a)"></i> altitude en couleur`],
        ['water', false, `<i class=sw6 style="background:rgb(60,110,170)"></i> eau`],
        ['food', false, `<i class=sw6 style="background:var(--kept)"></i> nourriture qui porte`]]],
      ['Les gens', [['presence', false, `<i class=sw6 style="background:linear-gradient(90deg,${ts.join(',')});opacity:.75"></i> où ils passent leurs midis`],
        ['walks', false, sw(`<path d="M1 12L6 5L10 9L15 3" fill=none stroke="${tc(B.tribes[0])}" stroke-width=2/><circle cx=6 cy=5 r=2.2 fill="${tc(B.tribes[0])}"/>`) + ' marches d’une journée'],
        ['known', false, `<i class=sw6 style="background:${tc(B.tribes[0])};opacity:.35"></i> lieux qu’ils connaissent`]]],
      ['Les événements', [['camps', true, sw(`<rect x=1 y=4 width=14 height=8 rx=4 fill="${STATE.old}"/>`) + ' campements'],
        ['births', true, sw(`<circle cx=8 cy=8 r=5 fill="${css('--birth')}" stroke="#fff"/>`) + ' naissances'],
        ['deaths', true, sw(`<path d="M3 3L13 13M3 13L13 3" stroke="${css('--want')}" stroke-width=3/>`) + ' morts'],
        ['moves', false, sw(`<path d="M2 13L13 3M13 3h-6M13 3v6" fill=none stroke="${css('--camp')}" stroke-width=2/>`) + ' maisons déplacées']]],
    ];
  };

  // --- the view: a centre in tiles and a scale in pixels a tile
  function size() { const r = m.cv.getBoundingClientRect(); return [r.width || 300, r.height || 300]; }
  // the farthest out: the whole map fills the frame, no border; the view never leaves the map
  const cover = () => { const [w, h] = size(); return Math.max(w / B.tiles[0], h / B.tiles[1]); };
  function clamp() {
    const [w, h] = size(), W = B.tiles[0], H = B.tiles[1];
    V.k = Math.max(cover(), Math.min(12, V.k));
    const hw = w / 2 / V.k, hh = h / 2 / V.k;
    V.x = W <= 2 * hw ? W / 2 : Math.min(W - hw, Math.max(hw, V.x));
    V.y = H <= 2 * hh ? H / 2 : Math.min(H - hh, Math.max(hh, V.y));
  }
  function frame(key) {
    T = key === 'all' ? null : key;
    const b = B.boxes[key] || B.boxes.all, [w, h] = size();
    V = {x: b[0] + b[2] / 2, y: b[1] + b[3] / 2, k: Math.min(w / b[2], h / b[3])};
    box.querySelectorAll('[data-frame]').forEach(x => x.setAttribute('aria-pressed', x.dataset.frame === key));
    m.hover = null; m.tip.hidden = true;
    if (m.on.walks) { fillWho(); walkSummary(); }
    legend(); draw(); drawFrise();
  }
  function zoomAt(f, px, py) {
    const [w, h] = size(), k2 = Math.max(cover(), Math.min(12, V.k * f));
    const wx = V.x + (px - w / 2) / V.k, wy = V.y + (py - h / 2) / V.k;
    V = {x: wx - (px - w / 2) / k2, y: wy - (py - h / 2) / k2, k: k2};
    draw();
  }
  const toWorld = (px, py) => { const [w, h] = size(); return [V.x + (px - w / 2) / V.k, V.y + (py - h / 2) / V.k]; };

  // --- the terrain: the vivarium's picture, its dots (camps, living, dead at the end) erased
  async function loadTerrain() {
    const r = await fetch(url('fond'));
    if (!r.ok) throw new Error('fond ' + r.status);
    const bmp = await createImageBitmap(await r.blob());
    const c = document.createElement('canvas'); c.width = bmp.width; c.height = bmp.height;
    const g = c.getContext('2d'); g.drawImage(bmp, 0, 0);
    const im = g.getImageData(0, 0, c.width, c.height), p = im.data;
    const mark = (i) => B.marks.some(m => p[i] === m[0] && p[i + 1] === m[1] && p[i + 2] === m[2]);
    for (let pass = 0; pass < 2; pass++)
      for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) {
        const i = (y * c.width + x) * 4;
        if (!mark(i)) continue;
        const j = x > 1 ? i - 8 : y > 1 ? i - c.width * 8 : i + 8;
        p[i] = p[j]; p[i + 1] = p[j + 1]; p[i + 2] = p[j + 2];
      }
    g.putImageData(im, 0, 0);
    terrain = c; tpix = im;
    // the water, one canvas, each class in its own colour, the rest clear
    const wc = document.createElement('canvas'); wc.width = c.width; wc.height = c.height;
    const wg = wc.getContext('2d'), wi = wg.createImageData(c.width, c.height);
    for (let i = 0; i < p.length; i += 4) {
      const cls = classAt(i);
      if (cls >= 2 && cls <= 4) { wi.data[i] = p[i]; wi.data[i + 1] = p[i + 1]; wi.data[i + 2] = p[i + 2]; wi.data[i + 3] = 255; }
    }
    wg.putImageData(wi, 0, 0); waterCv = wc;
  }
  function classAt(i) {
    const d = tpix.data;
    for (let k = 0; k < GROUNDS.length; k++) { const g = GROUNDS[k][0]; if (d[i] === g[0] && d[i + 1] === g[1] && d[i + 2] === g[2]) return k; }
    return -1;
  }
  function pix(x, y) {
    const px = Math.floor(x / B.scale), py = Math.floor(y / B.scale);
    return px < 0 || py < 0 || px >= tpix.width || py >= tpix.height ? -1 : (py * tpix.width + px) * 4;
  }
  function ground(x, y) { const i = pix(x, y); if (i < 0) return 'hors de la carte'; const k = classAt(i); return k < 0 ? 'autre' : GROUNDS[k][1]; }
  function nearestWater(x, y) {
    const px = Math.floor(x / B.scale), py = Math.floor(y / B.scale);
    for (let r = 0; r <= 80; r++) {
      let best = null;
      for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) {
        if (Math.max(Math.abs(dx), Math.abs(dy)) !== r) continue;
        const qx = px + dx, qy = py + dy;
        if (qx < 0 || qy < 0 || qx >= tpix.width || qy >= tpix.height) continue;
        const k = classAt((qy * tpix.width + qx) * 4);
        if (k >= 2 && k <= 4) { const d = Math.hypot(dx, dy) * B.scale; if (!best || d < best[0]) best = [d, GROUNDS[k][1]]; }
      }
      if (best) return best;
    }
    return null;
  }

  // --- the relief and the food, asked when a layer needs them
  async function loadRelief() {
    if (R) return R;
    const r = await fetch(url('relief'));
    if (!r.ok) throw new Error('relief ' + r.status);
    R = await r.json();
    if (!R.known) return R;
    const [w, h] = R.size, c = R.cell, dm = R.dm;
    let lo = Infinity, hi = -Infinity; for (const v of dm) { if (v < lo) lo = v; if (v > hi) hi = v; }
    R.lo = lo; R.hi = hi;
    const s = document.createElement('canvas'); s.width = w; s.height = h;
    const a = document.createElement('canvas'); a.width = w; a.height = h;
    const si = s.getContext('2d').createImageData(w, h), ai = a.getContext('2d').createImageData(w, h);
    // two 3×3 box passes: the stored heights step from cell to cell, and the light would draw the steps
    let sm = Float32Array.from(dm);
    for (let pass = 0; pass < 2; pass++) {
      const o = new Float32Array(sm.length);
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        let t = 0, n = 0;
        for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) { const X = x + i, Yy = y + j; if (X >= 0 && Yy >= 0 && X < w && Yy < h) { t += sm[Yy * w + X]; n++; } }
        o[y * w + x] = t / n;
      }
      sm = o;
    }
    const at = (x, y) => sm[Math.min(h - 1, Math.max(0, y)) * w + Math.min(w - 1, Math.max(0, x))];
    const lx = -0.6, ly = -0.6, lz = 0.53;   // light from the north-west
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const dx = (at(x + 1, y) - at(x - 1, y)) / 10 / (2 * c), dy = (at(x, y + 1) - at(x, y - 1)) / 10 / (2 * c);
      const n = Math.hypot(dx * 3, dy * 3, 1), lit = (-dx * 3 * lx - dy * 3 * ly + lz) / n;   // slopes exaggerated three times
      const i = (y * w + x) * 4;
      const dark = Math.max(0, Math.min(1, (0.75 - lit) * 1.6));
      si.data[i] = 20; si.data[i + 1] = 20; si.data[i + 2] = 30; si.data[i + 3] = Math.round(dark * 170);
      const f = (dm[y * w + x] - lo) / Math.max(1, hi - lo);
      ai.data[i] = Math.round(239 + (107 - 239) * f); ai.data[i + 1] = Math.round(230 + (75 - 230) * f); ai.data[i + 2] = Math.round(207 + (42 - 207) * f); ai.data[i + 3] = 150;
    }
    s.getContext('2d').putImageData(si, 0, 0); a.getContext('2d').putImageData(ai, 0, 0);
    shade = s; alt = a;
    return R;
  }
  async function loadFood() {
    if (F) return F;
    const r = await fetch(url('nourriture'));
    if (!r.ok) throw new Error('nourriture ' + r.status);
    F = await r.json();
    F.index = new Map(F.cells.map(c => [c[0] + ',' + c[1], c]));
    F.peak = SEASON.map((_, s) => Math.max(1, ...F.cells.map(c => c[2][s])));
    return F;
  }

  // --- a year's data, asked once
  async function year(y) {
    if (years[y]) return years[y];
    const r = await fetch(url('carte-an') + '&an=' + y);
    if (!r.ok) throw new Error('an ' + r.status);
    const d = await r.json();
    d.cells = new Map();
    for (const [, list] of d.days) for (const [id, x, yy] of list) {
      const key = Math.floor(x / B.cell) + ',' + Math.floor(yy / B.cell);
      const c = d.cells.get(key) || new Map(); c.set(id, (c.get(id) || 0) + 1); d.cells.set(key, c);
    }
    return years[y] = d;
  }
  function presenceOf(t) {
    const one = (B.presence[Y] || {})[t] || [];
    if (!m.on.cum) return [one, B.peak[t] || 1];
    const key = t + Y;
    if (!cum[key]) {
      const acc = new Map();
      for (let y = 1; y <= Y; y++) for (const [cx, cy, n] of ((B.presence[y] || {})[t] || [])) acc.set(cx + ',' + cy, (acc.get(cx + ',' + cy) || 0) + n);
      const cells = [...acc].map(([k, n]) => { const [a, b] = k.split(',').map(Number); return [a, b, n]; });
      cum[key] = [cells, Math.max(1, ...cells.map(c => c[2]))];
    }
    return cum[key];
  }
  const lifeOf = () => {
    const yd = B.dpy, last = Y * yd, first = m.on.cum ? 1 : (Y - 1) * yd + 1;
    return {deaths: B.life.deaths.filter(e => e[3] >= first && e[3] <= last && shown(e[6])), births: B.life.births.filter(e => e[3] >= first && e[3] <= last && shown(e[4]))};
  };

  // --- the camps: state at the cycle shown, and the people of the tribe who lived there until it
  const started = t => B.stays[t].filter(s => s[0] <= Y);
  const campState = (st, i) => i < st.length - 1 ? 'gone' : st[i][0] === Y ? 'new' : 'old';
  function livedIn(t, s) {
    const a = (s[0] - 1) * B.dpy + 1, b = Math.min(s[1], Y) * B.dpy;
    let n = 0;
    for (const [, tr, born, died] of B.lives) if (tr === t && born <= b && (died === null || died >= a)) n++;
    return n;
  }
  const spanFr = (s, state) => state === 'gone' ? (s[1] > s[0] ? `du cycle ${s[0]} au cycle ${s[1]}` : `au cycle ${s[0]}`) : `depuis le cycle ${s[0]}`;
  function pill(g, x, y, px, text, state) {
    const big = state !== 'gone';
    g.font = `800 ${(big ? 12 : 10) * px}px system-ui,sans-serif`;
    const hh = (big ? 9 : 7.5) * px, hw = g.measureText(text).width / 2 + (big ? 7 : 5) * px;
    g.globalAlpha = big ? 1 : .9;
    g.beginPath(); g.roundRect(x - hw, y - hh, 2 * hw, 2 * hh, hh); g.fillStyle = STATE[state]; g.fill();
    g.lineWidth = 1.5 * px; g.strokeStyle = '#fff'; g.stroke();
    g.fillStyle = big ? '#fff' : '#5b554a'; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(text, x, y + .5 * px);
    g.globalAlpha = 1;
    return [hw, hh];
  }
  function drawCamps(g, px) {
    if (B.cmp) return drawCampements(g, px);
    const now = [];
    for (const t of TS()) {
      const st = started(t);
      if (st.length > 1) { g.setLineDash([6 * px, 4 * px]); g.strokeStyle = tc(t); g.lineWidth = 2 * px; g.globalAlpha = .7; g.beginPath(); st.forEach((s, i) => i ? g.lineTo(s[2][0], s[2][1]) : g.moveTo(s[2][0], s[2][1])); g.stroke(); g.setLineDash([]); g.globalAlpha = 1; }
      st.forEach((s, i) => { const state = campState(st, i); (state === 'gone' ? m.camps : now).push([t, s, state]); });
    }
    const all = m.camps.splice(0).concat(now);   // the abandoned below, the living camps on top
    for (const [t, s, state] of all) {
      const n = livedIn(t, s), [hw, hh] = pill(g, s[2][0], s[2][1], px, `${t} · ${n}`, state);
      m.camps.push({x: s[2][0], y: s[2][1], hw, hh, t, s, state, n});
    }
  }

  // --- the campements (D64): at the cycle shown, each at its fire, its homes around, the solitaires apart
  const SOLO = '#6f6b63';
  const cAt = (k, y) => { const c = B.cmp.camps[k]; if (!c) return null; if (c.at[y]) return c.at[y]; let best = null; for (const z in c.at) if (+z <= y) best = c.at[z]; return best; };
  const cShown = r => r[3].some((n, i) => n && shown(B.tribes[i]));
  const cState = c => c.last < Y ? 'gone' : c.first === Y ? 'new' : 'old';
  function arrow(g, a, b, px, dash) {
    const dx = b[0] - a[0], dy = b[1] - a[1], L = Math.hypot(dx, dy);
    if (L < 1) return;
    const ux = dx / L, uy = dy / L, e = [b[0] - ux * 10 * px, b[1] - uy * 10 * px];
    g.strokeStyle = css('--ink2'); g.lineWidth = 1.8 * px; g.setLineDash(dash ? [5 * px, 4 * px] : []);
    g.beginPath(); g.moveTo(a[0] + ux * 10 * px, a[1] + uy * 10 * px); g.lineTo(e[0], e[1]); g.stroke(); g.setLineDash([]);
    g.beginPath(); g.moveTo(e[0] + ux * 6 * px, e[1] + uy * 6 * px); g.lineTo(e[0] - uy * 4 * px, e[1] + ux * 4 * px); g.lineTo(e[0] + uy * 4 * px, e[1] - ux * 4 * px); g.closePath(); g.fillStyle = css('--ink2'); g.fill();
  }
  function drawCampements(g, px) {
    m.camps = [];
    const gone = [], now = [];
    for (const k in B.cmp.camps) {
      const c = B.cmp.camps[k];
      if (c.first > Y) continue;
      const r = cAt(k, Y);
      if (!r || !cShown(r)) continue;
      const state = cState(c);
      if (state === 'gone') { if (r[5] > 1) gone.push([k, c, r, state]); } else now.push([k, c, r, state]);
    }
    for (const [ , kind, a, b] of B.cmp.events.filter(e => e[0] === Y && e[3] !== null && e[3] !== undefined)) {
      const ra = cAt(String(a), Y), rb = cAt(String(b), Y);
      if (!ra || !rb || !(cShown(ra) || cShown(rb))) continue;
      if (kind === 'fused') arrow(g, rb, ra, px, false); else if (kind === 'split' || kind === 'left_alone') arrow(g, ra, rb, px, true);
    }
    for (const [k, c, r, state] of gone) { const [hw, hh] = pill(g, r[0], r[1], px, `${c.tribe} · ${r[5]}`, state); m.camps.push({x: r[0], y: r[1], hw, hh, k, c, r, state, cmp: true}); }
    for (const [k, c, r, state] of now) {
      g.fillStyle = css('--ink'); g.globalAlpha = .55;
      for (const [hx, hy] of r[4]) { g.beginPath(); g.arc(hx + .5, hy + .5, 2.2 * px, 0, 7); g.fill(); }
      g.globalAlpha = 1;
      if (r[2] === 1) {
        const s = 8 * px; g.beginPath(); g.moveTo(r[0], r[1] - s); g.lineTo(r[0] + s, r[1]); g.lineTo(r[0], r[1] + s); g.lineTo(r[0] - s, r[1]); g.closePath();
        g.fillStyle = SOLO; g.fill(); g.lineWidth = 1.5 * px; g.strokeStyle = '#fff'; g.stroke();
        m.camps.push({x: r[0], y: r[1], hw: s, hh: s, k, c, r, state, cmp: true, solo: true});
      } else { const [hw, hh] = pill(g, r[0], r[1], px, `${c.tribe} · ${r[2]}`, state); m.camps.push({x: r[0], y: r[1], hw, hh, k, c, r, state, cmp: true}); }
    }
  }
  const EV_FR = {born: 'naît', fused: 'un autre le rejoint', split: 'une part s’en va', left_alone: 'un solitaire s’en va', died: 'abandonné'};
  function campTip(h) {
    const {k, c, r, state} = h, bt = r[3].map((n, i) => n ? `${esc(B.tribes[i])} ${n}` : '').filter(Boolean).join(', ');
    if (h.solo) return `<b>solitaire</b> · ${who(r[6])} · tribu ${esc(c.tribe)}<br>vit seul, sans autre maison à moins de 30 m<br>campement ${k}, depuis le cycle ${c.first}`;
    const ev = B.cmp.events.filter(e => e[0] === Y && (String(e[2]) === k || String(e[3]) === k)).map(e => {
      const mine = String(e[2]) === k, o = mine ? e[3] : e[2];
      if (e[1] === 'split') return mine ? `une part s’en va : campement ${o}` : `part du campement ${o}`;
      if (e[1] === 'left_alone') return mine ? `un solitaire s’en va (campement ${o})` : `solitaire parti du campement ${o}`;
      if (e[1] === 'fused') return mine ? `le campement ${o} le rejoint` : `rejoint le campement ${o}`;
      return EV_FR[e[1]] || e[1];
    });
    const uniq = [...new Set(ev)];
    return `<b>campement ${k}</b> · ${STATE_FR[state]}<br>`
      + (state === 'gone' ? `du cycle ${c.first} au cycle ${c.last}<br><b>${r[5]}</b> personnes y ont vécu` : `<b>${r[2]}</b> vivants, ${r[4].length} maison${r[4].length > 1 ? 's' : ''} · <b>${r[5]}</b> y ont vécu jusqu’au cycle ${Y}<br>tribu ${bt} · né au cycle ${c.first}`)
      + (uniq.length ? `<br><span class=m>au cycle ${Y} : ${uniq.map(esc).join(' ; ')}</span>` : '');
  }
  function drawFriseC() {
    const rows = Object.entries(B.cmp.camps).filter(([, c]) => Object.values(c.at).some(r => r[2] > 1) && shown(c.tribe))
      .sort((a, b) => B.tribes.indexOf(a[1].tribe) - B.tribes.indexOf(b[1].tribe) || a[1].first - b[1].first || a[0] - b[0]);
    const n = B.years, Wd = Math.max(300, frise.clientWidth || 600), L = 26, iw = Wd - L - 8, rowH = 13, top = 4;
    const Hh = top + rows.length * rowH + 16, X = y => L + (y - 1) / n * iw;
    FR = {L, iw, n};
    let s = '', lastT = null;
    rows.forEach(([k, c], i) => {
      const y0 = top + i * rowH;
      if (c.tribe !== lastT) { s += `<text x="${L - 8}" y="${y0 + 10}" text-anchor=end font-weight=700 fill="${tc(c.tribe)}">${esc(c.tribe)}</text>`; lastT = c.tribe; }
      const x0 = X(c.first) + .75, x1 = X(c.last + 1) - .75, later = c.first > Y, state = later ? null : cState(c), r = later ? null : cAt(k, Math.min(Y, c.last));
      const tip = later ? `campement ${k} (tribu ${c.tribe}), du cycle ${c.first} au cycle ${c.last} (plus tard)` : `campement ${k} (tribu ${c.tribe}), du cycle ${c.first} au cycle ${c.last}, ${STATE_FR[state]} : ${r[5]} personnes y ont vécu jusqu’au cycle ${Math.min(Y, c.last)}`;
      s += `<rect x="${x0.toFixed(1)}" y="${y0 + 1}" width="${Math.max(2, x1 - x0).toFixed(1)}" height="${rowH - 3}" rx=3 fill="${later ? 'none' : STATE[state]}" stroke="${later ? 'var(--line)' : 'none'}"><title>${esc(tip)}</title></rect>`;
    });
    const xm = X(Y + .5), every = n > 30 ? 5 : n > 15 ? 2 : 1;
    s += `<line x1="${xm.toFixed(1)}" x2="${xm.toFixed(1)}" y1="0" y2="${top + rows.length * rowH}" stroke="var(--ink)" stroke-width=2/>`;
    for (let y = 1; y <= n; y++) if (y === 1 || y % every === 0) s += `<text x="${X(y + .5).toFixed(1)}" y="${Hh - 3}" text-anchor=middle${y === Y ? ' font-weight=700 fill="var(--ink)"' : ''}>${y}</text>`;
    frise.innerHTML = `<svg viewBox="0 0 ${Wd} ${Hh}" width="${Wd}" height="${Hh}" role=img aria-label="les campements, cycle par cycle (sans les solitaires)">${s}</svg>`;
  }
  function cross(g, x, y, px, color) {
    const r = 5 * px; g.lineCap = 'round';
    for (const [lw, c] of [[4.5, '#fff'], [2.2, color]]) { g.lineWidth = lw * px; g.strokeStyle = c; g.beginPath(); g.moveTo(x - r, y - r); g.lineTo(x + r, y + r); g.moveTo(x - r, y + r); g.lineTo(x + r, y - r); g.stroke(); }
  }
  function dot(g, x, y, px, color) { g.beginPath(); g.arc(x, y, 4.5 * px, 0, 7); g.fillStyle = color; g.fill(); g.lineWidth = 1.2 * px; g.strokeStyle = '#fff'; g.stroke(); }


  // --- the walks of one journée (4 December 2026): a person's real line, turning point after
  // turning point, read from the run's file beside its data, one journée at a time
  const WK = {day: 0, who: '', all: false, data: null, cache: {}, missing: false, err: ''};
  const wp = box.querySelector('[data-walk6]');
  const WHY = {thirst: 'boire', hunger: 'manger', explore: 'chercher (ne connaît aucun lieu pour ça)', night: 'rentrer pour la nuit',
    home: 'rentrer (rien de pressant)', gather: 'cueillir', hands: 'un geste de ses mains', search: 'chercher un absent', rest: 'se reposer',
    carer: 'suivre qui le garde'};
  const MEANS = {drink_here: 'boire ici', to_seen_water: 'boire, à l’eau qu’il voit', to_known_water: 'boire, à l’eau qu’il connaît',
    look_for_water: 'chercher de l’eau', to_noted_water: 'boire, à une eau remarquée en route ou entendue au feu',
    to_remembered_water: 'boire, là où sa soif a déjà cessé', to_start_water: 'boire, à l’eau de son souvenir de départ',
    feed_young: 'nourrir un petit', to_feed_young: 'aller nourrir un petit', put_down: 'déposer à la réserve du foyer',
    eat_at_hearth: 'manger à la réserve du foyer', eat_carried: 'manger ce qu’il porte', eat_seen: 'manger ce qu’il voit',
    to_food_seen: 'aller à la nourriture qu’il voit', gather_hungry: 'cueillir, il a faim', look_for_food: 'chercher à manger',
    search_kin: 'chercher un absent', behind_carer: 'suivre qui le garde', to_carer: 'aller vers qui le garde', by_carer: 'rester près de qui le garde',
    look_for_carer: 'chercher qui le garde', hands_problem: 'un essai de ses mains (un problème vécu)', hands_trial: 'un essai de ses mains',
    hands_kept: 'un geste gardé de ses mains', move: 'déménager', group: 'son tour dans le groupe du jour', look_out: 'partir voir le pays',
    gather_store: 'cueillir pour la réserve', trip_on: 'pousser plus loin', stay_out: 'rester dehors', sleep: 'dormir', go_home: 'rentrer',
    fell_asleep: 'endormi d’épuisement'};
  const BLOCK = {water: 'l’eau', rock: 'la falaise', no_way: 'pas de chemin vu'};
  const codeOf = c => (WK.data.head.codes[c] || '').split(':');
  const reason = (w, mm) => (mm && MEANS[mm]) || WHY[w] || String(mm || w || '?').replace(/_/g, ' ');
  function clock(day, t) {
    const h = WK.data.head, f = t / h.ticks_per_day, mins = Math.round(360 + f * 1440) % 1440;
    const season = Math.min(3, Math.floor(((day - 1) % B.dpy) * 4 / B.dpy));
    return `${Math.floor(mins / 60)} h ${String(mins % 60).padStart(2, '0')}` + (f * 100 >= h.night_from_percent[season] ? ' <span class=m>(de nuit)</span>' : '');
  }
  function goalOf(pts, i) {
    for (let j = i; j >= 0; j--) { const [k, a, b] = codeOf(pts[j][3]); if (k === 'walk') return reason(a, b); if (k === 'dawn') return ''; }
    return '';
  }
  function walkWhat(pts, i) {
    const [k, a, b] = codeOf(pts[i][3]), goal = goalOf(pts, i), tail = goal ? ` <span class=m>(pour ${esc(goal)})</span>` : '';
    if (k === 'walk') return 'part : <b>' + esc(reason(a, b)) + '</b>';
    if (k === 'pause') return a === 'rest' ? 's’assoit un moment, fatigué' : 's’arrête là : ' + esc(reason(a, b));
    if (k === 'sleep') return '<b>se couche pour dormir</b>' + (a === 'night' ? '' : ' <span class=m>(' + esc(reason(a, b)) + ')</span>');
    if (k === 'refused') return '<b>ne peut même pas partir</b> : ' + esc(BLOCK[a] || a);
    if (k === 'blocked') return '<b>arrêté pour de bon</b> avant son but : ' + esc(BLOCK[a] || a) + tail;
    if (k === 'dawn') return 'à l’aube, ici';
    if (k === 'turn') return 'un tournant de son chemin' + tail;
    if (k === 'arrive') return 'arrivé au bout de son chemin' + tail;
    if (k === 'stop') return 's’arrête avant le bout de son chemin' + tail;
    if (k === 'again') return 'regarde de nouveau et repart vers le même but' + tail;
    if (k === 'skirt') return 'longe un obstacle : il ne voit pas de chemin' + tail;
    if (k === 'noway') return '<b>ne voit aucun chemin</b> et s’arrête' + tail;
    return esc(k);
  }
  const walkLength = pts => { let s = 0; for (let i = 1; i < pts.length; i++) s += Math.hypot(pts[i][1] - pts[i - 1][1], pts[i][2] - pts[i - 1][2]); return s; };
  async function walkDay(day) {
    if (day in WK.cache) return WK.cache[day];
    const r = await fetch(url('marches') + '&j=' + day);
    if (r.status === 404) { WK.missing = true; return null; }
    if (!r.ok) throw new Error('marches ' + r.status);
    const d = await r.json(), people = {};
    if (d.walks) for (const [id, f] of Object.entries(d.walks.people)) {
      const pts = []; for (let i = 0; i + 3 < f.length; i += 4) pts.push([f[i], f[i + 1], f[i + 2], f[i + 3]]); people[id] = pts;
    }
    return WK.cache[day] = {head: d.head, people};
  }
  async function loadWalks() {
    const day = WK.day, last = B.years * B.dpy;
    wp.querySelector('[data-wday]').max = last; wp.querySelector('[data-wday]').value = day;
    wp.querySelector('[data-wprev]').disabled = day <= 1; wp.querySelector('[data-wnext]').disabled = day >= last;
    WK.err = '';
    let d = null;
    try { d = await walkDay(day); } catch (e) { WK.err = e.message; }
    if (day !== WK.day) return;
    WK.data = d;
    fillWho(); walkSummary(); legend(); draw();
  }
  function setWalkDay(day) {
    const last = B.years * B.dpy;
    WK.day = Math.max(1, Math.min(last, day || 1));
    const cy = Math.floor((WK.day - 1) / B.dpy) + 1;
    if (cy !== Y) setYear(cy);
    loadWalks();
  }
  function fillWho() {
    const sel = wp.querySelector('[data-wwho]'), ids = WK.data ? Object.keys(WK.data.people).filter(id => shown(B.people[id])).sort((a, b) => a - b) : [];
    if (WK.who && !ids.includes(WK.who)) WK.who = '';
    sel.innerHTML = `<option value="">${ids.length ? '— choisir une personne —' : 'personne ce jour'}</option>`
      + ids.map(id => `<option value="${id}"${id === WK.who ? ' selected' : ''}>personne ${id} (${esc(B.people[id] || '?')})</option>`).join('');
    wp.querySelector('[data-wall]').setAttribute('aria-pressed', WK.all);
  }
  function walkSummary() {
    const out = wp.querySelector('.wsum6');
    if (WK.missing) { out.textContent = 'Ce run n’a pas ses marches : il a été fait avant le 4 décembre 2026 (le relancer avec le vivarium récent).'; return; }
    if (WK.err) { out.textContent = 'les marches n’ont pas pu être lues (' + WK.err + ')'; return; }
    if (!WK.data) { out.textContent = ''; return; }
    const P = WK.data.people, ids = Object.keys(P).filter(id => shown(B.people[id]));
    if (WK.who && P[WK.who]) {
      const pts = P[WK.who], starts = pts.filter(p => codeOf(p[3])[0] === 'walk').length;
      const sleep = pts.filter(p => codeOf(p[3])[0] === 'sleep'), bad = pts.filter(p => ['refused', 'blocked', 'noway'].includes(codeOf(p[3])[0])).length;
      out.innerHTML = `<b>personne ${WK.who}</b> : ${starts} départ${starts > 1 ? 's' : ''}, <b>${(walkLength(pts) / 1000).toFixed(1).replace('.', ',')} km</b> marchés`
        + (bad ? `, arrêtée ${bad} fois sans chemin` : '') + (sleep.length ? `, couchée à ${clock(WK.day, sleep[sleep.length - 1][0])}` : ', pas couchée cette journée') + '.';
    } else if (ids.length) {
      const km = ids.map(id => walkLength(P[id]) / 1000), mean = km.reduce((a, b) => a + b, 0) / km.length;
      out.innerHTML = `${ids.length} personnes debout ce jour, <b>${mean.toFixed(1).replace('.', ',')} km</b> marchés chacune en moyenne. `
        + (WK.all ? '' : 'Cliquer le point de l’aube d’une personne, ou la choisir dans la liste, pour voir sa journée.');
    } else out.textContent = 'Personne ne marche cette journée.';
  }
  function pickWalker(id, fit) {
    WK.who = id || '';
    fillWho(); walkSummary();
    const pts = WK.who && WK.data && WK.data.people[WK.who];
    if (pts && fit) {
      const xs = pts.map(p => p[1]), ys = pts.map(p => p[2]), [w, h] = size();
      const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
      const k = Math.min(w / Math.max(60, (x1 - x0) * 1.3), h / Math.max(60, (y1 - y0) * 1.3), 12);
      const [vx0, vy0] = toWorld(0, 0), [vx1, vy1] = toWorld(w, h);
      if (x0 < vx0 || x1 > vx1 || y0 < vy0 || y1 > vy1 || V.k < k / 4) V = {x: (x0 + x1) / 2, y: (y0 + y1) / 2, k};
    }
    m.hover = null; m.tip.hidden = true; legend(); draw();
  }
  function bindWalks() {
    wp.querySelector('[data-wprev]').onclick = () => setWalkDay(WK.day - 1);
    wp.querySelector('[data-wnext]').onclick = () => setWalkDay(WK.day + 1);
    wp.querySelector('[data-wday]').onchange = e => setWalkDay(+e.target.value);
    wp.querySelector('[data-wwho]').onchange = e => pickWalker(e.target.value, true);
    wp.querySelector('[data-wall]').onclick = () => { WK.all = !WK.all; fillWho(); walkSummary(); legend(); draw(); };
  }
  function walkLegend() {
    if (WK.missing) return '<span>Ce run n’a pas ses marches (fait avant le 4 décembre 2026).</span>';
    return `<span>Les marches de la journée ${nf(WK.day)} : un trait, le vrai chemin d’une personne, de tournant en tournant `
      + '(plus de ligne droite de midi à midi). Choisir une personne dans la liste, ou cliquer son point carré de l’aube ; '
      + '« tout le monde » trace chacun, finement, à la couleur de sa tribu. Sur le trait de la personne choisie : '
      + '<span style="color:#2f9e44">●</span> vert un départ, • un tournant, ■ l’aube, \u{1F4A4} où elle se couche, \u{1F6D1} où le monde l’arrête (eau, falaise, pas de chemin). '
      + 'Survoler un point : l’heure (l’aube à 6 h) et la raison.</span>';
  }
  function drawWalks(g, px) {
    if (!WK.data) return;
    const P = WK.data.people, ids = Object.keys(P).filter(id => shown(B.people[id]));
    const line = (pts, c, w) => { g.strokeStyle = c; g.lineWidth = w * px; g.beginPath(); pts.forEach(([, x, y], i) => i ? g.lineTo(x + .5, y + .5) : g.moveTo(x + .5, y + .5)); g.stroke(); };
    const square = (x, y, r, c) => { g.fillStyle = c; g.fillRect(x + .5 - r * px, y + .5 - r * px, 2 * r * px, 2 * r * px); g.lineWidth = 1.2 * px; g.strokeStyle = '#fff'; g.strokeRect(x + .5 - r * px, y + .5 - r * px, 2 * r * px, 2 * r * px); };
    const circle = (x, y, r, fill, stroke, w) => { g.beginPath(); g.arc(x + .5, y + .5, r * px, 0, 7); if (fill) { g.fillStyle = fill; g.fill(); } if (stroke) { g.lineWidth = w * px; g.strokeStyle = stroke; g.stroke(); } };
    // Emoji marks (4 December 2026, the lead: a stop sign where the world stops a walk, a sleep
    // sign where one lies down); drawn last so the line never hides them.
    const emoji = (x, y, s, size) => { g.font = `${size * px}px "Noto Color Emoji","Apple Color Emoji","Segoe UI Emoji",sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(s, x + .5, y + .5); };
    g.lineJoin = 'round'; g.lineCap = 'round';
    if (WK.all) for (const id of ids) { if (id === WK.who) continue; g.globalAlpha = WK.who ? .35 : .8; line(P[id], tc(B.people[id]), 1.3); }
    g.globalAlpha = 1;
    for (const id of ids) if (id !== WK.who) { const [, x, y] = P[id][0]; square(x, y, WK.all ? 2.5 : 4, tc(B.people[id])); }
    const pts = WK.who && P[WK.who];
    if (pts) {
      const c = tc(B.people[WK.who]);
      line(pts, '#fff', 5.5); line(pts, c, 2.6);
      pts.forEach(([, x, y, code]) => {
        const k = codeOf(code)[0];
        if (k === 'walk') circle(x, y, 4.5, '#2f9e44', '#fff', 1.6);
        else if (k === 'dawn') square(x, y, 4.5, c);
        else if (k === 'sleep') emoji(x, y, '\u{1F4A4}', 16);
        else if (k === 'refused' || k === 'blocked' || k === 'noway') emoji(x, y, '\u{1F6D1}', 15);
        else if (k === 'pause') circle(x, y, 3.5, '#fff', css('--ink'), 1.6);
        else circle(x, y, k === 'arrive' ? 3 : 2.3, c, '#fff', .8);
      });
    }
    if (m.hover && m.hover.walk) { const p = P[m.hover.walk[0]][m.hover.walk[1]]; circle(p[1], p[2], 8, null, css('--ink'), 2); }
  }

  // --- drawing: the layers in a fixed order, the ground first, the camps last
  function draw() {
    if (!V || !terrain) return;
    clamp();
    const [w, h] = size(), dpr = window.devicePixelRatio || 1;
    if (m.cv.width !== Math.round(w * dpr) || m.cv.height !== Math.round(h * dpr)) { m.cv.width = Math.round(w * dpr); m.cv.height = Math.round(h * dpr); }
    const g = m.cv.getContext('2d');
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.fillStyle = css('--zebra'); g.fillRect(0, 0, w, h);
    g.save(); g.translate(w / 2 - V.x * V.k, h / 2 - V.y * V.k); g.scale(V.k, V.k);
    g.imageSmoothingEnabled = false;
    const W = B.tiles[0], H = B.tiles[1], px = 1 / V.k, yd = years[Y];
    g.drawImage(terrain, 0, 0, W, H);
    if (m.on.pale) { g.globalAlpha = .55; g.fillStyle = css('--surface'); g.fillRect(0, 0, W, H); g.globalAlpha = 1; }
    if (R && R.known && (m.on.alt || m.on.shade)) {
      g.imageSmoothingEnabled = true;
      if (m.on.alt) g.drawImage(alt, 0, 0, R.size[0] * R.cell, R.size[1] * R.cell);
      if (m.on.shade) g.drawImage(shade, 0, 0, R.size[0] * R.cell, R.size[1] * R.cell);
      g.imageSmoothingEnabled = false;
    }
    if (m.on.water && waterCv) g.drawImage(waterCv, 0, 0, W, H);
    if (m.on.food && F) {
      const s = m.season, c = F.chunk_tiles, peak = F.peak[s];
      g.fillStyle = css('--kept');
      for (const [cx, cy, by] of F.cells) { if (!by[s]) continue; g.globalAlpha = .1 + .7 * Math.log1p(by[s]) / Math.log1p(peak); g.fillRect(cx * c, cy * c, c, c); }
      g.globalAlpha = 1;
    }
    if (m.on.presence) {
      for (const t of TS()) {
        const [cells, peak] = presenceOf(t);
        g.fillStyle = tc(t);
        for (const [cx, cy, n] of cells) { g.globalAlpha = .12 + .7 * Math.log1p(n) / Math.log1p(peak); g.fillRect(cx * B.cell, cy * B.cell, B.cell, B.cell); }
      }
      g.globalAlpha = 1;
    }
    if (m.on.known && yd) for (const t of TS()) {
      const list = yd.known[t] || [];
      g.fillStyle = tc(t); g.globalAlpha = .3; for (const [x, y, s] of list) if (s) g.fillRect(x * 16, y * 16, 16, 16); g.globalAlpha = 1;
      g.strokeStyle = css('--rumour'); g.lineWidth = 1.5 * px; for (const [x, y, s] of list) if (!s) g.strokeRect(x * 16 + .5, y * 16 + .5, 15, 15);
    }
    if (m.on.walks) drawWalks(g, px);
    if (m.on.moves && yd) {
      g.strokeStyle = css('--camp'); g.lineWidth = 2 * px;
      for (const [t, , , from, to] of yd.moves) if (from && to && shown(t)) { g.beginPath(); g.moveTo(from[0], from[1]); g.lineTo(to[0], to[1]); g.stroke(); g.beginPath(); g.arc(to[0], to[1], 3 * px, 0, 7); g.fillStyle = css('--camp'); g.fill(); }
    }
    if (m.on.births || m.on.deaths) {
      const L = lifeOf();
      if (m.on.births) for (const e of L.births) dot(g, e[1], e[2], px, css('--birth'));
      if (m.on.deaths) for (const e of L.deaths) cross(g, e[1], e[2], px, e[5] ? css('--want') : css('--bg-death'));
    }
    if (m.hover && m.hover.cell && m.on.presence) { g.strokeStyle = css('--ink'); g.lineWidth = 2 * px; g.strokeRect(m.hover.cell[0] * B.cell, m.hover.cell[1] * B.cell, B.cell, B.cell); }
    if (m.hover && m.hover.chunk && m.on.food && F) { const c = F.chunk_tiles; g.strokeStyle = css('--ink'); g.lineWidth = 2 * px; g.strokeRect(m.hover.chunk[0] * c, m.hover.chunk[1] * c, c, c); }
    m.camps = [];
    if (m.on.camps) drawCamps(g, px);
    g.restore();
  }

  // --- the frieze: one line a tribe, each camp a bar from its first cycle to its last
  function drawFrise() {
    if (!B) return;
    if (B.cmp) return drawFriseC();
    const n = B.years, Wd = Math.max(300, frise.clientWidth || 600), L = 26, iw = Wd - L - 8, rowH = 22, top = 4;
    const Hh = top + TS().length * rowH + 16, X = y => L + (y - 1) / n * iw;
    FR = {L, iw, n};
    let s = '';
    TS().forEach((t, r) => {
      const y0 = top + r * rowH, st = started(t);
      s += `<text x="${L - 8}" y="${y0 + 14}" text-anchor=end font-weight=700 fill="${tc(t)}">${esc(t)}</text>`;
      B.stays[t].forEach((x, i) => {
        const x0 = X(x[0]) + .75, x1 = X(x[1] + 1) - .75, wd = Math.max(2, x1 - x0);
        const later = x[0] > Y, state = later ? null : campState(st, i), k = later ? null : livedIn(t, x);
        const tip = later ? `camp ${t}, du cycle ${x[0]} au cycle ${x[1]} (plus tard)` : `camp ${t}, ${spanFr(x, state)}, ${STATE_FR[state]} : ${k} personnes y ont vécu jusqu’au cycle ${Y}`;
        s += `<rect x="${x0.toFixed(1)}" y="${y0 + 2}" width="${wd.toFixed(1)}" height="${rowH - 6}" rx=4 fill="${later ? 'none' : STATE[state]}" stroke="${later ? 'var(--line)' : 'none'}"><title>${esc(tip)}</title></rect>`;
        if (!later && wd > 22) s += `<text x="${((x0 + x1) / 2).toFixed(1)}" y="${y0 + 14}" text-anchor=middle font-weight=700 fill="${state === 'gone' ? '#5b554a' : '#fff'}" pointer-events=none>${k}</text>`;
      });
    });
    const xm = X(Y + .5), every = n > 30 ? 5 : n > 15 ? 2 : 1;
    s += `<line x1="${xm.toFixed(1)}" x2="${xm.toFixed(1)}" y1="0" y2="${top + TS().length * rowH}" stroke="var(--ink)" stroke-width=2/>`;
    for (let y = 1; y <= n; y++) if (y === 1 || y % every === 0) s += `<text x="${X(y + .5).toFixed(1)}" y="${Hh - 3}" text-anchor=middle${y === Y ? ' font-weight=700 fill="var(--ink)"' : ''}>${y}</text>`;
    frise.innerHTML = `<svg viewBox="0 0 ${Wd} ${Hh}" width="${Wd}" height="${Hh}" role=img aria-label="les camps de chaque tribu, cycle par cycle">${s}</svg>`;
  }

  // --- hover: what is under the pointer
  function nearest(wx, wy) {
    for (let i = m.camps.length - 1; i >= 0; i--) { const c = m.camps[i]; if (Math.abs(wx - c.x) <= c.hw && Math.abs(wy - c.y) <= c.hh) return {camp: c}; }
    const lim = 9 / V.k; let best = null, bd = lim * lim;
    const test = (d2, v) => { if (d2 < bd) { bd = d2; best = v; } };
    if (m.on.births || m.on.deaths) {
      const L = lifeOf();
      if (m.on.deaths) for (const e of L.deaths) test((e[1] - wx) ** 2 + (e[2] - wy) ** 2, {death: e});
      if (m.on.births) for (const e of L.births) test((e[1] - wx) ** 2 + (e[2] - wy) ** 2, {birth: e});
    }
    if (best) return best;
    if (m.on.walks && WK.data) {
      const P = WK.data.people, near = (id, i) => { const p = P[id][i]; test((p[1] + .5 - wx) ** 2 + (p[2] + .5 - wy) ** 2, {walk: [id, i]}); };
      if (WK.who && P[WK.who]) P[WK.who].forEach((_, i) => near(WK.who, i));
      if (best) return best;
      for (const id of Object.keys(P)) if (id !== WK.who && shown(B.people[id])) { if (WK.all) P[id].forEach((_, i) => near(id, i)); else near(id, 0); }
    }
    return best;
  }
  const dayFr = d => { const yd = B.dpy, doy = (d - 1) % yd; return `cycle ${Math.floor((d - 1) / yd) + 1}, ${SEASON[Math.min(3, Math.floor(doy * 4 / yd))]}, journée ${nf(d)}`; };
  const who = id => `personne ${id} <span class=m>(${esc(B.people[id] || '?')})</span>`;
  const kindFr = k => String(k).replace(/_/g, ' ');
  function cellLines(wx, wy) {
    const cx = Math.floor(wx / B.cell), cy = Math.floor(wy / B.cell), yd = years[Y];
    const lines = [`<b>case de ${B.cell} m</b> <span class=m>(${nf(cx * B.cell)}, ${nf(cy * B.cell)})</span> · ${esc(ground(wx, wy))}`];
    m.hover = {cell: [cx, cy]};
    if (R && R.known && (m.on.shade || m.on.alt)) {
      const rx = Math.floor(wx / R.cell), ry = Math.floor(wy / R.cell);
      if (rx >= 0 && ry >= 0 && rx < R.size[0] && ry < R.size[1]) lines.push(`altitude <b>${nf(R.dm[ry * R.size[0] + rx] / 10)} m</b>`);
    }
    if (m.on.water) { const nw = nearestWater(wx, wy); lines.push(nw ? (nw[0] < B.scale ? `ici : <b>${esc(nw[1])}</b>` : `l’eau la plus proche : <b>${nf(nw[0])} m</b> (${esc(nw[1])})`) : 'pas d’eau à moins de 400 m'); }
    if (m.on.food && F) {
      const c = F.chunk_tiles, fx = Math.floor(wx / c), fy = Math.floor(wy / c), cell = F.index.get(fx + ',' + fy);
      m.hover.chunk = [fx, fy];
      if (!cell) lines.push(`<span class=m>nourriture : rien qui porte dans ce carré de ${c} m, ou pas compté</span>`);
      else {
        lines.push(`qui porte dans ce carré de ${c} m : ` + SEASON.map((s, i) => `${s} <b>${nf(cell[2][i])}</b>`).join(' · '));
        lines.push('surtout : ' + cell[3].map(([k, n]) => `${esc(kindFr(F.kinds[k]))} (${nf(n)})`).join(', '));
      }
    }
    if (m.on.presence) for (const t of TS()) {
      const c = (presenceOf(t)[0]).find(c => c[0] === cx && c[1] === cy);
      if (c) lines.push(`tribu ${esc(t)} : <b>${nf(c[2])}</b> midis de personnes ${m.on.cum ? 'jusqu’au cycle ' + Y : 'au cycle ' + Y}`);
    }
    if (m.on.presence && yd) {
      const passed = yd.cells.get(cx + ',' + cy);
      if (passed) {
        const list = [...passed].filter(([id]) => shown(B.people[id])).sort((a, b) => b[1] - a[1]);
        lines.push('passés ici au cycle ' + Y + ' : ' + list.slice(0, 5).map(([id, n]) => `personne ${id} (${esc(B.people[id] || '?')}, ${n} midi${n > 1 ? 's' : ''})`).join(', ')
          + (list.length > 5 ? ` et ${list.length - 5} autres` : ''));
      } else lines.push('<span class=m>aucune personne à midi ici au cycle ' + Y + '</span>');
    }
    return lines;
  }
  function hover(ev) {
    const r = m.cv.getBoundingClientRect(), px = ev.clientX - r.left, py = ev.clientY - r.top;
    const [wx, wy] = toWorld(px, py), near = nearest(wx, wy);
    let html = '';
    delete m.cv.dataset.person; delete m.cv.dataset.walker;
    if (near && near.camp && near.camp.cmp) {
      html = campTip(near.camp);
      m.hover = null;
    } else if (near && near.camp) {
      const c = near.camp;
      html = `<b>camp de la tribu ${esc(c.t)}</b> · ${STATE_FR[c.state]}<br>${spanFr(c.s, c.state)}<br><b>${c.n}</b> personnes y ont vécu jusqu’au cycle ${Y}`;
      m.hover = null;
    } else if (near && near.death) {
      const [id, , , day, cause, want] = near.death;
      html = `<b>${who(id)}</b> meurt de ${esc(CAUSE[cause] || cause)} <span class=m>(${want ? 'manque' : 'fond'})</span><br>${dayFr(day)}<br><span class=m>cliquer : sa fiche</span>`;
      m.cv.dataset.person = id; m.hover = near;
    } else if (near && near.birth) {
      html = `<b>${who(near.birth[0])}</b> naît<br>${dayFr(near.birth[3])}<br><span class=m>cliquer : sa fiche</span>`;
      m.cv.dataset.person = near.birth[0]; m.hover = near;
    } else if (near && near.walk) {
      const [id, i] = near.walk, pts = WK.data.people[id], p = pts[i];
      html = `<b>${who(id)}</b> · ${clock(WK.day, p[0])}<br>${walkWhat(pts, i)}<br><span class=m>${id === WK.who ? dayFr(WK.day) : 'cliquer : voir sa journée'}</span>`;
      m.cv.dataset.walker = id; m.hover = near;
    } else if (wx >= 0 && wy >= 0 && wx < B.tiles[0] && wy < B.tiles[1]) html = cellLines(wx, wy).join('<br>');
    else m.hover = null;
    if (!html) { m.tip.hidden = true; } else {
      m.tip.innerHTML = html; m.tip.hidden = false;
      const tw = m.tip.offsetWidth, th = m.tip.offsetHeight;
      m.tip.style.left = Math.max(4, Math.min(r.width - tw - 4, px + 14)) + 'px'; m.tip.style.top = (py + th + 18 > r.height ? Math.max(4, py - th - 10) : py + 14) + 'px';
    }
    draw();
  }

  // --- the legend: one line for each layer on
  function legend() {
    const out = [], yd = years[Y], span = m.on.cum ? `du cycle 1 au cycle ${Y}` : `au cycle ${Y}`;
    const chip = c => `<i class=chip6 style="background:${c}"></i>`;
    if (m.on.camps && B.cmp) out.push(`<span>Campements au cycle ${Y} : ${chip(STATE.new)}né à ce cycle ${chip(STATE.old)}établi ${chip(STATE.gone)}abandonné <i class=chip6 style="background:${SOLO};transform:rotate(45deg);border-radius:1px"></i> solitaire (seul, sans autre maison à moins de 30 m). Le nombre : qui y vit à la fin du cycle ; abandonné, combien y ont vécu. Les points : ses maisons. Flèches du cycle : tiretée, une part ou un solitaire s’en va ; pleine, deux campements se rejoignent. La frise ne montre pas les solitaires.</span>`);
    else if (m.on.camps) out.push(`<span>Camps au cycle ${Y} : ${chip(STATE.new)}fondé à ce cycle ${chip(STATE.old)}établi ${chip(STATE.gone)}abandonné. Le nombre : les personnes de la tribu qui y ont vécu jusqu’au cycle ${Y}. Le tireté relie les camps d’une même tribu.</span>`);
    if (m.on.births || m.on.deaths) {
      const L = lifeOf(), want = L.deaths.filter(e => e[5]).length, bits = [];
      if (m.on.births) bits.push(`<b>${L.births.length}</b> naissances (magenta)`);
      if (m.on.deaths) bits.push(`<b>${L.deaths.length}</b> morts (<b>${want}</b> de manque en rouge, ${L.deaths.length - want} de fond en gris)`);
      out.push(`<span>${span[0].toUpperCase() + span.slice(1)} : ${bits.join(', ')}. Survoler : qui, quand ; cliquer : sa fiche.</span>`);
    }
    if (m.on.presence) out.push(TS().map(t => `<span>midis de la tribu ${esc(t)} ${span} : peu<i class=ramp style="background:linear-gradient(90deg,color-mix(in srgb,${tc(t)} 14%,transparent),${tc(t)})"></i>souvent (jusqu’à ${nf(presenceOf(t)[1])} midis de personnes par case de ${B.cell} m)</span>`).join(''));
    if (m.on.walks) out.push(walkLegend());
    const mv = yd ? yd.moves.filter(x => shown(x[0])).length : 0;
    if (m.on.moves && yd) out.push(`<span>${mv} maison${mv > 1 ? 's' : ''} déplacée${mv > 1 ? 's' : ''} au cycle ${Y} (trait sarcelle, de l’ancienne à la nouvelle).</span>`);
    if (m.on.known) out.push(`<span>Lieux connus à la fin du cycle ${Y} : pleins, vus par l’un d’eux ; encadrés, entendus au feu seulement.</span>`);
    if (m.on.food) out.push(F && F.cells.length ? `<span>Nourriture en ${esc(SEASON[m.season])} : peu<i class=ramp style="background:linear-gradient(90deg,color-mix(in srgb,var(--kept) 14%,transparent),var(--kept))"></i>beaucoup (jusqu’à ${nf(F.peak[m.season])} plantes et arbres qui portent par carré de ${F.chunk_tiles} m) ; comptée seulement près des midis des tribus.</span>` : '<span>Ce run n’a pas la carte de la nourriture.</span>');
    if (m.on.shade || m.on.alt) out.push(R && R.known ? `<span>Relief : lumière du nord-ouest, pentes trois fois exagérées ; altitude de ${nf(R.lo / 10)} m (clair) à ${nf(R.hi / 10)} m (foncé).</span>` : (R ? '<span>Ce run n’a pas le relief.</span>' : ''));
    leg.innerHTML = out.join('');
  }

  // --- controls
  async function sync() {
    lay.querySelectorAll('[data-l]').forEach(x => { m.on[x.dataset.l] = x.checked; });
    m.on.cum = lay.querySelector('[name=span6][value=all]').checked;
    m.season = +lay.querySelector('[data-season6]').value;
    try { if (m.on.shade || m.on.alt) await loadRelief(); if (m.on.food) await loadFood(); }
    catch (e) { leg.textContent = 'les données de ce calque n’ont pas pu être lues (' + e.message + ')'; return; }
    m.hover = null; m.tip.hidden = true;
    wp.hidden = !m.on.walks;
    if (m.on.walks) { if (!WK.day) WK.day = (Y - 1) * B.dpy + 1; await loadWalks(); return; }
    legend(); draw();
  }
  function buildLayers() {
    lay.innerHTML = GROUPS().map(([title, items]) => `<fieldset><legend>${title}</legend>` + items.map(([k, on, label]) =>
      `<label><input type=checkbox data-l="${k}"${on ? ' checked' : ''}> ${label}</label>`
      + (k === 'deaths' ? '<div class=span6 role=radiogroup aria-label="naissances, morts et midis : quels cycles"><label><input type=radio name=span6 value=cycle> le cycle choisi</label>'
        + '<label><input type=radio name=span6 value=all checked> tous jusqu’à lui</label></div>' : '')
      + (k === 'food' ? `<select data-season6 aria-label="saison">${SEASON.map((s, i) => `<option value=${i}${i === 1 ? ' selected' : ''}>en ${s}</option>`).join('')}</select>` : '')).join('') + '</fieldset>').join('');
    lay.querySelectorAll('input,select').forEach(x => { x.onchange = sync; });
  }
  async function setYear(y) {
    y = Math.max(1, Math.min(B.years, y));
    Y = y;
    chips.querySelectorAll('[data-cy]').forEach(b => b.setAttribute('aria-pressed', +b.dataset.cy === y));
    box.querySelector('[data-prev6]').disabled = y <= 1; box.querySelector('[data-next6]').disabled = y >= B.years;
    const f = (y - 1) * B.dpy + 1;
    yrLabel.textContent = `journées ${nf(f)} à ${nf(f + B.dpy - 1)}`;
    try { await year(y); } catch (e) { yrLabel.textContent = 'cycle ' + y + ' (illisible)'; }
    if (WK.day && (WK.day < f || WK.day >= f + B.dpy)) { WK.day = f; if (m.on.walks) loadWalks(); }
    if (Y === y) { m.hover = null; m.tip.hidden = true; legend(); draw(); drawFrise(); }
  }
  function bind() {
    chips.innerHTML = Array.from({length: B.years}, (_, i) => `<button type=button data-cy=${i + 1}>${i + 1}</button>`).join('');
    chips.querySelectorAll('[data-cy]').forEach(b => b.onclick = () => setYear(+b.dataset.cy));
    box.querySelector('[data-prev6]').onclick = () => setYear(Y - 1);
    box.querySelector('[data-next6]').onclick = () => setYear(Y + 1);
    document.addEventListener('keydown', e => {
      if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight' || e.altKey || e.ctrlKey || e.metaKey) return;
      if (/^(INPUT|SELECT|TEXTAREA)$/.test((e.target.tagName || '')) && e.target.type !== 'checkbox' && e.target.type !== 'radio') return;
      const r = box.getBoundingClientRect();
      if (r.bottom < 0 || r.top > innerHeight) return;   // only while the map is on screen
      e.preventDefault(); setYear(Y + (e.key === 'ArrowRight' ? 1 : -1));
    });
    box.querySelector('[data-frames6]').innerHTML = `<button type=button data-frame=all>${B.tribes.length > 2 ? 'toutes' : 'les deux'}</button>`
      + B.tribes.map(t => `<button type=button data-frame="${esc(t)}"><span style="color:${tc(t)}">●</span> ${esc(t)} seule</button>`).join('');
    box.querySelectorAll('[data-frame]').forEach(b => b.onclick = () => frame(b.dataset.frame));
    box.style.setProperty('--ar', B.tiles[0] / B.tiles[1]);
    frise.onclick = e => { if (!FR) return; const r = frise.getBoundingClientRect(); setYear(Math.max(1, Math.min(FR.n, Math.floor((e.clientX - r.left - FR.L) / FR.iw * FR.n) + 1))); };
    let drag = null, moved = false;
    m.cv.addEventListener('pointerdown', e => { drag = [e.clientX, e.clientY]; moved = false; m.cv.setPointerCapture(e.pointerId); });
    m.cv.addEventListener('pointermove', e => {
      if (drag) {
        const dx = e.clientX - drag[0], dy = e.clientY - drag[1];
        if (Math.abs(dx) + Math.abs(dy) > 3) { moved = true; m.cv.classList.add('drag'); }
        if (moved) { V.x -= dx / V.k; V.y -= dy / V.k; drag = [e.clientX, e.clientY]; m.tip.hidden = true; draw(); return; }
      }
      hover(e);
    });
    m.cv.addEventListener('pointerup', () => { drag = null; m.cv.classList.remove('drag'); });
    m.cv.addEventListener('pointerleave', () => { m.tip.hidden = true; m.hover = null; delete m.cv.dataset.person; draw(); });
    m.cv.addEventListener('click', e => { if (moved) { e.stopPropagation(); e.preventDefault(); moved = false; } }, true);
    m.cv.addEventListener('click', e => { if (!e.defaultPrevented && m.cv.dataset.walker) pickWalker(m.cv.dataset.walker, false); });
    bindWalks();
    m.cv.addEventListener('wheel', e => { e.preventDefault(); const r = m.cv.getBoundingClientRect(); zoomAt(e.deltaY < 0 ? 1.25 : 0.8, e.clientX - r.left, e.clientY - r.top); }, {passive: false});
    fig.querySelectorAll('[data-z]').forEach(b => b.onclick = () => { const [w, h] = size(); zoomAt(b.dataset.z === '1' ? 1.5 : 1 / 1.5, w / 2, h / 2); });
    new ResizeObserver(() => { draw(); drawFrise(); }).observe(fig);
    matchMedia('(prefers-color-scheme: dark)').addEventListener('change', draw);
  }
  async function start() {
    try {
      const r = await fetch(url('carte-base'));
      if (!r.ok) throw new Error('carte ' + r.status);
      B = await r.json();
      await loadTerrain();
    } catch (e) { box.insertAdjacentHTML('afterbegin', '<p class=muted>la carte n’a pas pu être lue (' + esc(e.message) + ')</p>'); return; }
    buildLayers(); bind(); frame('all');
    await sync();
    setYear(B.years);
  }
  const io = new IntersectionObserver(es => { if (es.some(e => e.isIntersecting)) { io.disconnect(); start(); } }, {rootMargin: '300px'});
  io.observe(box);
})();
"""

SM6_JS = r"""
(() => {
  const box = document.querySelector('[data-sm6]'), page = document.querySelector('.runpage');
  if (!box || !page) return;
  const css = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
  const tc = t => css('--t' + t) || '#888';
  const esc = s => String(s).replace(/[&<>"]/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;'}[c]));
  const SEASON = ['printemps', 'été', 'automne', 'hiver'];
  const nf = (v, dg) => v === null || v === undefined ? '—' : (dg ? v.toFixed(dg).replace('.', ',') : String(Math.round(v))).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
  let C = null, hoverDay = null;
  const NS = 'http://www.w3.org/2000/svg';
  function nice(v) { if (v <= 0) return 1; const e = 10 ** Math.floor(Math.log10(v)), f = v / e; return (f <= 1 ? 1 : f <= 2 ? 2 : f <= 2.5 ? 2.5 : f <= 5 ? 5 : 10) * e; }
  function valueAt(row, s, day) {
    const vals = row.values[s];
    if (row.kind === 'bars') { const y = Math.floor((day - 1) / C.dpy); return [vals[y] ?? null, 'cycle ' + (y + 1)]; }
    let lo = 0, hi = C.days.length - 1;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (C.days[mid] < day) lo = mid + 1; else hi = mid; }
    return [vals[lo] ?? null, 'journée ' + C.days[lo]];
  }
  function chart(row, s, w, hgt, top) {
    const L = 40, R = 6, T = 16, Bm = 4, iw = w - L - R, ih = hgt - T - Bm, last = C.last || 1;
    const X = d => L + (d - 1) / last * iw, Yv = v => T + ih - v / top * ih;
    const color = row.color ? css('--' + row.color) : row.split ? tc(C.tribes[s]) : css('--ink2');
    let g = '';
    const SF = ['--spring', '--summer', '--autumn', '--winter'];
    for (const [a, b, si] of C.seasons) if (a <= last) g += `<rect x="${X(a).toFixed(1)}" y="${T}" width="${(X(Math.min(b, last) + 1) - X(a)).toFixed(1)}" height="${ih}" fill="var(${SF[si]})"><title>${SEASON[si]} du cycle ${Math.floor((a - 1) / C.dpy) + 1}</title></rect>`;
    for (const f of (row.digits || top % 2 === 0 ? [0, .5, 1] : [0, 1])) g += `<line x1="${L}" x2="${L + iw}" y1="${Yv(top * f).toFixed(1)}" y2="${Yv(top * f).toFixed(1)}" stroke="var(--line)"/>`
      + `<text x="${L - 4}" y="${(Yv(top * f) + 3).toFixed(1)}" text-anchor="end">${nf(top * f, top * f % 1 ? 1 : 0)}</text>`;
    const years = Math.ceil(last / C.dpy), every = years > 12 ? 5 : years > 6 ? 2 : 1;
    for (let y = 1; y <= years; y++) { const cx = X((y - 1) * C.dpy + 1);
      g += `<line x1="${cx.toFixed(1)}" x2="${cx.toFixed(1)}" y1="${T - 12}" y2="${T + ih}" stroke="var(--muted)" stroke-width="1.2"/>`;
      if (y === 1 || y % every === 0) g += `<text x="${(cx + 3).toFixed(1)}" y="${T - 4}" font-weight="600">cycle ${y}</text>`; }
    const vals = row.values[s];
    if (row.kind === 'bars') {
      const bw = Math.max(1, iw / last * C.dpy - 2);
      vals.forEach((v, i) => { if (!v) return; const x = X(i * C.dpy + 1) + 1, y0 = Yv(v);
        g += `<rect x="${x.toFixed(1)}" y="${y0.toFixed(1)}" width="${bw.toFixed(1)}" height="${(T + ih - y0).toFixed(1)}" rx="${Math.min(2, bw / 3).toFixed(1)}" fill="${color}"/>`; });
    } else {
      let d = '', pen = false;
      vals.forEach((v, i) => { if (v === null) { pen = false; return; } d += (pen ? 'L' : 'M') + X(C.days[i]).toFixed(1) + ' ' + Yv(v).toFixed(1); pen = true; });
      g += `<path d="${d}" fill="none" stroke="${color}" stroke-width="2" stroke-linejoin="round"/>`;
    }
    g += `<line class=hair x1="0" x2="0" y1="${T}" y2="${T + ih}" stroke="var(--ink)" stroke-width="1" visibility="hidden"/>`;
    return `<svg viewBox="0 0 ${w} ${hgt}" width="${w}" height="${hgt}" data-l="${L}" data-iw="${iw}">${g}</svg>`;
  }
  function header(row, s, day) {
    const [v, when] = day === null ? [row.values[s][row.values[s].length - 1] ?? null, 'à la fin'] : valueAt(row, s, day);
    return `<span>${row.split ? `<span class="tr t${esc(C.tribes[s])}">${esc(C.tribes[s])}</span> ${esc(C.sides[C.tribes[s]] || '')}` : 'les deux tribus'} · ${esc(when)}</span><span class=v>${nf(v, row.digits)}</span>`;
  }
  function renderRow(el, row) {
    if (row.empty) { el.querySelector('.cols6').innerHTML = `<p class=muted>${esc(row.none)}, ni dans une tribu ni dans l’autre</p>`; return; }
    const n = row.split ? C.tribes.length : 1, cols = el.querySelector('.cols6');
    cols.style.gridTemplateColumns = `repeat(${n}, minmax(0, 1fr))`;
    const w = Math.max(140, Math.floor((cols.clientWidth - (n - 1) * 14) / n)), hgt = el.classList.contains('big') ? 240 : 96;
    let top = 0; for (const s of row.values) for (const v of s) if (v !== null && v > top) top = v;
    top = row.key === 'reserve_by_tribe' ? 100 : nice(top);
    cols.innerHTML = row.values.map((_, s) => `<div class=ch6 data-s="${s}"><div class=ct>${header(row, s, hoverDay)}</div>${chart(row, s, w, hgt, top)}</div>`).join('');
  }
  function setHover(day) {
    hoverDay = day;
    const now = box.querySelector('.now6');
    if (day === null) now.textContent = 'Survoler une courbe : la valeur de cette journée sur toutes.';
    else { const y = Math.floor((day - 1) / C.dpy) + 1, doy = (day - 1) % C.dpy; now.textContent = `cycle ${y}, ${SEASON[Math.min(3, Math.floor(doy * 4 / C.dpy))]}, journée ${day}`; }
    box.querySelectorAll('.row6').forEach(el => {
      const row = C.rows[+el.dataset.i];
      el.querySelectorAll('.ch6').forEach(ch => {
        const s = +ch.dataset.s; ch.querySelector('.ct').innerHTML = header(row, s, day);
        const svg = ch.querySelector('svg'), hair = svg.querySelector('.hair');
        if (day === null) { hair.setAttribute('visibility', 'hidden'); return; }
        const x = +svg.dataset.l + (day - 1) / C.last * +svg.dataset.iw;
        hair.setAttribute('x1', x); hair.setAttribute('x2', x); hair.setAttribute('visibility', 'visible');
      });
    });
  }
  function render() {
    box.innerHTML = '<div class=now6></div>' + C.rows.map((row, i) => `<div class=row6 data-i="${i}"><div class=rh role=button tabindex=0 aria-expanded=false><b>${esc(row.title)}</b><span>${esc(row.unit)} · ${esc(row.what)}</span></div><div class=cols6></div></div>`).join('');
    box.querySelectorAll('.row6').forEach(el => renderRow(el, C.rows[+el.dataset.i]));
    setHover(null);
    box.querySelectorAll('.rh').forEach(rh => {
      const toggle = () => { const el = rh.parentElement; el.classList.toggle('big'); rh.setAttribute('aria-expanded', el.classList.contains('big')); renderRow(el, C.rows[+el.dataset.i]); };
      rh.onclick = toggle; rh.onkeydown = e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggle(); } };
    });
    box.addEventListener('pointermove', e => {
      const svg = e.target.closest('svg'); if (!svg || !box.contains(svg)) return;
      const r = svg.getBoundingClientRect(), x = (e.clientX - r.left) * (+svg.getAttribute('width') / r.width);
      const f = (x - +svg.dataset.l) / +svg.dataset.iw;
      if (f < 0 || f > 1) return;
      setHover(Math.max(1, Math.min(C.last, Math.round(f * C.last) + 1)));
    });
    box.addEventListener('pointerleave', () => setHover(null));
  }
  let timer = null;
  new ResizeObserver(() => { if (!C) return; clearTimeout(timer); timer = setTimeout(() => box.querySelectorAll('.row6').forEach(el => renderRow(el, C.rows[+el.dataset.i])), 150); }).observe(box);
  const io = new IntersectionObserver(async es => {
    if (!es.some(e => e.isIntersecting)) return; io.disconnect();
    try { const r = await fetch(page.dataset.morceau + '?quoi=courbes'); if (!r.ok) throw new Error(r.status); C = await r.json(); render(); }
    catch (e) { box.innerHTML = '<p class=muted>les courbes n’ont pas pu être lues (' + esc(e.message) + ')</p>'; }
  }, {rootMargin: '300px'});
  io.observe(box);
})();
"""


# --- the home: series as cards ------------------------------------------------------------------

STAMP_RE = __import__("re").compile(r"-(\d{8}-\d{6}|\d{4}-\d{2}-\d{2})$")
WORD_FR = {"etalon": "étalon", "feu": "feu", "sansfeu": "sans feu"}


def purpose_summary(question):
    """The purpose in one clean sentence for the card: the question's first sentence, its
    parentheses left to the full text; cut at a comma past 220 characters. '' without a question."""
    re_ = __import__("re")
    q = " ".join(str(question or "").split())
    if not q:
        return ""
    m = re_.search(r"[.?!](?=\s|$)", q)
    first = q[:m.end()] if m else q
    clean = re_.sub(r"\s*\([^()]*\)", "", first)
    clean = re_.sub(r"\s+([,.])", r"\1", clean).strip()
    if len(clean) > 220:
        cut = max(clean.rfind(", ", 0, 210), clean.rfind(" ; ", 0, 210), clean.rfind(" : ", 0, 210))
        clean = (clean[:cut] if cut > 80 else clean[:210].rsplit(" ", 1)[0]).rstrip(" ,;:") + "…"
    return clean


def series_title(name, plan=None):
    """A series' title for a human eye: the plan's own `title` when it has one, else its name
    without the date stamp, its words spaced (`lab5-feu-20ans` → `Lab 5 feu 20 ans`)."""
    t = (plan or {}).get("title")
    if t:
        return str(t)
    re_ = __import__("re")
    words = []
    for w in STAMP_RE.sub("", name).split("-"):
        w = WORD_FR.get(w, w)
        w = re_.sub(r"^(\d+)ans$", r"\1 ans", w)
        w = re_.sub(r"^(lab|lot)(\d+)$", r"\1 \2", w)
        words.append(w)
    s = " ".join(words).strip() or name
    return s[0].upper() + s[1:]


HOME_CSS = """
.bar7{display:flex;flex-wrap:wrap;gap:.6em 1em;align-items:center;margin:.6em 0 1.2em;padding:.6em .8em;background:var(--surface);
 border:1px solid var(--edge);border-radius:10px}
.bar7 input[type=search]{flex:1;min-width:14em;padding:.35em .6em;border:1px solid var(--line);border-radius:8px;background:var(--page);color:var(--ink)}
.bar7 select{padding:.3em .4em;border:1px solid var(--line);border-radius:8px;background:var(--page);color:var(--ink)}
.bar7 label{font-size:.9em;color:var(--ink2)}
h2.sec7{font-size:1.25em;margin:2.2em 0 .7em;display:flex;gap:.5em;align-items:baseline}h2.sec7 small{color:var(--muted);font-weight:400;font-size:.75em}
h3.day7{font-size:.82em;text-transform:uppercase;letter-spacing:.06em;color:var(--muted);margin:1.6em 0 .6em;font-weight:650}
.cards7{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,27em),1fr));gap:1.1em;align-items:start}
details.scard{background:var(--surface);border:1px solid var(--edge);border-radius:12px;box-shadow:var(--shadow);min-width:0}
details.scard[open]{grid-column:1/-1}
details.scard>summary{list-style:none;cursor:pointer;padding:.85em 1.1em .9em;font-weight:400}details.scard>summary::after{content:none}details.scard>summary::-webkit-details-marker{display:none}
details.scard>summary:hover .t{text-decoration:underline}
.scard .st{display:flex;gap:.7em;align-items:baseline}.scard .t{font-size:1.1em;font-weight:650;color:var(--ink);line-height:1.3}
.scard .st::after{content:"▸";margin-left:auto;color:var(--muted);font-size:.9em}details.scard[open] .st::after{content:"▾"}
.scard .mk{font-size:.82em;font-weight:600;white-space:nowrap}.scard .mk.cours{color:#9a6a00}.scard .mk.echec,.scard .mk.arret{color:var(--want)}
.scard .when{font-size:.86em;color:var(--muted);margin:.15em 0 0;font-variant-numeric:tabular-nums}
.scard .purpose{margin:.5em 0 0;font-size:1.02em;line-height:1.55;color:var(--ink);max-width:62ch}.scard .purpose.none{color:var(--muted);font-style:italic}
.scard .more{display:block;padding:0 1.1em 1em;border-top:1px solid var(--line);margin-top:.1em}
.scard .full{margin:.7em 0;max-width:72ch;line-height:1.5;color:var(--ink)}.scard .full b{display:block;font-size:.78em;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);margin-bottom:.15em}
.scard .ver{font-size:.86em;color:var(--ink2)}.scard .ver code{background:var(--chip);padding:0 .35em;border-radius:4px}.scard .raw{color:var(--muted)}
.scard .res{border-left:3px solid var(--ink2);padding:.15em 0 .15em .8em;margin:.9em 0}.scard .res .vd{font-weight:650;line-height:1.4;max-width:66ch}
.scard .res ul{margin:.3em 0 0;padding-left:1.1em;font-size:.93em;line-height:1.45}.scard .res.wait{border-color:var(--line);color:var(--muted);font-size:.88em}
.scard .links{display:flex;gap:.4em 1.2em;flex-wrap:wrap;align-items:center;margin:.6em 0}.scard .links a:first-child{font-weight:650}
.scard details summary{font-size:.9em;font-weight:600;cursor:pointer}
ul.runs7{list-style:none;margin:.4em 0 0;padding:0;font-size:.88em}
ul.runs7 li{padding:.45em 0;border-top:1px solid var(--line);display:grid;grid-template-columns:minmax(0,1fr) auto;gap:.1em .8em}
ul.runs7 li .w{color:var(--muted)}ul.runs7 li .r{grid-column:1/3;color:var(--ink2)}
.etat .sg{margin-right:.3em}
.pcards7{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,22em),1fr));gap:.8em}
.pcard{background:var(--surface);border:1px dashed var(--edge);border-radius:12px;padding:.7em 1em;font-size:.92em}
.pcard b{display:block;margin-bottom:.2em}.pcard p{margin:.2em 0;color:var(--ink2)}
"""

HOME_JS = r"""
(() => {
  const esc = s => String(s ?? '').replace(/[&<>"]/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;'}[c]));
  const secs = s => s >= 3600 ? Math.floor(s / 3600) + ' h ' + Math.floor(s % 3600 / 60) + ' min' : s >= 60 ? Math.floor(s / 60) + ' min' + (s < 600 ? ' ' + (s % 60) + ' s' : '') : s + ' s';
  const when = t => t ? new Date(t * 1000).toLocaleString('fr-FR', {weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit'}) : '—';
  const hour = t => new Date(t * 1000).toLocaleTimeString('fr-FR', {hour: '2-digit', minute: '2-digit'});
  const sameDay = (a, b) => new Date(a * 1000).toDateString() === new Date(b * 1000).toDateString();
  const dayOf = t => t ? new Date(t * 1000).toLocaleDateString('fr-FR', {weekday: 'long', day: 'numeric', month: 'long', year: 'numeric'}) : 'date inconnue';
  const kind = s => s.startsWith('en cours') || s === 'attend' ? 'cours' : s === 'fini' || s.startsWith('terminée') ? (s.includes('échec') ? 'echec' : 'fini')
    : s.startsWith('ÉCHEC') || s.startsWith('perdu') ? 'echec' : s.startsWith('arrêt') ? 'arret' : '';
  const SIGN = {cours: '◐', fini: '✓', echec: '✕', arret: '■', '': '·'};
  const chip = s => `<span class="etat ${kind(s)}"><span class=sg aria-hidden=true>${SIGN[kind(s)]}</span>${esc(s)}</span>`;
  const q = document.getElementById('q7'), fs = document.getElementById('f7'), so = document.getElementById('s7'), gd = document.getElementById('g7');
  const open = new Set(), pending = new Set(), results = {};
  let last = [];
  const variant = r => [r.base, r.trials === false ? 'sans essais' : 'avec essais', r.fire === false ? 'sans le feu' : 'avec le feu', 'graine ' + (r.seed ?? '?')].filter(Boolean).join(' · ');
  function runLine(s, r) {
    const res = (results[s.name] || {}).runs || {};
    const t = r.started ? (r.ended ? `${hour(r.started)} → ${hour(r.ended)} (${secs(r.elapsed)})` : `depuis ${hour(r.started)} (${secs(r.elapsed)})`) : 'pas encore lancé';
    const line = res[r.name] || (r.state === 'en cours' ? `cycle ${r.year ?? '—'} · ${r.alive ?? '—'} vivants · ${r.dead ?? '—'} morts (d’après le log)` :
      r.data ? 'résultat en lecture…' : r.alive != null ? `${r.alive} vivants · ${r.dead} morts (d’après le log)` : '');
    return `<li><span><a href="${esc(r.read)}">${esc(variant(r))}</a> <span class=w>${esc(t)}</span></span>${kind(r.state) === 'fini' ? '<span></span>' : `<span class="mk ${kind(r.state)}">${SIGN[kind(r.state)]} ${esc(r.state)}</span>`}<span class=r>${esc(line)}</span></li>`;
  }
  function card(s) {
    const running = s.state === 'en cours' && s.owned, k = kind(s.state), v = s.version || {};
    const stop = running ? (pending.has(s.dir)
      ? `<span class="confirm">Arrêter <b>${esc(s.title)}</b> et tuer ses runs ? <form method="post" action="/arreter" style="display:inline"><input type="hidden" name="serie" value="${esc(s.dir)}"><button class="danger">Oui, arrêter</button></form> <button data-cancel="${esc(s.dir)}">Non</button></span>`
      : `<button data-stop="${esc(s.dir)}">Arrêter la série</button>`) : '';
    const end = s.ended ? (sameDay(s.started, s.ended) ? hour(s.ended) : when(s.ended)) : (k === 'cours' ? 'en cours' : '…');
    const mark = k === 'fini' ? '' : `<span class="mk ${k}">${SIGN[k]} ${esc(s.state)}</span>`;
    const purpose = s.purpose ? `<p class=purpose>${esc(s.purpose)}</p>` : '<p class="purpose none">but non écrit</p>';
    const R = results[s.name];
    const res = k === 'cours' ? '' : !R ? '<div class="res wait">les résultats se lisent…</div>' : R.verdict
      ? `<div class=res><div class=vd>${esc(R.verdict)}</div>${R.points.length ? '<ul>' + R.points.map(p => `<li>${p}</li>`).join('') + '</ul>' : ''}</div>`
      : '<div class="res wait">aucune donnée de run à lire</div>';
    const full = s.question && s.question !== s.purpose ? `<p class=full><b>Le but en entier</b>${esc(s.question)}</p>` : '';
    const change = v.change ? `<p class=full><b>Ce qui a changé</b>${esc(v.change)}</p>` : '';
    const ver = `<p class=ver>version <code>${esc(v.commit || 'inconnue')}</code>${v.branch && v.branch !== 'HEAD' ? ' · branche ' + esc(v.branch) : ''}${v.dirty ? ' · avec des modifications' : ''} · durée ${esc(secs(s.elapsed))} · <span class=raw>${esc(s.name)}</span></p>`;
    const note = s.note ? `<p class="warn">${esc(s.note)}</p>` : '';
    const links = `<p class=links><a href="/serie/${encodeURIComponent(s.name)}">Lire la série →</a>${s.synthese ? `<a href="${esc(s.synthese)}">synthèse</a>` : ''}${stop}</p>`;
    const runs = `<details data-runs="${esc(s.name)}"${open.has('r:' + s.name) || s.runs.length <= 6 ? ' open' : ''}><summary>les ${s.runs.length} runs</summary><ul class=runs7>${s.runs.map(r => runLine(s, r)).join('')}</ul></details>`;
    return `<details class=scard data-card="${esc(s.name)}"${open.has(s.name) ? ' open' : ''}><summary><div class=st><span class=t>${esc(s.title)}</span>${mark}</div>`
      + `<div class=when>${esc(when(s.started))} → ${esc(end)} · ${s.runs.length} run${s.runs.length > 1 ? 's' : ''}</div>${purpose}</summary>`
      + `<div class=more>${res}${full}${change}${ver}${note}${links}${runs}</div></details>`;
  }
  function render() {
    const needle = q.value.trim().toLowerCase(), f = fs.value;
    let list = last.filter(s => (!needle || [s.title, s.name, s.question, s.purpose, (s.version || {}).change, (s.version || {}).commit, (s.version || {}).branch].join(' ').toLowerCase().includes(needle))
      && (f === 'toutes' || kind(s.state) === f));
    const by = so.value;
    list.sort(by === 'ancien' ? (a, b) => (a.started || 0) - (b.started || 0) : by === 'but' ? (a, b) => (a.question || '~').localeCompare(b.question || '~', 'fr')
      : by === 'etat' ? (a, b) => kind(a.state).localeCompare(kind(b.state)) || (b.started || 0) - (a.started || 0) : (a, b) => (b.started || 0) - (a.started || 0));
    const groups = [['En cours', list.filter(s => kind(s.state) === 'cours')], ['Terminées', list.filter(s => kind(s.state) !== 'cours')]];
    document.getElementById('series').innerHTML = groups.map(([title, ss]) => {
      if (!ss.length) return title === 'En cours' && !needle && f === 'toutes' ? '<h2 class=sec7>En cours <small>rien ne tourne</small></h2>' : '';
      let body = '';
      if (gd.checked && by !== 'but' && by !== 'etat') {
        let cur = null, buf = [];
        const flush = () => { if (buf.length) body += `<h3 class=day7>${esc(cur)}</h3><div class=cards7>${buf.join('')}</div>`; buf = []; };
        for (const s of ss) { const d = dayOf(s.started); if (d !== cur) { flush(); cur = d; } buf.push(card(s)); }
        flush();
      } else body = `<div class=cards7>${ss.map(card).join('')}</div>`;
      return `<h2 class=sec7>${title} <small>${ss.length} série${ss.length > 1 ? 's' : ''}</small></h2>${body}`;
    }).join('') || '<p class=muted>Aucune série ne répond à la recherche.</p>';
    if (!last.length) document.getElementById('series').innerHTML = '<p class="muted">Aucune série dans le dossier des runs. <a href="/nouvelle">Créer la première</a>.</p>';
  }
  document.addEventListener('click', e => {
    const st = e.target.closest('[data-stop]'), ca = e.target.closest('[data-cancel]');
    if (st) { pending.add(st.dataset.stop); render(); } else if (ca) { pending.delete(ca.dataset.cancel); render(); }
  });
  document.addEventListener('toggle', e => {
    const d = e.target, key = d.dataset && (d.dataset.card || (d.dataset.runs && 'r:' + d.dataset.runs));
    if (key) d.open ? open.add(key) : open.delete(key);
  }, true);
  [q, fs, so, gd].forEach(x => x.addEventListener('input', render));
  const asked = {};
  async function readResults() {
    for (const s of last) {
      if (kind(s.state) === 'cours') continue;
      const key = s.name + '@' + (s.ended || 0);
      if (asked[s.name] === key) continue;
      asked[s.name] = key;
      try { const r = await fetch('/api/resultats?serie=' + encodeURIComponent(s.name)); if (r.ok) { results[s.name] = await r.json(); render(); } }
      catch (e) { asked[s.name] = null; }
    }
  }
  async function tick() {
    try {
      const r = await fetch('/api/series'); last = await r.json();
      document.getElementById('err').textContent = '';
      if (!document.activeElement || !document.activeElement.closest('.scard .more')) render();
      readResults();
    } catch (e) { document.getElementById('err').textContent = 'Le laboratoire ne répond plus (' + e + ').'; }
  }
  tick(); setInterval(tick, 3000);
})();
"""


def home_body(lab, standard_plan):
    """The home: a bar to search, filter, sort and group; the series as cards (filled by the
    script from `/api/series`, results from `/api/resultats`); the plans at the end."""
    plans = "".join(
        f'<div class=pcard><b>{h(series_title(p, standard_plan(p)))}</b><p>{h(standard_plan(p).get("question", "")) or "<span class=none>but non écrit</span>"}</p>'
        f'<p class=muted><code>{h(p)}</code> · plan étalon : une série neuve à chaque lancement, depuis <a href="/nouvelle">Nouvelle série</a></p></div>'
        for p in lab.standard_plans())
    return ('<h1>Les séries</h1>'
            '<div class=bar7><input type=search id=q7 placeholder="chercher : nom, but, version, ce qui a changé" aria-label="chercher">'
            '<label>état <select id=f7><option value=toutes>toutes</option><option value=cours>en cours</option><option value=fini>terminées</option>'
            '<option value=echec>en échec</option><option value=arret>arrêtées</option></select></label>'
            '<label>tri <select id=s7><option value=recent>lancement, récent d’abord</option><option value=ancien>lancement, ancien d’abord</option>'
            '<option value=but>but (A → Z)</option><option value=etat>état</option></select></label>'
            '<label><input type=checkbox id=g7 checked> grouper par journée</label></div>'
            '<p id=err class=warn></p><div id=series><p class=muted>Chargement…</p></div>'
            f'<h2 class=sec7>Plans <small>{len(lab.standard_plans())} plans étalons</small></h2><div class=pcards7>{plans}</div>'
            f'<script>{HOME_JS}</script>')
HOME_CSS += (".tile,.serie,section.tribe,.mapbox,svg.chart,table,.controls,form.f{border:1px solid var(--edge);box-shadow:var(--shadow)}\n"
             "section.group{border-top-color:var(--edge)}\n")
HOME_CSS += ".etat.cours,.etat.fini,.etat.echec,.etat.perdu,.etat.arret{color:#1f2328}\n"


# --- food and tribes, year by year: the big figures, the trend, a strip a tribe, the table folded ---

P = reading.point
SEASONS_FR = ["printemps", "été", "automne", "hiver"]


def ratio_words(a, b):
    """`triple`, `double`, `+40 %`, `baisse de moitié` from a to b; '' when either is missing."""
    if not a or b is None:
        return ""
    r = b / a
    if r >= 2.75:
        return f"× {fmt(round(r, 1))}"
    if r >= 1.85:
        return "double"
    if r <= 0.55:
        return "baisse de moitié"
    pct = round((r - 1) * 100)
    return f"{'+' if pct >= 0 else '−'}{abs(pct)} %"


def stored_days(y):
    st = ((y.get("food") or {}).get("stored_kj") or {}).get("noon_mean")
    pop = y.get("population") or y.get("population_before")
    return st / pop / reading.KJ_PER_PERSON_DAY if st is not None and pop else None


def want_of(y):
    return sum((y.get("deaths") or {}).get(k) or 0 for k in reading.WANT_CAUSES)


def years_points(d):
    ts = reading.tribes(d)
    pts = []
    for t in ts:
        ys = [y for y in reading.years_of(d, t) if y.get("food")]
        if not ys:
            continue
        first, last = ys[0], ys[-1]
        a, b = stored_days(first), stored_days(last)
        if a is not None and b is not None:
            pts.append(P(f"{fmt(round(a, 1))} → {fmt(round(b, 1))} journées", f"de nourriture portée par personne chez {t}, cycle {first['year']} à cycle {last['year']}"
                         + (f" ({ratio_words(a, b)})" if ratio_words(a, b) else ""), [stored_days(y) for y in ys]))
        pop = [y.get("population") for y in ys]
        pts.append(P(f"{fmt(first.get('population_before'))} → {fmt(last.get('population'))} vivants", f"chez {t}", pop))
    allys = [y for y in d.get("years", []) if y.get("food")]
    gathered = sum(y["food"].get("gathered_kj") or 0 for y in allys)
    spoiled = sum(y["food"].get("spoiled_kj") or 0 for y in allys)
    if gathered:
        pts.append(P(f"{round(spoiled * 100 / gathered)} %", "de ce qui est cueilli pourrit en route"))
    thin = [(y.get("year"), y.get("tribe"), (y["food"].get("thin_hours") or 0) / 24) for y in allys]
    worst = max(thin, key=lambda x: x[2], default=None)
    if worst and worst[2] >= 1:
        pts.append(P(f"cycle {worst[0]}", f"le plus maigre : {fmt(round(worst[2]))} journées-personne maigres chez {worst[1]}"))
    return pts[:6]


def years_tiles(d):
    allys = [y for y in d.get("years", []) if y.get("food")]
    kd = reading.KJ_PER_PERSON_DAY
    g = sum(y["food"].get("gathered_kj") or 0 for y in allys)
    e = sum(y["food"].get("eaten_kj") or 0 for y in allys)
    sp = sum(y["food"].get("spoiled_kj") or 0 for y in allys)
    thin = sum(y["food"].get("thin_hours") or 0 for y in allys) / 24
    births = sum(y.get("births") or 0 for y in d.get("years", []))
    deaths = sum(y.get("deaths_total") or 0 for y in d.get("years", []))
    tiles = [("cueilli", f"{fmt(round(g / kd))}", "journées de nourriture d’une personne"),
             ("mangé", f"{fmt(round(e / kd))}", "journées de nourriture"),
             ("pourri", f"{fmt(round(sp / kd))}", f"journées, {round(sp * 100 / g) if g else 0} % du cueilli"),
             ("journées maigres", fmt(round(thin)), "journées-personne sous la moitié de la réserve"),
             ("naissances · morts", f"{fmt(births)} · {fmt(deaths)}", "sur tout le run")]
    return '<div class=ytiles>' + "".join(f'<div class=yt><div class=k>{h(k)}</div><div class=v>{h(v)}</div><div class=s>{h(s_)}</div></div>'
                                          for k, v, s_ in tiles) + '</div>'


def year_strip(d):
    """A strip a tribe, a cell a year, coloured by the food carried at noon (days a person, one hue a
    tribe), the year's number and signs on the remarkable years."""
    ts = reading.tribes(d)
    ly = reading.last_year(d) or 0
    peak = max((stored_days(y) or 0 for y in d.get("years", [])), default=0) or 1
    rows = []
    for i, t in enumerate(ts):
        ys = {y.get("year"): y for y in reading.years_of(d, t)}
        vals = {yr: stored_days(ys[yr]) for yr in ys if ys[yr].get("food")}
        marks = {}

        def mark(yr, sign, word):
            marks.setdefault(yr, []).append((sign, word))
        if vals:
            mark(max(vals, key=lambda k: vals[k] or 0), "★", "le plus de nourriture portée")
            mark(min(vals, key=lambda k: vals[k] if vals[k] is not None else 1e9), "▼", "le moins de nourriture portée")
        births = {yr: y.get("births") or 0 for yr, y in ys.items()}
        if births and max(births.values()):
            mark(max(births, key=births.get), "▲", "le plus de naissances")
        wants = {yr: want_of(y) for yr, y in ys.items()}
        if wants and max(wants.values()):
            mark(max(wants, key=wants.get), "✕", "le plus de morts de manque")
        cells = []
        for yr in range(1, ly + 1):
            y = ys.get(yr)
            v = vals.get(yr)
            a = 0.12 + 0.78 * (v / peak) if v else 0.05
            sign = "".join(s for s, _ in marks.get(yr, []))
            tip = (f"tribu {t}, cycle {yr} : " + (f"{fmt(round(v, 1))} j de nourriture portée par personne à midi, " if v is not None else "")
                   + (f"{fmt(y.get('population'))} vivants, {fmt(y.get('births'))} naissances, {fmt(y.get('deaths_total'))} morts "
                      f"({fmt(want_of(y))} de manque)" if y else "")
                   + ("" if not marks.get(yr) else " — " + ", ".join(w for _, w in marks[yr])))
            cells.append(f'<div class="yc{" hot" if sign else ""}" style="--a:{a:.2f};--c:var(--t{h(t)})" title="{h(tip)}">'
                         f'<span class=n>{yr}</span><span class=m>{h(sign)}</span></div>')
        rows.append(f'<div class=yrow><span class=yl>{reading.tribe_chip(t)}</span><div class=ycells style="--n:{ly}">{"".join(cells)}</div></div>')
    legend = ('<p class=caption>Une case par cycle ; plus la couleur est pleine, plus la tribu porte de nourriture à midi (journées par personne, '
              f'au plus {fmt(round(peak, 1))}). ★ le plus de nourriture portée, ▼ le moins, ▲ le plus de naissances, ✕ le plus de morts de manque. '
              'Survoler une case : ses chiffres.</p>')
    return f'<div class=ystrip>{"".join(rows)}</div>{legend}'


def years_section(d):
    return ('<section id=annees class=group><h2>Nourriture et tribus, cycle par cycle</h2>'
            + reading.points_html(years_points(d)) + years_tiles(d) + year_strip(d)
            + '<details class=fold><summary>Le tableau complet, une ligne par tribu et par cycle</summary><div class=scroll data-lazy="annees">'
            '<p class=muted>le tableau se charge…</p></div></details></section>')


# --- the chronicle's notable facts, chosen from the data ------------------------------------------

def notable_facts(d, limit=10):
    """The run's notable facts, `(day, priority, text)`, chosen from the data and never written by hand:
    deaths of want by season, the camps that moved, the first time each way was kept, the years of most
    births and of the highest and lowest population."""
    yd = reading.year_days(d)
    ts = reading.tribes(d)
    facts = []
    groups = {}
    for p in d.get("people", []):
        died = p.get("died")
        if died and reading.is_want(died.get("cause")) and died.get("day"):
            day = died["day"]
            key = ((day - 1) // yd + 1, min(3, ((day - 1) % yd) * 4 // yd), p.get("tribe"), died.get("cause"))
            groups.setdefault(key, []).append(day)
    for (yr, s, t, cause), days in groups.items():
        n = len(days)
        facts.append((min(days), 0 if n > 1 else 2,
                      f"{SEASONS_FR[s]} du cycle {yr} : {n} mort{'s' if n > 1 else ''} de {reading.cause_fr(cause)} chez {t}"))
    for t in ts:
        stays = reading.camp_stays(d, t)
        for (_a0, _b0, c0), (a1, _b1, c1) in zip(stays, stays[1:]):
            ang = math.degrees(math.atan2(c1[1] - c0[1], c1[0] - c0[0]))
            direction = reading.COMPASS[int(((ang + 360 + 22.5) % 360) // 45)]
            dist = math.hypot(c1[0] - c0[0], c1[1] - c0[1])
            facts.append(((a1 - 1) * yd + 1, 0, f"cycle {a1} : {t} déplace son camp vers {direction}, à {fmt(round(dist))} m"))
        firsts = {}
        for p in d.get("people", []):
            if p.get("tribe") != t:
                continue
            for tr in p.get("trials") or []:
                if tr.get("kept") and tr.get("judged_day"):
                    k = tr.get("step")
                    if k not in firsts or tr["judged_day"] < firsts[k][0]:
                        firsts[k] = (tr["judged_day"], p.get("id"))
        for k, (day, pid) in firsts.items():
            facts.append((day, 1, f"cycle {(day - 1) // yd + 1} : chez {t}, personne {pid} garde pour la première fois « {reading.kind_fr(k)} »"))
        ys = reading.years_of(d, t)
        if ys:
            top = max(ys, key=lambda y: y.get("births") or 0)
            if (top.get("births") or 0) >= 2:
                facts.append((top.get("first_day") or 1, 2, f"cycle {top['year']} : {top['births']} naissances chez {t}, le plus du run"))
            hi = max(ys, key=lambda y: y.get("population") or 0)
            lo = min(ys, key=lambda y: y.get("population") or 0)
            if hi.get("population") != lo.get("population"):
                facts.append((hi.get("last_day") or 1, 3, f"cycle {hi['year']} : {t} compte {reading.plural(hi['population'], 'vivant')}, son plus haut"))
                facts.append((lo.get("last_day") or 1, 3, f"cycle {lo['year']} : {t} tombe à {reading.plural(lo['population'], 'vivant')}, son plus bas"))
    # One from each kind in turn, the most urgent kind first, so that the many first ways kept
    # do not crowd out the births and population records.
    buckets = {}
    for f in sorted(facts, key=lambda f: (f[1], f[0])):
        buckets.setdefault(f[1], []).append(f)
    picked, queues = [], [buckets[k] for k in sorted(buckets)]
    while len(picked) < limit and any(queues):
        for q in queues:
            if q and len(picked) < limit:
                picked.append(q.pop(0))
    chosen = sorted(picked, key=lambda f: f[0])
    return chosen, len(facts)


def chronicle_lead(d):
    """The chronicle's head: the notable facts."""
    facts, total = notable_facts(d)
    items = "".join(f'<li><span class=fd>{h(text.split(" : ", 1)[0])}</span>{reading.link_people(h(text.split(" : ", 1)[1] if " : " in text else text))}</li>'
                    for _day, _p, text in facts)
    return ('<h3>Les faits notables</h3>'
            + (f'<ul class=facts>{items}</ul><p class=caption>{len(facts)} faits choisis sur {total} trouvés dans les données : '
               'les morts de manque par saison, les camps déplacés, la première fois que chaque façon est gardée, les records de naissances '
               'et de population.</p>' if items else '<p class=muted>rien de notable dans les données</p>'))


# --- ages and families ---------------------------------------------------------------------------

AGE_BANDS = [(0, 10), (10, 20), (20, 30), (30, 40), (40, 50), (50, 60), (60, 200)]
CHILD_YEARS, ELDER_YEARS = 16, 50   # a child under 16 (needs.ron `child_years`, D56); an elder from 50 (no more children, `mate_years`)
AGE_GROUPS = [("enfants", "#d9a441"), ("adultes", "#5b7fa8"), ("anciens", "#8c6bb1")]


def alive_at(d, p, day):
    """Whether a person lives at a day of the run (founders from the first day)."""
    if p.get("born") != "start" and (p.get("born_day") or 1) > day:
        return False
    died = (p.get("died") or {}).get("day")
    return died is None or died > day


def age_counts(d, at_day):
    """The living at a day by ten-year band and sex: `{band: {"man": n, "woman": n}}`."""
    yd = reading.age_year_days(d)
    counts = {b: {"man": 0, "woman": 0} for b in AGE_BANDS}
    for p in d.get("people", []):
        if not alive_at(d, p, at_day) or p.get("sex") not in ("man", "woman"):
            continue
        a = reading.age_days(d, p, at_day)
        if a is None:
            continue
        for b in AGE_BANDS:
            if b[0] <= a / yd < b[1]:
                counts[b][p["sex"]] += 1
    return counts


def ages_area(d):
    """Children, adults and elders over the run, stacked, on the seasons; the numbers on hover."""
    days = reading.run_days(d) or 1
    yd, ay = reading.year_days(d), reading.age_year_days(d)
    n = min(days, 240)
    samples = sorted({max(1, round(1 + i * (days - 1) / max(1, n - 1))) for i in range(n)})
    rows = []
    for day in samples:
        c = [0, 0, 0]
        for p in d.get("people", []):
            if not alive_at(d, p, day):
                continue
            a = reading.age_days(d, p, day)
            if a is None:
                continue
            c[0 if a < CHILD_YEARS * ay else 2 if a >= ELDER_YEARS * ay else 1] += 1
        rows.append(c)
    top = max([sum(c) for c in rows] + [1])
    chart = reading.Chart(0, max(days, yd), top, "cycles des saisons", "vivants", yd, size=(1000, 250), seasons=True)
    X, Y = chart.x, chart.y
    base = [0] * len(samples)
    for k, (_name, color) in enumerate(AGE_GROUPS):
        upper = [b + c[k] for b, c in zip(base, rows)]
        pts = [f"{X(x):.1f},{Y(v):.1f}" for x, v in zip(samples, upper)] + [f"{X(x):.1f},{Y(v):.1f}" for x, v in reversed(list(zip(samples, base)))]
        chart.parts.append(f'<polygon points="{" ".join(pts)}" fill="{color}" fill-opacity="0.85" stroke="{color}" stroke-width="0.8"/>')
        base = upper
    for i, (day, c) in enumerate(zip(samples, rows)):
        x0 = X((samples[i - 1] + day) / 2) if i else X(day)
        x1 = X((samples[i + 1] + day) / 2) if i + 1 < len(samples) else X(day)
        chart.parts.append(f'<rect class=hov x="{x0:.1f}" y="{chart.T}" width="{max(.5, x1 - x0):.1f}" height="{chart.H - chart.B - chart.T}" fill="transparent">'
                           f'<title>{h(reading.day_fr(d, day))} : {c[0]} enfants, {c[1]} adultes, {c[2]} anciens ({sum(c)} vivants)</title></rect>')
    legend = " · ".join(f'<i class=sw style="background:{color}"></i>{name}' for name, color in AGE_GROUPS)
    return (chart.svg("enfants, adultes et anciens au fil du run")
            + f'<p class=caption>{legend} : enfants sous {CHILD_YEARS} ans, anciens dès {ELDER_YEARS} ans. '
              'Survoler la courbe : combien de chaque à cette journée.</p>')


def ghost_pyramid(d):
    """The ages at the last day, men left in blue and women right in pink; the first day as a
    dotted outline behind; the numbers on hover only."""
    end, start = age_counts(d, reading.run_days(d) or 1), age_counts(d, 1)
    peak = max([1] + [c[s] for counts in (end, start) for c in counts.values() for s in c])
    W, row, top = 420, 22, 22
    Hh = top + row * len(AGE_BANDS) + 4
    mid, gap = W / 2, 22
    span = mid - gap - 6
    g = [f'<svg viewBox="0 0 {W} {Hh}" class=pyr role=img aria-label="les âges, à la fin et au départ">',
         f'<text x="{mid - gap}" y="14" text-anchor=end class=al>hommes</text><text x="{mid + gap}" y="14" class=al>femmes</text>']
    for i, b in enumerate(reversed(AGE_BANDS)):
        y = top + i * row
        label = f"{b[0]}+" if b[1] >= 200 else f"{b[0]}–{b[1] - 1}"
        for sex, sign, color, word in (("man", -1, "var(--man)", "hommes"), ("woman", 1, "var(--woman)", "femmes")):
            e, s0 = end[b][sex], start[b][sex]
            le, ls = span * e / peak, span * s0 / peak
            x_e = mid - gap - le if sign < 0 else mid + gap
            x_s = mid - gap - ls if sign < 0 else mid + gap
            g.append(f'<rect x="{x_e:.1f}" y="{y}" width="{le:.1f}" height="{row - 5}" rx=2 fill="{color}"/>')
            if s0:
                g.append(f'<rect x="{x_s:.1f}" y="{y - .5}" width="{ls:.1f}" height="{row - 4}" rx=2 fill="none" stroke="var(--ink2)" stroke-width="1.2" stroke-dasharray="3 2"/>')
            hx = 0 if sign < 0 else mid + gap
            g.append(f'<rect class=hov x="{hx:.1f}" y="{y - 1}" width="{mid - gap:.1f}" height="{row}" fill="transparent">'
                     f'<title>{label} ans, {word} : {e} à la fin, {s0} au départ</title></rect>')
        g.append(f'<text x="{mid}" y="{y + row - 9}" text-anchor=middle class=al>{label}</text>')
    g.append("</svg>")
    return "".join(g)


def pyramids_html(d):
    """The ages: children, adults and elders over the run on the seasons, then the pyramid at the
    end with the start's as a dotted outline, in age-years (D09)."""
    ay = reading.age_year_days(d)
    return (ages_area(d)
            + f'<figure class=pyrf>{ghost_pyramid(d)}<figcaption>Les âges <b>à la dernière journée</b> : '
              '<i class=sw style="background:var(--man)"></i>hommes à gauche, <i class=sw style="background:var(--woman)"></i>femmes à droite ; '
              'en pointillé, <b>à la première journée</b>. Par tranches de dix années d’âge (une année d’âge : '
              + fmt(ay) + ' journées de jeu). Survoler une barre : combien.</figcaption></figure>')


def families(d):
    """The families: children grouped by mother and father, with the couples' days."""
    by = {}
    people = {p.get("id"): p for p in d.get("people", [])}
    for p in d.get("people", []):
        if p.get("mother") is None and p.get("father") is None:
            continue
        by.setdefault((p.get("mother"), p.get("father")), []).append(p)
    out = []
    for (m, f), kids in by.items():
        kids.sort(key=lambda p: p.get("born_day") or 0)
        tribe = (people.get(m) or people.get(f) or kids[0]).get("tribe")
        out.append({"mother": m, "father": f, "tribe": tribe, "kids": kids,
                    "alive": sum(1 for k in kids if not k.get("died")), "in_run": sum(1 for k in kids if k.get("born") != "start")})
    out.sort(key=lambda x: (-x["in_run"], -len(x["kids"])))
    return out


def families_fold(d, fams=None):
    """The families, a card each, folded: the children by mother and father."""
    yd = reading.year_days(d)
    fams = families(d) if fams is None else fams
    if not fams:
        return ""
    cards = []
    for x in fams:
        kids = "".join(f'<li>{reading.person_link(k.get("id"))} <span class=muted>'
                       + ("au départ" if k.get("born") == "start" else f"né{'e' if k.get('sex') == 'woman' else ''} au cycle {((k.get('born_day') or 1) - 1) // yd + 1}")
                       + (f", mort{'e' if k.get('sex') == 'woman' else ''} au cycle {((k['died'].get('day') or 1) - 1) // yd + 1} ({h(reading.cause_fr(k['died'].get('cause')))})" if k.get("died") else "")
                       + "</span></li>" for k in x["kids"])
        cards.append(f'<details class=famc><summary>{reading.tribe_chip(x["tribe"])} {reading.person_link(x["mother"])} et {reading.person_link(x["father"])}'
                     f' <span class=muted>· {len(x["kids"])} enfant{"s" if len(x["kids"]) > 1 else ""}, {x["alive"]} vivant{"s" if x["alive"] > 1 else ""}</span></summary>'
                     f'<ul>{kids}</ul></details>')
    return f'<details class=fold><summary>Les {len(fams)} familles, une carte chacune</summary><div class=fams>{"".join(cards)}</div></details>'



# --- the couples as a frieze: a line a couple, its children at their birth ------------------------

def couples_frise_svg(d, rows, W=1000, L=190, R=14, rowh=12):
    """One SVG: the seasons behind, a line a couple from wedding to parting or death, its children
    as dots at their birth (blue a boy, pink a girl, a cross a child dead), hover for words."""
    days = reading.run_days(d) or 1
    yd = reading.year_days(d)
    x = reading.Scale(0, days, L, W - R)
    top = 4
    Hh = top + max(1, len(rows)) * rowh + 4
    g = [f'<svg class="chart cpl" viewBox="0 0 {W} {Hh}" role=img aria-label="les couples, de leur mariage à leur fin">']
    for _c, si, a, b in reading.season_spans(days, yd):
        g.append(f'<rect x="{x(a - 1):.1f}" y="0" width="{x(b) - x(a - 1):.1f}" height="{Hh}" fill="{reading.SEASON_FILL[si]}"/>')
    for c in range(0, math.ceil(days / yd)):
        g.append(f'<line x1="{x(c * yd):.1f}" x2="{x(c * yd):.1f}" y1="0" y2="{Hh}" stroke="{reading.CYCLE_LINE}" stroke-width="1.3"/>')
    for i, r in enumerate(rows):
        y = top + i * rowh + rowh / 2
        a = x(max(0, r["start"] - 1))
        b = x(r["end"] if r["end"] is not None else days)
        t = r["tribe"] or "A"
        kids = r["kids"]
        dead = sum(1 for k in kids if k.get("died"))
        end = ("ensemble à la fin" if r["how"] is None else
               f"séparés {reading.day_fr(d, r['end'])}" if r["how"] == "parted" else
               f"jusqu’à la mort de {reading.person_fr(r['who_died'])}, {reading.day_fr(d, r['end'])}")
        title = (f"couple {r['n']} · {reading.person_fr(r['woman'])} et {reading.person_fr(r['man'])}, tribu {' et '.join(r['tribes'])} · "
                 f"mariés {'au départ' if r['start'] <= 1 else reading.day_fr(d, r['start'])} · {end} · "
                 f"{len(kids)} enfant{'s' if len(kids) > 1 else ''}" + (f" ({dead} mort{'s' if dead > 1 else ''})" if dead else ""))
        g.append(f'<g class=crow><text x="4" y="{y + 3.5:.1f}" font-size="10" fill="var(--muted)" data-couple="{r["n"]}" style="cursor:pointer">couple {r["n"]}</text>'
                 f'<text x="{L - 10}" y="{y + 3.5:.1f}" text-anchor=end font-size="10">'
                 f'<tspan class=pn data-person="{int(r["woman"])}" fill="var(--woman)">{h(str(r["woman"]))}</tspan>'
                 f'<tspan fill="var(--muted)"> ♥ </tspan>'
                 f'<tspan class=pn data-person="{int(r["man"])}" fill="var(--man)">{h(str(r["man"]))}</tspan></text>'
                 f'<circle cx="{L - 4}" cy="{y:.1f}" r="2.6" fill="var(--t{h(t)})"/>'
                 f'<rect x="{a:.1f}" y="{y - 3:.1f}" width="{max(1.5, b - a):.1f}" height="6" rx="3" fill="var(--t{h(t)})" fill-opacity=".45" data-couple="{r["n"]}" style="cursor:pointer"><title>{h(title)} : cliquer pour son histoire</title></rect>')
        if r["how"] == "parted":
            g.append(f'<line x1="{b:.1f}" x2="{b:.1f}" y1="{y - 5:.1f}" y2="{y + 5:.1f}" stroke="var(--ink2)" stroke-width="2" data-couple="{r["n"]}" style="cursor:pointer"><title>{h(title)}</title></line>')
        elif r["how"] == "died":
            g.append(f'<text x="{b + 2:.1f}" y="{y + 3.5:.1f}" font-size="10" fill="var(--ink2)" data-couple="{r["n"]}" style="cursor:pointer">†<title>{h(title)}</title></text>')
        for k in kids:
            kx = x(k["born_day"] - .5)
            col = "var(--man)" if k.get("sex") == "man" else "var(--woman)"
            kt = (f"{reading.person_fr(k.get('id'))}, {'fils' if k.get('sex') == 'man' else 'fille'} du couple {r['n']}, né{'e' if k.get('sex') == 'woman' else ''} {reading.day_fr(d, k['born_day'])}"
                  + (f", mort{'e' if k.get('sex') == 'woman' else ''} {reading.day_fr(d, (k.get('died') or {}).get('day'))}" if k.get("died") else "")
                  + " : cliquer pour sa fiche")
            if k.get("died"):
                mark = (f'<path d="M{kx - 3:.1f} {y - 3:.1f}L{kx + 3:.1f} {y + 3:.1f}M{kx - 3:.1f} {y + 3:.1f}L{kx + 3:.1f} {y - 3:.1f}" '
                        f'stroke="{col}" stroke-width="2" stroke-linecap="round"/>')
            else:
                mark = f'<circle cx="{kx:.1f}" cy="{y:.1f}" r="3.4" fill="{col}" stroke="var(--surface)" stroke-width="1"/>'
            g.append(f'<g class=kid data-person="{int(k.get("id"))}" style="cursor:pointer">{mark}<title>{h(kt)}</title></g>')
        g.append("</g>")
    g.append("</svg>")
    return "".join(g)


def couples_frise_html(d):
    """The couples' frieze with its head (the cycles named), a filter by tribe, a scroll box."""
    rows = reading.couples_list(d)
    if not rows:
        return '<p class=muted>Aucun couple dans ce run.</p>'
    days = reading.run_days(d) or 1
    yd = reading.year_days(d)
    W, L, R = 1000, 190, 14
    x = reading.Scale(0, days, L, W - R)
    head = [f'<svg class="chart cpl cplh" viewBox="0 0 {W} 22" aria-hidden=true><text x="4" y="15" font-size="10" fill="var(--muted)">couple</text>'
            f'<text x="{L - 10}" y="15" font-size="10" text-anchor=end><tspan fill="var(--woman)">femme</tspan> ♥ <tspan fill="var(--man)">homme</tspan></text>']
    every = 1 if days / yd <= 12 else 2 if days / yd <= 30 else 5
    for c in range(0, math.ceil(days / yd)):
        if c % every == 0:
            head.append(f'<text x="{x(c * yd) + 4:.1f}" y="15" font-size="11" font-weight="600">cycle {c + 1}</text>')
        head.append(f'<line x1="{x(c * yd):.1f}" x2="{x(c * yd):.1f}" y1="4" y2="22" stroke="{reading.CYCLE_LINE}" stroke-width="1.3"/>')
    head.append("</svg>")
    ts = reading.tribes(d)
    frames = [("tous", rows)] + [(t, [r for r in rows if t in r["tribes"]]) for t in ts]
    seg = "".join(f'<button type=button data-cplf="{h(k)}" aria-pressed="{"true" if i == 0 else "false"}">'
                  f'{"tous" if k == "tous" else "tribu " + h(k)} <small>{len(v)}</small></button>' for i, (k, v) in enumerate(frames))
    bodies = "".join(f'<div class=cplb data-cplb="{h(k)}"{"" if i == 0 else " hidden"}>{couples_frise_svg(d, v)}</div>' for i, (k, v) in enumerate(frames))
    legend = ('<i class=sw style="background:var(--man)"></i>un fils, <i class=sw style="background:var(--woman)"></i>une fille, '
              '✕ un enfant mort ; la barre, du mariage à la séparation (┃) ou à la mort d’un des deux (†) ; '
              'à droite sans marque : ensemble à la fin. Survoler une barre : le couple ; cliquer la barre ou « couple N » : son histoire ; cliquer un enfant : sa fiche, et dans la fiche, sa famille.')
    moves = moves_groups(d) or ([], {})
    cards = "".join(f'<template data-cplcard="{r["n"]}">{couple_card_html(d, r, moves)}</template>' for r in rows)
    dlg = ('<dialog class="fiche cplcard" aria-label="un couple"><div class=in><button type=button class=close aria-label="fermer">✕</button>'
           f'<div class=body></div></div></dialog>{cards}')
    return (f'<div class=cplbox><div class=cplbar><span class=seg role=group aria-label="couples montrés">{seg}</span></div>'
            f'{"".join(head)}<div class=cplscroll>{bodies}</div>{dlg}</div>'
            + reading.season_legend_html() + f'<p class=caption>{legend}</p>'
            + """<script>(()=>{const b=document.currentScript.previousElementSibling.previousElementSibling.previousElementSibling;
b.querySelectorAll('[data-cplf]').forEach(x=>x.addEventListener('click',()=>{b.querySelectorAll('[data-cplf]').forEach(y=>y.setAttribute('aria-pressed',y===x));
b.querySelectorAll('[data-cplb]').forEach(y=>y.hidden=y.dataset.cplb!==x.dataset.cplf);}));
const dlg=b.querySelector('dialog.cplcard'),body=dlg.querySelector('.body');
b.addEventListener('click',e=>{if(e.target.closest('[data-person]'))return;const c=e.target.closest('[data-couple]');if(!c)return;
const t=b.querySelector('template[data-cplcard="'+c.dataset.couple+'"]');if(!t)return;
body.replaceChildren(t.content.cloneNode(true));if(!dlg.open)dlg.showModal();});
dlg.querySelector('.close').addEventListener('click',()=>dlg.close());
dlg.addEventListener('click',e=>{if(e.target===dlg)dlg.close();});})();</script>""")


# --- a couple's card: who, how long, the children, and how it ended ---------------------------

COUPLE_MOVES_SHOWN = 6   # home changes told in a parting's story; the rest counted


def couple_story(d, r, moves=None):
    """What a couple's card tells (`r` a row of `reading.couples_list`): `{"title", "span", "kids":
    [{"id", "sex", "an", "day", "dead"}], "end", "story"}`. `an` is the year of the couple a child
    was born in (age-years of `days_per_age_year`; None for a couple wed before the run: its years
    are unknown). A parting's `story` is the home changes of the two between the wedding and the
    parting (`home_changes[]`, the campements numbered as in the moves, `moves` the result of
    `moves_groups`), the only cause of a parting being too long apart (D49); nothing invented: a
    run that cannot tell says so."""
    people = {p.get("id"): p for p in d.get("people", [])}
    ay = reading.age_year_days(d)
    known = r["start"] > 1
    w, m = people.get(r["woman"]) or {}, people.get(r["man"]) or {}
    name = reading.person_fr

    def an(day):
        return (day - r["start"]) // ay + 1 if known and isinstance(day, int) else None

    def when(day):
        a = an(day)
        return f"l’an {a} du couple" if a is not None else f"à la journée {reading.fmt(day)}"

    title = f"Couple {r['n']} · {name(r['woman'])} et {name(r['man'])}, tribu {' et '.join(r['tribes']) or '?'}"
    last = reading.run_days(d) or 0
    stop = (f"la journée {reading.fmt(r['end'])}" if r["end"] is not None
            else f"la fin du run, journée {reading.fmt(last)}")
    if known:
        dur = (r["end"] if r["end"] is not None else last) - r["start"]
        long_ = reading.plural(dur, "journée") if dur < ay else reading.plural((dur + ay // 2) // ay, "an")
        span = f"Ensemble de la journée {reading.fmt(r['start'])} à {stop} ({long_} de couple)"
    else:
        span = f"Ensemble du départ du run à {stop}"
    kids = [{"id": k.get("id"), "sex": k.get("sex"), "an": an(k.get("born_day")), "day": k.get("born_day"),
             "dead": bool(k.get("died"))} for k in r["kids"]]
    story = []
    if r["how"] is None:
        end = "ensemble à la fin du run."
    elif r["how"] == "died":
        who = people.get(r["who_died"]) or {}
        died = who.get("died") or {}
        age = reading.age_days(d, who, died.get("day"))
        what = ", ".join(x for x in (reading.cause_fr(died["cause"]) if died.get("cause") else None,
                                     reading.age_fr(d, age) if age is not None else None) if x)
        end = f"par la mort de {name(r['who_died'])}" + (f" ({what})" if what else "") + f", {when(r['end'])}."
    else:
        end = f"séparés {when(r['end'])}."
        hc = d.get("home_changes")
        if isinstance(hc, list):
            groups, lives = moves if moves is not None else (moves_groups(d) or ([], {}))
            at = {(b, g["day"]): g for g in groups for b in g["bodies"]}
            pair = {r["woman"]: w, r["man"]: m}
            mine = sorted((c for c in hc if c.get("body") in pair and isinstance(c.get("day"), int)
                           and r["start"] <= c["day"] <= r["end"]), key=lambda c: (c["day"], c.get("body") != r["woman"]))
            for c in mine[:COUPLE_MOVES_SHOWN]:
                g = at.get((c["body"], c["day"])) or {}
                a, b = g.get("camp_from_n"), g.get("camp_to_n")
                n = c.get("with") or 0
                company = (f"avec {n} autre{'s' if n > 1 else ''}" if n
                           else "seule" if pair[c["body"]].get("sex") == "woman" else "seul")
                if a is not None and b is not None and a != b:
                    what = f"a quitté le campement {a} pour le campement {b}"
                elif a is not None and a == b:
                    what = f"a changé de foyer dans le campement {a}"
                else:
                    what = "a changé de foyer"
                story.append(f"{name(c['body'])} {what} (journée {reading.fmt(c['day'])}), {company}.")
            if len(mine) > COUPLE_MOVES_SHOWN:
                story.append(f"Et {reading.plural(len(mine) - COUPLE_MOVES_SHOWN, 'autre changement')} de foyer.")
            for pid, p in pair.items():
                if mine and not any(c["body"] == pid for c in mine):
                    story.append(f"{name(pid)} est resté{'e' if p.get('sex') == 'woman' else ''}.")
        if not story:
            story.append("Les données ne disent pas ce qui les a éloignés.")
        story.append(f"Loin l’un de l’autre trop longtemps, ils se sont séparés à la journée {reading.fmt(r['end'])}.")
    return {"title": title, "span": span, "kids": kids, "end": end, "story": story}


def couple_card_html(d, r, moves=None):
    """A couple's card for the frieze's window: the words of `couple_story`, each child a link to
    its card; an empty, hidden place kept for « Pourquoi ils se sont rencontrés » (not measured yet)."""
    s = couple_story(d, r, moves)
    kids = "".join(
        f'<li><a class=who data-person="{int(k["id"])}" href="#fiche-{int(k["id"])}">{h(reading.person_fr(k["id"]))}</a>'
        f'{" †" if k["dead"] else ""}, {"fils" if k["sex"] == "man" else "fille"}, né{"e" if k["sex"] == "woman" else ""} '
        + (f"l’an {k['an']} du couple" if k["an"] is not None else f"à la journée {reading.fmt(k['day'])}") + "</li>"
        for k in s["kids"])
    story = "".join(f"<p>{h(x)}</p>" for x in s["story"])
    return (f'<h3>{h(s["title"])}</h3><p class=muted>{h(s["span"])}</p>'
            f'<h4>Enfants : {len(s["kids"]) or "aucun"}</h4>' + (f"<ul>{kids}</ul>" if kids else "")
            + f'<h4>Fin : {h(s["end"])}</h4>' + (f'<div class=cplstory>{story}</div>' if story else "")
            + '<section class=cplwhy data-why hidden></section>')


# --- the moves: the flows between campements, and the thread of departures ---------------------

GROUP_TILES = 30   # two homes set the same day within this are one departure (the campement's chain)


def camp_lives(d):
    """Each campement's life: `{id: {"start", "end", "tribe", "counts": {cycle: people}, "num"}}`,
    from its events (born, split or fused into being, died) and the cycles' ends; `num` set later
    by `moves_groups` for those it shows."""
    cmp = d.get("campements") or {}
    yd = reading.year_days(d)
    last = reading.run_days(d) or 0
    ts = reading.tribes(d) or ["A", "B"]
    lives = {}
    for cy in cmp.get("cycles") or []:
        for k in cy.get("camps") or []:
            life = lives.setdefault(k.get("id"), {"start": None, "end": last, "by": [0] * len(ts), "counts": {}})
            life["counts"][cy.get("cycle")] = len(k.get("people") or [])
            life.setdefault("people", {})[cy.get("cycle")] = list(k.get("people") or [])
            life.setdefault("fires", {})[cy.get("cycle")] = k.get("fire")
            for i, n in enumerate(k.get("by_tribe") or []):
                if i < len(life["by"]):
                    life["by"][i] += n
    for e in cmp.get("events") or []:
        kind, day = e.get("kind"), e.get("day") or 0
        other = e.get("other", e.get("new"))
        born = e.get("camp") if kind == "born" else other if kind in ("split", "left_alone") else None
        if born is not None:
            life = lives.setdefault(born, {"start": None, "end": last, "by": [0] * len(ts), "counts": {}})
            if life["start"] is None:
                life["start"] = day
        if kind == "died" and e.get("camp") in lives:
            lives[e.get("camp")]["end"] = day
        if kind == "fused" and other in lives:
            lives[other]["end"] = day
    for life in lives.values():
        if life["start"] is None:
            first = min(life["counts"]) if life["counts"] else 1
            life["start"] = (first - 1) * yd
        life["tribe"] = ts[max(range(len(ts)), key=lambda i: life["by"][i])] if any(life["by"]) else ts[0]
    return lives


BED_TILES = GROUP_TILES   # reading threshold of this tool (not a game figure): a home change shorter than this stays inside one camp, a bed shifted, not a move

MOVE_KINDS = (("alone", "quelques-uns vers un lieu vide"), ("join", "rejoindre des gens déjà installés"),
              ("whole", "le camp entier qui part ensemble"), ("back", "retour à un lieu quitté avant"), ("blind", "sans détail (run plus ancien)"))


def is_bed_shift(c):
    """A home change shorter than BED_TILES: a bed moved inside the same camp."""
    a, b = c.get("from"), c.get("to")
    if not a or not b:
        return False
    return math.hypot(b[0] - a[0], b[1] - a[1]) < BED_TILES


def move_kind(g, before):
    """The kind of a departure: back to a place the first body left before, else joining people
    already there (`joined_people`), else the whole camp together (nobody left behind), else a few
    to an empty place; "blind" when the run did not record those fields."""
    if any(math.hypot((x.get("from") or [0, 0])[0] - g["to"][0], (x.get("from") or [0, 0])[1] - g["to"][1]) < BED_TILES for x in before):
        return "back"
    if not g.get("has_detail"):
        return "blind"
    if g["joined"] > 0:
        return "join"
    if g["left"] == 0:
        return "whole"
    return "alone"


def bed_shifts(d):
    """The beds shifted inside a camp, by tribe letter: `{letter: n}`; None when the run has no home changes."""
    hc = d.get("home_changes")
    if not isinstance(hc, list):
        return None
    ts = reading.tribes(d)
    out = {}
    for c in hc:
        if is_bed_shift(c):
            t = c.get("tribe")
            k = ts[t] if isinstance(t, int) and 0 <= t < len(ts) else t
            out[k] = out.get(k, 0) + 1
    return out


def standing_camps(d, lives, days=(16, 32, 48, 64, 80, 96)):
    """The campements standing at each of `days`, by tribe letter, counting only those that lived
    more than one journée: `({day: {letter: n}}, one_journée_left_out)`. A campement's tribe: the
    one of its people at the cycles' ends, else of the home changes that went to it."""
    ts = reading.tribes(d) or ["A", "B"]
    votes = {}
    for c in d.get("home_changes") or []:
        t = c.get("tribe")
        if c.get("camp_to") is not None and isinstance(t, int) and 0 <= t < len(ts):
            v = votes.setdefault(c["camp_to"], [0] * len(ts))
            v[t] += 1
    real = {}
    short = 0
    for k, life in lives.items():
        if (life["end"] - life["start"]) <= 1:
            short += 1
            continue
        v = life["by"] if any(life["by"]) else votes.get(k)
        real[k] = (life, ts[max(range(len(ts)), key=lambda i: v[i])] if v and any(v) else None)
    run = reading.run_days(d) or 0
    rows = {}
    for day in days:
        if day > run:
            continue
        r = {t: 0 for t in ts}
        for life, t in real.values():
            if life["start"] <= day and (day < life["end"] or life["end"] >= run):
                r[t] = r.get(t, 0) + 1   # t None: no one of this campement is known, so no tribe
        rows[day] = r
    return rows, short


def moves_groups(d):
    """The departures: the homes changed the same day, by one tribe, to homes within GROUP_TILES
    of each other, as `{"day", "cycle", "tribe", "bodies", "from", "to", "dist", "camp_from",
    "camp_to", "new", "end", "end_day"}`. The campements are the ones the game measured at the
    move when the run has them (`camp_from`, `camp_to`), else read from the cycles' ends: the
    campement with a home within 30 m of the place, else the one the mover lived in. The end
    read from the first body's next home change. Also returns the campements' lives, numbered
    1, 2, 3… by birth for those shown."""
    hc = d.get("home_changes")
    if not isinstance(hc, list):
        return None
    hc = [c for c in hc if not is_bed_shift(c)]
    ts = reading.tribes(d)
    yd = reading.year_days(d)
    groups = []
    for c in sorted(hc, key=lambda c: (c.get("day") or 0, c.get("body") or 0)):
        t = c.get("tribe")
        letter = ts[t] if isinstance(t, int) and 0 <= t < len(ts) else t
        to = c.get("to") or [0, 0]
        same = next((g for g in reversed(groups) if g["day"] == c.get("day") and g["tribe"] == letter
                     and abs(g["to"][0] - to[0]) <= GROUP_TILES and abs(g["to"][1] - to[1]) <= GROUP_TILES), None)
        if same is not None:
            same["bodies"].append(c.get("body"))
            same["joined"] = max(same["joined"], c.get("joined_people") or 0)
            same["left"] = None if c.get("left_people") is None or same["left"] is None else max(same["left"], c.get("left_people"))
        else:
            groups.append({"day": c.get("day") or 0, "tribe": letter, "bodies": [c.get("body")], "from": c.get("from") or [0, 0], "to": to,
                           "measured": ("camp_to" in c), "m_from": c.get("camp_from"), "m_to": c.get("camp_to"),
                           "joined": c.get("joined_people") or 0, "left": c.get("left_people"), "has_detail": "joined_people" in c})
    by_body = {}
    for c in sorted(hc, key=lambda c: c.get("day") or 0):
        by_body.setdefault(c.get("body"), []).append(c)
    cmp = d.get("campements") or {}
    snaps = {cy.get("cycle"): cy.get("camps") or [] for cy in cmp.get("cycles") or []}
    lives = camp_lives(d)

    def member(body, cycle):
        return next((k.get("id") for k in snaps.get(cycle) or [] if body in (k.get("people") or [])), None)

    def near(pos, cycle):
        best = None
        for k in snaps.get(cycle) or []:
            for hx, hy in k.get("homes") or []:
                dd = max(abs(hx - pos[0]), abs(hy - pos[1]))
                if dd <= GROUP_TILES and (best is None or dd < best[0]):
                    best = (dd, k.get("id"))
        return best[1] if best else None
    last = reading.run_days(d) or 0
    for g in groups:
        g["cycle"] = max(1, (g["day"] - 1) // yd + 1)
        g["dist"] = round(math.hypot(g["to"][0] - g["from"][0], g["to"][1] - g["from"][1]))
        b, c = g["bodies"][0], g["cycle"]
        if g["measured"]:
            g["camp_from"], g["camp_to"] = g["m_from"], g["m_to"]
        else:
            g["camp_from"] = next((x for x in (near(g["from"], c - 1), member(b, c - 1), near(g["from"], c)) if x is not None), None)
            g["camp_to"] = next((x for x in (near(g["to"], c), member(b, c), near(g["to"], c + 1)) if x is not None), None)
        life = lives.get(g["camp_to"])
        g["new"] = life is not None and life["start"] >= g["day"] - 1 and g["camp_to"] != g["camp_from"]
        g["kind"] = move_kind(g, [x for x in by_body.get(b, []) if (x.get("day") or 0) < g["day"]])
        later = [x for x in by_body.get(b, []) if (x.get("day") or 0) > g["day"]]
        if not later:
            g["end"], g["end_day"] = "stayed", last
        else:
            n = later[0]
            back = math.hypot((n.get("to") or [0, 0])[0] - g["from"][0], (n.get("to") or [0, 0])[1] - g["from"][1]) <= GROUP_TILES
            g["end"], g["end_day"] = ("back" if back else "again"), n.get("day") or 0
    shown = {k for k, life in lives.items() if life["counts"]} | {g[k] for g in groups for k in ("camp_from", "camp_to") if g[k] is not None}
    for n, k in enumerate(sorted((k for k in shown if k in lives), key=lambda k: (lives[k]["start"], k)), 1):
        lives[k]["num"] = n
    for g in groups:
        for k in ("camp_from", "camp_to"):
            g[k + "_n"] = (lives.get(g[k]) or {}).get("num")
    return groups, lives


def camp_tree_html(d, groups, lives):
    """The campements' tree: each campement under the one it split from, like a family's; each
    box its number, its birth and end, its most people, its departures and arrivals. The
    campements shown nowhere else (lived less than a cycle, no departure) are passed over, their
    children hung on the nearest shown one."""
    cmp = d.get("campements") or {}
    parent, fused = {}, {}
    for e in cmp.get("events") or []:
        other = e.get("other", e.get("new"))
        if e.get("kind") in ("split", "left_alone") and other is not None:
            parent.setdefault(other, e.get("camp"))
        if e.get("kind") == "fused" and other is not None:
            fused[other] = e.get("camp")
    shown = {k for k, life in lives.items() if life.get("num")}
    if not shown:
        return ""

    def up(k):
        seen = set()
        k = parent.get(k)
        while k is not None and k not in shown and k not in seen:
            seen.add(k)
            k = parent.get(k)
        return k if k in shown else None
    kids = {}
    roots = []
    for k in sorted(shown, key=lambda k: lives[k]["num"]):
        p = up(k)
        (kids.setdefault(p, []) if p is not None else roots).append(k)
    out_n, in_n = {}, {}
    for g in groups:
        if g["camp_from_n"] is not None and g["camp_from_n"] != g["camp_to_n"]:
            out_n[g["camp_from_n"]] = out_n.get(g["camp_from_n"], 0) + 1
        if g["camp_to_n"] is not None and g["camp_from_n"] != g["camp_to_n"]:
            in_n[g["camp_to_n"]] = in_n.get(g["camp_to_n"], 0) + 1
    yd = reading.year_days(d)
    last = reading.run_days(d) or 0
    cyc = lambda day: max(1, (day - 1) // yd + 1) if day else 1

    born_how = {}
    for e in cmp.get("events") or []:
        other = e.get("other", e.get("new"))
        if e.get("kind") == "born":
            born_how.setdefault(e.get("camp"), ("born", None, e.get("day") or 0))
        elif e.get("kind") in ("split", "left_alone") and other is not None:
            born_how.setdefault(other, (e.get("kind"), e.get("camp"), e.get("day") or 0))
    tw = (d.get("map") or {}).get("tiles") or (d.get("meta") or {}).get("map_tiles")

    def num_of(k):
        return (lives.get(k) or {}).get("num")

    def place(k):
        life = lives[k]
        fires = life.get("fires") or {}
        if not fires:
            return "sa place n’est pas connue (il s’est éteint avant la fin de son premier cycle)."
        c0 = min(fires)
        fx, fy = fires[c0]
        out = f"son feu en ({fmt(fx)}, {fmt(fy)})"
        if tw:
            ns = "nord" if fy < tw[1] / 3 else "sud" if fy > 2 * tw[1] / 3 else ""
            ew = "ouest" if fx < tw[0] / 3 else "est" if fx > 2 * tw[0] / 3 else ""
            out += ", " + ("au centre de la carte" if not ns and not ew else f"dans le {ns}{'-' if ns and ew else ''}{ew} de la carte")
        p = up(k)
        pf = lives[p].get("fires") if p is not None else None
        if pf:
            px, py = pf.get(c0 - 1) or pf.get(c0) or pf[min(pf)]
            dist = math.hypot(fx - px, fy - py)
            sector = int(((math.degrees(math.atan2(fy - py, fx - px)) + 382.5) % 360) // 45)
            out += f" ; à {fmt(round(dist))} m vers {reading.COMPASS[sector]} du campement {lives[p]['num']}, dont il est né"
        moved = [fires[c] for c in sorted(fires)]
        drift = max((math.hypot(a[0] - moved[0][0], a[1] - moved[0][1]) for a in moved), default=0)
        if drift > 30:
            out += f" ; son feu s’est déplacé jusqu’à {fmt(round(drift))} m (il brûle chez le plus ancien)"
        return out + "."

    def how(k):
        life = lives[k]
        kind, src, day = born_how.get(k, (None, None, life["start"]))
        if life["start"] == 0 and kind in (None, "born"):
            text = "un des campements du départ."
        elif kind == "split":
            text = f"né journée {day} en se séparant du campement {num_of(up(k)) or num_of(src) or '?'}."
        elif kind == "left_alone":
            text = f"né journée {day} quand quelqu’un est parti seul du campement {num_of(up(k)) or num_of(src) or '?'}."
        else:
            text = f"né journée {day}, sans campement d’origine."
        came = sorted((g for g in groups if g["camp_to_n"] == life["num"] and g["camp_from_n"] != life["num"]
                       and life["start"] - 1 <= g["day"] <= life["start"] + yd), key=lambda g: g["day"])
        founders = [g for g in came if g["day"] == came[0]["day"]] if came else []
        if founders:
            ids = [b for g in founders for b in g["bodies"]]
            text += f" Fondé journée {founders[0]['day']} par " + ", ".join(reading.person_link(b, str(b)) for b in ids[:12]) + (f" et {len(ids) - 12} autres" if len(ids) > 12 else "")
            frm = sorted({g["camp_from_n"] for g in founders if g["camp_from_n"] is not None})
            text += (", venus du campement " + ", ".join(str(x) for x in frm) if frm else "") + "."
        if life["end"] < last:
            text += f" Éteint journée {life['end']} (cycle {cyc(life['end'])})" + (f", fondu dans le campement {num_of(fused[k])}" if num_of(fused.get(k)) else "") + "."
        return text

    def people(k):
        pc = lives[k].get("people") or {}
        if not pc:
            return "<p class=muted>Aucune fin de cycle ne l’a vu habité.</p>"
        rows = "".join(f'<li><b>cycle {c}</b> ({len(ps)}) : ' + ", ".join(reading.person_link(b, str(b)) for b in ps) + "</li>" for c, ps in sorted(pc.items()))
        return f"<ul class=cpeople>{rows}</ul>"

    def tent(n, state):
        return (f'<svg class="tent {state}" viewBox="0 0 44 38" aria-hidden=true><path d="M22 2 L42 35 H2 Z"/><path class=door d="M22 14 L30 35 H14 Z"/>'
                f'<text x="22" y="32" text-anchor=middle>{n}</text></svg>')

    def node(k):
        life = lives[k]
        n = life["num"]
        peak = max(life["counts"].values()) if life["counts"] else 0
        born = "au départ" if life["start"] == 0 else f"né journée {life['start']} (cycle {cyc(life['start'])})"
        if life["end"] < last:
            end = f"éteint journée {life['end']} (cycle {cyc(life['end'])})" + (f", fondu dans {num_of(fused[k])}" if num_of(fused.get(k)) else "")
        else:
            end = "vivant à la fin"
        size = ("moins d’un cycle" if not peak else "un solitaire" if peak == 1 else f"{peak} habitants au plus")
        moves = " · ".join(x for x in (f"{out_n[n]} départ{'s' if out_n[n] > 1 else ''}" if out_n.get(n) else "",
                                       f"{in_n[n]} arrivée{'s' if in_n[n] > 1 else ''}" if in_n.get(n) else "") if x)
        state = "solo" if peak <= 1 else "alive" if life["end"] >= last else "gone"
        box = (f'<div class="cnode {state}"><button type=button class=chead data-cx="{n}" aria-expanded=false>{tent(n, state)}'
               f'<span>{h(born)} · {h(size)}</span><span class=muted>{h(end)}{" · " + h(moves) if moves else ""}</span></button>'
               f'<button type=button class=cfil data-cn="{n}" aria-pressed=false title="ne montrer que ses départs et arrivées dans le fil">→ fil</button>'
               f'<div class=cmore hidden><p><b>Comment il est né.</b> {how(k)}</p><p><b>Où.</b> {h(place(k))}</p>'
               f'<p><b>Ses habitants</b>, à chaque fin de cycle :</p>{people(k)}'
               '<p class=muted>Plus tard : ses rendements, ses spécialisations.</p></div></div>')
        ch = kids.get(k) or []
        return "<li>" + box + ("<ul>" + "".join(node(c) for c in ch) + "</ul>" if ch else "") + "</li>"
    ts = reading.tribes(d) or ["A", "B"]
    cols = []
    for t in ts:
        mine = [k for k in roots if lives[k]["tribe"] == t]
        if mine:
            cols.append(f'<div><h4>Tribu {h(t)}</h4><ul class=ctree>' + "".join(node(k) for k in mine) + "</ul></div>")
    other = [k for k in roots if lives[k]["tribe"] not in ts]
    if other:
        cols.append('<div><ul class=ctree>' + "".join(node(k) for k in other) + "</ul></div>")
    return '<div class=ctrees>' + "".join(cols) + "</div>"


END_FR = {"stayed": "restés", "back": "revenus", "again": "repartis"}


def moves_html(d):
    """The moves: a count a cycle, the flows between campements, and the thread of departures with
    a small map of the one clicked."""
    got = moves_groups(d)
    if got is None:
        return '<p class=muted>Les changements de foyer ne sont pas mesurés dans ce run (il est plus ancien que cette mesure).</p>'
    groups, lives = got
    shifts = bed_shifts(d) or {}
    head = []
    if any(shifts.values()):
        head.append("<p class=muted>" + " ; ".join(f'tribu {h(t)} : {fmt(n)} couche{"s" if n > 1 else ""} déplacée{"s" if n > 1 else ""} dans le camp'
                                                 for t, n in sorted(shifts.items()) if n) + f' (moins de {BED_TILES} m : ce n’est pas un déménagement, et ils ne sont pas comptés ci-dessous).</p>')
    stand = standing_camps(d, lives)
    standing = ""
    if stand[0]:
        tl = [t for t in (reading.tribes(d) or []) ] or sorted({t for r in stand[0].values() for t in r})
        standing = ('<h3>Les campements qui tiennent en même temps</h3><table class=plain><thead><tr><th>tribu</th>'
                    + "".join(f'<th class=n>journée {x}</th>' for x in stand[0]) + "</tr></thead><tbody>"
                    + "".join(f'<tr><td>{reading.tribe_chip(t)}</td>' + "".join(f'<td class=n>{fmt(r.get(t, 0))}</td>' for r in stand[0].values()) + "</tr>" for t in tl)
                    + f'</tbody></table><p class=caption>Un campement compte s’il a vécu plus d’une journée ; {fmt(stand[1])} campement{"s" if stand[1] > 1 else ""} d’une journée {"sont écartés" if stand[1] > 1 else "est écarté"}.'
                    + ("" if not any(r.get(None) for r in stand[0].values()) else " Les campements dont on ne connaît aucun habitant ne sont dans aucune tribu : " + ", ".join(f'journée {x} : {r[None]}' for x, r in stand[0].items() if r.get(None)) + ".") + '</p>')
    if not groups:
        return "".join(head) + "<p>Personne n’a changé de foyer.</p>" + standing
    yd = reading.year_days(d)
    ncy = max(1, math.ceil((reading.run_days(d) or 1) / yd))
    ts = reading.tribes(d)
    alone = sum(1 for g in groups if len(g["bodies"]) == 1)
    back = sum(1 for g in groups if g["end"] == "back")
    nb = sum(len(g["bodies"]) for g in groups)
    kinds = {}
    for g in groups:
        kinds.setdefault(g["tribe"], {}).setdefault(g["kind"], 0)
        kinds[g["tribe"]][g["kind"]] += 1
    shown = [(k, lab) for k, lab in MOVE_KINDS if k != "blind" or any(k in v for v in kinds.values())]
    kt = ('<table class=plain><thead><tr><th>tribu</th>' + "".join(f'<th class=n>{h(lab)}</th>' for _, lab in shown) + '<th class=n>départs</th></tr></thead><tbody>'
          + "".join(f'<tr><td>{reading.tribe_chip(t)}</td>' + "".join(f'<td class=n>{fmt(v.get(k, 0))}</td>' for k, _ in shown) + f'<td class=n>{fmt(sum(v.values()))}</td></tr>'
                    for t, v in sorted(kinds.items(), key=lambda kv: str(kv[0]))) + '</tbody></table>')
    out = head + [standing, '<h3>Les départs, par sorte</h3>' + kt] + [f'<p><b>{fmt(nb)}</b> adulte{"s" if nb > 1 else ""} {"ont" if nb > 1 else "a"} changé de foyer, en <b>{fmt(len(groups))}</b> départ{"s" if len(groups) > 1 else ""} : '
           f'<b>{fmt(len(groups) - alone)}</b> en groupe, <b>{fmt(alone)}</b> seul{"s" if alone > 1 else ""} ; '
           + ("aucun n’est revenu à l’ancien foyer.</p>" if not back else f'<b>{fmt(back)}</b> {"sont revenus" if back > 1 else "est revenu"} à l’ancien foyer.</p>')]
    # a count a cycle
    counts = [[0, 0, 0] for _ in range(ncy)]
    for g in groups:
        c = min(ncy, g["cycle"]) - 1
        counts[c][0 if len(g["bodies"]) > 1 else 1] += 1
        if g["end"] == "back":
            counts[c][2] += 1
    top = max([max(r) for r in counts] + [1])
    cells = "".join(f'<div class=mvc><b>cycle {i + 1}</b>' + "".join(
        f'<span class=mvb title="{h(lab)} au cycle {i + 1} : {r[j]}"><i style="width:{100 * r[j] / top:.0f}%;background:{col}"></i><em>{r[j]}</em></span>'
        for j, (lab, col) in enumerate((("départs en groupe", "var(--tA)"), ("départs seuls", "#6f6b63"), ("retours", "var(--want)")))) + "</div>"
        for i, r in enumerate(counts))
    out.append(f'<div class=mvcount>{cells}</div><p class=caption><i class=sw style="background:var(--tA)"></i>départs en groupe '
               '<i class=sw style="background:#6f6b63"></i>départs seuls <i class=sw style="background:var(--want)"></i>retours à l’ancien foyer, cycle par cycle.</p>')
    tree = camp_tree_html(d, groups, lives)
    if tree:
        measured = any(g["measured"] for g in groups)
        out.append('<h3>L’arbre des campements</h3>' + tree
                   + '<p class=caption>Chaque campement sous celui dont il est né, numéroté dans l’ordre de sa naissance '
                   '(tente verte : encore habité à la fin ; brune : éteint ou fondu dans un autre ; grise : un solitaire ; « au plus » : compté aux fins de cycle). '
                   'Cliquer un campement : il se déplie (comment il est né, où, ses habitants). « → fil » : le fil ne montre plus que ses départs et arrivées ; encore : tout le fil.'
                   + ('' if measured else ' Ce run est plus ancien que la mesure du campement au départ : les campements d’un départ sont lus aux fins de cycle, d’après les huttes à moins de 30 m.')
                   + '</p>')
    # the thread
    rows = []
    data = []
    for i, g in enumerate(groups):
        frm = str(g["camp_from_n"]) if g["camp_from_n"] is not None else "?"
        to = (f'{g["camp_to_n"]} <span class=muted>(nouveau)</span>' if g["new"] else str(g["camp_to_n"])) if g["camp_to_n"] is not None else "?"
        bs = g["bodies"]
        who = ", ".join(f'<a class=who data-person="{b}" href="#fiche-{b}">{b}</a>' for b in bs[:5]) + (f' <span class=muted>+ {len(bs) - 5}</span>' if len(bs) > 5 else "")
        span = max(0, g["end_day"] - g["day"])
        end = f'{END_FR[g["end"]]}' + (f" après {span} journée{'s' if span > 1 else ''}" if g["end"] != "stayed" else f" jusqu’à la fin ({span} journée{'s' if span > 1 else ''})")
        rows.append(f'<tr data-mv="{i}" data-t="{h(g["tribe"] or "")}" data-c="{g["cycle"]}" data-cf="{g["camp_from_n"] or ""}" data-ct="{g["camp_to_n"] or ""}" tabindex=0><td class=n>{g["day"]}</td><td>{reading.tribe_chip(g["tribe"])}</td>'
                    f'<td>{who}</td><td class=nw>{frm} → {to}</td><td>{fmt(g["dist"])} m vers {reading.COMPASS[int(((math.degrees(math.atan2(g["to"][1] - g["from"][1], g["to"][0] - g["from"][0])) + 382.5) % 360) // 45)]}</td><td class="end {g["end"]}">{h(end)}</td></tr>')
        fires = {}
        for cy in (d.get("campements") or {}).get("cycles") or []:
            if cy.get("cycle") in (g["cycle"] - 1, g["cycle"]):
                fires[str(cy.get("cycle"))] = [[(lives.get(k.get("id")) or {}).get("num") or "", (k.get("fire") or [0, 0])[0], (k.get("fire") or [0, 0])[1], len(k.get("people") or [])] for k in cy.get("camps") or []]
        data.append({"f": g["from"], "t": g["to"], "c": g["cycle"], "b": g["bodies"], "cf": g["camp_from_n"], "ct": g["camp_to_n"],
                     "fires": fires, "day": g["day"], "end": g["end"]})
    seg_t = "".join(f'<button type=button data-mvt="{h(k)}" aria-pressed="{"true" if k == "" else "false"}">{"tous" if k == "" else "tribu " + h(k)}</button>' for k in [""] + ts)
    seg_c = '<select data-mvc aria-label="cycle"><option value="">tous les cycles</option>' + "".join(f'<option value="{c}">cycle {c}</option>' for c in range(1, ncy + 1)) + "</select>"
    m = d.get("map") or {}
    tiles = m.get("tiles") or (d.get("meta") or {}).get("map_tiles") or [0, 0]
    out.append('<h3>Le fil des départs</h3>'
               f'<div class=mvbar><span class=seg role=group aria-label="tribus">{seg_t}</span>{seg_c}</div>'
               '<div class=mvgrid><div class=mvlist><table class=plain><thead><tr><th class=n>journée</th><th></th><th>qui (adultes)</th><th>campement d’où → où</th>'
               f'<th>distance</th><th>la suite</th></tr></thead><tbody>{"".join(rows)}</tbody></table></div>'
               f'<figure class=mvmap data-tiles="{tiles[0]},{tiles[1]}" data-marks=\'{json.dumps([v for v in ((m.get("legend") or {}).get(k) for k in ("camp", "alive", "dead")) if isinstance(v, list)])}\'><svg viewBox="0 0 {max(1, tiles[0])} {max(1, tiles[1])}"></svg>'
               '<figcaption class=muted>Cliquer un départ pour le voir ici : la flèche d’où à où, les campements à la fin du cycle d’avant (gris) '
               'et du cycle du départ (couleur), le fond de la carte.</figcaption></figure></div>'
               '<p class=caption>Un départ : les adultes qui ont changé de foyer le même jour vers des huttes à moins de 30 m les unes des autres '
               '(les enfants suivent sans être comptés). Les numéros des campements sont ceux de « La vie des campements » (« ? » : aucun campement trouvé). « Revenus » : le premier d’entre eux reprend un foyer à moins de 30 m de l’ancien. '
               'Le pourquoi viendra quand le jeu enregistrera le raisonnement de chaque déménagement.</p>'
               f'<script type="application/json" data-mvdata>{json.dumps(data, separators=(",", ":"))}</script>')
    return "".join(out)


MOVES_JS = r"""
(() => {
  const list = document.querySelector('.mvlist'), fig = document.querySelector('.mvmap'), raw = document.querySelector('[data-mvdata]');
  const page = document.querySelector('.runpage');
  if (!list || !fig || !raw || !page) return;
  const D = JSON.parse(raw.textContent), svg = fig.querySelector('svg'), [TW, TH] = fig.dataset.tiles.split(',').map(Number);
  const bar = document.querySelector('.mvbar');
  let T = '', C = '', K = '';
  const trees = document.querySelector('.ctrees');
  function filter() {
    list.querySelectorAll('tr[data-mv]').forEach(r => r.hidden = !!((T && r.dataset.t !== T) || (C && r.dataset.c !== C) || (K && r.dataset.cf !== K && r.dataset.ct !== K)));
    const first = list.querySelector('tr[data-mv]:not([hidden])');
    if (K && first) { list.scrollTop = 0; show(+first.dataset.mv); }
  }
  if (trees) trees.addEventListener('click', e => {
    const x = e.target.closest('[data-cx]');
    if (x && !e.target.closest('[data-person]')) {
      const more = x.parentElement.querySelector('.cmore'), open = more.hidden;
      more.hidden = !open; x.setAttribute('aria-expanded', open); return;
    }
    const b = e.target.closest('[data-cn]'); if (!b) return;
    K = K === b.dataset.cn ? '' : b.dataset.cn;
    trees.querySelectorAll('[data-cn]').forEach(x => x.setAttribute('aria-pressed', x.dataset.cn === K));
    filter();
    if (K) fig.closest('.mvgrid').scrollIntoView({behavior: 'smooth', block: 'start'});
  });
  bar.querySelectorAll('[data-mvt]').forEach(b => b.addEventListener('click', () => {
    T = b.dataset.mvt; bar.querySelectorAll('[data-mvt]').forEach(x => x.setAttribute('aria-pressed', x === b)); filter(); }));
  bar.querySelector('[data-mvc]').addEventListener('change', e => { C = e.target.value; filter(); });
  let bg = '', cur = -1;
  const marks = JSON.parse(fig.dataset.marks || '[]');
  (async () => {
    try {
      const r = await fetch(page.dataset.morceau + '?quoi=fond'); if (!r.ok) return;
      const bmp = await createImageBitmap(await r.blob());
      const c = document.createElement('canvas'); c.width = bmp.width; c.height = bmp.height;
      const g = c.getContext('2d'); g.drawImage(bmp, 0, 0);
      const im = g.getImageData(0, 0, c.width, c.height), p = im.data;
      const mark = i => marks.some(m => p[i] === m[0] && p[i + 1] === m[1] && p[i + 2] === m[2]);
      for (let pass = 0; pass < 2; pass++)
        for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) {
          const i = (y * c.width + x) * 4; if (!mark(i)) continue;
          const j = x > 1 ? i - 8 : y > 1 ? i - c.width * 8 : i + 8;
          p[i] = p[j]; p[i + 1] = p[j + 1]; p[i + 2] = p[j + 2];
        }
      g.putImageData(im, 0, 0); bg = c.toDataURL(); if (cur >= 0) show(cur);
    } catch (e) { /* the map stays without its ground */ }
  })();
  function show(i) {
    const m = D[i]; if (!m) return; cur = i;
    list.querySelectorAll('tr.on').forEach(r => r.classList.remove('on'));
    const row = list.querySelector(`tr[data-mv="${i}"]`); if (row) row.classList.add('on');
    const xs = [m.f[0], m.t[0]], ys = [m.f[1], m.t[1]];
    const pad = Math.max(250, Math.hypot(m.t[0] - m.f[0], m.t[1] - m.f[1]) * .45);
    let x0 = Math.min(...xs) - pad, y0 = Math.min(...ys) - pad, w = Math.max(...xs) - Math.min(...xs) + 2 * pad, hh = Math.max(...ys) - Math.min(...ys) + 2 * pad;
    const side = Math.max(w, hh); x0 -= (side - w) / 2; y0 -= (side - hh) / 2;
    const k = side / 300;
    let g = `<image href="${bg}" x="0" y="0" width="${TW}" height="${TH}" preserveAspectRatio="none" style="image-rendering:pixelated"/>`;
    for (const [cy, fs] of Object.entries(m.fires)) {
      const now = +cy === m.c;
      for (const [id, fx, fy, n] of fs) {
        const hot = id === m.ct || id === m.cf;
        g += `<circle cx="${fx}" cy="${fy}" r="${(now ? 5 : 4) * k * (n > 1 ? 1 : .7)}" fill="${now ? 'var(--old6, #2f6db5)' : '#9a958a'}" fill-opacity="${now ? .9 : .6}" stroke="#fff" stroke-width="${k}"><title>campement ${id}, fin du cycle ${cy} : ${n} personne${n > 1 ? 's' : ''}</title></circle>`;
        if (hot || n > 3) g += `<text x="${fx + 7 * k}" y="${fy + 4 * k}" font-size="${11 * k}" fill="var(--ink)" stroke="var(--surface)" stroke-width="${3 * k}" paint-order="stroke" font-weight="${hot ? 700 : 400}">${id}</text>`;
      }
    }
    const dx = m.t[0] - m.f[0], dy = m.t[1] - m.f[1], L = Math.hypot(dx, dy) || 1, ux = dx / L, uy = dy / L;
    const ex = m.t[0] - ux * 9 * k, ey = m.t[1] - uy * 9 * k;
    g += `<line x1="${m.f[0]}" y1="${m.f[1]}" x2="${ex}" y2="${ey}" stroke="var(--ink)" stroke-width="${3 * k}" stroke-linecap="round"/>`
      + `<path d="M${m.t[0]} ${m.t[1]}L${ex - uy * 6 * k} ${ey + ux * 6 * k}L${ex + uy * 6 * k} ${ey - ux * 6 * k}Z" fill="var(--ink)"/>`
      + `<circle cx="${m.f[0]}" cy="${m.f[1]}" r="${4 * k}" fill="var(--surface)" stroke="var(--ink)" stroke-width="${2 * k}"/>`;
    const sc = 100 / (side / 1000);
    const bar100 = Math.round(side / 4 / 100) * 100 || 100;
    g += `<line x1="${x0 + 12 * k}" x2="${x0 + 12 * k + bar100}" y1="${y0 + side - 12 * k}" y2="${y0 + side - 12 * k}" stroke="var(--ink)" stroke-width="${2.5 * k}"/>`
      + `<text x="${x0 + 12 * k}" y="${y0 + side - 18 * k}" font-size="${11 * k}" fill="var(--ink)" stroke="var(--surface)" stroke-width="${3 * k}" paint-order="stroke">${bar100} m</text>`;
    svg.setAttribute('viewBox', `${x0} ${y0} ${side} ${side}`);
    svg.innerHTML = g;
    fig.querySelector('figcaption').textContent = `Journée ${m.day}, cycle ${m.c} : ${m.b.length} adulte${m.b.length > 1 ? 's' : ''} (${m.b.join(', ')}). `
      + 'Rond blanc : d’où ; flèche : où. Points gris : les campements à la fin du cycle d’avant ; bleus : à la fin du cycle du départ.';
  }
  list.addEventListener('click', e => { if (e.target.closest('[data-person]')) return; const r = e.target.closest('tr[data-mv]'); if (r) show(+r.dataset.mv); });
  list.addEventListener('keydown', e => { if (e.key === 'Enter') { const r = e.target.closest('tr[data-mv]'); if (r) show(+r.dataset.mv); } });
  const first = D.findIndex(m => m.b.length > 1);
  show(first < 0 ? 0 : first);
})();
"""

SECTIONS_CSS = """
.mvcount{display:grid;grid-template-columns:repeat(auto-fit,minmax(8.5em,1fr));gap:.5em;margin:.6em 0 .2em}
.mvc{background:var(--surface);border:1px solid var(--edge);border-radius:8px;padding:.35em .55em;font-size:.82em}
.mvb{display:flex;align-items:center;gap:.4em;margin:.15em 0}.mvb i{display:block;height:.6em;border-radius:3px;min-width:2px}.mvb em{font-style:normal;color:var(--ink2);font-variant-numeric:tabular-nums}
.ctrees{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,26em),1fr));gap:1em;margin:.5em 0}.ctrees h4{margin:.2em 0 .4em}ul.ctree,ul.ctree ul{list-style:none;margin:0;padding:0}ul.ctree ul{margin-left:1.3em;padding-left:1.1em;border-left:3px solid var(--ink2)}ul.ctree li{margin:.35em 0;position:relative}ul.ctree ul>li::before{content:"";position:absolute;left:-1.1em;top:1.45em;width:1em;border-top:3px solid var(--ink2)}ul.ctree ul>li:last-child::after{content:"";position:absolute;left:calc(-1.1em - 3px);top:calc(1.45em + 3px);bottom:-.4em;border-left:3px solid var(--page)}.cnode{display:grid;grid-template-columns:1fr auto;background:var(--surface);border:1px solid var(--edge);border-radius:10px;font-size:.86em}.cnode .chead{display:grid;grid-template-columns:3.4em 1fr;font:inherit;font-weight:400;column-gap:.6em;text-align:left;background:none;border:0;padding:.3em .6em;color:var(--ink);cursor:pointer;border-radius:10px}.cnode .chead:hover{background:var(--zebra)}.cnode .chead>span{grid-column:2}.cnode svg.tent{grid-row:span 2;width:3.4em;height:2.95em;align-self:center}svg.tent path{fill:var(--tc)}svg.tent .door{fill:#0003}svg.tent text{font-size:15px;font-weight:800;fill:#fff;stroke:#0004;stroke-width:.6;paint-order:stroke}svg.tent.alive{--tc:#3d8b4f}svg.tent.gone{--tc:#c4a382}svg.tent.solo{--tc:#8c877d}.cnode:has(.gone) .chead>span{opacity:.75}.cnode .cfil{align-self:center;margin:.3em .5em;font-size:.85em;padding:.15em .55em;border-radius:6px;border:1px solid var(--line);background:var(--surface);color:var(--ink);cursor:pointer}.cnode .cfil[aria-pressed=true]{background:var(--ink);color:var(--page)}.cmore{grid-column:1/-1;border-top:1px solid var(--edge);padding:.2em .9em .5em;font-size:.95em}.cmore p{margin:.45em 0}ul.cpeople{margin:.2em 0;padding-left:1.1em}ul.cpeople li{margin:.15em 0}
.mvbar{display:flex;gap:.8em;align-items:center;flex-wrap:wrap;margin:.4em 0}.mvbar .seg{display:inline-flex;border:1px solid var(--line);border-radius:8px;overflow:hidden}
.mvbar .seg button{border:0;border-radius:0;padding:.2em .7em;font-size:.88em;background:var(--surface);color:var(--ink)}.mvbar .seg button[aria-pressed=true]{background:var(--ink);color:var(--page)}
.mvgrid{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(0,1fr);gap:1em;align-items:start}
@media (max-width:900px){.mvgrid{grid-template-columns:1fr}}
.mvlist{max-height:75vh;overflow:auto;background:var(--surface);border:1px solid var(--edge);border-radius:10px}
.mvlist table.plain{font-size:.84em}.mvlist table.plain td{padding-block:.25em}.mvlist td.nw,.mvlist td.end{white-space:nowrap}.mvlist tr[data-mv]{cursor:pointer}.mvlist tr[data-mv]:hover{background:var(--zebra)}.mvlist tr.on{background:color-mix(in srgb,var(--tA) 16%,var(--surface))}
.mvlist td.end.back{color:var(--want)}.mvlist td.end.stayed{color:var(--good-ink)}
figure.mvmap{position:sticky;top:1em;margin:0;background:var(--surface);border:1px solid var(--edge);border-radius:10px;padding:.5em}
figure.mvmap svg{width:100%;height:auto;display:block;border-radius:6px;background:var(--zebra)}figure.mvmap figcaption{font-size:.85em;margin-top:.4em}
.cplbox{background:var(--surface);border:1px solid var(--edge);border-radius:12px;box-shadow:var(--shadow);padding:.4em .5em;margin:.6em 0}
.cplbar{margin:.1em 0 .3em}.cplbox .seg{display:inline-flex;border:1px solid var(--line);border-radius:8px;overflow:hidden}
.cplbox .seg button{border:0;border-radius:0;padding:.2em .7em;font-size:.88em;background:var(--surface);color:var(--ink)}
.cplbox .seg button[aria-pressed=true]{background:var(--ink);color:var(--page)}
.cplscroll{max-height:70vh;overflow-y:auto}svg.chart.cpl{border-radius:0;box-shadow:none;display:block}
svg.cpl .crow:hover rect{fill-opacity:.8}svg.cpl .pn{cursor:pointer;font-weight:600}svg.cpl .pn:hover{text-decoration:underline}svg.cpl .kid:hover circle{r:5}
.ptree{display:flex;flex-direction:column;gap:.35em;margin:.3em 0 .8em}.ptr{display:flex;gap:.6em;align-items:baseline}
.ptl{flex:0 0 7.5em;font-size:.82em;color:var(--muted);text-align:right}.ptc{display:flex;flex-wrap:wrap;gap:.35em .8em}
.ptp{display:inline-flex;gap:.3em;align-items:baseline;flex-wrap:wrap}
a.pt{padding:.05em .45em;border-radius:6px;border:1px solid var(--edge);border-left:4px solid var(--muted);text-decoration:none;color:var(--ink);font-size:.9em}
a.pt.m{border-left-color:var(--man)}a.pt.w{border-left-color:var(--woman)}a.pt.dead{color:var(--muted)}a.pt:hover{background:var(--zebra)}
.ytiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(9.5em,1fr));gap:.7em;margin:.8em 0 1em}
.yt{background:var(--surface);border:1px solid var(--edge);border-radius:10px;padding:.55em .8em;box-shadow:var(--shadow)}
.yt .k{font-size:.82em;color:var(--ink2);font-weight:600}.yt .v{font-size:1.5em;font-weight:700;font-variant-numeric:tabular-nums}.yt .s{font-size:.78em;color:var(--muted)}
.ystrip{display:flex;flex-direction:column;gap:.35em;margin:.6em 0}.yrow{display:flex;gap:.5em;align-items:center}
.ycells{display:grid;grid-template-columns:repeat(var(--n),minmax(1.6em,1fr));gap:2px;flex:1;overflow-x:auto}
.yc{position:relative;height:2.4em;border-radius:4px;background:color-mix(in srgb,var(--c) calc(var(--a)*100%),var(--surface));
 border:1px solid var(--edge);display:flex;flex-direction:column;align-items:center;justify-content:center;font-size:.72em;cursor:default}
.yc .n{color:var(--ink);font-variant-numeric:tabular-nums}.yc .m{font-size:1.05em;line-height:1;color:var(--ink);font-weight:700}
.yc.hot{border-color:var(--ink);border-width:2px}
details.fold{margin:.9em 0}details.fold>summary{font-weight:600}
ul.facts{list-style:none;padding:0;margin:.3em 0 .6em;max-width:52em}
ul.facts li{padding:.35em 0 .35em .9em;border-left:3px solid var(--edge);margin:.15em 0;line-height:1.4}
ul.facts .fd{font-weight:700;margin-right:.5em;font-variant-numeric:tabular-nums}ul.facts .fd::after{content:" :"}
details.chronall>summary{font-weight:600;margin:.8em 0}
figure.pyrf{margin:1em auto 0;max-width:34em;background:var(--surface);
 border:1px solid var(--edge);border-radius:10px;padding:.6em .8em;box-shadow:var(--shadow)}figure.pyrf figcaption{font-size:.88em;color:var(--ink2);margin-top:.3em}
svg.pyr{width:100%;height:auto}svg.pyr text{font-size:11px;fill:var(--muted)}svg.pyr text.al{fill:var(--ink2)}
svg .hov:hover{fill:var(--ink);fill-opacity:.08}
.fams{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,20em),1fr));gap:.5em;margin-top:.5em}
details.famc{background:var(--surface);border:1px solid var(--edge);border-radius:8px;padding:.4em .7em}details.famc ul{margin:.3em 0;padding-left:1.1em;font-size:.9em}
"""





# --- every walk at once (6 December 2026, « Tous les trajets ») ---------------------------------

def _path_d(flat):
    """`[day, x, y, x, y, …]` → `M x y l dx dy …`, the shortest SVG path text."""
    x, y = flat[1], flat[2]
    out = [f"M{x} {y}l"]
    for i in range(3, len(flat) - 1, 2):
        dx, dy = flat[i] - x, flat[i + 1] - y
        x, y = flat[i], flat[i + 1]
        out.append(f"{dx}" if dx < 0 or len(out) == 1 else f" {dx}")
        out.append(f"{dy}" if dy < 0 else f" {dy}")
    return "".join(out)


def all_walks_svg(d, w):
    """One picture of every walk of the run (`reading.Store.walks_all`): one path a person a
    journée, thin and translucent in its tribe's colour, so that where many walked darkens; the
    camps at the run's end as circles by their people; each home change as a cross. The map's
    picture is drawn under it by `ALL_WALKS_JS` from `/morceau/…?quoi=fond`.
    Returns `(svg text, counts)`."""
    m = d.get("map") or {}
    W, Hh = m.get("tiles") or (d.get("meta") or {}).get("map_tiles") or [0, 0]
    u = w["unit"]
    vw, vh = max(1, round(W / u)), max(1, round(Hh / u))
    ts = reading.tribes(d)
    tribe_of = {str(p.get("id")): p.get("tribe") for p in d.get("people", [])}
    names = {str(p.get("id")): p.get("name") for p in d.get("people", [])}
    groups = {t: [] for t in ts}
    other = []
    lines = 0
    for pid in sorted(w["people"], key=lambda k: int(k) if k.isdigit() else 0):
        t = tribe_of.get(pid)
        days = w["people"][pid]
        lines += len(days)
        title = f"n° {pid}" + (f" ({names[pid]})" if names.get(pid) else "") + (f", tribu {t}" if t else "") + \
            f" : {len(days)} journée{'s' if len(days) > 1 else ''} de marche"
        g = f'<g><title>{h(title)}</title>' + "".join(f'<path d="{_path_d(f)}"/>' for f in days) + "</g>"
        (groups[t] if t in groups else other).append(g)
    walks = "".join(f'<g class="tw-l t{h(t)}" stroke="{reading.tribe_color(t, i)}">{"".join(groups[t])}</g>'
                    for i, t in enumerate(ts))
    if other:
        walks += f'<g class="tw-l" stroke="#888">{"".join(other)}</g>'
    unit = lambda v: round(v / u)  # noqa: E731
    # The camps at the run's end and the home changes.
    camps = []
    last = (d.get("settlements") or [{}])[-1] if d.get("settlements") else {}
    for c in sorted(last.get("groups") or [], key=lambda c: -(c.get("people") or 0)):
        at, n = c.get("at") or [0, 0], c.get("people") or 0
        r = max(vw, vh) * 0.004 * math.sqrt(max(1, n))
        bt = ", ".join(f"{t} {k}" for t, k in zip(ts, c.get("by_tribe") or []) if k)
        camps.append(f'<g><title>{h(f"campement de {n} personne" + ("s" if n > 1 else "") + (f" ({bt})" if bt else "") + " à la fin")}</title>'
                     f'<circle cx="{unit(at[0])}" cy="{unit(at[1])}" r="{r:.0f}"/>'
                     + (f'<text x="{unit(at[0])}" y="{unit(at[1])}">{n}</text>' if n >= 5 else "") + "</g>")
    crosses = []
    k = max(vw, vh) * 0.005
    for c in d.get("home_changes") or []:
        to = c.get("to")
        if not (isinstance(to, list) and len(to) == 2):
            continue
        x, y = unit(to[0]), unit(to[1])
        tip = f"journée {c.get('day')} : n° {c.get('body')} change de foyer"
        crosses.append(f'<g><title>{h(tip)}</title><path d="M{x - k:.0f} {y - k:.0f}L{x + k:.0f} {y + k:.0f}M{x - k:.0f} {y + k:.0f}L{x + k:.0f} {y - k:.0f}"/></g>')
    fs = max(vw, vh) * 0.013
    svg = (f'<svg class=tw-svg viewBox="0 0 {vw} {vh}" preserveAspectRatio="none" role=img aria-label="tous les trajets">'
           f'<g class=tw-walks fill=none stroke-linejoin=round stroke-linecap=round>{walks}</g>'
           f'<g class=tw-moves stroke="#111" fill=none>{"".join(crosses)}</g>'
           f'<g class=tw-camps style="font-size:{fs:.0f}px">{"".join(camps)}</g></svg>')
    return svg, {"lines": lines, "camps": len(camps), "crosses": len(crosses), "size": [vw, vh]}


ALL_WALKS_CSS = """
.tw-box{position:relative;width:min(100%,calc(92vh * var(--ar)));aspect-ratio:var(--ar);background:var(--surface);border:1px solid var(--edge);margin:.6em 0}
.tw-box canvas,.tw-box svg{position:absolute;inset:0;width:100%;height:100%}
.tw-box canvas{opacity:.45;image-rendering:pixelated}
.tw-walks path{stroke-width:1px;stroke-opacity:.14;vector-effect:non-scaling-stroke}
.tw-l>g:hover path{stroke-opacity:.9;stroke-width:2px}
.tw-moves path{stroke-width:1.6px;vector-effect:non-scaling-stroke}
.tw-camps circle{fill:#f2c230;fill-opacity:.85;stroke:#333;stroke-width:1px;vector-effect:non-scaling-stroke}
.tw-camps text{text-anchor:middle;dominant-baseline:central;fill:#222;font-weight:600;pointer-events:none}
.tw-legend{display:flex;flex-wrap:wrap;gap:.4em 1.2em;align-items:center;margin:.4em 0}
.tw-legend label{display:inline-flex;gap:.35em;align-items:center;cursor:pointer}
.tw-legend .sw{display:inline-block;width:1.6em;height:3px;border-radius:2px}
.tw-legend .dot{display:inline-block;width:.9em;height:.9em;border-radius:50%;background:#f2c230;border:1px solid #333}
"""

ALL_WALKS_JS = r"""
(() => {
  const box = document.querySelector('.tw-box'); if (!box) return;
  const svg = box.querySelector('svg');
  document.querySelectorAll('.tw-legend input[data-t]').forEach(c => c.addEventListener('change', () => {
    svg.querySelectorAll('.tw-l.t' + c.dataset.t).forEach(g => { g.style.display = c.checked ? '' : 'none'; });
  }));
  document.querySelectorAll('.tw-legend input[data-g]').forEach(c => c.addEventListener('change', () => {
    svg.querySelector('.' + c.dataset.g).style.display = c.checked ? '' : 'none';
  }));
  // The map under the walks: the vivarium's picture, its dots (camps, living, dead) erased, as on the run page.
  (async () => {
    try {
      const r = await fetch(box.dataset.fond); if (!r.ok) return;
      const bmp = await createImageBitmap(await r.blob());
      const c = document.createElement('canvas'); c.width = bmp.width; c.height = bmp.height;
      const g = c.getContext('2d'); g.drawImage(bmp, 0, 0);
      const im = g.getImageData(0, 0, c.width, c.height), p = im.data, marks = JSON.parse(box.dataset.marks || '[]');
      const mark = i => marks.some(m => p[i] === m[0] && p[i + 1] === m[1] && p[i + 2] === m[2]);
      for (let pass = 0; pass < 2; pass++)
        for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) {
          const i = (y * c.width + x) * 4;
          if (!mark(i)) continue;
          const j = x > 1 ? i - 8 : y > 1 ? i - c.width * 8 : i + 8;
          p[i] = p[j]; p[i + 1] = p[j + 1]; p[i + 2] = p[j + 2];
        }
      g.putImageData(im, 0, 0);
      box.prepend(c);
    } catch (e) { /* the walks stand without the map */ }
  })();
})();
"""
