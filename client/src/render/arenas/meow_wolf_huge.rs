use super::colfax::*;
use super::*;
use crate::render::denver::lettering;
use crate::render::light::light;
use std::f32::consts::{PI, TAU};
/// Convergence Station for King of the Hill. North is at the bottom, so that the
/// building shows its front: Colfax passes behind it, I-25 on the right and Auraria
/// Parkway on the left. Four invented worlds leak out of it, one to each quarter:
/// an ice cathedral, a stacked neon city, a coral swamp and a laundromat junkyard.
pub(super) const SCENE: Scene = Scene {
    focus: V(-8., -18.6),
    reach: 42.,
    signs: &[
        (0., -9., 5., 13., 0xff70c0),
        (-10., -9.6, 6., 12., 0x9060ff),
        (10., -9.6, 6., 12., 0xff8040),
        (-19.5, -18., 5., 12., 0x40d0ff),
        (19.5, -18., 5., 12., 0xff4090),
        (0., 1., 3., 9., 0xffc0f0),
        (0., 14.6, 4., 11., 0xffd0a0),
        (0., 34., 4., 12., 0xb080ff),
        (0., -42., 4., 10., 0xffb070),
        (-16.4, 7., 3., 8., 0xffb768),
        (16.4, 7., 3., 8., 0xff70c0),
        (-12.4, 34.4, 3., 9., 0xffa050),
        (12.4, 34.4, 3., 9., 0x60ff90),
        (-23., 32., 3., 9., 0xff60a0),
        (23., 32., 3., 9., 0xffa050),
        (-16.6, 48.6, 3., 9., 0x70a0ff),
        (16.6, 48.6, 3., 9., 0xff6060),
        // Ice.
        (-50., -33.6, 5., 14., 0xb090ff),
        (-50., -25.4, 3., 12., 0x80a8ff),
        (-50., -16., 3., 12., 0x90a0ff),
        (-66., -28., 4., 13., 0x8090ff),
        (-36., -31., 4., 11., 0xa0a0ff),
        (-68., -10., 3., 11., 0x90b0ff),
        // Neon.
        (50., -33.6, 5., 13., 0xff30a0),
        (50., -25.4, 3., 12., 0xff7030),
        (50., -16., 3., 12., 0x40ff90),
        (68., -28.6, 4., 12., 0xc040ff),
        (36., -31., 4., 11., 0xff4060),
        (68.4, -10., 3., 11., 0xff9040),
        // Spores.
        (-58., 35., 4., 13., 0xff50d0),
        (-46., 35., 3., 12., 0x40ffa0),
        (-68., 32., 4., 12., 0xa050ff),
        (-64.6, 47., 3., 12., 0xff8050),
        (-44., 43., 4., 11., 0x40ffa0),
        // Suds.
        (57., 35.6, 4., 13., 0xffa060),
        (46.6, 33.6, 3., 12., 0xff70c0),
        (70., 33., 4., 12., 0x80a0ff),
        (64.6, 46.6, 3., 13., 0xffe0b0),
        (45., 43., 4., 11., 0xff8040),
    ],
    build,
    live,
};
const NIGHT: u32 = 0x20233e;
const WHITE: u32 = 0xe9efff;
const TAR: u32 = 0x41475a;
/// Glowing whatever they are used on.
const HUES: [u32; 6] = [0xff3574, 0xff8531, 0xffce36, 0x23efdf, 0x2595ff, 0x933dff];
/// Ice, spores, neon and suds. The same order runs through the whole map.
const WORLDS: [u32; 4] = [0xa8b4ff, 0x4cff9c, 0xff3c9c, 0xff9444];
/// Where each world comes through: center of its gate, and the ground it covers.
const GATES: [V; 4] = [V(-50., -7.6), V(-58., 21.2), V(50., -7.6), V(58., 21.2)];
const HEARTS: [V; 4] = [V(-51., -27.), V(-57., 37.), V(51., -27.), V(57., 37.)];
/// The middle of the painted rings, where the four lines start.
const HUB: V = V(0., -2.6);

/// A steady number from 0 to 1 for the n-th of anything.
fn dice(n: usize) -> f32 {
    let x = (n as f32 * 12.9898 + 4.1).sin() * 43758.547;
    x - x.floor()
}
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
/// Flat puddle with an uneven shore.
fn blob(m: &mut Mesh, c: V, y: f32, r: V, k: u32, s: f32) {
    let n = 44;
    let at = |i: usize| {
        let a = i as f32 * TAU / n as f32;
        let w = 1. + 0.1 * (3. * a + c.0).sin() + 0.06 * (7. * a + c.1).sin();
        pt(c + V(a.cos() * r.0, a.sin() * r.1) * w, y)
    };
    for i in 0..n {
        m.tri(pt(c, y), at(i), at(i + 1), k, s);
    }
}
/// The upper half of an egg.
fn dome(m: &mut Mesh, c: Pt, r: V, h: f32, k: u32, around: usize) {
    let rows = 5;
    let at = |i: usize, j: usize| {
        let (s, t) = (i as f32 * TAU / around as f32).sin_cos();
        let (y, w) = (j as f32 * PI / 2. / rows as f32).sin_cos();
        [c[0] + t * w * r.0, c[1] + y * h, c[2] + s * w * r.1]
    };
    for j in 0..rows {
        for i in 0..around {
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                k,
                1.,
            );
        }
    }
}
/// Bent tube through points.
fn tube(m: &mut Mesh, points: &[Pt], r: f32, thin: f32, k: u32, n: usize) {
    let last = points.len() - 1;
    for (i, w) in points.windows(2).enumerate() {
        let r = |i: usize| r + (thin - r) * i as f32 / last as f32;
        bar(m, w[0], w[1], r(i), r(i + 1), k, n);
    }
}
/// Six-sided crystal with a point, leaning by `tilt`. Light seems to rise in it.
fn crystal(m: &mut Mesh, q: V, y: f32, tilt: V, r: f32, h: f32, k: u32) {
    let ring = |i: usize, u: f32, r: f32| {
        let v = V(r * SLIM, 0.).rot(i as f32 * TAU / 6. + q.0 + h);
        pt(q + tilt * (h * u) + v, y + h * u)
    };
    for i in 0..6 {
        let s = [1.06, 0.82, 0.94, 0.72, 1., 0.86][i];
        let band = |a: f32, b: f32, ra: f32, rb: f32| {
            [
                ring(i, a, ra),
                ring(i + 1, a, ra),
                ring(i + 1, b, rb),
                ring(i, b, rb),
            ]
        };
        m.glow(|m| {
            m.quad(band(0., 0.16, r * 0.9, r * 0.96), k, 0.78 * s);
            m.quad(band(0.16, 0.36, r * 0.96, r), k, 0.56 * s);
        });
        m.quad(band(0.36, 0.58, r, r * 0.9), 0xb9c4ee, s);
        let tip = pt(q + tilt * h, y + h);
        m.tri(
            ring(i, 0.58, r * 0.9),
            ring(i + 1, 0.58, r * 0.9),
            tip,
            0xdfe6ff,
            s,
        );
    }
}
/// Tall things fade around players. A low plinth keeps their footprint in sight.
fn fade(m: &mut Mesh, p: V, w: f32, d: f32, k: u32, draw: impl FnOnce(&mut Mesh)) {
    part(m, p, E, [0., 0.45, 0.], [w, 0.9, d], k);
    let start = m.0.len();
    draw(m);
    wolf::cutaway(m, start);
}
/// Sign on a dark board.
fn board(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, text: &str, size: f32, k: u32) {
    let (w, h) = (text.len() as f32 * 6. * size + 0.4, size * 10.6 + 0.24);
    part(m, q, f, [x, y, z], [w, h, 0.14], NIGHT);
    say(m, q, f, [x, y, z + 0.1], text, size, k);
}
/// Middle of a side road at `z`, and which way it runs.
fn lane(side: f32, z: f32) -> (V, V) {
    (V(side * (30. + 0.16 * z), z), V(side * 0.16, 1.).unit())
}
/// The three raised roads: middle, direction, height and width.
fn roads() -> [(V, V, f32, f32); 3] {
    let ((a, d), (b, e)) = (lane(-1., 0.), lane(1., 0.));
    [
        (a, d, 7., 8.2),
        (b, e, 7., 8.2),
        (V(0., -47.), V(1., 0.), 11., 8.2),
    ]
}

// The ground.
fn land(m: &mut Mesh) {
    // 1st Street, and the plaza where it meets the building.
    slab(m, V(-112., -5.8), V(112., 7.4), 0.004, TAR);
    slab(m, V(-23.4, -12.), V(23.4, 9.4), 0.011, 0x5b5674);
    for i in 0..24 {
        let v = V(1., 0.).rot(i as f32 * TAU / 24.);
        let far = (22. / v.0.abs().max(0.01)).min(if v.1 > 0. { 11.8 } else { 9.2 } / v.1.abs());
        m.line(HUB + v * 4.6, HUB + v * far, 0.018, 0.06, 0x35324a);
    }
    for r in [7., 9.] {
        m.ring(HUB, 0.018, r, 0.06, 0x35324a, 40);
    }
    for (i, k) in HUES.into_iter().enumerate() {
        m.ring(HUB, 0.046, 1.9 + i as f32 * 0.42, 0.3, k, 48);
    }
    for s in [-1., 1.] {
        for i in 0..18 {
            let x = s * (27. + i as f32 * 4.6);
            m.line(V(x, 0.8), V(x + s * 2.2, 0.8), 0.014, 0.12, 0xcaa05a);
        }
        for z in [-5.6, 7.2] {
            m.line(V(s * 24., z), V(s * 112., z), 0.014, 0.16, 0xa9a4b8);
        }
        // Parking on both sides of the lot and behind the building.
        for i in 0..9 {
            let x = s * (7.4 + i as f32 * 2.9);
            m.line(V(x, 18.9), V(x, 23.2), 0.013, 0.1, PAINT);
            m.line(V(x, 35.4), V(x, 39.6), 0.013, 0.1, PAINT);
            if i < 5 {
                m.line(V(x, -42.), V(x, -37.4), 0.013, 0.1, PAINT);
            }
        }
        // Tiger stripes in front of the stage door.
        for i in 0..5 {
            let z = -34. + i as f32 * 3.4;
            m.line(V(s * 18., z), V(s * 20.4, z + 1.6), 0.013, 0.24, 0x8c84a0);
        }
    }
    // Two tracks through the middle of everything.
    slab(m, V(-112., 10.2), V(112., 19.), 0.007, 0x4d4858);
    for z in [12.4, 16.8] {
        for i in -92..=92 {
            let x = i as f32 * 1.2;
            m.line(V(x, z - 1.15), V(x, z + 1.15), 0.013, 0.3, 0x3a3440);
        }
        for r in [-0.7, 0.7] {
            m.line(V(-112., z + r), V(112., z + r), 0.034, 0.12, 0xa0a7aa);
        }
    }
    // Every world stains the ground it came through on.
    let earth = [0x99a6d2, 0x2e584a, 0x2d2740, 0x65464a];
    for w in 0..4 {
        let (c, g) = (HEARTS[w], GATES[w]);
        let r = if c.1 < 0. {
            V(25., 19.6)
        } else {
            V(22.5, 16.6)
        };
        m.glow(|m| blob(m, c, 0.02, r * 1.016, WORLDS[w], 0.5));
        blob(m, c, 0.026, r, earth[w], 1.);
        blob(m, g, 0.032, V(6.4, 3.6), earth[w], 0.9);
    }
    // Snow, tiles, moss and oil.
    for i in 0..46 {
        let at = |c: V, n: usize| {
            c + V(
                (dice(n) - 0.5) * 38.,
                (dice(n + 7) - 0.5) * if c.1 < 0. { 31. } else { 25. },
            )
        };
        let y = 0.034 + i as f32 * 0.0002;
        let r = 0.7 + 2. * dice(i + 90);
        blob(m, at(HEARTS[0], i), y, V(r, r * 0.7), 0xc3cdf0, 1.);
        blob(m, at(HEARTS[1], i + 50), y, V(r, r * 0.8), 0x3a6a4c, 1.);
        blob(m, at(HEARTS[3], i + 150), y, V(r, r * 0.6), 0x483a48, 1.);
        let q = at(HEARTS[2], i + 100);
        let q = V((q.0 / 1.6).round() * 1.6, (q.1 / 1.6).round() * 1.6);
        let k = HUES[i % 6];
        m.glow(|m| {
            for (a, b) in [(V(-0.7, -0.7), V(0.7, -0.7)), (V(-0.7, 0.7), V(0.7, 0.7))] {
                m.line(q + a, q + b, y, 0.07, k);
            }
            for x in [-0.7, 0.7] {
                m.line(q + V(x, -0.7), q + V(x, 0.7), y + 0.0001, 0.07, k);
            }
        });
    }
    // A galaxy painted around the planet, and the paw prints that lead away from it.
    for i in 0..220 {
        let u = i as f32 / 220.;
        let v = V(5. + 6.4 * u, 0.).rot(i as f32 * PI + u * 3.4 + 0.3 * (dice(i) - 0.5));
        let q = V(0., 31.) + v * (0.96 + 0.1 * dice(i + 40));
        let k = [0x9c84d0, 0xd08cb4, 0x7c9cd0, 0xd8a880][i % 4];
        if q.1 > 24.4 {
            m.drum(
                q,
                0.02 + 0.0001 * i as f32,
                0.001,
                0.12 + 0.28 * dice(i + 9) * (1. - u * 0.5),
                k,
                7,
            );
        }
    }
    for s in [-1., 1.] {
        for i in 0..30 {
            let u = i as f32 / 30.;
            let path = |u: f32| V(s * (3. + 26. * u), 45. - 9. * (u * 5.).sin().abs() - 4. * u);
            let f = (path(u + 0.01) - path(u)).unit();
            let q = path(u) + out(f) * if i % 2 == 0 { 0.36 } else { -0.36 };
            let k = if s < 0. { 0x74b494 } else { 0xc48c70 };
            m.drum(q, 0.044, 0.001, 0.2, k, 9);
            for j in -1..=1 {
                m.drum(
                    q + f * (0.3 - 0.06 * (j * j) as f32) + out(f) * (j as f32 * 0.2),
                    0.044,
                    0.001,
                    0.085,
                    k,
                    6,
                );
            }
        }
    }
    for w in 0..4 {
        for (a, b) in route(w).windows(2).map(|p| (p[0], p[1])) {
            m.line(a, b, 0.052 + w as f32 * 0.0005, 0.34, WORLDS[w]);
        }
    }
}
/// Painted line from the hub to a gate, bent like a transit map.
fn route(w: usize) -> [V; 4] {
    let g = GATES[w];
    let s = g.0.signum();
    let z = if g.1 < 0. { -4.4 } else { 0.2 };
    let start = HUB + V(s * 4.4, if g.1 < 0. { -0.6 } else { 0.6 });
    if g.1 < 0. {
        [start, V(s * 12., z + 3.), V(s * 40., z + 3.), g]
    } else {
        [start, V(s * 12., z), V(s * 51., 8.6), g]
    }
}

