use super::colfax::{E, INK, LIT, STEEL, W, awning, bar, cone, festoon, front, on, part, say};
use super::colfax::{out, walk_up};
use super::confluence::{self, boulder, moved, railing, south, tower, west};
use super::zoo::{disc, pine, shrub};
use super::*;
use crate::render::colorado::{BRICK, CREAM, GREEN};
use crate::render::light::light;
use std::f32::consts::TAU;
/// The whole ballpark for King of the Hill, opening to the north. The diamond is the
/// middle. Around it: the bowl, the bullpens and rock garden, the brick facade, then
/// 20th Street and McGregor Square to the west, Blake Street's bars to the east,
/// parking to the north and the home plate forecourt to the south.
pub(super) const SCENE: Scene = Scene {
    focus: V(-7., 23.),
    reach: 44.,
    signs: &[
        (0., 41., 6., 13., 0xffd9a0),
        (-30., -50., 5., 14., 0xd8c8ff),
        (-68., -4., 5., 12., 0xb090ff),
        (68., -4., 4., 11., 0xffb060),
        (68., 23., 4., 11., 0xffb060),
    ],
    build,
    live,
};
const PURPLE: u32 = 0x5a3796;
const GRASS: [u32; 2] = [0x558b44, 0x629740];
const DIRT: u32 = 0xa0694a;
const CONCRETE: u32 = 0xb9b2a4;
const JOINT: u32 = 0x9a9385;
const ROAD: u32 = 0x404851;
const CHALK: u32 = 0xf4efe2;
const HOME: V = V(0., 13.);
const MOUND: V = V(0., -0.4);
/// Corners of the outfield wall on the right, and where the front seats begin.
const WALL: [V; 3] = [V(14.5, -41.2), V(26.7, -33.3), V(34., -21.3)];
const SEATS: V = V(9., 19.5);

