//! The provisional recorder (step 2): the tissue's layers into
//! [`History`], so the existing pages draw the planet from this step.
//!
//! Each recorded step keeps, cell by cell: the plate (the clusters of
//! joined links, the 254 largest by size, the rest as one), the crust's
//! class, its age, the nature of its edge (read on its yielding links)
//! and its thickness. Every other layer of [`History`] is left at a
//! neutral value (no relief, no pieces, no lines): they belong to the
//! steps that build them.

use super::Globe;
use crate::history::{
    Budget, CAUSES, CONTINENT, History, Motion, NEVER, NO_SEG, NONE, OCEAN, RidgeLog, TrenchLog,
};
use crate::math::ONE;
use crate::sphere::CELLS;
use crate::tissue::Mode;
use crate::today::Kind;

/// The layers of each recorded step.
#[derive(Debug, Clone, Default)]
pub struct Recorder {
    plate: Vec<Vec<u8>>,
    class: Vec<Vec<u8>>,
    age: Vec<Vec<u16>>,
    kind: Vec<Vec<u8>>,
    thick: Vec<Vec<u16>>,
    plates: Vec<usize>,
    continental_km2: Vec<i64>,
    volume: Vec<[i64; 2]>,
}

/// The id kept for every plate past the 254 largest.
const OTHERS: u8 = 254;

/// How much a boundary's nature weighs when a cell has several: closing
/// over sliding over opening.
fn rank(k: Kind) -> u8 {
    match k {
        Kind::Ridge | Kind::Rift => 1,
        Kind::Transform => 2,
        Kind::Trench | Kind::Arc | Kind::Collision => 3,
    }
}

impl Recorder {
    /// Records the globe's state now (a whole planet's grid).
    ///
    /// # Panics
    ///
    /// When the grid is not the whole planet's.
    pub fn record(&mut self, g: &Globe) {
        let n = g.net.len();
        assert_eq!(n, CELLS, "the recorder needs the whole planet");
        let (id, m) = g.plates();
        let mut size = vec![0_usize; m];
        for &p in &id {
            size[p as usize] += 1;
        }
        let mut order: Vec<usize> = (0..m).collect();
        order.sort_by_key(|&p| (std::cmp::Reverse(size[p]), p));
        let mut name = vec![OTHERS; m];
        for (k, &p) in order.iter().take(usize::from(OTHERS)).enumerate() {
            name[p] = k as u8;
        }
        let plate: Vec<u8> = id.iter().map(|&p| name[p as usize]).collect();
        let class: Vec<u8> = (0..n)
            .map(|i| if g.continental(i) { CONTINENT } else { OCEAN })
            .collect();
        let age: Vec<u16> = (0..n)
            .map(|i| g.age_my(i).clamp(0, i64::from(u16::MAX - 1)) as u16)
            .collect();
        // The edge's nature: the strongest of its yielding links' (closing
        // over sliding over opening); closing continent against
        // continent is a collision, any other closing a trench (no slab
        // and no polarity yet); opening in a continent is a rift.
        let mut kind: Vec<Option<Kind>> = vec![None; n];
        for (l, k) in g.net.links.iter().enumerate() {
            let (i, j) = (k.i as usize, k.j as usize);
            let both = g.continental(i) && g.continental(j);
            for c in [i, j] {
                let what = match g.mode[l] {
                    Mode::Holds => continue,
                    Mode::Opens if g.continental(c) => Kind::Rift,
                    Mode::Opens => Kind::Ridge,
                    Mode::Slides => Kind::Transform,
                    Mode::Closes if both => Kind::Collision,
                    Mode::Closes => Kind::Trench,
                };
                if kind[c].is_none_or(|q| rank(q) < rank(what)) {
                    kind[c] = Some(what);
                }
            }
        }
        let kind: Vec<u8> = kind.iter().map(|k| k.map_or(0, |k| k as u8 + 1)).collect();
        // Thickness: the crust's volume over the cell's sheet, tenths of
        // a km.
        let thick: Vec<u16> = (0..n)
            .map(|i| {
                let m3 = i128::from(g.ocean[i]) + i128::from(g.cont[i]);
                let dm = m3 / i128::from(g.area[i].max(1)) / 100;
                dm.clamp(0, i128::from(u16::MAX)) as u16
            })
            .collect();
        let km2: i64 = (0..n)
            .filter(|&i| g.continental(i))
            .map(|i| g.net.area_m2[i] / 1_000_000)
            .sum();
        let vol: i64 = (0..n)
            .map(|i| (i128::from(g.cont[i]) / 1_000_000_000) as i64)
            .sum();
        self.plates.push(m.min(usize::from(OTHERS) + 1));
        self.plate.push(plate);
        self.class.push(class);
        self.age.push(age);
        self.kind.push(kind);
        self.thick.push(thick);
        self.continental_km2.push(km2);
        self.volume.push([vol, 0]);
    }

