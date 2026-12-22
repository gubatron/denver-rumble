use super::colfax::{festoon, on, part};
use super::confluence::{figure, hash, moved};
use super::zoo::{Paving, Toy, board, disc, lamp, outside, put, rod, shrub, toy};
use super::*;
use crate::render::denver::lettering;
use crate::render::red_rocks::{fin, stage};
use std::f32::consts::{PI, TAU};
/// The amphitheatre between its two monoliths, and the park around it.
pub(super) const SCENE: Scene = Scene {
    focus: V(-7., -21.4),
    reach: 39.,
    signs: &[
        (0., -21., 6., 17., 0xff9040),
        (-6., -18., 4., 11., 0xff3a7a),
        (6., -18., 4., 11., 0xffa030),
        (0., 48., 4., 13., 0xffc080),
        (-54., -22., 4., 12., 0xffb060),
        (54., -22., 4., 12., 0xffb060),
        (-59., 24., 4., 10., 0xffc080),
        (0., 11., 3., 8., 0xb080ff),
    ],
    build,
    live,
};
const E: V = V(1., 0.);
const S: V = V(0., 1.);
/// Sandstone from the shade up to the sunlit edge.
const RED: [u32; 7] = [
    0x923c2c, 0xbc583b, 0xa9462a, 0xc76842, 0xb64d30, 0xd96c42, 0xab492f,
];
const PALE: u32 = 0xc99a78;
const SLAB: u32 = 0xb58667;
const STONE: u32 = 0xa9745a;
const ADOBE: u32 = 0xc98660;
const LOG: u32 = 0x67442e;
const PLANK: u32 = 0xe4a566;
const INK: u32 = 0x23262b;
const STEEL: u32 = 0x91959c;
const GLASS: u32 = 0x254458;
const CREAM: u32 = 0xf4e3c4;
const SAGE: u32 = 0x8f9466;
const STRAW: u32 = 0xc2a25e;
const PAINTS: [u32; 6] = [0x8e2320, 0xd9d2c0, 0x35564a, 0x23486c, 0xb9c2c8, 0x5a3a2c];
const SHIRTS: [u32; 7] = [
    0x8a3a34, 0x5a6a4c, 0x6a5a7f, 0xb08a6f, 0x405078, 0xc8bca8, 0x9a5a43,
];

fn build(m: &mut Mesh, layout: &[Cover]) {
    let roads = grounds(m, layout);
    seats(m);
    moved(m, V(0., -3.4), stage);
    band(m);
    let start = m.0.len();
    house(m);
    wolf::cutaway(m, start);
    for side in [-1., 1.] {
        monolith(m, side);
    }
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        piece(m, i, p, r, k);
    }
    trading_post(m);
    ridge_slab(m);
    visitor_center(m);
    dressing(m);
    scatter(m, layout, &roads);
    beyond(m, &roads);
}
fn piece(m: &mut Mesh, i: usize, p: V, r: V, k: u8) {
    let west = p.0 < 0.;
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let is = |a: f32, b: f32| (w - a).abs() < 0.05 && (d - b).abs() < 0.05;
    match k {
        // Drawn elsewhere: monoliths, stage, buildings and shared cover.
        1..=21 | 29 | 30 => {}
        28 if d < 2. => {}
        27 | 28 if p.0.abs() < 38. && p.0.abs() > 30. => {}
        26 | 27 if is(15., 11.) || is(8., 6.) || p.0 == 0. => {}
        22 if is(12., 0.8) => barrier(m, p, r),
        22 if is(2.4, 4.) || is(6., 2.4) => planter(m, p, r),
        22 if is(3., 3.) => {
            if west {
                cactus_bed(m, p, r)
            } else {
                dig(m, p, r)
            }
        }
        22 if p.1 < -48. && p.0.abs() < 20. => barrier(m, p, r),
        22 => {
            if i % 3 == 1 && !is(5., 1.2) {
                log(m, p, r)
            } else {
                wall(m, p, r)
            }
        }
        23 if is(2.4, 1.6) && p.1 < -36. && p.0.abs() < 20. => cases(m, p, r),
        23 if is(4.6, 2.) && west => {
            let n = (p.0 * 1.3 - p.1 * 2.7).abs() as usize;
            let f = if n % 2 == 0 { 1. } else { -1. };
            street::car(m, p, V(f, 0.), PAINTS[i % 6], 0., false);
        }
        24 if is(4.4, 2.2) => generator(m, p, r),
        25 if is(6., 3.4) => mixing(m, p, r),
        25 if is(2.6, 12.) => semi(m, p, west),
        25 if is(11., 2.6) && p.1 < 0. => {
            coach(m, p, r, if west { 0x3a2c46 } else { 0x5a2420 }, "ON TOUR")
        }
        25 if is(11., 2.6) && west => coach(m, p, r, 0xd8cdb8, "PARK SHUTTLE"),
        25 if is(4., 3.) && (west || p.1 < 0.) => canopy(m, p, r, west),
        25 if is(6., 2.6) => {
            if west {
                rugs(m, p, r)
            } else {
                stegosaurus(m, p, r)
            }
        }
        25 if is(6.3, 2.5) => {
            let (k, name) = if west {
                (0xa8482a, "GREEN CHILE")
            } else {
                (0x4a6a58, "BURRITOS")
            };
            let start = m.0.len();
            city_park::truck(m, p, E, k, name);
            wolf::cutaway(m, start);
        }
        26.. => butte(m, p, r, roof_height(k)),
        23 if is(4.6, 2.) && i % 3 == 0 => {
            // Fallen blocks, or a stack of felled pine.
            for (x, w, d) in [(-1.5, 0.8, 0.94), (0., 0.78, 1.), (1.52, 0.76, 0.9)] {
                crag(m, p + V(x, 0.), V(w, d), 1.7, 0.5 * x);
            }
        }
        23 if is(4.6, 2.) && i % 3 == 1 => {
            for (z, y) in [
                (-0.62, 0.38),
                (0., 0.38),
                (0.62, 0.38),
                (-0.32, 0.92),
                (0.32, 0.92),
                (0., 1.38),
            ] {
                let c = |x: f32| pt(p + V(x, z), y);
                rod(
                    m,
                    c(-2.28),
                    c(2.28),
                    0.33,
                    0.31,
                    [LOG, 0x603e26, 0x6a4e39][(y * 5.) as usize % 3],
                    11,
                );
                rod(m, c(-2.2), c(-2.3), 0.27, 0.27, 0xbb8851, 11);
            }
        }
        24.. => {
            foot(m, p, r);
            let start = m.0.len();
            crag(m, p, r, roof_height(k), 0.3 * p.0.signum());
            wolf::cutaway(m, start);
        }
        _ => crag(m, p, r, roof_height(k), 0.3 * p.0.signum()),
    }
}

// Rock. The beds dip the same way everywhere, as they do in the park.

