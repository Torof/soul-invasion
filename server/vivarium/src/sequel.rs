//! What follows what, measured (D76): the sequels of the living at the
//! run's end, what the notes did over the run, and each journée's far
//! moments with what an hour of gathering food that keeps would have been
//! worth for them. Read by no choice of the simulation: a measure.

use serde_json::{Value, json};
use sim::brain::Brains;
use sim::brain::noted::{DAY_MARKS, Noted, Source};
use sim::brain::sequel::{Hour, Sequel, SequelsMeasure};

/// A note's own number, named: the kind of plant, the mark of the day.
fn what(brains: &Brains, source: &str, what: u16) -> String {
    if source == Source::Crop.name() {
        brains
            .kind_name(what)
            .map_or_else(|| what.to_string(), str::to_owned)
    } else if source == Source::Day.name() {
        DAY_MARKS
            .get(usize::from(what))
            .map_or_else(|| what.to_string(), |m| m.0.to_owned())
    } else {
        what.to_string()
    }
}

/// A note as text: `crop:hazel+` (begins), `lean:0-` (ends).
fn label(brains: &Brains, n: Noted) -> String {
    let name = n.source.name();
    format!(
        "{name}:{}{}",
        what(brains, name, n.what),
        if n.begins { '+' } else { '-' }
    )
}

/// How a sequel stands by its counts: came twice or more at one delay and
/// never failed (`again`), came once and never failed (`once`), failed as
/// often as it came or more (`refuted`), else `mixed`.
fn standing(s: &Sequel) -> usize {
    let (came, nothing) = (s.came(), u32::from(s.nothing));
    if nothing >= came {
        2
    } else if nothing > 0 {
        3
    } else {
        usize::from(!s.after.iter().any(|&n| n >= 2))
    }
}