type Poly = Vec<V>;
/// The color of a shirt also picks the hat. Skip hats in the team colors.
fn person(m: &mut Mesh, c: Pt, d: V, shirt: u32, seated: bool) {
    let k = (0..7)
        .map(|i| shirt - i * 7)
        .find(|k| [0, 4, 6].contains(&(k / 7 % 7)));
    confluence::person(m, c, d, k.unwrap(), seated);
}
fn mirror(v: V, s: f32) -> V {
    V(v.0 * s, v.1)
}
/// Keep the part of a convex shape on the inner side of each edge of another.
fn clip(mut p: Poly, by: &[V]) -> Poly {
    let mid = by.iter().fold(V(0., 0.), |a, &b| a + b) * (1. / by.len() as f32);
    for i in 0..by.len() {
        let (a, b) = (by[i], by[(i + 1) % by.len()]);
        let n = out(b - a);
        let k = n.dot(mid - a).signum();
        let far = |q: V| n.dot(q - a) * k;
        let mut next = vec![];
        for j in 0..p.len() {
            let (c, d) = (p[j], p[(j + 1) % p.len()]);
            let (u, v) = (far(c), far(d));
            if u >= 0. {
                next.push(c);
            }
            if u * v < 0. {
                next.push(c + (d - c) * (u / (u - v)));
            }
        }
        p = next;
    }
    p
}
fn fill(m: &mut Mesh, p: &[V], y: f32, k: u32) {
    for i in 2..p.len() {
        m.tri(pt(p[0], y), pt(p[i - 1], y), pt(p[i], y), k, 1.);
    }
}
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    fill(m, &[a, V(b.0, a.1), b, V(a.0, b.1)], y, k);
}
fn round(p: V, r: f32) -> Poly {
    (0..48)
        .map(|i| p + V(r, 0.).rot(i as f32 * TAU / 48.))
        .collect()
}
/// Grass mown in diamonds along both foul lines.
fn mown(m: &mut Mesh, shape: &[V], y: f32) {
    const S: f32 = 4.7;
    let (u, v) = (V(1., -1.).unit() * S, V(-1., -1.).unit() * S);
    for i in -4..18 {
        for j in -4..18 {
            let a = HOME + u * i as f32 + v * j as f32;
            let cell = clip(vec![a, a + u, a + u + v, a + v], shape);
            fill(m, &cell, y, GRASS[(i + j) as usize & 1]);
        }
    }
}
/// Paving with joints every two or three units.
fn paving(m: &mut Mesh, a: V, b: V, y: f32, k: u32, step: f32) {
    slab(m, a, b, y, k);
    let (mut x, mut z) = (a.0 + step, a.1 + step);
    while x < b.0 {
        m.line(V(x, a.1), V(x, b.1), y + 0.007, 0.05, JOINT);
        x += step;
    }
    while z < b.1 {
        m.line(V(a.0, z), V(b.0, z), y + 0.007, 0.05, JOINT);
        z += step;
    }
}
fn dashes(m: &mut Mesh, a: V, b: V, k: u32) {
    let d = (b - a).unit();
    for i in 0..((b - a).len() / 3.) as i32 {
        let q = a + d * (i as f32 * 3. + 0.8);
        m.line(q, q + d * 1.5, 0.032, 0.12, k);
    }
}
/// Bars of a crossing, laid out from `a` to `b`.
fn zebra(m: &mut Mesh, a: V, b: V) {
    let d = (b - a).unit();
    for i in 0..=((b - a).len() / 1.4) as i32 {
        let q = a + d * (i as f32 * 1.4);
        m.line(q - out(d) * 1.2, q + out(d) * 1.2, 0.034, 0.66, CHALK);
    }
}
/// The playing surface: warning track, mown grass, infield dirt and chalk.
fn diamond(m: &mut Mesh) {
    let edge = |k: f32| {
        let half = [V(9., 20.4), V(34.6, -5.2), WALL[2], WALL[1], WALL[0]];
        let mut p: Poly = half.to_vec();
        p.extend(half.iter().rev().map(|&v| mirror(v, -1.)));
        let c = V(0., -12.);
        p.into_iter().map(|v| c + (v - c) * k).collect::<Poly>()
    };
    fill(m, &edge(1.02), 0.012, 0x93604a);
    mown(m, &edge(0.915), 0.019);
    // Dirt from line to line, cut to a round edge behind the bases.
    let fair = [
        HOME + V(0., 2.),
        HOME + V(40., -38.),
        HOME + V(0., -78.),
        HOME + V(-40., -38.),
    ];
    fill(m, &clip(round(MOUND, 20.5), &fair), 0.026, DIRT);
    let square = |r: f32| {
        let c = HOME + V(0., -14.14);
        vec![c + V(0., r), c + V(r, 0.), c + V(0., -r), c + V(-r, 0.)]
    };
    mown(m, &square(12.2), 0.033);
    let bases = [
        HOME,
        HOME + V(14.14, -14.14),
        HOME + V(0., -28.28),
        HOME + V(-14.14, -14.14),
    ];
    for (i, &b) in bases.iter().enumerate() {
        let r = if i == 0 { 4. } else { 3. };
        disc(m, b, 0.04, V(r, r), DIRT, 40);
        // Smoothed by the drag mat.
        m.ring(b, 0.045, r * 0.6, 0.05, 0x8e5a3e, 36);
        if i > 0 {
            m.oriented(pt(b, 0.06), [0.8, 0.06, 0.8], CHALK, V(0.707, 0.707));
        }
    }
    disc(m, MOUND, 0.04, V(2.8, 2.8), DIRT, 40);
    disc(m, MOUND, 0.047, V(1.7, 1.7), 0xac7656, 32);
    m.bx(pt(MOUND, 0.065), [1.1, 0.05, 0.26], CHALK);
    // Home plate, batter's boxes, catcher's box and foul lines.
    fill(
        m,
        &[
            HOME + V(-0.4, -0.7),
            HOME + V(0.4, -0.7),
            HOME + V(0.4, -0.3),
            HOME + V(0., 0.1),
            HOME + V(-0.4, -0.3),
        ],
        0.056,
        CHALK,
    );
    for s in [-1., 1.] {
        let (a, b) = (HOME + V(s * 0.75, -1.8), HOME + V(s * 2.05, 1.));
        for (p, q) in [
            (a, V(b.0, a.1)),
            (V(b.0, a.1), b),
            (b, V(a.0, b.1)),
            (V(a.0, b.1), a),
        ] {
            m.line(p, q, 0.053, 0.1, CHALK);
        }
        let c = HOME + V(s * 0.75, 1.);
        m.line(c, c + V(0., 2.), 0.053, 0.1, CHALK);
        m.line(
            HOME + V(s * 2.2, -2.2),
            HOME + V(s * 34.1, -34.1),
            0.053,
            0.14,
            CHALK,
        );
        // Coach's box, running lane and the on-deck circle.
        let (d, n) = (V(s, -1.).unit(), V(s, 1.).unit());
        let q = HOME + d * 16. + n * 3.;
        for (p, r) in [(q, q + d * 5.), (q, q - n), (q + d * 5., q + d * 5. - n)] {
            m.line(p, r, 0.027, 0.1, CHALK);
        }
        let q = HOME + V(s * 7.4, 3.);
        disc(m, q, 0.027, V(1.2, 1.2), PURPLE, 32);
        m.ring(q, 0.035, 0.95, 0.08, CHALK, 32);
        // Bats and a helmet left behind.
        let start = pt(q + V(0.4, 0.2), 0.09);
        bar(
            m,
            start,
            plus(start, [1.1, 0., 0.5 * s]),
            0.03,
            0.07,
            0xe4a566,
            6,
        );
        disc(m, q + V(-0.3, -0.3), 0.05, V(0.22, 0.26), INK, 12);
    }
}
fn ground(m: &mut Mesh) {
    // Concourse under the whole bowl, the forecourt and the outer pavements.
    paving(m, V(-47.6, -53.), V(47.6, 38.5), 0.004, CONCRETE, 3.);
    for s in [-1., 1.] {
        let span = |x: (f32, f32), z: (f32, f32)| {
            (
                V((s * x.0).min(s * x.1), z.0),
                V((s * x.0).max(s * x.1), z.1),
            )
        };
        let (a, b) = span((50., 58.), (-90., 90.));
        slab(m, a, b, 0.018, ROAD);
        let (a, b) = span((60.6, 79.), (-22., 45.4));
        paving(
            m,
            a,
            b,
            0.006,
            if s < 0. { 0xc4beb2 } else { 0xb08a74 },
            1.8,
        );
        let (a, b) = span((60., 90.), (-84., -22.));
        slab(m, a, b, 0.012, 0x56505a);
        // Stalls to the east, courts for the fan games to the west.
        for r in 0..5 {
            for i in 0..7 {
                let (x, z) = (61.4 + r as f32 * 6.6, -49.5 + i as f32 * 3.4);
                if s < 0. && x > 75. {
                    continue;
                } else if s < 0. {
                    let k = [0x5c7468, 0x8c8676][(r + i) % 2];
                    slab(m, V(-x - 6.6, z), V(-x, z + 3.4), 0.018, k);
                } else if x < 82. {
                    m.line(V(x, z), V(x + 4.6, z), 0.02, 0.1, CHALK);
                }
            }
        }
        if s < 0. {
            for (x, z, r) in [(-68., -34.4, 2.4), (-68., -43.6, 1.8)] {
                m.ring(V(x, z), 0.026, r, 0.3, PURPLE, 40);
                m.ring(V(x, z), 0.026, r * 0.5, 0.12, CHALK, 32);
            }
        }
        for x in [50.2, 57.8] {
            m.line(V(s * x, -88.), V(s * x, 45.4), 0.05, 0.3, 0xcac3b4);
        }
        for (a, b) in [(-88., -22.4), (-18.8, 7.6), (11.2, 42.)] {
            dashes(m, V(s * 54., a), V(s * 54., b), GOLD);
        }
        for z in [-20.4, 9.6] {
            zebra(m, V(s * 50.8, z), V(s * 57.6, z));
        }
        zebra(m, V(s * 50.8, 43.6), V(s * 57.6, 43.6));
        zebra(m, V(s * 47.6, 46.2), V(s * 47.6, 53.));
    }
    zebra(m, V(0., 46.2), V(0., 53.));
    slab(m, V(-110., 45.4), V(110., 53.6), 0.024, ROAD);
    for x in [(-49.8, 49.8), (-110., -58.), (58., 110.)] {
        for z in [45.4, 53.6] {
            m.line(V(x.0, z), V(x.1, z), 0.05, 0.3, 0xcac3b4);
        }
    }
    dashes(m, V(-46., 49.5), V(-3., 49.5), GOLD);
    dashes(m, V(3., 49.5), V(46., 49.5), GOLD);
    // The purple stripe painted down the street in front of the ballpark.
    m.line(V(-46., 52.6), V(46., 52.6), 0.031, 0.5, PURPLE);
    paving(m, V(-110., 53.8), V(110., 57.6), 0.006, CONCRETE, 2.);
    // Forecourt: brick bands and a great baseball underfoot.
    paving(m, V(-49., 38.5), V(49., 45.2), 0.008, 0xc79e80, 2.);
    for z in [39.4, 44.6] {
        m.line(V(-49., z), V(49., z), 0.02, 0.36, 0xa85440);
    }
    disc(m, V(0., 42.6), 0.022, V(3.1, 2.4), 0xefe3cd, 48);
    m.ring(V(0., 42.6), 0.029, 2.2, 0.12, 0xa85440, 40);
    // Bullpen turf, two mounds each, and the bed of the rock garden.
    for s in [-1., 1.] {
        let (a, b) = (V(s * 29.9, -46.), V(s * 41.8, -34.));
        slab(m, a, b, 0.02, GRASS[0]);
        for x in [33.2, 38.2] {
            let p = V(s * x, -37.4);
            disc(m, p, 0.027, V(1.3, 1.3), DIRT, 28);
            disc(m, V(p.0, -44.4), 0.027, V(1.2, 1.), DIRT, 28);
            m.line(p, V(p.0, -44.), 0.026, 0.7, DIRT);
            m.bx(pt(p, 0.05), [0.8, 0.04, 0.2], CHALK);
            m.bx([p.0, 0.05, -44.4], [0.5, 0.04, 0.5], CHALK);
        }
    }
    slab(m, V(-26., -51.8), V(26., -44.), 0.02, 0x6a5a48);
}
/// One stretch of the bowl. `q` is the middle of its front edge and `f` runs along it,
/// so that `out(f)` climbs away from the field.
fn stand(m: &mut Mesh, q: V, f: V, len: f32, dugout: bool) {
    let mut b = |x: f32, y: f32, z: f32, size: Pt, k: u32| part(m, q, f, [x, y, z], size, k);
    // Padded wall, then the lower deck or a dugout with the bench under its roof.
    if dugout {
        b(0., 0.05, 1.2, [len, 0.1, 2.4], 0x7a7468);
        b(0., 0.6, 2.2, [len, 1.1, 0.3], 0x3c4a48);
        b(0., 0.42, 1.7, [len - 0.6, 0.12, 0.6], 0xbb8851);
        b(0., 1.09, 1.2, [len, 0.22, 2.4], GREEN);
        b(0., 1.09, 0.02, [len, 0.24, 0.1], PURPLE);
        for i in 0..=4 {
            let x = (i as f32 / 4. - 0.5) * (len - 0.3);
            b(x, 0.55, 0.15, [0.16, 1.1, 0.16], CREAM);
        }
        b(0., 0.4, 0.15, [len * 0.72, 0.1, 0.1], STEEL);
    } else {
        b(0., 0.4, 1.2, [len, 0.8, 2.4], CONCRETE);
        b(0., 0.5, 0.04, [len, 1., 0.18], GREEN);
        b(0., 1.02, 0.04, [len, 0.07, 0.22], CREAM);
    }
    // Suites and a ribbon board under the upper deck.
    b(0., 1.35, 4.75, [len, 2.5, 4.5], CONCRETE);
    b(0., 1.85, 2.46, [len - 0.4, 0.6, 0.12], 0x273846);
    b(0., 2.35, 2.4, [len, 0.3, 0.2], 0x2c1c4c);
    for i in 0..4 {
        let i = i as f32;
        let at = [0., 2.58 + i * 0.09, 2.95 + i * 0.92];
        b(at[0], at[1], at[2], [len, 0.24, 0.93], 0x7f8c86);
    }
    b(0., 3.09, 6.55, [len, 0.22, 0.95], CONCRETE);
    // Brick back with arched openings to the concourse.
    b(0., 1.55, 6.98, [len + 0.06, 3.1, 0.2], BRICK);
    b(0., 3.1, 6.98, [len + 0.1, 0.2, 0.34], CREAM);
    b(0., 0.25, 6.98, [len + 0.1, 0.5, 0.3], CREAM);
    let n = (len / 3.) as i32;
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 - 0.5) * len;
        b(x, 1.2, 7.08, [1.7, 1.9, 0.1], INK);
        b(
            x,
            2.35,
            7.16,
            [2.1, 0.3, 0.5],
            [PURPLE, GREEN][i as usize % 2],
        );
        b(x, 0.75, 7.12, [1.7, 0.1, 0.4], STEEL);
    }
    let (l, r) = (on(q, f, -len / 2., 6.9), on(q, f, len / 2., 6.9));
    railing(m, l, r, 3.2, GREEN);
    // Seats, with steps between the blocks. The top row marks one mile up.
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    let count = (len / 0.62) as i32;
    for row in 0..6 {
        let (z, y, k) = [
            (0.8, 0.8, GREEN),
            (1.9, 0.8, GREEN),
            (2.9, 2.7, GREEN),
            (3.82, 2.79, GREEN),
            (4.74, 2.88, GREEN),
            (5.66, 2.97, 0x8654ae),
        ][row];
        if dugout && row < 2 {
            continue;
        }
        for i in 0..count {
            let x = (i as f32 + 0.5 - count as f32 / 2.) * 0.62;
            if (i + 3) % 8 == 0 {
                if row > 1 {
                    part(m, q, f, [x, y + 0.04, z], [0.5, 0.08, 0.9], 0xd8cfae);
                }
                continue;
            }
            part(m, q, f, [x, y + 0.2, z], [0.54, 0.09, 0.5], k);
            part(m, q, f, [x, y + 0.27, z + 0.26], [0.54, 0.44, 0.09], k);
        }
    }
    m.2 = old;
}
fn bowl(m: &mut Mesh) {
    stand(m, V(0., 20.5), E, 14., false);
    say(
        m,
        V(0., 20.5),
        V(-1., 0.),
        [0., 2.35, -2.27],
        "5280 FEET",
        0.05,
        0xd0a8ff,
    );
    for s in [-1., 1.] {
        let u = V(1., -1.).unit();
        let f = V(u.0, u.1 * s);
        for (t, len, dugout) in [(7.75, 12.5, true), (22.5, 11., false)] {
            stand(m, mirror(SEATS + u * t, s), f, len, dugout);
        }
        stand(m, V(s * 36., -13.), V(0., -s), 12., false);
        // Tarp roll.
        let p = V(s * 33.4, -13.);
        let c = |z: f32| pt(p + V(0., z), 0.6);
        bar(m, c(-4.), c(4.), 0.72, 0.72, 0xd8d8d0, 20);
        for z in [-3.7, -1.2, 1.2, 3.7] {
            bar(m, c(z - 0.09), c(z + 0.09), 0.76, 0.76, PURPLE, 20);
        }
        // Foul pole with its screen.
        let p = V(s * 34.3, -21.6);
        m.drum(p, 0., 12., 0.12, 0xe8782c, 8);
        for i in 0..8 {
            let y = 4. + i as f32;
            m.bx([p.0 - s * 0.45, y, p.1], [0.8, 0.05, 0.05], 0xe8782c);
        }
    }
}
/// Padded outfield wall from `a` to `b`, with its top at 2.4.
fn padding(m: &mut Mesh, a: V, b: V, text: &str) {
    let (d, l) = ((b - a).unit(), (b - a).len());
    let q = (a + b) * 0.5;
    part(m, q, d, [0., 1.18, 0.], [l, 2.36, 1.1], GREEN);
    part(m, q, d, [0., 2.37, 0.], [l, 0.06, 0.9], 0x1d5a50);
    part(m, q, d, [0., 2.28, 0.57], [l, 0.12, 0.06], 0xe0b83c);
    let n = (l / 1.6) as i32;
    for i in 1..n {
        let x = (i as f32 / n as f32 - 0.5) * l;
        for z in [-0.56, 0.56] {
            part(m, q, d, [x, 1.15, z], [0.05, 2.3, 0.05], 0x0d3530);
        }
    }
    say(m, q, d, [0., 1.4, 0.63], text, 0.14, CHALK);
}
fn outfield(m: &mut Mesh) {
    padding(m, V(-9., -42.5), V(9., -42.5), "415");
    let gap = |a: V, b: V, t: f32| a + (b - a).unit() * t;
    for s in [-1., 1.] {
        let [a, b, c] = WALL;
        for (a, b, k, (t0, t1), text) in [
            (a, b, 0., (5.5, 8.7), if s < 0. { "390" } else { "375" }),
            (b, c, 0.3, (5.6, 8.3), if s < 0. { "347" } else { "350" }),
        ] {
            let end = (b - a).len();
            for (x, y, text) in [(k, t0, ""), (t1, end, text)] {
                let (p, q) = (mirror(gap(a, b, x), s), mirror(gap(a, b, y), s));
                let (p, q) = if p.0 < q.0 { (p, q) } else { (q, p) };
                padding(m, p, q, text);
            }
        }
    }
    // Water runs down the rocks between pines.
    boulder(m, V(0., -47.6), V(4.5, 2.), 3.2, 0x9c7c66);
    for s in [-1., 1.] {
        boulder(m, V(s * 13., -48.), V(2.7, 1.8), 2.4, 0x927862);
        // The tall one fades down to its foot.
        boulder(m, V(s * 22.4, -45.2), V(2.2, 2.1), 1., 0x7c6452);
        let start = m.0.len();
        boulder(m, V(s * 22.4, -45.2), V(2.3, 2.2), 4.6, 0x9c7c66);
        for (x, z, h) in [(23., -45.6, 4.), (12., -48.4, 3.4), (14.2, -47.6, 2.4)] {
            let y = if x > 20. { 4.4 } else { 2.3 };
            let first = m.0.len();
            pine(m, V(s * x, z), h);
            m.3.last_mut().unwrap().1[1] = 0.;
            for v in m.0[first..].chunks_exact_mut(6) {
                v[1] += y;
            }
        }
        wolf::cutaway(m, start);
        for (x, z, h) in [(6.6, -50.6, 5.), (17.6, -50.4, 6.), (26.2, -50., 5.4)] {
            pine(m, V(s * x, z), h);
        }
        for (x, z) in [(7.6, -45.), (17., -45.6), (9., -50.), (18.6, -48.6)] {
            shrub(
                m,
                V(s * x, z),
                0.,
                1.2,
                [0xd8a0e8, 0xf4f0ff][(x as usize) % 2],
            );
        }
        for i in 0..5 {
            let q = V(s * (6.2 + i as f32 * 2.7), -44.3 - (i % 2) as f32 * 0.5);
            boulder(m, q, V(0.5, 0.4), 0.45, 0xa08870);
        }
        disc(m, V(s * 7.4, -47.8), 0.03, V(2.4, 1.9), 0xa89680, 32);
        disc(m, V(s * 7.4, -47.8), 0.038, V(2.1, 1.6), 0x428c9c, 32);
    }
    for (x, w) in [(-1.6, 0.9), (1.5, 1.2)] {
        // Over the brow, then down the face into the pool.
        for ((y0, z0), (y1, z1)) in [
            ((3.26, -47.), (3.1, -46.1)),
            ((3.1, -46.1), (2.1, -45.3)),
            ((2.1, -45.3), (0.05, -45.1)),
        ] {
            let (l, r) = (x - w / 2., x + w / 2.);
            let p = [[l, y0, z0], [r, y0, z0], [r, y1, z1], [l, y1, z1]];
            m.quad(p, 0xb8efed, 1.);
        }
    }
    disc(m, V(0., -44.8), 0.04, V(3.4, 0.9), 0x428c9c, 32);
}
/// Rows of people beyond the wall, on open seating that nobody can reach.
fn bleachers(m: &mut Mesh, x: f32, z: f32, w: f32, base: f32, rows: i32, k: u32) {
    m.bx([x, base / 2., z + 0.2], [w, base, 0.5], 0x123c38);
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    for r in 0..rows {
        let (y, z) = (base + r as f32 * 0.55, z - 0.6 - r as f32 * 1.1);
        m.bx([x, y / 2., z], [w, y, 1.12], CONCRETE);
        m.bx([x, y + 0.3, z - 0.1], [w - 0.4, 0.1, 0.4], k);
        for i in 0..(w / 0.72) as i32 {
            let dice = ((i * 7 + r * 13) as f32 * 1.73 + x).sin().abs();
            if dice < 0.22 {
                continue;
            }
            let q = x + (i as f32 + 0.5) * 0.72 - w / 2.;
            let top = [PURPLE, 0xe9e4da, 0x4a4658, 0x7a68a0, 0x9a4038, 0xc9c2b4]
                [(dice * 47.) as usize % 6];
            let skin = [0xd9a27c, 0x8a5a3c, 0xe8bc98][(dice * 91.) as usize % 3];
            m.bx([q, y + 0.66, z], [0.42, 0.6, 0.3], top);
            m.bx([q, y + 1.1, z], [0.24, 0.28, 0.24], skin);
            if dice > 0.5 {
                m.bx([q, y + 1.26, z + 0.05], [0.28, 0.1, 0.36], PURPLE);
            }
        }
    }
    m.2 = old;
}
/// The line score under a mountain crest, over the left field seats.
fn scoreboard(m: &mut Mesh, q: V) {
    let mut b = |x: f32, y: f32, z: f32, size: Pt, k: u32| part(m, q, E, [x, y, z], size, k);
    for x in [-10., -3.4, 3.4, 10.] {
        b(x, 5., -0.6, [0.8, 10., 0.8], 0x3c4a48);
    }
    b(0., 9.6, 0., [24., 8., 1.], 0x14302c);
    b(0., 13.7, 0., [24.6, 0.3, 1.3], CREAM);
    b(0., 5.5, 0., [24.6, 0.3, 1.3], CREAM);
    b(-5.4, 10.4, 0.52, [11.6, 5.4, 0.1], 0x101420);
    b(6.6, 10.4, 0.52, [9.6, 5.4, 0.1], 0x101420);
    b(0., 6.6, 0.52, [22.6, 1.3, 0.1], PURPLE);
    // Peaks with snow on them.
    let at = |x: f32, y: f32, z: f32| pt(q + V(x, z), y);
    for (i, &(x, w, h)) in [
        (-8.5, 4.6, 17.),
        (8.6, 4.8, 17.4),
        (-3.8, 4.8, 19.),
        (4., 5., 19.6),
        (0., 5., 21.4),
    ]
    .iter()
    .enumerate()
    {
        let z = -0.9 + i as f32 * 0.3;
        let k = [0x4a3a7a, 0x4a3a7a, 0x59468e, 0x59468e, 0x6a55a4][i];
        m.tri(at(x - w, 13.8, z), at(x + w, 13.8, z), at(x, h, z), k, 1.);
        let u = 0.36;
        let (sw, sy) = (w * u, h - (h - 13.8) * u);
        let z = z + 0.15;
        m.tri(
            at(x - sw, sy, z),
            at(x - sw * 0.2, sy + 0.2, z),
            at(x, h, z),
            0xf4f4fa,
            1.,
        );
        m.tri(
            at(x - sw * 0.4, sy - 0.5, z),
            at(x + sw * 0.4, sy - 0.3, z),
            at(x, h, z),
            0xf4f4fa,
            1.,
        );
        m.tri(
            at(x + sw * 0.2, sy + 0.1, z),
            at(x + sw, sy, z),
            at(x, h, z),
            0xf4f4fa,
            1.,
        );
    }
    let z = 0.62;
    say(m, q, E, [0., 6.62, z], "COORS FIELD", 0.13, 0xffefd4);
    say(m, q, E, [-5.4, 12.2, z], "123456789 R", 0.13, 0xffd070);
    say(m, q, E, [-5.4, 10.5, z], "000000000 0", 0.13, 0xf4f0e4);
    say(m, q, E, [-5.4, 8.8, z], "000000000 0", 0.13, 0xf4f0e4);
    say(m, q, E, [6.6, 11.8, z], "FIRST PITCH", 0.115, 0xd0a8ff);
    say(m, q, E, [6.6, 9.4, z], "6-40", 0.26, 0xffd070);
}
/// Party deck over the right field seats, with a bar under string lights.
fn rooftop(m: &mut Mesh, q: V) {
    part(m, q, E, [0., 3.4, -3.], [24., 6.8, 7.], BRICK);
    part(m, q, E, [0., 6.85, -3.], [24.6, 0.3, 7.4], 0xbb7244);
    part(m, q, E, [0., 5.3, 0.6], [24.2, 1.1, 0.12], 0x0d3935);
    say(m, q, E, [0., 5.3, 0.7], "THE ROOFTOP", 0.12, 0xffefd4);
    railing(m, q + V(-12., 0.5), q + V(12., 0.5), 7., GREEN);
    part(m, q, E, [0., 7.7, -5.], [9., 1.4, 1.2], 0x6a4e39);
    part(m, q, E, [0., 10., -5.4], [11., 0.24, 3.4], PURPLE);
    for x in [-5.2, 5.2] {
        part(m, q, E, [x, 8.5, -4.], [0.16, 3., 0.16], CREAM);
    }
    for i in 0..6 {
        let x = i as f32 * 4. - 10.;
        let p = q + V(x, -1.6);
        m.drum(p, 7., 0.9, 0.5, CREAM, 12);
        m.drum(p, 7.9, 1.5, 0.05, INK, 5);
        for j in 0..8 {
            let v = |j: i32| pt(p + V(1.4, 0.).rot(j as f32 * TAU / 8.), 9.1);
            m.tri(
                v(j),
                v(j + 1),
                pt(p, 9.8),
                [PURPLE, CREAM][j as usize % 2],
                1.,
            );
        }
        person(
            m,
            pt(p + V(1.2, 0.8), 7.),
            V(-0.4, 0.9).unit(),
            PURPLE + i as u32 * 7,
            false,
        );
    }
}
/// Banks of floodlights on a steel mast.
fn floodlight(m: &mut Mesh, p: V, y: f32, f: V) {
    let start = m.0.len();
    bar(m, pt(p, y), pt(p, 13.), 0.22, 0.14, 0x83949b, 8);
    part(m, p, f, [0., 14., 0.], [5.4, 2.6, 0.2], GREEN);
    for i in 0..6 {
        for j in 0..3 {
            let at = [i as f32 * 0.86 - 2.15, 13.2 + j as f32 * 0.82, 0.18];
            m.glow(|m| part(m, p, f, at, [0.6, 0.56, 0.1], 0xfff6e0));
        }
    }
    wolf::cutaway(m, start);
}
/// A building in the field fades around players behind it, down to a low plinth.
fn fade(m: &mut Mesh, p: V, w: f32, d: f32, draw: impl FnOnce(&mut Mesh)) {
    part(m, p, E, [0., 0.5, 0.], [w - 0.1, 1., d - 0.1], 0x6a5a54);
    let start = m.0.len();
    draw(m);
    wolf::cutaway(m, start);
}
/// Two-story brick arcade of the ballpark's outer wall.
fn arcade(m: &mut Mesh, p: V, w: f32, d: f32) {
    fade(m, p, w, d, |m| {
        m.bx(pt(p, 2.25), [w, 4.5, d], BRICK);
        for (y, h) in [(0.25, 0.5), (2.9, 0.16), (4.5, 0.24)] {
            m.bx(pt(p, y), [w + 0.14, h, d + 0.14], CREAM);
        }
        m.bx(pt(p, 4.6), [w - 0.7, 0.1, d - 0.7], GREEN);
        for (face, l) in [(west(p.0 - w / 2., p.1), d), (south(p.0, p.1 + d / 2.), w)] {
            let n = (l / 2.9).max(1.) as i32;
            for i in 0..n {
                let x = ((i as f32 + 0.5) / n as f32 - 0.5) * l;
                face.arched(m, x, 0.5, 1.5, 1.2, GREEN);
                face.panel(m, (x, 3.6), (1.5, 0.8), 0.06, 0x273846);
                face.block(m, (x + l / n as f32 / 2., 2.2), (0.42, 4.4), 0.16, 0xc4603d);
            }
        }
    });
    // Pennants along the parapet.
    for i in 0..(d.max(w) / 5.) as i32 {
        let t = i as f32 * 5. - d.max(w) / 2. + 2.5;
        let q = p + if d > w { V(0., t) } else { V(t, 0.) };
        m.drum(q, 4.6, 1.7, 0.05, INK, 5);
        m.bx(
            [q.0 + 0.5, 6., q.1],
            [0.9, 0.5, 0.05],
            [PURPLE, CREAM][i as usize % 2],
        );
    }
}
fn facade(m: &mut Mesh, layout: &[Cover]) {
    for (p, w, d) in cover(layout, 26) {
        if p.0.abs() > 30. {
            arcade(m, p, w, d);
        }
    }
    part(m, V(0., 34.5), E, [0., 0.5, 0.], [15.9, 1., 7.9], 0x6a5a54);
    let start = m.0.len();
    moved(m, V(0., 53.5), coors::home_plate);
    for i in 0..16 {
        let x = i as f32 - 7.5;
        m.bx([x, 9.17, 34.4], [0.07, 0.08, 7.2], 0x0f3834);
    }
    for x in [-4.6, 0., 4.6] {
        m.bx([x, 9.4, 33.4], [2.4, 0.5, 2.], CREAM);
        m.bx([x, 9.66, 33.4], [2.1, 0.1, 1.7], 0x254458);
    }
    for s in [-1., 1.] {
        let p = V(s * 18.6, 34.5);
        coors::pavilion(m, p, s, 5);
        part(m, p, E, [0., 5.58, 0.], [14.4, 0.1, 5.4], 0x2a5850);
        for i in 0..14 {
            part(
                m,
                p,
                E,
                [i as f32 - 6.5, 5.66, 0.],
                [0.07, 0.07, 5.4],
                GREEN,
            );
        }
        for x in [-4., 1., 5.] {
            part(m, p, E, [x, 5.95, -0.8], [1.8, 0.6, 1.3], 0x92a1a6);
            m.drum(p + V(x, -0.8), 6.25, 0.06, 0.4, INK, 12);
        }
    }
    wolf::cutaway(m, start);
    for s in [-1., 1.] {
        floodlight(m, V(s * 46., -9.), 4.6, V(0., s));
        floodlight(m, V(s * 46., 17.), 4.6, V(-0.5, s).unit());
        floodlight(m, V(s * 49., -57.), 0., E);
    }
}
fn cover(layout: &[Cover], kind: u8) -> impl Iterator<Item = (V, f32, f32)> {
    let each = layout.iter().filter(move |c| c.2 == kind);
    each.map(|c| (c.0, c.1.0 * 2., c.1.1 * 2.))
}
/// Net on a pipe frame over a padded foot.
fn screen_frame(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.6, 0.], [w, 1.2, d], PURPLE);
    part(m, p, E, [0., 0.6, 0.], [w + 0.04, 0.16, d + 0.04], CREAM);
    for x in [-w / 2. + 0.1, w / 2. - 0.1] {
        part(m, p, E, [x, 1.8, 0.], [0.09, 1.3, 0.09], STEEL);
    }
    part(m, p, E, [0., 2.42, 0.], [w, 0.09, 0.09], STEEL);
    for i in 1..9 {
        let x = (i as f32 / 9. - 0.5) * w;
        part(m, p, E, [x, 1.8, 0.], [0.02, 1.2, 0.02], CHALK);
    }
    for i in 1..4 {
        part(
            m,
            p,
            E,
            [0., 1.2 + i as f32 * 0.3, 0.],
            [w, 0.02, 0.02],
            CHALK,
        );
    }
}
fn wheels(m: &mut Mesh, p: V, f: V, w: f32, d: f32, r: f32) {
    for x in [-w / 2. + r + 0.1, w / 2. - r - 0.1] {
        for s in [-1., 1.] {
            let c = |z: f32| pt(on(p, f, x, s * z), r);
            bar(m, c(d / 2. - 0.3), c(d / 2.), r, r, INK, 14);
        }
    }
}
/// Ground crew's utility cart with rakes, chalk and a hose.
fn utility(m: &mut Mesh, p: V, f: V, w: f32, d: f32) {
    part(m, p, f, [0., 0.7, 0.], [w, 0.6, d - 0.1], 0x2f5a46);
    wheels(m, p, f, w, d, 0.4);
    part(
        m,
        p,
        f,
        [-w * 0.22, 1.2, 0.],
        [w * 0.5, 0.5, d - 0.2],
        0x3c6a54,
    );
    for i in 0..3 {
        let x = -w * 0.22 + (i as f32 - 1.) * w * 0.14;
        part(
            m,
            p,
            f,
            [x, 1.55, 0.],
            [w * 0.12, 0.3, d * 0.6],
            [CHALK, 0xb07a50, 0xd8d0b8][i],
        );
    }
    part(m, p, f, [w * 0.18, 1.2, 0.], [0.5, 0.3, d * 0.8], INK);
    part(
        m,
        p,
        f,
        [w * 0.4, 1.15, 0.],
        [w * 0.16, 0.4, d - 0.2],
        0x2f5a46,
    );
    for z in [-d * 0.4, d * 0.4] {
        part(m, p, f, [w * 0.3, 1.4, z], [0.07, 0.6, 0.07], STEEL);
    }
    part(m, p, f, [w * 0.2, 1.68, 0.], [w * 0.36, 0.08, d], CREAM);
}
fn on_the_grass(m: &mut Mesh, layout: &[Cover]) {
    for (p, w, d) in cover(layout, 22) {
        let s = p.0.signum();
        match ((w * 10.).round() as i32, (d * 10.).round() as i32) {
            (34 | 44, 11) => screen_frame(m, p, w, d),
            // Ball and bat rack.
            (14, 32) => {
                part(m, p, W, [0., 0.5, 0.], [d, 0.8, w - 0.1], 0x3a4650);
                part(m, p, W, [0., 1.02, 0.], [d, 0.3, w], 0xbb8851);
                for i in 0..36 {
                    let (x, z) = ((i % 12) as f32 * 0.25 - 1.37, (i / 12) as f32 * 0.4 - 0.4);
                    m.bx(pt(on(p, W, x, z), 1.18), [0.17, 0.14, 0.17], CHALK);
                }
            }
            (34, 13) => {
                part(m, p, E, [0., 0.6, 0.], [w, 0.14, d], 0xe4a566);
                part(m, p, E, [0., 0.95, -d / 2. + 0.12], [w, 0.5, 0.16], GREEN);
                for x in [-1.4, 0., 1.4] {
                    part(m, p, E, [x, 0.3, 0.], [0.16, 0.6, d - 0.1], STEEL);
                }
                part(m, p, E, [0.9, 0.85, 0.1], [0.8, 0.36, 0.5], PURPLE);
                m.drum(p + V(-0.9, 0.1), 0.67, 0.5, 0.26, 0xe07830, 14);
            }
            // Anthem stage.
            (90, 34) => {
                part(m, p, E, [0., 0.55, 0.], [w, 1.1, d], 0x2c1c4c);
                part(m, p, E, [0., 1.15, 0.], [w + 0.1, 0.1, d + 0.1], 0xbb7244);
                part(
                    m,
                    p,
                    E,
                    [0., 0.6, d / 2. + 0.03],
                    [w - 0.4, 0.7, 0.05],
                    PURPLE,
                );
                say(
                    m,
                    p,
                    E,
                    [0., 0.6, d / 2. + 0.08],
                    "PLAY BALL",
                    0.09,
                    0xffefd4,
                );
                for x in [-3.2, 0., 3.2] {
                    m.drum(p + V(x, 0.8), 1.2, 1.3, 0.03, INK, 5);
                    m.bx(pt(p + V(x, 0.85), 2.52), [0.14, 0.18, 0.16], STEEL);
                }
                for x in [-2., 2.] {
                    part(m, p, E, [x, 1.4, 1.2], [0.9, 0.4, 0.5], INK);
                }
            }
            // Ballplayer in bronze.
            (26, 26) => {
                part(m, p, E, [0., 0.3, 0.], [2.6, 0.6, 2.6], 0x8f8478);
                part(m, p, E, [0., 0.88, 0.], [2.2, 0.64, 2.2], 0xa89c8c);
                part(m, p, E, [0., 0.88, 1.12], [1.5, 0.4, 0.05], 0x6a4a30);
                bronze(m, p, 1.2);
            }
            // Bullpen fences.
            (10, 64 | 90) => {
                part(m, p, W, [0., 0.6, 0.], [d, 1.2, w - 0.3], GREEN);
                part(m, p, W, [0., 1.18, 0.], [d, 0.08, w], 0x1d5a50);
                part(m, p, W, [0., 0.7, 0.36], [d - 0.4, 0.3, 0.05], PURPLE);
            }
            (34, 14) => {
                // Seat walls: brewery kegs to the east, an iris bed to the west.
                part(
                    m,
                    p,
                    E,
                    [0., 0.5, 0.],
                    [w, 1., d],
                    if s < 0. { CONCRETE } else { 0x6a4e39 },
                );
                if s < 0. {
                    part(m, p, E, [0., 1.02, 0.], [w - 0.4, 0.12, d - 0.4], GRASS[0]);
                    for i in 0..5 {
                        shrub(m, p + V(i as f32 * 0.65 - 1.3, 0.), 1.05, 0.7, 0xa070e0);
                    }
                } else {
                    for i in 0..5 {
                        m.drum(p + V(i as f32 * 0.66 - 1.32, 0.), 1., 0.2, 0.3, STEEL, 14);
                    }
                }
            }
            _ => {}
        }
    }
    for (p, w, d) in cover(layout, 23) {
        let s = p.0.signum();
        if p.0 < -60. {
            bolster(m, p, w, d);
        } else if p.0 > 60. {
            let k = [0x7a2c30, 0xc4beb0, 0x3a4a44, 0x5a4a6c][(p.1.abs() as usize) % 4];
            street::car(m, p, V(-1., 0.), k, 0., false);
            tailgate(m, p + V(3.3, 0.3));
        } else if p.0.abs() > 50. {
            let k = [0x7a2c30, 0x4c5a68, 0xc4beb0, 0x3a4a44][(p.1.abs() as usize) % 4];
            street::car(m, p, V(0., -s), k, 0., false);
        } else if w == 3. {
            // Condiments and napkins.
            part(m, p, E, [0., 0.55, 0.], [w, 1.1, d], GREEN);
            part(m, p, E, [0., 1.14, 0.], [w + 0.1, 0.1, d + 0.1], STEEL);
            for i in 0..6 {
                let k = [0xb8342c, 0xc8a038, 0xe9e4da][i % 3];
                m.drum(p + V(i as f32 * 0.45 - 1.12, 0.1), 1.18, 0.5, 0.14, k, 10);
            }
        } else {
            utility(m, p, if w > d { E } else { W }, w.max(d), w.min(d));
            if w > d {
                // Drag mat behind, and the arcs it leaves.
                let q = p - V(s * 3.4, 0.);
                slab(m, q - V(1., 0.9), q + V(1., 0.9), 0.045, 0x4c4a50);
                m.line(q, p, 0.05, 0.05, INK);
            }
        }
    }
    for (p, w, d) in cover(layout, 24) {
        if w == 9. {
            // Bullpen bench under a roof.
            part(m, p, E, [0., 0.06, 0.], [w, 0.1, d], 0x7a7468);
            part(m, p, E, [0., 1.15, -d / 2. + 0.12], [w, 2.2, 0.2], 0x3c4a48);
            part(m, p, E, [0., 0.5, -0.4], [w - 0.6, 0.16, 0.6], 0xbb8851);
            let start = m.0.len();
            part(m, p, E, [0., 2.28, 0.], [w + 0.1, 0.22, d + 0.1], GREEN);
            wolf::cutaway(m, start);
            part(m, p, E, [0., 2.28, d / 2. + 0.06], [w, 0.3, 0.06], PURPLE);
            for x in [-w / 2. + 0.12, 0., w / 2. - 0.12] {
                part(m, p, E, [x, 1.1, d / 2. - 0.12], [0.18, 2.2, 0.18], CREAM);
            }
            part(
                m,
                p,
                E,
                [0., 0.55, d / 2. - 0.1],
                [w - 0.4, 1., 0.12],
                GREEN,
            );
        } else if w == 2.6 && p.1 > -25. {
            // Camera platform.
            part(m, p, E, [0., 1.1, 0.], [w - 0.1, 2.2, d - 0.1], 0x2c3a40);
            part(m, p, E, [0., 2.32, 0.], [w, 0.16, d], 0xbb7244);
            for y in [0.5, 1.1, 1.7] {
                part(m, p, E, [0., y, d / 2.], [w, 0.08, 0.08], STEEL);
            }
            let c = pt(p, 3.3);
            bar(m, pt(p, 2.4), c, 0.07, 0.07, INK, 6);
            bar(
                m,
                plus(c, [0.3, 0., -0.5]),
                plus(c, [-0.2, 0., 0.5]),
                0.2,
                0.26,
                INK,
                8,
            );
        }
    }
}
/// Bat on the shoulder, looking up at the sign.
fn bronze(m: &mut Mesh, p: V, y: f32) {
    const K: u32 = 0x7a5232;
    m.rigid(pt(p, y), |m| {
        let at = |x: f32, h: f32, z: f32| pt(p + V(x, z), y + h * 1.25);
        for s in [-1., 1.] {
            bar(
                m,
                at(0.14 * s, 0.95, 0.),
                at(0.26 * s, 0., 0.1 * s),
                0.16,
                0.11,
                K,
                8,
            );
            bar(
                m,
                at(0.26 * s, 1.5, 0.),
                at(0.4 * s, 1.15, 0.2),
                0.1,
                0.08,
                K,
                7,
            );
            bar(
                m,
                at(0.4 * s, 1.15, 0.2),
                at(0.3, 1.3, 0.4),
                0.08,
                0.07,
                K,
                7,
            );
        }
        bar(m, at(0., 0.9, 0.), at(0., 1.58, 0.), 0.24, 0.3, K, 9);
        bar(m, at(0., 1.6, 0.), at(0., 1.94, 0.), 0.16, 0.18, K, 9);
        bar(m, at(0., 1.9, 0.), at(0., 1.99, 0.06), 0.22, 0.2, K, 9);
        bar(
            m,
            at(0.3, 1.25, 0.4),
            at(0.95, 2.35, -0.1),
            0.04,
            0.09,
            K,
            7,
        );
    });
}
/// Beer and hot dog counter under the bowl.
fn concession(m: &mut Mesh, p: V, w: f32, d: f32) {
    let q = p + V(0., d / 2.);
    part(m, p, E, [0., 1.4, 0.], [w, 2.8, d], GREEN);
    part(m, p, E, [0., 3.08, 0.], [w + 0.1, 0.24, d + 0.1], PURPLE);
    m.glow(|m| part(m, q, E, [0., 1.7, 0.02], [w - 0.6, 1.1, 0.06], 0xe0b070));
    part(m, q, E, [0., 1.05, 0.12], [w - 0.3, 0.12, 0.4], STEEL);
    awning(m, q, E, 0., w, 2.3, [PURPLE, CREAM]);
    for i in 0..5 {
        m.drum(
            q + V(i as f32 * 0.5 - 1.6, 0.15),
            1.11,
            0.26,
            0.1,
            0xd8a040,
            8,
        );
    }
    part(m, q, E, [0., 3.6, -0.6], [w - 0.6, 0.9, 0.14], INK);
    let name = if p.0 < 0. { "HOT DOGS" } else { "COLD BEER" };
    say(m, q, E, [0., 3.6, -0.5], name, 0.08, 0xffd070);
}
/// Blocks across 20th Street (west) and Blake Street (east).
fn blocks(m: &mut Mesh, layout: &[Cover]) {
    for (p, w, d) in cover(layout, 28).chain(cover(layout, 27)) {
        let q = p + V(0., d / 2.);
        fade(m, p, w, d, |m| match (p.0 < 0., p.1 as i32) {
            (true, ..0) => {
                tower(m, p, (w, d, 8.), 0xd8d0c0, 0x254458, 2.);
                // The big screen looks over the square.
                part(m, q, E, [0., 4.6, 0.12], [9.6, 4.8, 0.24], INK);
                m.glow(|m| {
                    part(m, q, E, [0., 4.6, 0.26], [9., 4.2, 0.04], 0x3a2468);
                    part(m, q, E, [0., 3., 0.3], [9., 0.9, 0.04], 0x2c6a3c);
                });
                for (x, h) in [(-2.6, 1.7), (0.2, 2.4), (2.7, 1.5)] {
                    let v = |x: f32, y: f32| pt(on(q, E, x, 0.31), y);
                    m.glow(|m| {
                        let k = 0x7a62b8;
                        m.tri(v(x - 1.7, 3.45), v(x + 1.7, 3.45), v(x, 3.45 + h), k, 1.);
                    });
                }
                say(m, q, E, [0., 6.2, 0.36], "WATCH PARTY", 0.12, 0xffefd4);
                part(m, q, E, [0., 8.95, -0.3], [11., 1.4, 0.3], 0x2c1c4c);
                say(m, q, E, [0., 8.95, -0.1], "MCGREGOR SQUARE", 0.11, 0xffefd4);
            }
            (true, 0..30) => {
                tower(m, p, (w, d, 8.), 0xa89684, 0x273846, 2.);
                front(m, q, E, w - 0.6, 3, 0x3a3440, 0xd8b070);
                part(m, q, E, [0., 3.2, 0.5], [w, 0.16, 1.2], 0x3a3440);
                say(m, q, E, [0., 3.7, 0.4], "TEAM STORE", 0.12, 0xd0a8ff);
            }
            (true, _) => {
                walk_up(m, q, [w, 6., d], 0x904c39, CREAM, 2);
                front(m, q, E, w - 0.8, 3, GREEN, 0xd8a868);
                awning(m, q, E, 0., w - 0.6, 2.5, [GREEN, CREAM]);
                part(m, q, E, [0., 6.9, -0.4], [10.4, 1.2, 0.2], INK);
                say(m, q, E, [0., 6.9, -0.26], "BALLPARK MUSEUM", 0.1, 0xffd070);
            }
            (false, ..0) => {
                walk_up(m, q, [w, 8., d], 0xa85440, CREAM, 2);
                front(m, q, E, w - 0.8, 4, 0x2c3a34, 0xd89850);
                part(m, q, E, [0., 9.1, -0.4], [9., 1.6, 0.2], INK);
                say(m, q, E, [0., 9.1, -0.26], "BREWERY", 0.16, 0xffd070);
                m.drum(p + V(-3.6, -2.4), 8., 3., 0.7, 0x975645, 16);
                m.drum(p + V(-3.6, -2.4), 11., 0.2, 0.84, CREAM, 16);
            }
            (false, 0..30) => {
                walk_up(m, q, [w, 8., d], 0x975645, 0xb4a996, 2);
                front(m, q, E, w - 0.8, 2, 0x4a2a2c, 0xe0a050);
                awning(m, q, E, 0., w - 0.6, 2.5, [0x8a2c30, CREAM]);
                part(m, q, E, [0., 8.9, -0.4], [9.4, 1.3, 0.2], INK);
                say(m, q, E, [0., 8.9, -0.26], "SPORTS BAR", 0.13, 0xff7a50);
            }
            _ => {
                walk_up(m, q, [w, 6., d], 0xc49474, 0x5c4a40, 2);
                front(m, q, E, w - 0.8, 3, 0x3c3028, 0xe0b060);
                part(m, q, E, [0., 6.9, -0.4], [7., 1.2, 0.2], INK);
                say(m, q, E, [0., 6.9, -0.26], "TAPROOM", 0.13, 0xffb050);
                for x in [-3.6, 0., 3.6] {
                    parasol(m, p + V(x, -1.), 6., PURPLE);
                }
            }
        });
    }
    // String lights over both squares.
    for s in [-1., 1.] {
        for z in [-5., 0., 5.] {
            festoon(m, V(s * 62.6, z + 2.), V(s * 74., z + 3.4));
        }
        festoon(m, V(s * 62.6, 22.4), V(s * 74., 29.));
        for i in 0..5 {
            let q = V(s * (64. + (i % 3) as f32 * 3.6), 6.4 + (i / 3) as f32 * 2.2);
            parasol(m, q, 0., [PURPLE, 0x2f5a46][i % 2]);
        }
        for x in [61.4, 75.2] {
            for z in [-20.6, 29.4, 42.8] {
                lamp(m, V(s * x, z));
            }
        }
    }
}
fn lamp(m: &mut Mesh, q: V) {
    m.model(Model::LAMP, Pose::stand(q, 0., E), Look::of(0xffffff));
}
/// Café table small enough to walk around.
fn parasol(m: &mut Mesh, q: V, y: f32, k: u32) {
    m.drum(q, y + 0.7, 0.07, 0.45, CREAM, 14);
    m.drum(q, y, 2.3, 0.04, INK, 5);
    for i in 0..8 {
        let v = |i: usize| pt(q + V(1.1, 0.).rot(i as f32 * TAU / 8.), y + 2.1);
        m.tri(v(i), v(i + 1), pt(q, y + 2.6), [k, CREAM][i % 2], 1.);
    }
}
/// What the camera sees past the line: more of downtown, the tracks and the bars.
fn beyond(m: &mut Mesh) {
    bleachers(m, 0., -54.4, 30., 3.4, 8, 0x9aa0a0);
    m.bx([0., 1.7, -53.9], [30.4, 3.4, 0.6], 0x0f3a34);
    m.bx([0., 2.6, -53.56], [11.6, 1.3, 0.1], 0x0d2f2c);
    say(
        m,
        V(0., -53.5),
        E,
        [0., 2.6, 0.06],
        "ROCKPILE",
        0.15,
        0xd0a8ff,
    );
    bleachers(m, 31., -54.4, 27., 1.6, 4, GREEN);
    // The board stands low and close, so that its peaks fit on the screen.
    let (q, start) = (V(-30., -54.), m.0.len());
    scoreboard(m, q);
    for v in m.0[start..].chunks_exact_mut(6) {
        v[0] = q.0 + (v[0] - q.0) * 0.85;
        v[1] = (v[1] - 5.3) * 0.75 + 1.;
    }
    rooftop(m, V(31., -60.4));
    // Tracks behind the ballpark, with a commuter train waiting.
    slab(m, V(-120., -82.), V(120., -71.), 0.01, 0x8a7d70);
    for z in [-74., -79.] {
        for i in -50..50 {
            m.bx([i as f32 * 2., 0.05, z], [0.4, 0.12, 2.6], 0x6a4e39);
        }
        for r in [-0.8, 0.8] {
            m.bx([0., 0.18, z + r], [220., 0.14, 0.12], 0x9caabd);
        }
    }
    for i in 0..4 {
        let x = i as f32 * 13. - 80.;
        m.bx([x, 2., -74.], [12.6, 3., 2.6], 0xc9ced2);
        m.bx([x, 2.3, -72.66], [11.6, 1., 0.1], 0x254458);
        m.bx([x, 1.1, -72.66], [12.6, 0.3, 0.1], 0x2c5a8c);
    }
    for i in 0..9 {
        let x = i as f32 * 14. - 56.;
        let h = 6. + (i * 5 % 4) as f32 * 1.6;
        let k = [BRICK, 0xbda384, 0x975645, 0xc4beb2][i % 4];
        walk_up(m, V(x * 1.5, -84.), [16., h, 8.], k, 0xb4a996, 2);
    }
    for s in [-1., 1.] {
        // Lofts and offices along both sides, low enough to see past.
        for (i, z) in [-44., -30., -15., 0., 15., 31.].into_iter().enumerate() {
            if i < 2 {
                street::car(
                    m,
                    V(s * 82., z),
                    V(0., s),
                    [0x7a2c30, 0x4c5a68][i],
                    0.,
                    false,
                );
                street::car(
                    m,
                    V(s * 88., z + 5.),
                    V(0., s),
                    [0xc4beb0, 0x3a4a44][i],
                    0.,
                    false,
                );
                continue;
            }
            let k = [0x975645, 0xb49172, 0x904c39, 0xc49474][(i + (s > 0.) as usize) % 4];
            walk_up(
                m,
                V(s * 86.5, z + 6.),
                [12., 5.5 + (i % 3) as f32, 12.],
                k,
                CREAM,
                2,
            );
        }
        for z in [-20., -4., 12., 28., 42.] {
            models::tree(m, V(s * 78.4, z), 1.2);
        }
        for i in 0..5 {
            models::tree(m, V(s * (8. + i as f32 * 14.), 56.), 1.1);
        }
        // Bars across the street with patios on their roofs.
        for i in 0..5 {
            let x = s * (7.6 + i as f32 * 15.);
            let k = [BRICK, 0xbda384, 0x904c39, 0xc49474, 0x975645][(i + (s > 0.) as usize) % 5];
            let h = 3.6 + (i % 2) as f32 * 0.6;
            m.bx([x, h / 2., 63.], [14.4, h, 10.], k);
            m.bx([x, h + 0.08, 63.], [14.6, 0.3, 10.2], CREAM);
            m.bx(
                [x, h + 0.2, 63.],
                [13.8, 0.16, 9.4],
                [0xbb7244, 0x4b4b55][i % 2],
            );
            m.bx([x - 4., h + 0.7, 65.], [2., 0.9, 1.6], 0x92a1a6);
            if i % 2 == 0 {
                for j in 0..4 {
                    let q = V(x - 4.6 + j as f32 * 3.1, 60.6);
                    parasol(m, q, h + 0.28, [PURPLE, 0x8a2c30][i / 2 % 2]);
                    person(
                        m,
                        pt(q + V(1.2, 0.6), h + 0.28),
                        V(0., -1.),
                        0x6a4c9c + j as u32 * 5,
                        false,
                    );
                }
                festoon_high(m, V(x - 6.8, 59.), V(x + 6.8, 59.), h + 3.);
            }
        }
    }
}
fn festoon_high(m: &mut Mesh, a: V, b: V, y: f32) {
    for i in 0..12 {
        let at = |i: i32| {
            let u = i as f32 / 12.;
            pt(a + (b - a) * u, y - 2.4 * u * (1. - u))
        };
        bar(m, at(i), at(i + 1), 0.02, 0.02, INK, 3);
        m.glow(|m| m.bx(at(i), [0.14, 0.16, 0.14], LIT));
    }
    for q in [a, b] {
        m.drum(q, y - 3., 3., 0.05, INK, 5);
    }
}
/// Inflatable bolster from the fan games.
fn bolster(m: &mut Mesh, p: V, w: f32, d: f32) {
    let n = 7;
    for i in 0..n {
        let x = |i: i32| (i as f32 / n as f32 - 0.5) * w;
        let c = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
        let k = [PURPLE, 0xf0ece6][i as usize % 2];
        for (y, z, r) in [(0.5, -0.5, 0.62), (0.5, 0.5, 0.62), (1.16, 0., 0.6)] {
            let z = z * d / 2.;
            bar(m, c(x(i), y, z), c(x(i + 1), y, z), r, r, k, 14);
        }
    }
}
/// A ball taller than anyone, for photographs.
fn great_baseball(m: &mut Mesh, p: V) {
    const R: f32 = 1.5;
    part(m, p, E, [0., 0.14, 0.], [3., 0.28, 3.], 0x6a4e39);
    let at = |i: usize, j: usize| {
        let (a, b) = (i as f32 * TAU / 24., (j as f32 / 12. - 0.5) * TAU / 2.);
        let v = V(R * b.cos(), 0.).rot(a);
        pt(p + v, 1.7 + R * b.sin())
    };
    for i in 0..24 {
        for j in 0..12 {
            let c = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            m.quad(c, 0xf0eadc, 1.);
        }
    }
    // The seam is one closed curve on the sphere.
    let seam = |i: i32| {
        let a = i as f32 * TAU / 72.;
        let v = [
            a.cos() * 0.74 + (3. * a).cos() * 0.26,
            a.sin() * 0.74 - (3. * a).sin() * 0.26,
            0.88 * (2. * a).sin(),
        ];
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let k = (R + 0.03) / l;
        [p.0 + v[2] * k, 1.7 + v[1] * k, p.1 + v[0] * k]
    };
    for i in 0..72 {
        bar(m, seam(i), seam(i + 1), 0.05, 0.05, 0xb8302c, 5);
    }
}
fn canopy_tent(m: &mut Mesh, p: V, w: f32, d: f32) {
    let k = if p.0 < 0. { 0x9a4038 } else { PURPLE };
    part(m, p, E, [0., 0.55, 0.], [w - 0.2, 1.1, d - 0.2], 0x6a5a4c);
    part(m, p, E, [0., 1.12, 0.], [w, 0.1, d], 0xbb7244);
    for i in 0..6 {
        let q = p + V(i as f32 * 0.55 - 1.4, 0.7);
        m.drum(q, 1.17, 0.3, 0.15, [0xd8a040, 0x9a4038, CREAM][i % 3], 9);
    }
    for x in [-w / 2. + 0.1, w / 2. - 0.1] {
        for z in [-d / 2. + 0.1, d / 2. - 0.1] {
            part(m, p, E, [x, 1.1, z], [0.09, 2.2, 0.09], CREAM);
        }
    }
    let c = [V(-w, -d), V(w, -d), V(w, d), V(-w, d)].map(|v| v * 0.52);
    for i in 0..4 {
        let (a, b) = (p + c[i], p + c[(i + 1) % 4]);
        m.tri(
            pt(a, 2.05),
            pt(b, 2.05),
            pt(p, 2.6),
            k,
            [0.8, 0.9, 1., 0.94][i],
        );
        m.quad(
            [pt(a, 1.85), pt(b, 1.85), pt(b, 2.05), pt(a, 2.05)],
            CREAM,
            1.,
        );
    }
}
/// Grill, cooler and a folding chair behind a parked car.
fn tailgate(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., 0.7, 0.05, INK, 6);
        bar(m, pt(q, 0.6), pt(q, 0.95), 0.2, 0.42, 0x2c2c30, 12);
        m.glow(|m| m.drum(q, 0.96, 0.01, 0.3, 0xff8040, 12));
        let c = q + V(0.2, 1.2);
        m.bx(pt(c, 0.25), [0.8, 0.5, 0.5], 0x9a4038);
        m.bx(pt(c, 0.54), [0.84, 0.1, 0.54], CREAM);
    });
    person(
        m,
        pt(q + V(0.9, -0.3), 0.),
        V(-1., 0.3).unit(),
        0x6a4c9c,
        false,
    );
}
/// Bands, drains, spilled peanuts and scorecards on everything that is not grass.
fn wear(m: &mut Mesh) {
    for s in [-1., 1.] {
        // A purple line leads round the concourse from gate to gate.
        let path = [
            V(4., 29.6),
            V(20., 30.6),
            V(28., 23.6),
            V(42.6, 9.),
            V(43.7, -30.),
        ];
        for w in path.windows(2) {
            m.line(mirror(w[0], s), mirror(w[1], s), 0.022, 0.4, PURPLE);
        }
        for (x, z) in [
            (24., 29.),
            (33., 21.6),
            (40.6, 14.),
            (45., -16.4),
            (30., 6.),
        ] {
            let q = V(s * x, z);
            m.bx(pt(q, 0.02), [1.1, 0.04, 0.5], INK);
            for i in 0..5 {
                m.bx(
                    pt(q + V(i as f32 * 0.2 - 0.4, 0.), 0.045),
                    [0.06, 0.02, 0.44],
                    STEEL,
                );
            }
        }
        // Bins beside the ways in.
        for (x, z) in [
            (9.6, 39.8),
            (27.4, 40.2),
            (24.6, 24.4),
            (42., 16.),
            (43., -22.),
            (61.2, -5.),
        ] {
            let q = V(s * x, z);
            m.rigid(pt(q, 0.), |m| {
                m.drum(q, 0., 0.95, 0.33, GREEN, 14);
                m.drum(q, 0.95, 0.1, 0.36, PURPLE, 14);
            });
        }
        // Brick floor round the bullpens, and inlaid stars in both squares.
        for z in [-49.4, -33.] {
            m.line(V(s * 28., z), V(s * 44., z), 0.018, 0.5, 0xa85440);
        }
        for r in [1.6, 2.6, 3.6] {
            m.ring(
                V(s * 68., -3.4),
                0.024,
                r,
                0.16,
                [PURPLE, 0xa85440][(s > 0.) as usize],
                40,
            );
        }
        disc(m, V(s * 68., -3.4), 0.021, V(1.1, 1.1), 0xefe3cd, 32);
    }
    for i in 0..230 {
        let f = i as f32;
        let q = V((f * 37.7) % 150. - 75., (f * 23.3) % 100. - 50.);
        let grass = q.0.abs() < 35. && q.1 > -43. && q.0.abs() + q.1 < 29.5;
        if grass {
            continue;
        }
        let v = E.rot(f * 1.9);
        let y = 0.054 + f * 0.00008;
        match i % 4 {
            0 => m.line(q, q + v * 0.5, y, 0.36, 0xf0ead8),
            1 => m.line(q, q + v * 0.3, y, 0.3, 0x8a2c30),
            _ => {
                for j in 0..5 {
                    let p = q + E.rot(j as f32 * 2.4 + f) * (0.16 + 0.1 * j as f32);
                    m.line(p, p + v * 0.13, y, 0.07, 0xb98a4c);
                }
            }
        }
    }
}
fn details(m: &mut Mesh, layout: &[Cover]) {
    // Shuttle to the west, a tour bus to the east.
    for (p, w, d) in cover(layout, 25) {
        if w == 10. {
            shuttle(m, p, w, d);
        } else if w == 5.4 {
            concession(m, p, w, d);
        } else if w == 3. && p.0 < 0. {
            great_baseball(m, p);
        } else if w == 3. {
            // Attendant's booth.
            part(m, p, E, [0., 1.4, 0.], [2.9, 2.8, 2.9], CREAM);
            part(m, p, E, [0., 1.75, 0.], [2.96, 1., 2.4], 0x254458);
            part(m, p, W, [0., 1.75, 0.], [2.96, 1., 2.4], 0x254458);
            part(m, p, E, [0., 3.05, 0.], [3.3, 0.3, 3.3], PURPLE);
            part(m, p, E, [0., 3.6, 1.2], [3., 0.8, 0.12], INK);
            say(m, p, E, [0., 3.6, 1.3], "PARKING", 0.065, 0xffd070);
        }
    }
    for (p, w, d) in cover(layout, 24).filter(|c| c.1 == 4.) {
        canopy_tent(m, p, w, d);
    }
    // Relievers warming up, and a few ushers and fans on the concourse.
    for s in [-1., 1.] {
        let kit = if s < 0. { 0x8c9298 } else { 0xf0ece6 };
        for x in [33.2, 38.2] {
            person(m, pt(V(s * x, -37.6), 0.05), V(0., -1.), kit, false);
        }
        for i in 0..4 {
            person(
                m,
                pt(V(s * (32. + i as f32 * 1.7), -47.6), 0.6),
                W,
                kit,
                true,
            );
        }
        for (x, z, a, k) in [
            (35., 14., 1.6, PURPLE),
            (38.4, 5., 0.4, 0x9a4038),
            (28.6, 22.4, 3.8, 0x4a4658),
            (33.2, 41., 2., PURPLE),
            (12.6, 40.2, 5., 0x7a68a0),
            (4.6, 41.4, 3.4, 0xe9e4da),
            (65.4, 24.4, 1., 0x9a4038),
            (69., 8.2, 4., PURPLE),
        ] {
            person(m, pt(V(s * x, z), 0.), E.rot(a), k, false);
        }
        for (x, z) in [(48.8, 45.), (48.8, 39.6), (61., -23.)] {
            cone(m, V(s * x, z));
        }
        for (x, z) in [
            (48.8, -28.),
            (48.8, -14.2),
            (48.8, 9.4),
            (48.8, 30.),
            (46., 41.),
        ] {
            lamp(m, V(s * x, z));
        }
        // Gloves and balls strewn over the grass.
        for i in 0..26 {
            let f = i as f32 * 2.4;
            let q = V(s * (4. + (f * 3.7) % 26.), -34. + (f * 5.3) % 40.);
            if q.0.abs() - q.1 < 30. {
                m.bx(pt(q, 0.1), [0.17, 0.14, 0.17], CHALK);
            }
        }
    }
}
fn shuttle(m: &mut Mesh, p: V, w: f32, d: f32) {
    let k = if p.0 < 0. { PURPLE } else { 0x2f5a46 };
    part(m, p, E, [0., 0.75, 0.], [w, 0.8, d], k);
    wheels(m, p, E, w - 1.6, d, 0.46);
    let start = m.0.len();
    part(m, p, E, [0., 1.75, 0.], [w - 0.1, 1.3, d - 0.1], 0x254458);
    part(m, p, E, [0., 2.8, 0.], [w, 0.8, d], k);
    for i in 0..8 {
        let x = i as f32 * 1.4 - 4.9;
        part(m, p, E, [x, 1.75, d / 2.], [0.12, 1.3, 0.06], k);
    }
    for x in [-2.6, 2.6] {
        part(m, p, E, [x, 3.22, 0.], [2.2, 0.2, 1.5], 0xb0b2b0);
    }
    let name = if p.0 < 0. {
        "BALLPARK SHUTTLE"
    } else {
        "BREWERY TOURS"
    };
    say(m, p, E, [0., 2.8, d / 2. + 0.05], name, 0.075, 0xffefd4);
    wolf::cutaway(m, start);
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    diamond(m);
    bowl(m);
    outfield(m);
    facade(m, layout);
    on_the_grass(m, layout);
    blocks(m, layout);
    details(m, layout);
    wear(m);
    beyond(m);
}
/// Purple triceratops who leads the crowd from the dugout roof.
fn mascot(m: &mut Mesh, q: V, y: f32, f: V, t: f32) {
    const K: u32 = 0x8a5ac0;
    let hop = (t * 5.).sin().abs() * 0.3;
    let at = |x: f32, h: f32, z: f32| pt(q + f * x + out(f) * z, y + h + hop);
    m.rigid(pt(q, y), |m| {
        for s in [-1., 1.] {
            let k = 0.14 * (t * 5. + s).sin();
            bar(
                m,
                at(0., 0.7, 0.2 * s),
                at(0.08 + k, 0., 0.26 * s),
                0.2,
                0.22,
                K,
                8,
            );
            let up = 0.5 + 0.35 * (t * 7. + s * 1.5).sin();
            bar(
                m,
                at(0.1, 1.2, 0.36 * s),
                at(0.4, 1.2 + up, 0.7 * s),
                0.12,
                0.1,
                K,
                7,
            );
            bar(
                m,
                at(0.3, 2.1, 0.17 * s),
                at(0.62, 2.45, 0.24 * s),
                0.07,
                0.01,
                CREAM,
                6,
            );
        }
        bar(
            m,
            at(0., 0.6, 0.),
            at(0., 1.4, 0.),
            0.46,
            0.34,
            0xf0ece6,
            10,
        );
        bar(
            m,
            at(-0.08, 1.75, 0.),
            at(-0.16, 1.95, 0.),
            0.62,
            0.66,
            0x6c3fa0,
            12,
        );
        bar(m, at(0., 1.6, 0.), at(0.5, 1.7, 0.), 0.36, 0.24, K, 10);
        bar(
            m,
            at(0.5, 1.8, 0.),
            at(0.68, 2.05, 0.),
            0.07,
            0.01,
            CREAM,
            6,
        );
        bar(m, at(-0.4, 0.8, 0.), at(-1.1, 0.35, 0.), 0.24, 0.05, K, 7);
    });
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    let u = V(1., -1.).unit();
    let q = SEATS + u * (7.7 + 3. * (t * 0.5).sin()) + V(0.8, 0.8);
    mascot(m, mirror(q, -1.), 1.2, V(1., -0.7).unit(), t);
    // Jets in the rock garden.
    for s in [-1., 1.] {
        for i in 0..5 {
            let p = V(s * 7.4 + (i as f32 - 2.) * 0.8, -47.8);
            let h = 2. + 0.8 * (t * 2.2 + i as f32 * 1.1).sin();
            bar(m, pt(p, 0.05), pt(p, h), 0.09, 0.02, 0xc2f9ff, 5);
            for j in 0..3 {
                let v = (t * 1.3 + (i * 3 + j) as f32 * 0.37).fract();
                let d = V(0.7 * v, 0.).rot(j as f32 * 2.1 + i as f32);
                m.bx(pt(p + d, h * (1. - v * v)), [0.08, 0.12, 0.08], 0xc2f9ff);
            }
        }
    }
    // Flags in the evening wind, in the colors of the state.
    for (p, y) in [(V(-6.6, 36.), 9.4), (V(6.6, 36.), 9.4), (V(0., -63.5), 8.)] {
        m.drum(p, y, 4., 0.05, 0xc9ced2, 6);
        let at = |i: usize, h: f32| {
            let w = 0.05 * i as f32 * (t * 5. - i as f32 * 0.9).sin();
            [p.0 + 0.06 + i as f32 * 0.4, y + 4. - h, p.1 + w]
        };
        for i in 0..6 {
            for (j, k) in [0x2b4f9c, 0xf4f0e6, 0x2b4f9c].into_iter().enumerate() {
                let k = if j == 1 && (1..3).contains(&i) {
                    0xb8302c
                } else {
                    k
                };
                let h = j as f32 * 0.5;
                m.quad(
                    [at(i, h), at(i + 1, h), at(i + 1, h + 0.5), at(i, h + 0.5)],
                    k,
                    1.,
                );
            }
        }
    }
    // Pennants of the crowd on the Rockpile go round in a wave.
    for i in 0..28 {
        let x = i as f32 - 13.5;
        let lift = (t * 1.6 - x * 0.22).sin().max(0.) * 0.9;
        let y = 5.4 + (i % 3) as f32 * 1.1 + lift;
        let z = -56. - (i % 3) as f32 * 2.2;
        m.bx([x, y, z], [0.5, 0.36, 0.05], [PURPLE, 0xf0ece6][i % 2]);
    }
    // Bulbs run around the scoreboard.
    m.glow(|m| {
        for i in 0..40 {
            if (i + (t * 6.) as i32) % 4 == 0 {
                let x = i as f32 * 0.52 - 40.1;
                m.bx([x, 7.3, -53.3], [0.2, 0.2, 0.1], LIT);
            }
        }
    });
    lights.push(light(
        V(-30., -50.),
        6.,
        12.,
        0xc0a0ff,
        14. + 3. * (t * 2.).sin(),
    ));
}