// The building.
const STEPS: [(f32, f32); 5] = [
    (-30., 5.),
    (-26., 8.),
    (-22., 11.),
    (-18., 14.),
    (-14., 17.),
];
/// Half an ellipse on the front wall. The real entrances have this shape.
fn arch(m: &mut Mesh, x: f32, w: f32, h: f32, z: f32, lit: u32) {
    let at = |a: f32, k: f32, z: f32| [x + a.cos() * w * k, a.sin() * h * k, z];
    let n = 26;
    for i in 0..n {
        let (a, b) = (i as f32 * PI / n as f32, (i + 1) as f32 * PI / n as f32);
        m.tri([x, 0., z], at(a, 1., z), at(b, 1., z), 0x184159, 1.);
        for (j, k) in HUES.into_iter().enumerate() {
            let (r, o) = (1. + j as f32 * 0.052, 0.34 - j as f32 * 0.045);
            m.quad(
                [
                    at(a, r, z + o),
                    at(b, r, z + o),
                    at(b, r + 0.05, z + o),
                    at(a, r + 0.05, z + o),
                ],
                k,
                1.,
            );
        }
    }
    // Lit lobby behind the doors.
    m.glow(|m| {
        for i in -3_i32..=3 {
            let u = i as f32 / 3.6;
            let tall = h * (1. - u * u).sqrt() * 0.8;
            let q = [x + u * w, tall / 2. + 0.1, z + 0.03];
            m.bx(q, [w * 0.2, tall, 0.04], lit);
        }
    });
    for i in -3_i32..=3 {
        let u = i as f32 / 3.6 + 0.14;
        let tall = h * (1. - u * u).max(0.05).sqrt();
        m.bx([x + u * w, tall / 2., z + 0.1], [0.1, tall, 0.12], NIGHT);
    }
    m.bx([x, 2.3, z + 0.12], [w * 1.7, 0.14, 0.12], NIGHT);
}
fn station(m: &mut Mesh) {
    for (z, r) in STEPS {
        m.bx([0., 0.45, z], [2. * r, 0.9, 4.], NIGHT);
    }
    let start = m.0.len();
    for (i, (z, r)) in STEPS.into_iter().enumerate() {
        m.bx([0., 5.4, z], [2. * r, 9.1, 4.], WHITE);
        m.bx([0., 9.97, z], [2. * r - 0.5, 0.06, 4.02], 0x9aa8c0);
        for s in [-1., 1.] {
            m.bx([s * (r - 0.12), 10.1, z], [0.24, 0.34, 4.], WHITE);
            // Fins in the small map's colors, over pressed white panels.
            for j in 0..8 {
                let n = i * 8 + j;
                let tall = 2.4 + dice(n) * 5.;
                let q = [s * (r + 0.05), 0.9 + tall / 2., z - 1.75 + j as f32 * 0.5];
                m.bx(q, [0.14, tall, 0.4], HUES[(n * 5 + i) % 6]);
            }
            for j in 0..4 {
                let q = [s * (r + 0.02), 8.6, z - 1.5 + j as f32];
                m.bx(q, [0.1 + 0.2 * dice(i * 4 + j), 1.6, 0.94], 0xd4dcf2);
            }
        }
        if i > 0 {
            // Light on the shoulders of the wedge.
            for s in [-1., 1.] {
                m.bx([s * (r - 1.5), 10.05, z - 1.94], [3., 0.16, 0.1], HUES[i]);
            }
        }
    }
    // Pressed panels on the front, each a little deeper or shallower.
    for i in 0..24 {
        for j in 0..6 {
            let n = i * 6 + j;
            let x = (i as f32 - 11.5) * 1.41;
            let (w, y) = (1.36, 1.6 + j as f32 * 1.42);
            let k = [WHITE, 0xd7dff4, 0xf2f4ff, 0xc9d2ea][n * 7 % 4];
            m.bx([x, y, -12.], [w, 1.36, 0.1 + 0.34 * dice(n)], k);
        }
    }
    arch(m, 0., 5., 4.3, -11.74, 0xb86a8a);
    for s in [-1., 1.] {
        arch(m, s * 11.8, 2.7, 3.4, -11.74, 0x7a62b0);
        // Ribbon of light down both corners.
        m.bx([s * 16.9, 5.4, -11.86], [0.2, 9., 0.3], HUES[5]);
    }
    m.bx([0., 7.7, -11.7], [15.6, 3.3, 0.3], NIGHT);
    denver::sign(m, -11.5, 7.78, "MEOW WOLF", 0.265, 0x9cfff6);
    m.glow(|m| {
        for s in [-1., 1.] {
            m.bx([0., 7.7 + s * 1.66, -11.5], [15.7, 0.1, 0.1], 0xff50a8);
            m.bx([s * 7.8, 7.7, -11.5], [0.1, 3.3, 0.1], 0xff50a8);
        }
    });
    for s in [-1., 1.] {
        let q = [s * 11.8, 5.3, -11.6];
        m.bx([q[0], q[1], q[2]], [6.8, 0.9, 0.2], NIGHT);
        let text = if s < 0. { "CONVERGENCE" } else { "STATION" };
        lettering(m, [q[0], q[1], -11.47], E, text, 0.076, 0xffd0a0);
    }
    // Machines on the roof, and the ring the beacon turns in.
    for s in [-1., 1.] {
        for (x, z) in [(6.4, -21.6), (11.4, -15.6), (4., -27.6)] {
            let q = V(s * x, z);
            m.bx(pt(q, 10.4), [2.8, 0.8, 1.7], 0x8996aa);
            for dx in [-0.67, 0.67] {
                m.drum(q + V(dx, 0.), 10.8, 0.08, 0.55, NIGHT, 12);
                m.ring(q + V(dx, 0.), 10.9, 0.39, 0.06, 0x9ca9bb, 12);
            }
        }
        m.bx([s * 14.4, 10.3, -13.6], [2.2, 0.5, 1.4], 0x7888a8);
    }
    for (i, k) in [0x8c78c0, 0xc47ca8, 0x78b4a8, 0xd09c78]
        .into_iter()
        .enumerate()
    {
        m.ring(
            BEACON,
            10.012 + i as f32 * 0.002,
            2.9 + i as f32 * 0.62,
            0.44,
            k,
            40,
        );
        for s in [-1., 1.] {
            for (j, (z, r)) in STEPS.into_iter().enumerate().skip(1) {
                let end = V(s * (r - 0.6 - i as f32 * 0.36), z - 1.2);
                let f = (end - BEACON).unit();
                if (j + i) % 2 == 0 {
                    m.line(BEACON + f * 5.2, end, 10.022 + i as f32 * 0.002, 0.24, k);
                }
            }
        }
    }
    m.drum(BEACON, 10., 0.6, 2.2, 0x5a6484, 24);
    m.ring(BEACON, 10.64, 1.9, 0.2, HUES[5], 32);
    m.drum(BEACON, 10.6, 1., 0.5, 0x8996aa, 12);
    wolf::cutaway(m, start);
}
const BEACON: V = V(0., -17.4);

// Raised roads and what stands under them.
fn highways(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        if r.0 != 0.9 || r.1 != 0.9 {
            continue;
        }
        let h = if k == 29 { 11. } else { 7. };
        let f = if k == 29 {
            V(0., 1.)
        } else {
            out(lane(p.0.signum(), 0.).1)
        };
        m.bx(pt(p, 0.6), [1.8, 1.2, 1.8], 0x8d8792);
        let start = m.0.len();
        m.bx(pt(p, h * 0.5), [1.7, h - 1.4, 1.7], 0xaaa3ac);
        m.oriented(pt(p, h - 1.25), [7., 0.8, 1.9], 0xb4abaa, f);
        let w = usize::from(p.0 > 0.) * 2 + usize::from(p.1 > 0.);
        for i in 0..4 {
            let y = 1.5 + i as f32 * 0.36;
            m.glow(|m| {
                m.bx(
                    pt(p, y),
                    [1.76, 0.2, 1.76],
                    [WORLDS[w], HUES[(i + w) % 6]][i % 2],
                )
            });
        }
        wolf::cutaway(m, start);
    }
    let start = m.0.len();
    for (o, d, h, w) in roads() {
        let side = out(d);
        m.oriented(pt(o, h - 0.46), [224., 0.84, w], 0xa59d99, d);
        m.oriented(pt(o, h - 0.04), [224., 0.08, w - 0.1], TAR, d);
        for s in [-1., 1.] {
            let q = o + side * (s * (w / 2. - 0.15));
            m.oriented(pt(q, h + 0.28), [224., 0.6, 0.26], 0xcfc8cc, d);
            for (offset, k) in [(3.5, WHITE), (0.14, 0xffbc27)] {
                let q = o + side * (s * offset);
                m.line(q - d * 112., q + d * 112., h + 0.022, 0.09, k);
            }
        }
        // Lamps along the median.
        for i in -6..=6 {
            let q = o + d * (i as f32 * 17. + 6.);
            m.oriented(pt(q, h + 1.6), [0.12, 3.2, 0.12], 0x5a5c6c, d);
            m.oriented(pt(q, h + 3.2), [0.14, 0.1, 2.6], 0x5a5c6c, d);
            for s in [-1., 1.] {
                let q = q + side * (1.2 * s);
                m.glow(|m| m.oriented(pt(q, h + 3.12), [0.24, 0.08, 0.6], 0xffc890, d));
            }
        }
    }
    // Green signs over the traffic.
    for (s, z, a, b) in [
        (1., -4., "I-25", "SOUTH"),
        (-1., -4., "AURARIA", "PARKWAY"),
        (1., 40., "I-25", "MILE HIGH"),
        (-1., 40., "AURARIA", "DOWNTOWN"),
    ] {
        let (q, _) = lane(s, z);
        for x in [-4., 4.] {
            part(m, q, E, [x, 9., 0.], [0.16, 4., 0.16], 0x8996aa);
        }
        part(m, q, E, [0., 11., 0.], [8.2, 0.16, 0.16], 0x8996aa);
        part(m, q, E, [0., 10.7, 0.16], [5.8, 2.5, 0.12], 0x1d6b4c);
        for (y, t) in [(11.3, a), (10.12, b)] {
            say(m, q, E, [0., y, 0.26], t, 0.076, 0xe8f0ea);
        }
    }
    for x in [-46., 46.] {
        part(
            m,
            V(x, -42.86),
            E,
            [0., 10.6, 0.],
            [8., 1.3, 0.12],
            0x1d6b4c,
        );
        say(
            m,
            V(x, -42.76),
            E,
            [0., 10.6, 0.],
            "COLFAX AVE",
            0.1,
            0xe8f0ea,
        );
    }
    wolf::cutaway(m, start);
}
/// Painted walls in the underpasses, a different picture for each world.
fn mural(m: &mut Mesh, p: V, r: V, w: usize) {
    let (f, long, q) = if r.0 < r.1 {
        (W, r.1 * 2., p - V(r.0, 0.))
    } else {
        (E, r.0 * 2., p + V(0., r.1))
    };
    let deep = 1.;
    let base = [0x3c4a8a, 0x1f4c50, 0x4a2450, 0x583044][w];
    part(m, q, f, [0., 1.6, -deep / 2.], [long, 3.2, deep], base);
    part(
        m,
        q,
        f,
        [0., 3.16, -deep / 2.],
        [long + 0.1, 0.16, deep + 0.12],
        0x8d8792,
    );
    let wave = |x: f32, i: usize| {
        let u = x * [1.4, 0.9, 2.2, 1.1][w] + i as f32 * 0.8;
        match w {
            0 => (u * 0.5).sin().abs() * 0.9,
            2 => (u * 0.8).round() % 2. * 0.5,
            _ => u.sin() * 0.4 + 0.3,
        }
    };
    // Bands of color, then a big eye or moon over them.
    let n = (long / 0.25) as usize;
    for i in 0..4 {
        for j in 0..n {
            let x = (j as f32 + 0.5) * long / n as f32 - long / 2.;
            let y = 0.35 + i as f32 * 0.42 + wave(x, i);
            let k = [
                [0x8c9ae0, 0xc4ccf4, 0x7a5cc0, 0xe0a8d8],
                [0x3fae84, 0xe07898, 0x2c7c8c, 0xe8b070],
                [0xd84c94, 0xe88848, 0x5cc48c, 0x8a58d0],
                [0xe08c50, 0x7c94d0, 0xd0587c, 0xe8c898],
            ][w][i];
            part(
                m,
                q,
                f,
                [x, y, 0.03 + i as f32 * 0.012],
                [long / n as f32, 0.3, 0.03],
                k,
            );
        }
    }
    let c = |x: f32, y: f32, z: f32| pt(on(q, f, x, z), y);
    for (r, z, k) in [
        (0.86, 0.1, 0xf0e8e0),
        (0.6, 0.12, WORLDS[w]),
        (0.32, 0.14, NIGHT),
    ] {
        let a = [c(-long * 0.2, 2.1, z), c(-long * 0.2, 2.1, z + 0.01)];
        bar(m, a[0], a[1], r, r, k, 20);
    }
    for i in 0..9 {
        let x = (dice(i + w * 9) - 0.5) * long * 0.9;
        let y = 2.3 + dice(i + 40) * 0.7;
        m.glow(|m| part(m, q, f, [x, y, 0.09], [0.1, 0.12, 0.02], 0xfff0d0));
    }
}

