//! The notebook of one's own (the groups held in minds, lot 1, 12 December
//! 2026; the projection audit
//! `content/ai-reserve/review/vivarium/lot-5/demenagements/audit-projection/audit-2026-12-12.md`
//! § 1 to 3, the project lead: « je suis d'accord avec absolument tout »;
//! before, lot D2's circle of one's own, 11 December 2026).
//!
//! Each mind keeps **one weight per person** it knows well, learnt from
//! the life shared: the nights lying near (`moving.circle_near_tiles`),
//! the walks of a group of the day (D56), the fire shared, each its points
//! (`moving.circle_*_points`, each point an hour shared), faded only on a
//! dawn apart (`moving.circle_keep_permille`, about half in a season
//! apart). It is a **limit of memory, weighted**, never a cut:
//! `moving.circle_size` count, the heaviest; twice as many are kept, so a
//! newcomer's count can grow past the weakest. **Kin never fade** (Roberts
//! and Dunbar 2011: closeness to kin holds without contact, to friends it
//! decays), nor leave the memory; but kin are not whole at once: a sister
//! weighs what was lived with her. Who is kin is **known by what was
//! lived** ([`Kinship`], D6 amended 12 December 2026): its own marriage, a
//! birth or a newborn in its mother's arms seen, a pregnancy of its spouse
//! seen, or being told at the evening talk; never read in the world. The
//! weight may go negative; nothing makes it so yet (anger, disputes,
//! later).
//!
//! What a person is to a mind (food per mouth and belonging, 12
//! December 2026; the synthesis
//! `content/ai-reserve/review/vivarium/lot-5/appartenance/synthese-2026-12-12.md`
//! § 5 and 6, the project lead: « Ok, parfait, vas-y »): two numbers
//! learnt, never a label. **Its hours**, the hours awake within earshot
//! held in memory: a night side by side counts for its waking hour, an
//! hour among more than a conversation holds (`moving.talk_size`, about
//! four: Dunbar, Duncan and Nettle 1995) is shared, and the stock keeps
//! `moving.circle_keep_permille` of itself at every dawn, so it holds the
//! recent hours, about a season's (Roberts and Dunbar 2011; B, C). Its
//! **strength** is `h / (h + moving.friend_points)` (Hall 2019, the
//! lead's curve towards 100 %). **Its refuge** is read from the page the
//! mind holds of it ([`super::page`], the appreciation's law 2: what a
//! person made it gain, seen, in the unit of its own needs):
//! `g / (g + half)` ([`Mind::refuge`]; Bowlby 1969; Hazan and Zeifman
//! 1994: a season of nights with one makes half of one). No act is
//! counted here. The hours fade at a dawn apart, and **kin's hours never
//! fall below the highest they reached** (Roberts and Dunbar 2011); the
//! page fades for kin as for anyone. **A spouse is a companion, not kin**
//! (the appreciation's lot 7, 29 December 2026): known as its spouse, held
//! by what was lived with it as anyone is, its hours fading apart. One with an hour held or more is « us »
//! ([`Close::us`]). Nothing here weighs a move: the four lacks of
//! [`super::worlds::ties`] read these numbers. Nobody is read in
//! another's mind, nor in the world: who lives where, alive or not, is
//! what the mind saw or was told.

use super::noted::{Noted, Source};
use super::{Brains, Mind, care_permille, figure_permille};
use crate::content::Content;
use crate::{Body, BodyId, Pos, World};

/// One of its own, as its notebook keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Close {
    /// Who.
    pub(super) who: BodyId,
    /// The hours awake within earshot held in memory, in thousandths of
    /// an hour, faded at each dawn; may go negative.
    pub(super) weight: i32,
    /// Kin: the most hours it ever held of it (it never falls below).
    pub(super) peak: i32,
    /// Kin: a parent, a child, a brother or a sister. Never its spouse,
    /// a companion held by what was lived with it (the appreciation's lot
    /// 7, 29 December 2026).
    pub(super) kin: bool,
    /// A child of its own (kin), cared for by the curve at its age.
    pub(super) child: bool,
    /// The day it was born, as the mind saw its age.
    pub(super) born: i64,
    /// Where it lives, as the mind last knew: where it lay near, the fire
    /// they sat at, or the place it said at a fire it goes to live at.
    /// `None`: never seen living anywhere (met on a walk only).
    pub(super) at: Option<Pos>,
    /// What it kept of it when it last saw it (weighing step 5, 23
    /// December 2026, [`super::others`]): written only at a sighting.
    pub(super) seen: Option<Seen>,
    /// Where it believed it was, stood in sight of, and did not see it:
    /// it believes it is there no more, till it sees it again.
    pub(super) gone_from: Option<Pos>,
    /// It stood in sight of where it last saw it ([`Close::seen`]) and
    /// did not see it: it believes it is there no more, till it sees it
    /// again.
    pub(super) seen_gone: bool,
}

/// One of its own as the mind last saw it (weighing step 5, 23 December
/// 2026): when and where, and what its body showed then. Nothing here is
/// read of the other out of its sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Seen {
    /// The tick of the sighting.
    pub(super) tick: u64,
    /// Where it stood.
    pub(super) at: Pos,
    /// The hunger it showed ([`crate::Condition::hunger_shown`]): its
    /// appetite, in thousandths of a point.
    pub(super) hunger: i64,
    /// Its size, per mille of a grown body's.
    pub(super) size: u32,
}

/// Where one of its own was seen lying by night (weighing step 5, 23
/// December 2026): a counted belief of where it sleeps, never a rule. The
/// nights it lay near the mind at that place, and the last of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Bed {
    pub(super) who: BodyId,
    pub(super) at: Pos,
    pub(super) nights: u32,
    pub(super) last: u32,
}

