//! The names of the people (D72, 10 December 2026): one name for life,
//! given once, at birth, by the parents, as foragers name their children
//! (the Ju/'hoansi, the Andamanese, the Inuit).
//!
//! **The law.** A newborn takes the name of a grandparent of its sex,
//! unless a living sibling already carries it; otherwise a new name made
//! of syllables of its family's names. Which grandparent is asked first,
//! the father's parent or the mother's, is drawn for each child, leaning
//! to the habit of its tribe ([`NameSide`], three times in four): the
//! habit is drawn at the tribe's founding from the seed and passed down
//! from mother to child, so tribes differ by custom, and families still
//! spread their names over both sides, as real peoples do (the
//! Ju/'hoansi name a first child on one side, the next on the other).
//!
//! **The founders** get their name and their two parents' names from the
//! world: drawn from the seed and their id among their people's sounds
//! (`content/names.ron`, D27: lore, not a hidden rule).
//!
//! **Nothing reads a name.** No gauge, no choice, no perception: the minds
//! know one another by id (D49, D67, D69). A name is a fact of the body,
//! like its sex or its birth day, shown to the reader (the vivarium); never
//! sent to the game's client (no protocol change): a player should see
//! only the names his body knows, which waits for speech. Nicknames, names
//! that change and the dead's names left unsaid wait for it too.
//!
//! A name is four syllable numbers (one byte each, 0 none), spelled only
//! when shown: a body holds 12 bytes of names (its own and its parents')
//! and the byte of its side, nothing a tick.

use serde::{Deserialize, Serialize};

use crate::content::{Content, Sex};
use crate::r#gen::scatter::{self, purpose};
use crate::{BodyId, World};

/// The most syllables a name holds.
pub const NAME_SYLLABLES: usize = 4;

/// The most syllables of all the peoples together: a syllable is one byte
/// in a name, 0 meaning none.
pub const MOST_SYLLABLES: usize = 255;

/// A name: up to four syllables, each the number of one of the content's
/// syllables (1 the first of the first people, in file order), 0 none.
/// Spelled only when shown ([`Sounds::spell`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Name(pub [u8; NAME_SYLLABLES]);

impl Name {
    /// No name.
    pub const NONE: Self = Self([0; NAME_SYLLABLES]);

    /// Whether it is no name.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::NONE
    }

    /// Its syllables, in order.
    pub fn syllables(self) -> impl Iterator<Item = u8> {
        self.0.into_iter().filter(|&s| s != 0)
    }

    /// The name of these syllables, the first four.
    fn of(syllables: impl IntoIterator<Item = u8>) -> Self {
        let mut name = Self::NONE;
        for (slot, syllable) in name.0.iter_mut().zip(syllables) {
            *slot = syllable;
        }
        name
    }
}

/// The names a body holds: its own and its parents' (so that a dead
/// grandparent's name lives on in its child). 12 bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Names {
    /// Its own, for life.
    #[serde(default, skip_serializing_if = "Name::is_none")]
    pub own: Name,
    /// Its mother's.
    #[serde(default, skip_serializing_if = "Name::is_none")]
    pub mother: Name,
    /// Its father's.
    #[serde(default, skip_serializing_if = "Name::is_none")]
    pub father: Name,
}

impl Names {
    /// Whether it holds no name at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.own.is_none() && self.mother.is_none() && self.father.is_none()
    }

    /// The name of its parent of `sex`.
    #[must_use]
    pub fn parent(&self, sex: Sex) -> Name {
        match sex {
            Sex::Male => self.father,
            Sex::Female => self.mother,
        }
    }
}

/// Which grandparent a tribe names a newborn after first (D72): a habit
/// drawn at the tribe's founding, passed down from mother to child.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NameSide {
    /// The father's parent first (the Ju/'hoansi's way).
    #[default]
    Father,
    /// The mother's parent first.
    Mother,
}