fn median(mut v: Vec<u64>) -> Option<u64> {
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

/// The run's `sequels` key.
#[allow(
    clippy::too_many_lines,
    reason = "one measure, its tables written in order"
)]
pub(crate) fn sequels_json(brains: &Brains, m: &SequelsMeasure) -> Value {
    let c = &m.run.counted;
    let keyed = |list: &[((&'static str, u16, bool), u32)]| -> Vec<Value> {
        list.iter()
            .map(|&((source, n, begins), count)| {
                json!({
                    "source": source,
                    "what": what(brains, source, n),
                    "begins": begins,
                    "count": count,
                })
            })
            .collect()
    };
    // The sequels by the source of their sign and by their thing.
    let mut pairs: std::collections::BTreeMap<(&'static str, String), [u64; 7]> =
        std::collections::BTreeMap::new();
    let mut kept: Vec<u64> = Vec::new();
    let mut people = Vec::new();
    for h in &m.heads {
        kept.push(u64::try_from(h.kept.len()).unwrap_or(u64::MAX));
        for s in &h.kept {
            let row = pairs
                .entry((s.sign.source.name(), label(brains, s.thing)))
                .or_default();
            row[0] += 1;
            row[1] += u64::from(s.came());
            row[2] += u64::from(s.nothing);
            row[3 + standing(s)] += 1;
        }
        if h.kept.is_empty() && h.recalled == 0 && h.periods.is_empty() {
            continue;
        }
        people.push(json!({
            "body": h.body.0,
            "years": h.years,
            "noted": h.noted,
            "recalled": h.recalled,
            "past": h.past.iter().map(|&(touch, since, size)| json!([
                format!("{touch:?}"),
                since,
                size,
            ])).collect::<Vec<_>>(),
            "periods": h.periods.iter().map(|p| json!([
                label(brains, p.thing),
                p.after,
                p.days,
                p.last,
                p.thing.touch.sized(),
            ])).collect::<Vec<_>>(),
            "held": h.held.iter().map(|x| json!({
                "sign": label(brains, x.sign),
                "thing": label(brains, x.thing),
                "since": x.since,
                "usual": x.usual,
                "latest": x.latest,
                "chance_permille": x.chance,
                "size_permille": x.size,
            })).collect::<Vec<_>>(),
            "kept": h.kept.iter().map(|s| json!([
                label(brains, s.sign),
                label(brains, s.thing),
                s.after,
                s.nothing,
                s.lost,
                s.thing.touch.sized(),
            ])).collect::<Vec<_>>(),
        }));
    }
    let pairs: Vec<Value> = pairs
        .into_iter()
        .map(|((sign, thing), r)| {
            json!({
                "sign_source": sign,
                "thing": thing,
                "sequels": r[0],
                "came": r[1],
                "nothing": r[2],
                "again": r[3],
                "once": r[4],
                "refuted": r[5],
                "mixed": r[6],
            })
        })
        .collect();
    let person_days: u64 = m.run.days.iter().map(|d| u64::from(d.minds)).sum();
    let recalls: u64 = c.recalls.iter().map(|r| u64::from(r.1)).sum();
    let days: Vec<Value> = m
        .run
        .days
        .iter()
        .map(|d| {
            let hours: Vec<&Hour> = d.hours.iter().map(|h| &h.1).collect();
            let with: Vec<&Hour> = hours.iter().copied().filter(|h| h.worth > 0).collect();
            let each: Vec<Value> = d
                .hours
                .iter()
                .filter(|(_, h)| h.worth > 0)
                .map(|(b, h)| json!([b.0, h.worth, h.cost, h.chance, h.left, h.size]))
                .collect();
            json!({
                "day": d.day,
                "minds": d.minds,
                "moments": d.moments,
                "holding": d.holding,
                "far_weighings": d.far[0],
                "for_later_offered": d.far[1],
                "for_later_chosen": d.far[2],
                "far_decided": d.far[3],
                "adults": hours.len(),
                "adults_knowing_food_that_keeps": hours.iter().filter(|h| h.kj > 0).count(),
                "hour_kj_median": median(hours.iter().filter(|h| h.kj > 0).map(|h| h.kj).collect()),
                "cost_permille_median": median(hours.iter().map(|h| h.cost).collect()),
                "adults_with_worth": with.len(),
                "worth_permille_median": median(with.iter().map(|h| h.worth).collect()),
                "worth_over_cost": with.iter().filter(|h| h.worth > h.cost).count(),
                "chance_permille_median": median(with.iter().map(|h| u64::from(h.chance)).collect()),
                "left_days_median": median(with.iter().map(|h| u64::from(h.left)).collect()),
                "size_permille_median": median(with.iter().map(|h| u64::from(h.size)).collect()),
                "hours": each,
            })
        })
        .collect();
    json!({
        "notes": keyed(&c.notes),
        "first_sights": m.first_sights,
        "again_by_gap": c.again_by_gap,
        "came": c.came,
        "nothing": c.nothing,
        "nothing_by_gap": c.nothing_by_gap,
        "left": c.left,
        "left_unsized": c.left_unsized,
        "sizes": c.sizes.iter().map(|&((source, n), by, sum)| json!({
            "source": source,
            "what": what(brains, source, n),
            "by_bits": by,
            "sum_permille": sum,
        })).collect::<Vec<_>>(),
        "back": c.back,
        "back_whole": c.back_whole,
        "recalls": keyed(&c.recalls),
        "recalls_total": recalls,
        "person_days": person_days,
        "recalls_per_1000_person_days": (recalls * 1000).checked_div(person_days),
        "moments_came": c.moments_came,
        "moments_passed": c.moments_passed,
        "far_decided": keyed(&c.far_decided),
        "far_decided_total": c.far_decided.iter().map(|r| u64::from(r.1)).sum::<u64>(),
        "minds": m.heads.len(),
        "kept_total": kept.iter().sum::<u64>(),
        "kept_median": median(kept.clone()),
        "kept_max": kept.iter().max(),
        "pairs": pairs,
        "people": people,
        "days": days,
    })
}

/// `sequels` with what the run counted of the coming journées under
/// `coming` (D76 amended, 28 December 2026: in shadow, read by no
/// choice), by season, the foods by their material's id.
pub(crate) fn with_coming(
    mut sequels: Value,
    run: &sim::brain::coming::Run,
    content: &sim::content::Content,
) -> Value {
    let hist = |h: &std::collections::BTreeMap<u32, u64>| -> Vec<Value> {
        h.iter().map(|(&k, &n)| json!([k, n])).collect()
    };
    let seasons: Vec<Value> = ["spring", "summer", "autumn", "winter"]
        .iter()
        .zip(&run.seasons)
        .map(|(name, r)| {
            let foods: Vec<Value> = r
                .foods
                .iter()
                .map(|(&food, f)| {
                    json!({
                        "food": content.materials.get(usize::from(food)).map(|m| m.id.as_str()),
                        "offered": f.offered,
                        "worth_more": f.worth_more,
                        "covered": f.covered,
                        "ahead": hist(&f.ahead),
                        "farthest": f.farthest,
                        "worth": f.worth,
                    })
                })
                .collect();
            json!({
                "season": name,
                "weighings": r.weighings,
                "offered": r.offered,
                "worth_more": r.worth_more,
                "covered": r.covered,
                "ahead": hist(&r.ahead),
                "cost": r.cost,
                "tomorrow_price": r.tomorrow.0,
                "tomorrow_bare": r.tomorrow.1,
                "closes": r.closes,
                "days_tenths": hist(&r.days),
                "foods": foods,
            })
        })
        .collect();
    if let Some(map) = sequels.as_object_mut() {
        map.insert("coming".to_owned(), Value::Array(seasons));
    }
    sequels
}