    /// The recorded steps.
    #[must_use]
    pub fn len(&self) -> usize {
        self.plate.len()
    }

    /// Whether nothing is recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.plate.is_empty()
    }

    /// The history of the recorded steps: the tissue's layers, every
    /// other layer neutral.
    ///
    /// # Panics
    ///
    /// When nothing is recorded.
    #[must_use]
    pub fn finish(self) -> History {
        let steps = self.plate.len();
        assert!(steps > 0, "nothing recorded");
        let last = steps - 1;
        let still = Motion {
            pole: [0, 0, ONE],
            speed_mm: 0,
            omega: [0; 3],
        };
        let motion: Vec<Vec<Motion>> = self.plates.iter().map(|&m| vec![still; m]).collect();
        let turned: Vec<Vec<[i64; 3]>> = self.plates.iter().map(|&m| vec![[0; 3]; m]).collect();
        let cells: Vec<u32> = (0..CELLS as u32).collect();
        let crust: Vec<i64> = self.class[last]
            .iter()
            .map(|&c| if c == OCEAN { -400 } else { 0 })
            .collect();
        let piece: Vec<u8> = self.class[last]
            .iter()
            .map(|&c| if c == OCEAN { NONE } else { 0 })
            .collect();
        History {
            upwelling: [ONE, 0, 0],
            heat_at: vec![vec![0; CELLS]; steps],
            plates_at_start: (0, self.plates[0]),
            terranes: 0,
            unnamed: 0,
            age_my: self.age[last].clone(),
            plate: self.plate,
            class: self.class,
            age: self.age,
            kind: self.kind,
            margin: vec![vec![0; CELLS]; steps],
            home_at: vec![cells.clone(); steps],
            margins_at: vec![vec![0; CELLS]; steps],
            orogeny_at: vec![vec![NEVER; CELLS]; steps],
            thick_at: self.thick,
            high_at: vec![vec![0; CELLS]; steps],
            cause_at: vec![vec![[0; CAUSES]; CELLS]; steps],
            shown_at: vec![vec![0; CELLS]; steps],
            hidden_at: vec![[0; 3]; steps],
            id_at: vec![cells.clone(); steps],
            pieces_at: vec![Vec::new(); steps],
            rough: vec![0; CELLS],
            broad: vec![0; CELLS],
            hotspots: Vec::new(),
            marks_at: vec![Vec::new(); steps],
            motion,
            turned_at: turned,
            continental_km2: self.continental_km2,
            crust_volume: self.volume,
            shortened_km2: vec![0; steps],
            folded_km2: vec![0; steps],
            sutures_pulled: Vec::new(),
            made_km2: vec![0; steps],
            rifts: Vec::new(),
            rifts_at: vec![Vec::new(); steps],
            trenches_at: vec![Vec::new(); steps],
            trench_log: vec![TrenchLog::default(); steps],
            ridges_at: vec![Vec::new(); steps],
            ridge_log: vec![RidgeLog::default(); steps],
            seg_at: vec![vec![NO_SEG; CELLS]; steps],
            welds: Vec::new(),
            accretions: Vec::new(),
            collisions: Vec::new(),
            captures: Vec::new(),
            cut_off: 0,
            built_km2: vec![0; steps],
            sea_at: vec![0; steps],
            silt_at: vec![vec![0; CELLS]; steps],
            laid_at: vec![vec![0; CELLS]; steps],
            budget: vec![Budget::default(); steps],
            lips: Vec::new(),
            journal: vec![Vec::new(); steps],
            home: cells,
            piece,
            margins: vec![0; CELLS],
            orogeny_my: vec![NEVER; CELLS],
            crust,
            field: vec![0; CELLS],
            crust_cut: 0,
            lines_at: vec![Vec::new(); steps],
            rigid_log: Vec::new(),
        }
    }
}