impl NameSide {
    /// Whether it is the father's side, the default (left out of a
    /// snapshot).
    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if
    #[must_use]
    pub fn is_father(&self) -> bool {
        *self == Self::Father
    }
}

/// The sounds of the peoples (`content/names.ron`, D27, D72): the
/// syllables each founding people's names are made of. Public content,
/// lore. Empty, nobody is named.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sounds {
    /// The peoples, in file order: the vivarium's tribe A founds from the
    /// first, tribe B from the second (more tribes than peoples go round).
    pub peoples: Vec<People>,
}

/// A people's sounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct People {
    /// Content id, `snake_case`, unique.
    pub id: String,
    /// Its syllables, lowercase, in the order their numbers follow.
    pub syllables: Vec<String>,
}

impl Sounds {
    /// Checks the sounds: each people with an id of its own and a
    /// syllable at least, each syllable lowercase letters, at most
    /// [`MOST_SYLLABLES`] syllables in all.
    ///
    /// # Errors
    /// What is wrong, in words.
    pub fn check(&self) -> Result<(), &'static str> {
        let mut ids = std::collections::BTreeSet::new();
        for people in &self.peoples {
            if people.id.is_empty() || !ids.insert(people.id.as_str()) {
                return Err("a people needs an id of its own");
            }
            if people.syllables.is_empty() {
                return Err("a people needs a syllable at least");
            }
            for syllable in &people.syllables {
                if syllable.is_empty()
                    || syllable.chars().count() > 6
                    || !syllable
                        .chars()
                        .all(|c| c.is_alphabetic() && !c.is_uppercase())
                {
                    return Err("a syllable is one to six lowercase letters");
                }
            }
        }
        if self
            .peoples
            .iter()
            .map(|p| p.syllables.len())
            .sum::<usize>()
            > MOST_SYLLABLES
        {
            return Err("at most 255 syllables for all the peoples");
        }
        Ok(())
    }

    /// Whether there is no people: nobody is named.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.peoples.is_empty()
    }

    /// The numbers of the syllables of the people a tribe founds from:
    /// the first and how many.
    fn of_tribe(&self, tribe: u32) -> Option<(u8, u8)> {
        if self.peoples.is_empty() {
            return None;
        }
        let people = usize::try_from(tribe).unwrap_or(0) % self.peoples.len();
        let before: usize = self.peoples[..people]
            .iter()
            .map(|p| p.syllables.len())
            .sum();
        let first = u8::try_from(before + 1).ok()?;
        let count = u8::try_from(self.peoples[people].syllables.len()).ok()?;
        Some((first, count))
    }

    /// The syllable of number `n` (from 1).
    fn syllable(&self, n: u8) -> Option<&str> {
        let mut left = usize::from(n).checked_sub(1)?;
        for people in &self.peoples {
            if let Some(s) = people.syllables.get(left) {
                return Some(s);
            }
            left -= people.syllables.len();
        }
        None
    }

    /// The name spelled, its first letter raised ("Kana"); `None` for no
    /// name, or a syllable these sounds do not hold.
    #[must_use]
    pub fn spell(&self, name: Name) -> Option<String> {
        if name.is_none() {
            return None;
        }
        let mut text = String::new();
        for n in name.syllables() {
            text.push_str(self.syllable(n)?);
        }
        let mut chars = text.chars();
        let first = chars.next()?;
        Some(first.to_uppercase().chain(chars).collect())
    }
}

/// A name of two or three syllables taken from `pool`, by a roll: two bits
/// for the length, then sixteen a syllable.
fn drawn(pool: &[u8], roll: u64) -> Name {
    if pool.is_empty() {
        return Name::NONE;
    }
    let count = 2 + usize::from(roll & 1 == 1);
    let len = u64::try_from(pool.len()).unwrap_or(1);
    Name::of((0..count).map(|k| {
        let bits = (roll >> (8 + 16 * k)) & 0xffff;
        pool[usize::try_from(bits % len).unwrap_or(0)]
    }))
}

