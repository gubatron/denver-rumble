use super::confluence::*;
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
/// The park and the streets around it. The powerhouse and the point stand in
/// the middle, with a different neighborhood in each corner.
pub(super) const SCENE: Scene = Scene {
    focus: V(-10.5, -21.5),
    reach: 36.,
    signs: &[],
    build,
    live,
};
/// The Platte comes from the east, wide and rocky. Cherry Creek is narrower.
const PLATTE: &Course = &[
    (104., -76., 10.),
    (82., -50., 9.6),
    (63., -32., 9.2),
    (46., -20.5, 8.8),
    (31.5, -10.1, 8.4),
    (20.5, -4.2, 7.4),
    (11., 0., 7.),
    (4.4, 5., 7.2),
    (0., 12.4, 7.6),
];
const CREEK: &Course = &[
    (104., -76., 7.),
    (82., -50., 7.),
    (63., -32., 7.),
    (46., -20.5, 6.8),
    (31.5, -10.1, 6.8),
    (20.5, -4.2, 6.8),
    (11., 0., 6.8),
    (4.4, 5., 7.2),
    (0., 12.4, 7.6),
];
const STEM: &Course = &[
    (0., 5.8, 4.),
    (0., 11.9, 8.6),
    (0., 21.4, 9.2),
    (0.4, 33., 9.8),
    (0., 46., 11.),
    (1., 60., 12.),
    (-2., 96., 13.),
];
const TRAIL: &Course = &[
    (112., -44., 2.6),
    (78., -32.4, 2.6),
    (62., -21., 2.6),
    (50., -12.4, 2.6),
    (38., -5.4, 2.6),
    (27., 5.2, 2.6),
    (19., 8.2, 2.6),
    (14., 14.8, 2.6),
    (12.2, 22.4, 2.6),
    (11.4, 33., 2.6),
    (11.2, 45., 2.6),
    (12., 60., 2.6),
    (15., 96., 2.6),
];
const PAVED: u32 = 0xc9bba4;
const ROAD: u32 = 0x454853;
const WHITE: u32 = 0xf4f4f0;
/// Where the avenue and the boulevards run.
const AVENUE: f32 = 33.;
const BOULEVARD: f32 = 44.;
const RIDE: V = V(58., 16.);