/// A long rock with a rough outline. `shape` gives both sides, the height of the
/// shoulders and how far the crest rises above them, at any point along it.
fn ridge(
    m: &mut Mesh,
    (a, b): (f32, f32),
    shape: &dyn Fn(f32) -> [f32; 4],
    lean: f32,
    turn: bool,
    seed: f32,
) {
    const J: usize = 46;
    // The far hogback can be coarse.
    let step = if b - a > 100. { 2.6 } else { 0.62 };
    let n = ((b - a) / step).ceil().max(3.) as usize;
    let bed = |t: f32, y: f32| y + 0.32 * t + 0.3 * (t * 0.55 + seed).sin();
    let at = |i: usize, j: usize| {
        let t = a + (b - a) * i as f32 / n as f32;
        let [lo, hi, h, crest] = shape(t);
        let end = 1. - ((t - a).min(b - t) / 1.6).min(1.);
        let end = 1. - 0.34 * end * end;
        let k = j as f32 / J as f32;
        let (u, y) = if k < 0.38 {
            let v = k / 0.38;
            (-1. + 0.12 * v * v, 0.92 * v)
        } else if k > 0.62 {
            let v = (1. - k) / 0.38;
            (1. - 0.12 * v * v, 0.92 * v)
        } else {
            let s = (k - 0.38) / 0.24;
            (
                -0.88 + 1.76 * s,
                0.92 + 0.08 * (PI * s).sin().max(0.).sqrt(),
            )
        };
        let peak = (1. - (u - 0.1).abs() * 1.35).max(0.);
        let rough = 0.35 * (t * 2.3 + seed * 3.).sin() * peak;
        let y = (h * y + (crest + rough) * peak) * (0.5 + 0.5 * end);
        let ledge = 0.13 * (bed(t, y) * 2.7).sin() + 0.16 * (t * 1.7 + seed).sin() - 0.2;
        let x = (lo + hi) / 2. + u * end * ((hi - lo) / 2. + ledge) + lean * (y / 10.).powi(2);
        let z = t + 0.2 * (j as f32 * 0.9 + seed).sin() * end;
        if turn { [z, y, x] } else { [x, y, z] }
    };
    let color = |i: usize, j: usize, p: Pt| {
        let t = if turn { p[0] } else { p[2] };
        let layer = (bed(t, p[1]) / 0.62).floor() as i32;
        let k = RED[(layer * 3).rem_euclid(7) as usize];
        // Lichen and dust on the flat parts, stains running down the walls.
        let top = j > J * 2 / 5 && j < J * 3 / 5;
        let s = if top { 1.08 } else { 0.86 } + 0.2 * hash(i, layer.unsigned_abs() as usize);
        (
            if top {
                [0xd96c42, 0xc76842][layer.rem_euclid(2) as usize]
            } else {
                k
            },
            s,
        )
    };
    for i in 0..n {
        for j in 0..J {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let (k, s) = color(i, j, q[0]);
            m.quad(q, k, s);
        }
    }
    for i in [0, n] {
        // Close the ends with rings that step in towards the middle.
        for j in 0..J / 2 {
            let q = [at(i, j), at(i, j + 1), at(i, J - j - 1), at(i, J - j)];
            let (k, s) = color(i, j, q[0]);
            m.quad(q, k, s);
        }
    }
}
/// Solid foot that stays when the rest of a tall rock fades.
fn foot(m: &mut Mesh, p: V, r: V) {
    crag(m, p, r - V(0.12, 0.12), 0.9, 0.3);
}
fn monolith(m: &mut Mesh, side: f32) {
    let ship = side > 0.;
    // Both sides stand on the same cover. Only the skyline differs.
    let steps: [(f32, f32, f32, f32); 5] = [
        (-13., 28.5, 37.9, 8.),
        (-4., 28., 40., 12.),
        (3., 28.1, 39.1, 10.),
        (14.4, 28.5, 37.5, 8.),
        (99., 29.4, 35.8, 6.),
    ];
    let shape = |z: f32| {
        let mut out = [0.; 4];
        for i in -3..=3 {
            let q = z + i as f32 * 0.4;
            let s = steps.iter().find(|s| q < s.0).unwrap();
            for (o, v) in out.iter_mut().zip([s.1, s.2, s.3]) {
                *o += v / 7.;
            }
        }
        let crest = if ship {
            // A ship going down by the stern, bow towards the stage.
            8.5 * (-((z + 11.) / 5.5).powi(2)).exp() + 2.5 * (-((z - 9.) / 3.).powi(2)).exp()
        } else {
            5. * (-((z + 6.) / 6.).powi(2)).exp()
                + 3.4 * (-((z + 16.) / 2.2).powi(2)).exp()
                + 4. * (-((z - 11.) / 3.).powi(2)).exp()
        };
        let [lo, hi, h, _] = out;
        if ship {
            [lo, hi, h, crest]
        } else {
            [-hi, -lo, h, crest]
        }
    };
    for (z, x, r) in [
        (-17., 33.2, V(4.7, 4.)),
        (-8.5, 34., V(6., 4.5)),
        (-0.5, 33.6, V(5.5, 3.5)),
        (10., 33., V(4.5, 4.4)),
        (16.4, 32.6, V(3.2, 2.)),
    ] {
        foot(m, V(x * side, z), r);
    }
    let start = m.0.len();
    let lean = if ship { 1.1 } else { 0.7 };
    ridge(m, (-21., 3.), &shape, lean, false, side * 2.);
    ridge(m, (5.6, 18.4), &shape, lean * 0.6, false, side * 5.);
    // Junipers find a hold wherever sand gathers.
    for (x, z, h) in [
        (30.6, -18., 8.),
        (30.8, -3., 11.2),
        (36.6, 0.6, 9.8),
        (30.8, 8., 7.8),
        (35.4, 13., 7.8),
        (31.4, 16.6, 5.8),
    ] {
        juniper(m, V(x * side, z), h - 0.3, 1.8);
    }
    wolf::cutaway(m, start);
    // Steps through the cleft, and names in case anyone asks.
    for i in 0..9 {
        let x = (28.6 + i as f32 * 1.1) * side;
        m.bx([x, 0.012, 4.3], [0.96, 0.03, 2.2], [SLAB, PALE][i % 2]);
    }
    let name = if ship { "SHIP ROCK" } else { "CREATION ROCK" };
    board(m, V(33. * side, 19.4), 1., name, 0.07, 0x5a3324);
}
/// Freestanding rock taller than a jump.
fn butte(m: &mut Mesh, p: V, r: V, h: f32) {
    foot(m, p, r);
    let turn = r.0 > r.1;
    let (c, l, w) = if turn {
        (p.1, r.0, r.1)
    } else {
        (p.0, r.1, r.0)
    };
    let mid = if turn { p.0 } else { p.1 };
    let seed = p.0 * 0.7 + p.1;
    let off = l * 0.4 * seed.sin();
    let start = m.0.len();
    let shape = |t: f32| {
        let d = (t - mid - off) / (l * 0.55);
        [c - w, c + w, h, h * 0.42 * (-d * d).exp()]
    };
    ridge(m, (mid - l, mid + l), &shape, 0.5, turn, seed);
    wolf::cutaway(m, start);
}
/// Low rock with a flat top to stand on.
fn crag(m: &mut Mesh, p: V, r: V, h: f32, dip: f32) {
    const N: usize = 22;
    let seed = p.0 * 0.37 + p.1 * 1.3;
    let rows = (h / 0.34).ceil().max(2.) as usize;
    let at = |i: usize, j: usize| {
        let y = i as f32 / rows as f32;
        let a = V(1., 0.).rot(TAU * (j % N) as f32 / N as f32);
        let q = (a.0.abs().powf(3.4) + a.1.abs().powf(3.4)).powf(-1. / 3.4);
        let g = (j % N) as f32;
        let bed = y * h + dip * a.0 * r.0;
        let s = 0.98
            + 0.05 * (g * 2.3 + seed).sin()
            + 0.04 * (g * 0.9 + seed * 2.).sin()
            + 0.03 * (bed * 5. + seed).sin()
            - 0.2 * y.powi(5);
        pt(p + V(a.0 * r.0, a.1 * r.1) * (q * s), y * h)
    };
    for j in 0..N {
        for i in 0..rows {
            let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            let bed = q[0][1] + dip * (q[0][0] - p.0) + seed;
            let k = RED[(bed / 0.36).floor().rem_euclid(7.) as usize];
            m.quad(q, k, 0.88 + 0.2 * hash(i, j));
        }
        // The top is a sheet of worn beds, level enough to stand on.
        let inner = |j: usize, u: f32| {
            let q = at(rows, j);
            let u = u * (0.9 + 0.2 * hash(j % N, 6));
            [p.0 + (q[0] - p.0) * u, h, p.1 + (q[2] - p.1) * u]
        };
        for i in 0..4 {
            let (u, w) = (1. - i as f32 * 0.24, 1. - (i + 1) as f32 * 0.24);
            let edge = |j: usize, u: f32| if u == 1. { at(rows, j) } else { inner(j, u) };
            let q = [edge(j, u), edge(j + 1, u), inner(j + 1, w), inner(j, w)];
            m.quad(q, [0xd96c42, 0xc76842][i % 2], 0.96 + 0.1 * hash(i + 9, j));
        }
        m.tri(pt(p, h), inner(j, 0.04), inner(j + 1, 0.04), 0xd96c42, 1.);
    }
}

// Ground.