/// How often, per thousand, a newborn is named first after a grandparent
/// on the side of its tribe's habit (D72): a leaning, not a rule.
const HABIT_FIRST_PER_MILLE: u32 = 750;

/// How many times a new name is drawn again while a living sibling
/// carries it.
const MINT_TRIES: u64 = 8;

impl World {
    /// Names a founder (D72): its name and its two parents' names drawn
    /// from the seed and its id among the sounds of the people `tribe`
    /// founds from, and the tribe's habit of side, drawn at its founding
    /// from the seed. The parents lived before the world began; the
    /// people name every later one. Nothing without sounds, or for an
    /// unknown body.
    pub fn name_founder(&mut self, id: BodyId, tribe: u32, rules: &Content) {
        let Some((first, count)) = rules.names.of_tribe(tribe) else {
            return;
        };
        let Some(index) = self.index_of(id) else {
            return;
        };
        let seed = self.life_dice();
        let pool: Vec<u8> = (first..first.saturating_add(count)).collect();
        let name_of = |slot: u64| {
            drawn(
                &pool,
                scatter::roll(seed, purpose::NAME_FOUNDER, &[u64::from(id.0), slot]),
            )
        };
        let side = if scatter::chance(500, seed, purpose::NAME_SIDE, &[u64::from(tribe)]) {
            NameSide::Mother
        } else {
            NameSide::Father
        };
        let body = &mut self.bodies[index];
        body.names = Names {
            own: name_of(0),
            mother: name_of(1),
            father: name_of(2),
        };
        body.name_side = side;
    }

    /// Names every body that has no name of its own as a founder of the
    /// first people: a world saved before names (snapshot v25 and older)
    /// read back, its people named from the seed and their ids.
    pub fn name_the_nameless(&mut self, rules: &Content) {
        let nameless: Vec<BodyId> = self
            .bodies
            .iter()
            .filter(|b| b.names.own.is_none())
            .map(|b| b.id)
            .collect();
        for id in nameless {
            self.name_founder(id, 0, rules);
        }
    }