// Things that stand in the streets.
fn wheels(m: &mut Mesh, p: V, f: V, w: f32, d: f32) {
    for s in [-1., 1.] {
        for x in [-0.34, 0.34] {
            part(
                m,
                p,
                f,
                [x * w, 0.4, s * (d / 2. - 0.1)],
                [0.8, 0.8, 0.2],
                0x16171f,
            );
            part(
                m,
                p,
                f,
                [x * w, 0.4, s * (d / 2. - 0.01)],
                [0.36, 0.36, 0.06],
                0x91959c,
            );
        }
    }
}
/// Light-rail car: white over a dark band of windows, with a stripe.
fn train(m: &mut Mesh, p: V, w: f32, d: f32, k: u32) {
    part(m, p, E, [0., 0.4, 0.], [w - 0.6, 0.6, d - 0.5], 0x23242e);
    part(m, p, E, [0., 0.95, 0.], [w, 0.7, d], 0xd9dce6);
    part(m, p, E, [0., 0.86, 0.], [w + 0.04, 0.26, d + 0.05], k);
    let start = m.0.len();
    part(m, p, E, [0., 1.8, 0.], [w - 0.1, 1.1, d - 0.06], 0x273846);
    part(m, p, E, [0., 2.55, 0.], [w, 0.6, d], 0xd9dce6);
    part(m, p, E, [0., 2.98, 0.], [w - 0.5, 0.4, d - 0.5], 0xb4bac8);
    for i in 0..=6 {
        let x = (i as f32 - 3.) * w * 0.158;
        part(m, p, E, [x, 1.8, 0.], [0.2, 1.1, d + 0.02], 0xd9dce6);
        if i < 6 && i % 2 == 0 {
            let x = x + w * 0.079;
            part(m, p, E, [x, 1.5, d / 2.], [1.3, 2., 0.08], k);
            m.glow(|m| part(m, p, E, [x, 1.8, d / 2. + 0.05], [0.9, 0.9, 0.03], 0xffd8a0));
        }
    }
    for x in [-0.3, 0.05, 0.32] {
        part(m, p, E, [x * w, 3.2, 0.], [2., 0.22, 1.3], 0x8996aa);
    }
    // Pantograph, thin enough to need no cover.
    for s in [-1., 1.] {
        let a = pt(p + V(1. + s, 0.), 3.2);
        let b = pt(p + V(1. - s * 0.5, 0.), 4.6);
        bar(m, a, b, 0.05, 0.05, 0x3c3f4c, 5);
    }
    part(m, p, E, [1., 4.65, 0.], [0.2, 0.06, 1.7], 0x3c3f4c);
    for s in [-1., 1.] {
        m.glow(|m| {
            for z in [-0.8, 0.8] {
                let k = if s > 0. { 0xfff0c8 } else { 0xff3020 };
                part(m, p, E, [s * w / 2., 1., z], [0.08, 0.2, 0.36], k);
            }
            part(m, p, E, [s * w / 2., 2.5, 0.], [0.08, 0.3, 1.3], 0xffa040);
        });
    }
    wolf::cutaway(m, start);
}
fn platform(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.58, 0.], [w, 1.16, d], 0x8d8792);
    for s in [-1., 1.] {
        part(
            m,
            p,
            E,
            [0., 1.18, s * (d / 2. - 0.16)],
            [w, 0.04, 0.3],
            0xc09840,
        );
    }
    let start = m.0.len();
    for i in 0..4 {
        let x = i as f32 * 4. - 6.;
        part(m, p, E, [x, 2.5, 0.], [0.14, 2.7, 0.14], 0x4c5068);
    }
    for i in 0..8 {
        let x = i as f32 * 1.7 - 5.95;
        let y = 3.9 + 0.22 * (i as f32 * 1.57).sin();
        part(
            m,
            p,
            E,
            [x, y, 0.],
            [1.62, 0.1, 2.2],
            [0x5a4c8c, 0x7c549c][i % 2],
        );
        m.glow(|m| part(m, p, E, [x, y, 1.12], [1.62, 0.08, 0.05], HUES[i % 6]));
    }
    board(m, p, E, [0., 3.2, 0.3], "ALL WORLDS", 0.06, 0xffc070);
    wolf::cutaway(m, start);
}
fn truck(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, name: &str, [body, trim, glow]: [u32; 3]) {
    let m = &mut m.coat();
    let q = p + V(0., d / 2.);
    wheels(m, p, E, w, d);
    part(
        m,
        p,
        E,
        [0., h * 0.55 + 0.1, 0.],
        [w, h * 0.9 - 0.2, d - 0.1],
        body,
    );
    part(m, p, E, [0., 0.75, 0.], [w + 0.04, 0.3, d - 0.02], trim);
    part(
        m,
        p,
        E,
        [0., h - 0.06, 0.],
        [w - 0.3, 0.12, d - 0.4],
        0xc4c4d0,
    );
    part(
        m,
        p,
        E,
        [-w / 2. + 0.5, h * 0.62, 0.],
        [1.02, h * 0.3, d - 0.06],
        0x273846,
    );
    m.glow(|m| {
        part(
            m,
            q,
            E,
            [0.7, h * 0.55, -0.03],
            [w * 0.52, h * 0.32, 0.08],
            0xffc880,
        )
    });
    for i in 0..3 {
        part(
            m,
            q,
            E,
            [0.1 + i as f32 * 0.7, h * 0.46, 0.03],
            [0.3, 0.4, 0.05],
            NIGHT,
        );
    }
    awning(m, q, E, 0.7, w * 0.56, h * 0.72, [trim, 0xe4dccc]);
    let size = (w - 0.8) / (name.len() as f32 * 6.);
    let start = m.0.len();
    board(m, q, E, [0., h + 0.3, -0.5], name, size, glow);
    wolf::cutaway(m, start);
}
fn pod(m: &mut Mesh, p: V, w: f32, d: f32, name: &str, k: u32) {
    let q = p + V(0., d / 2.);
    part(m, p, E, [0., 1.12, 0.], [w, 2.24, d], 0x4c4678);
    part(m, p, E, [0., 2.32, 0.], [w + 0.3, 0.16, d + 0.3], 0xcfd4ee);
    m.glow(|m| {
        part(m, q, E, [0., 1.45, 0.], [w - 0.7, 0.9, 0.06], 0xffc890);
        for z in [-1., 1.] {
            part(
                m,
                p,
                E,
                [0., 2.2, z * (d / 2. + 0.12)],
                [w + 0.3, 0.07, 0.05],
                k,
            );
        }
    });
    for i in 0..5 {
        let x = (i as f32 - 2.) * 0.62;
        part(
            m,
            q,
            E,
            [x, 1.2, 0.06],
            [0.26, 0.3 + 0.12 * (i % 3) as f32, 0.04],
            HUES[i],
        );
    }
    part(m, q, E, [0., 0.94, 0.14], [w, 0.12, 0.4], 0xcfd4ee);
    let start = m.0.len();
    board(m, q, E, [0., 2.95, -0.5], name, 0.085, k);
    wolf::cutaway(m, start);
}
/// Steel container with ribs and somebody's painting on it.
fn container(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, n: usize) {
    let q = p + V(0., d / 2.);
    let k = [0x54408c, 0x8c3c5c, 0x2c6470, 0x9c5c3c, 0x3c4c94][n % 5];
    part(m, p, E, [0., 0.4, 0.], [w - 0.1, 0.8, d - 0.16], k);
    let start = m.0.len();
    part(m, p, E, [0., h / 2., 0.], [w - 0.1, h, d - 0.16], k);
    for i in 0..(w / 0.42) as usize {
        let x = i as f32 * 0.42 - w / 2. + 0.25;
        part(m, p, E, [x, h / 2., 0.], [0.16, h - 0.3, d - 0.04], k);
    }
    for x in [-1., 1.] {
        for y in [0.1, h - 0.1] {
            part(
                m,
                p,
                E,
                [x * (w / 2. - 0.1), y, 0.],
                [0.2, 0.2, d],
                0x3a3a48,
            );
        }
        part(
            m,
            p,
            E,
            [x * (w / 2. - 0.06), h / 2., 0.],
            [0.14, h, d],
            0x3a3a48,
        );
    }
    let tones = [0xe07898, 0xe8b070, 0x7c94d0, 0x5cc48c, 0xc4a0e8];
    let c = |x: f32, y: f32, z: f32| pt(on(q, E, x, z), y);
    match n % 3 {
        0 => {
            // A pack of eyes
            for i in 0..5 {
                let (x, y) = (
                    (i as f32 - 2.) * w * 0.17,
                    h * 0.5 + 0.5 * (i as f32 * 1.9).sin(),
                );
                let r = 0.5 + 0.3 * dice(i + n);
                bar(m, c(x, y, 0.), c(x, y, 0.05), r, r, tones[(i + n) % 5], 14);
                bar(m, c(x, y, 0.), c(x, y, 0.08), r * 0.5, r * 0.5, NIGHT, 12);
            }
        }
        1 => {
            // Hills under two suns
            for i in 0..4 {
                for j in 0..16 {
                    let x = (j as f32 - 7.5) * (w - 0.6) / 16.;
                    let y = 2.1 - i as f32 * 0.5 + 0.3 * (x * 1.3 + i as f32 * 2.).sin();
                    let z = 0.03 + i as f32 * 0.02;
                    m.quad(
                        [
                            c(x - w / 32., 0.3, z),
                            c(x + w / 32., 0.3, z),
                            c(x + w / 32., y, z),
                            c(x - w / 32., y, z),
                        ],
                        tones[(i + n) % 5],
                        0.9,
                    );
                }
            }
            for (x, r) in [(-w * 0.24, 0.36), (w * 0.16, 0.22)] {
                m.glow(|m| {
                    bar(
                        m,
                        c(x, h - 0.5, 0.),
                        c(x, h - 0.5, 0.06),
                        r,
                        r,
                        0xffd0a0,
                        14,
                    )
                });
            }
        }
        _ => {
            // Zigzag, and a cat that is mostly grin
            for j in 0..12 {
                let x = (j as f32 - 5.5) * (w - 0.7) / 12.;
                for i in 0..3 {
                    let y = 0.7 + i as f32 * 0.8 + 0.3 * (j % 2) as f32;
                    part(
                        m,
                        q,
                        E,
                        [x, y, 0.03],
                        [(w - 0.7) / 12., 0.36, 0.05],
                        tones[(i + n) % 5],
                    );
                }
            }
            for s in [-1., 1.] {
                m.tri(
                    c(s * 0.34, 2.3, 0.1),
                    c(s * 0.86, 2.3, 0.1),
                    c(s * 0.74, 2.95, 0.1),
                    NIGHT,
                    1.,
                );
                m.glow(|m| {
                    bar(
                        m,
                        c(s * 0.4, 1.95, 0.12),
                        c(s * 0.4, 1.95, 0.15),
                        0.18,
                        0.18,
                        0xb0ff90,
                        10,
                    )
                });
            }
            bar(m, c(0., 1.7, 0.06), c(0., 1.7, 0.1), 1., 0.95, NIGHT, 18);
            m.glow(|m| {
                for i in 0..7 {
                    let x = (i as f32 - 3.) * 0.17;
                    part(
                        m,
                        q,
                        E,
                        [x, 1.2 + x * x * 0.7, 0.13],
                        [0.12, 0.2, 0.03],
                        0xf4e8ff,
                    );
                }
            });
        }
    }
    wolf::cutaway(m, start);
}
fn dumpster(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.76, 0.], [w, 1.4, d], 0x35584c);
    for i in 0..5 {
        let x = (i as f32 - 2.) * w * 0.22;
        part(m, p, E, [x, 0.76, 0.], [0.1, 1.2, d + 0.08], 0x2a463c);
    }
    for s in [-1., 1.] {
        part(
            m,
            p,
            E,
            [s * w * 0.25, 1.6, 0.],
            [w * 0.48, 0.16, d + 0.06],
            0x25262f,
        );
    }
}
fn barrier(m: &mut Mesh, p: V, w: f32, d: f32, k: u32) {
    let (f, long, deep) = if w > d { (E, w, d) } else { (W, d, w) };
    part(m, p, f, [0., 0.22, 0.], [long, 0.44, deep], 0x9a93a0);
    part(m, p, f, [0., 0.7, 0.], [long, 0.98, deep * 0.62], 0xb0a9b4);
    for i in 0..(long / 0.8) as usize {
        let x = i as f32 * 0.8 - long / 2. + 0.5;
        part(
            m,
            p,
            f,
            [x, 0.8, 0.],
            [0.4, 0.3, deep * 0.64],
            [k, 0xe4dfe4][i % 2],
        );
    }
    for s in [-1., 1.] {
        let q = pt(on(p, f, s * long * 0.4, 0.), 1.24);
        m.glow(|m| m.bx(q, [0.18, 0.2, 0.18], 0xff9030));
    }
}
/// Stack of lit cubes, one color for each world.
fn cubes(m: &mut Mesh, p: V, w: f32) {
    part(m, p, E, [0., 0.08, 0.], [w, 0.16, w], NIGHT);
    for i in 0..4 {
        let q = p + V(w * 0.25, w * 0.25).rot(i as f32 * PI / 2.);
        for j in 0..2 {
            let c = pt(q, 0.52 + j as f32 * 0.78);
            m.bx(c, [w * 0.47, 0.72, w * 0.47], 0x575082);
            let k = WORLDS[(i + j) % 4];
            m.glow(|m| m.bx(c, [w * 0.48, 0.12, w * 0.48], k));
        }
    }
}
/// A ringed planet over a round pool, with moons going around it in `live`.
fn planet(m: &mut Mesh, p: V, r: V) {
    part(m, p, E, [0., 0.5, 0.], [r.0 * 2., 1., r.1 * 2.], 0x6d6790);
    part(m, p, E, [0., 1.1, 0.], [r.0 * 2., 0.2, r.1 * 2.], 0xb9b6d6);
    m.drum(p, 1.16, 0.03, 3., 0x428c9c, 32);
    m.ring(p, 1.215, 3., 0.12, HUES[5], 36);
    for i in 0..24 {
        let v = V(3.5, 0.).rot(i as f32 * TAU / 24.);
        m.glow(|m| m.bx(pt(p + v, 0.6), [0.12, 0.3, 0.12], WORLDS[i % 4]));
    }
    let start = m.0.len();
    m.drum(p, 1.2, 0.9, 1.2, 0x5a5480, 20);
    let bands = [
        0x7a4a9c, 0x9c5cb0, 0xd080b8, 0xe8a890, 0xb468b0, 0x8450a8, 0x5c3c90, 0x7a4a9c,
    ];
    let at = |i: usize, j: usize| {
        let (s, t) = (i as f32 * TAU / 24.).sin_cos();
        let (w, y) = (j as f32 * PI / 8.).sin_cos();
        [p.0 + t * w * 1.6, 3.5 - y * 1.9, p.1 + s * w * 1.6]
    };
    for (j, k) in bands.into_iter().enumerate() {
        for i in 0..24 {
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                k,
                1.,
            );
        }
    }
    for (r, w, k) in [
        (2.3, 0.3, 0xd8b8f0),
        (2.75, 0.36, 0xf0c8a0),
        (3.15, 0.14, 0x9c7cd8),
    ] {
        for i in 0..40 {
            let v = |i: usize, r: f32| {
                let a = V(r, 0.).rot(i as f32 * TAU / 40.);
                pt(p + a, 3.5 + a.0 * 0.22 - a.1 * 0.12)
            };
            m.glow(|m| {
                m.quad(
                    [v(i, r), v(i + 1, r), v(i + 1, r + w), v(i, r + w)],
                    k,
                    0.62,
                )
            });
        }
    }
    wolf::cutaway(m, start);
}
fn gate(m: &mut Mesh, w: usize) {
    let g = GATES[w];
    for s in [-1., 1.] {
        part(m, g, E, [s * 3.8, 1.2, 0.], [1.2, 2.4, 1.2], 0x4b4670);
        m.glow(|m| {
            for y in [0.5, 1.2, 1.9] {
                part(m, g, E, [s * 3.8, y, 0.], [1.24, 0.12, 1.24], WORLDS[w]);
            }
        });
    }
    let start = m.0.len();
    let at = |i: usize, k: f32| {
        let (s, t) = (i as f32 * PI / 24.).sin_cos();
        [g.0 + t * 3.8 * k, 1.2 + s * 5. * k, g.1]
    };
    for i in 0..24 {
        bar(m, at(i, 1.), at(i + 1, 1.), 0.34, 0.34, 0x4b4670, 8);
        m.glow(|m| {
            bar(m, at(i, 0.89), at(i + 1, 0.89), 0.09, 0.09, WORLDS[w], 5);
            bar(m, at(i, 1.1), at(i + 1, 1.1), 0.07, 0.07, HUES[i / 4], 5);
        });
    }
    let name = [
        "CHOIR OF ICE",
        "SPORE LAGOON",
        "NEON STACKS",
        "LOST SOCK YARD",
    ][w];
    board(m, g, E, [0., 7.6, 0.], name, 0.1, WORLDS[w]);
    wolf::cutaway(m, start);
}