/// Rounded path of constant width. Remembers where it runs.
fn path(m: &mut Mesh, all: &mut Paving, points: &[V], w: f32, y: f32, k: u32) -> Vec<V> {
    let mut line = points.to_vec();
    for _ in 0..3 {
        let mut next = vec![line[0]];
        for p in line.windows(2) {
            next.push(p[0] + (p[1] - p[0]) * 0.25);
            next.push(p[0] + (p[1] - p[0]) * 0.75);
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    strip(m, &line, 0., w, y, k);
    all.extend(line.windows(2).map(|p| (p[0], p[1], w * 0.5, 0)));
    line
}
/// Band beside a line, `off` to its left.
fn strip(m: &mut Mesh, line: &[V], off: f32, w: f32, y: f32, k: u32) {
    let last = line.len() - 1;
    let side = |i: usize| {
        let d = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
        V(-d.1, d.0).unit()
    };
    for i in 0..last {
        let (a, b, u, v) = (line[i], line[i + 1], side(i), side(i + 1));
        let q = [
            a + u * (off + w / 2.),
            b + v * (off + w / 2.),
            b + v * (off - w / 2.),
            a + u * (off - w / 2.),
        ];
        m.quad(q.map(|p| pt(p, y)), k, 1.);
    }
}
fn patch(m: &mut Mesh, q: V, r: f32, y: f32, k: u32) {
    const N: usize = 34;
    let v = |i: usize, s: f32| {
        let a = (i % N) as f32 * TAU / N as f32;
        let w = 0.8 + 0.16 * (a * 2. + q.0).sin() + 0.1 * (a * 5. + q.1).sin();
        let w = w + 0.09 * hash(i % N, q.0.abs() as usize);
        pt(q + V(r * s * w * 1.2, 0.).rot(a), y)
    };
    for i in 0..N {
        m.tri(pt(q, y), v(i, 0.8), v(i + 1, 0.8), k, 0.95);
        // Turf thins out in teeth.
        let tip = v(i, 0.86 + 0.12 * hash(i, 5));
        m.tri(v(i, 0.8), v(i + 1, 0.8), tip, k, 0.9);
    }
}
fn grounds(m: &mut Mesh, layout: &[Cover]) -> Paving {
    // Meadow and bare rock in patches that never touch each other.
    for i in -11i32..=11 {
        for j in -8i32..=8 {
            let n = (i * 31 + j * 17).unsigned_abs() as usize;
            let q = V(
                i as f32 * 9.4 + 2.4 * hash(n, 1) - 1.2,
                j as f32 * 9.4 + 2.4 * hash(n, 2) - 1.2,
            );
            if q.0.abs() < 27. && (-20. ..34.).contains(&q.1) {
                continue;
            }
            let k = [0x629740, 0xa66143, 0x558b44, 0xa66143, 0x77aa52][(n + n / 7) % 5];
            patch(m, q, 3.1 + 0.6 * hash(n, 3), 0.006, k);
        }
    }
    // Thin edges of the rock beds step down the hillside, broken by soil.
    for i in 0..26 {
        let c = i as f32 * 5.6 - 72.;
        for side in [-1., 1.] {
            for part in 0..7 {
                let n = i * 7 + part;
                if hash(n, 21) < 0.45 {
                    continue;
                }
                let x0 = 40. + part as f32 * 9.4 + 5. * hash(n, 22);
                let at = |j: usize| {
                    let x = x0 + j as f32 * 0.8;
                    let wave = 1.6 * (x * 0.23 + c * side).sin() + 0.3 * hash(n, j);
                    V(x * side, c + wave)
                };
                for j in 0..8 {
                    let w = 0.34 * (1. - (j as f32 / 4. - 0.9).abs()).max(0.12);
                    m.line(at(j), at(j + 1), 0.013, w, 0x903729);
                    let lip = S * (w * 0.5 + 0.06);
                    m.line(at(j) - lip, at(j + 1) - lip, 0.013, 0.12, 0xf7995e);
                }
            }
        }
    }
    let all = &mut vec![];
    let dirt = 0xd19a6c;
    // Hiking trails to the east, foot paths to the west.
    for side in [-1., 1.] {
        let p = |line: &[(f32, f32)]| line.iter().map(|q| V(q.0 * side, q.1)).collect::<Vec<_>>();
        for line in [
            &[
                (50., 13.),
                (58., 5.),
                (68., 3.),
                (70., -12.),
                (62., -21.),
                (50., -21.),
                (46., -20.),
            ][..],
            &[
                (70., -12.),
                (71., -26.),
                (71.6, -40.),
                (62., -45.6),
                (50., -39.6),
                (41., -39.),
            ],
            &[
                (48., 6.),
                (58., 12.6),
                (70., 13.),
                (75., 25.),
                (69., 31.6),
                (56., 32.6),
                (40., 31.6),
            ],
            &[(69., 31.6), (72., 40.), (65., 47.), (52., 47.), (40., 43.)],
            &[(40.6, -10.), (41., 4.3), (27., 4.3)],
            &[(75., 25.), (98., 30.)],
            &[(71.6, -40.), (99., -52.)],
        ] {
            path(m, all, &p(line), 2.2, 0.02, dirt);
        }
        if side < 0. {
            // The car park.
            m.bx([-57., 0., 29.], [32., 0.054, 25.], 0x56505a);
            for z in [24.8, 32.4] {
                // One way round, and oil where engines ticked over.
                for i in 0..4 {
                    let q = V(-48. - i as f32 * 6.8, z);
                    let d = V(if z < 30. { -1. } else { 1. }, 0.);
                    m.line(q - d, q + d * 0.5, 0.033, 0.16, 0xd8cdb8);
                    let tip = pt(q + d * 1.2, 0.033);
                    let (a, b) = (q + d * 0.4 - S * 0.4, q + d * 0.4 + S * 0.4);
                    m.tri(tip, pt(a, 0.033), pt(b, 0.033), 0xd8cdb8, 1.);
                    let oil = q + V(2.6, 1.9);
                    disc(m, oil, 0.032, V(0.8, 0.5 + 0.2 * hash(i, 2)), 0x404851, 14);
                }
            }
            disc(m, V(-43., 36.), 0.035, V(4.4, 3.2), 0xa66143, 30);
            for z in [21., 28.6, 36.2] {
                for i in 0..5 {
                    let x = -42.6 - i as f32 * 6.8;
                    m.line(V(x, z - 2.4), V(x, z + 2.4), 0.033, 0.12, 0xd8cdb8);
                }
            }
        } else {
            m.bx([54., 0., -20.6], [18., 0.054, 6.4], SLAB);
        }
        m.bx([55. * side, 0.002, -21.6], [20., 0.06, 5.], SLAB);
        for i in 0..10 {
            let x = (46. + i as f32 * 2.) * side;
            m.line(V(x, -24.), V(x, -19.2), 0.038, 0.06, STONE);
        }
    }
    // Backstage yard, then the top plaza.
    for (c, r) in [(V(0., -40.), V(27., 9.)), (V(0., 41.), V(25., 10.6))] {
        m.bx(
            pt(c, 0.),
            [r.0 * 2., 0.068, r.1 * 2.],
            if c.1 < 0. { 0x56505a } else { SLAB },
        );
        if c.1 > 0. {
            for i in 0..=20 {
                let u = i as f32 / 10. - 1.;
                m.line(c + V(u * r.0, -r.1), c + V(u * r.0, r.1), 0.04, 0.06, STONE);
                if i <= 8 {
                    let z = c.1 + (i as f32 / 4. - 1.) * r.1;
                    m.line(V(-r.0, z), V(r.0, z), 0.04, 0.06, STONE);
                }
            }
        }
    }
    for i in 0..7 {
        // Loading bays.
        let x = i as f32 * 4.4 - 13.2;
        m.line(V(x, -48.6), V(x, -34.), 0.041, 0.12, 0xd8cdb8);
    }
    // The road winds from the plaza down to the stage door on either side.
    let road = [
        (30., 66.),
        (32., 53.),
        (36.6, 42.),
        (36.6, 30.),
        (40., 19.),
        (48., 13.4),
        (48.4, 3.),
        (46.6, -6.),
        (45.6, -15.),
        (38., -23.),
        (36., -36.),
        (33.4, -49.),
        (38., -62.),
        (50., -84.),
    ];
    for side in [-1., 1.] {
        let line: Vec<_> = road.iter().map(|q| V(q.0 * side, q.1)).collect();
        for (w, y, k) in [(5.8, 0.046, 0xc08a66), (4.7, 0.053, 0x494f54)] {
            let line = path(m, all, &line, w, y, k);
            if k == 0x494f54 {
                for s in [-1., 1.] {
                    strip(m, &line, s * 2.1, 0.09, 0.06, CREAM);
                    strip(m, &line, s * 0.1, 0.07, 0.06, 0xc8963c);
                }
            }
        }
    }
    let line = path(
        m,
        all,
        &[V(-31.4, 54.), V(0., 54.4), V(31.4, 54.)],
        4.7,
        0.053,
        0x494f54,
    );
    strip(m, &line, 0., 0.09, 0.06, 0xc8963c);
    path(
        m,
        all,
        &[V(-35., -31.6), V(-27., -33.2), V(27., -33.2), V(35., -31.6)],
        3.,
        0.053,
        0x56505a,
    );
    // Crosswalks where the trails meet the road.
    for side in [-1., 1.] {
        for i in 0..6 {
            let q = V((46.4 + i as f32 * 0.75) * side, 4.);
            m.line(q - S * 0.8, q + S * 0.8, 0.067, 0.4, CREAM);
        }
    }
    // Lamps along the plaza and the road, clear of the cover.
    for side in [-1., 1.] {
        for (x, z) in [
            (24., 28.2),
            (13., 36.2),
            (24., 47.6),
            (6., 48.4),
            (40.4, 34.),
            (43., 15.4),
            (51.6, 5.),
            (49.6, -8.6),
            (42.6, -20.2),
            (39.4, -38.),
            (47., -23.4),
            (64., -22.4),
            (25.6, -37.),
            (62., 25.),
            (49., 32.6),
        ] {
            let q = V(x * side, z);
            if layout.iter().all(|&Cover(p, r, _)| {
                (q.0 - p.0).abs() > r.0 + 0.3 || (q.1 - p.1).abs() > r.1 + 0.3
            }) {
                lamp(m, q);
            }
        }
    }
    std::mem::take(all)
}
/// Rows of planks on stone treads, dark under each lip so they seem to climb.
fn seats(m: &mut Mesh) {
    m.bx([0., 0., -12.9], [44., 0.03, 7.6], 0x9a7a68);
    for i in 0..26 {
        let z = i as f32 * 1.45 - 8.6;
        let half = 19.6 + i as f32 * 0.08;
        m.bx(
            [0., 0., z],
            [half * 2., 0.02, 1.45],
            [0xb98763, 0xa97656][i % 2],
        );
        m.line(V(-half, z + 0.6), V(half, z + 0.6), 0.017, 0.2, 0x5a3024);
        for x in [-14.3, 0., 14.3] {
            let w = if x == 0. { 6.3 } else { 5.2 };
            let w = if x == 0. { w } else { w + i as f32 * 0.04 };
            for k in 0..2 {
                let z = z + 0.2 + k as f32 * 0.21;
                m.line(V(x - w, z), V(x + w, z), 0.026, 0.17, 0xbb7244);
            }
        }
        for x in [-7.7, 7.7] {
            // Aisle steps with a lit nosing.
            m.bx([x, 0.012, z], [1.7, 0.03, 1.2], PALE);
            m.line(
                V(x - 0.8, z + 0.52),
                V(x + 0.8, z + 0.52),
                0.034,
                0.07,
                0xffb038,
            );
        }
    }
    for side in [-1., 1.] {
        // Long stairs between the planters and the rocks.
        for i in 0..44 {
            let z = i as f32 * 1.02 - 16.;
            m.bx(
                [23.9 * side, 0., z],
                [7.6, 0.024, 1.],
                [SLAB, 0xa87a5c][i % 2],
            );
            m.line(
                V(20.2 * side, z + 0.5),
                V(27.7 * side, z + 0.5),
                0.02,
                0.09,
                0x6a3a2a,
            );
        }
    }
}

// The stage.

fn band(m: &mut Mesh) {
    let y = 1.19;
    m.bx([0., y, -22.6], [7., 0.04, 4.], 0x7a2c30);
    m.bx([0., y + 0.02, -22.6], [6.4, 0.04, 3.4], 0xa8643c);
    m.rigid([0., y, -23.6], |m| {
        // Drums.
        let q = V(0., -23.6);
        rod(
            m,
            pt(q + V(0., -0.2), y + 0.6),
            pt(q + V(0., 0.5), y + 0.6),
            0.55,
            0.55,
            0x8e2320,
            16,
        );
        rod(
            m,
            pt(q + V(0., 0.5), y + 0.6),
            pt(q + V(0., 0.53), y + 0.6),
            0.48,
            0.48,
            CREAM,
            16,
        );
        for (x, z, h, r) in [
            (-0.9, 0.2, 0.7, 0.32),
            (0.95, 0.1, 0.62, 0.38),
            (-0.35, 0., 1.2, 0.26),
            (0.35, 0., 1.2, 0.26),
        ] {
            rod(
                m,
                pt(q + V(x, z), y + h - 0.3),
                pt(q + V(x, z), y + h),
                r,
                r,
                0xb0483a,
                12,
            );
            disc(m, q + V(x, z), y + h + 0.01, V(r, r) * 0.9, CREAM, 12);
        }
        for (x, z, h) in [(-1.3, 0.4, 1.3), (1.35, 0.3, 1.5), (1., -0.6, 1.7)] {
            rod(
                m,
                pt(q + V(x, z), y),
                pt(q + V(x, z), y + h),
                0.03,
                0.03,
                STEEL,
                5,
            );
            disc(m, q + V(x, z), y + h, V(0.45, 0.45), 0xb8893c, 14);
        }
    });
    for x in [-5.4, -3.8, 3.8, 5.4] {
        m.rigid([x, y, -24.6], |m| {
            m.bx([x, y + 0.6, -24.6], [1.2, 1.2, 0.6], INK);
            m.bx([x, y + 0.5, -24.28], [1., 0.8, 0.05], 0x5a5048);
            m.bx([x, y + 1.4, -24.6], [1.1, 0.4, 0.5], INK);
        });
    }
    for x in [-3., 0., 3.] {
        m.rigid([x, y, -20.4], |m| {
            rod(m, [x, y, -20.4], [x, y + 1.5, -20.4], 0.03, 0.03, STEEL, 5);
            rod(
                m,
                [x, y + 1.5, -20.4],
                [x, y + 1.6, -20.1],
                0.05,
                0.08,
                INK,
                6,
            );
            m.oriented([x + 0.2, y + 0.18, -18.6], [0.9, 0.36, 0.5], INK, E);
        });
        // Guitars wait on their stands.
        let q = V(x + 1.3, -22.4);
        m.rigid(pt(q, y), |m| {
            let k = [0xa8362a, 0xc98a4a, 0x3a5a4a][(x + 3.) as usize / 3];
            rod(
                m,
                pt(q, y + 0.35),
                pt(q + V(0., 0.12), y + 0.4),
                0.27,
                0.25,
                k,
                10,
            );
            rod(
                m,
                pt(q, y + 0.5),
                pt(q + V(0., -0.2), y + 1.35),
                0.04,
                0.03,
                LOG,
                5,
            );
        });
    }
}
/// Stone stage house behind the mural.
fn house(m: &mut Mesh) {
    m.bx([0., 4.8, -29.2], [21., 9.6, 4.2], STONE);
    m.bx([0., 9.75, -29.], [21.4, 0.5, 4.8], 0x7a4636);
    m.bx([0., 10.02, -29.], [20.6, 0.08, 4.2], 0x6a5a58);
    for i in 0..9 {
        let x = i as f32 * 2.4 - 9.6;
        m.bx([x, 4.6, -31.34], [0.5, 9., 0.2], 0x8e5642);
    }
    for i in 0..18 {
        // Rough courses on the west wall, which the camera sees.
        let y = 0.3 + i as f32 * 0.53;
        for j in 0..3 {
            let z = -30.6 + j as f32 * 1.4 + 0.3 * (i % 2) as f32;
            m.bx(
                [-10.52, y, z],
                [0.12, 0.46, 1.3],
                [STONE, 0x9a6248, 0xbb8868][(i + j * 2) % 3],
            );
        }
    }
    for x in [-7., -2., 4., 8.] {
        m.bx([x, 10.4, -29.4], [1.8, 0.7, 1.3], STEEL);
        m.drum(V(x, -29.4), 10.75, 0.06, 0.5, INK, 12);
    }
}
fn barrier(m: &mut Mesh, p: V, r: V) {
    let n = (r.0 / 0.75).round();
    for i in 0..n as usize {
        let w = r.0 * 2. / n;
        let q = p + V(w * (i as f32 + 0.5) - r.0, 0.);
        m.bx(pt(q, 0.62), [w - 0.08, 1.1, r.1 * 0.7], 0x6a6f78);
        m.bx(pt(q, 1.14), [w - 0.04, 0.12, r.1 * 2.], 0x9a8f86);
        m.bx(pt(q, 0.06), [w - 0.04, 0.12, r.1 * 2.], 0x9a8f86);
        for s in [-1., 1.] {
            m.bx(
                pt(q + V(0., s * r.1 * 0.72), 0.62),
                [w * 0.7, 0.5, 0.04],
                INK,
            );
        }
    }
}
fn cases(m: &mut Mesh, p: V, r: V) {
    for (x, y, h) in [
        (-0.5, 0., 0.95),
        (0.5, 0., 0.95),
        (-0.5, 0.95, 0.75),
        (0.5, 0.95, 0.75),
    ] {
        let q = p + V(x * r.0, 0.);
        let k = if x * y < 0. { 0x3a3440 } else { 0x2a2c34 };
        m.bx(pt(q, y + h / 2.), [r.0 - 0.06, h - 0.03, r.1 * 2.], k);
        for e in [0.05, h - 0.05] {
            m.bx(pt(q, y + e), [r.0 - 0.02, 0.07, r.1 * 2. + 0.05], 0x6a6068);
        }
        m.bx(
            pt(q + V(0., r.1 + 0.02), y + h / 2.),
            [0.36, 0.16, 0.05],
            0x6a6068,
        );
    }
}
fn generator(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.35), [r.0 * 2., 0.3, r.1 * 1.7], INK);
    m.bx(pt(p, 1.4), [r.0 * 2. - 0.1, 1.9, r.1 * 2.], 0x9a9a8a);
    m.bx(pt(p, 2.36), [r.0 * 2., 0.08, r.1 * 2. + 0.06], 0x7a7a70);
    for i in 0..6 {
        let x = i as f32 * 0.34 - 1.7;
        m.bx(pt(p + V(x, r.1), 1.4), [0.2, 1.3, 0.05], INK);
    }
    m.bx(pt(p + V(1., r.1), 1.5), [1.5, 1., 0.05], 0x8e2320);
    for x in [-1.3, 1.3] {
        for z in [-1., 1.] {
            let c = |s: f32| pt(p + V(x, z * (r.1 - s)), 0.34);
            rod(m, c(0.3), c(-0.02), 0.34, 0.34, INK, 12);
        }
    }
    m.drum(p + V(-1., 0.), 2.4, 0.05, 0.6, INK, 16);
}
/// Where the sound is mixed, half way up the rows.
fn mixing(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], INK);
    m.bx(
        pt(p + V(0., r.1 + 0.02), 0.5),
        [r.0 * 2. - 0.4, 0.7, 0.06],
        0x6a3a2a,
    );
    m.oriented(pt(p + V(0., -0.8), 1.12), [4.4, 0.24, 1.1], 0x3a3c44, E);
    m.glow(|m| {
        for i in 0..36 {
            let k = [0x60d080, 0xe89040, 0xd04a4a][i * 7 % 3];
            let q = p + V((i % 18) as f32 * 0.24 - 2., -1. + 0.4 * (i / 18) as f32);
            m.bx(pt(q, 1.26), [0.08, 0.03, 0.12], k);
        }
    });
    for x in [-1.2, 1.2] {
        let q = p + V(x, 0.6);
        m.bx(pt(q, 1.6), [0.5, 1.2, 0.4], 0x504a58);
        m.bx(pt(q, 2.35), [0.3, 0.32, 0.3], 0x9a6a50);
    }
    let start = m.0.len();
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (r.0 - 0.1), z * (r.1 - 0.1)), 1.5),
                [0.12, 3., 0.12],
                STEEL,
            );
        }
    }
    m.bx(
        pt(p, 3.02),
        [r.0 * 2. + 0.2, 0.36, r.1 * 2. + 0.2],
        0x4a4050,
    );
    for i in -2..=2 {
        m.bx(
            pt(p + V(i as f32 * 1.2, 0.), 3.22),
            [0.08, 0.04, r.1 * 2.],
            0x6a6070,
        );
    }
    lettering(
        m,
        pt(p + V(0., r.1 + 0.16), 3.02),
        E,
        "SOUND CHECK",
        0.045,
        0xffcf7c,
    );
    wolf::cutaway(m, start);
}
fn wheels(m: &mut Mesh, p: V, f: V, xs: &[f32], half: f32) {
    for &x in xs {
        for s in [-1., 1.] {
            let c = |z: f32| pt(on(p, f, x, s * z), 0.46);
            rod(m, c(half - 0.4), c(half + 0.02), 0.46, 0.46, INK, 14);
            rod(m, c(half), c(half + 0.05), 0.24, 0.24, STEEL, 10);
        }
    }
}
/// Tour truck backed up to the dock, cab towards the gate.
fn semi(m: &mut Mesh, p: V, west: bool) {
    let f = S;
    let (k, trim) = if west {
        (0x4a2f3c, 0x6a7a5a)
    } else {
        (0xb8aa94, 0x8e2320)
    };
    wheels(m, p, f, &[-4.8, -3.7, 2.6, 5.1], 1.3);
    part(m, p, f, [0., 0.72, 0.], [11.6, 0.3, 1.8], INK);
    part(m, p, f, [4.6, 1.2, 0.], [2.7, 1.1, 2.4], trim);
    let start = m.0.len();
    part(m, p, f, [-1.5, 2.02, 0.], [9., 2.36, 2.6], k);
    part(m, p, f, [-1.5, 1.2, 0.], [9.02, 0.16, 2.66], trim);
    for i in 0..9 {
        part(m, p, f, [i as f32 - 5.5, 3.2, 0.], [0.06, 0.04, 2.5], INK);
        for s in [-1., 1.] {
            part(
                m,
                p,
                f,
                [i as f32 - 5.5, 2.1, s * 1.31],
                [0.06, 2., 0.03],
                INK,
            );
        }
    }
    part(m, p, f, [4.4, 2.3, 0.], [2., 1.7, 2.4], trim);
    part(m, p, f, [5.36, 2.2, 0.], [0.1, 0.8, 2.1], GLASS);
    for s in [-1., 1.] {
        part(m, p, f, [4.9, 2.2, s * 1.2], [0.8, 0.7, 0.05], GLASS);
        rod(
            m,
            pt(on(p, f, 3.2, s), 1.),
            pt(on(p, f, 3.2, s), 3.4),
            0.09,
            0.09,
            STEEL,
            8,
        );
    }
    part(m, p, f, [5.97, 1.1, 0.], [0.06, 0.8, 1.3], STEEL);
    for s in [-1., 1.] {
        m.glow(|m| part(m, p, f, [5.98, 0.95, s * 0.95], [0.05, 0.22, 0.3], 0xffe8b0));
    }
    // The west side faces the camera.
    let name = if west {
        "LOAD IN AT DAWN"
    } else {
        "HANDLE WITH CARE"
    };
    lettering(m, pt(p + V(-1.36, -1.5), 2.2), S, name, 0.075, CREAM);
    wolf::cutaway(m, start);
}
fn coach(m: &mut Mesh, p: V, r: V, k: u32, name: &str) {
    let (w, d, f) = (r.0 * 2., r.1 * 2., V(-1., 0.));
    wheels(m, p, f, &[-3.6, -2.6, 3.6], r.1);
    part(m, p, f, [0., 0.86, 0.], [w, 1., d], k);
    part(m, p, f, [0., 0.7, 0.], [w + 0.02, 0.14, d + 0.03], 0xc8864a);
    let start = m.0.len();
    part(m, p, f, [0., 1.9, 0.], [w - 0.06, 1.1, d - 0.06], GLASS);
    part(m, p, f, [0., 2.76, 0.], [w, 0.78, d], k);
    part(m, p, f, [0., 3.17, 0.], [w - 0.4, 0.08, d - 0.4], 0x8a8078);
    for i in 0..8 {
        for s in [-1., 1.] {
            part(
                m,
                p,
                f,
                [i as f32 * 1.42 - 4.97, 1.9, s * (r.1 - 0.02)],
                [0.12, 1.1, 0.08],
                k,
            );
        }
    }
    for i in 0..7 {
        let x = i as f32 * 1.42 - 4.26;
        if hash(i, w as usize) > 0.35 {
            m.glow(|m| part(m, p, f, [x, 1.95, -r.1], [1.1, 0.7, 0.04], 0xd8a868));
        }
    }
    for x in [-2.6, 2.2] {
        part(m, p, f, [x, 3.24, 0.], [2., 0.22, 1.5], 0xa8a298);
    }
    part(m, p, f, [w / 2., 1.9, 0.], [0.08, 1.2, d - 0.5], GLASS);
    for s in [-1., 1.] {
        m.glow(|m| {
            part(
                m,
                p,
                f,
                [w / 2., 0.8, s * 0.95],
                [0.08, 0.22, 0.36],
                0xffe8b0,
            )
        });
    }
    let ink = if k > 0x800000 { 0x8e2320 } else { CREAM };
    lettering(m, pt(p + V(0., r.1 + 0.04), 2.76), E, name, 0.062, ink);
    wolf::cutaway(m, start);
}
/// Awning over a table: catering backstage, tailgating in the car park.
fn canopy(m: &mut Mesh, p: V, r: V, west: bool) {
    let k = if west { 0xa8362a } else { 0x4a6a58 };
    m.bx(pt(p, 0.6), [r.0 * 2. - 0.3, 1.2, r.1 * 2. - 0.3], 0x7a5a4a);
    m.bx(pt(p, 1.25), [r.0 * 2., 0.12, r.1 * 2.], CREAM);
    for i in 0..9 {
        let q = p + V((i % 3) as f32 * 1.1 - 1.1, (i / 3) as f32 * 0.8 - 0.6);
        let k = [0xb0483a, 0x7a9a50, 0xd8b070, STEEL][i % 4];
        m.drum(q, 1.31, 0.1 + 0.1 * (i % 2) as f32, 0.2, k, 10);
    }
    let start = m.0.len();
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (r.0 - 0.1), z * (r.1 - 0.1)), 1.3),
                [0.1, 2.6, 0.1],
                STEEL,
            );
        }
    }
    let c = [V(-1., -1.), V(1., -1.), V(1., 1.), V(-1., 1.)]
        .map(|v| V(v.0 * (r.0 + 0.1), v.1 * (r.1 + 0.1)));
    for i in 0..4 {
        let (a, b) = (p + c[i], p + c[(i + 1) % 4]);
        m.quad([pt(a, 2.3), pt(b, 2.3), pt(b, 2.6), pt(a, 2.6)], CREAM, 1.);
        m.tri(pt(a, 2.6), pt(b, 2.6), pt(p, 3.2), k, 1.);
    }
    wolf::cutaway(m, start);
}