impl Close {
    /// Where the mind believes it is now, by where it lives
    /// ([`Close::at`]), a fact it verified correcting the belief: stood in
    /// sight of that place and not seeing it there ([`Close::gone_from`],
    /// [`super::others::see_own`]), it no longer believes it there now,
    /// till it sees it again or learns where it lives. Where it believes
    /// it LIVES is another belief, which one absence does not strike
    /// ([`Mind::lives_at`]).
    pub(super) fn believed_at(&self) -> Option<Pos> {
        self.at.filter(|&at| self.gone_from != Some(at))
    }

    /// Where the mind believes it is by its last sighting
    /// ([`Close::seen`]), the same fact correcting the same belief: stood
    /// in sight of that place and not seeing it there
    /// ([`Close::seen_gone`], [`super::others::see_own`]), it no longer
    /// believes it there, till it sees it again. The sighting itself (when,
    /// what its body showed) stays what it saw.
    pub(super) fn last_seen(&self) -> Option<Seen> {
        self.seen.filter(|_| !self.seen_gone)
    }

    /// One newly in its notebook: `hours` lived, nothing else.
    fn new(who: BodyId, hours: i32, (kin, child): (bool, bool), born: i64) -> Self {
        Self {
            who,
            weight: hours,
            peak: if kin { hours } else { 0 },
            kin,
            child,
            born,
            at: None,
            seen: None,
            gone_from: None,
            seen_gone: false,
        }
    }

    /// A dawn it lived nothing with it: its hours keep `keep` per mille
    /// of themselves ([`Mind::circle_dawn`]).
    pub(super) fn apart(&mut self, keep: i64) {
        self.weight = i32::try_from(i64::from(self.weight) * keep / 1000).unwrap_or(self.weight);
    }

    /// A notebook's order: kin first, then the heaviest, the lower number
    /// at a tie.
    pub(super) fn rank(own: &mut [Close]) {
        own.sort_unstable_by(|a, b| {
            b.kin
                .cmp(&a.kin)
                .then(b.weight.cmp(&a.weight))
                .then(a.who.cmp(&b.who))
        });
    }

    /// The members of the notebook `own` that count ([`Mind::circle`]),
    /// `own` in a notebook's order ([`Close::rank`]).
    pub(super) fn circle<'a>(
        own: &'a [Close],
        rules: &Content,
    ) -> impl Iterator<Item = &'a Close> + 'a {
        let size = usize::try_from(rules.needs.moving.circle_size).unwrap_or(usize::MAX);
        let mut others = 0;
        own.iter().filter(move |c| {
            if c.kin {
                return true;
            }
            others += 1;
            others <= size
        })
    }

    /// Whether anything is held of it: kin, or a count not forgotten.
    pub(super) fn held(&self) -> bool {
        self.kin || self.weight != 0
    }

    /// The hours it holds of it, in thousandths: kin never under their
    /// highest.
    pub(super) fn hours(&self) -> i64 {
        i64::from(if self.kin {
            self.weight.max(self.peak)
        } else {
            self.weight
        })
    }

    /// The strength of the tie, per mille: `h / (h + moving.friend_points)`
    /// over its hours held (Hall 2019); negative hours, the same pushing
    /// away.
    pub(super) fn strength(&self, rules: &Content) -> i64 {
        let half = i64::from(rules.needs.moving.friend_points.max(1)) * 1000;
        let h = self.hours();
        let s = h.abs() * 1000 / (h.abs() + half);
        if h < 0 { -s } else { s }
    }

    /// Held as « us » (the synthesis § 2.2; D, C): an hour or more shared
    /// and not forgotten.
    pub(super) fn us(&self) -> bool {
        self.hours() >= 1000
    }
}

/// A mind's figure and what it holds of its intimate need (E2 of the
/// cell, [`Mind::attachment`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Attachment {
    /// Its figure, if it holds a gain seen of anyone.
    pub(super) figure: Option<BodyId>,
    /// The figure's part of its intimate need, per mille: its refuge (the
    /// child's raised by the curve, D69). Only the figure fills it; the
    /// others fill the rest.
    pub(super) part: i64,
    /// What the figure's part weighs, in percent of the need: its
    /// attachment, at least its sociability.
    pub(super) weight: i64,
}

/// What one dawn gave a mind of another: the hours, where
/// the other lives as it sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shared {
    pub(super) who: BodyId,
    /// Hours awake within earshot, in thousandths.
    pub(super) points: u32,
    /// Where it saw it live, if it did.
    pub(super) at: Option<Pos>,
    /// The day it was born, as seen.
    pub(super) born: i64,
    /// Where it saw it lying last night, near it, if it did (the nights
    /// lived with it, [`Mind::beds_dawn`]).
    pub(super) lay: Option<Pos>,
}

/// How one is kin to a mind, as it learnt it (D6, amended 12 December
/// 2026): by what it lived or was told, never by the world's register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kinship {
    /// Its spouse: its own wedding, lived.
    Spouse,
    /// One of its parents: born of her, or told by the parent.
    Parent,
    /// A child of its own: borne, seen newborn in its mother's arms when
    /// it saw her with child as its spouse, or told.
    Child,
    /// A brother or a sister: seen newborn in its own parent's arms, or
    /// told by that parent.
    Sibling,
    /// A child of its child: told by its child. Not of the notebook's kin
    /// (parents, children, brothers and sisters).
    Grandchild,
}

impl Kinship {
    /// Whether one known so is kin in the notebook ([`Close::kin`]): a
    /// parent, a child, a brother or a sister. A spouse is known as its
    /// spouse and held as anyone is, by what was lived with it (the
    /// appreciation's lot 7, 29 December 2026); a grandchild is known,
    /// nothing more.
    pub(super) fn of_notebook(self) -> bool {
        matches!(self, Self::Parent | Self::Child | Self::Sibling)
    }
}