// Ice.
/// Rock of ice filling its footprint, with crystals growing out of it.
fn berg(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    let body = h * 0.4;
    let n = ((w * d) / 1.5).clamp(5., 14.) as usize;
    let draw = |m: &mut Mesh| {
        part(
            m,
            p,
            E,
            [0., body / 2., 0.],
            [w * 0.8, body, d * 0.8],
            0x8f9cd4,
        );
        for i in 0..n {
            let a = i as f32 * TAU / n as f32;
            let v = V(a.cos(), a.sin());
            let edge = 1. / v.0.abs().max(v.1.abs());
            let q = v * edge;
            let r = (w.min(d) * 0.26).clamp(0.45, 1.2);
            let q = p + V(q.0 * (w / 2. - r * 0.9), q.1 * (d / 2. - r * 0.9));
            let k = [0x7088ff, 0xa878ff, 0x88b4ff][i % 3];
            let tall = h * (0.62 + 0.6 * dice(i + (p.0.abs() * 3.) as usize));
            crystal(m, q, 0., v * 0.12, r, tall, k);
        }
        crystal(m, p, 0., V(0.04, 0.), w.min(d) * 0.34, h * 1.42, 0x9098ff);
    };
    if h > 3.9 {
        fade(m, p, w, d, 0x8f9cd4, draw);
    } else {
        draw(m);
    }
}
/// Pointed window of colored light on a wall facing `f`.
fn lancet(m: &mut Mesh, q: V, f: V, x: f32, y: f32, w: f32, h: f32, k: u32) {
    let p = |a: f32, b: f32, z: f32| pt(on(q, f, x + a * w, z), y + b * h);
    m.quad(
        [
            p(-0.66, -0.06, 0.05),
            p(0.66, -0.06, 0.05),
            p(0.66, 0.7, 0.05),
            p(-0.66, 0.7, 0.05),
        ],
        0xe4eaff,
        1.,
    );
    m.tri(
        p(-0.66, 0.7, 0.05),
        p(0.66, 0.7, 0.05),
        p(0., 1.12, 0.05),
        0xe4eaff,
        1.,
    );
    m.glow(|m| {
        for (i, s) in [0.55, 0.8, 1.].into_iter().enumerate() {
            let (a, b) = (i as f32 * 0.235, (i + 1) as f32 * 0.235);
            m.quad(
                [
                    p(-0.5, a, 0.08),
                    p(0.5, a, 0.08),
                    p(0.5, b, 0.08),
                    p(-0.5, b, 0.08),
                ],
                k,
                s,
            );
        }
        m.tri(
            p(-0.5, 0.705, 0.08),
            p(0.5, 0.705, 0.08),
            p(0., 1., 0.08),
            k,
            1.,
        );
    });
    for a in [-0.17, 0.17] {
        m.quad(
            [
                p(a - 0.04, 0., 0.1),
                p(a + 0.04, 0., 0.1),
                p(a + 0.04, 0.8, 0.1),
                p(a - 0.04, 0.8, 0.1),
            ],
            0xe4eaff,
            1.,
        );
    }
}
const GLASSES: [u32; 5] = [0xff58b8, 0x7c6cff, 0x58a0ff, 0xffa060, 0xb060ff];
/// One block of the nave: buttressed walls, pointed windows and a steep ice roof.
fn nave(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    fade(m, p, w, d, 0x7c88c0, |m| {
        let wall = h * 0.74;
        part(
            m,
            p,
            E,
            [0., wall / 2., 0.],
            [w - 0.5, wall, d - 0.5],
            0xaab6e4,
        );
        for (f, long, q) in [
            (E, w, p + V(0., d / 2. - 0.25)),
            (W, d, p - V(w / 2. - 0.25, 0.)),
        ] {
            let n = (long / 1.6) as usize;
            for i in 0..n {
                let x = (i as f32 + 0.5) * (long - 0.9) / n as f32 - (long - 0.9) / 2.;
                lancet(
                    m,
                    q,
                    f,
                    x,
                    1.3,
                    0.8,
                    wall - 2.1,
                    GLASSES[(i + p.1.abs() as usize) % 5],
                );
            }
            for i in 0..=n {
                let x = i as f32 * (long - 0.9) / n as f32 - (long - 0.9) / 2.;
                part(m, q, f, [x, wall / 2., 0.1], [0.3, wall, 0.3], 0xd2daf6);
                crystal(m, on(q, f, x, 0.1), wall, V(0., 0.), 0.24, 1.5, 0xa8b0ff);
            }
            part(m, q, f, [0., wall, 0.04], [long - 0.4, 0.24, 0.3], 0xe4eaff);
        }
        let c = |x: f32, y: f32, z: f32| pt(p + V(x * (w / 2. - 0.3), z * (d / 2. - 0.3)), y);
        let top = h + 0.6;
        for s in [-1., 1.] {
            m.quad(
                [
                    c(s, wall, -1.),
                    c(s, wall, 1.),
                    c(0., top, 1.),
                    c(0., top, -1.),
                ],
                0xccd6f8,
                0.95,
            );
            m.tri(c(-1., wall, s), c(1., wall, s), c(0., top, s), 0xb4c0ec, 1.);
            crystal(
                m,
                p + V(0., s * (d / 2. - 0.5)),
                top - 0.7,
                V(0., 0.),
                0.36,
                2.4,
                0xa8b0ff,
            );
        }
    });
}
/// The far end: a rose window under three spires.
fn apse(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    fade(m, p, w, d, 0x7c88c0, |m| {
        part(
            m,
            p,
            E,
            [0., h * 0.36, 0.],
            [w - 0.3, h * 0.72, d - 0.3],
            0xaab6e4,
        );
        part(m, p, E, [0., h * 0.5, 0.], [8.6, h, d - 0.1], 0xb9c4ee);
        let q = p + V(0., d / 2. - 0.05);
        let c = pt(q, h * 0.6);
        for i in 0..12 {
            let v = |a: f32, r: f32, z: f32| {
                let a = (i as f32 + a) * TAU / 12.;
                [c[0] + a.cos() * r * SLIM, c[1] + a.sin() * r, c[2] + z]
            };
            m.glow(|m| {
                let k = GLASSES[i % 5];
                m.tri(
                    v(0.5, 0.7, 0.1),
                    v(0.08, 2.1, 0.1),
                    v(0.92, 2.1, 0.1),
                    k,
                    1.,
                );
                m.tri(
                    v(0.5, 2.85, 0.1),
                    v(0.12, 2.24, 0.1),
                    v(0.88, 2.24, 0.1),
                    GLASSES[(i + 2) % 5],
                    0.8,
                );
                m.tri(
                    v(0., 0., 0.1),
                    v(0., 0.56, 0.1),
                    v(1., 0.56, 0.1),
                    0xffe0f0,
                    1.,
                );
            });
            m.quad(
                [
                    v(0., 2.95, 0.12),
                    v(1., 2.95, 0.12),
                    v(1., 3.2, 0.2),
                    v(0., 3.2, 0.2),
                ],
                0xe4eaff,
                1.,
            );
            m.quad(
                [
                    v(-0.05, 0.6, 0.12),
                    v(0.05, 0.6, 0.12),
                    v(0.05, 2.95, 0.12),
                    v(-0.05, 2.95, 0.12),
                ],
                0xe4eaff,
                1.,
            );
        }
        for s in [-1., 1.] {
            for i in 0..2 {
                let x = s * (5.2 + i as f32 * 1.6);
                lancet(m, q - V(0., 0.1), E, x, 1.4, 1., h * 0.52, GLASSES[i + 1]);
            }
            crystal(
                m,
                p + V(s * 7., 0.4),
                0.,
                V(0., 0.),
                1.05,
                h + 1.6,
                0x8890ff,
            );
            crystal(
                m,
                p + V(s * 4.3, 1.2),
                0.,
                V(0., 0.),
                0.9,
                h + 3.4,
                0x7ca0ff,
            );
            crystal(
                m,
                p + V(s * 5.6, -1.),
                h * 0.6,
                V(s * 0.1, 0.),
                0.8,
                4.4,
                0xb088ff,
            );
        }
        lancet(
            m,
            p - V(w / 2. - 0.15, 0.),
            W,
            0.,
            1.4,
            1.6,
            h * 0.5,
            GLASSES[0],
        );
        crystal(m, p, h - 0.4, V(0., 0.), 1.5, 6.4, 0x9098ff);
        for s in [-1., 1.] {
            crystal(
                m,
                p + V(s * 2.1, 0.8),
                h - 0.4,
                V(0., 0.),
                0.8,
                3.6,
                0xb088ff,
            );
        }
    });
}
/// Ribs of ice that meet over the nave.
fn ribs(m: &mut Mesh, c: V) {
    let start = m.0.len();
    for z in [-33., -28.2, -23.8, -19.] {
        let at = |s: f32, u: f32| {
            let a = u * PI / 2.4;
            pt(
                V(c.0 + s * (5.4 * a.cos() - 1.35) * 1.22, z),
                5.4 + 5.4 * a.sin(),
            )
        };
        for s in [-1., 1.] {
            let line: Vec<_> = (0..=7).map(|i| at(s, i as f32 / 7.)).collect();
            tube(m, &line, 0.3, 0.2, 0xd2daf6, 6);
        }
        crystal(m, V(c.0, z), 10.2, V(0., 0.), 0.3, 1.8, 0xb088ff);
    }
    wolf::cutaway(m, start);
}
/// Organ with pipes of light.
fn organ(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    fade(m, p, w, d, 0x7c88c0, |m| {
        part(m, p, E, [0., 0.9, 0.], [w, 1.8, d], 0x9aa6d8);
        part(
            m,
            p,
            E,
            [0., h * 0.4, -0.6],
            [w - 0.4, h * 0.8, d - 1.6],
            0x8f9cd4,
        );
        for i in 0..9 {
            let x = (i as f32 - 4.) * w * 0.105;
            let tall = h * 0.5 + 1.6 * ((i as f32 - 4.) * 0.4).cos();
            let q = p + V(x, d / 2. - 0.6);
            bar(m, pt(q, 1.8), pt(q, 1.8 + tall), 0.2, 0.2, 0xdfe6ff, 8);
            let a = pt(q + V(0., 0.18), 2.1);
            m.glow(|m| m.bx(a, [0.12, 0.4, 0.06], GLASSES[i % 5]));
        }
        part(m, p, E, [0., 1.6, d / 2.], [w * 0.8, 0.12, 0.5], 0xf0f4ff);
    });
}
fn ice(m: &mut Mesh, p: V, w: f32, d: f32, k: u8) {
    let h = roof_height(k);
    match k {
        29 => apse(m, p, w, d, h),
        28 => nave(m, p, w, d, h),
        27 if d == 6. => nave(m, p, w, d, h),
        26 if d == 5. => organ(m, p, w, d, h),
        22 => {
            // Pew
            part(m, p, E, [0., 0.4, 0.1], [w, 0.8, d - 0.2], 0xa4b0e0);
            part(
                m,
                p,
                E,
                [0., 0.62, -d / 2. + 0.15],
                [w, 1.24, 0.3],
                0xccd6f8,
            );
            for s in [-1., 1.] {
                part(m, p, E, [s * w / 2., 0.6, 0.], [0.24, 1.2, d], 0xe4eaff);
            }
        }
        23 if w == 2.4 && d == 1.6 => {
            // Font with a cold flame
            part(m, p, E, [0., 0.6, 0.], [w * 0.7, 1.2, d * 0.7], 0x9aa6d8);
            part(m, p, E, [0., 1.4, 0.], [w, 0.5, d], 0xccd6f8);
            for (i, x) in [-0.7, 0., 0.7].into_iter().enumerate() {
                crystal(
                    m,
                    p + V(x, 0.),
                    1.55,
                    V(0., 0.),
                    0.26,
                    0.9 + (i % 2) as f32 * 0.7,
                    0xff80d0,
                );
            }
        }
        _ => berg(m, p, w, d, h),
    }
}