// Plants and small park furniture.

/// Rocky Mountain juniper: a twisted trunk and flat clouds of foliage.
fn juniper(m: &mut Mesh, q: V, y: f32, h: f32) {
    let n = q.0 * 1.9 + q.1;
    let f = V(1., 0.).rot(n);
    m.rigid(pt(q, y), |m| {
        let knee = pt(q + f * (0.12 * h), y + h * 0.3);
        rod(m, pt(q, y), knee, 0.05 * h, 0.04 * h, 0x7a5a48, 7);
        for i in 0..3 {
            let v = f.rot(i as f32 * 2.1) * (0.26 * h);
            let tip = pt(q + v, y + h * (0.5 + 0.12 * i as f32));
            rod(m, knee, tip, 0.03 * h, 0.012 * h, 0x7a5a48, 5);
        }
    });
    m.rigid(pt(q, y), |m| {
        for i in 0..6 {
            let u = i as f32 / 5.;
            let v = f.rot(i as f32 * 2.1) * (0.3 * h * (1. - u * 0.9));
            let r = h * (0.27 - 0.1 * u);
            let k = [0x558b44, 0x629740, 0x558b44][i % 3];
            clump(
                m,
                pt(q + v, y + h * (0.42 + 0.5 * u)),
                r,
                k,
                0.62 + 0.3 * u,
                i,
            );
        }
    });
}
/// Ragged cushion of needles, pale on top.
fn clump(m: &mut Mesh, c: Pt, r: f32, k: u32, shade: f32, seed: usize) {
    const N: usize = 7;
    let at = |i: usize, j: usize| {
        let j = j % N;
        let a = PI * i as f32 / 4.;
        let s = r * (0.8 + 0.42 * hash(j + i * N, seed + (c[0].abs() * 5.) as usize));
        let v = V(a.sin() * s, 0.).rot((j as f32 + 0.5 * (i % 2) as f32) * TAU / N as f32);
        plus(c, pt(v, -a.cos() * s * 0.66))
    };
    for j in 0..N {
        for i in 0..4 {
            let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            let s = shade * (0.7 + 0.14 * i as f32 + 0.16 * hash(i, j));
            if i > 0 {
                m.tri(q[0], q[1], q[2], k, s);
            }
            if i < 3 {
                m.tri(q[0], q[2], q[3], k, s);
            }
        }
    }
}
fn planter(m: &mut Mesh, p: V, r: V) {
    for (y, s, k) in [
        (0.2, 0., 0x8e5642),
        (0.58, 0.06, STONE),
        (0.94, 0.03, 0x9a6248),
    ] {
        m.bx(pt(p, y), [r.0 * 2. - s, 0.37, r.1 * 2. - s], k);
    }
    m.bx(pt(p, 1.13), [r.0 * 2., 0.14, r.1 * 2.], PALE);
    m.bx(
        pt(p, 1.15),
        [r.0 * 2. - 0.6, 0.12, r.1 * 2. - 0.6],
        0x6a4a38,
    );
    if r.0 > r.1 {
        juniper(m, p - V(1.7, 0.), 1.2, 2.5);
        juniper(m, p + V(1.6, 0.), 1.2, 2.1);
    } else {
        let h = 2.4 + 0.7 * (p.1 * 1.3).sin();
        juniper(m, p + V(0., -0.8), 1.2, h);
        shrub(m, p + V(0.2, 1.2), 1.2, 1.2, 0xb06a4a);
    }
}
/// Dry stone, as the park crews of the thirties laid it.
fn wall(m: &mut Mesh, p: V, r: V) {
    let n = (r.0 * 2. / 0.62).round();
    let w = r.0 * 2. / n;
    for row in 0..3 {
        for i in 0..n as usize {
            let h = hash(i + row * 9, p.0.abs() as usize);
            let q = p + V(w * (i as f32 + 0.5) - r.0, 0.);
            let k = [STONE, 0x9a6248, 0xbb8868, 0x8e5642][(h * 3.99) as usize];
            m.bx(
                pt(q, 0.18 + row as f32 * 0.35),
                [w - 0.02, 0.36, r.1 * (2. - 0.16 * h)],
                k,
            );
        }
    }
    m.bx(pt(p, 1.13), [r.0 * 2. + 0.04, 0.14, r.1 * 2.], PALE);
}
fn log(m: &mut Mesh, p: V, r: V) {
    // Two trunks to sit on and one across the top.
    for (z, y, k) in [
        (-0.5, 0.34, LOG),
        (0.5, 0.34, 0x603e26),
        (0., 0.86, 0x6a4e39),
    ] {
        let c = |x: f32| pt(p + V(x * r.0, z * r.1), y);
        rod(m, c(-0.98), c(0.98), 0.36, 0.33, k, 11);
        rod(m, c(-0.96), c(-1.), 0.3, 0.3, 0xbb8851, 11);
    }
}
fn yucca(m: &mut Mesh, q: V, y: f32, s: f32) {
    for i in 0..11 {
        let v = V(1., 0.).rot(i as f32 * 2.4 + q.0);
        let w = V(-v.1, v.0) * (0.06 * s);
        let up = 0.35 + 0.5 * (i % 3) as f32 / 2.;
        m.tri(
            pt(q + w, y),
            pt(q - w, y),
            pt(q + v * (0.5 * s), y + up * s),
            [SAGE, 0x629740][i % 2],
            1.,
        );
    }
}
fn cactus_bed(m: &mut Mesh, p: V, r: V) {
    crag(m, p, r, 0.6, 0.);
    wall(m, p + V(0., r.1 - 0.35), V(r.0, 0.35));
    wall(m, p - V(0., r.1 - 0.35), V(r.0, 0.35));
    m.bx(pt(p, 1.), [r.0 * 2. - 0.1, 0.36, r.1 * 2. - 1.3], STRAW);
    for i in 0..5 {
        // Prickly pear pads.
        let q = p + V(i as f32 * 0.52 - 1.05, 0.4 * (i as f32 * 2.3).sin());
        m.rigid(pt(q, 1.18), |m| {
            let mut t = toy(m, q, 1.18, i as f32, 1.);
            t.n = 8;
            t.ball([0., 0.25, 0.], [0.24, 0.3, 0.09], 0x6f8f52);
            t.ball([0.2, 0.62, 0.03], [0.18, 0.22, 0.08], 0x7f9f5c);
            t.ball([-0.16, 0.6, 0.], [0.15, 0.2, 0.08], 0x64844a);
            t.ball([0.22, 0.86, 0.03], [0.06, 0.07, 0.06], 0xb8425f);
        });
    }
}
fn footprint(m: &mut Mesh, q: V, f: V, y: f32, s: f32) {
    // Three toes and a heel.
    let k = 0x5a2c22;
    m.line(q - f * (0.22 * s), q + f * (0.12 * s), y, 0.3 * s, k);
    for a in [-0.55, 0., 0.55] {
        let v = f.rot(a);
        m.line(q + v * (0.1 * s), q + v * (0.52 * s), y, 0.15 * s, k);
    }
}
fn tracks(m: &mut Mesh, a: V, b: V, y: f32, s: f32) {
    let (f, n) = ((b - a).unit(), ((b - a).len() / (1.25 * s)) as usize);
    for i in 0..n {
        let side = if i % 2 == 0 { 0.28 } else { -0.28 };
        footprint(
            m,
            a + f * (i as f32 * 1.25 * s) + V(-f.1, f.0) * (side * s),
            f,
            y,
            s,
        );
    }
}
/// Open dig under a string grid.
fn dig(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.5), [r.0 * 2. - 0.2, 1., r.1 * 2. - 0.2], 0x8e5642);
    m.bx(pt(p, 1.04), [r.0 * 2. - 0.5, 0.12, r.1 * 2. - 0.5], STRAW);
    for (c, l, f) in [
        (V(0., r.1), r.0, E),
        (V(0., -r.1), r.0, E),
        (V(r.0, 0.), r.1, S),
        (V(-r.0, 0.), r.1, S),
    ] {
        let c = c * (1. - 0.14 / r.1);
        m.oriented(pt(p + c, 0.6), [l * 2., 1.2, 0.26], 0x6a4e39, f);
    }
    for i in 0..5 {
        // Ribs, a spine and a skull.
        let x = i as f32 * 0.36 - 0.9;
        for s in [-1., 1.] {
            let a = pt(p + V(x, 0.), 1.16);
            rod(
                m,
                a,
                pt(p + V(x + 0.16, s * 0.62), 1.13),
                0.05,
                0.03,
                CREAM,
                5,
            );
        }
    }
    rod(
        m,
        pt(p + V(-1.1, 0.), 1.15),
        pt(p + V(0.8, 0.), 1.15),
        0.07,
        0.07,
        CREAM,
        6,
    );
    m.bx(pt(p + V(1., 0.1), 1.16), [0.4, 0.14, 0.28], CREAM);
    for i in -1..=1 {
        let u = i as f32 * 0.7;
        m.line(p + V(u, -1.2), p + V(u, 1.2), 1.2, 0.025, 0xf4f0ff);
        m.line(p + V(-1.2, u), p + V(1.2, u), 1.2, 0.025, 0xf4f0ff);
    }
}
/// The state fossil, life-size, on a plinth.
fn stegosaurus(m: &mut Mesh, p: V, r: V) {
    crag(m, p, r, 0.55, 0.1);
    let (k, dark) = (0x7a7a50, 0x5e5e40);
    let mut t = toy(m, p, 0.5, PI, 1.);
    t.n = 14;
    t.ball([-0.1, 1.45, 0.], [1.45, 0.85, 0.7], k);
    t.ball([-0.7, 1.55, 0.], [0.9, 0.8, 0.66], k);
    for (x, h) in [(-0.85, 1.3), (0.75, 1.)] {
        for z in [-0.42, 0.42] {
            t.limb([x, h, z], [x + 0.08, 0.5, z], 0.32, 0.19, dark);
            t.limb([x + 0.08, 0.5, z], [x + 0.06, 0., z], 0.19, 0.22, dark);
        }
    }
    t.limb([1., 1.2, 0.], [1.9, 0.85, 0.], 0.44, 0.2, k);
    t.ball([2.1, 0.82, 0.], [0.36, 0.17, 0.17], k);
    t.limb([-1.2, 1.55, 0.], [-2., 1.25, 0.], 0.5, 0.26, k);
    t.limb([-2., 1.25, 0.], [-2.75, 1.35, 0.], 0.26, 0.08, k);
    for (x, z) in [(-2.4, 1.), (-2.6, 1.), (-2.4, -1.), (-2.6, -1.)] {
        t.limb([x, 1.35, 0.], [x - 0.2, 1.8, z * 0.4], 0.07, 0.01, CREAM);
    }
    for i in 0..9 {
        // Plates in two rows, largest over the hips.
        let x = 1.5 - i as f32 * 0.42;
        let s = 0.24 + 0.3 * (-((x + 0.5) / 1.3).powi(2)).exp();
        let y = 2.25 - 0.5 * ((x + 0.4) / 1.6).powi(2);
        let z = if i % 2 == 0 { 0.13 } else { -0.13 };
        t.ball([x, y.max(1.2), z], [s * 0.75, s * 1.15, 0.05], 0xb4552e);
    }
    t.eyes(2.2, 0.9, 0.15, 0.04);
}
fn rugs(m: &mut Mesh, p: V, r: V) {
    // Rugs and pots under a pole roof.
    m.bx(pt(p, 0.55), [r.0 * 2. - 0.4, 1.1, r.1 * 2. - 0.6], 0x8e5642);
    for i in 0..6 {
        let q = p + V(i as f32 * 0.92 - 2.3, 0.4);
        let k = [0xa8482a, 0xd8b896, 0x5a4030][i % 3];
        m.drum(q, 1.1, 0.34, 0.24, k, 12);
        m.drum(q, 1.44, 0.12, 0.15, k, 12);
    }
    for i in 0..4 {
        let x = i as f32 * 1.36 - 2.04;
        let (a, b) = [
            (0xa8362a, 0xe8d4b0),
            (0x4a6a78, 0xd8b070),
            (0x8a5a3a, 0xe8d4b0),
            (0x6a2f3c, 0xc8864a),
        ][i];
        for j in 0..6 {
            let k = if j % 2 == 0 { a } else { b };
            m.bx(
                pt(p + V(x, r.1 - 0.2), 0.2 + j as f32 * 0.17),
                [1.1, 0.17, 0.05],
                k,
            );
        }
    }
    let start = m.0.len();
    for x in [-1., 0., 1.] {
        for z in [-1., 1.] {
            let q = p + V(x * (r.0 - 0.14), z * (r.1 - 0.14));
            rod(m, pt(q, 0.), pt(q, 2.95), 0.12, 0.1, LOG, 7);
        }
    }
    for i in 0..22 {
        let x = (i as f32 + 0.5) * r.0 / 11. - r.0;
        rod(
            m,
            pt(p + V(x, -r.1), 3.08),
            pt(p + V(x, r.1), 3.08),
            0.12,
            0.1,
            [LOG, 0x6a4e39][i % 2],
            6,
        );
    }
    m.bx(pt(p + V(0., r.1), 2.8), [3.8, 0.56, 0.1], 0x5a3324);
    lettering(
        m,
        pt(p + V(0., r.1 + 0.08), 2.8),
        E,
        "RUGS & POTS",
        0.05,
        CREAM,
    );
    wolf::cutaway(m, start);
}

