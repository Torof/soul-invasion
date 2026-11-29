#!/usr/bin/env python3
"""Reads a run's journal (`vivarium --journal FILE`).

    journal.py FILE person N [--from DAY] [--to DAY] [--all]
        the story of one person, a line per thing that happened to it
    journal.py FILE trials
        every person that put food in a hollow, and how its trial ended
    journal.py FILE gestures [--top N]
        the gestures of the hands by kind: in a trial of the hands or not,
        with something coming of them, leading to food put in a hollow or
        to nothing; the deeds seen and kept, the bark lifted, the trees
        felled; the things laid at the feet to free the hands and what
        became of them; the deeds "not as told"; the trials kept by their
        one verdict; the people who worked most; what the kept trials did
        afterwards
    journal.py FILE objectives [--person N] [--from DAY] [--to DAY]
        the objective slot (D60). For the run: where the means come from
        (reflex, written by us, kept deed, trial...), the objectives by
        root, how they end and what they cost, their levels by person,
        the felt things left unanswered (how many person-days, and the
        same ones several days in a row), the holes of the trace, the
        rare ones. With --person: the readable tree of one person's
        objectives over the span
    journal.py RUN.json water [OTHER.json ...]
        water (D57, amended 29 November 2026), read from the `water` block
        of a run's JSON, not from a journal: the trips to drink a
        person-journée by age band with their game minutes and metres,
        the drinks by source, the hollows filled, the litres, the stale
        water and the gut, the camps' distance to water, thirst lived as
        a problem (lived, tried, kept or not and why, the keepers' trips
        before and after). Several runs are
        set side by side (a run without water held in a hollow reads the
        same: its trips, bank drinks and distances are counted too).
    journal.py FILE water
        on a journal: who filled a hollow, who drank from one, the water
        lost, in order
    journal.py RUN.json judge [OTHER.json ...]
        the judge of the trials from a problem (D57, amended 29 November
        2026), read from `problems.judge` and `problems.kinds` of a run's
        JSON: by kind, the trials begun, kept, given up, and of the kept
        ones the true answers (the deed the written way names, or its
        chain) and the superstitions, the keeps from a tale; by tribe, the
        journées from the first problem lived to the first true keep; the
        deeds kept done again and what the superstitions cost; with one
        run, what each kept trial kept. Several runs side by side (the
        written way and the judge on the outcome)

The story leaves out the news of every evening (told, heard, company)
unless --all is given. Kept small on purpose: one reader, improved as
questions come, instead of a new script per question.
"""
import json
import re
import sys
from collections import Counter, defaultdict
from functools import reduce

QUIET = (
    "Told", "Heard", "Company", "SawHearth", "Dispelled", "Learning", "Habit",
    "Objective", "Unanswered",
)
BODY = re.compile(r"BodyId\((\d+)\)")


def lines(path, wanted=None):
    """The journal's lines, parsed; `wanted` filters on raw text first."""
    with open(path, encoding="utf-8") as file:
        for raw in file:
            if wanted and not any(w in raw for w in wanted):
                continue
            line = json.loads(raw)
            if line["k"] != "end":
                yield line


def short(line):
    """One line of the journal as a short text."""
    what = line["w"]
    if line["k"] == "news":
        return what
    if line["k"] == "carry":
        things = ", ".join(m for _, m in what["things"]) or "nothing"
        return (
            f"  carries {what['food_g']} g of food, {what['stowed_g']} g of it in a "
            f"hollow, arms hold {what['arms_g']} g; on it: {things}"
        )
    kind = what.pop("type")
    what.pop("body", None)
    return kind + " " + " ".join(f"{k}={v}" for k, v in what.items() if v is not None)


def person(path, who, first, last, everything):
    """The story of `who` between two days."""
    for line in lines(path, (f'"b":{who},',)):
        if line["b"] != who or not first <= line["d"] <= last:
            continue
        text = short(line)
        if not everything and line["k"] == "news" and text.startswith(QUIET):
            continue
        if not everything and "step: Lived" in text:
            continue
        print(f"d{line['d']:>3} t{line['t']:>7}  {text}")


def trials(path):
    """Who put food in a hollow, and what came of its trial."""
    wanted = ("put_in", '"carry"', "Tried", "body_died", "step: Began", "step: Abandoned")
    # Food is what a gathering gives; a stone put in a hollow is no answer.
    food = {l["w"]["gives"] for l in lines(path, ("work_stopped",)) if l["k"] == "event"}
    story = defaultdict(list)
    others = Counter()
    for line in lines(path, wanted):
        what, body = line["w"], line["b"]
        if line["k"] == "carry":
            story[body].append((line["t"], line["d"], "stop", what))
        elif line["k"] == "event":
            if what["type"] == "body_died":
                story[body].append((line["t"], line["d"], "died", None))
            elif what.get("gesture") == "put_in" and what.get("gave") is not None:
                if what["on"] in food:
                    story[body].append((line["t"], line["d"], "put", what["on"]))
                else:
                    others[what["on"]] += 1
        elif what.startswith("Tried") and "way: Hands" in what:
            story[body].append((line["t"], line["d"], "kept" if "kept: true" in what else "not", None))
        elif "kind: 0, step: Abandoned" in what:
            story[body].append((line["t"], line["d"], "given up", None))
        elif "step: Began" in what:
            story[body].append((line["t"], line["d"], "began", None))
    ends, why = Counter(), Counter()
    for body, steps in sorted(story.items()):
        puts = [s for s in steps if s[2] == "put"]
        if not puts:
            continue
        start = puts[0][0]
        end = next((s for s in steps if s[0] >= start and s[2] in ("kept", "not", "died")), None)
        name = end[2] if end else "run ended"
        ends[name] += 1
        stops = [s[3] for s in steps if s[2] == "stop" and s[0] > start and (not end or s[0] <= end[0])]
        full = [s for s in stops if s["food_g"] >= s["arms_g"]]
        with_hollow = [s for s in full if len(s["things"]) > 0]
        # A trial heard at the fire is judged by the days, not by its
        # problem: what served stays known whatever that judge says.
        own = end is not None and any(s[2] == "given up" and s[0] == end[0] for s in steps)
        stowed = [s for s in full if s["stowed_g"] > 0]
        beyond = [s for s in full if s["food_g"] > s["arms_g"]]
        if name == "not":
            if not full:
                why["no full stop before the verdict"] += 1
            elif not with_hollow:
                why["full stops, nothing on it but food"] += 1
            elif not stowed:
                why["full stops with a thing on it, nothing put in"] += 1
            elif not beyond:
                why["food in a hollow, never beyond the arms"] += 1
            elif own:
                why["beyond the arms, yet given up by its problem"] += 1
            else:
                why["beyond the arms, judged by the days (the deed stays known)"] += 1
        print(
            f"person {body:>3}: put-in day {puts[0][1]:>3}, {name:<9} "
            f"day {end[1] if end else '-':>3} | full stops {len(full)}, with a thing "
            f"{len(with_hollow)}, food in a hollow {len(stowed)}, beyond the arms {len(beyond)}"
        )
    print("\nput in a hollow, not food:", dict(others))
    print("ends:", dict(ends))
    print("not kept, why:", dict(why))


