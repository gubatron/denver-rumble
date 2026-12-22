use super::cheesman::{blanket, lathe, ribbon, rose, urn};
use super::city_park::{arch, hash, on, spruce, tiles};
use super::confluence::{boulder, cyclist, figure, fleck, hull, kayak, patch, railing, tuft};
use super::denver::lettering;
use super::tennyson::{bicycle, bungalow, dog, moved, rod};
use super::wash_park::court;
use super::*;
use std::f32::consts::{PI, TAU};

const EAST: V = V(1., 0.);
const SOUTH: V = V(0., 1.);
const HOUSE: V = V(0., -8.);
/// Center and half size of Smith Lake.
const SMITH: (V, V) = (V(0., 7.6), V(30., 13.));
const WHITE: u32 = 0xf3ecdc;
const SHADE: u32 = 0xd9cfba;
const COPPER: u32 = 0x3f7a66;
const FERN: u32 = 0x2f5f50;
const PINE: u32 = 0x1d4a38;
const GLASS: u32 = 0x254458;
const WOOD: u32 = 0xbb7244;
const PLANK: u32 = 0xbb8851;
const STEEL: u32 = 0x9caabd;
const LEAF: u32 = 0x558b44;
const LAWN: u32 = 0x81b457;
const GRAVEL: u32 = 0xddc79c;
const STONEWORK: u32 = 0xc9ab86;
const ROAD: u32 = 0x56505a;
const SAND: u32 = 0xecdcae;
const BLUE: u32 = 0x2d5fa0;
const RED: u32 = 0xc8372f;
const PETALS: [u32; 6] = [0xe8486a, 0xfbf0e4, 0x8a4fc0, 0xf08a3c, 0xd8352c, 0xf2a0b8];
const SHIRTS: [u32; 6] = [0xc8373b, 0xf3ecc2, 0x7a4ab5, 0x2f8a5a, 0xf08a51, 0xe8689c];

pub(super) const SCENE: Scene = Scene {
    focus: V(-10., -8.6),
    reach: 34.,
    signs: &[],
    build,
    live,
};
fn build(m: &mut Mesh, layout: &[Cover]) {
    lawns(m);
    roads(m);
    lake(m);
    bowling(m);
    tennis(m);
    playground(m);
    gardens(m);
    big_field(m);
    grasmere(m);
    east_lawn(m);
    yards(m);
    boathouse(m);
    for &c in layout {
        place(m, c);
    }
    people(m);
    props(m, layout);
    beyond(m);
}
/// A flat rectangle from corner to corner.
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
/// The same, from its middle and size.
fn mat(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, k: u32) {
    slab(m, q - V(w, d) * 0.5, q + V(w, d) * 0.5, y, k);
}
fn frame(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, t: f32, k: u32) {
    let (a, b) = (w / 2., d / 2.);
    for s in [-1., 1.] {
        m.line(q + V(-a, s * b), q + V(a, s * b), y, t, k);
        m.line(q + V(s * a, -b), q + V(s * a, b), y, t, k);
    }
}
fn free(layout: &[Cover], p: V, gap: f32) -> bool {
    layout
        .iter()
        .all(|c| (p.0 - c.0.0).abs() > c.1.0 + gap || (p.1 - c.0.1).abs() > c.1.1 + gap)
}
fn person(m: &mut Mesh, q: V, turn: f32, n: usize, y: f32) {
    m.rigid(pt(q, y), |m| {
        figure(
            m,
            pt(q, y),
            V(1., 0.).rot(turn),
            SHIRTS[n % SHIRTS.len()],
            false,
        )
    });
}
/// The loop road around Smith Lake, 0 to 1 clockwise from the north-west.
fn lap(u: f32) -> V {
    let (a, b, r) = (46., 22., 15.);
    let (x, z, arc) = (2. * (a - r), 2. * (b - r), PI * r / 2.);
    let mut s = u.rem_euclid(1.) * 2. * (x + z + 2. * arc);
    let sides = [
        (x, V(-a + r, -b)),
        (z, V(a, -b + r)),
        (x, V(a - r, b)),
        (z, V(-a, b - r)),
    ];
    for (i, (l, from)) in sides.into_iter().enumerate() {
        let d = EAST.rot(i as f32 * PI / 2.);
        if s < l {
            return from + d * s + V(0., 2.);
        }
        s -= l;
        if s < arc {
            let out = V(d.1, -d.0);
            let c = from + d * l - out * r;
            return c + out.rot(s / r) * r + V(0., 2.);
        }
        s -= arc;
    }
    V(-a + r, -b + 2.)
}
/// Which way the loop runs there, and a point to the side of it.
fn lane(u: f32, side: f32) -> (V, V) {
    let d = (lap(u + 0.002) - lap(u - 0.002)).unit();
    (lap(u) + V(-d.1, d.0) * side, d)
}
fn loop_strip(m: &mut Mesh, side: f32, y: f32, w: f32, k: u32) {
    for i in 0..4 {
        let u = i as f32 / 4.;
        ribbon(m, |u| lane(u, side).0, (u, u + 0.25), y, w, k);
    }
}
fn bank(c: V, r: V, a: f32) -> V {
    let soft = |v: f32| v.signum() * v.abs().powf(0.74);
    let w = 1. + 0.035 * (a * 3. + 0.6).sin() + 0.022 * (a * 7.).cos();
    c + V(soft(a.cos()) * r.0 * w, soft(a.sin()) * r.1 * w)
}
fn in_lake(p: V, gap: f32) -> bool {
    let d = p - SMITH.0;
    (d.0 / (SMITH.1.0 + gap)).abs().powf(2.7) + (d.1 / (SMITH.1.1 + gap)).abs().powf(2.7) < 1.
}

fn lawns(m: &mut Mesh) {
    // Mown diagonally, as the crews leave it for the weekend.
    for j in -26..=26 {
        let x = j as f32 * 8.;
        m.line(V(x - 40., 80.), V(x + 40., -80.), 0., 3.6, LAWN);
    }
    for i in 0..5600 {
        let p = V(hash(i) * 180. - 90., hash(i + 6000) * 124. - 62.);
        let k = [LEAF, 0x629740, LEAF, 0xadcd62][i as usize % 4];
        m.line(p, p + V(0.14, 0.03), 0.007, 0.045, k);
        if i % 7 == 0 {
            let p = p + V(0.4, 0.3);
            m.line(p, p + V(0.08, 0.02), 0.0085, 0.08, 0xfbf0e4);
        }
    }
}
fn roads(m: &mut Mesh) {
    // Gravel jogging paths.
    let mut walks = vec![
        (V(-56., -22.8), V(56., -22.8), 1.6),
        (V(-56., 26.4), V(56., 26.4), 1.8),
        (V(0., -80.), V(0., -12.), 2.6),
    ];
    for s in [-1., 1.] {
        walks.extend([
            (V(s * 54.8, -80.), V(s * 54.8, 80.), 1.8),
            (V(s * 14.6, 26.), V(s * 14.6, 52.), 1.8),
            (V(s * 16.6, -80.), V(s * 16.6, -23.), 1.8),
            (V(s * 46., -23.), V(s * 46., -80.), 1.6),
            (V(s * 46., -2.), V(s * 55., -8.), 1.8),
            (V(s * 46., 8.), V(s * 55., 12.), 1.8),
            (V(s * 18., -13.), V(s * 34., -20.), 1.8),
            (V(s * 33., 6.), V(s * 46., 2.), 1.8),
        ]);
    }
    for &(a, b, w) in &walks {
        m.line(a, b, 0.0135, w + 0.36, STONEWORK);
    }
    for (a, b, w) in walks {
        m.line(a, b, 0.0195, w, GRAVEL);
        let (d, l) = ((b - a).unit(), (b - a).len());
        for i in 0..(l * 1.4) as i32 {
            let p =
                a + d * (hash(i + l as i32) * l) + V(-d.1, d.0) * ((hash(i + 77) - 0.5) * w * 0.86);
            let k = [0xb09468, 0xf0dcb4][i as usize % 2];
            m.line(p, p + V(0.08, 0.02), 0.0255, 0.06, k);
        }
    }
    // Closed to cars: one lane for wheels, one for feet.
    loop_strip(m, 0., 0.0265, 6.4, 0xcbbd9f);
    loop_strip(m, 0., 0.032, 5.8, ROAD);
    loop_strip(m, 2.7, 0.038, 0.1, PAINT);
    loop_strip(m, -2.7, 0.0382, 0.1, PAINT);
    for i in 0..86 {
        let u = i as f32 / 86.;
        let (a, _) = lane(u, 0.5);
        let (b, _) = lane(u + 0.005, 0.5);
        m.line(a, b, 0.0384, 0.12, PAINT);
    }
    // Bicycle and runner stencils.
    for i in 0..10 {
        let (q, d) = lane((i as f32 + 0.3) / 10., 1.6);
        let r = V(-d.1, d.0);
        for s in [-0.5, 0.5] {
            m.ring(q + d * s, 0.039, 0.3, 0.07, PAINT, 12);
        }
        for (a, b) in [
            (d * -0.5, r * 0.4),
            (r * 0.4, d * 0.5),
            (r * 0.4 + d * -0.2, r * 0.4 + d * 0.3),
        ] {
            m.line(q + a, q + b, 0.0395, 0.07, PAINT);
        }
        let (q, d) = lane((i as f32 + 0.75) / 10., -1.2);
        let r = V(-d.1, d.0);
        m.line(q + d * 0.9, q - d * 0.6, 0.0392, 0.14, PAINT);
        for s in [-0.4, 0.4] {
            m.line(q + r * s - d * 0.1, q - d * 0.7, 0.039, 0.14, PAINT);
        }
    }
    for (x, z, turn) in [
        (0., -20., false),
        (0., 24., false),
        (-46., 2., true),
        (46., 2., true),
    ] {
        for i in -3..=3 {
            let o = i as f32 * 0.55;
            let (a, b) = if turn {
                (V(-2.6, o * 1.), V(2.6, o * 1.))
            } else {
                (V(o, -2.6), V(o, 2.6))
            };
            m.line(V(x, z) + a, V(x, z) + b, 0.0405, 0.3, PAINT);
        }
    }
    // Downing Street in the west, the recreation center's drive in the east.
    for s in [-1., 1.] {
        let x = s * 60.;
        // The drive turns out to Franklin Street, so grass takes over there.
        let end = if s < 0. { 80. } else { -1.6 };
        slab(m, V(x - 3.9, -80.), V(x + 3.9, end), 0.0266, 0xcbbd9f);
        slab(m, V(x - 3.6, -80.), V(x + 3.6, end), 0.0322, 0x494f54);
        slab(
            m,
            V(x + s * 3.9, -80.),
            V(x + s * 6., end),
            0.0268,
            0xd8cdb8,
        );
        for i in -34..=34 {
            let z = i as f32 * 2.;
            if z > end - 2. {
                continue;
            }
            m.line(V(x + s * 3.9, z), V(x + s * 6., z), 0.0325, 0.04, 0xa89a86);
        }
        for i in -20..=20 {
            let z = i as f32 * 3.4;
            if z > end - 2. {
                continue;
            }
            m.line(V(x, z), V(x, z + 1.6), 0.039, 0.11, 0xe9b949);
        }
        for i in -9..=9 {
            for e in [-1., 1.] {
                let z = i as f32 * 6.4;
                if z > end - 2. {
                    continue;
                }
                m.line(V(x + e * 3.5, z), V(x + e * 1.2, z), 0.0385, 0.09, PAINT);
            }
        }
        // A side street joins between the houses.
        slab(
            m,
            V(x + s * 3.5, -9.6),
            V(x + s * 40., -1.6),
            0.0335,
            0x494f54,
        );
        for z in [-9.6, -1.6] {
            m.line(V(x + s * 4., z), V(x + s * 40., z), 0.04, 0.24, 0xd8cdb8);
        }
        for z in [-22.8, -11.6, 12., 26.4] {
            if z > end {
                continue;
            }
            for i in -5..=5 {
                let q = V(x + i as f32 * 0.6, z);
                m.line(q - V(0., 1.), q + V(0., 1.), 0.0405, 0.32, PAINT);
            }
        }
    }
}
fn water(m: &mut Mesh, c: V, r: V, rim: u32) {
    let n = 132;
    let v = |i: usize, t: f32| c + (bank(c, r, i as f32 * TAU / n as f32) - c) * t;
    let out = |i: usize, k: f32| {
        let p = v(i, 1.);
        p + (p - c).unit() * k
    };
    for i in 0..n {
        let j = i + 1;
        let y = 0.0425;
        m.tri(
            pt(c, y),
            pt(v(i, 0.86), y),
            pt(v(j, 0.86), y),
            0x428c9c,
            1.04,
        );
        for (a, b, s) in [(0.86, 0.94, 1.28), (0.94, 1., 1.62)] {
            m.quad(
                [
                    pt(v(i, a), y),
                    pt(v(j, a), y),
                    pt(v(j, b), y),
                    pt(v(i, b), y),
                ],
                0x428c9c,
                s,
            );
        }
        // Wet edge, stone rim, then trodden earth.
        for (a, b, y, k) in [
            (-0.25, 0.1, 0.0485, 0x8a7a5c),
            (0.1, 0.7, 0.047, rim),
            (0.7, 1.5, 0.0415, 0xc2a878),
        ] {
            m.quad(
                [
                    pt(out(i, a), y),
                    pt(out(j, a), y),
                    pt(out(j, b), y),
                    pt(out(i, b), y),
                ],
                k,
                0.86 + 0.18 * hash(i as i32 * 3),
            );
        }
    }
}
fn reeds(m: &mut Mesh, q: V, i: i32) {
    let h = 0.8 + 0.6 * hash(i + 9);
    m.rigid(pt(q, 0.), |m| {
        for j in 0..3 {
            let p = q + V(0.14, 0.).rot(j as f32 * 2.1 + i as f32);
            let h = h * (0.75 + 0.12 * j as f32);
            m.bx(pt(p, h / 2.), [0.05, h, 0.05], LEAF);
            m.bx(pt(p, h), [0.09, 0.28, 0.09], 0x6a4e39);
        }
    });
}
fn deck(m: &mut Mesh, a: V, b: V) {
    slab(m, a, b, 0.0535, 0x4a3a2c);
    let along = (b.0 - a.0) > (b.1 - a.1);
    let l = if along { b.0 - a.0 } else { b.1 - a.1 };
    let n = (l / 0.42) as i32;
    for i in 0..n {
        let t = (i as f32 + 0.5) * l / n as f32;
        let (p, q) = if along {
            (V(a.0 + t, a.1), V(a.0 + t, b.1))
        } else {
            (V(a.0, a.1 + t), V(b.0, a.1 + t))
        };
        m.line(
            p,
            q,
            0.0595,
            0.37,
            [PLANK, 0xe4a566, WOOD][(hash(i) * 2.9) as usize],
        );
    }
    // Mooring posts at the corners.
    for q in [a, b, V(a.0, b.1), V(b.0, a.1)] {
        m.drum(q, 0., 0.75, 0.13, 0x603e26, 8);
        m.drum(q, 0.75, 0.08, 0.15, WHITE, 8);
    }
}
fn lake(m: &mut Mesh) {
    water(m, SMITH.0, SMITH.1, STONEWORK);
    for i in 0..230 {
        let p = V(hash(i) * 58. - 29., hash(i + 300) * 25. - 5.);
        if in_lake(p, -2.) {
            fleck(
                m,
                p,
                V(0.3 + 0.4 * hash(i + 90), 0.05),
                0.035,
                0.0485,
                0xb8efed,
            );
        }
    }
    // The old bathing beach, on the south shore.
    for i in 0..30 {
        let u = |i: i32| {
            let x = -9. + i as f32 * 0.6;
            let e = 1. - (x / 9.).powi(2);
            (V(x, 21. - 2.6 * e), V(x, 21. - 0.2 * e))
        };
        let ((a, b), (c, d)) = (u(i), u(i + 1));
        m.quad([a, c, d, b].map(|p| pt(p, 0.0505)), SAND, 1.);
    }
    deck(m, V(-4., -3.4), V(4., 3.6));
    for s in [-1., 1.] {
        deck(m, V(s * 26. - 3.2, -1.6), V(s * 26. + 3.2, 2.8));
        deck(m, V(s * 31. - 1.8, 0.), V(s * 31. + 1.8, 1.6));
        for i in 0..46 {
            let a = [0.12 + hash(i) * 0.5, PI - 0.12 - hash(i) * 0.5][usize::from(s > 0.)];
            let p = bank(SMITH.0, SMITH.1, a) + V(hash(i + 50) - 0.5, hash(i + 80) - 0.5);
            reeds(m, p, i);
        }
    }
    // Kayaks and paddle boards nudge the docks.
    for (i, &(x, z, a)) in [
        (-4.9, 1., 1.5),
        (4.9, 0.2, 1.6),
        (-27., 3.6, 0.1),
        (26., 3.7, 3.1),
        (-13., 8., 0.6),
        (13.6, 17., 2.7),
        (3.6, 8.4, 0.3),
        (-21., 5.6, 2.4),
    ]
    .iter()
    .enumerate()
    {
        let q = V(x, z);
        let k = [RED, 0x3d9455, 0xe8742c, 0x7a4aa0][i % 4];
        m.rigid(pt(q, 0.), |m| {
            kayak(m, pt(q, 0.2), EAST.rot(a), 3., k);
            if i > 3 {
                figure(m, pt(q, 0.3), EAST.rot(a), SHIRTS[i % 6], true);
                m.oriented(pt(q, 0.95), [0.07, 0.07, 2.1], WOOD, EAST.rot(a + 0.3));
            }
        });
    }
}

