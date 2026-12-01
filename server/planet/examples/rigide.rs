//! The rigid model step by step, as pictures (30 November 2026): each
//! frame is the planet (equirectangular), the ocean floor coloured by its
//! age, the continents in sand, and the plates' edges drawn exactly as
//! the model holds them: ridges' segments black, their transform faults
//! cyan, trenches white with teeth on the side that rides, fronts grey,
//! collisions magenta.
//!
//!     cargo run --release -p planet --example rigide -- --seed 1021 \
//!         --steps 20 --every 1 --out DIR [--ocean 5] [--settings f.ron]
//!         [--crop lat0,lat1,lon0,lon1] [--px 3]
//!
//! writes DIR/rigide-SEED-TT.png and DIR/rigide-SEED.json (the counts).

#![allow(
    clippy::many_single_char_names,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    reason = "drawing code reads as arithmetic over bounded pixels"
)]

use std::path::PathBuf;

use planet::history::{self, LINE_COLLISION, LINE_FRONT, LINE_RIDGE, LINE_TRENCH, Settings};
use planet::{Sphere, V3, from_lat_lon, latitude, longitude};

#[path = "common/palette.rs"]
mod palette;
#[path = "common/png.rs"]
#[allow(dead_code, reason = "shared")]
mod png;

use png::{Rgb, png};

/// The tints of the plates picked out with `--plate a,b,…`.
const TINT: [Rgb; 4] = [[255, 0, 0], [0, 0, 255], [0, 160, 0], [120, 0, 160]];

struct View {
    lat: (f64, f64),
    lon: (f64, f64),
    px: f64,
}

impl View {
    fn size(&self) -> (usize, usize) {
        (
            ((self.lon.1 - self.lon.0) * self.px) as usize,
            ((self.lat.1 - self.lat.0) * self.px) as usize,
        )
    }

    fn xy(&self, v: V3) -> (f64, f64) {
        let lat = latitude(v) as f64 / 10.0;
        let mut lon = longitude(v) as f64 / 10.0;
        if lon < self.lon.0 {
            lon += 360.0;
        }
        if lon > self.lon.1 && lon - 360.0 >= self.lon.0 - 90.0 {
            lon -= 360.0;
        }
        ((lon - self.lon.0) * self.px, (self.lat.1 - lat) * self.px)
    }
}

fn put(img: &mut [Rgb], w: usize, h: usize, x: f64, y: f64, c: Rgb, r: i64) {
    for dy in -r..=r {
        for dx in -r..=r {
            let (xi, yi) = (x as i64 + dx, y as i64 + dy);
            if xi >= 0 && yi >= 0 && (xi as usize) < w && (yi as usize) < h {
                img[yi as usize * w + xi as usize] = c;
            }
        }
    }
}