impl Mind {
    /// The dawn of its notebook: the life shared last night and yesterday
    /// adds (`lived`, each other once); every count of one it lived
    /// nothing with keeps `moving.circle_keep_permille` of itself (the
    /// recent hours: forgotten apart, never while lived together, decision
    /// 1 of the whisper audit), kin never under the most they reached. The memory keeps its kin and the
    /// heaviest others, twice `moving.circle_size` at most; `alive` says
    /// who it believes alive (N8: a death not learnt is not known).
    pub(super) fn circle_dawn(
        &mut self,
        rules: &Content,
        lived: &[Shared],
        alive: &dyn Fn(BodyId) -> bool,
    ) {
        let moving = &rules.needs.moving;
        let size = usize::try_from(moving.circle_size).unwrap_or(usize::MAX);
        if size == 0 {
            self.own.clear();
            return;
        }
        let keep = i64::from(moving.circle_keep_permille.min(1000));
        self.own.retain(|c| alive(c.who));
        self.expecting.retain(|&(m, _)| alive(m));
        self.others.forget(&alive);
        for c in self
            .own
            .iter_mut()
            .filter(|c| lived.iter().all(|s| s.who != c.who))
        {
            c.apart(keep);
        }
        let points = |p: u32| i32::try_from(p).unwrap_or(i32::MAX);
        for s in lived {
            if let Some(c) = self.own.iter_mut().find(|c| c.who == s.who) {
                c.weight = c.weight.saturating_add(points(s.points));
                if s.at.is_some() {
                    c.at = s.at;
                    c.gone_from = None;
                }
            } else {
                let kin = self
                    .known_kin
                    .iter()
                    .any(|k| k.0 == s.who && k.1.of_notebook());
                let child = self
                    .known_kin
                    .iter()
                    .any(|k| k.0 == s.who && k.1 == Kinship::Child);
                let mut c = Close::new(s.who, points(s.points), (kin, child), s.born);
                c.at = s.at;
                self.own.push(c);
            }
        }
        for c in self.own.iter_mut().filter(|c| c.kin) {
            c.peak = c.peak.max(c.weight);
        }
        self.own.retain(Close::held);
        Close::rank(&mut self.own);
        let kin = self.own.iter().filter(|c| c.kin).count();
        self.own
            .truncate(kin.saturating_add(size.saturating_mul(2)));
    }

    /// What last night showed it of where its own sleep (weighing step 5,
    /// 23 December 2026): each it lay near (`lived`'s `lay`) counts a
    /// night at that place, a place within `near` tiles of one it counted
    /// being that one; the beds of those no longer in its notebook go
    /// with them. A mother believes her child sleeps at camp because she
    /// saw it lying there, night after night.
    pub(super) fn beds_dawn(&mut self, lived: &[Shared], near: i32, day: u32) {
        for s in lived {
            let Some(at) = s.lay else {
                continue;
            };
            if let Some(b) = self
                .beds
                .iter_mut()
                .find(|b| b.who == s.who && super::within(b.at, at, near))
            {
                b.nights = b.nights.saturating_add(1);
                b.last = day;
            } else {
                self.beds.push(Bed {
                    who: s.who,
                    at,
                    nights: 1,
                    last: day,
                });
            }
        }
        let own = &self.own;
        self.beds.retain(|b| own.iter().any(|c| c.who == b.who));
    }

    /// Where it believes `who` sleeps tonight (weighing step 5, 23
    /// December 2026): the place it saw it lying the most nights, each
    /// counted less as it ages, as its notes of a place are
    /// ([`super::belief::aged`]: halved at a season's age); none with no
    /// night lived.
    pub(super) fn bed_of(&self, who: BodyId, today: u32, season: u32) -> Option<Pos> {
        self.beds
            .iter()
            .filter(|b| b.who == who)
            .max_by_key(|b| {
                (
                    super::belief::aged(
                        u64::from(b.nights) * 1000,
                        today.saturating_sub(b.last),
                        season,
                    ),
                    b.last,
                )
            })
            .map(|b| b.at)
    }