def gestures(path, top):
    """The work of the hands: what belonged to a trial, what led to food."""
    wanted = (
        '"gestured"', "tree_fell", "bark_lifted", "Trying {", "way: Hands", "Untried", '"carry"',
        "step: Began", "work_stopped", "DeedSeen", "DeedKept", "NotAsTold", "Laid",
        "TaleKnown", "TakenUpAgain", "Skipped",
    )
    # A known result is not tried again (28 November 2026, third round):
    # the tales that opened no trial because the listener knew what every
    # deed of them gives, the gestures set aside at a draw for the same
    # reason, the rare takings up again, and what each person remembers
    # having seen give a thing without keeping it.
    known = Counter()
    saw, keeps = defaultdict(set), defaultdict(set)
    deed_of = re.compile(r"deed: (Deed \{[^}]*\})")
    known_of = re.compile(r"known: (\d+)")
    # Free hands and "not as told" (28 November 2026): the things laid at
    # the feet for a gesture and what became of them; the deeds done for
    # what they give on a thing that did not give it.
    laid, amiss = Counter(), Counter()
    lifted, seen, kept_own, kept_left = [0], Counter(), Counter(), Counter()
    spans = defaultdict(list)  # body -> [start, end, from a problem, kept, on a tale]
    done, days, felled, short_cut = [], set(), Counter(), [0]
    food, stops = set(), defaultdict(list)
    for line in lines(path, wanted):
        what, body, tick = line["w"], line["b"], line["t"]
        if line["k"] == "carry":
            stops[body].append((tick, what))
        elif line["k"] == "event":
            days.add((body, line["d"]))
            if what["type"] == "gestured":
                done.append((tick, line["d"], body, what))
            elif what["type"] == "tree_fell":
                felled[body] += 1
            elif what["type"] == "bark_lifted":
                lifted[0] += 1
            elif what["type"] == "work_stopped":
                food.add(what["gives"])
        elif what.startswith("NotAsTold"):
            amiss[body] += 1
        elif what.startswith("TaleKnown"):
            known["tales"] += 1
        elif what.startswith("TakenUpAgain"):
            known["again, heard" if "heard: true" in what else "again, drawn"] += 1
        elif what.startswith("Skipped"):
            found = known_of.search(what)
            known["set aside"] += int(found.group(1)) if found else 0
        elif what.startswith("Laid"):
            name = what.split(" ", 1)[0]
            if name == "LaidBack" and "late: true" in what:
                laid["LaidBack, late"] += 1
            if name == "LaidLost":
                name = "LaidLost, gone" if "by: None" in what else "LaidLost, by another"
            laid[name] += 1
        elif what.startswith("DeedSeen"):
            seen[body] += 1
            saw[body].add(deed_of.search(what).group(1))
        elif what.startswith("DeedKept"):
            (kept_own if "own: true" in what else kept_left)[body] += 1
            keeps[body].add(deed_of.search(what).group(1))
        elif what.startswith("Trying"):
            # One trial at a time: another begun cuts short the one under
            # way (a move followed), unjudged.
            if spans[body] and spans[body][-1][1] is None:
                spans[body][-1][1] = tick
                short_cut[0] += 1
            if "way: Hands" in what:
                spans[body].append([tick, None, False, False, "heard: true" in what])
        elif "step: Began" in what and spans[body] and spans[body][-1][0] == tick:
            spans[body][-1][2] = True
        elif what.startswith(("Tried", "Untried")) and spans[body] and spans[body][-1][1] is None:
            if what.startswith("Untried") or "way: Hands" in what:
                spans[body][-1][1] = tick
                spans[body][-1][3] = "kept: true" in what

    def trial_of(body, tick):
        for span in spans[body]:
            if span[0] <= tick <= (span[1] if span[1] is not None else 10**12):
                return span
        return None

    # What led to food in a hollow, read backwards: a hollow food was put
    # in, the thing folded into it, the tool that cut it, the blow that
    # gave the tool.
    useful, led = set(), set()
    for i in range(len(done) - 1, -1, -1):
        what = done[i][3]
        if what["gave"] is None:
            continue
        if what["gesture"] == "put_in" and what["on"] in food:
            useful.add(what["into"])
            led.add(i)
        elif what["gave"] in useful:
            led.add(i)
            useful.add(what["item"])
            if what["into"] is not None:
                useful.add(what["into"])
    used = set()  # the things a later gesture was done on, with or in
    reused = set()
    for i in range(len(done) - 1, -1, -1):
        what = done[i][3]
        if what["gave"] is not None and what["gave"] in used and what["gesture"] not in ("put_in", "take_out"):
            reused.add(i)
        used.add(what["item"])
        if what["into"] is not None:
            used.add(what["into"])
    rows = defaultdict(Counter)
    by_trial = defaultdict(Counter)
    people = defaultdict(Counter)
    per_day = Counter()
    cut_in = defaultdict(set)  # body -> its trials in which it cut
    for i, (tick, day, body, what) in enumerate(done):
        name = what["gesture"]
        if name == "cut":
            name += " " + (what.get("part") or "trunk")
        if name == "put_in":
            name += " food" if what["on"] in food else " other"
        span = trial_of(body, tick)
        row = rows[name]
        row["done"] += 1
        row["gave"] += what["gave"] is not None
        row["in a trial"] += span is not None
        row["trial of a problem"] += span is not None and span[2]
        row["led to food"] += i in led
        row["in a trial, led"] += span is not None and i in led
        row["product used"] += i in reused
        if span is not None:
            kind = ("problem" if span[2] else "no problem") + (", on a tale" if span[4] else ", drawn")
            by_trial[kind]["gestures"] += 1
            by_trial[kind]["led to food"] += i in led
            by_trial[kind]["trunk cuts"] += name == "cut trunk"
        mine = people[body]
        mine["gestures"] += 1
        mine["in a trial"] += span is not None
        mine["led to food"] += i in led
        mine[what["gesture"]] += 1
        if what["gesture"] == "cut":
            per_day[(body, day)] += 1
            if span is not None:
                cut_in[body].add(span[0])
    heads = ("done", "gave", "in a trial", "trial of a problem", "led to food", "in a trial, led", "product used")
    print("gesture".ljust(14) + "".join(h.rjust(19) for h in heads))
    total = Counter()
    for name, row in sorted(rows.items()):
        total.update(row)
        print(name.ljust(14) + "".join(str(row[h]).rjust(19) for h in heads))
    print("all".ljust(14) + "".join(str(total[h]).rjust(19) for h in heads))
    inside, outside = total["in a trial"], total["done"] - total["in a trial"]
    led_in, led_out = total["in a trial, led"], total["led to food"] - total["in a trial, led"]
    share = lambda part, whole: f"{100 * part // whole} %" if whole else "-"
    print(
        f"\nin a trial of the hands: {inside} gestures, {led_in} led to food ({share(led_in, inside)}); "
        f"outside: {outside} gestures, {led_out} led to food ({share(led_out, outside)})"
    )
    print(
        f"deeds seen give a thing in a trial (each once a trial): {sum(seen.values())} by {len(seen)} people; "
        f"deeds kept: {sum(kept_own.values()) + sum(kept_left.values())} "
        f"(of a kept trial {sum(kept_own.values())} by {len(kept_own)} people, "
        f"left by a trial not kept {sum(kept_left.values())} by {len(kept_left)} people)"
    )
    print(f"bark pieces lifted: {lifted[0]}; trees felled: {sum(felled.values())} by {len(felled)} people")
    print(
        f"free hands: {laid['Laid']} things laid at the feet for a gesture, "
        f"{laid['LaidBack']} taken up again ({laid['LaidBack, late']} after going out of the hands' sight), "
        f"{laid['LaidLeft']} left behind, {laid['LaidLost, by another']} taken by another, "
        f"{laid['LaidLost, gone']} gone where they lay, {laid['LaidLetBe']} let be"
    )
    print(
        f"not as told (a deed done for what it gives, on a thing that did not give it): "
        f"{sum(amiss.values())} by {len(amiss)} people"
    )
    held = sorted(len(saw[body] - keeps[body]) for body in saw)
    print(
        f"known results: {known['tales']} tales opened no trial (every deed known to the listener), "
        f"{known['set aside']} gestures set aside at draws as giving a thing that brought nothing, "
        f"taken up again by the rare chance: {known['again, heard']} heard, {known['again, drawn']} drawn"
    )
    print(
        f"results remembered (deeds seen give a thing and not kept, by person, over the run; "
        f"those that gave nothing are in the run's JSON, hands.work.known_results.memory): "
        f"median {held[(len(held) - 1) // 2] if held else 0}, max {held[-1] if held else 0}, "
        f"{6 * (held[-1] if held else 0)} bytes at most"
    )
    print(f"\npeople with a gesture: {len(people)}; person-journées seen in the events: {len(days)}")
    trials = [s for body in spans for s in spans[body]]
    lengths = sorted((s[1] - s[0]) for s in trials if s[1] is not None)
    print(
        f"trials of the hands: {len(trials)}, of a problem {sum(s[2] for s in trials)}, "
        f"kept {sum(s[3] for s in trials)}, cut short by another trial {short_cut[0]}, "
        f"under way at the end {sum(s[1] is None for s in trials)}; "
        f"length in ticks median {lengths[len(lengths) // 2] if lengths else 0}, "
        f"longest {lengths[-1] if lengths else 0}"
    )
    for kind in sorted(by_trial):
        n = sum(1 for t in trials if ("problem" if t[2] else "no problem") + (", on a tale" if t[4] else ", drawn") == kind)
        kept = sum(1 for t in trials if t[3] and ("problem" if t[2] else "no problem") + (", on a tale" if t[4] else ", drawn") == kind)
        print(f"  trials {kind}: {n} begun, {kept} kept, " + ", ".join(f"{k} {v}" for k, v in sorted(by_trial[kind].items())))
    beyond = sum(max(0, n - 4) for n in per_day.values())
    print(
        f"cuts beyond four in a person's journée (a trial draws four gestures a journée at most; "
        f"the rest is a deed done again): {beyond} of {sum(per_day.values())}; "
        f"people who cut in three trials or more: {sum(len(t) >= 3 for t in cut_in.values())}"
    )
    print(f"\nthe {top} who worked most (trees felled; most cuts in one journée):")
    for body, mine in sorted(people.items(), key=lambda p: -p[1]["gestures"])[:top]:
        most = max((n for (b, _), n in per_day.items() if b == body), default=0)
        print(
            f"person {body:>3}: {mine['gestures']:>5} gestures, {mine['in a trial']:>5} in a trial, "
            f"{mine['led to food']:>4} led to food | cut {mine['cut']:>4} strike {mine['strike']:>4} "
            f"put_in {mine['put_in']:>4} fold {mine['fold']:>3} | felled {felled[body]:>3}, "
            f"most cuts a journée {most}, trials {len(spans[body])}, with cuts {len(cut_in[body])}"
        )
    print("\nafter a kept trial of the hands: the full stops, and those with food in a hollow")
    for body in sorted(spans):
        kept = [s[1] for s in spans[body] if s[3]]
        if not kept:
            continue
        after = [w for t, w in stops[body] if t > kept[0] and w["food_g"] >= w["arms_g"]]
        stowed = sum(w["stowed_g"] > 0 for w in after)
        puts = sum(1 for t, _, b, w in done if b == body and t > kept[0] and w["gesture"] == "put_in" and w["on"] in food and w["gave"] is not None)
        again = sum(1 for s in spans[body] if s[0] > kept[0])
        print(f"person {body:>3}: kept at tick {kept[0]:>8}, full stops after {len(after):>4}, with food in a hollow {stowed:>4}, food put-ins {puts:>4}, trials begun after {again}")


