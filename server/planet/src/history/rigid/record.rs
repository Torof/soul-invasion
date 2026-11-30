//! What the rigid model leaves: the layers the rest of the generator
//! reads (each cell's plate, crust, age, height, ...), sampled from the
//! shapes at each step, and the lines themselves, for the drawing.

use super::*;

/// A ridge (see [`LineShape::kind`]).
pub const LINE_RIDGE: u8 = 0;
/// A trench.
pub const LINE_TRENCH: u8 = 1;
/// A front (a transform or a closing edge that holds).
pub const LINE_FRONT: u8 = 2;
/// A collision.
pub const LINE_COLLISION: u8 = 3;

/// A line of the network at a step, as the model holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineShape {
    /// [`LINE_RIDGE`], [`LINE_TRENCH`], [`LINE_FRONT`] or
    /// [`LINE_COLLISION`].
    /// Its kind, one of the `LINE_*`.
    pub kind: u8,
    /// The plate on its left.
    pub left: u8,
    /// The plate on its right.
    pub right: u8,
    /// A trench or a collision: whether the left plate sinks.
    /// For a trench or a collision: the left plate sinks.
    pub sinks_left: bool,
    /// Its name (kept while it lives) and the step it was born.
    /// Its name (kept while it lives).
    pub name: u32,
    /// The step it was born.
    pub born: u32,
    /// Its points, in order.
    pub pts: Vec<V3>,
    /// A ridge: whether the piece after each point is a transform fault.
    /// For each piece (after a point): a transform fault.
    pub transform: Vec<bool>,
    /// A trench: the slab hanging at each point, km.
    /// At each point: the slab hanging there, km.
    pub slab_km: Vec<i32>,
    /// How fast the plates close across it at each point, µm a year
    /// (the right toward the left; negative: they part).
    pub closing: Vec<i32>,
}

#[derive(Default)]
pub(crate) struct Out {
    plate: Vec<Vec<u8>>,
    class: Vec<Vec<u8>>,
    age: Vec<Vec<u16>>,
    kind: Vec<Vec<u8>>,
    margin: Vec<Vec<u8>>,
    home: Vec<Vec<u32>>,
    margins: Vec<Vec<u8>>,
    orogeny: Vec<Vec<u16>>,
    thick: Vec<Vec<u16>>,
    high: Vec<Vec<i16>>,
    silt: Vec<Vec<u16>>,
    laid: Vec<Vec<u16>>,
    sea: Vec<i32>,
    id: Vec<Vec<u32>>,
    empty: Vec<Vec<u8>>,
    heat: Vec<Vec<i16>>,
    pieces: Vec<Vec<Piece>>,
    motion: Vec<Vec<Motion>>,
    turned: Vec<Vec<V3>>,
    marks: Vec<Vec<(V3, u8, u16)>>,
    trenches: Vec<Vec<TrenchPoint>>,
    ridges: Vec<Vec<RidgePoint>>,
    lines: Vec<Vec<LineShape>>,
    logs: Vec<Log>,
    continental_km2: Vec<i64>,
    volume: Vec<[i64; 2]>,
}

fn kind_code(k: Kind) -> u8 {
    k as u8 + 1
}