// Neon.
/// Rooms piled up like crates, no two floors in line.
fn stack(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, n: usize) {
    fade(m, p, w, d, 0x2a2638, |m| {
        let floors = (h / 2.).round() as usize;
        let tall = h / floors as f32;
        let across = (w / 2.6).round().max(1.) as usize;
        let walls = [0x5a4668, 0x3c5262, 0x6a4450, 0x4a4a74, 0x6c5a4c, 0x3e5a50];
        part(
            m,
            p,
            E,
            [0., h / 2., 0.],
            [w - 0.5, h - 0.1, d - 0.5],
            0x2c2838,
        );
        for j in 0..floors {
            let y = (j as f32 + 0.5) * tall;
            for i in 0..across {
                let s = n * 31 + j * 7 + i;
                let b = w / across as f32;
                let x = (i as f32 + 0.5) * b - w / 2.;
                let set = 0.34 * dice(s);
                let k = walls[(s * 5 + j) % 6];
                part(
                    m,
                    p,
                    E,
                    [x, y, -set / 2.],
                    [b - 0.08, tall - 0.08, d - set],
                    k,
                );
                let q = p + V(x, d / 2. - set);
                let glow = [0xffb060, 0xff70b0, 0x9c80ff, 0x70e0a0][s % 4];
                if j == 0 {
                    m.glow(|m| part(m, q, E, [0., 0.95, 0.02], [b - 0.6, 1.3, 0.06], glow));
                    awning(
                        m,
                        q,
                        E,
                        0.,
                        b - 0.2,
                        1.7,
                        [[0x8c3050, 0x30506c, 0x6c4c8c][s % 3], 0x2c2838],
                    );
                } else if s % 3 == 0 {
                    // Balcony with plants and washing
                    part(m, q, E, [0., -0.86 + y, 0.3], [b - 0.3, 0.1, 0.7], 0x4c4860);
                    part(
                        m,
                        q,
                        E,
                        [0., -0.5 + y, 0.62],
                        [b - 0.3, 0.06, 0.05],
                        0x8996aa,
                    );
                    m.glow(|m| part(m, q, E, [0.3, y, 0.02], [0.8, 1.2, 0.05], glow));
                    for v in 0..3 {
                        part(
                            m,
                            q,
                            E,
                            [v as f32 * 0.5 - 0.7, y - 0.65, 0.5],
                            [0.3, 0.36, 0.26],
                            0x3f7a54,
                        );
                    }
                } else {
                    m.glow(|m| {
                        for v in [-0.27, 0.27] {
                            part(m, q, E, [v * b, y + 0.1, 0.02], [b * 0.34, 0.8, 0.05], glow)
                        }
                    });
                    part(m, q, E, [0., y - 0.5, 0.16], [0.8, 0.44, 0.34], 0x9ca9bb);
                }
            }
            // The west side, which the camera sees too.
            let q = p - V(w / 2., 0.);
            for i in 0..(d / 1.5) as usize {
                let s = n * 17 + j * 5 + i;
                let x = (i as f32 + 0.5) * 1.5 - (d / 1.5).floor() * 0.75;
                if s % 3 == 0 {
                    part(m, q, W, [x, y, 0.12], [0.8, 0.5, 0.34], 0x9ca9bb);
                } else {
                    let k = [0xffb060, 0x9c80ff, 0xff70b0][s % 3];
                    m.glow(|m| part(m, q, W, [x, y + 0.1, 0.04], [0.8, 0.8, 0.05], k));
                    part(m, q, W, [x, y + 0.1, 0.08], [0.06, 0.8, 0.05], NIGHT);
                }
            }
            part(
                m,
                q,
                W,
                [0., y - tall / 2., 0.06],
                [d - 0.1, 0.14, 0.16],
                HUES[(n + j) % 6],
            );
        }
        // Roof: tank, pipes and aerials.
        part(m, p, E, [0., h, 0.], [w - 0.2, 0.12, d - 0.2], 0x383448);
        let q = p + V(w * 0.2, -d * 0.18);
        m.drum(q, h, 1.5, 0.8, 0x6c5a4c, 14);
        m.drum(q, h + 1.5, 0.12, 0.9, 0x45394a, 14);
        part(
            m,
            p,
            E,
            [-w * 0.22, h + 0.4, d * 0.2],
            [1.4, 0.8, 1.1],
            0x8996aa,
        );
        for i in 0..3 {
            let a = p + V(-w * 0.35 + i as f32 * 0.5, -d * 0.3);
            bar(
                m,
                pt(a, h),
                pt(a, h + 1.6 + i as f32 * 0.7),
                0.04,
                0.03,
                0x8996aa,
                4,
            );
            m.glow(|m| ball(m, pt(a, h + 1.6 + i as f32 * 0.7), 0.1, 0xff4040));
        }
    });
}
/// Sign that hangs out from a wall, with letters no one on Earth can read.
fn blade(m: &mut Mesh, q: V, y: f32, n: usize, k: u32) {
    let tall = n as f32 * 0.9 + 0.3;
    part(m, q, E, [0., y, 0.], [1.1, tall, 0.24], NIGHT);
    neon_box(m, q, E, [0., y, 0.16], 1.04, tall - 0.06, k);
    m.glow(|m| {
        for i in 0..n {
            let c = y + tall / 2. - 0.6 - i as f32 * 0.9;
            let bits = 1 + (dice(i + (q.0 * 7.) as usize) * 62.) as usize;
            for (b, (x, dy, w, h)) in [
                (0., 0.27, 0.62, 0.1),
                (0., 0., 0.62, 0.1),
                (0., -0.27, 0.62, 0.1),
                (-0.26, 0.13, 0.1, 0.3),
                (0.26, -0.13, 0.1, 0.3),
                (0., 0.13, 0.1, 0.3),
            ]
            .into_iter()
            .enumerate()
            {
                if bits >> b & 1 == 1 || b == i % 3 {
                    part(m, q, E, [x, c + dy, 0.15], [w, h, 0.04], k);
                }
            }
        }
    });
}
fn neon_shop(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, name: &str, k: u32) {
    let q = p + V(0., d / 2.);
    let draw = |m: &mut Mesh| {
        part(m, p, E, [0., h / 2., 0.], [w, h, d], 0x4a3c5c);
        part(m, p, E, [0., h, 0.], [w + 0.1, 0.16, d + 0.1], 0x2c2838);
        front(m, q, E, w - 0.4, 0, 0x2c2838, 0xd87898);
        part(m, p, E, [w * 0.2, h + 0.4, -0.2], [1.3, 0.8, 1.], 0x8996aa);
        board(
            m,
            q,
            E,
            [0., h + 0.7, -0.5],
            name,
            (w - 0.5) / name.len() as f32 / 6.,
            k,
        );
        let s = p - V(w / 2., 0.);
        neon_box(m, s, W, [0., h * 0.55, 0.1], d - 0.8, h * 0.6, k);
        neon(
            m,
            s,
            W,
            0.12,
            &[
                (-d * 0.3, h * 0.4),
                (-d * 0.1, h * 0.7),
                (d * 0.1, h * 0.4),
                (d * 0.3, h * 0.7),
            ],
            HUES[1],
        );
    };
    if h > 3. {
        fade(m, p, w, d, 0x2a2638, draw);
    } else {
        draw(m);
    }
}
/// Hotel for people who only need a drawer.
fn capsules(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    fade(m, p, w, d, 0x2a2638, |m| {
        part(m, p, E, [0., h / 2., 0.], [w - 0.2, h, d - 0.2], 0xa8a4bc);
        for (f, long, q) in [
            (E, w, p + V(0., d / 2. - 0.1)),
            (W, d, p - V(w / 2. - 0.1, 0.)),
        ] {
            let n = (long / 1.6) as usize;
            for j in 0..3 {
                for i in 0..n {
                    let x = (i as f32 + 0.5) * long / n as f32 - long / 2.;
                    let c = pt(on(q, f, x, 0.), 1.15 + j as f32 * 1.75);
                    let o = out(f) * 0.14;
                    let c2 = plus(c, pt(o, 0.));
                    bar(m, c, c2, 0.72, 0.66, 0x5c5878, 16);
                    let k = [0xffb868, 0x8c9cff, 0xff78b8, 0x4a4468][(i * 3 + j * 5) % 4];
                    m.glow(|m| bar(m, c, plus(c2, pt(out(f) * 0.03, 0.)), 0.5, 0.5, k, 14));
                }
            }
        }
        part(m, p, E, [0., h + 0.05, 0.], [w, 0.2, d], 0x5c5878);
        board(
            m,
            p + V(0., d / 2.),
            E,
            [0., h + 0.8, -0.4],
            "DRAWERS",
            0.1,
            0xffb060,
        );
    });
}
fn hovercar(m: &mut Mesh, p: V, w: f32, d: f32, k: u32) {
    let (f, l, b) = if w > d { (E, w, d) } else { (W, d, w) };
    m.glow(|m| part(m, p, f, [0., 0.06, 0.], [l - 0.4, 0.06, b - 0.3], 0xa040ff));
    part(m, p, f, [0., 0.6, 0.], [l, 0.7, b], k);
    part(m, p, f, [-0.3, 1.2, 0.], [l * 0.5, 0.7, b * 0.8], 0x273846);
    part(m, p, f, [-0.3, 1.6, 0.], [l * 0.42, 0.16, b * 0.74], k);
    for s in [-1., 1.] {
        part(
            m,
            p,
            f,
            [-l * 0.36, 1.1, s * b * 0.4],
            [l * 0.24, 0.5, 0.14],
            k,
        );
        m.glow(|m| {
            part(
                m,
                p,
                f,
                [l / 2., 0.66, s * b * 0.3],
                [0.06, 0.16, 0.5],
                0xfff0d0,
            );
            part(
                m,
                p,
                f,
                [-l / 2., 0.66, s * b * 0.3],
                [0.06, 0.16, 0.5],
                0xff3040,
            );
        });
    }
}
fn crates(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, n: usize) {
    let (a, b) = ((w / 1.1).round(), (d / 1.1).round());
    let rows = (h / 0.85).round();
    for i in 0..a as usize {
        for j in 0..b as usize {
            for l in 0..rows as usize {
                let s = i * 5 + j * 3 + l * 7 + n;
                let c = V(
                    (i as f32 + 0.5) * w / a - w / 2.,
                    (j as f32 + 0.5) * d / b - d / 2.,
                );
                let y = (l as f32 + 0.5) * h / rows;
                let k = [0x5c4a7c, 0x7c4454, 0x3c5c6c, 0x6c6048][s % 4];
                part(
                    m,
                    p + c,
                    E,
                    [0., y, 0.],
                    [w / a - 0.05, h / rows - 0.04, d / b - 0.05],
                    k,
                );
                if s % 3 == 0 {
                    m.glow(|m| {
                        part(
                            m,
                            p + c,
                            E,
                            [0., y, d / b / 2.],
                            [0.5, 0.1, 0.03],
                            HUES[s % 6],
                        )
                    });
                }
            }
        }
    }
}
fn neon_city(m: &mut Mesh, p: V, w: f32, d: f32, k: u8) {
    let h = roof_height(k);
    let n = (p.0 * 0.7 + p.1.abs()) as usize;
    match k {
        29 => {
            stack(m, p, w, d, h, 3);
            let start = m.0.len();
            let q = p + V(0., d / 2. + 0.1);
            part(m, q, E, [0., 6.7, 0.], [7.4, 3.8, 0.3], NIGHT);
            neon_box(m, q, E, [0., 6.7, 0.2], 7.3, 3.7, 0xff50a8);
            board(m, q, E, [0., 11.2, -0.6], "OPEN TIL NEVER", 0.13, 0xff60b0);
            for (x, k) in [(-6.6, HUES[1]), (5.4, 0x60ff90)] {
                blade(m, q + V(x, 0.5), 6.4, 5, k);
            }
            wolf::cutaway(m, start);
        }
        27 | 28 if d == 6. => {
            stack(m, p, w, d, h, n);
            let start = m.0.len();
            let inner = if p.0 < 50. { 1.7 } else { -1.7 };
            blade(
                m,
                p + V(inner, d / 2. + 0.5),
                h * 0.62,
                3,
                [HUES[0], 0x60ff90, HUES[1], HUES[5]][n % 4],
            );
            wolf::cutaway(m, start);
        }
        27 => capsules(m, p, w, d, h),
        26 if d == 5. => neon_shop(m, p, w, d, h, "ARCADE", 0x60ff90),
        26 => neon_shop(m, p, w, d, h, "KARAOKE", 0xff60b0),
        25 => {
            // Charging mast
            fade(m, p, w, d, 0x2a2638, |m| {
                part(m, p, E, [0., 1.6, 0.], [w - 0.3, 3.2, d - 0.3], 0x4a4a74);
                for i in 0..5 {
                    m.glow(|m| {
                        part(
                            m,
                            p,
                            E,
                            [0., 0.6 + i as f32 * 0.56, 0.],
                            [w - 0.24, 0.14, d - 0.24],
                            HUES[i],
                        )
                    });
                }
                for i in 0..4 {
                    let r = 1.1 - i as f32 * 0.2;
                    m.drum(p, 3.2 + i as f32 * 0.6, 0.2, r, 0x8996aa, 14);
                }
                bar(m, pt(p, 3.2), pt(p, 6.4), 0.12, 0.05, 0x8996aa, 6);
                m.glow(|m| ball(m, pt(p, 6.4), 0.24, 0xff50a8));
            })
        }
        24 if w == 5. => neon_shop(m, p, w, d, h, "NOODLES", 0xffa040),
        24 => {
            // Vending machines back to back
            for i in 0..4 {
                let q = p + V(w * 0.25, d * 0.25).rot(i as f32 * PI / 2.);
                let k = [0x8c3050, 0x30506c, 0x6c4c8c, 0x3e6a50][i];
                part(m, q, E, [0., 1.2, 0.], [w * 0.47, 2.4, d * 0.47], k);
                m.glow(|m| {
                    part(
                        m,
                        q,
                        E,
                        [0., 1.5, d * 0.24],
                        [w * 0.36, 1.3, 0.04],
                        GLASSES[i],
                    );
                    part(
                        m,
                        q,
                        W,
                        [0., 1.5, w * 0.24],
                        [w * 0.36, 1.3, 0.04],
                        GLASSES[i + 1],
                    );
                });
                for j in 0..3 {
                    part(
                        m,
                        q,
                        E,
                        [0., 1.1 + j as f32 * 0.4, d * 0.25],
                        [w * 0.36, 0.06, 0.05],
                        NIGHT,
                    );
                }
            }
        }
        23 if w == 4. => hovercar(m, p, w, d, 0x8c3c74),
        23 if d == 4. => hovercar(m, p, w, d, 0x4c7c6c),
        23 => {
            // Noodle cart with a lantern
            part(m, p, E, [0., 0.7, 0.], [w, 1., d], 0x8c3c40);
            wheels(m, p, E, w, d);
            part(m, p, E, [0., 1.24, 0.], [w, 0.1, d], 0xccb088);
            for s in [-1., 1.] {
                part(
                    m,
                    p,
                    E,
                    [s * w * 0.45, 1.7, 0.],
                    [0.08, 1.2, 0.08],
                    0x6a4e39,
                );
                m.glow(|m| ball(m, pt(p + V(s * w * 0.45, 0.7), 1.9), 0.24, 0xff5030));
            }
            awning(m, p - V(0., 0.5), E, 0., w + 0.2, 2.1, [0x8c3050, 0xe4dccc]);
        }
        _ => crates(m, p, w, d, h, n),
    }
}
/// Lanterns and power lines over the alley.
fn alley(m: &mut Mesh, x: f32) {
    let start = m.0.len();
    for (i, z) in [-32.6, -29.6, -26., -22.6, -19.4].into_iter().enumerate() {
        let sag = |u: f32| {
            pt(
                V(x - 5. + u * 10., z + (i % 2) as f32 * u * 1.4),
                5.6 + (i % 3) as f32 * 0.4 - 1.2 * (1. - (2. * u - 1.).powi(2)),
            )
        };
        for j in 0..10 {
            let (a, b) = (sag(j as f32 / 10.), sag((j + 1) as f32 / 10.));
            bar(m, a, b, 0.03, 0.03, 0x1c1a26, 4);
            if j % 2 == 1 {
                let c = plus(a, [0., -0.3, 0.]);
                m.glow(|m| ball(m, c, 0.26, [0xff5040, 0xffa040, 0xff60b0][(i + j) % 3]));
            }
        }
    }
    wolf::cutaway(m, start);
}

// Spores.
const CAPS: [u32; 3] = [0xb8543c, 0x6c44b4, 0xb03c8c];
fn mushroom(m: &mut Mesh, q: V, y: f32, r: f32, h: f32, stem: f32, k: u32) {
    let foot = pt(q, y);
    let neck = pt(q + V(0.06 * h, 0.), y + h * 0.72);
    tube(
        m,
        &[foot, pt(q, y + h * 0.3), neck],
        stem,
        stem * 0.62,
        0xd8c4c0,
        12,
    );
    let base = [neck[0], y + h * 0.66, neck[2]];
    let c = V(neck[0], neck[2]);
    // Lit gills under the rim, then the cap and its spots.
    for i in 0..20 {
        let v = |i: usize, r: f32| c + V(r, 0.).rot(i as f32 * TAU / 20.);
        m.glow(|m| {
            m.quad(
                [
                    pt(v(i, r), base[1]),
                    pt(v(i + 1, r), base[1]),
                    pt(v(i + 1, r * 1.03), base[1] + h * 0.05),
                    pt(v(i, r * 1.03), base[1] + h * 0.05),
                ],
                0x70ffc0,
                0.7,
            )
        });
    }
    let base = [base[0], base[1] + h * 0.05, base[2]];
    dome(m, base, V(r, r), h * 0.32, k, 22);
    if k == CAPS[0] {
        // Glowing veins instead of spots.
        for i in 0..12 {
            let v = V(1., 0.).rot(i as f32 * TAU / 12.);
            for j in 0..5 {
                let at = |j: usize, w: f32| {
                    let (y, u) = (0.25 + j as f32 * 0.22).sin_cos();
                    let q = V(base[0], base[2]) + v * (r * u * 1.01) + out(v) * w;
                    pt(q, base[1] + h * 0.325 * y)
                };
                let w = 0.03 * r * (1.2 - j as f32 * 0.2);
                m.glow(|m| {
                    m.quad(
                        [at(j, w), at(j, -w), at(j + 1, -w * 0.7), at(j + 1, w * 0.7)],
                        0xffb060,
                        0.9,
                    )
                });
            }
        }
        return;
    }
    for i in 0..11 {
        let a = i as f32 * 2.4;
        let u = 0.15 + 0.75 * dice(i + (r * 9.) as usize);
        let v = V(a.cos(), a.sin()) * (r * u);
        let up = h * 0.32 * (1. - u * u).sqrt();
        let size = r * (0.08 + 0.09 * dice(i + 31));
        let at = [base[0] + v.0, base[1] + up - size * 0.3, base[2] + v.1];
        m.glow(|m| {
            dome(
                m,
                at,
                V(size, size),
                size * 0.6,
                [0xffe0b0, 0x9cffd0][i % 2],
                8,
            )
        });
    }
}
/// Branching coral.
fn coral(m: &mut Mesh, q: V, y: f32, h: f32, k: u32, n: usize) {
    for i in 0..n {
        let v = V(1., 0.).rot(i as f32 * TAU / n as f32 + q.0);
        let at = |r: f32, u: f32| pt(q + v * (r * h * SLIM), y + u * h);
        tube(
            m,
            &[at(0., 0.), at(0.16, 0.4), at(0.24, 0.72)],
            h * 0.07,
            h * 0.05,
            k,
            6,
        );
        for s in [-0.7, 0.7] {
            let tip = pt(
                q + (v * 0.24 + v.rot(s) * 0.2) * (h * SLIM),
                y + h * (0.94 + 0.08 * s),
            );
            bar(m, at(0.24, 0.7), tip, h * 0.05, h * 0.035, k, 6);
            m.glow(|m| ball(m, tip, h * 0.05, 0xffb0d0));
        }
    }
}
/// Rock with sponges, corals and anemones all over it.
fn reef(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, n: usize) {
    let draw = |m: &mut Mesh| {
        part(
            m,
            p,
            E,
            [0., h * 0.3, 0.],
            [w * 0.88, h * 0.6, d * 0.84],
            0x7c5a80,
        );
        let lumps = (w * d / 1.7).clamp(4., 20.) as usize;
        for i in 0..lumps {
            let s = n * 13 + i;
            let r = (d * 0.34).min(1.7) * (0.8 + 0.4 * dice(s));
            let q = p + V(
                (w / 2. - r) * (2. * (i as f32 + 0.5) / lumps as f32 - 1.),
                (d / 2. - r) * if i % 2 == 0 { 1. } else { -1. } * 0.8,
            );
            let k = [0xb84c7c, 0x7450a4, 0xc8785c, 0x388c84, 0xa85c98][s % 5];
            let base = h * 0.45 * dice(s + 3);
            dome(m, pt(q, base), V(r, r), h * 0.86 - base, k, 14);
            let top = h * 0.8;
            match s % 3 {
                0 => coral(m, q, top, h * 0.42 + 0.5, 0xe8788c, 5),
                1 => {
                    for j in 0..4 {
                        let c = q + V(r * 0.45, 0.).rot(j as f32 * 1.7);
                        let t = pt(c, top + 0.5 + 0.35 * j as f32);
                        bar(m, pt(c, top - 0.4), t, 0.17, 0.26, 0xd8a058, 9);
                        m.glow(|m| bar(m, t, plus(t, [0., 0.02, 0.]), 0.19, 0.19, 0xffc060, 9));
                    }
                }
                _ => {
                    for j in 0..9 {
                        let v = V(1., 0.).rot(j as f32 * 0.7);
                        let a = pt(q + v * 0.2, top);
                        let b = pt(q + v * 0.62, top + 0.62);
                        bar(m, a, b, 0.08, 0.05, 0x60c89c, 5);
                        m.glow(|m| ball(m, b, 0.09, 0x9cffd0));
                    }
                }
            }
        }
    };
    if h > 3. {
        fade(m, p, w * 0.96, d * 0.9, 0x6a4c74, draw);
    } else {
        draw(m);
    }
}
/// A sea slug the size of a bus, asleep.
fn slug(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    part(m, p, E, [0., 0.3, 0.], [w * 0.96, 0.6, d], 0x8c3c74);
    let start = m.0.len();
    for i in 0..9 {
        let u = i as f32 / 4. - 1.;
        let fat = (1. - u * u * 0.5).sqrt();
        let c = pt(p + V(u * (w / 2. - 1.2), 0.), 0.4);
        dome(
            m,
            c,
            V(1.3, d / 2. * fat),
            (h - 0.6) * fat,
            [0xc05c98, 0xa84c90][i % 2],
            18,
        );
        let top = 0.3 + (h - 0.6) * fat;
        for s in [-1., 1.] {
            // Frill and feathers.
            let e = |x: f32, z: f32, y: f32| pt(p + V(u * (w / 2. - 1.2) + x, s * z), y);
            let z = d / 2. * fat;
            m.glow(|m| {
                m.tri(
                    e(-0.7, z, 0.62),
                    e(0.7, z, 0.62),
                    e(0., z + 0.24, 0.2),
                    0xffa050,
                    0.9,
                );
                ball(m, e(0., z * 0.72, top * 0.72 + 0.2), 0.16, 0x9cffd0);
            });
            if i > 4 {
                let a = e(0., 0.3, top - 0.1);
                bar(m, a, e(0.3, 0.75, top + 0.8), 0.13, 0.05, 0xe8a05c, 6);
            }
        }
    }
    for s in [-1., 1.] {
        let q = p + V(-w / 2. + 1.1, s * 0.5);
        let tip = pt(q + V(-0.4, s * 0.3), h + 0.7);
        tube(m, &[pt(q, h - 1.2), pt(q, h), tip], 0.2, 0.1, 0xe8a05c, 8);
        m.glow(|m| ball(m, tip, 0.22, 0xffe080));
        // Closed eyes.
        let e = q + V(-0.75, s * 0.2);
        part(m, e, W, [0., 1.5, 0.], [0.5, 0.08, 0.2], NIGHT);
    }
    wolf::cutaway(m, start);
}
fn clam(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.22, 0.], [w * 0.9, 0.44, d * 0.9], 0x5a4468);
    for i in 0..9 {
        let a = i as f32 * PI / 8.;
        let edge = |r: f32, y: f32| {
            pt(
                p + V(-a.cos() * w / 2. * r, a.sin() * d * 0.75 * r - d * 0.25),
                y,
            )
        };
        bar(m, edge(0.1, 0.4), edge(1., 0.7), 0.16, 0.3, 0xb48cc8, 7);
        let lid = |r: f32, y: f32| {
            pt(
                p + V(-a.cos() * w / 2. * r, -d * 0.36 + a.sin() * d * 0.1 * r),
                y,
            )
        };
        bar(
            m,
            lid(0.1, 0.5),
            lid(0.98, 0.7 + a.sin()),
            0.16,
            0.28,
            0xd0a8dc,
            7,
        );
    }
    m.glow(|m| ball(m, pt(p + V(0., 0.1), 0.95), 0.42, 0xfff0e0));
}
fn swamp(m: &mut Mesh, p: V, w: f32, d: f32, k: u8) {
    let h = roof_height(k);
    let n = (p.0.abs() + p.1) as usize;
    match k {
        27 if w == 3. => {
            let cap = CAPS[(p.0.abs() / 13.) as usize % 3];
            fade(m, p, w - 0.3, d - 0.3, 0x4a5c4c, |m| {
                m.drum(p, 0., 1.3, 1.5, 0xb8a49c, 18);
                mushroom(m, p, 0.8, 5. - (n % 3) as f32 * 0.4, 8.4, 1.4, cap);
            });
            for i in 0..5 {
                let v = V(1.75, 0.).rot(i as f32 * 1.3 + p.0);
                mushroom(m, p + v, 0., 0.3, 0.6 + 0.12 * i as f32, 0.09, 0xd8784c);
            }
        }
        25 if w == 11. => slug(m, p, w, d, h),
        23 => clam(m, p, w, d),
        22 | 26 | 27 => reef(m, p, w, d, h, n),
        _ => {
            part(m, p, E, [0., 0.5, 0.], [w, 1., d], 0x4a5c4c);
            for i in 0..5 {
                let v = V(w * 0.3, d * 0.3);
                let a = V(1., 0.).rot(i as f32 * TAU / 5.);
                let cap = [0xc8643c, 0xb03c8c, 0x388c84][i % 3];
                mushroom(
                    m,
                    p + V(a.0 * v.0, a.1 * v.1),
                    0.8,
                    0.62,
                    1.1 + 0.2 * (i % 3) as f32,
                    0.17,
                    cap,
                );
            }
            mushroom(m, p, 0.8, 0.9, 1.65, 0.26, 0x7c4cc0);
        }
    }
}
/// Pools of light between the mushrooms.
const POOLS: [(f32, f32, f32, f32); 5] = [
    (-51.4, 34.4, 3.6, 1.9),
    (-66.4, 28.4, 3., 2.),
    (-41., 32., 2., 3.),
    (-56.4, 44.4, 1.7, 2.2),
    (-72.6, 41., 2., 3.2),
];
fn lagoon(m: &mut Mesh) {
    for (i, (x, z, a, b)) in POOLS.into_iter().enumerate() {
        let c = V(x, z);
        blob(m, c, 0.044, V(a + 0.35, b + 0.35), 0x50ffb0, 0.5);
        blob(m, c, 0.05, V(a + 0.22, b + 0.22), 0x2c5a50, 1.);
        blob(m, c, 0.056, V(a, b), 0x428c9c, 1.);
        for j in 0..5 {
            let q = c + V(a * 0.62 * dice(i + j), 0.).rot(j as f32 * 1.6);
            m.drum(q, 0.06, 0.02, 0.3 + 0.2 * dice(j), 0x4c8c5c, 10);
            m.glow(|m| ball(m, pt(q, 0.16), 0.1, [0xff70c0, 0xffd080][j % 2]));
        }
    }
    // Ferns and stalks without cover.
    for i in 0..70 {
        let q = HEARTS[1] + V((dice(i + 300) - 0.5) * 40., (dice(i + 400) - 0.5) * 27.);
        let k = [0x3c9c74, 0x7c4cc0, 0xc85c8c][i % 3];
        m.rigid(pt(q, 0.), |m| {
            for j in 0..5 {
                let v = V(0.34, 0.).rot(j as f32 * 1.26 + i as f32);
                let tip = pt(q + v, 0.4 + 0.3 * dice(i + j));
                bar(m, pt(q, 0.), tip, 0.05, 0.02, k, 4);
                if i % 2 == 0 {
                    m.glow(|m| bulb(m, tip, 0.06, 0x9cffd0));
                }
            }
        });
    }
}