# What each means of the cascade reads as (`Means` in
# server/sim/src/brain/objective.rs); a name not listed is shown as it is.
MEANS = {
    "DrinkHere": "drinks at the water",
    "ToSeenWater": "walks to water in sight",
    "ToKnownWater": "walks to the nearest water it knows",
    "CampForWater": "walks back to its camp for the way to water",
    "LookForWater": "walks on and looks for water",
    "BehindOwn": "walks behind one of its own seen walking away",
    "ToRememberedWater": "walks to a place where its thirst ceased",
    "ToStartWater": "walks to the water of its starting memory",
    "FeedYoung": "hands it the food it holds",
    "ToFeedYoung": "walks to it, or to the reserve for it",
    "PutDown": "puts down at the hearth's reserve",
    "EatAtHearth": "eats at the hearth's reserve",
    "EatCarried": "eats what it carries",
    "EatSeen": "eats food lying beside it",
    "ToFoodSeen": "walks to food seen lying",
    "GatherHungry": "goes to gather where its reckoning says",
    "LookForFood": "walks on and looks for food",
    "SearchKin": "looks for the absent one",
    "HandsProblem": "a gesture of a trial begun from a problem",
    "HandsTrial": "a gesture of a trial of its hands",
    "HandsKept": "a deed its hands keep",
    "Move": "walks to its new home",
    "Group": "its turn in the day's group",
    "LookOut": "goes to look at the country",
    "GatherStore": "gathers for its store and its hearth",
    "TripOn": "goes on looking farther",
    "StayOut": "stays out where it stands",
    "Sleep": "lies down for the night",
    "GoHome": "walks home",
    "FellAsleep": "falls asleep where it stands",
    "Unlabelled": "A DECISION NO BRANCH NAMED (a hole in the trace)",
}
WANTS = {
    "Cease": "that it cease",
    "Have(Food)": "food on it",
    "Have(HearthFood)": "food at the hearth's reserve",
    "Have(Made)": "what a deed gives",
    "BeAt(Camp)": "to be at its camp",
    "BeAt(Bed)": "to lie down for the night",
    "BeAt(NewHome)": "to be at its new home",
    "BeAt(GroupPlace)": "to be where its group goes",
    "BeAt(Farther)": "to see farther",
    "BeAt(Here)": "to stay where it is",
    "BeAt(Unnamed)": "?",
}
ROOTS = {
    "Thirst": "thirst", "Hunger": "hunger", "Fatigue": "fatigue",
    "YoungHungry": "a young one seen hungry", "KinAbsent": "a close one absent",
    "Refusal": "a refusal lived", "NoneFound": "no felt thing found",
}
SOURCES = {
    "Reflex": "reflex", "Written": "written by us", "KeptDeed": "kept deed",
    "Seen": "seen", "Heard": "heard", "Trial": "trial", "Belief": "belief",
    "OwnMemory": "own memory", "StartingMemory": "starting memory",
}
ENDS = {
    "Ceased": "root ceased", "Cost": "given up by cost",
    "Replaced": "replaced by something more pressing", "Refused": "refused by the world",
    "Dropped": "let go by the written cascade", "Reached": "reached",
}
OBJECTIVE = re.compile(r"Objective \{ body: BodyId\((\d+)\), id: (\d+), step: (\w+)(?: \{ (.*?) \})?, at: (\d+) \}")
UNANSWERED = re.compile(
    r"Unanswered \{ body: BodyId\((\d+)\), day: (\d+), thirst: (\w+), hunger: (\w+), cold: (\w+)"
)
FIELD = re.compile(r"(\w+): ((?:\w+\([^)]*\))|\w+)")