/// The step's layers.
pub(crate) fn write(w: &mut Rigid) {
    let sphere = w.sphere;
    let s = w.s;
    let now_ago = ((s.steps - w.t) as i64 * s.step_my) as u16;
    let mut home = vec![0_u32; CELLS];
    let mut margins = vec![0_u8; CELLS];
    let mut orogeny = vec![NEVER; CELLS];
    let mut thick = vec![OCEAN_THICK; CELLS];
    let mut high = vec![0_i16; CELLS];
    let mut id = vec![u32::MAX; CELLS];
    let mut bed = vec![0_i64; CELLS];
    for c in 0..CELLS {
        home[c] = c as u32;
        match w.shown[c] {
            Shown::Col(i) => {
                let col = &w.carried.cols[i];
                id[c] = col.id;
                if col.rock.class != OCEAN {
                    let r = &col.rock;
                    home[c] = r.home;
                    margins[c] = r.margins;
                    orogeny[c] = r.orogeny;
                    thick[c] = r.thick;
                    high[c] = r.high();
                }
            }
            Shown::Tri(k, _) => id[c] = (1 << 31) | k as u32,
            Shown::Nothing => {}
        }
        let h = home[c] as usize;
        bed[c] = if w.class[c] == OCEAN {
            floor_bed(w.age[c], 0, OCEAN_THICK, i64::from(w.base.rough[c]))
        } else {
            stands(high[c], thick[c], margins[c])
                + i64::from(w.base.rough[h])
                + i64::from(w.base.broad[h]) / 2
        };
    }
    let (sea, _) = super::super::wear::level(sphere, &bed, s.water_m);
    // The kinds of boundary on the cells the lines cross.
    let mut kind = vec![0_u8; CELLS];
    let mut margin = vec![Margin::Inland as u8; CELLS];
    let mut trenches = Vec::new();
    let mut ridges = Vec::new();
    let mut lines = Vec::new();
    for l in &w.net.lines {
        let n = l.v.len();
        let closing: Vec<i32> = (0..n).map(|i| events::closing(w, l, i) as i32).collect();
        lines.push(LineShape {
            kind: match l.kind {
                LineKind::Ridge => LINE_RIDGE,
                LineKind::Trench => LINE_TRENCH,
                LineKind::Front => LINE_FRONT,
                LineKind::Collision => LINE_COLLISION,
            },
            left: l.left,
            right: l.right,
            sinks_left: l.sinks_left,
            name: l.name,
            born: l.born as u32,
            pts: l.v.iter().map(|v| v.p).collect(),
            transform: l.v.iter().map(|v| v.transform).collect(),
            slab_km: l.v.iter().map(|v| v.slab_km).collect(),
            closing: closing.clone(),
        });
        for i in 0..n {
            let x = l.v[i].p;
            let nl = l.normal_at(i);
            let sides = [
                (l.left, step(x, nl, 30)),
                (l.right, step(x, scale(nl, -ONE), 30)),
            ];
            for (j, &(p, at)) in sides.iter().enumerate() {
                let c = sphere.cell_of(at);
                if w.plate[c] != p {
                    continue;
                }
                let cont = w.class[c] != OCEAN;
                let k = match l.kind {
                    LineKind::Ridge => {
                        if l.v[i].transform {
                            Kind::Transform
                        } else if cont {
                            Kind::Rift
                        } else {
                            Kind::Ridge
                        }
                    }
                    LineKind::Front => {
                        if closing[i] > 2_000 && cont {
                            Kind::Collision
                        } else {
                            Kind::Transform
                        }
                    }
                    LineKind::Trench => {
                        let sinks = (j == 0) == l.sinks_left;
                        if sinks {
                            Kind::Trench
                        } else {
                            if cont {
                                margin[c] = Margin::Active as u8;
                            }
                            Kind::Arc
                        }
                    }
                    LineKind::Collision => Kind::Collision,
                };
                kind[c] = kind_code(k);
            }
            match l.kind {
                LineKind::Trench | LineKind::Collision => trenches.push(TrenchPoint {
                    trench: l.name,
                    birth: Birth::Front,
                    born_my: ((s.steps - l.born.min(s.steps)) as i64 * s.step_my) as u16,
                    over: l.riding(),
                    under: l.sinking(),
                    at: x,
                    normal: if l.sinks_left { nl } else { scale(nl, -ONE) },
                    km: SEG_MAX_KM as u16,
                    slab_km: l.v[i].slab_km.clamp(0, i32::from(u16::MAX)) as u16,
                    pull: (forces::slab_net(
                        s,
                        i64::from(l.v[i].slab_age),
                        i64::from(l.v[i].slab_km),
                        w.excess_k(),
                    ))
                    .clamp(0, i64::from(u16::MAX)) as u16,
                }),
                LineKind::Ridge => ridges.push(RidgePoint {
                    ridge: l.name,
                    birth: RidgeBirth::Parted,
                    born_my: ((s.steps - l.born.min(s.steps)) as i64 * s.step_my) as u16,
                    was: 0,
                    a: l.left,
                    b: l.right,
                    at: x,
                    normal: nl,
                    seg: l.name,
                    step: l.v[i].transform,
                }),
                LineKind::Front => {}
            }
        }
    }
    // The continents as pieces, one a frame, the columns their plate shows.
    let mut pieces: Vec<Piece> = Vec::new();
    let mut piece_of: Vec<Option<usize>> = vec![None; w.carried.frames.len()];
    let mut cont_km2 = 0;
    let mut volume = 0;
    for col in &w.carried.cols {
        if !col.alive || col.rock.class == OCEAN {
            continue;
        }
        let f = &w.carried.frames[col.frame as usize];
        let x = normalize(apply(&f.rot, sphere.centre[col.at as usize]));
        if plate_at(sphere, &w.net, &w.index, &w.plate, x) != f.plate {
            continue;
        }
        cont_km2 += i64::from(col.area);
        volume += i64::from(col.area) * i64::from(col.rock.thick) * 100;
        let k = *piece_of[col.frame as usize].get_or_insert_with(|| {
            pieces.push(Piece {
                frame: col.frame,
                turn: f.rot,
                tiles: Vec::new(),
            });
            pieces.len() - 1
        });
        let r = &col.rock;
        pieces[k].tiles.push(Tile {
            at: col.at,
            id: col.id,
            plate: f.plate,
            own: f.plate,
            switch: 0,
            class: r.class,
            under: false,
            margins: r.margins,
            thick: r.thick,
            high: r.high(),
            silt: r.silt,
            home: r.home,
            area_km2: col.area,
            why: [0; CAUSES],
            rank: (0, 0, 0),
        });
    }
    let motion: Vec<Motion> = (0..MAXP)
        .map(|p| {
            let o = if w.plates[p].alive {
                w.plates[p].omega
            } else {
                [0; 3]
            };
            Motion {
                pole: if norm(o) > 0 {
                    normalize(o)
                } else {
                    [0, 0, ONE]
                },
                speed_mm: norm(o) / 1000,
                omega: o,
            }
        })
        .collect();
    let o = &mut w.out;
    o.plate.push(w.plate.clone());
    o.class.push(w.class.clone());
    o.age.push(
        w.age
            .iter()
            .map(|&a| a.clamp(0, i64::from(u16::MAX)) as u16)
            .collect(),
    );
    o.kind.push(kind);
    o.margin.push(margin);
    o.home.push(home);
    o.margins.push(margins);
    o.orogeny.push(orogeny);
    o.thick.push(thick);
    o.high.push(high);
    o.silt.push(vec![0; CELLS]);
    o.laid.push(vec![NEVER; CELLS]);
    o.sea.push(sea as i32);
    o.id.push(id);
    o.empty.push(w.empty.iter().map(|&e| u8::from(e)).collect());
    o.heat.push(
        w.heat
            .iter()
            .map(|&v| v.clamp(-30_000, 30_000) as i16)
            .collect(),
    );
    o.pieces.push(pieces);
    o.turned.push(motion.iter().map(|m| m.omega).collect());
    o.motion.push(motion);
    o.marks.push(Vec::new());
    o.trenches.push(trenches);
    o.ridges.push(ridges);
    o.lines.push(lines);
    let mut log = w.log;
    log.odd_cells = w.odd;
    o.logs.push(log);
    o.continental_km2.push(cont_km2);
    o.volume.push([volume, 0]);
    let _ = now_ago;
}