/// Fade whatever `keep` leaves out when it covers the player.
fn fade(m: &mut Mesh, start: usize, hides: impl Fn(Pt) -> bool) {
    for t in m.0[start..].chunks_exact_mut(18) {
        let mid = |i: usize| (t[i] + t[i + 6] + t[i + 12]) / 3.;
        if hides([mid(0), mid(1), mid(2)]) {
            for v in t.chunks_exact_mut(6) {
                v[4] += 4.;
            }
        }
    }
}
/// The two walls the camera sees.
fn walls(p: V, r: V) -> [(Face, f32); 2] {
    [(south(p.0, p.1 + r.1), r.0), (west(p.0 - r.0, p.1), r.1)]
}
/// A flat-topped town building with shops below and windows above.
fn block(m: &mut Mesh, p: V, r: V, h: f32, wall: u32, awning: u32, low: bool) {
    let start = m.0.len();
    let split = 2.6;
    m.bx(
        pt(p, split / 2.),
        [r.0 * 2. - 0.2, split, r.1 * 2. - 0.2],
        wall,
    );
    m.bx(pt(p, 0.22), [r.0 * 2., 0.44, r.1 * 2.], CONCRETE);
    m.bx(
        pt(p, (split + h) / 2.),
        [r.0 * 2. - 0.2, h - split, r.1 * 2. - 0.2],
        wall,
    );
    m.bx(pt(p, split + 0.1), [r.0 * 2., 0.2, r.1 * 2.], PALE);
    m.bx(pt(p, h - 0.14), [r.0 * 2., 0.28, r.1 * 2.], PALE);
    m.bx(
        pt(p, split - 0.02),
        [r.0 * 2. - 0.4, 0.3, r.1 * 2. - 0.4],
        TIMBER,
    );
    m.bx(
        pt(p, h - 0.5),
        [r.0 * 2. - 0.08, 0.18, r.1 * 2. - 0.08],
        DARK_RED,
    );
    m.bx(
        pt(p, h + 0.01),
        [r.0 * 2. - 0.8, 0.04, r.1 * 2. - 0.8],
        0x6f7779,
    );
    for (f, w) in walls(p, r) {
        let n = (w * 2. / 2.2) as i32;
        for i in 0..n {
            let u = (i as f32 - (n - 1) as f32 / 2.) * 2.1;
            f.panel(m, (u, 1.25), (1.6, 1.7), -0.06, GLASS);
            f.panel(m, (u, 1.25), (0.07, 1.7), -0.03, CREAM);
            f.panel(m, (u, 0.5), (1.7, 0.3), -0.02, FRAME);
            let mut y = split + 0.7;
            while y + 1.5 < h - 0.5 {
                f.arched(m, u, y, 0.95, 1., CONCRETE);
                y += 2.4;
            }
        }
        if awning != 0 {
            for i in 0..n * 3 {
                let u = (i as f32 - (n * 3 - 1) as f32 / 2.) * 0.7;
                let k = if i % 2 == 0 { awning } else { CREAM };
                let (a, b) = (u - 0.35, u + 0.35);
                m.quad(
                    [
                        f.at(a, 2.5, -0.05),
                        f.at(b, 2.5, -0.05),
                        f.at(b, 2.1, 0.7),
                        f.at(a, 2.1, 0.7),
                    ],
                    k,
                    1.,
                );
            }
        }
    }
    for i in 0..3 {
        let v = V(
            r.0 * (0.56 * i as f32 - 0.6),
            r.1 * (hash(i, p.0.abs() as usize) - 0.5),
        );
        m.bx(pt(p + v, h + 0.35), [1.2, 0.7, 1.], 0x92a1a6);
    }
    if !low {
        fade(m, start, |q| q[1] > split);
    }
}
/// Narrow Highland houses with gables, porches and bay windows.
fn row_house(m: &mut Mesh, p: V, r: V, seed: usize) {
    let wall = [0x9fb8a8, 0xd9b36b, 0x8fa9c2, 0xc98a7a][seed % 4];
    let trim = [0xf4efe2, 0x5c3a2e, 0xf4efe2, 0x4b2f3a][seed % 4];
    let start = m.0.len();
    let body = V(p.0, p.1 - 0.5);
    let (w, d) = (r.0 * 2. - 0.3, r.1 * 2. - 1.);
    m.bx(pt(body, 0.3), [w + 0.2, 0.6, d], 0xa89d90);
    m.bx(pt(body, 1.5), [w, 2.4, d], wall);
    m.bx(pt(body, 3.9), [w, 2.4, d], wall);
    m.bx(pt(body, 2.72), [w + 0.1, 0.16, d + 0.1], trim);
    m.bx(pt(body, 2.68), [w - 0.1, 0.23, d - 0.1], TIMBER);
    let f = south(body.0, body.1 + d / 2.);
    let g = west(body.0 - w / 2., body.1);
    // Clapboards.
    for i in 0..16 {
        let y = 0.8 + i as f32 * 0.27;
        g.panel(m, (0., y), (d, 0.03), 0.012, trim);
        f.panel(m, (0., y), (w, 0.03), 0.012, trim);
    }
    let gable =
        |x: f32, y: f32, z: f32| [body.0 + x * (w / 2. + 0.25), y, body.1 + z * (d / 2. + 0.3)];
    m.tri(
        f.at(-w / 2., 5.1, 0.),
        f.at(w / 2., 5.1, 0.),
        f.at(0., 7.3, 0.),
        wall,
        0.95,
    );
    for s in [-1., 1.] {
        let k = [0x5a5550, 0x6b4a42][seed % 2];
        m.quad(
            [
                gable(s, 4.95, 1.),
                gable(s, 4.95, -1.),
                gable(0., 7.45, -1.),
                gable(0., 7.45, 1.),
            ],
            k,
            1.,
        );
        m.quad(
            [
                gable(s, 4.8, 1.),
                gable(s, 5.05, 1.),
                gable(0., 7.55, 1.),
                gable(0., 7.2, 1.),
            ],
            trim,
            1.,
        );
    }
    f.round(m, (0., 5.9), 0.34);
    for u in [-w * 0.25, w * 0.25] {
        f.block(m, (u, 3.9), (1., 1.6), 0.08, trim);
        f.panel(m, (u, 3.9), (0.76, 1.36), 0.1, GLASS);
    }
    f.block(
        m,
        (w * 0.25, 1.65),
        (0.9, 1.9),
        0.08,
        [0x8e2320, 0x24405c][seed / 2 % 2],
    );
    f.block(m, (-w * 0.22, 1.7), (1.5, 1.5), 0.3, trim);
    f.panel(m, (-w * 0.22, 1.7), (1.2, 1.2), 0.32, GLASS);
    for i in 0..3 {
        let u = (i as f32 - 1.) * 2.;
        for y in [1.7, 3.9] {
            g.block(m, (u, y), (0.95, 1.5), 0.08, trim);
            g.panel(m, (u, y), (0.7, 1.25), 0.1, GLASS);
        }
    }
    // Porch.
    m.bx([p.0, 0.3, p.1 + r.1 - 0.5], [w, 0.6, 1.], 0xa89d90);
    m.bx([p.0, 2.6, p.1 + r.1 - 0.5], [w + 0.1, 0.16, 1.1], trim);
    for u in [-0.46, 0., 0.46] {
        m.bx([p.0 + u * w, 1.6, p.1 + r.1 - 0.1], [0.12, 2., 0.12], trim);
    }
    m.bx(pt(body + V(w * 0.3, -1.6), 6.7), [0.6, 1.8, 0.6], DARK_RED);
    fade(m, start, |q| q[1] > 2.8);
}
/// The all-concrete battery house of 1924.
fn battery_house(m: &mut Mesh, p: V, r: V) {
    let start = m.0.len();
    m.bx(pt(p, 1.3), [r.0 * 2. - 0.2, 2.6, r.1 * 2. - 0.2], 0xbfb8aa);
    m.bx(pt(p, 5.1), [r.0 * 2. - 0.2, 5., r.1 * 2. - 0.2], 0xbfb8aa);
    m.bx(pt(p, 7.7), [r.0 * 2., 0.6, r.1 * 2.], PALE);
    for (f, w) in walls(p, r) {
        for i in 0..4 {
            let u = (i as f32 / 3. * 2. - 1.) * (w - 0.35);
            f.block(m, (u, 3.8), (0.6, 7.6), 0.05, CONCRETE);
        }
        for i in -1..=1 {
            let u = i as f32 * w * 0.62;
            f.arched(m, u, 4.6, 1.3, 1.5, PALE);
            if i == 0 {
                f.arched(m, u, 1., 1.3, 1.5, PALE);
            } else {
                f.block(m, (u, 1.4), (1.7, 2.6), 0.04, 0x92a1a6);
                for j in 0..7 {
                    f.panel(m, (u, 0.3 + j as f32 * 0.36), (1.7, 0.05), 0.07, SHADE);
                }
            }
        }
        f.panel(m, (0., 3.85), (w * 1.8, 0.4), 0.08, 0x5c5a52);
        f.sign(m, (0., 3.85), 0.1, "WAREHOUSE NO. 2", 0.04, CREAM);
    }
    for i in 0..4 {
        let q = p + V(0., i as f32 * 2.1 - 3.15);
        m.bx(pt(q, 8.3), [3., 0.7, 1.5], 0x5f6f6c);
        let c = |x: f32, z: f32| pt(q + V(x * 1.6, z * 0.85), 8.65);
        let (a, b) = (pt(q + V(-0.8, 0.), 9.2), pt(q + V(0.8, 0.), 9.2));
        m.quad([c(-1., 1.), c(1., 1.), b, a], 0x273846, 1.);
        m.quad([c(-1., -1.), c(1., -1.), b, a], 0x273846, 1.);
        m.tri(c(-1., -1.), c(-1., 1.), a, 0x273846, 1.);
        m.tri(c(1., -1.), c(1., 1.), b, 0x273846, 1.);
    }
    fade(m, start, |q| q[1] > 2.6);
}
/// Shed at the back of the lot: the bike shop, or the trolley barn.
fn shed(m: &mut Mesh, p: V, r: V, barn: bool) {
    let wall = if barn { RED } else { 0x3f5b4c };
    m.bx(pt(p, 2.15), [r.0 * 2. - 0.2, 4.3, r.1 * 2. - 0.2], wall);
    m.bx(pt(p, 0.25), [r.0 * 2., 0.5, r.1 * 2.], CONCRETE);
    m.bx(pt(p, 4.45), [r.0 * 2., 0.3, r.1 * 2.], PALE);
    m.bx(
        pt(p, 4.58),
        [r.0 * 2. - 0.6, 0.05, r.1 * 2. - 0.6],
        0x8c9692,
    );
    let [(f, w), (g, d)] = walls(p, r);
    for u in [-w * 0.48, w * 0.48] {
        if barn {
            f.panel(m, (u, 1.5), (2.6, 3.), -0.05, 0x1d2226);
            f.band(m, (u, 2.1), (1.4, 0.24), (0., PI), 0.1, PALE);
            // Car fronts wait behind the doors.
            f.block(m, (u, 1.1), (1.9, 1.2), 0.04, 0x8e2320);
            f.block(m, (u, 1.76), (2., 0.14), 0.06, 0xe8b84a);
            f.panel(m, (u, 2.2), (1.7, 0.7), 0.04, GLASS);
        } else {
            f.block(m, (u, 1.6), (2.7, 2.6), 0.04, 0x92a1a6);
            for j in 0..6 {
                f.panel(m, (u, 0.6 + j as f32 * 0.4), (2.7, 0.05), 0.07, SHADE);
            }
        }
    }
    for i in 0..3 {
        let u = (i as f32 - 1.) * d * 0.6;
        if barn {
            g.arched(m, u, 1., 1.3, 1.5, DARK_RED);
        } else {
            g.block(m, (u, 2.), (1.7, 1.7), 0.04, CREAM);
            g.panel(m, (u, 2.), (1.4, 1.4), 0.07, GLASS);
        }
    }
    f.block(
        m,
        (0., 3.7),
        (w * 1.5, 0.9),
        0.08,
        if barn { 0x7a2440 } else { 0x17302a },
    );
    f.sign(
        m,
        (0., 3.7),
        0.1,
        if barn { "TROLLEY" } else { "BIKE SHOP" },
        0.074,
        CREAM,
    );
    for i in 0..3 {
        m.bx(
            pt(p + V(i as f32 * 2.2 - 2.2, -1.), 4.95),
            [1.4, 0.7, 2.6],
            0x92a1a6,
        );
    }
}
/// Blue glass under a roof that rolls like surf.
fn aquarium(m: &mut Mesh, p: V, r: V) {
    let start = m.0.len();
    m.bx(pt(p, 1.3), [r.0 * 2. - 0.4, 2.6, r.1 * 2. - 0.4], 0xd8c9ab);
    m.bx(pt(p, 4.1), [r.0 * 2. - 0.4, 3., r.1 * 2. - 0.4], 0xd8c9ab);
    m.bx(pt(p, 0.25), [r.0 * 2., 0.5, r.1 * 2.], CONCRETE);
    for (f, w) in walls(p, r) {
        let n = (w * 2. / 1.4) as i32;
        for i in 0..n {
            let u = (i as f32 - (n - 1) as f32 / 2.) * 1.4;
            f.panel(
                m,
                (u, 1.6),
                (1.25, 2.),
                -0.1,
                if i % 3 == 1 { 0x184159 } else { GLASS },
            );
            f.block(m, (u + 0.7, 2.6), (0.14, 4.6), 0.05, PALE);
            for j in 0..2 {
                let k = [0x2f8fa8, 0x57b3bf, 0x1f6b8f, 0x8fd0cf][(i as usize * 3 + j) % 4];
                f.panel(m, (u, 3.1 + j as f32 * 0.4), (1.25, 0.34), -0.1, k);
            }
        }
    }
    let n = 32;
    let top = |i: i32| {
        let t = i as f32 / n as f32;
        (
            p.0 + (t * 2. - 1.) * (r.0 + 0.4),
            6.3 + 0.55 * (t * TAU * 2.5).sin(),
        )
    };
    for i in 0..n {
        let ((a, ya), (b, yb)) = (top(i), top(i + 1));
        let (n, s) = (p.1 - r.1 - 0.3, p.1 + r.1 + 0.3);
        m.quad(
            [[a, ya, s], [b, yb, s], [b, yb, n], [a, ya, n]],
            if i % 4 < 2 { 0x4fa3b8 } else { 0x69b9c6 },
            1.,
        );
        m.quad(
            [[a, ya - 0.5, s], [b, yb - 0.5, s], [b, yb, s], [a, ya, s]],
            0xe9edec,
            1.,
        );
    }
    m.quad(
        [
            [p.0 - r.0 - 0.4, 5.5, p.1 - r.1],
            [p.0 - r.0 - 0.4, 5.5, p.1 + r.1],
            [p.0 - r.0 - 0.4, 6., p.1 + r.1],
            [p.0 - r.0 - 0.4, 6., p.1 - r.1],
        ],
        0xe9edec,
        1.,
    );
    let f = south(p.0, p.1 + r.1);
    f.block(m, (0., 4.55), (9.4, 1.5), 0.2, 0x14405c);
    f.sign(m, (0., 4.55), 0.24, "AQUARIUM", 0.12, 0xdff6f4);
    // An orange fish leaps from each end of the sign.
    for s in [-1., 1.] {
        let q = p + V(s * 6.3, r.1 + 0.1);
        fish(m, pt(q, 4.5), V(s, 0.), 1.9, 0xf07a22);
    }
    fade(m, start, |q| q[1] > 2.6);
}
fn fish(m: &mut Mesh, c: Pt, d: V, l: f32, k: u32) {
    m.oriented(c, [l * 0.7, l * 0.34, 0.24], k, d);
    let at = |f: f32, y: f32| plus(c, pt(d * (f * l), y * l));
    let side = pt(V(-d.1, d.0) * 0.13, 0.);
    for s in [-1., 1.] {
        let z = side.map(|v| v * s);
        m.tri(
            plus(at(0.35, 0.17), z),
            plus(at(0.35, -0.17), z),
            plus(at(0.56, 0.), z),
            k,
            1.1,
        );
        m.tri(
            plus(at(-0.32, 0.), z),
            plus(at(-0.62, 0.24), z),
            plus(at(-0.62, -0.24), z),
            k,
            0.85,
        );
        m.tri(
            plus(at(-0.15, 0.16), z),
            plus(at(0.15, 0.16), z),
            plus(at(-0.12, 0.32), z),
            k,
            0.85,
        );
        m.quad(
            [
                plus(at(0.05, -0.17), z),
                plus(at(0.12, -0.17), z),
                plus(at(0.12, 0.17), z),
                plus(at(0.05, 0.17), z),
            ]
            .map(|p| plus(p, side.map(|v| v * s * 0.1))),
            CREAM,
            1.,
        );
    }
}
/// Height of the coaster rail around its station.
fn rail(p: V, r: V, u: f32) -> (V, f32) {
    let a = u * TAU;
    let q = V((r.0 - 1.) * a.cos(), (r.1 - 1.) * a.sin());
    (p + q, 7.1 + 1.1 * (a * 2.).sin() + 0.5 * (a * 3.).cos())
}
/// Timber trestle and station of a wooden coaster.
fn station(m: &mut Mesh, p: V, r: V) {
    let start = m.0.len();
    m.bx(pt(p, 1.3), [r.0 * 2. - 0.7, 2.6, r.1 * 2. - 0.7], 0x6a4e39);
    m.bx(pt(p, 4.2), [r.0 * 2. - 0.7, 3.2, r.1 * 2. - 0.7], 0x6a4e39);
    m.bx(pt(p, 5.9), [r.0 * 2., 0.2, r.1 * 2.], TIMBER);
    for (f, w) in walls(p, r) {
        let n = (w * 2. / 1.6).round() as i32;
        let step = w * 2. / n as f32;
        for i in 0..=n {
            f.block(m, (i as f32 * step - w, 2.9), (0.2, 5.8), 0.02, CREAM);
        }
        for y in [0.2, 2., 3.9, 5.7] {
            f.block(m, (0., y), (w * 2., 0.18), 0.04, CREAM);
        }
        for i in 0..n {
            for j in 0..3 {
                let (u, y) = (i as f32 * step - w, 0.2 + j as f32 * 1.85);
                let (a, b) = if (i + j) % 2 == 0 {
                    (0., 1.7)
                } else {
                    (1.7, 0.)
                };
                let q = |x: f32, y: f32| f.at(u + x, y, -0.04);
                m.quad(
                    [
                        q(0., y + a),
                        q(step, y + b),
                        q(step, y + b + 0.16),
                        q(0., y + a + 0.16),
                    ],
                    CREAM,
                    0.94,
                );
            }
        }
    }
    let n = 48;
    for i in 0..n {
        let ((a, ya), (b, yb)) = (
            rail(p, r, i as f32 / n as f32),
            rail(p, r, (i + 1) as f32 / n as f32),
        );
        let v = (b - a).unit();
        for s in [-0.45, 0.45] {
            let o = V(-v.1, v.0) * s;
            m.quad(
                [
                    pt(a + o, ya),
                    pt(b + o, yb),
                    pt(b + o, yb + 0.16),
                    pt(a + o, ya + 0.16),
                ],
                0xd8372c,
                1.,
            );
            m.oriented(pt(a + o, (ya + 6.) / 2.), [0.1, ya - 6., 0.1], CREAM, v);
        }
        m.oriented(pt(a, ya - 0.02), [0.2, 0.08, 1.2], TIMBER, v);
    }
    // Queue canopy in the middle of the loop.
    for i in 0..10 {
        let x = i as f32 * 0.8 - 3.6;
        m.bx(
            pt(p + V(x, 0.), 7.5),
            [0.8, 0.2, 4.4],
            if i % 2 == 0 { 0xd8372c } else { CREAM },
        );
        for z in [-2., 2.] {
            if i % 3 == 0 {
                m.bx(pt(p + V(x, z), 6.7), [0.14, 1.5, 0.14], CREAM);
            }
        }
    }
    let f = south(p.0, p.1 + r.1);
    f.block(m, (0., 4.6), (8.2, 1.5), 0.2, 0x7a2440);
    f.sign(m, (0., 4.6), 0.24, "TWISTER II", 0.115, 0xffe08a);
    f.panel(m, (0., 1.3), (3., 2.3), 0.03, 0x1d2226);
    f.block(m, (0., 2.6), (3.6, 0.3), 0.3, 0xd8372c);
    fade(m, start, |q| q[1] > 2.6);
}
/// Counter service under a flat roof 3.2 high.
fn stand(m: &mut Mesh, p: V, r: V, wall: u32, roof: u32, text: &str) {
    m.bx(pt(p, 1.45), [r.0 * 2. - 0.5, 2.9, r.1 * 2. - 0.5], wall);
    m.bx(pt(p, 0.12), [r.0 * 2., 0.24, r.1 * 2.], CONCRETE);
    m.bx(pt(p, 3.02), [r.0 * 2., 0.32, r.1 * 2.], CREAM);
    let n = (r.0 * 2. / 0.5) as i32;
    for i in 0..n {
        if i % 2 == 0 {
            let x = (i as f32 + 0.5) / n as f32 * 2. - 1.;
            m.bx(
                pt(p + V(x * r.0, 0.), 3.19),
                [r.0 * 2. / n as f32, 0.03, r.1 * 2.],
                roof,
            );
        }
    }
    for (i, (f, w)) in walls(p, r - V(0.25, 0.25)).into_iter().enumerate() {
        f.panel(m, (0., 1.4), (w * 1.7, 1.), 0.02, GLASS);
        f.block(m, (0., 0.86), (w * 1.8, 0.12), 0.24, TIMBER);
        for u in [-0.42, 0., 0.42] {
            f.block(m, (u * w * 2., 1.4), (0.1, 1.), 0.07, CREAM);
        }
        if i == 0 {
            f.block(m, (0., 2.42), (w * 1.9, 0.86), 0.22, roof);
            let size = (w * 1.75 / (6. * text.len() as f32)).min(0.07);
            f.sign(m, (0., 2.42), 0.24, text, size, CREAM);
        }
    }
}
fn ball(m: &mut Mesh, c: Pt, r: V, k: u32) {
    let p = |i: usize, j: usize| {
        let (a, b) = (i as f32 * TAU / 10., j as f32 * PI / 6. - FRAC_PI_2);
        plus(c, pt(V(r.0 * b.cos(), 0.).rot(a), r.1 * b.sin()))
    };
    for i in 0..10 {
        for j in 0..6 {
            m.quad(
                [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)],
                k,
                0.8 + 0.06 * j as f32,
            );
        }
    }
}
/// National Velvet, the glossy red sculpture at the foot of the Highland Bridge.
fn velvet(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.3), [r.0 * 2., 0.6, r.1 * 2.], CONCRETE);
    m.drum(p, 0.6, 0.3, 1.9, PALE, 28);
    for j in 0..9 {
        let y = j as f32;
        let wide = 1.55 - 0.13 * y;
        for i in 0..(5 - j / 3) {
            let v = V(wide * 0.62, 0.).rot(i as f32 * TAU / (5 - j / 3) as f32 + y * 0.7);
            ball(
                m,
                pt(p + v, 1.2 + y * 0.58),
                V(0.62 * wide.max(0.8), 0.46),
                0xb8202c,
            );
        }
    }
}
/// Bowls are painted, since the ground is flat: rings darken towards the deep end.
fn bowl(m: &mut Mesh, c: V, r: V) {
    for (i, k) in [0x4d7f96, 0xb9b4aa, 0xa19c93, 0x89857e, 0x737069, 0x878279]
        .into_iter()
        .enumerate()
    {
        let f = [1., 0.94, 0.8, 0.68, 0.56, 0.34][i];
        let y = MARK + i as f32 * 0.006;
        let c = c + V(0.1, -0.12) * i as f32;
        let p = |j: usize| {
            let v = V(1., 0.).rot(j as f32 * TAU / 32.);
            let lobe = 1. + 0.16 * (j as f32 * TAU / 16. + r.0).cos();
            pt(c + V(v.0 * r.0, v.1 * r.1) * (f * lobe), y)
        };
        for j in 0..32 {
            m.tri(pt(c, y), p(j), p(j + 1), k, 1.);
        }
    }
}
/// Spray paint on a wall.
fn tag(m: &mut Mesh, f: Face, w: f32, h: f32, seed: usize) {
    for i in 0..(w * 5.) as usize {
        let (a, b) = (hash(i, seed), hash(i, seed + 7));
        let (u, y) = ((a - 0.5) * w * 0.8, h * (0.3 + 0.4 * b));
        let q = |x: f32, z: f32| f.at(u + x, y + z, 0.015 + i as f32 * 0.002);
        let (l, t) = (0.2 + 0.35 * b, 0.1 + 0.16 * a);
        m.quad(
            [
                q(-l, -t),
                q(l * 0.7, -t * 1.3),
                q(l, t),
                q(-l * 0.6, t * 1.2),
            ],
            TOYS[(i + seed) % 7],
            1.,
        );
    }
}