    /// The parents name their newborn (D72), `child` of `mother` and
    /// `father`, whose names are `father_names` (his own and his parents',
    /// known to her even if he died before the birth). The grandparent of
    /// the child's sex on one side, then the other — the side of the
    /// mother's habit first three times in four, drawn for each child —
    /// the first that no living sibling carries; otherwise a name drawn of
    /// the family's syllables (the six names the parents hold), again
    /// while a living sibling carries it. The child keeps its parents'
    /// names and its mother's habit. Nothing without a mother alive.
    pub(crate) fn name_newborn(
        &mut self,
        child: BodyId,
        mother: BodyId,
        father: BodyId,
        father_names: Names,
    ) {
        let Some(her) = self.body(mother) else {
            return;
        };
        let (mother_names, side) = (her.names, her.name_side);
        let Some(index) = self.index_of(child) else {
            return;
        };
        let sex = self.bodies[index].sex;
        let siblings: Vec<Name> = self
            .bodies
            .iter()
            .filter(|b| b.id != child && (b.mother == Some(mother) || b.father == Some(father)))
            .map(|b| b.names.own)
            .collect();
        let free = |name: Name| !name.is_none() && !siblings.contains(&name);
        let habit_first = scatter::chance(
            HABIT_FIRST_PER_MILLE,
            self.life_dice(),
            purpose::NAME_PICK,
            &[u64::from(child.0)],
        );
        let (first, second) = match (side, habit_first) {
            (NameSide::Father, true) | (NameSide::Mother, false) => (father_names, mother_names),
            (NameSide::Mother, true) | (NameSide::Father, false) => (mother_names, father_names),
        };
        let own = [first.parent(sex), second.parent(sex)]
            .into_iter()
            .find(|&name| free(name))
            .or_else(|| {
                let mut pool: Vec<u8> = Vec::new();
                for name in [
                    mother_names.own,
                    mother_names.mother,
                    mother_names.father,
                    father_names.own,
                    father_names.mother,
                    father_names.father,
                ] {
                    for s in name.syllables() {
                        if !pool.contains(&s) {
                            pool.push(s);
                        }
                    }
                }
                let seed = self.life_dice();
                let mut name = Name::NONE;
                for attempt in 0..MINT_TRIES {
                    name = drawn(
                        &pool,
                        scatter::roll(seed, purpose::NAME_MINT, &[u64::from(child.0), attempt]),
                    );
                    if free(name) {
                        break;
                    }
                }
                (!name.is_none()).then_some(name)
            })
            .unwrap_or(Name::NONE);
        let body = &mut self.bodies[index];
        body.names = Names {
            own,
            mother: mother_names.own,
            father: father_names.own,
        };
        body.name_side = side;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Sex;
    use crate::map::{Map, Terrain};
    use crate::time::Calendar;
    use crate::{Event, Pos};

    fn rules() -> Content {
        Content::sample()
            .with_names(include_str!("../../../content/names.ron"))
            .expect("the repository's names.ron is valid")
    }

    /// Four ticks a day, eight days a year: a pregnancy of six days.
    fn world() -> World {
        let calendar = Calendar::new(2, 2).unwrap().with_cycle(8, 1).unwrap();
        let mut w = World::empty(calendar, Map::filled(128, 16, Terrain::Grass));
        w.set_life(true);
        w
    }

    fn person(w: &mut World, x: i32, years: u64, sex: Sex) -> BodyId {
        let id = w.spawn_body(Pos::new(x, 5));
        let year = u64::from(w.calendar().days_per_age_year());
        w.set_birth(id, years * year, sex);
        id
    }

    fn name(syllables: &[u8]) -> Name {
        Name::of(syllables.iter().copied())
    }

    /// A couple with their parents' names set by hand, her habit `side`:
    /// his father 1·2, his mother 3·4, her father 5·6, her mother 7·8.
    fn family(w: &mut World, side: NameSide) -> (BodyId, BodyId) {
        let wife = person(w, 10, 25, Sex::Female);
        let husband = person(w, 12, 27, Sex::Male);
        let index = w.index_of(husband).unwrap();
        w.bodies[index].names = Names {
            own: name(&[9, 10]),
            mother: name(&[3, 4]),
            father: name(&[1, 2]),
        };
        let index = w.index_of(wife).unwrap();
        w.bodies[index].names = Names {
            own: name(&[11, 12]),
            mother: name(&[7, 8]),
            father: name(&[5, 6]),
        };
        w.bodies[index].name_side = side;
        (wife, husband)
    }

    /// A child of the couple, born now and named by them.
    fn born(w: &mut World, wife: BodyId, husband: BodyId, sex: Sex) -> BodyId {
        let child = person(w, 11, 0, sex);
        w.set_parents(child, Some(wife), Some(husband));
        let his = w.body(husband).unwrap().names;
        w.name_newborn(child, wife, husband, his);
        child
    }

    #[test]
    fn a_newborn_takes_the_name_of_a_grandparent_of_its_sex_leaning_to_its_tribes_side() {
        for side in [NameSide::Father, NameSide::Mother] {
            let mut w = world();
            let (mut habit, mut births) = (0, 0);
            for k in 0..400 {
                let (wife, husband) = family(&mut w, side);
                let sex = if k % 2 == 0 { Sex::Male } else { Sex::Female };
                let child = born(&mut w, wife, husband, sex);
                let names = w.body(child).unwrap().names;
                let (his_side, her_side) = match sex {
                    Sex::Male => (name(&[1, 2]), name(&[5, 6])),
                    Sex::Female => (name(&[3, 4]), name(&[7, 8])),
                };
                assert!(
                    names.own == his_side || names.own == her_side,
                    "a grandparent of its sex: {names:?}"
                );
                let on_habit = match side {
                    NameSide::Father => his_side,
                    NameSide::Mother => her_side,
                };
                habit += usize::from(names.own == on_habit);
                births += 1;
                assert_eq!(
                    (names.mother, names.father),
                    (name(&[11, 12]), name(&[9, 10]))
                );
                assert_eq!(
                    w.body(child).unwrap().name_side,
                    side,
                    "her habit, passed down"
                );
            }
            let share = habit * 1000 / births;
            assert!(
                (680..=820).contains(&share),
                "the habit's side about three times in four, both sides used: {share}"
            );
        }
    }

    #[test]
    fn a_living_siblings_name_is_skipped_and_a_dead_ones_comes_back() {
        let mut w = world();
        let (wife, husband) = family(&mut w, NameSide::Father);
        let first = born(&mut w, wife, husband, Sex::Male);
        let second = born(&mut w, wife, husband, Sex::Male);
        let (one, other) = (
            w.body(first).unwrap().names.own,
            w.body(second).unwrap().names.own,
        );
        assert!([name(&[1, 2]), name(&[5, 6])].contains(&one), "{one:?}");
        assert!(
            [name(&[1, 2]), name(&[5, 6])].contains(&other) && other != one,
            "his brother carries the first: the other grandfather"
        );
        w.die(first, crate::Death::Illness, &rules(), &mut Vec::new());
        let third = born(&mut w, wife, husband, Sex::Male);
        assert_eq!(
            w.body(third).unwrap().names.own,
            one,
            "the dead brother's name comes back"
        );
    }

    #[test]
    fn with_both_grandparents_names_taken_a_name_is_made_of_the_familys_syllables() {
        let mut w = world();
        let (wife, husband) = family(&mut w, NameSide::Father);
        let sons: Vec<BodyId> = (0..4)
            .map(|_| born(&mut w, wife, husband, Sex::Male))
            .collect();
        let names: Vec<Name> = sons.iter().map(|&s| w.body(s).unwrap().names.own).collect();
        for (k, made) in names.iter().enumerate().skip(2) {
            let syllables: Vec<u8> = made.syllables().collect();
            assert!((2..=3).contains(&syllables.len()), "{made:?}");
            assert!(
                syllables.iter().all(|s| (1..=12).contains(s)),
                "the family's syllables: {made:?}"
            );
            assert!(
                !names[..k].contains(made),
                "no two living brothers one name: {names:?}"
            );
        }
    }

    #[test]
    fn founders_take_their_peoples_sounds_and_their_tribes_habit_from_the_seed() {
        let rules = rules();
        let found = |seed_of_life: u64| {
            let mut w = world();
            w.set_life_seed(seed_of_life);
            let a: Vec<BodyId> = (0..6).map(|k| person(&mut w, k, 20, Sex::Male)).collect();
            let b: Vec<BodyId> = (0..6)
                .map(|k| person(&mut w, 20 + k, 20, Sex::Female))
                .collect();
            for &id in &a {
                w.name_founder(id, 0, &rules);
            }
            for &id in &b {
                w.name_founder(id, 1, &rules);
            }
            let of = |ids: &[BodyId]| -> Vec<(Names, NameSide)> {
                ids.iter()
                    .map(|&id| {
                        let body = w.body(id).unwrap();
                        (body.names, body.name_side)
                    })
                    .collect()
            };
            (of(&a), of(&b))
        };
        let (a, b) = found(7);
        assert_eq!(
            (a.clone(), b.clone()),
            found(7),
            "fixed by the seed and the ids"
        );
        assert_ne!((a.clone(), b.clone()), found(8), "another run, other names");
        let first = rules.names.peoples[0].syllables.len();
        let first = u8::try_from(first).unwrap();
        for (names, _) in &a {
            for n in [names.own, names.mother, names.father] {
                assert!(n.syllables().all(|s| s <= first), "people one's sounds");
                assert!((2..=3).contains(&n.syllables().count()));
            }
        }
        for (names, _) in &b {
            assert!(
                names.own.syllables().all(|s| s > first),
                "people two's sounds"
            );
        }
        assert!(
            a.iter().all(|(_, side)| *side == a[0].1),
            "one habit a tribe"
        );
        assert!(
            b.iter().all(|(_, side)| *side == b[0].1),
            "one habit a tribe"
        );
    }

    #[test]
    fn a_founding_child_keeps_its_parents_true_names() {
        let rules = rules();
        let mut w = world();
        let (wife, husband) = (
            person(&mut w, 1, 30, Sex::Female),
            person(&mut w, 2, 30, Sex::Male),
        );
        let child = person(&mut w, 3, 5, Sex::Male);
        for id in [wife, husband, child] {
            w.name_founder(id, 0, &rules);
        }
        w.set_parents(child, Some(wife), Some(husband));
        let names = w.body(child).unwrap().names;
        assert_eq!(names.mother, w.body(wife).unwrap().names.own);
        assert_eq!(names.father, w.body(husband).unwrap().names.own);
    }

    #[test]
    fn a_birth_names_the_child_even_when_its_father_died_before_it() {
        let mut rules = rules();
        rules.needs = ron::from_str(include_str!("../../../content/needs.ron")).unwrap();
        rules.needs.thirst_per_day = 0;
        rules.needs.cold_per_day_at_night = 0;
        rules.needs.hunger_per_day = 0;
        rules.needs.illness = None;
        rules.needs.life.death_by_age = vec![(0, 0)];
        rules.needs.life.childbirth_death_percent = 0;
        let mut w = world();
        let (wife, husband) = family(&mut w, NameSide::Father);
        let his = w.body(husband).unwrap().names;
        let names_of_her = w.body(wife).unwrap().names;
        assert!(w.set_pregnant(wife, 0, husband));
        assert_eq!(w.body(wife).unwrap().pregnant.unwrap().father_names, his);
        w.die(husband, crate::Death::Illness, &rules, &mut Vec::new());
        let mut events = Vec::new();
        let day = w.calendar().ticks_per_day();
        w.advance(6 * day + 1, &rules, &mut events);
        let child = events
            .iter()
            .find_map(|e| match e {
                Event::BodyBorn { body, .. } => Some(*body),
                _ => None,
            })
            .expect("born on the sixth day");
        let child = w.body(child).unwrap();
        assert_eq!(
            child.names.father,
            name(&[9, 10]),
            "her dead husband's name"
        );
        assert!(
            !his.parent(child.sex).is_none()
                && (child.names.own == his.parent(child.sex)
                    || child.names.own == names_of_her.parent(child.sex)),
            "a grandparent of its sex, his line still known: {:?}",
            child.names
        );
    }

    #[test]
    fn names_are_spelled_from_the_sounds() {
        let rules = rules();
        let sounds = &rules.names;
        let first = &sounds.peoples[0].syllables;
        let spelled = sounds.spell(name(&[1, 2])).unwrap();
        let expected = format!("{}{}", first[0], first[1]);
        assert_eq!(spelled.to_lowercase(), expected);
        assert!(spelled.chars().next().unwrap().is_uppercase());
        assert_eq!(sounds.spell(Name::NONE), None);
        assert_eq!(sounds.spell(name(&[255])), None, "no such syllable");
    }

    #[test]
    fn the_sounds_are_checked() {
        let rules = rules();
        assert!(rules.names.check().is_ok());
        assert!(
            (1..=MOST_SYLLABLES)
                .contains(&rules.names.peoples.iter().map(|p| p.syllables.len()).sum())
        );
        let too_many = Sounds {
            peoples: vec![People {
                id: "many".into(),
                syllables: vec!["ka".into(); 256],
            }],
        };
        assert!(too_many.check().is_err());
        let loud = Sounds {
            peoples: vec![People {
                id: "loud".into(),
                syllables: vec!["Ka".into()],
            }],
        };
        assert!(loud.check().is_err());
        assert!(
            Content::sample().names.is_empty(),
            "no sounds, nobody named"
        );
    }
}