def hours(minutes):
    """Game minutes as hours and minutes."""
    return f"{minutes // 60} h {minutes % 60:02}" if minutes >= 60 else f"{minutes} min"


def table(title, counts, names=None, total=None):
    """A table of counts, the largest first, with their share."""
    total = total if total is not None else sum(counts.values())
    print(f"\n{title}")
    for key, n in sorted(counts.items(), key=lambda kv: -kv[1]):
        name = (names or {}).get(key, key)
        print(f"  {n:>8}  {100 * n / max(total, 1):5.1f} %  {name}")
    if not counts:
        print("         none")


def objectives(path, who, first, last):
    """The objective slot: a person's tree, or the run's tables."""
    per_day = 0
    with open(path, "rb") as file:
        file.seek(max(0, file.seek(0, 2) - 400))
        tail = file.read().decode("utf-8", "replace").strip().splitlines()
        if tail and '"k":"end"' in tail[-1]:
            per_day = json.loads(tail[-1]).get("ticks_per_day", 0)

    def when(day, tick):
        # The tick is the step's own; its line may come later (a body
        # fallen asleep is noticed at its next thought).
        if not per_day:
            return f"day {day:>3} t{tick}"
        minute = (tick % per_day) * 1440 // per_day
        return f"day {tick // per_day + 1:>3} {minute // 60:02}:{minute % 60:02}"

    lives = {}  # (body, id) -> the objective's story
    order = []
    borne = defaultdict(lambda: defaultdict(list))  # feeling -> body -> days
    tried, born_dead = Counter(), Counter()
    wanted = ("Objective {", "Unanswered {", "Tried {", "body_born", "body_died")
    for line in lines(path, wanted):
        what = line["w"]
        if line["k"] == "event":
            born_dead[what["type"]] += first <= line["d"] <= last
            continue
        if line["k"] != "news":
            continue
        if what.startswith("Tried"):
            tried["kept" if "kept: true" in what else "not kept"] += first <= line["d"] <= last
            continue
        if found := UNANSWERED.match(what):
            body, day = int(found[1]), int(found[2]) + 1
            if first <= day <= last and (who is None or body == who):
                for felt, yes in zip(("thirst", "hunger", "cold"), found.groups()[2:]):
                    if yes == "true":
                        borne[felt][body].append(day)
            continue
        found = OBJECTIVE.match(what)
        if not found or (who is not None and int(found[1]) != who):
            continue
        body, number, step, at = int(found[1]), int(found[2]), found[3], int(found[5])
        fields = dict(FIELD.findall(found[4] or ""))
        key = (body, number)
        if step == "Born":
            lives[key] = {
                "body": body, "id": number, "at": at, "fields": fields,
                "day": at // per_day + 1 if per_day else line["d"],
                "means": [(fields["means"], fields["source"])], "interrupted": 0,
                "resumed": 0, "end": None, "cost": None, "end_day": None,
                "parent": None if fields["parent"] == "None" else int(fields["parent"][5:-1]),
            }
            order.append(key)
            continue
        life = lives.get(key)
        if life is None:
            continue
        if step == "Means":
            life["means"].append((fields["means"], fields["source"]))
        elif step == "Resumed":
            life["resumed"] += 1
        elif step == "Interrupted":
            life["interrupted"] += 1
        elif step == "Ended":
            life["end"], life["cost"] = fields["how"], int(fields["cost_minutes"])
            life["end_day"], life["end_at"] = line["d"], at
    span = [lives[k] for k in order if first <= lives[k]["day"] <= last]
    levels = {}
    for life in span:
        parent = lives.get((life["body"], life["parent"])) if life["parent"] is not None else None
        life["level"] = (parent or {}).get("level", 0) + 1
    if who is not None:
        print(f"person {who}: {len(span)} objectives born from day {first} to day {min(last, 10**6)}")
        for life in span:
            f = life["fields"]
            whom = "" if f["whom"] == f"BodyId({who})" else f", for {f['whom'][7:-1]}"
            steps, seen = [], None
            for means, source in life["means"]:
                if (means, source) != seen:
                    steps.append(f"{MEANS.get(means, means)} [{SOURCES.get(source, source)}]")
                seen = (means, source)
            if len(steps) > 6:
                steps = steps[:3] + [f"... {len(steps) - 5} more ..."] + steps[-2:]
            waits = f" Set to wait {life['interrupted']} times." if life["interrupted"] else ""
            end = (
                f"End: {ENDS.get(life['end'], life['end'])}, {when(life['end_day'], life['end_at'])}. Cost: {hours(life['cost'])}."
                if life["end"]
                else "Still open."
            )
            pad = "    " * (life["level"] - 1)
            print(
                f"{pad}{when(life['day'], life['at'])} — {ROOTS.get(f['root'], f['root'])}: "
                f"{WANTS.get(f['want'], f['want'])}{whom} -> " + " -> ".join(steps) + f".{waits} {end}"
            )
        for felt, days in borne.items():
            print(f"left unanswered, {felt}: days {', '.join(map(str, days[who]))}")
        return
    sources, means, roots, ends, cost = Counter(), Counter(), Counter(), Counter(), Counter()
    deepest, by_level = Counter(), Counter()
    chains = defaultdict(set)
    for life in span:
        f = life["fields"]
        roots[f["root"]] += 1
        by_level[life["level"]] += 1
        deepest[life["body"]] = max(deepest[life["body"]], life["level"])
        for name, source in life["means"]:
            sources[source] += 1
            means[f"{MEANS.get(name, name)} [{SOURCES.get(source, source)}]"] += 1
        ends[life["end"] or "open"] += 1
        cost[life["end"] or "open"] += life["cost"] or 0
        steps = tuple(dict.fromkeys(m for m, _ in life["means"]))
        chains[(f["root"], f["want"], steps)].add(life["body"])
    people = len({life["body"] for life in span})
    print(f"{len(span)} objectives born from day {first} to day {min(last, 10**6)}, {people} people")
    table("Where the means come from (each means taken)", sources, SOURCES)
    ours = sources["Reflex"] + sources["Written"]
    print(f"  reflex or written by us: {100 * ours / max(sum(sources.values()), 1):.1f} % (the figure to bring down)")
    table("The means taken", means)
    table("Objectives by root", roots, ROOTS)
    print("\nHow they end (count, mean cost)")
    for how, n in sorted(ends.items(), key=lambda kv: -kv[1]):
        print(f"  {n:>8}  {ENDS.get(how, 'still open')}, {hours(cost[how] // max(n, 1))}")
    print("\nLevels (an objective set to serve another is one level deeper)")
    for level, n in sorted(by_level.items()):
        print(f"  level {level}: {n} objectives")
    spread = Counter(deepest.values())
    print("  deepest level by person: " + ", ".join(f"{n} people at {l}" for l, n in sorted(spread.items())))
    print("\nFelt things left unanswered (awake and after something else; the cold, always)")
    for felt in ("thirst", "hunger", "cold"):
        rows = borne[felt]
        days = sum(len(d) for d in rows.values())
        again, longest, stuck = 0, 0, []
        for body, ds in rows.items():
            run = best = 1 if ds else 0
            for a, b in zip(ds, ds[1:]):
                run = run + 1 if b == a + 1 else 1
                again += b == a + 1
                best = max(best, run)
            longest = max(longest, best)
            if best >= 3:
                stuck.append((best, body))
        worst = ", ".join(f"{b} ({n} days)" for n, b in sorted(stuck, reverse=True)[:8])
        print(
            f"  {felt:<7} {days:>6} person-days, {len(rows)} people; the same the day after: {again}; "
            f"longest row: {longest} days" + (f"; three days or more in a row: {worst}" if worst else "")
        )
    print(
        f"\nBeside them, to read 'calm because satisfied, or stuck': trials judged {sum(tried.values())} "
        f"(kept {tried['kept']}), births {born_dead['body_born']}, deaths {born_dead['body_died']}.\n"
        "  few unanswered, nothing new kept: the plateau, they are satisfied; many, and new things kept:\n"
        "  adapting; many, trials but nothing kept: stuck by the world; many, no trial: stuck by the\n"
        "  brain; many and the population falls: too hard, too fast."
    )
    holes = sum(n for key, n in means.items() if key.startswith(MEANS["Unlabelled"]))
    print(f"\nHoles in the trace (a decision no branch named): {holes}")
    rare = sorted((len(b), k) for k, b in chains.items() if len(b) < 3)
    print(f"\nRare ones: {len(rare)} suites (root, want, means in order) held by fewer than three people")
    for n, (root, want, steps) in rare[:20]:
        who_has = ", ".join(map(str, sorted(chains[(root, want, steps)])))
        print(f"  {ROOTS.get(root, root)}: {WANTS.get(want, want)} -> " + " -> ".join(MEANS.get(s, s) for s in steps) + f"  (person {who_has})")


