use super::*;
use crate::sphere::{FACE, Sphere};

/// The laws of step 1 on a scene of imposed forces.
fn globe(net: Net) -> Globe {
    let s = Settings::default();
    Globe::new(net, Setup::default(), Scene::default(), &s)
}

/// The largest deformation of any link at the cells' velocities, VS.
fn worst(g: &Globe) -> i64 {
    let m = g.net.links.len();
    let all = vec![true; m];
    let spins = g.spins(&all);
    let rows = g.rows(&spins, &all);
    rows.iter()
        .map(|r| {
            let (a, b) = r.at(&g.v);
            a.abs().max(b.abs())
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn a_rigid_rotation_does_not_deform_a_link() {
    let mut g = globe(Net::sphere(&Sphere::new()));
    // 50 mm a year at the equator of a pole tilted off every axis.
    let pole = net::wunit([3, -5, 7]);
    let r = pole.map(|v| (i128::from(v) * 50_000 * i128::from(VS) / i128::from(GS)) as i64);
    g.set_rigid(r);
    let fastest = (0..g.net.len())
        .map(|i| isqrt2(g.v[i][0], g.v[i][1]))
        .max()
        .unwrap();
    assert!(fastest > 49_000 * VS, "{fastest}");
    // Without the turns, the links would see up to 0.7 mm a year.
    g.turns = false;
    assert!(worst(&g) > 600 * VS, "{}", worst(&g));
    g.turns = true;
    // With them, less than a hundredth of a µm a year.
    assert!(worst(&g) <= 10, "{}", worst(&g));
}

#[test]
fn a_turning_sheet_does_not_deform_a_link() {
    let mut g = globe(Net::plane(12, 9, false));
    g.set_rigid([30_000 * VS, -20_000 * VS, 2_000_000 * VS]);
    assert!(worst(&g) <= 10, "{}", worst(&g));
}

#[test]
fn a_patch_driven_to_turn_turns_whole() {
    // A piece of 12 × 12 cells of the planet, driven by forces that
    // balance the mantle's drag at a rigid rotation: it turns whole, its
    // links hold, carrying almost nothing.
    let sphere = Sphere::new();
    let whole = Net::sphere(&sphere);
    let cells: Vec<usize> = (0..12)
        .flat_map(|j| (0..12).map(move |i| (44 + j) * FACE + 44 + i))
        .collect();
    let net = whole.piece(&cells, |_, _| Outer::Wall);
    let mut g = globe(net);
    let s = Settings::default();
    let pole = net::wunit([1, 0, 0]);
    let r = pole.map(|v| (i128::from(v) * 40_000 * i128::from(VS) / i128::from(GS)) as i64);
    let target: Vec<[i64; 2]> = (0..g.net.len()).map(|i| g.net.rigid(i, r)).collect();
    let k0 = g.coeffs(
        &s,
        Drive {
            pull: false,
            angle_deg: 0,
        },
    );
    g.scene.force = (0..g.net.len())
        .map(|i| {
            let (_, f, _) = own_terms(k0.drag0[i], k0.lin[i], g.v0, target[i][0], target[i][1]);
            [f[0] / VS, f[1] / VS]
        })
        .collect();
    let mut h = blocks::Hybrid::new(g, 0);
    let st = h.step(
        &s,
        Drive {
            pull: false,
            angle_deg: 0,
        },
        100,
    );
    assert_eq!(st.log.yielding, 0);
    let g = &h.globe;
    for i in 0..g.net.len() {
        let (a, b) = (g.v[i], target[i]);
        let err = isqrt2(a[0] - b[0], a[1] - b[1]);
        assert!(
            err * 100 <= isqrt2(b[0], b[1]) + 100 * VS,
            "cell {i}: {a:?} {b:?}"
        );
    }
}

#[test]
fn the_recorder_writes_the_tissue_into_a_history() {
    let mut g = globe(Net::sphere(&Sphere::new()));
    for i in 0..300 {
        g.set_continent(i);
    }
    g.set_age(5_000, 42);
    // One link opening in the ocean marks its two cells as a ridge.
    let l = g.net.at[5_000][0] as usize;
    g.mode[l] = Mode::Opens;
    let mut rec = record::Recorder::default();
    rec.record(&g);
    rec.record(&g);
    let h = rec.finish();
    assert_eq!(h.plate.len(), 2);
    assert_eq!(h.class[1][0], crate::history::CONTINENT);
    assert_eq!(h.class[1][5_000], crate::history::OCEAN);
    assert_eq!(h.age[1][5_000], 42);
    let ridge = crate::today::Kind::Ridge as u8 + 1;
    assert_eq!(h.kind[1][5_000], ridge);
    assert_eq!(h.kind[1][10_000], 0);
    // A continent 35 km thick, the ocean's crust 7 km (tenths of a km).
    assert_eq!(h.thick_at[1][0], 350);
    assert_eq!(h.thick_at[1][5_000], 70);
    assert!(h.continental_km2[1] > 0);
}