// Suds.
fn washer(m: &mut Mesh, p: V, y: f32, w: f32, h: f32, d: f32, n: usize) {
    let k = [0xc8ccd8, 0xb8a8c4, 0x98b4c0, 0xc8a89c][n % 4];
    part(
        m,
        p,
        E,
        [0., y + h / 2., 0.],
        [w - 0.06, h - 0.05, d - 0.06],
        k,
    );
    for (f, o, s) in [(E, d / 2., w), (W, w / 2., d)] {
        let q = p + out(f) * (o - 0.03);
        part(
            m,
            q,
            f,
            [0., y + h * 0.88, 0.02],
            [s * 0.86, h * 0.16, 0.05],
            0x4c5068,
        );
        m.glow(|m| {
            part(
                m,
                q,
                f,
                [s * 0.28, y + h * 0.88, 0.05],
                [0.14, 0.1, 0.03],
                [0xff4040, 0x60ff80][n % 2],
            )
        });
        let c = pt(q, y + h * 0.44);
        let o = |z: f32| plus(c, pt(out(f) * z, 0.));
        bar(m, c, o(0.08), h * 0.34, h * 0.32, 0x7c8094, 16);
        let lit = [0xffa868, 0x7c98ff, 0xff78b8, 0x2c3450][(n * 3 + 1) % 4];
        m.glow(|m| bar(m, c, o(0.1), h * 0.25, h * 0.25, lit, 14));
    }
}
/// Bus that drove here from another galaxy. `h` is its roof.
fn bus(m: &mut Mesh, p: V, y: f32, w: f32, d: f32, k: [u32; 3], n: usize) {
    let m = &mut m.coat();
    part(m, p, E, [0., y + 0.95, 0.], [w, 1.2, d], k[0]);
    for x in [-0.33, 0.3] {
        for s in [-1., 1.] {
            let a = pt(p + V(x * w, s * (d / 2. - 0.15)), y + 0.5);
            let b = plus(a, [0., 0., s * 0.18]);
            bar(m, a, b, 0.5, 0.5, 0x181820, 14);
            bar(m, a, plus(b, [0., 0., s * 0.02]), 0.24, 0.24, 0x91959c, 10);
        }
    }
    part(
        m,
        p,
        E,
        [0., y + 1.95, 0.],
        [w - 0.1, 0.9, d - 0.08],
        0x273846,
    );
    part(m, p, E, [0., y + 2.75, 0.], [w, 0.8, d], k[1]);
    part(m, p, E, [0., y + 1.42, 0.], [w + 0.04, 0.2, d + 0.05], k[2]);
    for i in 0..=8 {
        let x = (i as f32 - 4.) * w * 0.122;
        part(m, p, E, [x, y + 1.95, 0.], [0.16, 0.9, d], k[1]);
        if i < 8 && (i + n) % 3 != 0 {
            let q = p + V(x + w * 0.061, d / 2.);
            m.glow(|m| {
                part(
                    m,
                    q,
                    E,
                    [0., y + 1.95, -0.02],
                    [w * 0.09, 0.7, 0.06],
                    [0xffb070, 0xb080ff][i % 2],
                )
            });
        }
    }
    // Painted stars and a comet along the side.
    for i in 0..26 {
        let s = i + n * 26;
        let q = p + V((dice(s) - 0.5) * w * 0.94, d / 2. + 0.01);
        let r = 0.05 + 0.08 * dice(s + 5);
        m.glow(|m| {
            part(
                m,
                q,
                E,
                [0., y + 0.5 + dice(s + 9) * 0.8, 0.02],
                [r, r, 0.03],
                [0xfff0d0, 0xff9cd0, 0xa8b4ff][i % 3],
            )
        });
        let q = p + V(
            (dice(s + 60) - 0.5) * w * 0.9,
            (dice(s + 70) - 0.5) * d * 0.8,
        );
        m.glow(|m| {
            m.bx(
                pt(q, y + 3.17),
                [r * 1.6, 0.03, r * 1.6],
                [0xfff0d0, 0xff9cd0, 0xa8b4ff][i % 3],
            )
        });
    }
    for (i, r) in [0.95, 0.62, 0.3].into_iter().enumerate() {
        m.drum(
            p + V(w * 0.2, 0.),
            y + 3.15,
            0.02 + i as f32 * 0.015,
            r,
            [k[2], 0xe8a890, NIGHT][i],
            20,
        );
    }
    for s in [-1., 1.] {
        m.glow(|m| {
            part(
                m,
                p,
                E,
                [-w / 2., y + 0.8, s * 0.9],
                [0.06, 0.26, 0.4],
                0xfff0c8,
            );
            part(
                m,
                p,
                E,
                [w / 2., y + 0.8, s * 0.9],
                [0.06, 0.26, 0.4],
                0xff3020,
            );
        });
    }
    part(
        m,
        p,
        E,
        [-w / 2., y + 2., 0.],
        [0.08, 0.9, d - 0.5],
        0x273846,
    );
}
fn laundromat(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    fade(m, p, w, d, 0x4a3a50, |m| {
        let q = p + V(0., d / 2.);
        shell(m, q, E, [w, h - 0.2, d], 0x7c98a8, 0xd87c5c);
        m.glow(|m| part(m, q, E, [0., 1.7, 0.], [w - 1., 2.4, 0.08], 0xc89868));
        for i in 0..8 {
            let c = q + V((i as f32 - 3.5) * 1.45, -0.5);
            washer(m, c, 0.5, 1.2, 1.5, 1.1, i);
        }
        for i in 0..=5 {
            part(
                m,
                q,
                E,
                [(i as f32 - 2.5) * (w - 1.) / 5., 1.7, 0.1],
                [0.12, 2.6, 0.12],
                0xd87c5c,
            );
        }
        part(m, q, E, [0., 3.1, 0.3], [w - 0.4, 0.2, 0.9], 0xd87c5c);
        board(m, q, E, [0., 5.3, -0.4], "WARP WASH", 0.17, 0xffa850);
        // A sock as big as a boat on the roof.
        let s = |x: f32, y: f32| pt(p + V(x + 3.6, -1.), h + y);
        tube(
            m,
            &[s(0., 3.6), s(0., 1.4), s(0.3, 0.8), s(1.7, 0.6)],
            0.62,
            0.52,
            0xd85878,
            12,
        );
        ball(m, s(1.8, 0.62), 0.6, 0xe8dcc8);
        ball(m, s(0.1, 0.8), 0.68, 0xe8dcc8);
        bar(m, s(0., 3.), s(0., 3.9), 0.7, 0.7, 0xe8dcc8, 12);
    });
}
fn laundry(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    part(m, p, E, [0., 0.3, 0.], [w, 0.6, d], 0x8c6c50);
    part(m, p, E, [0., 0.6, 0.], [w * 0.9, 1.1, d * 0.84], 0x7c5c74);
    for i in 0..14 {
        let q = p + V(
            (dice(i + 500) - 0.5) * w * 0.7,
            (dice(i + 520) - 0.5) * d * 0.6,
        );
        let r = 0.36 + 0.24 * dice(i);
        let k = [0xd85878, 0x5c7cc0, 0xe8dcc8, 0x6c9c7c, 0xd8905c, 0x8c60b0][i % 6];
        dome(
            m,
            pt(q, 0.4 + dice(i + 9) * (h - 0.9)),
            V(r, r * 0.8),
            0.5,
            k,
            9,
        );
    }
}
fn tyres(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    let r = d * 0.25;
    let n = (w / (2. * r)) as usize;
    let rows = (h / 0.4) as usize;
    for i in 0..n {
        for s in [-1., 1.] {
            let q = p + V((i as f32 + 0.5) * w / n as f32 - w / 2., s * r);
            for j in 0..rows {
                let c = q + V(0.05, 0.).rot(j as f32 * 2. + i as f32);
                m.drum(
                    c,
                    j as f32 * h / rows as f32,
                    h / rows as f32 - 0.05,
                    r * 0.98,
                    0x24242e,
                    14,
                );
            }
            m.drum(q, h, 0.01, r * 0.5, 0x0e0e14, 12);
        }
    }
}
fn junkyard(m: &mut Mesh, p: V, w: f32, d: f32, k: u8) {
    let h = roof_height(k);
    let n = (p.0 + p.1) as usize;
    match k {
        27 if w == 3. => {
            washer(m, p + V(-0.75, 0.75), 0., 1.5, 1.5, 1.5, n);
            for (i, v) in [V(0.75, 0.75), V(-0.75, -0.75), V(0.75, -0.75)]
                .into_iter()
                .enumerate()
            {
                washer(m, p + v, 0., 1.5, 1.5, 1.5, n + i);
            }
            let start = m.0.len();
            for j in 1..4 {
                for i in 0..4 {
                    let v = V(0.75, 0.75).rot(i as f32 * PI / 2. + 0.05 * dice(n + j * 4 + i));
                    washer(m, p + v, j as f32 * 1.5, 1.5, 1.5, 1.5, n + j * 3 + i);
                }
            }
            let c = pt(p, 6.);
            bar(m, c, plus(c, [0., 1.8, 0.]), 0.08, 0.05, 0x8996aa, 6);
            m.glow(|m| ball(m, plus(c, [0., 1.8, 0.]), 0.24, 0xff9444));
            wolf::cutaway(m, start);
        }
        27 => {
            part(m, p, E, [0., 0.2, 0.], [w * 0.8, 0.4, d * 0.8], 0x3a3040);
            let start = m.0.len();
            bus(m, p, 0., w, d, [0x8c4c3c, 0xb8785c, 0x5c7cc0], 1);
            bus(m, p, 3., w, d, [0x30605c, 0x4c8c80, 0xd87c9c], 2);
            wolf::cutaway(m, start);
        }
        26 => laundromat(m, p, w, d, h),
        25 => {
            part(m, p, E, [0., 0.4, 0.], [w * 0.9, 0.5, d * 0.7], 0x24242e);
            let start = m.0.len();
            bus(m, p, 0., w, d, [0x4c348c, 0x7850b8, 0xff9444], 0);
            wolf::cutaway(m, start);
        }
        24 if w == 2.4 => {
            // A box of soap for something enormous
            part(m, p, E, [0., 1.2, 0.], [w, 2.4, d], 0xd86c48);
            part(m, p, E, [0., 1.5, 0.], [w + 0.03, 0.9, d + 0.03], 0xf0e4d0);
            say(
                m,
                p + V(0., d / 2.),
                E,
                [0., 1.5, 0.05],
                "SUDS",
                0.085,
                0x4858d0,
            );
            say(
                m,
                p - V(w / 2., 0.),
                W,
                [0., 1.5, 0.05],
                "SUDS",
                0.085,
                0x4858d0,
            );
        }
        24 if w == 4. => container(m, p, w, d, h, 3),
        24 => {
            // Fallen satellite
            part(m, p, E, [0., 0.9, 0.], [w, 1.8, d], 0xa88c50);
            for y in [0.5, 1.1, 1.6] {
                part(m, p, E, [0., y, 0.], [w + 0.05, 0.08, d + 0.05], 0x5a4c38);
            }
            for i in 0..18 {
                let v = |i: usize, r: f32, y: f32| {
                    let a = V(r, 0.).rot(i as f32 * TAU / 18.);
                    pt(p + a, 2. + y + a.1 * -0.25)
                };
                m.quad(
                    [
                        v(i, 0.2, 0.),
                        v(i + 1, 0.2, 0.),
                        v(i + 1, 1.3, 0.5),
                        v(i, 1.3, 0.5),
                    ],
                    0xd4d8e8,
                    1.,
                );
            }
            bar(
                m,
                pt(p, 1.9),
                pt(p + V(0., 0.3), 3.1),
                0.05,
                0.03,
                0x8996aa,
                5,
            );
            m.glow(|m| ball(m, pt(p + V(0., 0.3), 3.1), 0.14, 0xff4040));
        }
        23 => laundry(m, p, w, d, h),
        _ => tyres(m, p, w, d, h),
    }
}
/// Washing lines, foam and lost socks.
fn suds(m: &mut Mesh) {
    let start = m.0.len();
    let sock = |m: &mut Mesh, a: Pt, k: u32| {
        let p = |x: f32, y: f32| plus(a, [x, -y, 0.02]);
        for q in [
            [p(-0.2, 0.), p(0.2, 0.), p(0.2, 0.9), p(-0.2, 0.9)],
            [p(-0.2, 0.7), p(0.6, 0.7), p(0.6, 1.1), p(-0.2, 1.1)],
        ] {
            m.quad(q, k, 1.);
        }
        m.quad(
            [p(-0.22, 0.), p(0.22, 0.), p(0.22, 0.16), p(-0.22, 0.16)],
            0xe8dcc8,
            1.,
        );
    };
    for (n, (a, b)) in [(V(59.5, 32.4), V(70., 29.4)), (V(44.8, 38.), V(56.6, 32.2))]
        .into_iter()
        .enumerate()
    {
        let at = |u: f32| pt(a + (b - a) * u, 5.6 - 1.4 * (1. - (2. * u - 1.).powi(2)));
        for i in 0..14 {
            let u = i as f32 / 14.;
            bar(m, at(u), at(u + 1. / 14.), 0.03, 0.03, 0xc8c0b8, 4);
            if i > 0 {
                let k =
                    [0xd85878, 0x5c7cc0, 0xe8a05c, 0x6c9c7c, 0x8c60b0, 0xc8ccd8][(i * 5 + n) % 6];
                sock(m, at(u), k);
            }
        }
    }
    wolf::cutaway(m, start);
    // Foam running out of the shop.
    for i in 0..60 {
        let u = dice(i + 600);
        let q = V(
            57.4 + (dice(i + 700) - 0.5) * 9. * (0.5 + u),
            45.4 + 3.4 * u - 1.6,
        );
        let q = if i % 3 == 0 {
            V(54. + u * 12., 35.8 + dice(i) * 1.6)
        } else {
            q
        };
        let r = 0.2 + 0.32 * dice(i + 800);
        m.rigid(pt(q, 0.), |m| {
            dome(m, pt(q, 0.), V(r, r), r * 0.7, 0xdcd4ec, 9)
        });
    }
    for i in 0..26 {
        let q = HEARTS[3] + V((dice(i + 900) - 0.5) * 38., (dice(i + 950) - 0.5) * 26.);
        let v = V(0.4, 0.).rot(i as f32 * 2.1);
        let k = [0xd85878, 0x5c7cc0, 0xe8dcc8, 0xd8905c][i % 4];
        m.line(q, q + v, 0.052, 0.24, k);
        m.line(q + v * 0.9, q + v * 0.9 + v.rot(1.4) * 0.7, 0.053, 0.22, k);
    }
}