// Buildings.

/// Pueblo Revival: soft adobe blocks, projecting beams, deep windows.
fn trading_post(m: &mut Mesh) {
    let p = V(-54., -30.);
    let block = |m: &mut Mesh, c: V, r: V, y: f32, h: f32| {
        m.bx(pt(c, (y + h) / 2.), [r.0 * 2., h - y, r.1 * 2.], ADOBE);
        for (o, l, f) in [
            (V(0., r.1 - 0.2), r.0, E),
            (V(0., 0.2 - r.1), r.0, E),
            (V(r.0 - 0.2, 0.), r.1, S),
            (V(0.2 - r.0, 0.), r.1, S),
        ] {
            m.oriented(pt(c + o, h + 0.1), [l * 2. + 0.06, 0.5, 0.46], 0xd6966c, f);
        }
        m.bx(
            pt(c, h - 0.02),
            [r.0 * 2. - 0.7, 0.1, r.1 * 2. - 0.7],
            0xa87656,
        );
        for i in 0..(r.0 * 1.4) as usize {
            let q = c + V(i as f32 * 1.42 - r.0 + 0.8, r.1);
            rod(
                m,
                pt(q, h - 0.62),
                pt(q + V(0., 0.55), h - 0.62),
                0.12,
                0.11,
                LOG,
                7,
            );
        }
        for i in 0..(r.1 * 1.4) as usize {
            let q = c + V(-r.0, i as f32 * 1.42 - r.1 + 0.8);
            rod(
                m,
                pt(q, h - 0.62),
                pt(q - V(0.55, 0.), h - 0.62),
                0.12,
                0.11,
                LOG,
                7,
            );
        }
    };
    m.bx(pt(p, 0.45), [15.05, 0.9, 11.05], 0xb06f50);
    let start = m.0.len();
    block(m, p, V(7.5, 5.5), 0.8, 4.3);
    block(m, V(-56.5, -32.), V(4., 3.), 4.3, 5.8);
    let q = p + V(0., 5.5);
    for x in [-6., -3.6, 3.6, 6.] {
        window(m, q + V(x, 0.), E);
    }
    for z in [-3.4, 0., 3.4] {
        window(m, p + V(-7.5, z), S);
    }
    for x in [-2., 1.] {
        m.bx([-56.5 + x, 5.1, -28.98], [0.8, 0.8, 0.1], 0xffd682);
    }
    // Porch, doors and strings of chiles.
    for x in [-0.6, 0.6] {
        m.bx(pt(q + V(x, 0.02), 1.3), [1.1, 2.5, 0.1], 0x3a7078);
        m.bx(pt(q + V(x, 0.08), 1.7), [0.7, 1.1, 0.05], 0xffd682);
    }
    m.bx(pt(q + V(0., 0.05), 2.68), [3., 0.3, 0.3], LOG);
    for x in [-2.2, 2.2, -4.8, 4.8] {
        for i in 0..6 {
            let k = [0xa8281e, 0xc03a26][i % 2];
            let at = pt(q + V(x, 0.14), 2.7 - i as f32 * 0.2);
            m.bx(at, [0.3 - 0.03 * i as f32, 0.2, 0.18], k);
        }
    }
    m.bx(pt(q + V(0., 0.1), 5.15), [10., 1.25, 0.2], 0x5a3324);
    lettering(
        m,
        pt(q + V(0., 0.24), 5.15),
        E,
        "TRADING POST",
        0.125,
        0xffcf7c,
    );
    // A ladder up to the second roof.
    for x in [-0.3, 0.3] {
        rod(
            m,
            pt(V(-51.6 + x, -30.), 4.4),
            pt(V(-52.4 + x, -30.6), 7.),
            0.06,
            0.05,
            PLANK,
            5,
        );
    }
    for i in 0..6 {
        let u = i as f32 / 6. + 0.08;
        let c = V(-51.6 - 0.8 * u, -30. - 0.6 * u);
        rod(
            m,
            pt(c - V(0.36, 0.), 4.4 + 2.6 * u),
            pt(c + V(0.36, 0.), 4.4 + 2.6 * u),
            0.04,
            0.04,
            PLANK,
            4,
        );
    }
    m.bx(pt(p + V(5., -3.), 4.8), [1., 1.2, 1.], ADOBE);
    m.bx(pt(p + V(5., -3.), 5.45), [0.6, 0.12, 0.6], INK);
    wolf::cutaway(m, start);
}
fn window(m: &mut Mesh, q: V, f: V) {
    // `f` runs along the wall, which looks south or west.
    let out = if f.0 > 0. { S } else { V(-1., 0.) };
    m.oriented(pt(q, 1.9), [1.3, 1.4, 0.16], 0x3a7078, f);
    m.oriented(pt(q + out * 0.06, 1.9), [1., 1.1, 0.12], 0xffd682, f);
    m.oriented(pt(q + out * 0.12, 1.9), [0.08, 1.1, 0.08], 0x3a7078, f);
    m.oriented(pt(q + out * 0.12, 1.9), [1., 0.08, 0.08], 0x3a7078, f);
    m.oriented(pt(q + out * 0.06, 2.74), [1.7, 0.22, 0.24], LOG, f);
}
/// The bed of sandstone that dinosaurs walked across.
fn ridge_slab(m: &mut Mesh) {
    let p = V(54., -30.);
    crag(m, p, V(7.5, 5.5), 1., 0.2);
    let start = m.0.len();
    crag(m, p, V(7.5, 5.5), 4.6, 0.22);
    butte_top(m);
    tracks(m, V(47.6, -26.), V(60.6, -26.8), 4.63, 1.15);
    tracks(m, V(48.4, -34.), V(51.8, -26.6), 4.64, 0.8);
    tracks(m, V(61., -25.6), V(48., -29.4), 4.65, 0.7);
    wolf::cutaway(m, start);
    board(m, V(52.6, -23.7), 1.5, "DINOSAUR RIDGE", 0.12, 0x5a3324);
}
fn butte_top(m: &mut Mesh) {
    let shape = |t: f32| [-35., -29., 6., 1.2 * (-((t - 58.) / 2.).powi(2)).exp()];
    ridge(m, (52.5, 60.5), &shape, 0.2, true, 3.);
}
fn visitor_center(m: &mut Mesh) {
    let p = V(0., 42.6);
    m.bx(pt(p, 0.5), [24., 1., 7.], 0x8e5642);
    let start = m.0.len();
    m.bx(pt(p, 2.6), [23.6, 3.3, 6.6], STONE);
    for row in 0..7 {
        // Coursed sandstone on the two walls in view.
        let y = 1.2 + row as f32 * 0.42;
        for i in 0..9 {
            let k = [STONE, 0x9a6248, 0xbb8868, 0x8e5642][(i * 5 + row * 3) % 4];
            m.bx([-11.82, y, 39.55 + i as f32 * 0.76], [0.2, 0.39, 0.73], k);
        }
        for s in [-1., 1.] {
            for i in 0..3 {
                let k = [STONE, 0x9a6248, 0xbb8868][(i + row * 2) % 3];
                m.bx([s * (9.1 + i as f32), y, 45.94], [0.96, 0.39, 0.2], k);
            }
        }
    }
    m.bx(pt(p, 4.3), [24.2, 0.5, 7.2], PALE);
    m.bx(pt(p, 4.52), [23.2, 0.12, 6.2], SLAB);
    for i in 0..12 {
        m.line(
            V(i as f32 * 2. - 11., 39.6),
            V(i as f32 * 2. - 11., 45.6),
            4.6,
            0.05,
            STONE,
        );
    }
    for i in 0..8 {
        let x = i as f32 * 2.1 - 7.35;
        m.bx([x, 2.2, 45.96], [1.9, 2.8, 0.12], GLASS);
        m.bx([x, 2.2, 46.02], [0.08, 2.8, 0.1], 0x5a4030);
        m.bx([x, 1.5, 46.05], [1.7, 0.08, 0.08], 0x5a4030);
        if i % 3 != 1 {
            m.bx([x, 2.7, 46.03], [1.6, 1., 0.05], 0xffd682);
        }
        m.bx([x - 1.05, 2.4, 46.1], [0.4, 3.4, 0.4], STONE);
    }
    m.bx([7.35 + 1.05, 2.4, 46.1], [0.4, 3.4, 0.4], STONE);
    m.bx([0., 5.1, 45.9], [14.4, 1.2, 0.24], 0x5a3324);
    lettering(m, [0., 5.1, 46.06], E, "VISITOR CENTER", 0.135, 0xffcf7c);
    // Parapet, telescopes and planters on the roof terrace.
    for (c, w, d) in [
        (V(0., 39.3), 24., 0.3),
        (V(-11.85, 42.6), 0.3, 6.9),
        (V(11.85, 42.6), 0.3, 6.9),
    ] {
        m.bx(pt(c, 4.86), [w, 0.7, d], STONE);
        m.bx(pt(c, 5.24), [w + 0.1, 0.12, d + 0.1], PALE);
    }
    for x in [-8., 8.] {
        m.bx([x, 4.85, 42.6], [3., 0.6, 1.4], 0x9a6248);
        for i in 0..3 {
            shrub(m, V(x + i as f32 - 1., 42.6), 5.1, 1.3, 0xb06a4a);
        }
    }
    wolf::cutaway(m, start);
}