def water_story(path):
    """The fills, the drinks from a hollow and the water lost of a journal."""
    kinds = ("water_filled", "drank_from", "water_lost", "water_stale")
    n = Counter()
    for line in lines(path):
        w = line.get("w")
        if line.get("k") != "event" or not isinstance(w, dict) or w.get("type") not in kinds:
            continue
        n[w["type"]] += 1
        rest = ", ".join(f"{k} {v}" for k, v in w.items() if k not in ("type", "body"))
        who = f"person {w['body']:>3}" if "body" in w else " " * 10
        print(f"journée {line['d']:>4} tick {line['t']:>8} {who} {w['type']:<12} {rest}")
    print("\n" + ", ".join(f"{k} {n[k]}" for k in kinds))


def water(paths):
    """The `water` block of one or several runs' JSON, side by side."""
    with open(paths[0], encoding="utf-8") as first:
        head = first.read(1)
        if head == "{" and '"k"' in first.readline():
            return water_story(paths[0])
    runs = []
    for path in paths:
        with open(path, encoding="utf-8") as f:
            run = json.load(f)
        if "water" not in run:
            print(f"{path}: no `water` block (a run made before 29 November 2026)")
            return 1
        runs.append((path.rsplit("/", 1)[-1], run["water"]))

    def show(v):
        if v is None:
            return "-"
        return f"{v:.2f}" if isinstance(v, float) else str(v)

    def milli(v):
        """Thousandths, or millilitres, as a number with decimals."""
        return None if v is None else v / 1000

    def table(title, rows):
        print(f"\n{title}")
        width = max(len(r[0]) for r in rows)
        for label, pick in rows:
            print(f"  {label:<{width}}  " + "  ".join(f"{show(pick(w)):>12}" for _, w in runs))

    print(" " * 44 + "  ".join(f"{name[-12:]:>12}" for name, _ in runs))
    table("water held in a hollow", [("on", lambda w: w["on"])])
    bands = [b["band"] for b in runs[0][1]["bands"]]
    for i, band in enumerate(bands):
        table(
            f"{band}",
            [
                ("person-journées", lambda w: w["bands"][i]["person_days"]),
                ("trips to drink a person-journée", lambda w: milli(w["bands"][i]["trips_per_person_day_milli"])),
                ("game minutes a trip", lambda w: milli(w["bands"][i]["minutes_per_trip_milli"])),
                ("metres a trip (one way)", lambda w: milli(w["bands"][i]["metres_per_trip_milli"])),
                ("game minutes a person-journée", lambda w: milli(w["bands"][i]["minutes_per_person_day_milli"])),
                ("metres a person-journée", lambda w: milli(w["bands"][i]["metres_per_person_day_milli"])),
                ("trips given up", lambda w: w["bands"][i]["trips_given_up"]),
                ("drinks a person-journée", lambda w: milli(w["bands"][i]["drinks_per_person_day_milli"])),
                ("drinks from a hollow", lambda w: w["bands"][i]["drinks"] - w["bands"][i]["drinks_by_source"]["bank"]),
            ],
        )
    sources = list(runs[0][1]["drinks_by_source"])
    table(
        "drinks by source",
        [(s, lambda w, s=s: w["drinks_by_source"][s]) for s in sources]
        + [("of which from a hollow filled by another", lambda w: w["drinks_from_a_hollow_filled_by_another"])],
    )
    table(
        "hollows filled",
        [
            ("fills", lambda w: w["fills"]["all"]),
            ("in a trial of the hands", lambda w: w["fills"]["in_a_trial_of_the_hands"]),
            ("outside a trial (a deed kept, done again)", lambda w: w["fills"].get("outside_a_trial")),
            ("people who filled one", lambda w: w["fills"]["people"]),
        ],
    )
    table(
        "litres",
        [
            ("filled", lambda w: milli(w["ml"]["filled"])),
            ("drunk from hollows", lambda w: milli(w["ml"]["drunk_from_hollows"])),
            ("leaked", lambda w: milli(w["ml"]["lost"]["leaked"])),
            ("spilt", lambda w: milli(w["ml"]["lost"]["spilt"])),
            ("gone with a torn hollow", lambda w: milli(w["ml"]["lost"]["torn"])),
            ("gone stale", lambda w: milli(w["ml"]["gone_stale"])),
            ("in the arms, mean at dawn", lambda w: milli(w["ml"]["carried_mean_at_dawn"])),
            ("lying, mean at dawn", lambda w: milli(w["ml"]["kept_lying_mean_at_dawn"])),
            ("in the arms, mean at nightfall", lambda w: milli(w["ml"]["carried_mean_at_nightfall"])),
            ("lying, mean at nightfall", lambda w: milli(w["ml"]["kept_lying_mean_at_nightfall"])),
        ],
    )
    table(
        "stale water and the gut",
        [
            ("drinks of stale water", lambda w: w["stale"]["drinks"]),
            ("people who drank some", lambda w: w["stale"]["people"]),
            ("followed by the gut (that journée or the next)", lambda w: w["stale"]["followed_by_the_gut"]),
            ("episodes of the gut, all", lambda w: w["stale"]["gut_episodes_all"]),
        ],
    )
    # The homes changed and the water trips in each grade (29 November 2026).
    def moves(w, key):
        return (w.get("moves") or {}).get(key)

    def share(w, side):
        """The trips' cost over the grade, the rows with notes summed."""
        rows = [r for r in moves(w, "rows") or [] if r[f"{side}_grade"]]
        grade = sum(r[f"{side}_grade"] for r in rows)
        return sum(r[f"{side}_water_trips_cost"] for r in rows) / grade if grade > 0 else None

    def mean(w, key):
        vals = [r[key] for r in moves(w, "rows") or [] if r[key] is not None]
        return sum(vals) / len(vals) if vals else None

    table(
        "homes changed, and the trips to water in a place's grade",
        [
            ("moves called from its own notes", lambda w: moves(w, "calls")),
            ("  to a bank it drank at, no surprise there", lambda w: moves(w, "calls_to_a_place_of_no_surprise")),
            ("homes changed", lambda w: moves(w, "homes_changed")),
            ("trips to water a day, the movers' mean", lambda w: milli(mean(w, "trips_a_day_milli"))),
            ("metres to water, home left (mean)", lambda w: mean(w, "from_water_m")),
            ("metres to water, new home (mean)", lambda w: mean(w, "to_water_m")),
            ("trips' cost, home left (mean, per mille)", lambda w: mean(w, "from_water_trips_cost")),
            ("trips' cost, new home (mean, per mille)", lambda w: mean(w, "to_water_trips_cost")),
            ("grade, home left (mean, per mille)", lambda w: mean(w, "from_grade")),
            ("grade, new home (mean, per mille)", lambda w: mean(w, "to_grade")),
            ("trips' cost over the grade, home left", lambda w: share(w, "from")),
            ("trips' cost over the grade, new home", lambda w: share(w, "to")),
        ],
    )
    # Thirst lived as a problem (29 November 2026): absent from older runs.
    def thirst(w, *path):
        return reduce(lambda v, k: None if v is None else v.get(k), path, w.get("thirst_problem"))

    table(
        "thirst lived as a problem (a walk to drink remembered)",
        [
            ("on", lambda w: thirst(w, "on")),
            ("times lived", lambda w: thirst(w, "lived")),
            ("people who lived it", lambda w: thirst(w, "people")),
            ("meant to try, could not begin then", lambda w: thirst(w, "waited")),
            ("trials begun from it", lambda w: thirst(w, "trials_begun")),
            ("  at a later free moment", lambda w: thirst(w, "trials_begun_later")),
            ("  on a tale told with it", lambda w: thirst(w, "trials_begun_on_a_tale")),
            ("kept (drank where it stood; written way: of its own water)", lambda w: thirst(w, "kept")),
            ("given up (walked again, nothing served)", lambda w: thirst(w, "given_up_walked_again")),
            ("unjudged: nothing new tried", lambda w: thirst(w, "unjudged_nothing_new_tried")),
            ("unjudged: never walked again", lambda w: thirst(w, "unjudged_never_walked_again")),
            ("keepers: trips a journée before", lambda w: milli(thirst(w, "keepers", "trips_per_person_day_milli_before"))),
            ("keepers: trips a journée after", lambda w: milli(thirst(w, "keepers", "trips_per_person_day_milli_after"))),
        ],
    )
    keys = [k for k in runs[0][1]["camp_to_water"] if k != "person_days"]
    table(
        "the camp's distance to water (share of person-journées)",
        [(k[: -len("_milli")].replace("_", " "), lambda w, k=k: milli(w["camp_to_water"][k])) for k in keys],
    )
    if len(runs) == 1:
        changed = moves(runs[0][1], "rows") or []
        if changed:
            print("\nthe homes changed (the first 200): water at, grade, of which the trips to water")
        for r in changed:
            print(
                f"  journée {r['day']:>4} person {r['body']:>3}: {r['from_water_m']:>4} m -> {r['to_water_m']:>4} m, "
                f"grade {show(r['from_grade'])} ({show(r['from_water_trips_cost'])}) -> "
                f"{show(r['to_grade'])} ({show(r['to_water_trips_cost'])}), "
                f"{show(milli(r['trips_a_day_milli']))} trips a journée"
            )
        rows = runs[0][1]["fills"]["rows"]
        if rows:
            print("\nthe fills (the first 200)")
        for r in rows:
            print(
                f"  journée {r['day']:>4} person {r['body']:>3} aged {r['age']:>2}: {r['ml'] / 1000:.2f} l, "
                f"hollow {'carried' if r['hollow_carried'] else 'lying'}, "
                f"{'in a trial' if r['in_a_trial'] else 'outside a trial'}"
            )
    return 0