fn special(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        let east = p.0 > 0.;
        let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
        let f = south(p.0, p.1 + r.1);
        let n = (p.0.abs() + p.1.abs() * 3.) as usize;
        match (k, (r.0 * 20.).round() as i32) {
            // The rear addition of 1911.
            (28, 260) => {
                let start = m.0.len();
                m.bx(at(0., 3.9, 0.), [25.8, 7.8, 3.4], RED);
                m.bx(at(0., 0.4, 0.), [26., 0.8, 3.4], CONCRETE);
                m.bx(at(0., 7.85, 0.), [26., 0.3, 3.4], PALE);
                let g = west(p.0 - r.0, p.1);
                g.arched(m, 0., 1.4, 1.5, 2.6, CONCRETE);
                g.block(m, (0., 6.6), (3.2, 0.3), 0.06, DARK_RED);
                fade(m, start, |_| true);
            }
            (28, 80) if east => battery_house(m, p, r),
            (26, 80) => shed(m, p, r, east),
            (27, 160) if east => station(m, p, r),
            (27, 160) => aquarium(m, p, r),
            (27, 44) if east => velvet(m, p, r),
            (27, 44) => {
                m.bx(at(0., 0.25, 0.), [4.4, 0.5, 4.4], CONCRETE);
                milk_can(m, p);
            }
            // Far corners: the bar that never had a sign, and a loft.
            (27, 90) if p.1 < 0. => {
                let (wall, awning) = if east { (RED, 0) } else { (0xc49474, 0x2c5e48) };
                block(m, p, r, 6., wall, awning, false);
            }
            (27, 90 | 80) if east => {
                let wall = if n % 2 == 0 { 0xbda384 } else { 0xad5438 };
                block(m, p, r, 6., wall, [0x24405c, 0xc8452f][n % 2], false);
            }
            (27, 90 | 80) => {
                for s in [-1., 1.] {
                    let i = n + usize::from(s > 0.);
                    row_house(m, p + V(s * r.0 / 2., 0.), V(r.0 / 2., r.1), i);
                }
            }
            (25, 52) if east => stand(m, p, r, 0xe8d9b8, 0x1f7fc4, "FUNNEL CAKE"),
            (25, 52) => stand(m, p, r, 0x2f7f86, 0xf07a22, "FISH & CHIPS"),
            (25, 60) if east => stand(m, p, r, 0xe8d9b8, 0xd8372c, "ARCADE"),
            (25, 60) => stand(m, p, r, 0xd8c9ab, 0x14405c, "TICKETS"),
            (23, 20) => {
                let way = if n % 2 == 0 { 1. } else { -1. };
                street::car(
                    m,
                    p,
                    V(0., way),
                    [0x8e2320, 0xb9c2c8, 0x35564a, 0xf0a51e][(n + usize::from(east)) % 4],
                    0.,
                    false,
                );
            }
            // Parapets of the road bridges.
            (22, 9 | 130) => {
                let (w, d) = (r.0 * 2., r.1 * 2.);
                let long = w > d;
                m.bx(at(0., 0.5, 0.), [w - 0.14, 1., d - 0.14], CONCRETE);
                m.bx(at(0., 0.12, 0.), [w, 0.24, d], SHADE);
                m.bx(at(0., 1.1, 0.), [w, 0.2, d], PALE);
                let half = r.0.max(r.1);
                let g = if long { f } else { west(p.0 - r.0, p.1) };
                let n = (half * 2. / 1.3) as i32;
                for i in 0..n {
                    let u = (i as f32 - (n - 1) as f32 / 2.) * 1.3;
                    g.panel(m, (u, 0.6), (0.9, 0.5), -0.05, 0xa9a294);
                    g.block(m, (u + 0.65, 0.55), (0.16, 0.9), 0.02, PALE);
                }
                for s in [-1., 1.] {
                    let q = p + if long {
                        V(s * (half - 0.4), 0.)
                    } else {
                        V(0., s * (half - 0.4))
                    };
                    m.model(
                        Model::LAMP,
                        Pose::stand(q, 1.2, V(1., 0.)),
                        Look::of(0xffffff),
                    );
                }
            }
            (22, 80) => {
                m.bx(
                    at(0., 0.55, 0.),
                    [7.9, 1.1, 4.9],
                    if east { CONCRETE } else { 0xd8c9ab },
                );
                m.bx(at(0., 1.12, 0.), [8., 0.16, 5.], PALE);
                if east {
                    // Loading pit for the Ferris wheel.
                    m.oriented(at(0., 1.2, 0.), [5.4, 0.03, 1.7], GOLD, V(0.8, 0.6));
                    m.oriented(at(0., 1.21, 0.), [5.1, 0.03, 1.4], TIMBER, V(0.8, 0.6));
                    for i in 0..8 {
                        f.panel(m, (i as f32 - 3.5, 0.55), (0.5, 0.6), 0., TOYS[i % 7]);
                    }
                    let start = m.0.len();
                    frame(m, p);
                    fade(m, start, |_| true);
                } else {
                    // Touch pool with a leaping fish.
                    m.bx(at(0., 1.19, 0.), [7., 0.04, 4.], SHALLOW);
                    m.bx(at(0., 1.2, 0.), [6., 0.04, 3.], DEEP);
                    for i in 0..10 {
                        f.panel(
                            m,
                            (i as f32 * 0.78 - 3.5, 0.6),
                            (0.7, 0.5),
                            0.,
                            [0x2f8fa8, 0x57b3bf, 0x8fd0cf][i % 3],
                        );
                    }
                    m.rigid(at(0., 1.2, 0.), |m| {
                        fish(m, at(-1.3, 2.2, 0.3), V(0.9, 0.44), 1.7, 0x2f8fa8);
                        fish(m, at(1.2, 1.9, -0.6), V(-0.9, 0.44), 1.4, 0xf5b81f);
                    });
                }
            }
            // Skate park: funbox, quarter pipe and manual pad.
            (22, 60) | (23, 50) | (22, 44) if east => {
                let h = roof_height(k);
                m.bx(
                    at(0., h / 2. - 0.03, 0.),
                    [r.0 * 2. - 0.1, h - 0.06, r.1 * 2. - 0.1],
                    0xb3ada1,
                );
                m.bx(at(0., h - 0.05, 0.), [r.0 * 2., 0.1, r.1 * 2.], CONCRETE);
                for s in [-1., 1.] {
                    m.bx(
                        at(0., h - 0.03, s * (r.1 - 0.05)),
                        [r.0 * 2., 0.08, 0.1],
                        0x91959c,
                    );
                }
                for (i, (g, w)) in walls(p, r).into_iter().enumerate() {
                    tag(m, g, w * 2., h, n + i * 3);
                }
                if k == 22 {
                    m.bx(at(0., h + 0.28, 0.), [r.0 * 1.3, 0.06, 0.06], 0x91959c);
                    for s in [-1., 1.] {
                        m.bx(at(s * r.0 * 0.6, h + 0.14, 0.), [0.06, 0.3, 0.06], 0x91959c);
                    }
                }
            }
            // Community garden: beds, a cold frame and a corn patch.
            (22, 60 | 44) => {
                m.bx(at(0., 0.5, 0.), [r.0 * 2., 1., r.1 * 2.], TIMBER);
                m.bx(at(0., 1.06, 0.), [r.0 * 2., 0.12, r.1 * 2.], 0x6a4e39);
                m.bx(
                    at(0., 1.12, 0.),
                    [r.0 * 2. - 0.4, 0.12, r.1 * 2. - 0.4],
                    0x4d3a2a,
                );
                let rows = (r.1 * 2. / 0.7) as i32;
                for j in 0..rows {
                    for i in 0..(r.0 * 3.) as i32 {
                        let v = V(
                            (i as f32 + 0.5) / (r.0 * 3.) * 2. - 1.,
                            (j as f32 + 0.5) / rows as f32 * 2. - 1.,
                        );
                        let q = p + V(v.0 * (r.0 - 0.3), v.1 * (r.1 - 0.3));
                        let k = [0x558b44, 0x77aa52, 0x629740][(j % 3) as usize];
                        ball(m, pt(q, 1.26), V(0.22, 0.2), k);
                        if (i + j) % 3 == 0 {
                            m.bx(
                                pt(q + V(0.1, 0.1), 1.44),
                                [0.13, 0.13, 0.13],
                                [0xd8372c, 0xf5b81f, 0x7a3f8a][(j % 3) as usize],
                            );
                        }
                    }
                }
            }
            (23, 50) => {
                m.bx(at(0., 0.4, 0.), [5., 0.8, 3.], DARK_RED);
                m.bx(at(0., 1.2, 0.), [4.8, 0.86, 2.8], GLASS);
                m.bx(at(0., 1.66, 0.), [5., 0.08, 3.], 0xdfe8e4);
                for i in 0..6 {
                    let x = i as f32 * 0.98 - 2.45;
                    m.bx(at(x, 1.25, 0.), [0.1, 0.9, 3.], WHITE);
                    if i < 5 {
                        m.bx(at(x + 0.49, 1.7, 0.), [0.8, 0.02, 2.6], 0x273846);
                    }
                }
            }
            _ => {}
        }
    }
}