/// Shallow hipped roof with deep eaves. `w` and `d` are measured at the eaves.
fn hipped(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, rise: f32, k: u32) {
    let (a, b) = (w / 2., d / 2.);
    let r = (a - b).max(0.);
    let s = (b - a).max(0.);
    let e = |x: f32, z: f32| pt(q + V(x, z), y);
    let t = |x: f32, z: f32| pt(q + V(x, z), y + rise);
    let n = |l: f32| (l * 1.8) as usize;
    tiles(m, [e(-a, b), e(a, b), t(r, s), t(-r, s)], n(w), k);
    tiles(m, [e(a, -b), e(-a, -b), t(-r, -s), t(r, -s)], n(w), k);
    tiles(m, [e(-a, -b), e(-a, b), t(-r, s), t(-r, -s)], n(d), k);
    tiles(m, [e(a, b), e(a, -b), t(r, -s), t(r, s)], n(d), k);
    m.bx(t(0., 0.), [2. * r + 0.3, 0.22, 2. * s + 0.3], 0x35564a);
}
/// Gabled roof with its ridge along x, or along z.
fn gabled(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, rise: f32, k: u32, wall: u32) {
    let start = m.0.len();
    let e = |x: f32, z: f32, y: f32| [x, y, z];
    let (a, b) = (w / 2., d / 2.);
    let n = (w * 1.6) as usize;
    let top = y + rise;
    tiles(
        m,
        [e(-a, b, y), e(a, b, y), e(a, 0., top), e(-a, 0., top)],
        n,
        k,
    );
    tiles(
        m,
        [e(a, -b, y), e(-a, -b, y), e(-a, 0., top), e(a, 0., top)],
        n,
        k,
    );
    for s in [-1., 1.] {
        let x = s * (a - 0.4);
        m.tri(
            e(x, -b + 0.4, y),
            e(x, b - 0.4, y),
            e(x, 0., top - 0.12),
            wall,
            1.,
        );
        for z in [-b, b] {
            m.quad(
                [
                    e(s * a, z, y - 0.2),
                    e(s * a, z, y + 0.04),
                    e(s * a, 0., top + 0.06),
                    e(s * a, 0., top - 0.18),
                ],
                WHITE,
                1.,
            );
        }
        m.bx(
            e(s * (a - 0.32), y + rise * 0.42, 0.),
            [0.08, 0.7, 0.7],
            GLASS,
        );
    }
    m.bx(e(0., top + 0.03, 0.), [w, 0.14, 0.2], k);
    for v in m.0[start..].chunks_exact_mut(6) {
        v[0] += q.0;
        v[2] += q.1;
    }
}
fn pane(m: &mut Mesh, o: Pt, d: V, w: f32, h: f32) {
    m.oriented(on(o, d, 0., 0., 0.02), [w + 0.24, h + 0.24, 0.12], WHITE, d);
    m.oriented(on(o, d, 0., 0., 0.06), [w, h, 0.1], GLASS, d);
    m.oriented(on(o, d, 0., 0., 0.1), [0.07, h, 0.08], WHITE, d);
    m.oriented(on(o, d, 0., h * 0.12, 0.1), [w, 0.07, 0.08], WHITE, d);
    m.oriented(
        on(o, d, 0., -h / 2. - 0.1, 0.12),
        [w + 0.4, 0.1, 0.3],
        WHITE,
        d,
    );
}
/// Long rows of shingles on a shallow hipped roof. `w` and `d` at the eaves.
fn shingled(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, rise: f32, k: u32) {
    let (a, b) = (w / 2., d / 2.);
    let e = a.min(b);
    let n = (e * 2.2) as i32;
    for i in 0..n {
        let c = |t: f32, up: f32, x: f32, z: f32| {
            let (a, b) = (a - e * t, b - e * t);
            pt(q + V(x * a, z * b), y + rise * t + up)
        };
        let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        for (j, (x0, z0, x1, z1)) in [
            (-1., 1., 1., 1.),
            (1., 1., 1., -1.),
            (1., -1., -1., -1.),
            (-1., -1., -1., 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let s = 0.9 + 0.16 * hash(i * 5 + j as i32) - 0.05 * (i % 2) as f32;
            m.quad(
                [
                    c(t, 0.06, x0, z0),
                    c(t, 0.06, x1, z1),
                    c(u, 0., x1, z1),
                    c(u, 0., x0, z0),
                ],
                k,
                s,
            );
        }
    }
    for s in [-1., 1.] {
        for e2 in [-1., 1.] {
            rod(
                m,
                pt(q + V(s * a, e2 * b), y + 0.08),
                pt(q + V(s * (a - e), e2 * (b - e)), y + rise + 0.04),
                0.09,
                0x6d6258,
            );
        }
    }
    m.bx(
        pt(q, y + rise),
        [2. * (a - e) + 0.3, 0.16, 2. * (b - e) + 0.3],
        0x6d6258,
    );
}
/// The boathouse: tall white piers, green panels between them below, an open
/// pavilion above, and a shallow shingled roof over a green cornice.
fn boathouse(m: &mut Mesh) {
    let at = |x: f32, y: f32, z: f32| pt(HOUSE + V(x, z), y);
    m.bx(at(0., 1.55, 0.), [25.2, 2.9, 8.2], FERN);
    m.bx(at(0., 0.14, 0.), [26.1, 0.28, 9.1], 0xb7a68c);
    m.bx(at(0., 3.05, 0.), [25.9, 0.3, 8.9], FERN);
    // Boards on the dance floor.
    for i in 0..21 {
        let z = -4.3 + i as f32 * 0.41;
        m.quad(
            [
                at(-12.9, 3.207, z),
                at(12.9, 3.207, z),
                at(12.9, 3.207, z + 0.39),
                at(-12.9, 3.207, z + 0.39),
            ],
            0xbb8851,
            0.95 + 0.2 * hash(i),
        );
    }
    // Between the piers: dark sashes over green panels, and boat doors.
    let bay = |m: &mut Mesh, o: Pt, d: V, w: f32, door: bool| {
        if door {
            m.oriented(on(o, d, 0., 1.35, 0.03), [w, 2.2, 0.1], 0x2b4f45, d);
            for i in -2..=2 {
                m.oriented(
                    on(o, d, i as f32 * w * 0.2, 1.35, 0.09),
                    [0.07, 2.1, 0.05],
                    COPPER,
                    d,
                );
            }
            for y in [0.5, 2.2] {
                m.oriented(on(o, d, 0., y, 0.1), [w, 0.1, 0.05], COPPER, d);
            }
            return;
        }
        m.oriented(on(o, d, 0., 1.68, 0.03), [w, 1.45, 0.1], GLASS, d);
        for i in -2..=2 {
            m.oriented(
                on(o, d, i as f32 * w * 0.25, 1.68, 0.08),
                [0.07, 1.45, 0.06],
                COPPER,
                d,
            );
        }
        for y in [0.95, 1.7, 2.42] {
            m.oriented(on(o, d, 0., y, 0.08), [w, 0.09, 0.07], COPPER, d);
        }
        m.oriented(on(o, d, 0., 0.58, 0.06), [w * 0.8, 0.44, 0.06], 0x4d8a74, d);
    };
    for i in -3..=3 {
        bay(m, at(i as f32 * 3.556, 0., 4.12), EAST, 2.4, i % 3 == 0);
    }
    for i in -1..=1 {
        bay(m, at(-12.62, 0., i as f32 * 2.635), SOUTH, 1.5, i == 0);
    }
    let start = m.0.len();
    for s in [-1., 1.] {
        // Dark railings upstairs, open at the ends where the steps arrive.
        railing(
            m,
            HOUSE + V(-12.4, s * 4.1),
            HOUSE + V(12.4, s * 4.1),
            3.2,
            0x2b3f3a,
        );
        for e in [-1., 1.] {
            railing(
                m,
                HOUSE + V(s * 12.6, e * 1.9),
                HOUSE + V(s * 12.6, e * 3.4),
                3.2,
                0x2b3f3a,
            );
        }
        // Cornice: cream panels in a green frame, a bracket over every pier.
        m.bx(at(0., 6.4, s * 4.1), [25.9, 0.8, 0.7], FERN);
        m.bx(at(s * 12.6, 6.4, 0.), [0.7, 0.8, 8.9], FERN);
    }
    for i in -3..=3_i32 {
        for (h, l, k) in [
            (0.44, 2.3, 0xe8dcc0),
            (0.26, 2., COPPER),
            (0.14, 1.8, 0xe8dcc0),
        ] {
            let out = 4.46 + 0.02 * (0.5 - h);
            m.bx(
                at(i as f32 * 3.556, 6.42, out),
                [l, h, 0.06 + 0.1 * (0.5 - h)],
                k,
            );
            if i.abs() < 2 {
                m.bx(
                    at(-12.97 - 0.02 * (0.5 - h), 6.42, i as f32 * 2.635),
                    [0.06 + 0.1 * (0.5 - h), h, l * 0.62],
                    k,
                );
            }
        }
    }
    for i in 0..8 {
        let x = -12.45 + i as f32 * 3.556;
        for s in [-1., 1.] {
            m.bx(at(x, 6.72, s * 4.7), [0.3, 0.24, 0.8], COPPER);
        }
        if i < 4 {
            m.bx(
                at(-13.2, 6.72, -3.95 + i as f32 * 2.635),
                [1., 0.24, 0.3],
                COPPER,
            );
        }
    }
    // Ceiling, gutter and the bulbs that trace the eaves.
    m.bx(at(0., 6.88, 0.), [27.4, 0.12, 10.4], 0xf6f2e6);
    shingled(m, HOUSE, 27.6, 10.6, 6.95, 1.9, 0x9a8b7c);
    for i in 0..=46 {
        let x = i as f32 * 0.59 - 13.57;
        let mut bulb = |q: V| {
            let q = pt(HOUSE + q, 6.82);
            m.rigid(q, |m| m.glow(|m| m.bx(q, [0.11; 3], 0xffe9b8)));
        };
        bulb(V(x, 5.25));
        if i % 5 < 2 {
            bulb(V(-13.75, x * 0.38));
        }
    }
    m.drum(HOUSE, 8.7, 4.6, 0.09, WHITE, 8);
    wolf::cutaway(m, start);
    // Name board on the lake front, black like the ones at the park's gates.
    m.bx(at(0., 3.85, 4.72), [9.2, 1.7, 0.16], 0x1b2226);
    for y in [2.94, 4.76] {
        m.bx(at(0., y, 4.76), [9.5, 0.16, 0.34], COPPER);
    }
    for x in [-4.67, 4.67] {
        m.bx(at(x, 3.85, 4.76), [0.16, 1.98, 0.34], COPPER);
    }
    lettering(m, at(0., 3.85, 4.85), EAST, "WASH PARK", 0.15, 0xfff6e0);
    // Benches upstairs, thin enough to step over.
    for x in [-7.1, 0., 7.1] {
        m.bx(at(x, 3.6, -3.7), [2., 0.1, 0.4], WOOD);
        for e in [-0.8, 0.8] {
            m.bx(at(x + e, 3.4, -3.7), [0.1, 0.4, 0.36], DARK);
        }
    }
}

/// Clipped grass rinks with their gutters, for the bowlers of the west side.
fn bowling(m: &mut Mesh) {
    let c = V(-31., -37.6);
    mat(m, c, 26., 25., 0.0115, 0x629740);
    for s in [-1., 1.] {
        let q = c + V(s * 6.2, 0.);
        mat(m, q, 10.6, 20.4, 0.0175, 0x4a3a2c);
        mat(m, q, 10., 19.8, 0.0235, 0x81b457);
        for i in 0..5 {
            let x = q.0 - 4. + 2. * i as f32;
            if i % 2 == 0 {
                slab(
                    m,
                    V(x - 1., q.1 - 9.9),
                    V(x + 1., q.1 + 9.9),
                    0.0295,
                    0xadcd62,
                );
            }
            // Rink pegs and the bowls that came to rest.
            for e in [-1., 1.] {
                m.bx(pt(V(x, q.1 + e * 9.8), 0.14), [0.18, 0.28, 0.06], WHITE);
            }
            let jack = V(x + 0.3, q.1 - 5. + 3. * hash(i + 4));
            m.rigid(pt(jack, 0.), |m| {
                m.drum(jack, 0.03, 0.15, 0.09, WHITE, 8);
                for j in 0..5 {
                    let v = V(0.35 + 0.8 * hash(i * 7 + j), 0.).rot(j as f32 * 1.4);
                    let k = [0x20262c, 0x7d1f22][j as usize % 2];
                    lathe(
                        m,
                        jack + v,
                        &[(0.08, 0.03), (0.16, 0.13), (0.09, 0.24)],
                        k,
                        9,
                    );
                }
            });
        }
    }
    // Two in whites, one of them on a knee.
    for (i, &(x, z)) in [(-26.9, -28.6), (-35.2, -47.2), (-38.8, -30.)]
        .iter()
        .enumerate()
    {
        person(m, V(x, z), 1.6 + i as f32 * 3., 1, 0.);
    }
}
/// Two hard courts in the east, blue on green.
fn tennis(m: &mut Mesh) {
    mat(m, V(31., -37.6), 25.4, 25.4, 0.0205, 0x3a6b52);
    for x in [25., 37.2] {
        let q = V(x, -37.6);
        mat(m, q, 8.6, 19.8, 0.0265, 0x31658c);
        frame(m, q, 8.6, 19.8, 0.0325, 0.12, WHITE);
        for s in [-1., 1.] {
            m.line(
                q + V(s * 3.2, -9.9),
                q + V(s * 3.2, 9.9),
                0.0326,
                0.1,
                WHITE,
            );
            m.line(
                q + V(-3.2, s * 5.3),
                q + V(3.2, s * 5.3),
                0.0327,
                0.1,
                WHITE,
            );
            m.drum(q + V(s * 4.8, 0.), 0., 1.15, 0.07, 0x20262c, 8);
        }
        m.line(q + V(0., -5.3), q + V(0., 5.3), 0.0328, 0.1, WHITE);
        for i in 0..3 {
            m.bx(pt(q, 0.25 + i as f32 * 0.3), [9.6, 0.03, 0.03], DARK);
        }
        for i in -18..=18 {
            m.bx(
                pt(q + V(i as f32 * 0.26, 0.), 0.55),
                [0.025, 0.9, 0.025],
                DARK,
            );
        }
        m.bx(pt(q, 1.05), [9.6, 0.14, 0.06], WHITE);
        for i in 0..9 {
            let p = q + V(hash(i + x as i32) * 9. - 4.5, hash(i * 3 + 7) * 18. - 9.);
            m.rigid(pt(p, 0.), |m| m.drum(p, 0.034, 0.12, 0.07, 0xd6e84a, 6));
        }
    }
    for (i, &(x, z, a)) in [
        (23.4, -46.6, 1.4),
        (26.6, -28.4, -1.7),
        (35.4, -47., 1.7),
        (39.2, -29.4, -1.4),
    ]
    .iter()
    .enumerate()
    {
        let q = V(x, z);
        person(m, q, a, i + 1, 0.);
        m.rigid(pt(q, 0.), |m| {
            let hand = q + EAST.rot(a + 0.9) * 0.5;
            let tip = hand + EAST.rot(a + 0.4) * 0.55;
            rod(m, pt(hand, 1.2), pt(tip, 1.5), 0.03, DARK);
            m.drum(tip, 1.5, 0.04, 0.2, RED, 10);
        });
    }
}
fn playground(m: &mut Mesh) {
    // Soft surfacing in swirls, then a sandpit.
    let c = V(0., -35.6);
    let blob = |m: &mut Mesh, q: V, r: V, y: f32, k: u32, seed: f32| {
        let v = |i: i32| {
            let a = i as f32 * TAU / 40.;
            q + V(a.cos() * r.0, a.sin() * r.1) * (1. + 0.07 * (a * 3. + seed).sin())
        };
        for i in 0..40 {
            m.tri(pt(q, y), pt(v(i), y), pt(v(i + 1), y), k, 1.);
        }
    };
    blob(m, c, V(14.2, 11.6), 0.0255, STONEWORK, 0.);
    blob(m, c, V(13.7, 11.1), 0.0315, 0x4f8f9c, 0.);
    blob(m, c + V(5., 2.), V(7., 7.4), 0.0375, 0xd8764a, 2.);
    blob(m, c + V(-7.6, -5.), V(4.6, 4.2), 0.0378, SAND, 1.);
    blob(m, c + V(-7., 5.6), V(3.4, 2.6), 0.0376, 0x7fb069, 3.);
    // Hopscotch.
    for i in 0..8 {
        let q = V(
            2.2 + if i % 3 == 2 { 0.4 } else { 0. },
            -25.2 - i as f32 * 0.72,
        );
        frame(m, q, 0.66, 0.66, 0.044, 0.07, WHITE);
        if i % 3 == 2 {
            frame(m, q - V(0.8, 0.), 0.66, 0.66, 0.0442, 0.07, WHITE);
        }
    }
    // Swings hang from thin frames.
    for (x, z) in [(-12., -34.6), (5., -47.4)] {
        let q = V(x, z);
        m.rigid(pt(q, 0.), |m| {
            for s in [-1., 1.] {
                for e in [-0.8, 0.8] {
                    rod(
                        m,
                        pt(q + V(s * 1.8, e), 0.),
                        pt(q + V(s * 1.8, 0.), 2.5),
                        0.07,
                        RED,
                    );
                }
            }
            rod(
                m,
                pt(q - V(1.8, 0.), 2.5),
                pt(q + V(1.8, 0.), 2.5),
                0.07,
                RED,
            );
            for (s, sway) in [(-0.8, 0.5), (0.8, -0.3)] {
                for e in [-0.22, 0.22] {
                    rod(
                        m,
                        pt(q + V(s + e, 0.), 2.5),
                        pt(q + V(s + e, sway), 0.55),
                        0.02,
                        DARK,
                    );
                }
                m.bx(pt(q + V(s, sway), 0.55), [0.55, 0.07, 0.28], 0x20262c);
            }
        });
    }
    // Buckets left in the sand.
    for i in 0..7 {
        let p = V(-7.6 + hash(i) * 5. - 2.5, -40.6 + hash(i + 9) * 4. - 2.);
        m.rigid(pt(p, 0.), |m| {
            m.drum(p, 0.03, 0.26, 0.14, PETALS[i as usize % 6], 8);
            lathe(m, p + V(0.5, 0.2), &[(0.3, 0.03), (0.06, 0.3)], 0xd8c48c, 9);
        });
    }
}
/// A flowerbed in stripes, ankle high so that nobody trips.
fn bed(m: &mut Mesh, q: V, w: f32, d: f32, seed: usize) {
    mat(m, q, w + 0.36, d + 0.36, 0.0275, 0xe2d3b6);
    mat(m, q, w, d, 0.0335, 0x4a3a2c);
    let (nx, nz) = ((w * 2.3) as i32, (d * 2.3) as i32);
    for i in 0..nx {
        for j in 0..nz {
            let edge = i == 0 || j == 0 || i == nx - 1 || j == nz - 1;
            let p = q + V(
                ((i as f32 + 0.5) / nx as f32 - 0.5) * w,
                ((j as f32 + 0.5) / nz as f32 - 0.5) * d,
            );
            let ring = i.min(nx - 1 - i).min(j).min(nz - 1 - j) as usize;
            let h = 0.16 + 0.05 * ring as f32 + 0.07 * hash(i * 7 + j);
            m.drum(p, 0.03, h, 0.2, LEAF, 5);
            // Narrow borders are all bloom.
            if !edge || nx.min(nz) < 4 {
                m.drum(p, h + 0.03, 0.08, 0.15, PETALS[(ring + seed) % 6], 6);
            }
        }
    }
}
/// The Perennial Garden's beds, and a parterre after Mount Vernon's, south-west.
fn gardens(m: &mut Mesh) {
    let c = V(-34.6, 38.4);
    mat(m, c, 34.4, 20.6, 0.0205, GRAVEL);
    for i in 0..500 {
        let p = c + V(hash(i) * 34. - 17., hash(i + 500) * 20. - 10.);
        m.line(
            p,
            p + V(0.08, 0.02),
            0.0262,
            0.06,
            [0xb09468, 0xf0dcb4][i as usize % 2],
        );
    }
    let mut n = 0;
    for s in [-1., 1.] {
        for (x, z, w, d) in [
            (5.6, -5.6, 5., 4.4),
            (5.6, 6.6, 5., 3.2),
            (12.4, -5.6, 4.6, 4.4),
            (12.6, 6.9, 4.6, 1.8),
            (13., -0.6, 4.4, 2.4),
        ] {
            bed(m, c + V(s * x, z), w, d, n);
            n += 1;
        }
    }
    // Box scrolls in the lawn around the garden house, as at Mount Vernon.
    for i in 0..4 {
        let q = c + V(4.6, 0.).rot(PI / 4. + i as f32 * PI / 2.) * 0.96;
        for j in 0..16 {
            let a = j as f32 * TAU / 16.;
            let p = q + V(0.75, 0.).rot(a);
            m.drum(p, 0.02, 0.34, 0.16, LEAF, 5);
        }
        m.drum(q, 0.02, 0.5, 0.28, 0xe8486a, 8);
    }
    for (x, z) in [(-7., -9.6), (7., -9.6), (-16.4, 2.8), (16.4, 2.8)] {
        urn(m, c + V(x, z), 0., 1.1);
    }
}
fn big_field(m: &mut Mesh) {
    // Volleyball as far as the trees. Every net is somebody's birthday.
    for (i, &(x, z)) in [
        (0., 34.6),
        (24., 34.8),
        (45.6, 34.6),
        (28.2, 46.8),
        (43.8, 47.),
    ]
    .iter()
    .enumerate()
    {
        let q = V(x, z);
        // Bare ground where the servers stand.
        for s in [-1., 1.] {
            m.drum(q + V(s * 2.4, 2.4), 0., 0.0105, 1.3, 0xc2a878, 20);
            m.drum(q + V(s * 2.4, -2.4), 0., 0.0105, 1.1, 0xc2a878, 20);
        }
        if i == 1 {
            mat(m, q, 10.8, 8.8, 0.0225, SAND);
        }
        court(m, q, q + V(-3.4, 2.6));
        for (j, &(dx, dz)) in [(-2.6, 1.6), (2.8, 2.8), (1.2, -1.8), (-3., -2.7)]
            .iter()
            .enumerate()
        {
            if (i + j) % 4 != 3 {
                let turn = if dz > 0. { -1.6 } else { 1.6 };
                person(m, q + V(dx, dz), turn + 0.3 * j as f32, i * 3 + j, 0.);
            }
        }
    }
    // Lawn games on the other side of the middle court.
    for z in [31., 38.] {
        let q = V(-11.8, z);
        let tilt = if z > 35. { 1. } else { -1. };
        m.rigid(pt(q, 0.), |m| {
            let c = |x: f32, e: f32, y: f32| pt(q + V(x, e * tilt), y);
            m.quad(
                [
                    c(-0.4, -0.7, 0.08),
                    c(0.4, -0.7, 0.08),
                    c(0.4, 0.7, 0.42),
                    c(-0.4, 0.7, 0.42),
                ],
                BLUE,
                1.,
            );
            m.drum(q + V(0., 0.4 * tilt), 0.35, 0.03, 0.13, 0x15161c, 9);
        });
    }
}
/// Lawn between the cottage, the bathhouse and the shed, down the east side.
fn east_lawn(m: &mut Mesh) {
    // Paths to the doors, lined with annuals.
    for (a, b) in [
        (V(55., 17.4), V(75.6, 17.4)),
        (V(55., 34.), V(75.6, 34.)),
        (V(66.4, 17.4), V(66.4, 80.)),
    ] {
        m.line(a, b, 0.0135, 1.9, STONEWORK);
        m.line(a, b, 0.0195, 1.6, GRAVEL);
    }
    for (x, z, w, d, k) in [
        (71.4, 23.1, 7., 0.9, 0),
        (61.6, 15.4, 5., 1.1, 2),
        (61.6, 32., 5., 1.1, 4),
        (72., 39.3, 6., 0.9, 1),
    ] {
        bed(m, V(x, z), w, d, k);
    }
    // Half a basketball court with a well-used key.
    let q = V(60.6, 43.6);
    mat(m, q, 9.4, 11., 0.0265, 0x8a8488);
    mat(m, q + V(0., -3.2), 3.6, 4.4, 0.0325, 0xb5573a);
    frame(m, q, 9., 10.6, 0.0385, 0.1, WHITE);
    frame(m, q + V(0., -3.2), 3.6, 4.4, 0.039, 0.1, WHITE);
    m.ring(q + V(0., -1.), 0.0395, 1.7, 0.1, WHITE, 28);
    let h = q + V(0., -5.2);
    m.rigid(pt(h, 0.), |m| {
        m.drum(h, 0., 3., 0.09, 0x243239, 8);
        m.bx(pt(h + V(0., 0.3), 3.1), [1.7, 1.1, 0.07], WHITE);
        m.bx(pt(h + V(0., 0.35), 2.95), [0.6, 0.45, 0.05], RED);
        m.ring(h + V(0., 0.7), 2.72, 0.27, 0.05, 0xe8742c, 12);
    });
    for (i, &(x, z, a)) in [(-2., 1.6, -1.2), (1.6, -0.4, 4.4), (0.4, 3.4, -1.6)]
        .iter()
        .enumerate()
    {
        person(m, q + V(x, z), a, i + 2, 0.);
    }
    // Croquet on the grass between them.
    for (i, &(x, z)) in [(59., 22.), (62., 24.4), (59.4, 27.), (64., 28.6)]
        .iter()
        .enumerate()
    {
        let c = V(x, z);
        m.rigid(pt(c, 0.), |m| {
            for s in [-0.25, 0.25] {
                m.bx(pt(c + V(s, 0.), 0.3), [0.05, 0.6, 0.05], WHITE);
            }
            m.bx(pt(c, 0.6), [0.55, 0.05, 0.05], WHITE);
            m.drum(
                c + V(0.6, 0.5),
                0.,
                0.18,
                0.13,
                [RED, BLUE, 0x3d9455, 0xe8742c][i],
                9,
            );
        });
    }
    person(m, V(60.4, 24.2), 0.4, 5, 0.);
    // A disc, two friends and a hopeful dog.
    let c = V(58.4, 3.4);
    m.rigid(pt(c, 0.), |m| m.drum(c, 1.5, 0.05, 0.2, 0xe8688a, 12));
    person(m, V(57., 1.2), 1., 2, 0.);
    person(m, V(65.6, 10.4), 3.9, 4, 0.);
    let c = V(59.6, 7.6);
    m.rigid(pt(c, 0.), |m| dog(m, c, 2.));
    blanket(m, V(58.4, 11.6), 0.7, RED, WHITE);
}
/// Kitchen gardens and picket fences between the houses on Downing.
fn yards(m: &mut Mesh) {
    for (i, z) in [16.6, 22.8, 34., 39.2, 1.6].into_iter().enumerate() {
        bed(m, V(-71.6, z), 6.4, 0.9, i);
    }
    for (z, d) in [(20., 5.), (36.6, 4.6), (3.6, 3.6)] {
        let x = -66.4;
        for i in 0..(d / 0.34) as i32 {
            m.bx(
                [x, 0.45, z - d / 2. + i as f32 * 0.34],
                [0.05, 0.9, 0.2],
                WHITE,
            );
        }
        for y in [0.3, 0.7] {
            m.bx([x + 0.05, y, z], [0.05, 0.08, d], WHITE);
        }
    }
    // Front walks up to the porches.
    for z in [-42., -29.5, -17., 11., 28.] {
        mat(m, V(-66.4, z), 1.4, 1.6, 0.0265, 0xd8cdb8);
    }
}
fn grasmere(m: &mut Mesh) {
    water(m, V(0., 58.), V(22., 13.6), STONEWORK);
    for i in 0..60 {
        let p = bank(V(0., 58.), V(22., 13.6), PI * (1.08 + 0.84 * hash(i)));
        if p.0.abs() > 4. {
            reeds(m, p + V(0., hash(i + 5) * 0.8), i);
        }
    }
}

fn hedge(m: &mut Mesh, p: V, w: f32, h: f32, d: f32) {
    m.bx(pt(p, h / 2.), [w, h, d], LEAF);
    m.bx(pt(p, h - 0.06), [w - 0.12, 0.14, d - 0.12], 0x77aa52);
    // Leaves break up the clipped faces.
    for i in 0..((w * h + d * h) * 9.) as i32 {
        let (u, y) = (hash(i) - 0.5, 0.1 + hash(i + 31) * (h - 0.2));
        let q = if (i as f32) < w * h * 9. {
            p + V(u * w, d / 2. + 0.01)
        } else {
            p + V(-w / 2. - 0.01, u * d)
        };
        m.bx(
            pt(q, y),
            [0.09; 3],
            [0x629740, 0x77aa52, 0xadcd62][i as usize % 3],
        );
    }
}
fn stones(m: &mut Mesh, p: V, w: f32, h: f32, d: f32) {
    m.bx(pt(p, h * 0.45), [w - 0.1, h * 0.9, d - 0.1], 0xa8906c);
    m.bx(pt(p, h - 0.09), [w, 0.18, d], 0xe2d3b6);
    for row in 0..3 {
        for (l, along) in [(w, true), (d, false)] {
            let n = (l / 0.7) as i32;
            for i in 0..n {
                let u = ((i as f32 + 0.5 + 0.2 * (row % 2) as f32) / n as f32 - 0.5) * (l - 0.2);
                let (q, s) = if along {
                    (V(u, d / 2. - 0.05), [0.62, 0.3, 0.12])
                } else {
                    (V(-w / 2. + 0.05, u), [0.12, 0.3, 0.62])
                };
                m.bx(
                    pt(p + q, 0.2 + row as f32 * 0.34),
                    s,
                    [STONEWORK, 0xb7a68c, 0xd6bf98][(hash(i + row * 9 + l as i32) * 2.9) as usize],
                );
            }
        }
    }
}
/// Timber trough of long grass and daisies.
fn trough(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 0.5), [w - 0.1, 1., d - 0.1], 0x67442e);
    for y in [0.22, 0.56, 0.9] {
        m.bx(pt(p, y), [w, 0.3, d], WOOD);
    }
    m.bx(pt(p, 1.06), [w - 0.24, 0.1, d - 0.24], 0x4a3a2c);
    for i in 0..(w * d * 7.) as i32 {
        let q = p + V(
            (hash(i) - 0.5) * (w - 0.5),
            (hash(i + 33) - 0.5) * (d - 0.5),
        );
        let h = 0.18 + 0.24 * hash(i + 5);
        m.rigid(pt(q, 1.1), |m| {
            m.drum(
                q,
                1.05,
                h,
                0.13,
                [LEAF, 0x629740, 0xadcd62][i as usize % 3],
                5,
            );
            if i % 2 == 0 {
                m.drum(q, 1.05 + h, 0.07, 0.12, PETALS[(i / 9) as usize % 6], 6);
            }
        });
    }
}
/// Team bench: lockers below, bags, towels and bottles on top.
fn benched(m: &mut Mesh, p: V, w: f32, d: f32) {
    let long = w > d;
    let (l, t) = (w.max(d), w.min(d));
    let f = if long { EAST } else { SOUTH };
    let r = V(-f.1, f.0);
    m.oriented(pt(p, 0.5), [l - 0.1, 1., t - 0.1], 0x35506e, f);
    for i in 0..4 {
        m.oriented(
            pt(p + r * ((i as f32 - 1.5) * t * 0.25), 1.12),
            [l, 0.16, t * 0.22],
            0xe4a566,
            f,
        );
    }
    for i in 0..5 {
        for s in [-1., 1.] {
            let q = p + f * ((i as f32 - 2.) * l * 0.2) + r * (s * (t / 2. - 0.03));
            m.oriented(pt(q, 0.5), [l * 0.17, 0.76, 0.06], WHITE, f);
        }
        let q = p + f * ((i as f32 - 2.) * l * 0.19 + 0.2) + r * (0.3 * (i as f32 * 2.).sin());
        m.rigid(pt(q, 1.2), |m| match i % 3 {
            0 => {
                m.oriented(pt(q, 1.4), [0.9, 0.4, 0.46], [RED, 0x7a4aa0][i / 3], f);
                m.oriented(pt(q, 1.62), [0.5, 0.05, 0.08], DARK, f);
            }
            1 => m.oriented(pt(q, 1.22), [0.8, 0.05, 0.6], [WHITE, 0xf2a0b8][i / 3], f),
            _ => {
                for e in [-0.2, 0.1, 0.35] {
                    m.drum(q + f * e, 1.2, 0.32, 0.08, 0xe8742c, 7);
                }
            }
        });
    }
}
/// One of the park's old elms, ringed by a bench. It fades near the player.
fn elm(m: &mut Mesh, p: V) {
    m.bx(pt(p, 0.45), [1.7, 0.9, 1.7], 0x67442e);
    m.bx(pt(p, 1.12), [2.4, 0.16, 2.4], 0xe4a566);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(pt(p + V(x, z), 0.52), [0.16, 1.04, 0.16], DARK);
        }
    }
    let look = Look {
        cut: true,
        ..Look::of(0xffffff)
    };
    let f = EAST.rot(p.0 + p.1);
    m.model(Model::TREE, Pose::stand(p, 0., f).grow(2.), look);
}
/// Picnic shelter: stone walls to the waist, posts and a shingled roof.
fn shelter(m: &mut Mesh, p: V, w: f32, d: f32) {
    stones(m, p, w - 0.1, 1.15, d - 0.1);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (w / 2. - 0.2), z * (d / 2. - 0.2)), 1.7),
                [0.24, 1.7, 0.24],
                WOOD,
            );
        }
    }
    m.bx(pt(p, 2.5), [w + 0.2, 0.16, d + 0.2], WOOD);
    shingled(m, p, w + 0.7, d + 0.7, 2.55, 0.65, 0x7c6a5c);
}
fn pedal_boat(m: &mut Mesh, p: V, w: f32, d: f32, k: u32) {
    let long = w > d;
    let (l, b) = (w.max(d), w.min(d));
    let f = if long { EAST } else { SOUTH };
    let r = V(-f.1, f.0);
    let at = |x: f32, y: f32, z: f32| pt(p + f * x + r * z, y);
    for s in [-1., 1.] {
        hull(
            m,
            at(0., 0.3, s * (b / 2. - 0.33)),
            f,
            (l, 0.66, 0.6),
            0.6,
            k,
        );
        m.oriented(
            at(0., 0.47, s * (b / 2. - 0.1)),
            [l * 0.8, 0.1, 0.06],
            WHITE,
            f,
        );
    }
    m.oriented(at(0., 0.42, 0.), [l * 0.8, 0.3, b * 0.86], k, f);
    m.oriented(at(0., 0.6, 0.), [l * 0.76, 0.06, b * 0.8], WHITE, f);
    // Two bucket seats, the paddle wheel's cover, and shade on two poles.
    for s in [-0.45, 0.45] {
        m.oriented(at(0.1, 0.72, s), [0.7, 0.2, 0.7], k, f);
        m.oriented(at(-0.3, 0.94, s), [0.18, 0.6, 0.7], k, f);
        m.oriented(at(0.95, 0.72, s), [0.3, 0.12, 0.3], DARK, f);
        m.oriented(at(-0.62, 1.1, s * 1.4), [0.07, 1.1, 0.07], STEEL, f);
    }
    m.oriented(at(-l * 0.34, 0.82, 0.), [0.62, 0.56, b * 0.7], WHITE, f);
    m.oriented(at(0.5, 0.95, 0.), [0.06, 0.6, 0.06], STEEL, f);
    let c = |x: f32, z: f32, y: f32| at(x, y, z);
    for s in [-1., 1.] {
        let z = s * b * 0.46;
        m.quad(
            [
                c(-1.2, 0., 1.72),
                c(0.62, 0., 1.72),
                c(0.62, z, 1.56),
                c(-1.2, z, 1.56),
            ],
            k,
            1.05,
        );
        m.quad(
            [
                c(-1.2, z, 1.56),
                c(0.62, z, 1.56),
                c(0.62, z, 1.44),
                c(-1.2, z, 1.44),
            ],
            WHITE,
            1.,
        );
    }
    for r in [2.1, 2.7] {
        for i in 0..22 {
            let v = |i: i32| p + V(r, 0.).rot(i as f32 * TAU / 22.);
            if hash(i + (p.0 * 3.) as i32 + (r * 9.) as i32) > 0.35 {
                m.line(v(i), v(i + 1), 0.049, 0.06, 0xb8efed);
            }
        }
    }
}
/// Reeds and iris on a bank of stones, filled in close enough to hide behind.
fn islet(m: &mut Mesh, p: V, r: V, h: f32) {
    boulder(m, p, r, h * 0.8, 0xa8906c);
    m.bx(pt(p, h * 0.45), [r.0 * 1.7, h * 0.9, r.1 * 1.7], 0x5f7c40);
    for i in 0..(r.0 * r.1 * 16.) as i32 {
        let q = p + V(
            (hash(i) - 0.5) * r.0 * 1.6,
            (hash(i + 40) - 0.5) * r.1 * 1.6,
        );
        m.rigid(pt(q, h * 0.8), |m| {
            let b = |m: &mut Mesh, d: V, y: f32, k: u32| {
                m.tri(
                    pt(q + V(-0.09, 0.05), h * 0.8),
                    pt(q + V(0.09, -0.05), h * 0.8),
                    pt(q + d, h * 0.8 + y),
                    k,
                    1.,
                );
            };
            b(m, V(0.2, 0.1), 0.7, LEAF);
            b(m, V(-0.2, 0.05), 0.6, 0xadcd62);
            b(m, V(0.02, 0.1), 0.85, 0x629740);
            if i % 5 == 0 {
                m.bx(pt(q, h * 0.8 + 0.6), [0.16, 0.14, 0.16], 0x8a4fc0);
            }
            if i % 4 == 1 {
                m.bx(pt(q, h * 0.8 + 0.8), [0.09, 0.3, 0.09], 0x6a4e39);
            }
        });
    }
}
fn canoes(m: &mut Mesh, p: V, w: f32, d: f32) {
    for s in [-1., 0., 1.] {
        for e in [-1., 1.] {
            m.bx(
                pt(p + V(s * w * 0.4, e * (d / 2. - 0.06)), 0.85),
                [0.12, 1.7, 0.12],
                WOOD,
            );
        }
        for y in [0.1, 0.62, 1.14] {
            m.bx(pt(p + V(s * w * 0.4, 0.), y), [0.12, 0.1, d], WOOD);
        }
    }
    m.bx(pt(p, 0.75), [w * 0.9, 1.3, d * 0.42], 0x4a3a2c);
    for (row, y) in [0.4, 0.92, 1.42].into_iter().enumerate() {
        for (j, s) in [-0.25, 0.25].into_iter().enumerate() {
            let k = [RED, COPPER, 0xe8742c, WHITE, BLUE, 0x3d9455]
                [(row * 2 + j + p.0.abs() as usize) % 6];
            hull(m, pt(p + V(0., s * d), y), EAST, (w, d * 0.46, 0.5), 0.8, k);
        }
    }
}
/// Brick grill with a hot grate, and the tools for it.
fn grill(m: &mut Mesh, p: V) {
    m.bx(pt(p, 0.55), [2.2, 1.1, 2.2], 0x975645);
    for y in [0.3, 0.6, 0.9] {
        m.bx(pt(p, y), [2.23, 0.03, 2.23], 0xd8cdb8);
    }
    m.bx(pt(p, 1.12), [2.3, 0.16, 2.3], 0xd8cdb8);
    m.bx(pt(p + V(-0.2, 0.2), 1.19), [1.4, 0.05, 1.3], 0x20262c);
    m.rigid(pt(p, 1.2), |m| {
        m.glow(|m| m.bx(pt(p + V(-0.2, 0.2), 1.2), [1.1, 0.04, 1.], 0xc2401c));
        for i in 0..8 {
            m.bx(
                pt(p + V(-0.7 + i as f32 * 0.15, 0.2), 1.24),
                [0.035, 0.03, 1.2],
                STEEL,
            );
        }
        for i in 0..5 {
            let q = p + V(-0.6 + (i % 3) as f32 * 0.4, (i / 3) as f32 * 0.5);
            m.drum(q, 1.25, 0.07, 0.13, 0x7a3f26, 8);
        }
    });
}
/// Drinks for the runners: cups by the hundred.
fn drinks(m: &mut Mesh, p: V, w: f32, d: f32, k: u32) {
    m.bx(pt(p, 0.55), [w, 1.1, d], k);
    m.bx(pt(p, 1.14), [w + 0.1, 0.12, d + 0.1], WHITE);
    for i in 0..5 {
        m.bx(
            pt(p + V((i as f32 - 2.) * w * 0.2, d / 2. + 0.01), 0.55),
            [w * 0.1, 1.06, 0.03],
            WHITE,
        );
    }
    m.rigid(pt(p, 1.2), |m| {
        for i in 0..26 {
            let q = p + V((i % 13) as f32 * 0.2 - 1.3, (i / 13) as f32 * 0.3 - 0.1);
            m.drum(q, 1.2, 0.14, 0.055, [0xe8742c, WHITE][i % 2], 6);
        }
        for s in [-1.5, 1.6] {
            m.drum(p + V(s, 0.), 1.2, 0.6, 0.24, 0xe8742c, 10);
            m.drum(p + V(s, 0.), 1.8, 0.08, 0.26, WHITE, 10);
        }
    });
}
/// A cart on two wheels with a striped umbrella: ices west, bike repairs east.
fn cart(m: &mut Mesh, p: V, w: f32, d: f32, west: bool) {
    let k = if west { 0xe8688a } else { 0x2f8a5a };
    m.bx(pt(p, 0.95), [w - 0.1, 1.2, d - 0.1], k);
    m.bx(pt(p, 1.6), [w, 0.2, d], WHITE);
    m.bx(pt(p, 0.5), [w - 0.4, 0.5, d - 0.3], DARK);
    let long = w > d;
    let l = w.max(d);
    let f = if long { EAST } else { SOUTH };
    let r = V(-f.1, f.0);
    for s in [-1., 1.] {
        for e in [-1., 1.] {
            let c = p + f * (s * l * 0.3) + r * (e * (w.min(d) / 2. - 0.03));
            for i in 0..14 {
                let v = |i: i32, r: f32| {
                    let v = V(r, 0.).rot(i as f32 * TAU / 14.);
                    pt(c + f * v.0, 0.42 + v.1)
                };
                m.tri(pt(c, 0.42), v(i, 0.42), v(i + 1, 0.42), 0x20262c, 1.);
            }
            m.oriented(pt(c, 0.42), [0.2, 0.2, 0.2], STEEL, f);
        }
    }
    for i in 0..(l / 0.5) as i32 {
        let u = -l / 2. + 0.25 + i as f32 * 0.5;
        for e in [-1., 1.] {
            m.oriented(
                pt(p + f * u + r * (e * (w.min(d) / 2. + 0.01)), 1.38),
                [0.25, 0.28, 0.05],
                WHITE,
                f,
            );
        }
    }
    if long {
        let t = if west { "ICE CREAM" } else { "BIKE FIX" };
        lettering(m, pt(p + V(0., d / 2. + 0.03), 0.92), EAST, t, 0.075, WHITE);
    }
    // Wares on the counter.
    for i in 0..6 {
        let q = p + f * (i as f32 * 0.5 - 1.6) + r * 0.3;
        m.rigid(pt(q, 1.7), |m| {
            if west {
                lathe(m, q, &[(0.03, 1.7), (0.1, 1.95)], 0xe4a566, 7);
                lathe(
                    m,
                    q,
                    &[(0.12, 1.95), (0.13, 2.05), (0.04, 2.15)],
                    PETALS[i % 6],
                    7,
                );
            } else {
                m.bx(pt(q, 1.78), [0.3, 0.16, 0.2], [RED, STEEL, 0xe8742c][i % 3]);
            }
        });
    }
}
fn bleachers(m: &mut Mesh, p: V, w: f32, d: f32) {
    for i in 0..4 {
        let (y, z) = (1.7 - 0.42 * i as f32, -d / 2. + (i as f32 + 0.5) * d / 4.);
        m.bx(pt(p + V(0., z), y - 0.06), [w, 0.12, d / 4. - 0.06], STEEL);
        m.bx(
            pt(p + V(0., z - 0.18), y / 2. - 0.1),
            [w - 0.2, y - 0.12, 0.08],
            0x4a5a64,
        );
    }
    for i in -3..=3 {
        let x = i as f32 * (w / 6. - 0.03);
        m.quad(
            [
                pt(p + V(x, -d / 2.), 0.),
                pt(p + V(x, d / 2.), 0.),
                pt(p + V(x, d / 2.), 0.4),
                pt(p + V(x, -d / 2.), 1.6),
            ],
            0x91959c,
            0.9,
        );
    }
}
/// Terraced flowers, three steps down toward the viewer.
fn terrace(m: &mut Mesh, p: V, w: f32, d: f32) {
    for i in 0..3 {
        let y = 1.5 - 0.42 * i as f32;
        let z = -d / 2. + (i as f32 + 0.5) * d / 3.;
        m.bx(pt(p + V(0., z), y / 2.), [w, y, d / 3.], 0xb7a68c);
        m.bx(pt(p + V(0., z), y), [w - 0.2, 0.1, d / 3. - 0.2], 0x4a3a2c);
        for j in 0..(w * 2.6) as i32 {
            let q = p + V(
                -w / 2. + 0.25 + j as f32 / 2.6,
                z + 0.12 * (j % 2) as f32 - 0.06,
            );
            m.drum(q, y, 0.14, 0.2, LEAF, 5);
            m.drum(q, y + 0.14, 0.08, 0.14, PETALS[(i + j as usize / 3) % 6], 6);
        }
    }
}
fn play_castle(m: &mut Mesh, p: V) {
    // Timber fort. Four posts and roofs over a deck, slides on both sides.
    m.bx(pt(p, 1.45), [7.8, 2.9, 5.8], WOOD);
    m.bx(pt(p, 3.1), [8., 0.2, 6.], 0xe4a566);
    for i in -9..=9 {
        m.bx(
            pt(p + V(i as f32 * 0.42, 2.93), 1.5),
            [0.36, 2.8, 0.1],
            [0xe4a566, WOOD, PLANK][(hash(i + 20) * 2.9) as usize],
        );
        if i.abs() < 7 {
            m.bx(
                pt(p + V(-3.93, i as f32 * 0.42), 1.5),
                [0.1, 2.8, 0.36],
                [0xe4a566, WOOD, PLANK][(hash(i + 40) * 2.9) as usize],
            );
        }
    }
    // Climbing holds, a porthole and a crawl tunnel.
    for i in 0..18 {
        let q = on(
            pt(p, 0.),
            EAST,
            1. + 2.6 * hash(i),
            0.4 + 2.2 * hash(i + 60),
            3.,
        );
        m.rigid(q, |m| m.bx(q, [0.2, 0.16, 0.16], PETALS[i as usize % 6]));
    }
    arch(
        m,
        pt(p + V(-2.2, 2.96), 0.05),
        EAST,
        1.3,
        0.8,
        0x20262c,
        RED,
    );
    let start = m.0.len();
    for s in [-1., 1.] {
        let q = p + V(s * 2.4, -1.);
        for (x, z) in [(-1.2, -1.2), (1.2, -1.2), (1.2, 1.2), (-1.2, 1.2)] {
            m.bx(pt(q + V(x, z), 4.1), [0.16, 1.8, 0.16], WOOD);
        }
        let k = if s < 0. { RED } else { BLUE };
        hipped(m, q, 3.2, 3.2, 5., 1.5, k);
        m.drum(q, 6.5, 0.8, 0.03, WHITE, 6);
        m.tri(
            pt(q, 7.3),
            pt(q, 6.9),
            pt(q + V(0.7, 0.1), 7.1),
            0xf08a3c,
            1.,
        );
    }
    railing(m, p + V(-3.9, 2.9), p + V(3.9, 2.9), 3.2, 0xe4a566);
    wolf::cutaway(m, start);
    // Slides end where the surfacing is soft.
    for (s, k) in [(-1., 0xf08a3c), (1., 0x7a4aa0)] {
        for i in 0..8 {
            let v = |i: i32, e: f32, up: f32| {
                let t = i as f32 / 8.;
                let y = 3. * (1. - t) * (1. - t * 0.3) + 0.12;
                pt(p + V(s * (4. + t * 3.4), 1.4 + e), y + up)
            };
            m.quad(
                [
                    v(i, -0.4, 0.),
                    v(i + 1, -0.4, 0.),
                    v(i + 1, 0.4, 0.),
                    v(i, 0.4, 0.),
                ],
                k,
                1.,
            );
            for e in [-0.4, 0.4] {
                m.quad(
                    [
                        v(i, e, 0.),
                        v(i + 1, e, 0.),
                        v(i + 1, e, 0.25),
                        v(i, e, 0.25),
                    ],
                    k,
                    0.86,
                );
            }
        }
    }
}
/// Boat rental hut, one on either dock.
fn hut(m: &mut Mesh, p: V, w: f32, d: f32, west: bool) {
    m.bx(pt(p, 1.3), [w, 2.6, d], WHITE);
    for i in 0..9 {
        m.bx(
            pt(p, 0.25 + i as f32 * 0.28),
            [w + 0.04, 0.03, d + 0.04],
            0xb9b09c,
        );
    }
    let front = pt(p + V(0., d / 2.), 0.);
    m.oriented(
        on(front, EAST, 0., 1.3, 0.02),
        [w - 1.2, 1., 0.1],
        0x20262c,
        EAST,
    );
    m.oriented(
        on(front, EAST, 0., 0.78, 0.2),
        [w - 0.8, 0.1, 0.5],
        WOOD,
        EAST,
    );
    // Life jackets on their pegs.
    for i in 0..5 {
        let q = on(front, EAST, i as f32 * 0.52 - 1.04, 1.32, 0.1);
        m.oriented(q, [0.36, 0.5, 0.1], [0xe8742c, RED][i % 2], EAST);
    }
    pane(m, pt(p + V(-w / 2., 0.), 1.5), SOUTH, 1.2, 1.);
    shingled(m, p, w + 0.9, d + 0.9, 2.56, 0.7, 0x4d8a74);
    m.oriented(on(front, EAST, 0., 2.32, 0.42), [w, 0.66, 0.1], PINE, EAST);
    lettering(
        m,
        on(front, EAST, 0., 2.32, 0.5),
        EAST,
        if west { "BOATS" } else { "KAYAKS" },
        0.066,
        0xffedc9,
    );
}
/// White octagonal garden house west, the tournament desk east.
fn booth(m: &mut Mesh, p: V, west: bool) {
    if west {
        m.bx(pt(p, 0.2), [4., 0.4, 4.], 0xb7a68c);
        m.bx(pt(p, 1.5), [3.6, 2.6, 3.6], WHITE);
        for x in [-1.8, 1.8] {
            for z in [-1.8, 1.8] {
                m.bx(pt(p + V(x, z), 1.5), [0.36, 2.7, 0.36], SHADE);
            }
        }
        m.bx(pt(p, 2.86), [4.1, 0.24, 4.1], SHADE);
        arch(m, pt(p + V(0., 1.8), 0.4), EAST, 1.1, 1.2, PINE, WHITE);
        pane(m, pt(p + V(-1.8, 0.), 1.6), SOUTH, 1.1, 1.2);
        let start = m.0.len();
        lathe(
            m,
            p,
            &[(2.55, 2.98), (1.7, 3.5), (0.7, 4.2), (0.25, 4.9)],
            0xa85440,
            8,
        );
        m.drum(p, 4.9, 0.5, 0.05, WHITE, 6);
        m.drum(p, 5.2, 0.2, 0.14, WHITE, 8);
        wolf::cutaway(m, start);
    } else {
        m.bx(pt(p, 0.6), [3.9, 1.2, 3.9], BLUE);
        m.bx(pt(p, 1.24), [4., 0.12, 4.], WHITE);
        for x in [-1.85, 1.85] {
            for z in [-1.85, 1.85] {
                m.bx(pt(p + V(x, z), 1.5), [0.14, 3., 0.14], WHITE);
            }
        }
        // Brackets are chalked on the board at the back.
        m.bx(pt(p + V(0., -1.7), 1.9), [3.6, 1.3, 0.1], PINE);
        hipped(m, p, 4.4, 4.4, 2.5, 0.75, RED);
        m.bx(pt(p + V(0., 2.2), 2.3), [4.4, 0.5, 0.06], WHITE);
        m.bx(pt(p + V(0., 1.97), 0.7), [3.6, 0.8, 0.06], WHITE);
        lettering(m, pt(p + V(0., 2.02), 0.72), EAST, "SIGN UP", 0.07, RED);
    }
}
/// Craftsman bungalow with a deep porch on Downing Street.
fn home(m: &mut Mesh, p: V, n: usize) {
    let wall = [0x975645, 0xd6c9a4, 0x7d9a86, 0xab6449, 0xb8c2c4][n % 5];
    let roof = [0x5a4a48, 0x47565c, 0x6b4a3c][n % 3];
    let q = p + V(-1.1, 0.);
    m.bx(pt(p, 0.25), [9., 0.5, 9.], 0x968373);
    m.bx(pt(q, 1.6), [6.7, 2.7, 8.6], wall);
    m.bx(pt(q, 0.75), [6.8, 0.16, 8.7], WHITE);
    for x in [-2., 0.6] {
        pane(m, pt(q + V(x, 4.3), 1.75), EAST, 1.5, 1.2);
    }
    for z in [-2.6, 0., 2.6] {
        pane(m, pt(q + V(-3.35, z), 1.75), SOUTH, 1.4, 1.1);
    }
    // Porch: tapered posts on brick piers, a swing, and pots on the steps.
    for z in [-4., -1.2, 1.2, 4.] {
        let c = p + V(4., z);
        m.bx(pt(c, 0.85), [0.75, 0.9, 0.75], 0x975645);
        m.bx(pt(c, 2.1), [0.42, 1.7, 0.42], WHITE);
    }
    m.bx(pt(p + V(3.3, 2.6), 0.95), [0.5, 0.1, 1.5], WOOD);
    let start = m.0.len();
    gabled(m, p, 9.6, 9.8, 2.95, 2.05, roof, wall);
    // Dormer and chimney.
    m.bx(pt(p + V(0.6, 2.6), 4.2), [2.4, 1.1, 1.8], wall);
    m.bx(pt(p + V(0.6, 3.52), 4.25), [1.7, 0.6, 0.08], GLASS);
    m.bx(pt(p + V(0.6, 2.7), 4.8), [2.9, 0.16, 2.5], roof);
    m.bx(pt(p + V(-3., -1.2), 4.7), [0.8, 1.9, 1.], 0x904c39);
    m.bx(pt(p + V(-3., -1.2), 5.7), [1., 0.16, 1.2], WHITE);
    wolf::cutaway(m, start);
}
/// Garage with a planted roof edge, between two bungalows.
fn garage(m: &mut Mesh, p: V, w: f32, d: f32, n: usize) {
    m.bx(
        pt(p, 1.15),
        [w, 2.3, d],
        [0xd6c9a4, 0x7d9a86, 0x975645][n % 3],
    );
    m.bx(pt(p, 2.33), [w + 0.1, 0.16, d + 0.1], WHITE);
    m.bx(pt(p, 2.4), [w - 0.3, 0.03, d - 0.3], 0x6d675e);
    for i in 0..4 {
        m.bx(
            pt(p + V(0., d / 2. + 0.01), 0.35 + i as f32 * 0.42),
            [w * 0.62, 0.38, 0.08],
            WHITE,
        );
        m.bx(
            pt(p + V(w / 2. + 0.01, 0.), 0.35 + i as f32 * 0.42),
            [0.08, 0.38, d * 0.7],
            WHITE,
        );
    }
}
/// Recreation center: brick halls with high windows, joined by glazed links.
fn hall(m: &mut Mesh, p: V, n: usize) {
    let k = 0x975645;
    m.bx(pt(p, 2.2), [9., 4.4, 9.], k);
    m.bx(pt(p, 0.3), [9.1, 0.6, 9.1], 0xb7a68c);
    m.bx(pt(p, 4.4), [9.2, 0.36, 9.2], 0xe2d3b6);
    m.bx(pt(p, 4.59), [8.5, 0.03, 8.5], 0xbcb5a7);
    for i in -3..=3 {
        let u = i as f32 * 1.2;
        m.bx(pt(p + V(u, 4.5), 3.3), [1., 1.1, 0.12], GLASS);
        m.bx(pt(p + V(-4.5, u), 3.3), [0.12, 1.1, 1.], GLASS);
        m.bx(pt(p + V(u + 0.6, 4.52), 2.2), [0.22, 3.6, 0.2], 0x904c39);
        m.bx(pt(p + V(-4.52, u + 0.6), 2.2), [0.2, 3.6, 0.22], 0x904c39);
    }
    let start = m.0.len();
    if n == 1 {
        // Skylights over the pool.
        for i in -2..=2 {
            let q = p + V(0., i as f32 * 1.6);
            m.bx(pt(q, 4.75), [6.4, 0.3, 0.9], WHITE);
            m.bx(pt(q, 4.92), [6., 0.06, 0.6], 0x99aebb);
        }
    } else {
        for (x, z) in [(-2., -1.8), (1.6, 0.6)] {
            m.bx(pt(p + V(x, z), 5.1), [2., 1., 1.6], 0x92a1a6);
            m.drum(p + V(x, z), 5.6, 0.1, 0.55, 0x4a5a64, 16);
        }
    }
    wolf::cutaway(m, start);
    if n == 1 {
        // The name faces the drive.
        let o = pt(p + V(-4.56, 0.), 1.75);
        m.oriented(o, [8.2, 1.7, 0.14], 0x1b2226, SOUTH);
        lettering(
            m,
            on(o, SOUTH, 0., 0.4, 0.12),
            SOUTH,
            "WASH PARK",
            0.066,
            0xffedc9,
        );
        lettering(
            m,
            on(o, SOUTH, 0., -0.4, 0.12),
            SOUTH,
            "RECREATION",
            0.066,
            0xffedc9,
        );
    }
    if n == 2 {
        // Swimmers in tile on the south wall.
        for i in 0..3 {
            let q = pt(p + V(i as f32 * 2.6 - 2.6, 4.6), 1.4 + 0.2 * (i % 2) as f32);
            m.bx(plus(q, [0., -0.35, 0.]), [2.3, 0.3, 0.06], 0x4f8f9c);
            m.bx(q, [1.3, 0.3, 0.07], [RED, 0xf08a3c, 0x7a4aa0][i]);
            m.bx(plus(q, [0.9, 0.12, 0.]), [0.34, 0.34, 0.08], 0xd9a27c);
        }
    }
}
fn link(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 1.1), [w - 0.2, 2.2, d], GLASS);
    m.bx(pt(p, 2.3), [w, 0.2, d + 0.1], WHITE);
    m.bx(pt(p, 0.15), [w, 0.3, d], 0xb7a68c);
    for i in 0..5 {
        m.bx(
            pt(p + V(-w / 2. + 0.08, (i as f32 - 2.) * d * 0.22), 1.15),
            [0.12, 2.1, 0.09],
            WHITE,
        );
    }
}
/// Eugene Field's cottage: white clapboard, steep gables, a vine by the door.
fn cottage(m: &mut Mesh, p: V) {
    m.bx(pt(p, 0.2), [9., 0.4, 9.], 0x975645);
    let q = p + V(0.9, 0.);
    m.bx(pt(q, 1.6), [6.8, 2.8, 8.6], WHITE);
    m.bx(pt(p + V(-3.3, 1.4), 1.4), [2.2, 2.4, 5.6], WHITE);
    for i in 0..9 {
        m.bx(pt(q, 0.6 + i as f32 * 0.27), [6.85, 0.03, 8.65], 0xb9b09c);
    }
    for x in [-2., 2.] {
        pane(m, pt(q + V(x, 4.3), 1.7), EAST, 1.1, 1.4);
        for e in [-0.85, 0.85] {
            m.bx(pt(q + V(x + e, 4.36), 1.7), [0.34, 1.5, 0.08], PINE);
        }
    }
    m.bx(pt(q + V(0., 4.36), 1.35), [1., 2., 0.12], PINE);
    for z in [0., 2.8] {
        pane(m, pt(p + V(-4.4, z), 1.5), SOUTH, 1., 1.2);
    }
    pane(m, pt(q + V(-3.4, -3.), 1.7), SOUTH, 1., 1.3);
    let start = m.0.len();
    gabled(m, p + V(0.4, 0.), 9., 9.4, 2.9, 2.1, 0x6b5a4c, WHITE);
    m.bx(pt(q + V(1.6, -1.), 5.1), [0.9, 1.4, 0.9], 0x904c39);
    m.bx(pt(p + V(-3.4, 1.4), 2.7), [2.7, 0.14, 6.2], 0x6b5a4c);
    wolf::cutaway(m, start);
    for i in 0..70 {
        let v = V(1.05 + 0.5 * (i as f32 * 0.6).sin(), 4.45);
        m.bx(
            pt(q + v, 0.4 + 2.5 * hash(i)),
            [0.2, 0.18, 0.12],
            [LEAF, 0x629740, 0xf2a0b8][i as usize % 3],
        );
    }
    // The statue of his three fishermen stands by the path.
    let o = pt(p + V(0., 4.68), 2.55);
    m.bx(o, [6.4, 0.62, 0.1], PINE);
    lettering(
        m,
        plus(o, [0., 0., 0.08]),
        EAST,
        "EUGENE FIELD",
        0.056,
        0xffedc9,
    );
}
/// The bathhouse: pale stucco, green hipped roof and changing-room doors.
fn bathhouse(m: &mut Mesh, p: V) {
    m.bx(pt(p, 1.6), [9., 3.2, 9.], 0xecd9b4);
    m.bx(pt(p, 0.3), [9.1, 0.6, 9.1], STONEWORK);
    for i in -1..=1 {
        let x = i as f32 * 2.8;
        arch(
            m,
            pt(p + V(x, 4.5), 0.3),
            EAST,
            1.5,
            1.15,
            [PINE, GLASS][usize::from(i != 0)],
            WHITE,
        );
        pane(m, pt(p + V(-4.5, x), 1.8), SOUTH, 1.5, 1.3);
    }
    let start = m.0.len();
    m.bx(pt(p, 3.25), [9.9, 0.16, 9.9], WHITE);
    shingled(m, p, 10.2, 10.2, 3.32, 1.7, 0x8c6a58);
    wolf::cutaway(m, start);
    m.bx(pt(p + V(0., 4.72), 2.85), [6.4, 0.72, 0.1], PINE);
    lettering(
        m,
        pt(p + V(0., 4.8), 2.85),
        EAST,
        "BATHHOUSE",
        0.068,
        0xffedc9,
    );
}
fn parked(m: &mut Mesh, p: V, n: usize) {
    let k = [0xb9c2c8, 0x23486c, 0x8e2320, 0x35564a, 0xd9d2c0, 0x6b3f5c][n % 6];
    let f = if p.0.abs() > 60. { SOUTH } else { V(0., -1.) };
    street::car(m, p, f, k, 0., false);
}
/// What waits along the quiet south end of the drive.
fn yard(m: &mut Mesh, p: V, n: usize) {
    match n {
        0 => {
            // A cottonwood that came down in the last storm.
            for i in 0..14 {
                let v = |i: i32, z: f32| {
                    let v = V(0.92, 0.).rot(i as f32 * TAU / 14.);
                    pt(p + V(v.0, z), (0.85 + v.1).clamp(0., 1.7))
                };
                m.quad(
                    [v(i, -2.3), v(i + 1, -2.3), v(i + 1, 2.3), v(i, 2.3)],
                    0x67442e,
                    0.8 + 0.3 * hash(i),
                );
                m.tri(
                    pt(p + V(0., 2.3), 0.85),
                    v(i, 2.3),
                    v(i + 1, 2.3),
                    0xe4a566,
                    1.,
                );
            }
            for i in 0..12 {
                let q = p + V(hash(i) * 0.8 - 0.4, hash(i + 5) * 4. - 2.);
                m.bx(pt(q, 1.7), [0.35, 0.08, 0.3], 0x629740);
            }
        }
        1 => {
            // The mower that draws the stripes.
            m.bx(pt(p + V(0., 0.6), 0.9), [1.7, 0.8, 2.6], 0xc8372f);
            m.bx(pt(p + V(0., 1.4), 1.4), [1.5, 0.5, 1.], 0x20262c);
            m.bx(pt(p + V(0., -0.7), 1.2), [1.1, 0.9, 1.], 0x20262c);
            m.bx(pt(p + V(0., 0.), 1.62), [1.9, 0.14, 3.], 0xc8372f);
            m.bx(pt(p + V(0., -1.8), 0.4), [2., 0.5, 1.], 0x4a5a64);
            for x in [-0.85, 0.85] {
                for z in [-0.6, 1.5] {
                    m.bx(pt(p + V(x, z), 0.45), [0.32, 0.9, 0.9], 0x20262c);
                }
            }
        }
        _ => {
            boulder(m, p - V(0., 1.05), V(1., 1.2), 1.7, 0xb9a184);
            boulder(m, p + V(0., 1.1), V(1., 1.2), 1.7, 0xa8906c);
        }
    }
}
fn place(m: &mut Mesh, Cover(p, r, k): Cover) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let is = |a: f32, b: f32| (w - a).abs() < 0.02 && (d - b).abs() < 0.02;
    let west = p.0 < 0.;
    let n = (p.0.abs() * 1.7 + p.1.abs() + if west { 1. } else { 0. }) as usize;
    match k {
        22 if is(1.6, 5.) => steps(m, p, w, 1.2, d),
        23 if is(3.2, 2.) || is(2., 3.2) => {
            pedal_boat(m, p, w, d, [BLUE, RED, BLUE, 0x3d9455][n % 4]);
        }
        22 if is(4.4, 3.) || is(4.6, 2.2) => islet(m, p, r, 1.2),
        22 if is(2.4, 2.4) => elm(m, p),
        22 if is(4.4, 1.8) => drinks(m, p, w, d, if west { BLUE } else { 0x2f8a5a }),
        22 if is(2.2, 2.2) => grill(m, p),
        22 if is(1.6, 4.) => {
            // Stepping logs on end.
            m.bx(pt(p, 0.4), [w, 0.8, d], 0x67442e);
            for i in 0..8 {
                let q = p + V((i % 2) as f32 * 0.76 - 0.38, (i / 2) as f32 * 0.98 - 1.47);
                m.drum(q, 0., 1.2, 0.4, WOOD, 12);
                m.drum(q, 1.2, 0.01, 0.33, 0xe4a566, 12);
            }
        }
        22 if is(2., 2.) => {
            if west {
                // Rack of bowls.
                m.bx(pt(p, 0.5), [2., 1., 2.], WOOD);
                m.bx(pt(p, 1.03), [2.06, 0.1, 2.06], WHITE);
                for i in 0..16 {
                    let q = p + V((i % 4) as f32 * 0.45 - 0.67, (i / 4) as f32 * 0.45 - 0.67);
                    let k = [0x20262c, 0x7d1f22][(i / 4) % 2];
                    lathe(m, q, &[(0.1, 1.06), (0.17, 1.14), (0.07, 1.24)], k, 9);
                }
            } else {
                // Ball hopper.
                m.bx(pt(p, 0.55), [1.96, 1.1, 1.96], 0x4a5a64);
                for i in 0..6 {
                    let u = i as f32 * 0.36 - 0.9;
                    m.bx(pt(p + V(u, 1.), 0.6), [0.05, 1.15, 0.05], STEEL);
                    m.bx(pt(p + V(-1., u), 0.6), [0.05, 1.15, 0.05], STEEL);
                }
                for i in 0..36 {
                    let q = p + V((i % 6) as f32 * 0.31 - 0.78, (i / 6) as f32 * 0.31 - 0.78);
                    m.drum(q, 1.08, 0.1 + 0.06 * hash(i), 0.14, 0xd6e84a, 6);
                }
            }
        }
        22 => {
            let garden = west && p.0 < -15. && p.1 > 27.;
            if garden {
                hedge(m, p, w, 1.2, d);
            } else if !west && p.1 > 27. {
                benched(m, p, w, d);
            } else if n % 2 == 0 && p.0 != 0. {
                trough(m, p, w, d);
            } else {
                stones(m, p, w, 1.2, d);
            }
            // Low boards say where you are.
            let name = match (p.0 as i32, p.1 as i32) {
                (0, 28) => "THE BIG FIELD",
                (-25, 41) => "MT VERNON GARDEN",
                (-22, 28) => "FLOWER GARDEN",
                _ => return,
            };
            let o = pt(p + V(0., d / 2. + 0.1), 0.66);
            m.bx(o, [5.7, 0.84, 0.12], 0x1b2226);
            lettering(m, plus(o, [0., 0., 0.08]), EAST, name, 0.056, 0xfff6e0);
        }
        23 if is(5., 2.) || is(5., 1.8) => canoes(m, p, w, d),
        23 if is(4.6, 2.) => cart(m, p, w, d, west),
        23 if is(6., 2.2) => {
            if p.0 < -10. {
                terrace(m, p, w, d);
            } else {
                bleachers(m, p, w, d);
            }
        }
        23 if is(3., 3.) => boulder(m, p, r, 1.7, if west { 0xc98a62 } else { 0xa8906c }),
        23 if p.0.abs() < 50. => cart(m, p, w, d, west),
        23 if west || p.1 < 0. => parked(m, p, ((p.1 + 60.) / 9.) as usize + 3 * usize::from(west)),
        23 => yard(m, p, (p.1 / 9.) as usize % 3),
        24 if is(2.2, 5.) => steps(m, p, w, 2.4, d),
        24 if is(4., 2.4) => {
            // Playhouse: a shop in the west, a train in the east.
            let k = if west { 0x7a4aa0 } else { 0x2f8a5a };
            m.bx(pt(p, 1.1), [w, 2.2, d], k);
            m.bx(pt(p, 2.3), [w + 0.1, 0.2, d + 0.1], 0xf08a3c);
            for x in [-1.2, 0., 1.2] {
                m.bx(pt(p + V(x, d / 2.), 1.4), [0.8, 0.8, 0.1], WHITE);
                m.bx(
                    pt(p + V(x, d / 2. + 0.03), 1.4),
                    [0.62, 0.62, 0.1],
                    0x20262c,
                );
                m.bx(
                    pt(p + V(x, d / 2.), 0.4),
                    [0.7, 0.5, 0.12],
                    PETALS[(x + 2.) as usize],
                );
            }
            m.bx(pt(p + V(-w / 2., 0.), 1.2), [0.1, 1.3, 1.1], WHITE);
        }
        24 if is(7., 5.) => garage(m, p, w, d, n),
        24 if is(7., 3.5) => {
            if west {
                garage(m, p, w, d, n);
            } else {
                link(m, p, w, d);
            }
        }
        24 if west => hedge(m, p, w, 2.4, d),
        24 => screen_wall(m, p, w, d),
        25 if is(8., 6.) => play_castle(m, p),
        25 if is(4.2, 3.4) => hut(m, p, w, d, west),
        25 if is(4., 3.) => shelter(m, p, w, d),
        25 if is(4., 4.) => booth(m, p, west),
        26 if west => home(m, p, n),
        26 if p.1 < 0. => hall(m, p, ((p.1 + 42.) / 12.) as usize),
        26 if p.1 < 20. => cottage(m, p),
        26 => bathhouse(m, p),
        27 => {
            // Boathouse piers rise past the open floor to the cornice.
            m.bx(pt(p, 1.75), [w, 2.96, d], WHITE);
            m.bx(pt(p, 0.42), [w + 0.1, 0.3, d + 0.1], SHADE);
            let start = m.0.len();
            m.bx(pt(p, 4.6), [w - 0.06, 2.8, d - 0.06], WHITE);
            m.bx(pt(p, 5.84), [w + 0.14, 0.3, d + 0.14], WHITE);
            m.rigid(pt(p, 5.5), |m| {
                m.bx(pt(p + V(0., d / 2.), 5.5), [0.24, 0.24, 0.06], 0xd8a04a);
            });
            wolf::cutaway(m, start);
        }
        _ => {}
    }
}
/// Tennis windscreen: green mesh on galvanized posts.
fn screen_wall(m: &mut Mesh, p: V, w: f32, d: f32) {
    let long = w > d;
    let (l, t) = (w.max(d), w.min(d));
    let f = if long { EAST } else { SOUTH };
    let r = V(-f.1, f.0);
    m.oriented(pt(p, 0.2), [l, 0.4, t], 0xb7a68c, f);
    m.oriented(pt(p, 1.3), [l - 0.1, 2., t * 0.7], 0x24543f, f);
    m.oriented(pt(p, 2.34), [l, 0.12, t], STEEL, f);
    let n = (l / 2.) as i32;
    for i in 0..=n {
        let q = p + f * ((i as f32 / n as f32 - 0.5) * (l - 0.2));
        for s in [-1., 1.] {
            m.oriented(pt(q + r * (s * t * 0.42), 1.2), [0.12, 2.4, 0.12], STEEL, f);
        }
    }
    for s in [-1., 1.] {
        m.oriented(
            pt(p + r * (s * t * 0.36), 1.75),
            [l - 0.3, 0.09, 0.04],
            WHITE,
            f,
        );
    }
}
/// One flight up to the boathouse floor. Treads face away from the house.
fn steps(m: &mut Mesh, p: V, w: f32, h: f32, d: f32) {
    let s = p.0.signum();
    m.bx(pt(p, h / 2. - 0.05), [w, h - 0.1, d], WHITE);
    m.bx(pt(p, h - 0.06), [w + 0.04, 0.12, d + 0.04], SHADE);
    for i in 1..4 {
        let y = h * i as f32 / 4.;
        m.bx(
            pt(p + V(s * w / 2., 0.), y),
            [0.12, 0.07, d - 0.8],
            0xb7a68c,
        );
    }
    for e in [-1., 1.] {
        m.bx(
            pt(p + V(0., e * (d / 2. - 0.16)), h + 0.03),
            [w, 0.12, 0.32],
            WHITE,
        );
        let q = p + V(s * (w / 2. - 0.3), e * (d / 2. - 0.3));
        m.rigid(pt(q, h), |m| {
            m.drum(q, h, 0.34, 0.24, 0xb5573a, 9);
            m.drum(q, h + 0.34, 0.2, 0.3, LEAF, 7);
            m.drum(q, h + 0.5, 0.12, 0.2, 0xe8486a, 7);
        });
    }
}

