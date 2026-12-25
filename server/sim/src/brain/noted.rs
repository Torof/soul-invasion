//! What a mind notes (D76, 25 December 2026): the kinds of change the brain
//! already writes down somewhere, each declared here once so that the
//! memory of what follows what ([`super::sequel`]) can take them all
//! through one door without knowing any of them.
//!
//! A note says **who noted it** ([`Source`]), **its own number there** (a
//! kind of plant, a mark of the day), whether the thing **begins or
//! ends**, and what the change **touches** ([`Touch`]): one of its body's
//! gauges, its own apart from it, one of its ties made or lost, or nothing
//! of its own (a thing seen outside it). That last property is the note's
//! own, declared by its noter: the law of the sequel reads it and never
//! the source, and only ever asks whether two notes touch the same thing
//! and whether the brain says what a journée lost of it
//! ([`Touch::sized`]).
//!
//! The season perceived (`causes::Perceived::season`) is no note: it
//! would be the calendar read.

/// A gauge of the body a note is a change of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    /// Its hunger.
    Hunger,
    /// Its thirst.
    Thirst,
    /// Its cold.
    Cold,
    /// Its fat.
    Fat,
}

/// What a change noted touches of the one who notes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Touch {
    /// Nothing of its own: a thing seen or learnt outside it.
    Outside,
    /// One of its body's gauges, felt.
    Gauge(Need),
    /// Its own apart from it: a close one away, missed at night.
    Apart,
    /// One of its ties made or lost: a death, a child coming and born.
    Tie,
}

impl Touch {
    /// Whether the brain already says, at each journée's close, what was
    /// lost of this in the weighing's unit (per mille of a day of need):
    /// the hunger and the thirst left at nightfall, the cold the night
    /// left at the weighing's own price, what its body melted (the energy
    /// the body itself counts taken from it, a day of its need being
    /// 1,000; lot 1c), its own lacking at night (`Brains::close_day`,
    /// `Brains::note_nights`). A thing lived that touches it has a size:
    /// the sum of those, from its beginning to its end
    /// ([`super::sequel`]).
    ///
    /// **None today, and none invented** (25 December 2026): a tie made or
    /// lost (a death, a birth: no beginning and end on a loss). Those keep
    /// the sequel's first counting, apart.
    #[must_use]
    pub fn sized(self) -> bool {
        match self {
            Touch::Gauge(_) | Touch::Apart => true,
            Touch::Tie | Touch::Outside => false,
        }
    }
}

/// Who notes: the places of the brain that already write a change down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// A kind's crop believed come on or ended, seen or told
    /// (`Seasons::learn`); its number is the kind.
    Crop,
    /// A hungry journée: it ate less than half its usual eating
    /// (`store::Stores::day_closed`).
    Lean,
    /// A mark of its day (`Day`): its number is the mark, 0 thin at
    /// nightfall, 1 thirsty at nightfall, 2 cold the night before, 3
    /// hungry at nightfall.
    Day,
    /// A close one missed at its fire, then alive again
    /// (`search::KinSeen`).
    Close,
    /// A close one learnt dead while away (`absences::close_one_dead`).
    Dead,
    /// Its spouse seen with child, then a newborn of its own seen
    /// (`circle`).
    Child,
    /// An objective turned out far worse than usual (`expect`); its
    /// number is the objective's kind.
    Worse,
}

/// The marks of a day, by their number at [`Source::Day`].
pub const DAY_MARKS: [(&str, Need); 4] = [
    ("thin", Need::Fat),
    ("thirsty", Need::Thirst),
    ("cold", Need::Cold),
    ("hungry", Need::Hunger),
];

impl Source {
    /// Every source that exists: the guard test of the sequel walks them.
    pub const ALL: [Source; 7] = [
        Source::Crop,
        Source::Lean,
        Source::Day,
        Source::Close,
        Source::Dead,
        Source::Child,
        Source::Worse,
    ];

    /// Its name in the measures.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Source::Crop => "crop",
            Source::Lean => "lean",
            Source::Day => "day",
            Source::Close => "close",
            Source::Dead => "dead",
            Source::Child => "child",
            Source::Worse => "worse",
        }
    }

    /// What a note of this source numbered `what` touches. A crop is seen
    /// outside oneself. A result far worse than usual is a gap from an
    /// expectation, neither a gauge nor a tie: it cannot carry the
    /// property honestly and stays a sign.
    fn touch(self, what: u16) -> Touch {
        match self {
            Source::Crop | Source::Worse => Touch::Outside,
            Source::Lean => Touch::Gauge(Need::Hunger),
            Source::Day => DAY_MARKS
                .get(usize::from(what))
                .map_or(Touch::Outside, |m| Touch::Gauge(m.1)),
            Source::Close => Touch::Apart,
            Source::Dead | Source::Child => Touch::Tie,
        }
    }
}

/// A change a mind noted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Noted {
    /// Who noted it.
    pub source: Source,
    /// Its own number at its noter.
    pub what: u16,
    /// It begins; else it ends.
    pub begins: bool,
    /// What it touches of the one who notes it.
    pub touch: Touch,
}

impl Noted {
    /// The note of `source` numbered `what`, beginning or ending.
    #[must_use]
    pub fn of(source: Source, what: u16, begins: bool) -> Self {
        Noted {
            source,
            what,
            begins,
            touch: source.touch(what),
        }
    }

    /// The same thing's other end.
    #[must_use]
    pub fn other_end(self) -> Self {
        Noted {
            begins: !self.begins,
            ..self
        }
    }
}