fn strips(m: &mut Mesh) {
    let area = |m: &mut Mesh, x: (f32, f32), z: (f32, f32), y: f32, k: u32| {
        m.quad(
            [[x.0, y, z.0], [x.1, y, z.0], [x.1, y, z.1], [x.0, y, z.1]],
            k,
            1.,
        );
    };
    for i in -26..=26 {
        if i % 2 == 0 {
            m.line(
                V(i as f32 * 4., -80.),
                V(i as f32 * 4., 100.),
                0.001,
                4.,
                0x81b457,
            );
        }
    }
    // Paving between the rivers, up to the streets behind the powerhouse.
    for (c, side) in [(PLATTE, 1.), (CREEK, -1.)] {
        for i in 0..60 {
            let shore = |i: usize| flow(c, side, 0.37 + 0.6 * i as f32 / 60.).0;
            let (a, b) = (shore(i), shore(i + 1));
            m.quad(
                [
                    pt(a, PAVING),
                    pt(b, PAVING),
                    [b.0, PAVING, -56.],
                    [a.0, PAVING, -56.],
                ],
                PAVED,
                1.,
            );
        }
        let tip = flow(c, side, 0.97).0;
        m.quad(
            [
                pt(tip, PAVING),
                [0., PAVING, tip.1],
                [0., PAVING, -56.],
                [tip.0, PAVING, -56.],
            ],
            PAVED,
            1.,
        );
        for i in 0..16 {
            let x = i as f32 * 2.4 + 1.2;
            m.line(
                V(side * x, -52.),
                V(side * x, -1.6 - x * 0.36),
                JOINT,
                0.05,
                SHADE,
            );
        }
        for i in 0..21 {
            let z = -51. + i as f32 * 2.3;
            let end = ((-z - 1.) * 2.4).clamp(2., 39.);
            m.line(V(0., z), V(side * end, z), JOINT, 0.05, SHADE);
        }
        for x in [6.7, 11.6] {
            m.line(V(side * x, -19.), V(side * x, -3.), PATH, 0.4, 0xb4765a);
        }
        // Striped lot behind the plaza.
        let (a, b) = (
            (side * 24.6).min(side * 39.4),
            (side * 24.6).max(side * 39.4),
        );
        area(m, (a, b), (-39., -25.), PATH, 0x8a8488);
        for i in 0..5 {
            for x in [28.4, 36.] {
                let z = -38.2 + i as f32 * 3.2;
                m.line(
                    V(side * (x - 2.8), z),
                    V(side * (x + 2.8), z),
                    MARK,
                    0.12,
                    PAINT,
                );
            }
        }
        // Boulevard and its sidewalks.
        let x = side * BOULEVARD;
        area(m, (x - 6., x + 6.), (-100., 100.), JOINT, 0xbfb8aa);
        area(m, (x - 3.4, x + 3.4), (-100., 100.), BANK, ROAD);
        // Land beyond it: midway, aquarium plaza, skate park, garden.
        let span = |a: f32, b: f32| ((side * a).min(side * b), (side * a).max(side * b));
        let plaza = if side > 0. { 0xd8c3a0 } else { 0xc2c6bd };
        area(m, span(50., 82.), (-12.4, 28.), PAVING, plaza);
        for i in 0..9 {
            // Waves of blue tile, or strings of bunting colors.
            let z = -11. + i as f32 * 4.6;
            for j in 0..16 {
                let u = 50.6 + j as f32 * 1.75;
                let dz = if side > 0. {
                    0.
                } else {
                    0.6 * (j as f32 * 0.8).sin()
                };
                let dn = if side > 0. {
                    0.
                } else {
                    0.6 * (j as f32 * 0.8 + 0.8).sin()
                };
                let k = if side > 0. {
                    [0xe0a070, 0xc98f7a][j % 2]
                } else {
                    [0x4fa3b8, 0x8fd0cf][i % 2]
                };
                m.line(
                    V(side * u, z + dz),
                    V(side * (u + 1.6), z + dn),
                    JOINT,
                    0.42,
                    k,
                );
            }
        }
        area(
            m,
            span(49.6, 82.),
            (37.6, 53.),
            PAVING,
            if side > 0. { 0xb7b2a8 } else { 0xb79f7c },
        );
        // House lots south of the avenue, plaza in front of the lofts.
        area(
            m,
            span(13.2, 38.),
            (37.6, 53.),
            PAVING,
            if side > 0. { PAVED } else { 0x9fb884 },
        );
        for i in 0..8 {
            let z = 38.6 + i as f32 * 1.8;
            let k = if side > 0. { SHADE } else { 0xa58c69 };
            m.line(V(side * 50., z), V(side * 81., z), JOINT, 0.06, k);
        }
    }
    // The avenue. It crosses the stem on a bridge.
    area(
        m,
        (-110., 110.),
        (AVENUE - 5., AVENUE + 5.),
        JOINT - 0.003,
        0xbfb8aa,
    );
    area(m, (-110., 110.), (AVENUE - 3.5, AVENUE + 3.5), BANK, ROAD);
    let dash = |m: &mut Mesh, a: V, b: V| {
        let n = ((b - a).len() / 3.) as i32;
        let d = (b - a).unit();
        for i in 0..n {
            let q = a + d * (i as f32 * 3.);
            m.line(q, q + d * 1.5, EDGE, 0.14, GOLD);
        }
    };
    for side in [-1., 1.] {
        let x = side * BOULEVARD;
        dash(m, V(side * 8., AVENUE), V(side * 39., AVENUE));
        dash(m, V(side * 49.5, AVENUE), V(side * 100., AVENUE));
        dash(m, V(x, -5.), V(x, 28.));
        dash(m, V(x, 38.5), V(x, 90.));
        dash(m, V(x, -35.), V(x, -90.));
        // Zebra crossings.
        for i in -3..=3 {
            let o = i as f32 * 0.95;
            for s in [-1., 1.] {
                let q = V(x + o, AVENUE + s * 4.6);
                m.line(q - V(0., 0.8), q + V(0., 0.8), EDGE, 0.5, PAINT);
                let q = V(x + s * 4.5, AVENUE + o);
                m.line(q - V(0.8, 0.), q + V(0.8, 0.), EDGE, 0.5, PAINT);
            }
        }
        trail(m, TRAIL, side);
        beach(m, V(7. * side, 12.4), V(4.4 * side, 5.6));
        // Road decks over the water.
        area(m, (x - 3.4, x + 3.4), (-34., -6.), SPRAY + 0.006, ROAD);

        for i in 0..8 {
            let z = -33. + i as f32 * 3.;
            m.line(V(x, z), V(x, z + 1.6), SPRAY + 0.012, 0.14, GOLD);
        }
        // Green bike crossings where the trail meets traffic.
        for i in 0..7 {
            let o = i as f32 - 3.;
            let q = V(side * 11.4, AVENUE + o);
            m.line(q - V(1.2, 0.), q + V(1.2, 0.), EDGE, 0.62, 0x4fae6a);
            let q = V(x + o, -9.2 - side * o * 0.7);
            m.line(
                q - V(0., 1.2),
                q + V(0., 1.2),
                SPRAY + 0.012,
                0.62,
                0x4fae6a,
            );
        }
        // Medallions in the paving of both attractions.
        let c = V(side * 65.4, 9.4);
        for i in 0..16 {
            let v = |a: f32, r: f32| pt(c + V(r, 0.).rot(a * TAU / 16.), PATH);
            let a = i as f32;
            let k = if side > 0. {
                [0xe05a4a, 0xf5d9a0]
            } else {
                [0x2f8fa8, 0xe9e2cf]
            }[i % 2];
            m.quad([v(a, 0.9), v(a + 1., 0.9), v(a + 1., 3.), v(a, 3.)], k, 1.);
        }
        m.ring(
            c,
            PATH,
            3.3,
            0.16,
            if side > 0. { 0xf0a51e } else { 0x14405c },
            32,
        );
        // Spurs from the trail to the tables and huts.
        for (a, b) in [
            (V(22.4, 8.4), V(22.4, 19.8)),
            (V(22.4, 12.6), V(38.4, 12.6)),
            (V(31., 1.), V(31., 27.6)),
        ] {
            m.line(V(a.0 * side, a.1), V(b.0 * side, b.1), JOINT, 1.3, 0xd3bb8c);
        }
        m.bx([24.6 * side, 0., 22.6], [7., 0.02, 4.4], 0xb7a68a);
    }
    area(
        m,
        (-7.4, 7.4),
        (AVENUE - 3.5, AVENUE + 3.5),
        SPRAY + 0.006,
        ROAD,
    );
    for i in 0..5 {
        let x = i as f32 * 3. - 6.8;
        m.line(V(x, AVENUE), V(x + 1.5, AVENUE), SPRAY + 0.012, 0.14, GOLD);
    }
    // Rails lead out of the trolley barn.
    for x in [33.7, 37.4] {
        for dx in [-0.6, 0.6] {
            m.line(V(x + dx, -39.4), V(x + dx, -33.6), BANK, 0.1, 0x91959c);
        }
        m.bx([x, 0.03, -33.5], [1.9, 0.05, 0.3], GOLD);
    }
    for (c, r) in [
        (V(67.6, 41.6), V(2.6, 1.9)),
        (V(56.6, 41.4), V(2., 1.8)),
        (V(66., 47.8), V(1.4, 2.4)),
        (V(57.6, 48.), V(1.7, 2.)),
    ] {
        bowl(m, c, r);
    }
    for i in 0..2600 {
        let p = V(hash(i, 31) * 190. - 95., hash(i, 32) * 130. - 58.);
        let k = [0xadcd62, 0x629740, 0x629740][i % 3];
        m.line(p, p + V(0.16, 0.03), 0.003, 0.05, k);
    }
}