fn line(img: &mut [Rgb], w: usize, h: usize, a: (f64, f64), b: (f64, f64), c: Rgb, r: i64) {
    if (a.0 - b.0).abs() > w as f64 / 2.0 {
        return;
    }
    let n = ((a.0 - b.0).abs().max((a.1 - b.1).abs()) as usize).max(1);
    for k in 0..=n {
        let t = k as f64 / n as f64;
        put(
            img,
            w,
            h,
            a.0 + (b.0 - a.0) * t,
            a.1 + (b.1 - a.1) * t,
            c,
            r,
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };
    let seed: u64 = arg("--seed").map_or(1021, |s| s.parse().expect("a seed"));
    let every: usize = arg("--every").map_or(1, |s| s.parse().expect("a number"));
    let out = PathBuf::from(arg("--out").expect("--out DIR"));
    std::fs::create_dir_all(&out).expect("the folder");
    let mut settings: Settings = match arg("--settings") {
        Some(p) => ron::from_str(&std::fs::read_to_string(p).expect("settings")).expect("RON"),
        None => Settings::default(),
    };
    if let Some(st) = arg("--steps") {
        settings.steps = st.parse().expect("a number");
    }
    if let Some(k) = arg("--ocean") {
        let k: i64 = k.parse().expect("a number");
        settings.ocean_plates = (k, k);
    }
    let view = match arg("--crop") {
        Some(c) => {
            let v: Vec<f64> = c.split(',').map(|x| x.parse().expect("a number")).collect();
            View {
                lat: (v[0], v[1]),
                lon: (v[2], v[3]),
                px: arg("--px").map_or(6.0, |s| s.parse().expect("a number")),
            }
        }
        None => View {
            lat: (-90.0, 90.0),
            lon: (-180.0, 180.0),
            px: arg("--px").map_or(3.0, |s| s.parse().expect("a number")),
        },
    };
    // The probe's guard (not the model's): a run whose lines pass 5,000
    // or whose memory passes 4 GB is stopped and said.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let lines = planet::history::RIGID_LINES.load(std::sync::atomic::Ordering::Relaxed);
            let rss_kb: u64 = std::fs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|s| {
                    s.lines()
                        .find(|l| l.starts_with("VmRSS:"))
                        .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
                })
                .unwrap_or(0);
            if lines > 5_000 || rss_kb > 4_000_000 {
                eprintln!("GUARD: stopped, {lines} lines, {} MB", rss_kb / 1000);
                std::process::exit(3);
            }
        }
    });
    let sphere = Sphere::new();
    let start = std::time::Instant::now();
    let world = planet::Planet::with(seed, &settings);
    let h = &*world.history;
    let secs = start.elapsed().as_secs_f64();
    let (w, hh) = view.size();
    // Each pixel's cell, once.
    let cells: Vec<usize> = (0..w * hh)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let lat = view.lat.1 - (y as f64 + 0.5) / view.px;
            let lon = view.lon.0 + (x as f64 + 0.5) / view.px;
            sphere.cell_of(from_lat_lon(
                (lat * 10.0) as i64,
                (lon * 10.0).rem_euclid(3600.0) as i64,
            ))
        })
        .collect();
    // A plate to pick out (its cells tinted red), for the work on the model.
    let pick: Vec<u8> = arg("--plate").map_or(Vec::new(), |s| {
        s.split(',').map(|x| x.parse().expect("a plate")).collect()
    });
    let last = h.plate.len() - 1;
    for t in (0..=last).filter(|t| t % every == 0 || *t == last) {
        let mut img = vec![[0_u8; 3]; w * hh];
        for (i, &c) in cells.iter().enumerate() {
            img[i] = if h.shown_at[t][c] == 1 {
                [0, 0, 0]
            } else if h.class[t][c] == history::OCEAN {
                palette::floor_colour(i64::from(h.age[t][c]))
            } else {
                let th = i64::from(h.thick_at[t][c]);
                palette::mix(
                    [215, 195, 150],
                    [120, 80, 50],
                    ((th - 350) * 1000 / 400).clamp(0, 1000),
                )
            };
            if let Some(k) = pick.iter().position(|&p| h.plate[t][c] == p) {
                img[i] = palette::mix(img[i], TINT[k % TINT.len()], 600);
            }
        }
        for l in &h.lines_at[t] {
            let pts: Vec<(f64, f64)> = l.pts.iter().map(|&p| view.xy(p)).collect();
            for i in 0..pts.len() - 1 {
                let (c, r) = match l.kind {
                    LINE_RIDGE if l.transform[i] => ([0, 230, 230], 1),
                    LINE_RIDGE => ([0, 0, 0], 1),
                    LINE_TRENCH => ([255, 255, 255], 1),
                    LINE_FRONT => ([110, 110, 110], 1),
                    LINE_COLLISION => ([230, 0, 230], 2),
                    _ => ([255, 0, 0], 1),
                };
                line(&mut img, w, hh, pts[i], pts[i + 1], c, r);
            }
            if l.kind == LINE_TRENCH {
                // Teeth on the side that rides, every few points.
                for i in (1..l.pts.len() - 1).step_by(3) {
                    let (a, b) = (l.pts[i - 1], l.pts[i + 1]);
                    let n = planet::history::left_normal_of(a, b);
                    let n = if l.sinks_left {
                        [-n[0], -n[1], -n[2]]
                    } else {
                        n
                    };
                    let tip = planet::step(l.pts[i], n, 70);
                    line(
                        &mut img,
                        w,
                        hh,
                        view.xy(l.pts[i]),
                        view.xy(tip),
                        [255, 255, 255],
                        0,
                    );
                }
            }
        }
        let name = out.join(format!("rigide-{seed}-{t:03}.png"));
        std::fs::write(name, png(w, hh, &img)).expect("write");
    }
    let log = h.rigid_log.last().copied().unwrap_or_default();
    let json = format!("{{\"seed\": {seed}, \"seconds\": {secs:.1}, \"log\": \"{log:?}\"}}\n");
    std::fs::write(out.join(format!("rigide-{seed}.json")), json).expect("write");
    println!("{seed}: {secs:.1} s, {log:?}");
}