    /// The members of its notebook that count: all its kin and the
    /// `moving.circle_size` heaviest others.
    pub(super) fn circle<'a>(&'a self, rules: &Content) -> impl Iterator<Item = &'a Close> + 'a {
        Close::circle(&self.own, rules)
    }

    /// What one dawn showed it of its kin (D6, amended 12 December 2026:
    /// known by what was lived, never read in the world): its spouse, its
    /// own wedding lived (`spouse`); a newborn it lay near in the arms of
    /// one it knows its parent, a brother or a sister.
    ///
    /// **The father is a belief** (29 December 2026; the project lead:
    /// « Je crois que c'est mon enfant, jusqu'à sa naissance, parce qu'à
    /// sa naissance, je fais une pesée. Est-ce que c'est à peu près la
    /// durée de quand j'ai couché avec elle? Si la réponse est oui, alors
    /// c'est mon enfant. » Before, the written spouse who saw her with
    /// child held it his, and the heads read the world's register
    /// besides). Nobody perceives who fathered a child. **Until the
    /// birth**, a man (`man`) who sees a woman with child as she lay near
    /// him or sat at his talk (her belly, when her body shows it:
    /// [`World::shows_with_child`]) believes the child to come his if he
    /// still holds an act for two made with her
    /// ([`super::page::Pages::act`]) and holds that a child comes of an
    /// act ([`super::child::Lore::holds`]): when the child began is read
    /// by no head. **At the birth as he sees it** (the newborn in her
    /// arms, its age evident), he counts back: a child takes so many
    /// journées to come, **as his own head holds it**
    /// ([`super::child::Lore::length`]: lived, told at the fire, or his
    /// people's word; one who holds none counts nothing back), so it
    /// began about that long before it was born, « about » being the
    /// body's own `window`; an act of his with her there, and the child
    /// is his, whole, one success of what an act gives; none, and it is
    /// not, the belief he held of the child to come dropped.
    /// Several men may hold one child theirs, or none. How many children
    /// to come it began to believe its own.
    pub(super) fn note_kin(
        &mut self,
        world: &World,
        rules: &Content,
        (spouse, man): (Option<BodyId>, bool),
        lived: &[Shared],
        (window, at): (i64, super::soi::At),
    ) -> u64 {
        if let Some(s) = spouse {
            self.learn_kin(s, Kinship::Spouse, world.body(s).map_or(0, Body::born_day));
        }
        let mut expected = 0;
        let pregnancy = self.child.length(at);
        for s in lived {
            let Some(other) = world.body(s.who) else {
                continue;
            };
            if man
                && world.shows_with_child(rules, other)
                && self.child.holds(at)
                && !self.expecting.iter().any(|e| e.0 == s.who)
                && self.pages.acts_with(s.who).next().is_some()
            {
                self.expecting.push((s.who, world.today()));
                self.sequels.pending.push(Noted::of(Source::Child, 0, true));
                expected += 1;
            }
            // A newborn seen in the arms of who carries it.
            let Some(carrier) = other.carried_by() else {
                continue;
            };
            let born = other.born_day();
            if self.knows_kin(carrier, Kinship::Parent) {
                self.learn_kin(s.who, Kinship::Sibling, born);
            }
            // The birth seen: he counts back from the newborn's age, by
            // the length he holds.
            let span = pregnancy
                .filter(|_| man && !self.known_kin.iter().any(|k| k.0 == s.who))
                .map(|p| {
                    let began = born.saturating_sub(p);
                    (began.saturating_sub(window), began)
                });
            let his =
                span.is_some_and(|span| !self.pages.acts_gave(span, &|w| w == carrier).is_empty());
            if let Some(at) = self
                .expecting
                .iter()
                .position(|&(m, since)| m == carrier && born >= since)
            {
                self.expecting.remove(at);
                self.sequels
                    .pending
                    .push(Noted::of(Source::Child, 0, false));
            }
            if his {
                self.child.act(true, at);
                self.learn_kin(s.who, Kinship::Child, born);
                // The one he saw carrying it is its other parent to him
                // ([`super::child::Others`]).
                self.others.hold(s.who, carrier);
            }
        }
        expected
    }

    /// Those it knows as its `kinship`.
    pub(super) fn kin_known(&self, kinship: Kinship) -> impl Iterator<Item = BodyId> + '_ {
        self.known_kin
            .iter()
            .filter(move |k| k.1 == kinship)
            .map(|k| k.0)
    }

    /// Whether it knows `who` as its parent or its child.
    pub(super) fn knows_lineage(&self, who: BodyId) -> bool {
        self.knows_kin(who, Kinship::Parent) || self.knows_kin(who, Kinship::Child)
    }

    /// Whether it knows `who` as its `kinship`.
    pub(super) fn knows_kin(&self, who: BodyId, kinship: Kinship) -> bool {
        self.known_kin.contains(&(who, kinship))
    }

    /// It learns `who`, born on `born`, is its `kinship` (D6): known from
    /// now on; a parent, a child, a brother or a sister in its notebook as
    /// kin (never faded nor forgotten), with what they lived, nothing
    /// more. A spouse is known as its spouse and nothing is written in
    /// the notebook: what was lived with it holds it there, as anyone.
    pub(super) fn learn_kin(&mut self, who: BodyId, kinship: Kinship, born: i64) {
        if self.known_kin.iter().any(|k| k.0 == who) {
            return;
        }
        self.known_kin.push((who, kinship));
        if !kinship.of_notebook() {
            return;
        }
        let child = kinship == Kinship::Child;
        match self.own.iter_mut().find(|c| c.who == who) {
            Some(c) => {
                (c.kin, c.child) = (true, child);
                c.peak = c.weight;
            }
            None => self.own.push(Close::new(who, 0, (true, child), born)),
        }
    }

    /// The nights it lay with `who`, its spouse, before the world
    /// began (the founders' start kit, [`super::founders_nights`]), in
    /// thousandths of a night: written on the page it holds of it as a
    /// night with one companion writes in play, the company of its night
    /// filled ([`Mind::full_night`]); and where `who` lay the last of
    /// those nights, `at`, where it lives as the mind knows (a night lain
    /// near leaves it so in play, [`Brains::feel_own`]): the memory of one
    /// it lay near, in its notebook with no hour drawn yet, as a night
    /// lain near leaves one there.
    pub(super) fn nights_before(
        &mut self,
        rules: &Content,
        (who, born): (BodyId, i64),
        nights: i64,
        at: Option<Pos>,
    ) {
        if nights <= 0 {
            return;
        }
        let good = nights.saturating_mul(self.full_night(rules)) / 1000;
        if let Some(c) = self.own.iter_mut().find(|c| c.who == who) {
            c.at = c.at.or(at);
        } else {
            let mut c = Close::new(who, 0, (false, false), born);
            c.at = at;
            self.own.push(c);
        }
        self.pages.before(who, good);
    }

    /// Whether the mind doubts that `c` lives at `at` (D79 amended, 28
    /// December 2026): it stood in sight of that place and did not see it
    /// there ([`Close::gone_from`]), AND it has been away from the fire
    /// longer than the mind has known it to stay away and come back
    /// ([`super::search::KinSeen::away_beyond_usual`], the lived belief of
    /// its absences). One absence says « it is out », never « it lives
    /// here no more ». One of which the mind holds no such lived belief
    /// is never doubted by an absence.
    pub(super) fn home_doubted(&self, c: &Close, at: Pos, day: u32) -> bool {
        c.gone_from == Some(at)
            && self
                .kin
                .get(&c.who)
                .is_some_and(|k| k.away_beyond_usual(day))
    }

    /// Where the mind believes `who` LIVES on `day` ([`Close::at`]: a
    /// night lain near, a fire's talk shared, « I go to live there »
    /// heard), unless it doubts it ([`Mind::home_doubted`]): then it knows
    /// no place of it, till it sees it again or learns where it lives.
    pub(super) fn lives_at(&self, who: BodyId, day: u32) -> Option<Pos> {
        self.lives_at_in(&self.own, who, day)
    }

    /// [`Mind::lives_at`], its notebook read as `own`.
    pub(super) fn lives_at_in(&self, own: &[Close], who: BodyId, day: u32) -> Option<Pos> {
        let c = own.iter().find(|c| c.who == who)?;
        c.at.filter(|&at| !self.home_doubted(c, at, day))
    }

    /// What one companion alone fills of its night's company, as its
    /// weighing prices it, in millionths of a day of need
    /// ([`crate::content::Company::lacking_permille`]: its need of
    /// company over the number that is enough for it). A head with no
    /// need of company has no night to count by: it takes the one of a
    /// head of middling sociability (50), a stand-in, named.
    pub(super) fn full_night(&self, rules: &Content) -> i64 {
        let company = &rules.needs.company;
        let of = |s: u8| {
            company
                .lacking_permille(s, 0)
                .saturating_sub(company.lacking_permille(s, 1))
        };
        let night = match of(self.sociable) {
            0 => of(50),
            n => n,
        };
        i64::try_from(night.saturating_mul(1000)).unwrap_or(i64::MAX)
    }

    /// The refuge `who` is to it, per mille: `g / (g + half)` over the
    /// good it holds of that person on its page, every need summed (the
    /// appreciation's law 2: what a person made it gain, seen, makes what
    /// that person is worth to it). The half is a duration with a source,
    /// `moving.help_half` nights with one companion (a season: Bowlby
    /// 1969; Hazan and Zeifman 1994, a partner of about two years is the
    /// adult's figure), each at what such a night fills of its own need
    /// ([`Mind::full_night`]). Where nobody needs company there is no
    /// night to count by: no refuge. **The harm it holds of that person
    /// is read** (the appreciation's lot 6, 29 December 2026): taken off
    /// the good at its fear of losing ([`Mind::loss_percent`]: what was
    /// its own and taken), never below nothing
    /// ([`super::page::Pages::net`]).
    pub(super) fn refuge(&self, rules: &Content, who: BodyId) -> i64 {
        let half = i64::from(rules.needs.moving.help_half).saturating_mul(self.full_night(rules));
        if half <= 0 {
            return 0;
        }
        let g = i128::from(self.pages.net(who, self.loss_percent(rules)));
        i64::try_from(g * 1000 / (g + i128::from(half))).unwrap_or(1000)
    }

    /// One of its own said at a fire it goes to live at `to` (lot D2):
    /// the mind knows it lives there now.
    pub(super) fn own_lives_at(&mut self, who: BodyId, to: Pos) {
        if let Some(c) = self.own.iter_mut().find(|c| c.who == who) {
            c.at = Some(to);
            c.gone_from = None;
        }
    }

    /// Its figure as its notebook holds it, among those `alive` says it
    /// believes alive (E2 of the cell, 16 December 2026; the study
    /// `content/ai-reserve/review/plan/bloc-4/decider-ensemble-2026-12-15.md`
    /// § 4, L3; Weiss 1973, Hazan and Zeifman 1994: an adult's figure is
    /// the one it turns to, most often its mate, and the loneliness of its
    /// absence is not filled by friends or children). The one of its own
    /// whose refuge, the good it holds of it, is the greatest; the child's
    /// figure of D69 (taken while it depended) with its attachment by the
    /// curve at its age, as before. Nothing names a spouse: a widow's
    /// figure may be her sister, a young one's still its mother.
    pub(super) fn attachment(
        &self,
        world: &World,
        rules: &Content,
        body: &Body,
        alive: &dyn Fn(BodyId) -> bool,
    ) -> Attachment {
        self.attachment_in(&self.own, world, rules, body, alive)
    }

    /// [`Mind::attachment`], its notebook read as `own`.
    pub(super) fn attachment_in(
        &self,
        own: &[Close],
        world: &World,
        rules: &Content,
        body: &Body,
        alive: &dyn Fn(BodyId) -> bool,
    ) -> Attachment {
        let child = figure_permille(world, rules, (body, self));
        let social = i64::from(self.sociable.min(100));
        let mut best: Option<(i64, BodyId)> = None;
        for c in Close::circle(own, rules).filter(|c| c.who != body.id() && alive(c.who)) {
            let mut r = self.refuge(rules, c.who);
            if self.figure == Some(c.who) {
                r = r.max(child);
            }
            if r > 0 && best.is_none_or(|(b, w)| r > b || (r == b && c.who < w)) {
                best = Some((r, c.who));
            }
        }
        let Some((part, who)) = best else {
            return Attachment {
                figure: None,
                part: 0,
                weight: social,
            };
        };
        // The attachment, a law of the brain (D69, the project lead, 8
        // December 2026: « c'est la loi de l'attachement… une loi du
        // cerveau »): whole whatever its sociability. The child's by the
        // curve at its age, never below its innate attachment, which it
        // has from birth; the grown one's by that innate attachment alone,
        // the curve being the child's bond to those who raised it.
        let innate = i64::from(self.attach.min(100));
        let held = if self.figure == Some(who) {
            innate.max(child / 10)
        } else {
            innate
        };
        Attachment {
            figure: Some(who),
            part: part.min(1000),
            weight: social.max(held),
        }
    }

    /// Where each of its own stands among `body`'s ties, 1 the heaviest,
    /// by what each fills alone ([`Mind::tie_with`]), the lower number
    /// first at a tie; `alive`: whom it believes alive.
    pub(super) fn ranks(
        &self,
        world: &World,
        rules: &Content,
        body: &Body,
        (held, alive): (&Attachment, &dyn Fn(BodyId) -> bool),
    ) -> Vec<(BodyId, u64)> {
        let mut ties: Vec<(i64, BodyId)> = self
            .circle(rules)
            .filter(|c| c.who != body.id() && alive(c.who))
            .map(|c| (self.tie_with(world, rules, held, c), c.who))
            .collect();
        ties.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        ties.into_iter()
            .zip(1u64..)
            .map(|((_, who), n)| (who, n))
            .collect()
    }

    /// What `c`, one of its own, fills alone of `body`'s needs a
    /// journée, in per mille of a day of need (food per mouth and
    /// belonging, 12 December 2026): its refuge (its figure: the figure's
    /// part at its attachment, E2 of the cell) of the intimate need, its
    /// strength over the scale of the relational one, both by the
    /// sociability; a child of its own, its own needs whole (a day of
    /// food, its three needs) at its care by the curve at its age (D69).
    /// What it would lose with it alone if nobody else filled them: the
    /// measure of a person, for « je viens si tu viens », a death seen and
    /// the rank of its ties (E1). A move weighs the needs whole
    /// ([`super::worlds::ties`]), never these sums.
    pub(super) fn tie_of(&self, world: &World, rules: &Content, body: &Body, c: &Close) -> i64 {
        let held = self.attachment(world, rules, body, &|_| true);
        self.tie_with(world, rules, &held, c)
    }

    /// [`Mind::tie_of`] with its attachment read once.
    pub(super) fn tie_with(
        &self,
        world: &World,
        rules: &Content,
        held: &Attachment,
        c: &Close,
    ) -> i64 {
        let m = &rules.needs.moving;
        let social = i64::from(self.sociable.min(100));
        let (refuge, attached) = if held.figure == Some(c.who) {
            (held.part, held.weight)
        } else {
            (self.refuge(rules, c.who), social)
        };
        let scale = i64::from(m.relational_scale.max(1));
        let mut tie = i64::from(m.intimate_permille) * refuge / 1000 * attached / 100
            + i64::from(m.relational_permille) * c.strength(rules) / scale / 1000 * social / 100;
        if c.child {
            let days = u64::try_from(world.today() - c.born).unwrap_or(0);
            let age = days * 1000 / u64::from(world.calendar().days_per_age_year().max(1));
            let whole = 1000
                + i64::from(m.intimate_permille)
                + i64::from(m.relational_permille)
                + i64::from(m.collective_permille);
            tie += whole * i64::try_from(care_permille(rules, self, age)).unwrap_or(0) / 1000;
        }
        tie
    }

    /// The tests' memory of `nights` nights (in thousandths) lain with
    /// `who` alone: their company on the page it holds of it, as the
    /// founders' kit writes it.
    #[cfg(test)]
    pub(super) fn lay_with(&mut self, rules: &Content, who: BodyId, nights: i64) {
        let good = nights.saturating_mul(self.full_night(rules)) / 1000;
        self.pages.before(who, good);
    }

    /// Whether `who` is the one it holds as its refuge: its figure by
    /// its own notebook ([`Mind::attachment`]), never the world's label
    /// (lot 9, step 4, 30 December 2026: before, its readers read the
    /// world's spouse).
    pub(super) fn refuge_is(
        &self,
        world: &World,
        rules: &Content,
        body: &Body,
        who: BodyId,
    ) -> bool {
        self.attachment(world, rules, body, &|_| true).figure == Some(who)
    }

    /// The tests' refuge: `who` in its notebook, with the memory of a
    /// cycle of nights lain with it alone ([`Mind::lay_with`]).
    #[cfg(test)]
    pub(super) fn holds_as_refuge(&mut self, rules: &Content, who: BodyId) {
        self.own.push(Close::new(who, 50_000, (false, false), 0));
        self.lay_with(rules, who, 16_000);
    }

    /// One of its own by who it is, as its notebook keeps it.
    pub(super) fn close(&self, who: BodyId) -> Option<&Close> {
        self.own.iter().find(|c| c.who == who)
    }
}