// The city.
fn street(m: &mut Mesh, p: V, w: f32, d: f32, k: u8) {
    let h = roof_height(k);
    let left = p.0 < 0.;
    let n = (p.0.abs() * 0.4 + p.1.abs() * 0.3) as usize + usize::from(left);
    match k {
        25 if w == 13. => train(m, p, w, d, [0xb83c48, 0x3c5cb0][usize::from(left)]),
        25 if w == 10. => {
            // Touring trailer with a sleepy eye on it
            wheels(m, p, E, w, d);
            part(m, p, E, [0., 0.6, 0.], [w - 0.4, 0.4, d - 0.6], 0x24242e);
            let start = m.0.len();
            part(m, p, E, [0., 1.9, 0.], [w, 2.6, d - 0.1], 0x3c3470);
            part(m, p, E, [0., 0.8, 0.], [w + 0.04, 0.24, d], 0xd85878);
            let q = pt(p + V(0., d / 2. - 0.04), 2.);
            for (r, k) in [(1., 0xf0e4d8), (0.62, 0xd85878), (0.3, NIGHT)] {
                bar(m, q, plus(q, [0., 0., 0.12 - r * 0.06]), r, r, k, 20);
            }
            wolf::cutaway(m, start);
        }
        25 if d < 2.5 => {
            let (name, k) = if left {
                ("SPACE TACOS", [0xa83c5c, 0x5c2c6c, 0xff70b0])
            } else {
                ("MOON PIES", [0x3c5c94, 0x2c3c6c, 0xffa850])
            };
            truck(m, p, w, d, h, name, k);
        }
        25 => container(m, p, w, d, h, n),
        24 if p.0 == 0. => truck(m, p, w, d, h, "DREAM DOGS", [0x8c4470, 0xc87048, 0xffb060]),
        24 if w > 5. => {
            let (name, k) = if left {
                ("AMPS", [0x4c5470, 0x8c6cc0, 0xc0a0ff])
            } else {
                ("CLOUDS", [0x74506c, 0x5c94a0, 0xffa0d0])
            };
            truck(m, p, w, d, h, name, k);
        }
        24 if w == 4. => {
            let i = usize::from(!left) + if p.0.abs() > 40. { 2 } else { 0 };
            let name = ["TICKETS", "MERCH", "MAPS", "COFFEE"][i];
            pod(
                m,
                p,
                w,
                d,
                name,
                [0xffa850, 0xff70c0, 0xa8b4ff, 0xff9444][i],
            );
        }
        23 if w == 1.6 => cubes(m, p, w),
        23 if d > 4. => {
            let k = [0x7a3a5c, 0x46606c, 0x8c8494, 0x503c74][n % 4];
            street::car(m, p, if left { W } else { W * -1. }, k, 0., false);
        }
        23 => dumpster(m, p, w, d),
        22 if w == 16. => platform(m, p, w, d),
        22 if w == 7. && d == 7. => planet(m, p, V(w, d) * 0.5),
        22 if w == 7. => {
            // Wave bench, lit from below
            part(m, p, E, [0., 0.4, 0.], [w, 0.8, d * 0.8], 0x4b4670);
            for i in 0..14 {
                let x = (i as f32 - 6.5) * 0.5;
                let y = 1. + 0.14 * (i as f32 * 0.9).sin();
                part(
                    m,
                    p,
                    E,
                    [x, y, 0.],
                    [0.46, 0.2, d],
                    [0x8c74c8, 0xb888d0][i % 2],
                );
            }
            m.glow(|m| part(m, p, E, [0., 0.12, 0.], [w + 0.1, 0.12, d + 0.02], 0xff70c0));
        }
        22 if w == 2.4 => {
            // Generator
            part(m, p, E, [0., 0.6, 0.], [w, 1.2, d], 0x5c6480);
            for i in 0..6 {
                part(
                    m,
                    p,
                    E,
                    [0., 0.6, (i as f32 - 2.5) * 0.4],
                    [w + 0.05, 0.7, 0.14],
                    0x343a50,
                );
            }
            m.drum(p, 1.2, 0.06, 0.7, NIGHT, 14);
        }
        22 => barrier(m, p, w, d, [0xc85c50, 0x7c5cc0][n % 2]),
        _ => {}
    }
}
fn blocks(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        let (w, d) = (r.0 * 2., r.1 * 2.);
        let far = p.0.abs() > 32.;
        // Rail cars, piers and gates have their own drawings.
        if k < 22 || w == 1.8 || (w == 1.2 && d == 1.2) || (p.0 == 0. && k >= 26) {
            continue;
        }
        let world = usize::from(p.0 > 0.) * 2 + usize::from(p.1 > 0.);
        if w == 1. || d == 1. {
            mural(m, p, r, world);
        } else if far && p.1 < -9. {
            if world == 0 {
                ice(m, p, w, d, k)
            } else {
                neon_city(m, p, w, d, k)
            }
        } else if far && p.1 > 19. {
            if world == 1 {
                swamp(m, p, w, d, k)
            } else {
                junkyard(m, p, w, d, k)
            }
        } else {
            street(m, p, w, d, k);
        }
    }
}
/// Street lamps, set where bodies pass beside them.
const LAMPS: [(f32, f32); 11] = [
    (12., -9.4),
    (22., 8.8),
    (35.4, -6.6),
    (41., 8.6),
    (62., -6.6),
    (74., 8.6),
    (6.4, 26.),
    (22., 42.6),
    (7., 41.),
    (24., -31.),
    (12., -43.),
];
fn dressing(m: &mut Mesh) {
    for s in [-1., 1.] {
        for (i, (x, z)) in LAMPS.into_iter().enumerate() {
            // Lamps with a bulb in the color of the nearest world.
            let q = V(s * x, z);
            let w = usize::from(s > 0.) * 2 + usize::from(z > 9.);
            bar(m, pt(q, 0.), pt(q, 4.6), 0.1, 0.06, 0x4a4a60, 7);
            part(m, q, E, [0., 0.14, 0.], [0.44, 0.28, 0.44], 0x4a4a60);
            m.glow(|m| {
                ball(m, pt(q, 4.8), 0.3, 0xffd8b0);
                m.ring(q, 4.5 + 0.001 * i as f32, 0.46, 0.1, WORLDS[w], 14);
            });
        }
        // Strings of bulbs over the lot.
        let start = m.0.len();
        for (a, b) in [
            (V(6.4, 26.), V(22., 42.6)),
            (V(7., 41.), V(22., 42.6)),
            (V(6.4, 26.), V(7., 41.)),
        ] {
            for i in 0..16 {
                let at = |u: f32| {
                    let q = a + (b - a) * u;
                    [s * q.0, 4.6 - 1.2 * (1. - (2. * u - 1.).powi(2)), q.1]
                };
                let (u, v) = (at(i as f32 / 16.), at((i + 1) as f32 / 16.));
                bar(m, u, v, 0.02, 0.02, 0x2a2838, 3);
                m.glow(|m| bulb(m, plus(v, [0., -0.12, 0.]), 0.13, HUES[i % 6]));
            }
        }
        wolf::cutaway(m, start);
    }
    // Catenary poles and wire for the trains.
    let start = m.0.len();
    for i in -7..=7 {
        let q = V(i as f32 * 14. + 6., 10.4);
        part(m, q, E, [0., 2.6, 0.], [0.16, 5.2, 0.16], 0x4a4a60);
        part(m, q, E, [0., 5.1, 4.], [0.1, 0.1, 8.], 0x4a4a60);
    }
    for z in [12.4, 16.8] {
        part(m, V(0., z), E, [0., 4.72, 0.], [220., 0.04, 0.04], 0x2a2838);
    }
    wolf::cutaway(m, start);
    for (i, (x, z)) in [
        (4., -5.),
        (-3.4, 4.6),
        (12., 6.),
        (-12.6, 1.4),
        (19., -7.),
        (-19.6, -3.6),
        (3., 14.6),
        (-4.6, 14.6),
        (5.6, 25.6),
        (-6., 36.4),
        (14.6, 34.4),
        (-14., 34.6),
        (-22.4, 32.),
        (21., 32.),
        (40., -8.),
        (-41., -8.6),
        (52.4, 9.),
        (-54., 8.8),
        (69., 7.),
        (-72.6, 6.8),
        (48.6, -13.),
        (51.4, -24.8),
        (60.6, 46.4),
        (-47.6, -25.),
    ]
    .into_iter()
    .enumerate()
    {
        let h = if z == 14.6 { 1.2 } else { 0. };
        let f = V(1., 0.).rot(i as f32 * 1.9);
        let w = [PUNK, DENIM, PLUM, TWEED, LEOPARD, PARKA][i % 6];
        person(m, V(x, z), h, f, w, [Act::Wait, Act::Hip][i % 2], 0.);
    }
}

