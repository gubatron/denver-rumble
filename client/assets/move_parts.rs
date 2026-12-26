//! Small shared castings. The model shader corrects normals for stretched instances.
use super::{BTreeMap, Vertex, unit};
use std::f32::consts::{PI, TAU};

const WET: u8 = 20;
const SHELL: u8 = 22;
const METAL: u8 = 5;
const TINT: u8 = 128;

fn surface(out: &mut Vec<Vertex>, rows: usize, sides: usize, at: impl Fn(usize, f32) -> Vertex) {
    for i in 0..rows {
        for j in 0..sides {
            let a = TAU * j as f32 / sides as f32;
            let b = TAU * ((j + 1) % sides) as f32 / sides as f32;
            let (v, w, x, y) = (at(i, a), at(i, b), at(i + 1, b), at(i + 1, a));
            if v.0 != w.0 {
                out.extend([v, w, x]);
            }
            if x.0 != y.0 {
                out.extend([x, y, v]);
            }
        }
    }
}

/// Wind around one hemisphere. The dark underside sinks into the core.
/// Trace capillaries on the same polygon edges so they never float off the fold.
fn fold(veined: bool) -> Vec<Vertex> {
    let mut out = vec![];
    let ring = |i: usize, j: usize| {
        let t = i as f32 * 3.32 / 12. - 0.13;
        let (s, c) = t.sin_cos();
        let (v, w) = ((j as f32 - 2.) * 0.91).sin_cos();
        let offset = if veined { 0. } else { 0.51 };
        let wave = 3. * t + offset;
        let r = if i == 0 || i == 12 {
            0.
        } else {
            0.177 + 0.017 * (t * 5. + offset).cos()
        };
        let d = 0.54 + r * w;
        let k = w.max(0.);
        let n = unit([
            v,
            s * w - 0.32 * v * c * wave.cos(),
            c * w + 0.32 * v * s * wave.cos(),
        ]);
        (
            [0.061 * wave.sin() + v * r, 0.036 + d * s, d * c],
            n,
            [
                (141. + 114. * k) as u8,
                (26. + 118. * k) as u8,
                (58. + 104. * k) as u8,
                WET | TINT,
            ],
        )
    };
    surface(&mut out, 12, 5, |i, a| {
        ring(i, (a * 5. / TAU).round() as usize)
    });
    if veined {
        let mut vessel = |start: usize, path: &[f32], width: f32| {
            let mut prev = None;
            for (j, &x) in path.iter().enumerate() {
                let edge = |side: f32| {
                    let u = x + width * side * (1. - j as f32 / path.len() as f32);
                    let l = u.floor() as usize;
                    let (p, n, _) = ring(start + j, l);
                    let (q, b, _) = ring(start + j, l + 1);
                    let normal = unit(std::array::from_fn(|k| n[k] + (b[k] - n[k]) * u.fract()));
                    let at = std::array::from_fn(|k| {
                        p[k] + (q[k] - p[k]) * u.fract() + 0.009 * normal[k]
                    });
                    (at, normal, [166, 27, 63, WET | TINT])
                };
                let (a, b) = (edge(-1.), edge(1.));
                if let Some((c, d)) = prev {
                    out.extend([c, d, b, c, b, a]);
                }
                prev = Some((a, b));
            }
        };
        vessel(
            1,
            &[1.7, 1.52, 2.12, 2.39, 2.21, 2.61, 2.49, 2.86, 2.78],
            0.122,
        );
        vessel(4, &[2.39, 1.94, 1.35, 1.23], 0.093);
    }
    out
}
pub fn bake(groups: &mut BTreeMap<String, Vec<Vertex>>) {
    groups.insert("GYRUS".into(), fold(false));
    groups.insert("VEINED".into(), fold(true));
    let mut part = |name: &str, rows, sides, f: &dyn Fn(usize, f32) -> Vertex| {
        let mut data = vec![];
        surface(&mut data, rows, sides, f);
        assert!(groups.insert(name.into(), data).is_none());
    };
    for (name, kind, rows, sides) in [
        ("FLESH", WET, 5, 10),
        ("BEAD", WET, 4, 7),
        ("CHITIN", SHELL, 5, 10),
        ("BOSS", SHELL, 4, 7),
    ] {
        part(name, rows, sides, &|i, a| {
            let (s, c) = a.sin_cos();
            let (x, r) = (PI * (i as f32 / rows as f32 - 0.5)).sin_cos();
            let r = if i == 0 || i == rows { 0. } else { r };
            let n = [x, r * c, r * s];
            let k = (221. + 34. * n[2]) as u8;
            (n, n, [k, k, k, kind | TINT])
        });
    }
    part("PINCER", 5, 8, &|i, a| {
        let (x, y, r, slope) = [
            (-0.08, 0., 0., -1.),
            (0.03, 0.02, 0.116, -0.42),
            (0.17, 0.048, 0.12, 0.),
            (0.31, 0.046, 0.083, 0.35),
            (0.396, 0., 0.048, 0.6),
            (0.454, -0.068, 0., 1.),
        ][i];
        let (s, c) = a.sin_cos();
        let k = if i >= 4 { 135 } else { 255 };
        (
            [x, y + c * r, 1.25 * r * s],
            unit([slope, c, s]),
            [k, k, k, SHELL | TINT],
        )
    });
    // X, radius and axial component of the normal before normalization.
    for (name, kind, n, profile) in [
        (
            "NOZZLE",
            METAL,
            10,
            &[
                (-0.1, 0.21, 0.3),
                (-0.62, 0.36, 0.3),
                (-0.65, 0.34, -1.),
                (-0.65, 0.28, -1.),
                (-0.42, 0., -1.),
            ][..],
        ),
        ("IGNITION", 2, 10, &[(-0.66, 0.28, -1.), (-0.68, 0., -1.)]),
        (
            "FANG",
            WET,
            6,
            &[
                (0., 0., -1.),
                (0.08, 1., -0.25),
                (0.62, 0.61, 0.2),
                (1., 0., 0.55),
            ],
        ),
        (
            "SPUR",
            SHELL,
            5,
            &[(0., 0., -1.), (0.12, 1., -0.2), (1., 0., 0.35)],
        ),
        (
            "SHANK",
            SHELL,
            5,
            &[(0., 0., -1.), (0., 1., 0.1), (1., 0.72, 0.1), (1., 0., 1.)],
        ),
        (
            "FITTING",
            METAL,
            8,
            &[
                (0., 0., -1.),
                (0., 0.75, -1.),
                (0.09, 1., 0.),
                (0.91, 1., 0.),
                (1., 0.75, 1.),
                (1., 0., 1.),
            ],
        ),
        (
            "SLEEVE",
            METAL,
            22,
            &[
                (0., 0., -1.),
                (0., 0.94, -1.),
                (0.03, 1., 0.),
                (0.97, 1., 0.),
                (1., 0.94, 1.),
                (1., 0., 1.),
            ],
        ),
        (
            "OGIVE",
            METAL,
            22,
            &[
                (0., 0., -1.),
                (0., 1.22, 0.),
                (1.15, 1.22, 0.),
                (2.05, 1.05, 0.35),
                (2.93, 0.56, 0.86),
                (3.27, 0.25, 1.4),
                (3.4, 0., 4.),
            ],
        ),
        (
            "WEIGHT",
            METAL,
            20,
            &[
                (-1.25, 0., -1.),
                (-1.25, 0.8, -1.),
                (-1.18, 0.87, 0.),
                (-1.03, 0.87, -0.6),
                (-0.66, 1.12, -0.65),
                (-0.28, 1.24, -0.24),
                (0.2, 1.25, 0.16),
                (0.66, 1.09, 0.65),
                (0.98, 0.79, 1.1),
                (1.05, 0.71, 0.),
                (1.14, 0.68, 2.),
                (1.14, 0., 1.),
            ],
        ),
    ] {
        part(name, profile.len() - 1, n, &|i, a| {
            let (x, r, l) = profile[i];
            let (s, c) = a.sin_cos();
            let k = if name == "WEIGHT" && !(4..9).contains(&i) {
                130
            } else {
                255
            };
            let normal = if r == 0. || ((name == "FITTING" || name == "SLEEVE") && l != 0.) {
                unit([l, 0., 0.])
            } else {
                unit([l, c, s])
            };
            ([x, r * c, r * s], normal, [k, k, k, kind | TINT])
        });
    }
    // Chamfered corners and rolled edges on the two broad faces.
    for (name, kind) in [("BILLET", METAL), ("CUTTER", 2)] {
        part(name, 5, 8, &|i, a| {
            let (s, c) = (a + PI / 8.).sin_cos();
            let corner = |v: f32| v.signum() * if v.abs() > 0.6 { 0.5 } else { 0.41 };
            let (z, r, h) = [
                (-0.5, 0., -1.),
                (-0.5, 0.89, -1.),
                (-0.34, 1., -0.18),
                (0.34, 1., 0.18),
                (0.5, 0.89, 1.),
                (0.5, 0., 1.),
            ][i];
            let side = if h == 1. || h == -1. { 0. } else { 1. };
            (
                [corner(c) * r, corner(s) * r, z],
                unit([c * side, s * side, h]),
                [255, 255, 255, kind | TINT],
            )
        });
    }
}