fn props(m: &mut Mesh) {
    for side in [-1., 1.] {
        let at = |x: f32, z: f32| V(x * side, z);
        for (c, r, n) in [
            (at(35., 9.), V(2., 1.6), 20),
            (at(28.4, 20.), V(1.8, 3.), 22),
            (at(20.4, 21.6), V(2., 1.2), 14),
            (at(18.8, 13.4), V(1.2, 1.4), 12),
            (at(34.6, 26.4), V(2., 1.), 14),
            (at(34., 1.6), V(2., 0.8), 12),
            (at(56.6, -13.6), V(2., 0.8), 14),
            (at(74., -26.6), V(2., 2.4), 18),
            (at(63.4, -15.), V(3., 1.3), 18),
            (at(59.8, -42.), V(2., 1.), 14),
            (at(51., -35.4), V(1.2, 2.6), 16),
            (at(68.4, -48.4), V(2.4, 1.6), 22),
            (at(24.8, 45.), V(1.2, 3.), if side > 0. { 0 } else { 20 }),
            (at(36.6, 45.), V(1., 3.4), if side > 0. { 0 } else { 18 }),
        ] {
            patch(m, c, r, n);
        }
        for (i, (x, z)) in [(7.6, 13.8), (9.3, 16.), (6.9, 17.4)]
            .into_iter()
            .enumerate()
        {
            let d = V(0.9, 0.3 + i as f32 * 0.2).unit();
            let q = at(x, z);
            m.oriented(
                pt(q, 0.035),
                [1.5, 0.03, 0.75],
                TOYS[(i * 2 + usize::from(side > 0.)) % 7],
                d,
            );
            m.oriented(pt(q, 0.04), [1.5, 0.03, 0.2], CREAM, d);
        }
        for (x, z, k) in [
            (35.6, 18.6, 0xc8452f),
            (20.6, 28., 0x24405c),
            (29.4, 13.6, 0x2f7f86),
            (36.2, 1., 0xc93d7d),
        ] {
            let d = V(0.94, 0.34);
            m.oriented(pt(at(x, z), 0.03), [2., 0.03, 1.6], k, d);
            m.oriented(pt(at(x, z), 0.036), [2., 0.03, 0.3], CREAM, d);
        }
        // Bike racks near the plaza steps.
        for i in 0..5 {
            let q = at(24.6 + i as f32 * 0.8, -16.6);
            m.rigid(pt(q, 0.), |m| {
                for (z, y, w, h) in [
                    (0., 0.8, 0.5, 0.06),
                    (-0.25, 0.4, 0.06, 0.8),
                    (0.25, 0.4, 0.06, 0.8),
                ] {
                    m.oriented(pt(q + V(0., z), y), [w, h, 0.06], 0x1f6b4c, V(0., 1.));
                }
            });
        }
        // Flags along the front of each attraction.
        for i in 0..7 {
            let q = at(52.4 + i as f32 * 3.6, 27.);
            m.rigid(pt(q, 0.), |m| {
                m.bx(pt(q, 1.9), [0.08, 3.8, 0.08], WHITE);
                m.quad(
                    [
                        pt(q, 3.8),
                        pt(q + V(0.9, 0.5), 3.7),
                        pt(q + V(0.9, 0.5), 3.),
                        pt(q, 3.1),
                    ],
                    if side > 0. {
                        TOYS[i]
                    } else {
                        [0x14405c, 0x57b3bf][i % 2]
                    },
                    1.,
                );
            });
        }
    }
    // Café tables in front of the shop. They are thin enough to run between.
    for i in 0..4 {
        let q = V(-10.6 + i as f32 * 2.7, -17.4);
        m.rigid(pt(q, 0.), |m| umbrella(m, q, 0., 0x1f6b4c));
    }
    // Steps in front of the doors.
    m.bx([5.8, 0.02, -18.4], [3.4, 0.05, 1.], PALE);
}