// Past the line.
fn tower(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, n: usize) {
    let k = [0x4c4a6c, 0x5c5070, 0x3f4868, 0x6a5a70][n % 4];
    part(m, p, E, [0., h / 2., 0.], [w, h, d], k);
    let floors = (h / 1.7) as usize;
    for j in 0..floors {
        let y = 1.2 + j as f32 * 1.7;
        part(m, p, E, [0., y, 0.], [w + 0.05, 1., d + 0.05], 0x254458);
    }
    for i in 0..=(w / 2.) as usize {
        let x = i as f32 * w / (w / 2.).floor() - w / 2.;
        part(m, p, E, [x, h / 2., 0.], [0.24, h, d + 0.2], k);
    }
    part(m, p, E, [0., h, 0.], [w + 0.2, 0.3, d + 0.2], 0x34324a);
    part(
        m,
        p,
        E,
        [w * 0.2, h + 0.6, 0.],
        [w * 0.3, 1., d * 0.3],
        0x8996aa,
    );
    if n % 3 == 0 {
        m.glow(|m| {
            part(
                m,
                p,
                E,
                [0., h - 0.3, 0.],
                [w + 0.24, 0.14, d + 0.24],
                HUES[n % 6],
            )
        });
    }
}
/// The football bowl by I-25: a swooping rim and tiers of orange and blue.
fn stadium(m: &mut Mesh, c: V) {
    let n = 48;
    let rim = |i: usize| 9. + 2.4 * (i as f32 * 2. * TAU / n as f32).cos();
    let at = |i: usize, r: f32, y: f32| {
        let v = V(1., 0.).rot(i as f32 * TAU / n as f32);
        pt(c + V(v.0 * r, v.1 * r * 1.16), y)
    };
    for i in 0..n {
        let (a, b) = (rim(i), rim(i + 1));
        let mut quad = |r: f32, y: [f32; 2], r2: f32, y2: [f32; 2], k: u32| {
            m.quad(
                [
                    at(i, r, y[0]),
                    at(i + 1, r, y[1]),
                    at(i + 1, r2, y2[1]),
                    at(i, r2, y2[0]),
                ],
                k,
                1.,
            )
        };
        quad(23., [0.; 2], 23.6, [3.; 2], 0x6a6480);
        quad(23.6, [3.; 2], 24., [a * 0.7, b * 0.7], 0x254458);
        quad(24., [a * 0.7, b * 0.7], 24.4, [a, b], 0xc4c8d8);
        quad(24.4, [a, b], 22.8, [a, b], 0xe4e8f4);
        for j in 0..5 {
            let u = |j: usize, h: f32| 1. + (h - 1.) * (1. - j as f32 / 5.);
            let (r, s) = (22.8 - j as f32 * 2., 20.8 - j as f32 * 2.);
            let k = [0xb8582c, 0x2c3c74][(j + i / 6) % 2];
            quad(r, [u(j, a), u(j, b)], s, [u(j + 1, a), u(j + 1, b)], k);
        }
    }
    m.drum(c, 0.9, 0.1, 12.8, 0x558b44, 40);
    for i in -5_i32..=5 {
        let z = i as f32 * 2.;
        m.line(c + V(-6., z), c + V(6., z), 1.02, 0.12, 0xe1e2cf);
    }
    m.glow(|m| {
        for i in 0..n {
            bar(
                m,
                at(i, 24.4, rim(i) + 0.1),
                at(i + 1, 24.4, rim(i + 1) + 0.1),
                0.12,
                0.12,
                0xff8040,
                4,
            );
        }
    });
    // Its sign stands on a pylon, toward the field.
    let q = V(79.6, 21.);
    for x in [-3.4, 3.4] {
        part(m, q, E, [x, 2.4, -0.1], [0.3, 4.8, 0.3], 0x5a5c6c);
    }
    board(m, q, E, [0., 5., 0.1], "MILE HIGH", 0.15, 0xff9050);
}
/// The round hall across Auraria Parkway, where hockey and basketball are played.
fn arena_hall(m: &mut Mesh, c: V) {
    m.drum(c, 0., 6.4, 23., 0x6c6480, 48);
    m.drum(c, 1., 3.2, 23.2, 0x254458, 48);
    m.drum(c, 6.4, 0.5, 23.6, 0xb8bccc, 48);
    dome(m, pt(c, 6.9), V(22.6, 22.6), 3.4, 0x8a90a8, 48);
    for i in 0..24 {
        let v = V(1., 0.).rot(i as f32 * TAU / 24.);
        m.oriented(pt(c + v * 23.2, 3.2), [0.5, 6.4, 0.5], 0xb8bccc, v);
    }
    m.glow(|m| m.ring(c, 7., 23.4, 0.3, 0x8050ff, 56));
    let q = V(-80.4, 21.);
    for x in [-3.6, 3.6] {
        part(m, q, E, [x, 2.4, -0.1], [0.3, 4.8, 0.3], 0x5a5c6c);
    }
    board(m, q, E, [0., 5., 0.1], "BALL ARENA", 0.14, 0xb098ff);
}
fn outskirts(m: &mut Mesh) {
    stadium(m, V(106., 36.));
    arena_hall(m, V(-107., 36.));
    for i in 0..17 {
        let x = (i as f32 - 8.) * 13.;
        let h = 6. + 11. * dice(i + 20);
        tower(m, V(x, -62. - 3. * dice(i)), 9.5, 9., h, i);
        tower(m, V(x + 5., -78.), 10., 9., h * 0.8 + 6., i + 3);
    }
    for (i, z) in [-46., -34., -22., -11.].into_iter().enumerate() {
        tower(
            m,
            V(87. + 3. * dice(i), z),
            11.,
            8.6,
            5. + 7. * dice(i + 2),
            i,
        );
        tower(
            m,
            V(-87. - 3. * dice(i), z),
            11.,
            8.6,
            4. + 3. * dice(i + 5),
            i + 1,
        );
        tower(m, V(103., z), 11., 8.6, 9. + 6. * dice(i + 8), i + 2);
    }
    // The South Platte and its bike path, with a low bank for the far side.
    slab(m, V(-112., 53.6), V(112., 55.6), 0.01, 0x8a8494);
    slab(m, V(-112., 55.6), V(112., 57.8), 0.012, 0x558b44);
    slab(m, V(-112., 57.8), V(112., 67.), 0.006, 0x428c9c);
    slab(m, V(-112., 67.), V(112., 80.), 0.012, 0x558b44);
    for i in 0..44 {
        let x = (i as f32 - 22.) * 5.;
        m.line(V(x, 54.6), V(x + 2., 54.6), 0.018, 0.1, 0xcaa05a);
        let q = V(x + 3. * dice(i), 57.8 + (i % 2) as f32 * 9.2);
        let r = 0.6 + 0.8 * dice(i + 3);
        m.rigid(pt(q, 0.), |m| {
            dome(m, pt(q, -0.1), V(r, r * 0.8), r * 0.6, 0x6c6878, 8)
        });
        if i % 3 == 0 {
            models::tree(m, V(x, 70. + 4. * dice(i)), 1.2 + 0.5 * dice(i + 8));
        }
        if i % 6 == 0 {
            models::tree(m, V(x + 1.4, 56.6), 1.);
        }
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    land(m);
    station(m);
    highways(m, layout);
    blocks(m, layout);
    for w in 0..4 {
        gate(m, w);
    }
    ribs(m, HEARTS[0] + V(1., 0.));
    alley(m, 50.);
    lagoon(m);
    suds(m);
    dressing(m);
    outskirts(m);
}

// Whatever moves.
/// Traffic on the raised roads, with streaks of light like a long exposure.
fn traffic(m: &mut Mesh, t: f32) {
    let start = m.0.len();
    for (j, (o, d, h, _)) in roads().into_iter().enumerate() {
        let n = if j == 2 { 3 } else { 4 };
        for s in [-1., 1.] {
            let f = d * s;
            let gap = 180. / n as f32;
            for i in 0..n {
                let run = t * (9. + j as f32 + s) + i as f32 * gap + s * 9.;
                let q = o + f * ((run + 6. * dice(i + j)).rem_euclid(180.) - 90.) + out(f) * 1.9;
                let kind = (i + 2 * j + usize::from(s > 0.)) % 4;
                let k = [0xc04c70, 0x5c6ca8, 0xc8c4d0, 0x54447c, 0xb86848][(i * 2 + j) % 5];
                let mut box_ = |x: f32, y: f32, l: f32, tall: f32, w: f32, k: u32| {
                    m.oriented(pt(q + f * x, h + y), [l, tall, w], k, f)
                };
                let l = match kind {
                    0 => {
                        box_(0., 1.3, 8.6, 2., 2.3, 0xd9dce6);
                        box_(0., 1.6, 8.64, 0.8, 2.34, 0x273846);
                        box_(0., 0.8, 8.66, 0.3, 2.35, k);
                        8.6
                    }
                    1 => {
                        box_(-0.9, 1.7, 5., 2.4, 2.3, 0xd9dce6);
                        box_(2.5, 1.2, 1.7, 1.6, 2.1, k);
                        6.8
                    }
                    _ => {
                        box_(0., 0.6, 4.3, 0.66, 1.9, k);
                        box_(-0.2, 1.15, 2.2, 0.5, 1.6, 0x273846);
                        4.3
                    }
                };
                let y = h + 0.7;
                let side = out(f);
                m.glow(|m| {
                    for w in [-0.7, 0.7] {
                        for (x, k) in [(1., 0xfff0c8), (-1., 0xff2a20)] {
                            let a = q + f * (x * (l / 2. + 0.04)) + side * w;
                            let e = side * 0.2;
                            m.quad(
                                [
                                    pt(a - e, y - 0.1),
                                    pt(a + e, y - 0.1),
                                    pt(a + e, y + 0.12),
                                    pt(a - e, y + 0.12),
                                ],
                                k,
                                1.,
                            );
                            let long = if x > 0. { 2.6 } else { 5. };
                            m.line(
                                a,
                                a + f * (x * long),
                                h + 0.05,
                                0.16,
                                if x > 0. { 0x8c7c5c } else { 0xa01c18 },
                            );
                        }
                    }
                });
            }
        }
    }
    wolf::cutaway(m, start);
}
/// Point on a painted line, `u` of the way along it.
fn along(w: usize, u: f32) -> V {
    let r = route(w);
    let total: f32 = r.windows(2).map(|p| (p[1] - p[0]).len()).sum();
    let mut left = u.clamp(0., 1.) * total;
    for p in r.windows(2) {
        let l = (p[1] - p[0]).len();
        if left <= l {
            return p[0] + (p[1] - p[0]) * (left / l);
        }
        left -= l;
    }
    r[3]
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    traffic(m, t);
    let start = m.0.len();
    // The beacon: three rings turning around a light that takes every color in turn.
    let c = pt(BEACON, 14.);
    let hue = WORLDS[(t * 0.5) as usize % 4];
    m.glow(|m| {
        for j in 0..3 {
            let (a, b) = (
                t * (0.5 + 0.2 * j as f32) + j as f32,
                1.1 * j as f32 + t * 0.23,
            );
            let r = 1.5 + j as f32 * 0.45;
            let at = |i: usize, r: f32| {
                let (s, k) = (i as f32 * TAU / 24.).sin_cos();
                let v = V(k * r, s * r * a.cos()).rot(b);
                [c[0] + v.0 * SLIM, c[1] + s * r * a.sin(), c[2] + v.1 * SLIM]
            };
            for i in 0..24 {
                m.quad(
                    [at(i, r), at(i + 1, r), at(i + 1, r + 0.18), at(i, r + 0.18)],
                    WORLDS[j],
                    1.,
                );
            }
        }
        ball(m, c, 0.6, hue);
        // Moons around the planet.
        for i in 0..3 {
            let v = V(2.6 + 0.5 * i as f32, 0.).rot(t * (0.7 - 0.15 * i as f32) + i as f32 * 2.);
            ball(
                m,
                pt(V(0., 31.) + v, 3.4 + 0.6 * (t + i as f32).sin()),
                0.129,
                WORLDS[i + 1],
            );
        }
        // Light running along the top of the front.
        for i in 0..34 {
            let x = i as f32 - 16.5;
            let n = (i as f32 * 0.25 - t * 1.6).rem_euclid(6.) as usize;
            let y = 9.72;
            m.quad(
                [
                    [x - 0.48, y - 0.2, -11.7],
                    [x + 0.48, y - 0.2, -11.7],
                    [x + 0.48, y + 0.2, -11.7],
                    [x - 0.48, y + 0.2, -11.7],
                ],
                HUES[n % 6],
                1.,
            );
        }
        // The screen in the stacks, and drums that still turn.
        for i in 0..18 {
            let x = 50. + (i as f32 - 8.5) * 0.39;
            let y = 0.4
                + 1.4
                    * (t * 2.3 + i as f32 * 0.7).sin().abs()
                    * (0.6 + 0.4 * (t * 1.1 + i as f32).cos());
            m.quad(
                [
                    [x - 0.15, 5.1, -35.62],
                    [x + 0.15, 5.1, -35.62],
                    [x + 0.15, 5.1 + 2. * y, -35.62],
                    [x - 0.15, 5.1 + 2. * y, -35.62],
                ],
                [0xff50a8, 0xffa040, 0x60ff90][i / 6],
                1.,
            );
        }
        // Splinters of ice hanging in the nave.
        for i in 0..7 {
            let q = V(-53. + (i % 3) as f32 * 3., -33. + i as f32 * 2.7);
            let y = 6.4 + 0.5 * (t * 0.8 + i as f32).sin();
            let v = V(0.26, 0.).rot(t * 0.6 + i as f32);
            for (a, b) in [
                (v, v.rot(PI / 2.)),
                (v.rot(PI / 2.), v * -1.),
                (v * -1., v.rot(-PI / 2.)),
                (v.rot(-PI / 2.), v),
            ] {
                for s in [-1., 1.] {
                    m.tri(
                        pt(q + a, y),
                        pt(q + b, y),
                        pt(q, y + s * 0.8),
                        0xc0c8ff,
                        0.7 + 0.2 * s,
                    );
                }
            }
        }
        // Bubbles from the laundromat.
        for i in 0..20 {
            let u = (t * 0.11 + dice(i)).fract();
            let from = V(58. + 13. * dice(i + 5), 40. + 5. * dice(i + 6));
            let q = from + V((t * 0.7 + i as f32).sin() * 0.7 - 5. * u, 0.);
            let r = (0.16 + 0.24 * dice(i + 9)) * (1. - (2. * u - 1.).powi(6));
            let c = pt(q, 3.4 + 6. * u);
            for j in 0..6 {
                let v = |j: usize, r: f32| {
                    let a = j as f32 * TAU / 6.;
                    [
                        c[0] + CAM.0 * a.cos() * r,
                        c[1] + a.sin() * r,
                        c[2] + CAM.1 * a.cos() * r,
                    ]
                };
                m.quad(
                    [v(j, r), v(j + 1, r), v(j + 1, r * 0.82), v(j, r * 0.82)],
                    [0xc8d0ff, 0xffc0e0][j % 2],
                    0.8,
                );
            }
        }
    });
    // Jellyfish that took a wrong turn.
    for i in 0..5 {
        let a = t * 0.13 + i as f32 * 1.26;
        let q = HEARTS[1] + V(a.cos() * 13., (a * 1.7).sin() * 8.);
        let beat = (t * 1.8 + i as f32).sin();
        let y = 6.4 + 0.8 * (t * 0.5 + i as f32 * 2.).sin();
        let r = 0.75 + 0.1 * beat;
        let k = [0xff70c0, 0x9c80ff, 0x60e8b0][i % 3];
        m.glow(|m| {
            let at = |n: usize, r: f32, y: f32| pt(q + V(r, 0.).rot(n as f32 * TAU / 8.), y);
            for n in 0..8 {
                m.quad(
                    [
                        at(n, r, y),
                        at(n + 1, r, y),
                        at(n + 1, r * 0.7, y + 0.5),
                        at(n, r * 0.7, y + 0.5),
                    ],
                    k,
                    0.5,
                );
                m.tri(
                    at(n, r * 0.7, y + 0.5),
                    at(n + 1, r * 0.7, y + 0.5),
                    pt(q, y + 0.75),
                    k,
                    0.8,
                );
                if n % 2 == 0 {
                    let e = at(n, r * 0.5, y);
                    let sway = 0.2 * (t * 2. + n as f32).sin();
                    m.tri(
                        plus(e, [-0.06, 0., 0.]),
                        plus(e, [0.06, 0., 0.]),
                        plus(e, [sway, -1.7 - 0.3 * beat, sway]),
                        k,
                        0.7,
                    );
                }
            }
        });
        lights.push(light(q, y - 1., 9., k, 12.));
    }
    wolf::cutaway(m, start);
    // Sparks running out along the painted lines, and light swirling in the gates.
    m.glow(|m| {
        for w in 0..4 {
            for i in 0..5 {
                let u = (t * 0.1 + i as f32 * 0.2).fract();
                let (a, b) = (along(w, u), along(w, (u + 0.025).min(1.)));
                if (b - a).len() > 0.1 {
                    m.line(a, b, 0.056, 0.2, 0xffffff);
                }
            }
            let g = GATES[w];
            for i in 0..7 {
                let a = (t * 0.35 + i as f32 / 7.).fract();
                let turn = i as f32 * 0.9 + a * 2.;
                let at = |r: f32, d: f32| {
                    let (s, k) = (turn + d).sin_cos();
                    [g.0 + k * 3.2 * r, 1.4 + (s * 4.2 * r).max(-1.3), g.1]
                };
                let r = 1. - a;
                m.quad(
                    [at(r, 0.), at(r, 0.3), at(r * 0.94, 0.3), at(r * 0.94, 0.)],
                    WORLDS[w],
                    0.8,
                );
            }
        }
    });
    let pulse = 13. + 4. * (t * 1.3).sin();
    for w in 0..4 {
        lights.push(light(
            GATES[w] + V(0., 1.6),
            3.4,
            13.,
            WORLDS[w],
            pulse + 8.,
        ));
    }
    for s in [-1., 1.] {
        for (x, z) in LAMPS {
            lights.push(light(V(s * x, z), 4.6, 12., 0xffb890, 26.));
        }
    }
}
#[test]
fn stays_within_the_triangle_budget() {
    let layout = rumble_sim::State {
        level: Level::MeowWolf,
        hill: true,
        ..Default::default()
    }
    .plan()
    .0;
    let m = super::build(Level::MeowWolf, SCENE, &layout, true);
    let mut moving = Mesh::default();
    live(&mut moving, &mut vec![], 3.);
    let (still, moving) = (m.0.len() / 18, moving.0.len() / 18);
    println!("{still} still, {moving} moving, {} models", m.1.len());
    assert!(still < 300_000 && moving < 2_000);
}