/// One of a mind's own as read for the measures: who, the hours held (in
/// thousandths), kin, what it fills alone a journée (`Mind::tie_of`), and
/// the refuge it is to it (per mille).
pub type OwnHeld = (BodyId, i32, bool, i64, i64);

/// Each mind with its own as read for the measures.
pub type CirclesHeld = Vec<(BodyId, Vec<OwnHeld>)>;

impl Brains {
    /// The men who hold `child` their child, as their own heads do (a
    /// measure: never the source of a decision).
    #[must_use]
    pub fn hold_theirs(&self, world: &World, child: BodyId) -> Vec<BodyId> {
        self.minds
            .iter()
            .filter(|(id, mind)| {
                mind.knows_kin(child, Kinship::Child)
                    && world
                        .body(**id)
                        .is_some_and(|b| b.sex() == crate::Sex::Male)
            })
            .map(|(&id, _)| id)
            .collect()
    }

    /// Each mind's own as it keeps them, kin first then the heaviest:
    /// who, the count of the life shared, kin, its weight a journée (the
    /// groups held in minds, lots 0 and 1, 12 December 2026). A reading
    /// for the vivarium's measures, never the source of a decision.
    #[must_use]
    pub fn circles_held(&self, world: &World, rules: &Content) -> CirclesHeld {
        self.minds
            .iter()
            .filter_map(|(&id, mind)| {
                let body = world.body(id)?;
                let own = mind
                    .own
                    .iter()
                    .map(|c| {
                        (
                            c.who,
                            c.weight,
                            c.kin,
                            mind.tie_of(world, rules, body, c),
                            mind.refuge(rules, c.who),
                        )
                    })
                    .collect();
                Some((id, own))
            })
            .collect()
    }
}