/// The history, once its last step is written.
pub(crate) fn finish(w: Rigid) -> History {
    let steps = w.out.plate.len();
    let o = w.out;
    let last = steps - 1;
    let field = w.base.field;
    let crust_cut = w.base.crust_cut;
    let crust: Vec<i64> = (0..CELLS)
        .map(|c| {
            if o.class[last][c] == OCEAN {
                crust_cut - 400
            } else {
                field[o.home[last][c] as usize].max(crust_cut)
            }
        })
        .collect();
    let now_age: Vec<u16> = o.age[last].clone();
    let piece: Vec<u8> = (0..CELLS)
        .map(|c| if o.class[last][c] == OCEAN { NONE } else { 0 })
        .collect();
    History {
        upwelling: w.base.upwelling,
        heat_at: o.heat,
        plates_at_start: (
            1,
            w.plates
                .iter()
                .filter(|p| p.born == 0 && (p.alive || p.died > 0))
                .count(),
        ),
        terranes: w.base.terranes,
        unnamed: 0,
        plate: o.plate,
        class: o.class,
        age: o.age,
        kind: o.kind,
        margin: o.margin,
        home_at: o.home.clone(),
        margins_at: o.margins.clone(),
        orogeny_at: o.orogeny.clone(),
        thick_at: o.thick,
        high_at: o.high,
        cause_at: vec![vec![[0; CAUSES]; CELLS]; steps],
        shown_at: o.empty,
        hidden_at: vec![[0; 3]; steps],
        id_at: o.id,
        pieces_at: o.pieces,
        rough: w.base.rough,
        broad: w.base.broad,
        hotspots: w.hotspots,
        marks_at: o.marks,
        motion: o.motion,
        turned_at: o.turned,
        continental_km2: o.continental_km2,
        crust_volume: o.volume,
        shortened_km2: vec![0; steps],
        folded_km2: vec![0; steps],
        sutures_pulled: Vec::new(),
        made_km2: vec![0; steps],
        rifts: Vec::new(),
        rifts_at: vec![Vec::new(); steps],
        trenches_at: o.trenches,
        trench_log: vec![TrenchLog::default(); steps],
        ridges_at: o.ridges,
        ridge_log: vec![RidgeLog::default(); steps],
        seg_at: vec![vec![NO_SEG; CELLS]; steps],
        welds: Vec::new(),
        accretions: Vec::new(),
        collisions: Vec::new(),
        captures: Vec::new(),
        cut_off: 0,
        built_km2: vec![0; steps],
        sea_at: o.sea,
        silt_at: o.silt,
        laid_at: o.laid,
        budget: vec![Budget::default(); steps],
        lips: Vec::new(),
        journal: vec![Vec::new(); steps],
        home: o.home[last].clone(),
        piece,
        age_my: now_age,
        margins: o.margins[last].clone(),
        orogeny_my: o.orogeny[last].clone(),
        crust,
        field,
        crust_cut,
        lines_at: o.lines,
        rigid_log: o.logs,
    }
}