fn people(m: &mut Mesh) {
    // Bowls, boats and nets have theirs. These watch, stretch and stroll.
    for (i, &(x, z, a)) in [
        (-33.4, -20.6, 1.),
        (19.4, -18.8, 2.),
        (-9.8, -30.4, 0.5),
        (4., -27., 4.),
        (-48.4, 6., 0.),
        (41.6, 14.2, 3.),
        (-28., 27.4, 0.),
        (-43.7, 34.9, 2.4),
        (54.6, -33.2, 1.4),
        (-54.6, 21., 1.6),
        (30.4, -24., 0.2),
        (-22.6, 3.4, 0.),
        (22.2, 2.2, 3.),
        (-5.8, 22.4, 1.2),
    ]
    .iter()
    .enumerate()
    {
        person(m, V(x, z), a, i, 0.);
    }
    // Two slacklines between posts on the east and west banks.
    for (i, &(x, z)) in [(-39., -5.), (35.4, 2.6), (49., -13.)].iter().enumerate() {
        let (a, b) = (V(x - 3.4, z), V(x + 3.4, z));
        m.rigid(pt(V(x, z), 0.), |m| {
            for q in [a, b] {
                m.drum(q, 0., 1.5, 0.13, 0x603e26, 8);
                m.drum(q, 0.7, 0.2, 0.17, RED, 8);
            }
            rod(m, pt(a, 0.8), pt(V(x, z), 0.62), 0.05, 0xf08a3c);
            rod(m, pt(V(x, z), 0.62), pt(b, 0.8), 0.05, 0xf08a3c);
            figure(m, pt(V(x, z), 0.64), EAST, SHIRTS[i], false);
        });
    }
    for (x, z) in [
        (-20.4, -12.4),
        (28.6, -12.8),
        (-36.6, 16.4),
        (13., 22.2),
        (-52.6, 9.6),
        (50., 19.6),
    ] {
        let q = V(x, z);
        m.rigid(pt(q, 0.), |m| dog(m, q, x));
        person(m, q + V(1.3, 0.5), PI, x.abs() as usize, 0.);
    }
}
fn props(m: &mut Mesh, layout: &[Cover]) {
    let clear = |q: V, gap: f32| free(layout, q, gap) && !in_lake(q, 1.2);
    for (i, &(x, z)) in [
        (-30., -13.4),
        (-40.4, 14.4),
        (33., -5.6),
        (41., -8.),
        (30.6, 15.),
        (-9.8, 43.),
        (12., 40.6),
        (-50.4, -14.6),
        (49., 9.),
        (31., 43.6),
        (-6.4, 42.6),
        (50.6, 42.),
        (-49.6, -24.),
    ]
    .iter()
    .enumerate()
    {
        let q = V(x, z);
        if !clear(q, 1.) {
            continue;
        }
        let k = [RED, BLUE, 0x2f8a5a, 0x7a4aa0][i % 4];
        blanket(m, q, 0.4 + i as f32, k, WHITE);
        m.rigid(pt(q, 0.), |m| {
            m.bx(pt(q + V(0.5, 0.4), 0.19), [0.55, 0.3, 0.36], WOOD);
            m.drum(q + V(-0.4, 0.1), 0.05, 0.03, 0.2, WHITE, 10);
            m.drum(q + V(0.1, -0.4), 0.05, 0.3, 0.05, 0x2f6b45, 6);
        });
        if i % 3 == 0 {
            m.rigid(pt(q, 0.), |m| {
                figure(
                    m,
                    pt(q + V(-0.7, -0.2), 0.05),
                    SOUTH,
                    SHIRTS[(i + 2) % 6],
                    true,
                )
            });
        }
    }
    // Bikes dropped or racked wherever something is going on.
    for (i, &(x, z)) in [
        (17.8, -27.),
        (18.2, -26.6),
        (-17.8, -27.),
        (44.6, -26.8),
        (45.2, -26.8),
        (-44.8, -26.6),
        (64.8, -29.),
        (64.8, -30.2),
        (64.8, -28.),
        (-14.6, 27.8),
        (-15.4, 27.8),
        (30., 27.6),
        (18.4, -5.),
        (19., -5.2),
        (-19., -5.),
        (47.8, 20.4),
    ]
    .iter()
    .enumerate()
    {
        let q = V(x, z);
        if clear(q, 0.5) {
            m.rigid(pt(q, 0.), |m| {
                bicycle(m, q, [RED, BLUE, 0x2f8a5a, 0xe8742c][i % 4])
            });
        }
    }
    // Garden borders, long grass and fallen leaves.
    for i in 0..420 {
        let q = V(hash(i) * 146. - 73., hash(i + 700) * 98. - 49.);
        let on_loop = (0..64).any(|j| (lap(j as f32 / 64.) - q).len() < 5.);
        let paved = (q.0.abs() > 55. && q.0.abs() < 66.5 && (q.0 < 0. || q.1 < 0.))
            || (q.0.abs() < 45. && q.1 < -24.)
            || (q.0 < -16. && q.1 > 27.)
            || q.0.abs() < 2.5
            || (q.0.abs() > 56. && (q.1 + 5.6).abs() < 5.);
        if on_loop || paved || !clear(q, 0.8) || q.1 > 42. && q.0.abs() < 24. {
            continue;
        }
        if i % 3 == 0 {
            patch(m, q, V(1., 0.7), 10);
        } else {
            m.rigid(pt(q, 0.), |m| tuft(m, q, 0.45));
        }
    }
    for (x, z) in [
        (2.2, -13.6),
        (-2.2, -13.6),
        (6.6, -13.6),
        (-6.6, -13.6),
        (10.4, -13.4),
        (-10.4, -13.4),
    ] {
        rose(m, V(x, z), 0., 0.8, 0xe8486a);
    }
    // Lamps and trail signs, thin enough to pass.
    for i in 0..18 {
        let (q, _) = lane((i as f32 + 0.5) / 18., 3.7);
        if free(layout, q, 0.4) {
            m.rigid(pt(q, 0.), |m| {
                m.drum(q, 0., 0.3, 0.16, 0x243239, 8);
                m.drum(q, 0.3, 3., 0.06, 0x243239, 7);
                m.drum(q, 3.3, 0.36, 0.2, WHITE, 8);
                lathe(m, q, &[(0.36, 3.66), (0.08, 3.86)], PINE, 10);
            });
        }
    }
    for (x, z) in [
        (-42.4, 4.2),
        (42.2, -6.),
        (-12.4, 26.),
        (10., -22.8),
        (54.8, -11.2),
    ] {
        let q = V(x, z);
        m.rigid(pt(q, 0.), |m| {
            m.bx(pt(q, 1.), [0.12, 2., 0.12], 0x603e26);
            for (i, y) in [1.75, 1.45].into_iter().enumerate() {
                let f = EAST.rot(0.5 + i as f32 * 2.);
                m.oriented(pt(q + f * 0.45, y), [0.95, 0.22, 0.06], PINE, f);
            }
        });
    }
    // Wynken, Blynken and Nod in their marble shoe, by the poet's cottage.
    let q = V(64.6, 17.6);
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., 0.5, 0.95, 0xb7a68c, 20);
        hull(m, pt(q, 0.85), EAST, (1.8, 0.8, 0.6), 0.8, 0xefe8d8);
        for s in [-0.45, 0., 0.45] {
            m.drum(q + V(s, 0.), 1., 0.4, 0.14, 0xefe8d8, 8);
            m.drum(q + V(s, 0.), 1.4, 0.22, 0.12, 0xefe8d8, 8);
        }
    });
}