/// Each mind's figure and its own in the order of their ties, as read for
/// the measures: the mind, the one it turns to if any, its own from the
/// heaviest tie.
pub type StandingsHeld = Vec<(BodyId, Option<BodyId>, Vec<BodyId>)>;

impl Brains {
    /// Each mind's figure (`Mind::attachment`) and its own by the rank
    /// of their ties (`Mind::ranks`, 1 first), nobody held dead, as the
    /// night's reading does (the appreciation's lot 1, 24 December 2026:
    /// where each of a couple stands on the other's page). A reading for
    /// the vivarium's measures, never the source of a decision.
    #[must_use]
    pub fn standings_held(&self, world: &World, rules: &Content) -> StandingsHeld {
        self.minds
            .iter()
            .filter_map(|(&id, mind)| {
                let body = world.body(id)?;
                let held = mind.attachment(world, rules, body, &|_| true);
                let own = mind
                    .ranks(world, rules, body, (&held, &|_| true))
                    .into_iter()
                    .map(|(who, _)| who)
                    .collect();
                Some((id, held.figure, own))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(who: u32, hours: i32, kin: bool) -> Close {
        Close::new(BodyId(who), hours * 1000, (kin, false), 0)
    }

    fn rules() -> Content {
        let mut rules = Content::sample();
        rules.needs.moving = crate::content::Moving::placeholders();
        rules.needs.temperament = crate::content::Temperament::even(1000, 200);
        rules
    }

    fn shared(who: u32, hours: u32) -> Shared {
        Shared {
            who: BodyId(who),
            points: hours * 1000,
            at: None,
            born: 0,
            lay: None,
        }
    }

    #[test]
    fn a_tie_follows_the_curve_of_its_hours_towards_whole_never_reaching_it() {
        let rules = rules();
        // Hall 2019: 50 hours make half; 200 hours four fifths.
        assert_eq!(close(1, 50, false).strength(&rules), 500);
        assert_eq!(close(1, 200, false).strength(&rules), 800);
        assert!(close(1, 5000, false).strength(&rules) < 1000);
        assert_eq!(close(1, 0, true).strength(&rules), 0);
    }

    #[test]
    fn recent_hours_fade_apart_and_kin_hold_their_highest() {
        let rules = rules();
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.learn_kin(BodyId(2), Kinship::Sibling, 0);
        let lived = [shared(1, 100), shared(2, 100)];
        mind.circle_dawn(&rules, &lived, &|_| true);
        let before = mind.close(BodyId(1)).unwrap().strength(&rules);
        // A season of dawns apart: the friend fades to about half its
        // hours, the sister holds the most she reached.
        for _ in 0..16 {
            mind.circle_dawn(&rules, &[], &|_| true);
        }
        let friend = mind.close(BodyId(1)).unwrap();
        let sister = mind.close(BodyId(2)).unwrap();
        assert!(
            (45_000..=55_000).contains(&friend.hours()),
            "{}",
            friend.hours()
        );
        assert!(friend.strength(&rules) < before);
        assert_eq!(sister.hours(), 100_000);
        assert_eq!(sister.strength(&rules), before);
        // Lived with, nothing fades (decision 1 of the whisper audit): an
        // hour each journée for ten cycles, the tie near whole, never
        // whole.
        let mut mind = Mind::new(Pos::new(0, 0));
        for _ in 0..640 {
            mind.circle_dawn(&rules, &[shared(1, 1)], &|_| true);
        }
        let c = mind.close(BodyId(1)).unwrap();
        assert_eq!(c.hours(), 640_000);
        assert!(
            (900..1000).contains(&c.strength(&rules)),
            "{}",
            c.strength(&rules)
        );
    }

    #[test]
    fn the_good_seen_of_one_makes_its_refuge_and_an_hour_held_makes_us() {
        use super::super::page::{Cause, Need, Tally};
        let mut rules = rules();
        rules.needs.company = crate::content::Company::placeholders();
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.sociable = 60;
        let night = mind.full_night(&rules);
        assert!(night > 0);
        let mut tally = Tally::default();
        // Sixteen nights with one companion: half a refuge (Hazan and
        // Zeifman), whatever the head's own need of company.
        let one = [Cause::Seen(BodyId(1))];
        for _ in 0..16 {
            mind.pages.moved(Need::Company, night, &one, &mut tally);
        }
        assert_eq!(mind.refuge(&rules, BodyId(1)), 500);
        mind.sociable = 20;
        let lone = mind.full_night(&rules);
        assert!(lone > 0 && lone != night);
        mind.pages.moved(
            Need::Company,
            16 * lone,
            &[Cause::Seen(BodyId(5))],
            &mut tally,
        );
        assert_eq!(mind.refuge(&rules, BodyId(5)), 500);
        // Any need it gained by one counts alike, in the same unit: a
        // meal from its hand worth those nights is the same refuge. No
        // act is named.
        mind.pages.moved(
            Need::Hunger,
            16 * lone,
            &[Cause::Seen(BodyId(6))],
            &mut tally,
        );
        assert_eq!(mind.refuge(&rules, BodyId(6)), 500);
        // A night among many is shared between them: less of each.
        let many = [Cause::Seen(BodyId(7)), Cause::Seen(BodyId(8))];
        mind.pages
            .moved(Need::Company, 16 * lone, &many, &mut tally);
        assert!(mind.refuge(&rules, BodyId(7)) < 500);
        // A harm seen is read: taken off the good at its fear of losing,
        // never below nothing.
        mind.pages
            .moved(Need::Own, -lone, &[Cause::Seen(BodyId(6))], &mut tally);
        let harmed = mind.refuge(&rules, BodyId(6));
        let lost = 16 * lone - lone * mind.loss_percent(&rules) / 100;
        assert_eq!(harmed, lost * 1000 / (lost + 16 * lone));
        assert!(harmed < 500 && harmed > 0, "{harmed}");
        mind.pages
            .moved(Need::Own, -64 * lone, &[Cause::Seen(BodyId(8))], &mut tally);
        assert_eq!(mind.refuge(&rules, BodyId(8)), 0);
        // A dawn apart fades it, kin as anyone.
        mind.learn_kin(BodyId(6), Kinship::Sibling, 0);
        mind.pages.dawn(500, &|_| false);
        assert!(mind.refuge(&rules, BodyId(6)) < harmed);
        // A head with no need of company counts by a middling head's
        // night; where nobody needs company, no refuge.
        mind.sociable = 0;
        assert!(mind.full_night(&rules) > 0);
        let mut none = rules.clone();
        none.needs.company.alone_permille = 0;
        assert_eq!(mind.refuge(&none, BodyId(5)), 0);
        // Hours alone make no refuge.
        mind.circle_dawn(&rules, &[shared(3, 500)], &|_| true);
        assert_eq!(mind.refuge(&rules, BodyId(3)), 0);
        assert!(mind.close(BodyId(3)).unwrap().us());
        assert!(!close(4, 0, false).us());
    }

    #[test]
    fn a_companion_is_held_by_what_was_lived_fed_it_holds_unfed_it_fades() {
        // The appreciation's lot 7 (29 December 2026): a tie that is no
        // longer fed fades, the spouse's as anyone's. A wedding writes
        // nothing in the notebook; it is known, that is all.
        let mut rules = rules();
        rules.needs.company = crate::content::Company::placeholders();
        let (spouse, friend, sister) = (BodyId(1), BodyId(2), BodyId(3));
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.sociable = 60;
        mind.learn_kin(spouse, Kinship::Spouse, 0);
        mind.learn_kin(sister, Kinship::Sibling, 0);
        assert!(mind.knows_kin(spouse, Kinship::Spouse));
        assert!(mind.close(spouse).is_none(), "nothing lived, not held");
        assert!(mind.close(sister).is_some_and(|c| c.kin));
        // The founders' nights: its page, and one it lay near, no hour
        // drawn; nothing lived at the next dawn, it is held no more.
        let mut kit = mind.clone();
        kit.nights_before(&rules, (spouse, 0), 112_000, Some(Pos::new(3, 3)));
        assert_eq!(kit.refuge(&rules, spouse), 875);
        let c = kit.close(spouse).copied().unwrap();
        assert!(!c.kin && c.weight == 0 && c.at == Some(Pos::new(3, 3)));
        kit.circle_dawn(&rules, &[], &|_| true);
        assert!(kit.close(spouse).is_none());
        // Fed, it holds: sixteen dawns lived with the three, the nights
        // with the spouse and the friend each written on its page.
        let keep = i64::from(rules.needs.moving.circle_keep_permille);
        let night = mind.full_night(&rules);
        let lived = [shared(1, 2), shared(2, 2), shared(3, 2)];
        for _ in 0..16 {
            mind.circle_dawn(&rules, &lived, &|_| true);
        }
        mind.pages.before(spouse, 16 * night);
        mind.pages.before(friend, 16 * night);
        let held = |m: &Mind, who| m.close(who).map(Close::hours);
        assert_eq!(held(&mind, spouse), Some(32_000));
        assert!(!mind.close(spouse).unwrap().kin);
        assert_eq!(mind.refuge(&rules, spouse), 500);
        // Unfed, it fades: a season of dawns apart, the spouse's hours
        // and refuge fall as the friend's do, to the same; the sister
        // holds her highest hours (the blood floor, till its own lot).
        for _ in 0..16 {
            mind.circle_dawn(&rules, &[], &|_| true);
            mind.pages.dawn(keep, &|_| false);
        }
        let faded = held(&mind, spouse).unwrap();
        assert!((14_000..=18_000).contains(&faded), "{faded}");
        assert_eq!(held(&mind, friend), Some(faded));
        assert_eq!(held(&mind, sister), Some(32_000));
        let refuge = mind.refuge(&rules, spouse);
        assert!((300..=360).contains(&refuge), "{refuge}");
        assert_eq!(mind.refuge(&rules, friend), refuge);
        // Fed again, it grows again.
        mind.circle_dawn(&rules, &[shared(1, 2)], &|_| true);
        assert_eq!(held(&mind, spouse), Some(faded + 2000));
        // Long unfed, it is forgotten as anyone is; the sister never.
        for _ in 0..400 {
            mind.circle_dawn(&rules, &[], &|_| true);
            mind.pages.dawn(keep, &|_| false);
        }
        assert!(mind.close(spouse).is_none() && mind.close(friend).is_none());
        assert!(mind.close(sister).is_some());
        assert_eq!(mind.refuge(&rules, spouse), 0);
        assert!(mind.knows_kin(spouse, Kinship::Spouse), "still known");
    }

    #[test]
    fn kin_are_known_by_what_was_lived_never_read_in_the_world() {
        let mut mind = Mind::new(Pos::new(0, 0));
        mind.learn_kin(BodyId(4), Kinship::Parent, 0);
        assert!(mind.knows_kin(BodyId(4), Kinship::Parent));
        let c = mind.close(BodyId(4)).copied().unwrap();
        assert!(c.kin && !c.child && c.weight == 0);
        // Learnt once: told again, nothing changes.
        mind.learn_kin(BodyId(4), Kinship::Sibling, 0);
        assert!(!mind.knows_kin(BodyId(4), Kinship::Sibling));
        // A kin it lived nothing with stays in its memory, unfaded.
        let mut rules = Content::sample();
        rules.needs.moving = crate::content::Moving::placeholders();
        rules.needs.temperament = crate::content::Temperament::even(1000, 200);
        mind.circle_dawn(&rules, &[], &|_| true);
        assert!(mind.close(BodyId(4)).is_some());
    }
}