/// What shows past the line on each side.
fn surroundings(m: &mut Mesh) {
    moved(m, V(43., 0.), skyline);
    moved(m, V(0., -26.), north_towers);
    moved(m, V(-52., -28.), mast);
    moved(m, V(56., -30.), viaduct);
    moved(m, V(-40., 0.), platte_street);
    moved(m, V(0., 25.5), |m| rails(m, 112.));
    for x in [-62., 0., 62.] {
        moved(m, V(x, 34.), lofts);
    }
    coaster(m, V(83., -36.), V(0.12, 0.99), 32);
    // North of the powerhouse, 15th and Platte.
    m.bx([0., 0., -57.], [124., 0.024, 7.], ROAD);
    for i in 0..9 {
        let x = i as f32 * 12. - 48.;
        if x.abs() == 48. {
            continue;
        }
        let h = 5. + 1.2 * (i * 5 % 4) as f32;
        let wall = [0xad5438, 0xc49474, 0x904c39, 0xbda384, 0x8fa1a6][i % 5];
        block(
            m,
            V(x, -66.5),
            V(5.6, 4.5),
            h,
            wall,
            [0x2c5e48, 0xc8452f, 0x24405c, 0][i % 4],
            true,
        );
    }
    for (z, i) in [(-44., 0), (38., 1), (50., 2)] {
        block(
            m,
            V(-91., z),
            V(5., 4.6),
            5. + i as f32,
            [0xc49474, 0x904c39, 0xbda384][i],
            0x2c5e48,
            true,
        );
    }
    // Interstate 25 and the white arch of the Highland Bridge.
    m.bx([0., 0., 65.], [220., 0.03, 9.], ROAD);
    for i in -36..=36 {
        for z in [62.6, 67.4] {
            let x = i as f32 * 3.;
            m.line(V(x, z), V(x + 1.3, z), 0.022, 0.13, PAINT);
        }
    }
    m.bx([0., 0.4, 65.], [220., 0.8, 0.4], CONCRETE);
    let arch = |i: i32, s: f32| {
        let t = i as f32 / 20.;
        [
            -30. + s * (1.5 - 0.7 * (PI * t).sin()),
            1.4 + 4.6 * (PI * t).sin(),
            57.4 + 15.2 * t,
        ]
    };
    m.bx([-30., 1.4, 65.], [2.6, 0.24, 16.], PALE);
    for s in [-1., 1.] {
        for i in 0..20 {
            let (a, b) = (arch(i, s), arch(i + 1, s));
            let up = [0., 0.3, 0.];
            let out = [0.26, 0., 0.];
            m.quad([a, b, plus(b, up), plus(a, up)], WHITE, 1.);
            m.quad(
                [
                    plus(a, up),
                    plus(b, up),
                    plus(plus(b, up), out),
                    plus(plus(a, up), out),
                ],
                WHITE,
                1.,
            );
            if i % 2 == 0 && i > 0 {
                m.bx(
                    [a[0], (a[1] + 1.4) / 2., a[2]],
                    [0.05, a[1] - 1.4, 0.05],
                    WHITE,
                );
            }
        }
    }
    for (i, &(x, z)) in [
        (-80., -30.),
        (-79., -8.),
        (-80., 10.),
        (-79., 26.),
        (-80., 42.),
        (-79., 54.),
        (-60., 57.8),
        (-36.6, 57.6),
        (-18., 57.6),
        (16., 58.),
        (36., 57.4),
        (54., 58.),
        (72., 57.6),
        (79., 30.),
        (79., 44.),
        (79.5, 2.),
        (80., -12.),
        (79., -56.),
        (66., -56.),
        (-66., -57.),
        (-78., -60.),
        (-20., -61.),
        (20., -61.),
        (30., -61.),
        (-32., -61.),
        (-70., 73.),
        (70., 73.),
        (0., -61.5),
    ]
    .iter()
    .enumerate()
    {
        models::tree(m, V(x, z), 1.2 + 0.6 * hash(i, 70));
    }
}
fn people(m: &mut Mesh) {
    // Bystanders keep outside the line.
    for (i, &(x, z)) in [
        (-79., 16.),
        (-80., 18.),
        (-78.6, 44.),
        (78.6, 14.),
        (79.4, 18.),
        (78.8, 36.),
        (-24., 52.8),
        (9., 52.6),
        (28., 52.8),
        (52., 52.8),
        (-50., 52.6),
        (-10., -53.),
        (14., -52.8),
        (-34., -53.),
    ]
    .iter()
    .enumerate()
    {
        person(
            m,
            pt(V(x, z), 0.),
            V(1., 0.).rot(i as f32 * 1.3),
            TOYS[i % 7],
            false,
        );
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    strips(m);
    river(
        m,
        [(PLATTE, 1.), (CREEK, -1.)],
        STEM,
        &[
            (PLATTE, 1., 0.7),
            (CREEK, -1., 0.7),
            (PLATTE, 1., 0.53),
            (CREEK, -1., 0.53),
            (PLATTE, 1., 0.3),
            (CREEK, -1., 0.3),
            (PLATTE, 1., 0.2),
            (STEM, 1., 0.24),
            (STEM, 1., 0.42),
            (STEM, 1., 0.6),
            (STEM, 1., 0.74),
        ],
        130,
        |q| {
            let a = q.0.abs();
            a < 5. && q.1 < 24. && (q.1 < 10.4 || (18.9..24.1).contains(&q.1))
                || a < 9. && (28.6..37.4).contains(&q.1)
                || (39.6..48.4).contains(&a)
        },
    );
    covers(m, layout);
    special(m, layout);
    let start = m.0.len();
    moved(m, V(0., 7.4), powerhouse);
    // Only the parts that could stand in front of somebody fade.
    fade(m, start, |q| {
        q[1] > 2.6 && q[2] < -21. && (q[0] > 3. || q[0] < -13.2)
    });
    props(m);
    surroundings(m);
    people(m);
}

fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    let covered = |q: V| {
        let a = q.0.abs();
        a < 7.4
            && ((18.8..24.2).contains(&q.1)
                || (28.6..37.4).contains(&q.1)
                || (52.6..56.6).contains(&q.1))
            || (17.5..22.9).contains(&a) && (-8.5..0.3).contains(&q.1)
            || (39.6..48.4).contains(&a)
    };
    for (c, side, n, speed) in [
        (PLATTE, 1., 50, 0.016),
        (CREEK, -1., 44, 0.014),
        (STEM, 1., 44, 0.026),
    ] {
        drift(m, c, side, n, speed * t, t, covered);
    }
    floaters(m, STEM, 0.73, t);
    let start = m.0.len();
    wheel(m, RIDE, t);
    fade(m, start, |_| true);
    trolley(m, 54.5, 100., t);
    // A train runs the coaster.
    let (p, r) = (V(63., -6.), V(8., 5.5));
    for i in 0..4 {
        let u = t * 0.09 - i as f32 * 0.028;
        let ((a, ya), (b, _)) = (rail(p, r, u), rail(p, r, u + 0.01));
        let d = (b - a).unit();
        m.oriented(
            pt(a, ya + 0.42),
            [1.2, 0.5, 0.9],
            if i == 0 { 0xf5b81f } else { 0x1f7fc4 },
            d,
        );
        m.oriented(pt(a, ya + 0.8), [0.3, 0.4, 0.7], TOYS[(i + 2) % 7], d);
    }
}