// People, animals and the small things that belong to them.

fn person(m: &mut Mesh, q: V, y: f32, turn: f32, n: usize, seated: bool) {
    let c = pt(q, y);
    m.rigid(c, |m| {
        figure(m, c, V(1., 0.).rot(turn), SHIRTS[n % 7], seated)
    });
}
fn deer(t: &mut Toy, buck: bool, graze: bool) {
    t.n = 8;
    let (k, pale) = (0x9a7452, 0xd8c4a4);
    t.legs(0.42, 0.14, 0.85, 0.065, 0x7a5a40);
    t.ball([0., 1.05, 0.], [0.68, 0.3, 0.25], k);
    t.ball([-0.64, 1.1, 0.], [0.14, 0.2, 0.18], pale);
    t.limb([-0.72, 1.1, 0.], [-0.8, 0.85, 0.], 0.05, 0.03, INK);
    let head = if graze {
        [0.98, 0.35, 0.]
    } else {
        [0.92, 1.72, 0.]
    };
    t.limb([0.5, 1.15, 0.], head, 0.18, 0.1, k);
    let at = |x: f32, y: f32, z: f32| [head[0] + x, head[1] + y, z];
    t.ball(at(0.12, 0., 0.), [0.24, 0.12, 0.11], k);
    t.ball(at(0.32, -0.04, 0.), [0.07, 0.06, 0.06], INK);
    for s in [-1., 1.] {
        // Mule ears.
        t.ball(at(-0.06, 0.16, s * 0.2), [0.05, 0.1, 0.17], pale);
        if buck {
            t.limb(
                at(0., 0.1, s * 0.07),
                at(-0.12, 0.5, s * 0.3),
                0.03,
                0.025,
                CREAM,
            );
            t.limb(
                at(-0.12, 0.5, s * 0.3),
                at(0.1, 0.8, s * 0.34),
                0.025,
                0.01,
                CREAM,
            );
            t.limb(
                at(-0.12, 0.5, s * 0.3),
                at(-0.3, 0.78, s * 0.42),
                0.025,
                0.01,
                CREAM,
            );
        }
    }
}
fn chair(m: &mut Mesh, q: V, f: V, k: u32) {
    m.rigid(pt(q, 0.), |m| {
        part(m, q, f, [0., 0.42, 0.], [0.6, 0.06, 0.6], k);
        part(m, q, f, [-0.3, 0.75, 0.], [0.06, 0.6, 0.6], k);
        for (x, z) in [(-0.27, -0.27), (0.27, -0.27), (-0.27, 0.27), (0.27, 0.27)] {
            part(m, q, f, [x, 0.2, z], [0.05, 0.4, 0.05], STEEL);
        }
    });
}
fn grill(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for i in 0..3 {
            let v = V(0.3, 0.).rot(i as f32 * TAU / 3.);
            rod(m, pt(q + v, 0.), pt(q + v * 0.5, 0.6), 0.03, 0.03, STEEL, 4);
        }
        rod(m, pt(q, 0.5), pt(q, 0.78), 0.2, 0.36, INK, 12);
        m.glow(|m| disc(m, q, 0.8, V(0.3, 0.3), 0xd8562a, 10));
        for i in 0..4 {
            let v = V(0.16, 0.).rot(i as f32 * 1.6);
            m.bx(pt(q + v, 0.83), [0.12, 0.05, 0.2], 0x6a3a24);
        }
    });
}
fn dressing(m: &mut Mesh) {
    // Early arrivals in the rows, a few of them on their feet.
    for i in 0..26 {
        let row = (i * 7 % 22) as f32;
        let x = (hash(i, 4) - 0.5) * 34.;
        if (x.abs() - 7.7).abs() < 1.4 || x.abs() < 3.8 {
            continue;
        }
        person(m, V(x, row * 1.45 - 8.2), 0.3, -PI / 2., i, true);
    }
    for (i, (x, z, a)) in [
        (-3.4, 48.6, 1.),
        (-2.4, 48.9, 2.4),
        (9.6, 48., 0.4),
        (-9.6, 36.4, -1.4),
        (10., 36., -1.8),
        (15.4, 42.6, 0.),
        (-15., 42.8, 3.),
        (-17.6, 42.2, -1.6),
        (18.4, 42.4, -1.5),
        (22., 28., 2.),
        (-24., 26.8, -1.),
        (-52.4, -22.6, 1.4),
        (-50.8, -22.8, 2.6),
        (-61.8, -20., 0.4),
        (47., -21.6, -0.6),
        (48.2, -22., -1.2),
        (62.4, -20.4, 2.8),
        (52., -18.4, 3.),
        (-57.4, 23.4, 0.6),
        (-60.6, 23.2, 2.),
        (-55.6, 24., 3.),
        (-49., 24., -0.4),
        (-63., 24.2, 2.4),
        (12.2, -39.6, 2.),
        (-12., -40., 0.6),
        (-7.4, -36.2, 1.4),
        (7.6, -36.4, 0.2),
        (18.6, -41., 2.4),
        (68.6, 1.6, 2.6),
        (69.6, 1., 2.5),
        (57.6, 31., 0.2),
        (70., -34., -1.),
        (-68.4, 40.6, 1.),
        (-69., -11., -1.4),
    ]
    .into_iter()
    .enumerate()
    {
        person(m, V(x, z), 0., a, i * 3 + 1, false);
    }
    for (i, x) in [-9.8, -4., 0.6, 4.4, 10.].into_iter().enumerate() {
        let c = [x, 4.62, 40.4];
        let start = m.0.len();
        person(m, V(x, 40.4), c[1], -1.5, i * 5 + 2, false);
        wolf::cutaway(m, start);
    }
    // Deer keep to the edges of the meadows.
    for (x, z, a, s, buck, graze) in [
        (60., 14.6, 2.4, 1.1, true, false),
        (62.6, 16.4, 2.9, 1., false, true),
        (57.4, 16.2, 1.8, 0.95, false, false),
        (50., -13.6, 2.2, 1., false, true),
        (69.4, -23.6, 2.7, 1.05, true, false),
        (50., 40., 0.4, 1., false, true),
        (47.4, 39.6, 1.2, 0.7, false, false),
        (-70., 9., 2.4, 1.05, true, false),
        (-67.4, -34.6, 0.6, 1., false, true),
        (-57.4, -7.6, 2.8, 1., false, false),
        (68., 57., 2.4, 1.1, false, true),
        (-72., -56., 1., 1.1, true, false),
    ] {
        put(m, V(x, z), 0., a, s, |t| deer(t, buck, graze));
    }
    // Tailgates.
    for (x, z) in [(-55.8, 18.2), (-62.4, 25.6), (-48.6, 25.), (-56., 39.6)] {
        grill(m, V(x, z));
        for i in 0..4 {
            let v = V(1.7, 0.).rot(i as f32 * 0.9 + 0.3);
            chair(
                m,
                V(x, z) + v,
                v.unit() * -1.,
                [0x8a3a34, 0x5a6a4c, 0x40506a][i % 3],
            );
        }
        let q = V(x - 1.3, z - 0.6);
        m.rigid(pt(q, 0.), |m| {
            m.bx(pt(q, 0.26), [0.8, 0.5, 0.5], 0x9a4a3a);
            m.bx(pt(q, 0.55), [0.84, 0.1, 0.54], CREAM);
        });
    }
    for (a, b) in [
        (V(-62.4, 18.), V(-55.4, 18.)),
        (V(-55.4, 18.), V(-49., 24.6)),
        (V(-24.6, 28.), V(-13., 36.8)),
        (V(24.6, 28.), V(13., 36.8)),
        (V(-24., 47.8), V(-13., 47.2)),
        (V(24., 47.8), V(13., 47.2)),
    ] {
        for q in [a, b] {
            rod(m, pt(q, 0.), pt(q, 4.), 0.08, 0.06, LOG, 6);
        }
        festoon(m, a, b);
    }
    for (q, name) in [
        (V(44.2, -9.4), "TRAIL"),
        (V(-44.2, 17.4), "PARKING"),
        (V(65.6, 32.6), "PICNIC MEADOW"),
        (V(-29.6, 30.), "SEATS"),
        (V(29.6, 30.), "SEATS"),
        (V(-26.6, -33.4), "STAGE DOOR"),
    ] {
        board(m, q, 1.1, name, 0.055, 0x5a3324);
    }
    // More tracks across the slab in front of the ridge.
    tracks(m, V(46., -20.2), V(63., -21.8), 0.044, 1.);
    // Cables from the trucks to the stage.
    for (a, b) in [
        (V(-20., -41.), V(-9., -34.4)),
        (V(-9., -34.4), V(-11.4, -28.)),
        (V(20., -41.), V(11.4, -31.6)),
        (V(2., -11.), V(1.6, 6.)),
    ] {
        m.line(a, b, 0.063, 0.07, 0x4a3a34);
    }
}
fn scatter(m: &mut Mesh, layout: &[Cover], roads: &Paving) {
    // Name boards count as trees, so nothing grows in front of them.
    let mut trees: Vec<V> = [
        (33., 19.4),
        (29.6, 30.),
        (44.2, -9.4),
        (65.6, 32.6),
        (26.6, -33.4),
        (44.2, 17.4),
    ]
    .iter()
    .flat_map(|&(x, z)| [V(x, z), V(-x, z)])
    .collect();
    for i in 0..7600 {
        let at = |k: f64| (i as f64 * k).fract() as f32 * 2. - 1.;
        let q = V(at(0.754_877_67) * 79., at(0.569_840_29) * 54.);
        let paved = q.0.abs() < 28. && (-17. ..52.).contains(&q.1)
            || q.0.abs() < 27.4 && (-49.4..-30.).contains(&q.1)
            || (-73.4..-40.6).contains(&q.0) && (16.2..41.8).contains(&q.1)
            || (45.0..65.6).contains(&q.0.abs()) && (-24.4..-17.).contains(&q.1);
        if paved {
            continue;
        }
        let gap = roads.iter().map(|w| outside(q, w)).fold(9., f32::min);
        let near = layout
            .iter()
            .map(|&Cover(p, r, _)| ((q.0 - p.0).abs() - r.0).max((q.1 - p.1).abs() - r.1))
            .fold(9., f32::min);
        if gap < 0.12 || near < 0.2 {
            continue;
        }
        let n = (hash(i, 9) * 100.) as usize;
        if gap > 1. && near > 1.1 && near < 2.6 && trees.iter().all(|&t| (t - q).len() > 6.2) {
            juniper(m, q, 0., 2.3 + 0.9 * hash(i, 5));
            trees.push(q);
        } else if n < 4 {
            m.rigid(pt(q, 0.), |m| yucca(m, q, 0., 1.1));
        } else if n < 6 && gap > 0.6 && i % 3 == 0 {
            shrub(
                m,
                q,
                0.,
                0.9 + 0.7 * hash(i, 6),
                [SAGE, 0xb06a4a, STRAW][i % 3],
            );
        } else if n < 30 {
            // Chips off the big rocks lie closest to them.
            let s = if near < 1. { 0.32 } else { 0.16 } * (0.5 + hash(i, 7));
            let k = RED[i % 7];
            m.oriented(
                pt(q, s * 0.3),
                [s * 1.5, s * 0.9, s],
                k,
                V(1., 0.).rot(i as f32),
            );
        } else {
            for j in 0..4 {
                let v = V(0.2, 0.).rot(i as f32 + j as f32 * TAU / 4.);
                let w = V(-v.1, v.0) * 0.3;
                let k = [STRAW, 0xadcd62, SAGE, 0xd8b870][(i + j) % 4];
                m.tri(
                    pt(q + w, 0.),
                    pt(q - w, 0.),
                    pt(q + v, 0.22 + 0.2 * hash(i, 8)),
                    k,
                    1.,
                );
            }
        }
    }
}
fn beyond(m: &mut Mesh, roads: &Paving) {
    // Fins march off north and east. South and west stay low, below the view.
    for i in 0..150 {
        let (a, b) = (hash(i, 11), hash(i, 12));
        let side = if i % 2 == 0 { 1. } else { -1. };
        let q = match i % 5 {
            0 | 1 => V(side * (83. + a * 20.), b * 136. - 74.),
            2 | 3 => V(a * 210. - 105., -57. - b * 22.),
            _ => V(a * 210. - 105., 60. + b * 17.),
        };
        let near = roads.iter().map(|w| outside(q, w)).fold(9., f32::min);
        if near < 4.4 {
            continue;
        }
        let low = q.1 > 54. || q.0 < -78.;
        if i % 3 != 2 {
            let h = if low { 1.6 + 2. * b } else { 5. + 9. * a };
            let w = 2. + 1.8 * b;
            fin(m, q, w, w * 1.5, h, 0.9 + 0.8 * a);
        }
        let q = q + V(4.6, 3.4);
        m.rigid(pt(q, 0.), |m| {
            // Out here three cushions pass for a juniper.
            for j in 0..3 {
                let v = V(0.6, 0.).rot(j as f32 * 2.1 + a * 6.);
                clump(
                    m,
                    pt(q + v, 0.8 + 0.6 * j as f32),
                    1.1,
                    0x558b44,
                    0.62 + 0.1 * j as f32,
                    i,
                );
            }
        });
    }
    // The hogback with its tilted cap closes the view to the north.
    let shape = |t: f32| {
        [
            -91.,
            -81.,
            7. + 1.6 * (t * 0.09).sin(),
            5. + 2. * (t * 0.17).sin(),
        ]
    };
    ridge(m, (-104., 104.), &shape, 1., true, 8.);
    for side in [-1., 1.] {
        for (x, z, f) in [(15., 54.4, 1.), (4., 53.4, -1.), (31.4, 60., 0.)] {
            let f = if f == 0. { S } else { V(f, 0.) };
            let k = PAINTS[(x as usize + usize::from(side > 0.)) % 6];
            street::car(m, V(x * side, z), f, k, 0., false);
        }
    }
    for i in 0..900 {
        let at = |k: f64| (i as f64 * k).fract() as f32 * 2. - 1.;
        let q = V(at(0.754_877_67) * 106., at(0.569_840_29) * 80.);
        if (q.0.abs() < 79. && q.1.abs() < 54.) || roads.iter().any(|w| outside(q, w) < 0.3) {
            continue;
        }
        if i % 6 == 0 {
            m.rigid(pt(q, 0.), |m| clump(m, pt(q, 0.3), 0.7, 0x629740, 0.7, i));
        } else {
            m.rigid(pt(q, 0.), |m| yucca(m, q, 0., 1.));
        }
    }
}

fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    // Moving heads sweep the stage and the front rows.
    let hues = [0xff467d, 0xffa030, 0x8a5aff, 0xff6a3a];
    for (i, &k) in hues.iter().enumerate() {
        let a = t * 0.6 + i as f32 * 1.7;
        let q = V(
            i as f32 * 5. - 7.5 + 3. * a.sin(),
            -15.5 + 5. * (a * 0.7).cos(),
        );
        lights.push(light::light(q, 3.4, 8., k, 13.));
    }
    m.glow(|m| {
        for i in 0..10 {
            let x = i as f32 * 2. - 9.;
            let k = hues[(i + (t * 1.5) as usize) % 4];
            m.bx([x, 9.9, -25.4], [0.7, 0.34, 0.12], k);
        }
        // Meters on the mixing desk.
        for i in 0..14 {
            let h = 0.1 + 0.32 * (t * (3. + (i % 5) as f32) + i as f32).sin().abs();
            m.bx(
                [i as f32 * 0.3 - 1.95, 1.3 + h / 2., 6.75],
                [0.14, h, 0.05],
                0x70d890,
            );
        }
    });
    // Red-tailed hawks circle the monoliths.
    for i in 0..3 {
        let a = t * 0.22 + i as f32 * 2.1;
        let c = [V(35., -10.), V(-36., -6.), V(8., -38.)][i];
        let q = c + V(9., 0.).rot(a);
        let (f, y) = (V(0., 1.).rot(a), 17. + i as f32);
        let side = V(-f.1, f.0);
        let flap = 0.35 + 0.18 * (t * 2.4 + i as f32 * 2.).sin();
        m.rigid(pt(q, y), |m| {
            m.oriented(pt(q, y), [0.9, 0.2, 0.24], 0x6a4a34, f);
            m.oriented(pt(q - f * 0.6, y), [0.5, 0.05, 0.4], 0xa8482a, f);
            for s in [-1., 1.] {
                let mid = q + side * (0.7 * s);
                let tip = q + side * (1.5 * s) - f * 0.3;
                m.tri(
                    pt(q + f * 0.3, y),
                    pt(q - f * 0.3, y),
                    pt(mid, y + flap),
                    0x7a5a40,
                    1.,
                );
                m.tri(
                    pt(mid + f * 0.3, y + flap),
                    pt(q - f * 0.3, y),
                    pt(tip, y + flap * 0.7),
                    0x5a4030,
                    1.,
                );
                m.tri(
                    pt(mid + f * 0.3, y + flap),
                    pt(q + f * 0.3, y),
                    pt(q - f * 0.3, y),
                    0x7a5a40,
                    1.,
                );
            }
        });
    }
}
#[test]
fn huge_red_rocks_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 1.);
    let moving = m.0.len() / 18;
    m.clear();
    m.2 = Finish::Scenery;
    let s = State {
        level: Level::RedRocks,
        hill: true,
        ..State::default()
    };
    build(&mut m, &s.plan().0);
    let still = m.0.len() / 18;
    let count = |k: Model| m.1.iter().filter(|i| i.model == k).count();
    let (shrubs, cars) = (count(Model::SHRUB), count(Model::CAR));
    println!("{moving} moving, {still} still, {shrubs} shrubs, {cars} cars");
    println!(
        "shrub {:?} tree {:?}",
        models::range(Model::SHRUB),
        models::range(Model::TREE)
    );
    assert!(moving <= 2000 && still < 300_000, "{moving} {still}");
}