def judge(paths):
    """`problems.judge` and the trials of `problems.kinds`, side by side."""
    runs = []
    for path in paths:
        with open(path, encoding="utf-8") as f:
            problems = json.load(f).get("problems", {})
        if "judge" not in problems:
            print(f"{path}: no `problems.judge` (a run made before 29 November 2026)")
            return 1
        runs.append((path.rsplit("/", 1)[-1], problems))
    show = lambda v: "-" if v is None else str(v)

    def table(title, rows):
        print(f"\n{title}")
        width = max(len(r[0]) for r in rows)
        for label, pick in rows:
            print(f"  {label:<{width}}  " + "  ".join(f"{show(pick(p)):>12}" for _, p in runs))

    def kind(p, refusal, key):
        rows = [k for k in p["judge"]["kinds"] if k["refusal"] == refusal]
        return rows[0][key] if rows else 0

    def trials(p, refusal, key):
        rows = [k for k in p["kinds"] if k["refusal"] == refusal]
        return rows[0]["trials"][key] if rows else None

    print(" " * 40 + "  ".join(f"{name[-12:]:>12}" for name, _ in runs))
    table("the judge", [("names no gesture (on the outcome)", lambda p: p["judge"]["on_outcome"])])
    refusals = []
    for _, p in runs:
        for k in p["kinds"] + p["judge"]["kinds"]:
            if k["refusal"] not in refusals and not k["refusal"].startswith("ill_"):
                refusals.append(k["refusal"])
    for r in refusals:
        table(
            f"trials from `{r}`",
            [
                ("lived", lambda p: next((k["lived"] for k in p["kinds"] if k["refusal"] == r), None)),
                ("begun", lambda p: trials(p, r, "began")),
                ("kept", lambda p: trials(p, r, "kept")),
                ("given up", lambda p: trials(p, r, "abandoned")),
                ("unjudged (nothing tried, or never back)",
                 lambda p: None if trials(p, r, "untried") is None
                 else trials(p, r, "untried") + trials(p, r, "lapsed")),
                ("kept trials, by their deeds' news", lambda p: kind(p, r, "kept_trials")),
                ("  with a true answer", lambda p: kind(p, r, "true_keeps")),
                ("  superstitions only", lambda p: kind(p, r, "superstitions_only")),
                ("  begun on a tale", lambda p: kind(p, r, "kept_from_a_tale")),
                ("deeds kept", lambda p: kind(p, r, "deeds_kept")),
                ("  of them superstitions", lambda p: kind(p, r, "superstitions_kept")),
            ],
        )
    firsts = []
    for _, p in runs:
        for f in p["judge"]["first_true_keep"]:
            key = (f["tribe"], f["refusal"])
            if key not in firsts and not f["refusal"].startswith("ill_"):
                firsts.append(key)

    def first(p, key):
        rows = [f for f in p["judge"]["first_true_keep"] if (f["tribe"], f["refusal"]) == key]
        if not rows:
            return None
        f = rows[0]
        return f"{f['journees']} (j{f['first_lived_day']})" if f["journees"] is not None else f"none (j{f['first_lived_day']})"
    table(
        "journées from the first problem lived to the first true keep (day first lived)",
        [(f"tribe {'AB'[t] if t < 2 else t}, `{r}`", lambda p, k=(t, r): first(p, k)) for t, r in firsts],
    )
    red = lambda key: lambda p: p["judge"]["redone"][key]
    table(
        "the deeds kept, done again",
        [
            ("keepers", red("keepers")),
            ("keeper-journées", red("keeper_journees")),
            ("true answers done again", red("true")),
            ("superstitions done again", red("superstitions")),
            ("all, per 1000 keeper-journées", red("per_1000_keeper_journees")),
            ("superstitions' share, per mille", red("superstition_permille")),
            ("game minutes, true answers", red("true_minutes")),
            ("game minutes, superstitions", red("superstition_minutes")),
            ("  per 1000 person-journées", red("superstition_minutes_per_1000_person_journees")),
        ],
    )
    if len(runs) == 1:
        kept = runs[0][1]["judge"]["kept_trials"]
        if kept:
            print("\nwhat each kept trial kept (* a superstition)")
        for k in kept:
            deeds = ", ".join(("*" if d["superstition"] else "") + d["deed"] for d in k["deeds"])
            tale = ", on a tale" if k["from_a_tale"] else ""
            print(f"  journée {k['day']:>4} person {k['body']:>3} tribe {k['tribe']} `{k['refusal']}`{tale}: {deeds}")
    return 0


def main(argv):
    if len(argv) >= 3 and argv[2] == "water":
        return water([argv[1]] + argv[3:])
    if len(argv) >= 3 and argv[2] == "judge":
        return judge([argv[1]] + argv[3:])
    if len(argv) >= 3 and argv[2] == "objectives":
        opts = argv[3:]
        pick = lambda flag, default: int(opts[opts.index(flag) + 1]) if flag in opts else default
        objectives(argv[1], pick("--person", None), pick("--from", 0), pick("--to", 10**9))
    elif len(argv) >= 4 and argv[2] == "person":
        opts = argv[4:]
        first = int(opts[opts.index("--from") + 1]) if "--from" in opts else 0
        last = int(opts[opts.index("--to") + 1]) if "--to" in opts else 10**9
        person(argv[1], int(argv[3]), first, last, "--all" in opts)
    elif len(argv) == 3 and argv[2] == "trials":
        trials(argv[1])
    elif len(argv) >= 3 and argv[2] == "gestures":
        opts = argv[3:]
        gestures(argv[1], int(opts[opts.index("--top") + 1]) if "--top" in opts else 12)
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