fn beyond(m: &mut Mesh) {
    // Big old trees all around, thickest to the north.
    for i in 0..34 {
        let x = i as f32 * 5. - 82. + 2. * hash(i);
        if (x.abs() - 60.).abs() > 5. {
            models::tree(m, V(x, -54.6 - 2. * hash(i + 9)), 1.7 + 0.5 * hash(i + 3));
        }
    }
    for i in 0..26 {
        let x = i as f32 * 6.6 - 82.;
        if x.abs() > 44. && (x.abs() - 60.).abs() > 5. {
            models::tree(m, V(x, 56. + 3. * hash(i)), 1.5 + 0.4 * hash(i + 8));
        }
    }
    for i in 0..12 {
        let z = i as f32 * 8.8 - 48.;
        if (z + 5.6).abs() > 5. {
            models::tree(m, V(79., z), 1.6 + 0.4 * hash(i));
            models::tree(m, V(-79., z + 2.), 1.6 + 0.4 * hash(i + 4));
        }
    }
    for (x, z, h) in [
        (75., 18.2, 6.),
        (75., 4.6, 6.4),
        (66., 3.6, 4.6),
        (74.6, 34.4, 6.),
    ] {
        if h > 0. {
            spruce(m, V(x, z), h * 0.7);
        }
    }
    // Virginia Avenue and its bungalows.
    slab(m, V(-110., -65.), V(110., -59.), 0.0345, 0x494f54);
    for z in [-65., -59.] {
        m.line(V(-110., z), V(110., z), 0.0415, 0.3, 0xd8cdb8);
    }
    for i in -8..=8 {
        let x = i as f32 * 11.;
        m.line(V(x, -62.), V(x + 2., -62.), 0.0418, 0.12, 0xe9b949);
        bungalow(m, x, -71.6, (i + 8) as usize);
        if i % 3 == 0 {
            street::car(
                m,
                V(x + 4., -60.4),
                EAST,
                [0x23486c, 0xd9d2c0][(i & 1) as usize],
                0.,
                false,
            );
        }
    }
    // Franklin Street east, more of Downing's houses west.
    slab(m, V(82., -80.), V(88., 80.), 0.0352, 0x494f54);
    for i in -14..=14 {
        let z = i as f32 * 4.;
        m.line(V(85., z), V(85., z + 1.8), 0.0415, 0.12, 0xe9b949);
    }
    for (i, z) in [-46., -34., -20., 9., 45.].into_iter().enumerate() {
        moved(m, V(94., z), false, |m| bungalow(m, 0., 0., i + 1));
        street::car(
            m,
            V(86.8, z + 4.),
            SOUTH,
            [0x35564a, 0x8e2320, 0xb9c2c8][i % 3],
            0.,
            false,
        );
    }
    for (i, z) in [-44., -31., -18., 10., 24., 38.].into_iter().enumerate() {
        moved(m, V(-88., z), false, |m| bungalow(m, 0., 0., i + 3));
        m.bx([-83., 0.5, z], [0.12, 1., 9.], WHITE);
    }
    school(m, V(97., 27.));
}
/// South High School keeps an eye on the park from the south-east.
fn school(m: &mut Mesh, q: V) {
    m.bx(pt(q, 3.4), [12., 6.8, 20.], 0xbda384);
    for y in [0.4, 3.5, 6.7] {
        m.bx(pt(q, y), [12.3, 0.3, 20.3], 0xe7d7bb);
    }
    hipped(m, q, 12.8, 20.8, 6.9, 1.8, 0xa8553a);
    for i in -4..=4 {
        for y in [2., 5.] {
            pane(m, pt(q + V(-6., i as f32 * 2.1), y), SOUTH, 1.2, 1.6);
        }
    }
    let t = q + V(-4., 0.);
    m.bx(pt(t, 7.5), [5., 15., 5.], 0xbda384);
    for y in [9., 13., 15.] {
        m.bx(pt(t, y), [5.3, 0.35, 5.3], 0xe7d7bb);
    }
    for (o, d) in [(V(-2.5, 0.), SOUTH), (V(0., 2.5), EAST)] {
        for e in [-1.2, 1.2] {
            arch(
                m,
                on(pt(t + o, 9.6), d, e, 0., 0.),
                d,
                1.2,
                1.8,
                GLASS,
                0xe7d7bb,
            );
        }
    }
    hipped(m, t, 5.8, 5.8, 15.2, 2.4, 0xa8553a);
}

fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    // Weekend traffic on the loop: wheels on the inside lane, feet outside.
    for i in 0..5 {
        let u = t * 0.02 + i as f32 / 5. + 0.03 * (i as f32 * 2.3).sin();
        let (q, d) = lane(u, 1.6);
        m.rigid(pt(q, 0.), |m| cyclist(m, q, d, SHIRTS[(i * 2 + 1) % 6]));
    }
    for i in 0..5 {
        let u = -t * 0.009 + i as f32 / 5. + 0.09;
        let (q, d) = lane(u, -1.4);
        let hop = 0.09 * (t * 9. + i as f32).sin().abs();
        m.rigid(pt(q, hop), |m| {
            figure(m, pt(q, hop), d * -1., SHIRTS[i % 6], false)
        });
    }
    // A rally on the middle court and on two others.
    for (i, c) in [V(0., 34.6), V(24., 34.8), V(45.6, 34.6)]
        .into_iter()
        .enumerate()
    {
        let u = t * 0.55 + i as f32 * 0.37;
        let (f, side) = (u.fract(), if u as i32 % 2 == 0 { 1. } else { -1. });
        let q = c + V(1.4 * (u.floor() * 2.1).sin(), side * (2.4 - 4.8 * f));
        let y = 1.7 + 9. * f * (1. - f);
        m.rigid(pt(q, y), |m| {
            m.bx(pt(q, y), [0.3, 0.3, 0.3], WHITE);
            m.oriented(pt(q, y), [0.34, 0.2, 0.34], WHITE, EAST.rot(0.8));
        });
    }
    // Sun on the ripples.
    for i in 0..60 {
        let p = V(hash(i) * 56. - 28., hash(i + 50) * 24. - 4.);
        let a = (t * 1.4 + hash(i + 7) * TAU).sin();
        if a > 0.3 && in_lake(p, -2.) {
            fleck(m, p, V(0.55 * a, 0.03), 0.04 * a, 0.0515, 0xeafcff);
        }
    }
    // The Colorado flag over the boathouse.
    let wave = |x: f32| 0.16 * (x * 3. - t * 5.).sin() * x;
    for i in 0..6 {
        let (a, b) = (i as f32 * 0.32, (i + 1) as f32 * 0.32);
        for (y, k) in [(13.1, BLUE), (12.75, WHITE), (12.4, BLUE)] {
            let c = |x: f32, y: f32| pt(HOUSE + V(x, wave(x)), y);
            m.quad([c(a, y - 0.35), c(b, y - 0.35), c(b, y), c(a, y)], k, 1.);
        }
    }
    let c = HOUSE + V(0.75, 0.1);
    m.rigid(pt(c, 12.6), |m| {
        for (r, z, k) in [(0.36, 0.16, RED), (0.2, 0.19, 0xf5c03c)] {
            for i in 0..12 {
                let v = |i: i32| {
                    let v = V(r, 0.).rot(i as f32 * TAU / 12.);
                    [c.0 + v.0, 12.6 + v.1, c.1 + z]
                };
                m.tri([c.0, 12.6, c.1 + z], v(i), v(i + 1), k, 1.);
            }
        }
    });
    // Kites lean on the wind above the Big Field.
    for (i, (x, z)) in [(-8., 44.), (32., 42.)].into_iter().enumerate() {
        let s = i as f32 * 2.;
        let q = V(x + 1.6 * (t * 0.5 + s).sin(), z - 3. + (t * 0.8 + s).cos());
        let y = 8. + 0.8 * (t * 0.7 + s).sin();
        m.rigid(pt(q, y), |m| {
            let p = |dx: f32, dy: f32| [q.0 + dx, y + dy, q.1 + 0.3 * dy];
            let k = [0x7a4aa0, 0xf08a3c][i];
            m.tri(p(0., 1.1), p(-0.8, 0.2), p(0., 0.2), k, 1.);
            m.tri(p(0., 1.1), p(0.8, 0.2), p(0., 0.2), RED, 1.);
            m.tri(p(0., -1.3), p(-0.8, 0.2), p(0., 0.2), RED, 1.);
            m.tri(p(0., -1.3), p(0.8, 0.2), p(0., 0.2), k, 1.);
            for j in 0..5 {
                let e = j as f32 * 0.4;
                m.bx(
                    p(0.2 * (t * 4. - e * 2.).sin(), -1.5 - e),
                    [0.22, 0.12, 0.05],
                    WHITE,
                );
            }
        });
    }
}
#[test]
fn wash_park_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 1.);
    let moving = m.0.len() / 18;
    m.clear();
    let state = State {
        level: Level::WashPark,
        hill: true,
        ..Default::default()
    };
    m.2 = Finish::Scenery;
    build(&mut m, &state.plan().0);
    let models = m.1.iter().filter(|i| i.model != Model::SHRUB).count();
    println!(
        "{} static, {moving} moving, {models} models",
        m.0.len() / 18
    );
    assert!(moving <= 2000, "{moving} moving triangles");
    assert!(m.0.len() / 18 < 300_000, "{} triangles", m.0.len() / 18);
    assert!(models <= 150, "{models} trees and cars");
}
