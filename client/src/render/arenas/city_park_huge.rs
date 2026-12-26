use super::city_park::*;
use super::denver::lettering;
use super::*;
use std::f32::consts::{PI, TAU};

const HALL: V = V(0., -15.8);
const STAGE: V = V(0., 23.6);
const LAKE: (V, V) = (V(0., 2.), V(34., 13.));
const EAST: V = V(1., 0.);
const SOUTH: V = V(0., 1.);
const BRICKS: u32 = 0xa85440;
const SHAKE: u32 = 0x8f6238;
const SAND: u32 = 0xecdcae;
const LEAF: [u32; 3] = [0x558b44, 0x629740, 0x77aa52];
const ROSES: [u32; 5] = [0xe8486a, 0xfbf0e4, 0xd8352c, 0xf5b03c, 0xf2a0b8];

pub(super) const SCENE: Scene = Scene {
    focus: V(-9.8, -22.8),
    reach: 34.,
    signs: &[
        (0., -12.5, 4., 15., 0xffb45c),
        (-12., -12.5, 3., 10., 0xffb45c),
        (12., -12.5, 3., 10., 0xffb45c),
        (0., 27., 3.8, 14., 0xffc070),
        (-14., 38., 4., 12., 0xffb768),
        (14., 38., 4., 12., 0xffb768),
        (-39.5, 0., 4., 12., 0xffb768),
        (39.5, 0., 4., 12., 0xffb768),
        (58., -28., 4.5, 14., 0xffd9a0),
        (-57., -18., 4., 13., 0xffc070),
        (-60., 24., 4., 13., 0xffb040),
        (60., 24., 4., 13., 0xffd0c0),
        (-60., 37., 4., 13., 0xffb040),
        (60., 37., 4., 13., 0xffd0c0),
        (62., 13., 3., 12., 0xc8ffd8),
        (0., -38., 4., 14., 0xffb768),
    ],
    build,
    live,
};
fn build(m: &mut Mesh, layout: &[Cover]) {
    lawns(m);
    paths(m);
    golf(m);
    plaza(m);
    market_street(m);
    rose_garden(m);
    water(m);
    // Floors, seen when the walls fade near the player.
    for (q, w, d) in [
        (V(0., -19.), 10.6, 6.6),
        (V(-12.6, -18.8), 8.6, 5.6),
        (V(12.6, -18.8), 8.6, 5.6),
        (V(-6.9, -18.), 3.4, 3.7),
        (V(6.9, -18.), 3.4, 3.7),
        (V(-63., 7.), 17.6, 7.6),
        (V(63., 7.), 17.6, 7.6),
        (V(-68.4, -28.), 14.4, 14.8),
        (V(68.4, -28.), 14.4, 14.8),
        (V(-69.1, -42.), 12.6, 12.8),
        (V(69.1, -42.), 12.6, 12.8),
        (V(-69.1, -14.), 12.6, 12.8),
        (V(69.1, -14.), 12.6, 12.8),
    ] {
        slab(m, q - V(w, d) * 0.5, q + V(w, d) * 0.5, 0.048, 0xb98d6c);
    }
    let start = m.0.len();
    pavilion(m, HALL, false);
    wolf::cutaway(m, start);
    stage(m);
    let start = m.0.len();
    museum(m, V(62.6, -28.), false);
    clubhouse(m);
    school(m);
    greenhouse(m);
    wolf::cutaway(m, start);
    for &c in layout {
        place(m, c);
    }
    dress(m, layout);
    beyond(m);
}
/// True where nothing solid stands within `gap` of `p`.
fn free(layout: &[Cover], p: V, gap: f32) -> bool {
    layout
        .iter()
        .all(|c| (p.0 - c.0.0).abs() > c.1.0 + gap || (p.1 - c.0.1).abs() > c.1.1 + gap)
}
fn in_lake(p: V, gap: f32) -> bool {
    let d = p - LAKE.0;
    d.0.abs() < LAKE.1.0 + gap && d.1.abs() < LAKE.1.1 + gap
}
/// A flat irregular patch, for sand and greens.
fn patch(m: &mut Mesh, q: V, r: V, y: f32, k: u32, seed: i32) {
    let v = |i: i32| {
        let a = i as f32 * TAU / 28.;
        let w = 1. + 0.12 * (a * 3. + seed as f32).sin() + 0.07 * (a * 5. + seed as f32 * 2.).cos();
        q + V(a.cos() * r.0 * w, a.sin() * r.1 * w)
    };
    for i in 0..28 {
        m.tri(pt(q, y), pt(v(i), y), pt(v(i + 1), y), k, 1.);
    }
}
/// A flat rectangle from corner to corner.
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
fn lawns(m: &mut Mesh) {
    for j in -9..=9 {
        let x = j as f32 * 12.;
        m.line(V(x, -80.), V(x, 80.), 0., 6., 0x81b457);
    }
    for i in 0..6000 {
        let p = V(hash(i) * 176. - 88., hash(i + 6000) * 124. - 62.);
        let k = [0x558b44, 0x558b44, 0x629740, 0xadcd62][i as usize % 4];
        m.line(p, p + V(0.14, 0.03), 0.007, 0.045, k);
        if i % 5 == 0 {
            let k = [0xf5d23c, 0xfbf0e4, 0xf2b6c8][i as usize % 3];
            let p = p + V(0.4, 0.3);
            m.line(p, p + V(0.08, 0.02), 0.0085, 0.08, k);
        }
    }
}
fn paths(m: &mut Mesh) {
    let mut walks = vec![
        (V(-110., 49.9), V(110., 49.9), 2.2),
        (V(-37., -24.4), V(37., -24.4), 2.6),
        (V(0., -24.), V(0., -80.), 3.),
        (V(-37., 20.6), V(37., 20.6), 2.4),
        (V(0., 29.), V(0., 50.), 2.4),
    ];
    for s in [-1., 1.] {
        walks.extend([
            (V(s * 35.6, -51.), V(s * 35.6, 51.), 1.6),
            (V(s * 2., -26.), V(s * 34., -50.), 2.),
            (V(s * 3., 30.), V(s * 34., 49.), 2.),
            (V(s * 42., -5.), V(s * 76., -5.), 2.4),
            (V(s * 42., 13.6), V(s * 76., 13.6), 2.2),
            (V(s * 22., -40.), V(s * 36., -40.), 1.6),
        ]);
    }
    for &(a, b, w) in &walks {
        m.line(a, b, 0.0135, w + 0.4, 0xbda27a);
    }
    for (a, b, w) in walks {
        m.line(a, b, 0.0205, w, PATH);
        // Gravel, and what the geese think of it.
        let (d, l) = ((b - a).unit(), (b - a).len());
        let n = (l * 1.6) as i32;
        for i in 0..n {
            let p =
                a + d * (hash(i + l as i32) * l) + V(-d.1, d.0) * ((hash(i + 77) - 0.5) * w * 0.9);
            let k = [0xb09468, 0xf0dcb4, 0x4c5a35][i as usize % 3];
            m.line(p, p + V(0.08, 0.02), 0.028, 0.06, k);
        }
    }
    // The park road on both sides, with a curb, a bike lane and crossings.
    for s in [-1., 1.] {
        let x = s * 39.5;
        slab(m, V(x - 2.9, -80.), V(x + 2.9, 80.), 0.026, 0xcbbd9f);
        slab(m, V(x - 2.65, -80.), V(x + 2.65, 80.), 0.032, 0x454853);
        for i in -26..=26 {
            let z = i as f32 * 3.;
            m.line(V(x, z), V(x, z + 1.4), 0.039, 0.12, 0xffbc27);
        }
        m.line(V(x + s * 1.8, -80.), V(x + s * 1.8, 80.), 0.039, 0.1, PAINT);
        for z in [-24.4, -5., 13.6, 20.6, 46.] {
            for i in -4..=4 {
                let q = V(x + i as f32 * 0.56, z);
                m.line(q - V(0., 1.1), q + V(0., 1.1), 0.045, 0.32, PAINT);
            }
        }
        // Bays for the parked cars.
        for z in [-45.6, -13., 26., 43.] {
            slab(m, V(s * 42.1, z - 3.), V(s * 44.6, z + 3.), 0.033, 0x56505a);
            for e in [-3., 3.] {
                m.line(V(s * 42.1, z + e), V(s * 44.6, z + e), 0.04, 0.12, PAINT);
            }
        }
    }
    // Formal garden: gravel cross walks, box edging and rings of flowers.
    slab(m, V(-20.6, -50.4), V(20.6, -25.4), 0.0225, 0xd9bd8e);
    for (x, z, w, d) in [
        (7., -31.6, 5.4, 5.),
        (15., -31.6, 5., 5.),
        (6.6, -43.6, 6., 6.),
        (14.9, -37.8, 4.6, 5.6),
    ] {
        for s in [-1., 1.] {
            let q = V(s * x, z);
            slab(m, q - V(w, d) * 0.5, q + V(w, d) * 0.5, 0.0285, 0x4a3a2c);
            slab(
                m,
                q - V(w - 0.5, d - 0.5) * 0.5,
                q + V(w - 0.5, d - 0.5) * 0.5,
                0.0345,
                0x81b457,
            );
            // Bedding in stripes, ankle high.
            for i in 0..(w * 3.4) as i32 {
                for (row, k) in [
                    (-0.5, 0xe8486a),
                    (-0.3, 0xf5b03c),
                    (0.3, 0x8a4fc0),
                    (0.5, 0xfbf0e4),
                ] {
                    let p = q + V((i as f32 + 0.5) / 3.4 - w / 2., row * (d - 0.5));
                    m.drum(p, 0.03, 0.14 + 0.08 * hash(i), 0.13, 0x558b44, 4);
                    m.drum(p, 0.2, 0.07, 0.11, k, 5);
                }
            }
        }
    }
    m.drum(V(0., -33.), 0.02, 0.014, 3.6, 0xcbbd9f, 36);
    m.ring(V(0., -33.), 0.041, 3.3, 0.24, 0xb98d6c, 36);
    // Promenades around the lake: boards to the south, pavers to the north.
    slab(m, V(-34., -15.6), V(34., -10.6), 0.0225, 0xd8c4a0);
    for i in -34..=34 {
        m.line(
            V(i as f32, -15.6),
            V(i as f32, -10.6),
            0.0285,
            0.04,
            0xa89a86,
        );
    }
    for z in [-14.8, -13.2, -12.2] {
        m.line(V(-34., z), V(34., z), 0.029, 0.04, 0xa89a86);
    }
    slab(m, V(-34., 14.8), V(34., 19.4), 0.0295, 0x4a3a2c);
    for i in -80..=80 {
        let x = i as f32 * 0.42;
        let (a, b) = (V(x - 0.195, 14.8), V(x + 0.195, 19.4));
        m.quad(
            [
                pt(a, 0.0355),
                pt(V(b.0, a.1), 0.0355),
                pt(b, 0.0355),
                pt(V(a.0, b.1), 0.0355),
            ],
            PLANK,
            0.72 + 0.3 * hash(i),
        );
    }
}
fn water(m: &mut Mesh) {
    // Raised a little, so that the banks cover the promenades' edges.
    let mut wakes = vec![(0., 2., 1.3)];
    for s in [-1., 1.] {
        for (x, z) in [(9., -5.), (14.4, 5.), (23., -6.6), (22.6, 10.)] {
            wakes.push((s * x, z, 0.));
        }
    }
    let start = m.0.len();
    lake(m, LAKE.0, LAKE.1, &wakes);
    lilies(m, LAKE.0, LAKE.1, |p| {
        p.0.abs() > 24. && (p.1 - 1.5).abs() < 4.
    });
    for v in m.0[start..].chunks_exact_mut(6) {
        v[1] += 0.012;
    }
    // Gangways from the docks to the road.
    for s in [-1., 1.] {
        for i in 0..11 {
            let x = s * (32.6 + i as f32 * 0.42);
            m.line(
                V(x, 0.3),
                V(x, 2.7),
                0.052,
                0.38,
                if i % 3 == 0 { 0xe4a566 } else { PLANK },
            );
        }
    }
}
/// Fairway, bunkers and the eighteenth green, in the north-west.
fn golf(m: &mut Mesh) {
    patch(m, V(-52., -31.), V(9., 18.), 0.0115, 0x81b457, 1);
    for j in -6..=6 {
        m.line(
            V(-59., -30. + j as f32 * 2.6),
            V(-46., -28. + j as f32 * 2.6),
            0.0125,
            1.3,
            0xadcd62,
        );
    }
    for (i, &(x, z, a, b)) in [
        (-56., -33.4, 2.4, 1.5),
        (-48., -26., 1.6, 2.),
        (-55., -24.6, 2.6, 1.2),
        (-47.6, -44.6, 1.8, 1.2),
        (-60., -47., 1.6, 1.4),
    ]
    .iter()
    .enumerate()
    {
        patch(m, V(x, z), V(a + 0.3, b + 0.3), 0.0245, 0x558b44, i as i32);
        patch(m, V(x, z), V(a, b), 0.0305, SAND, i as i32);
        // Rake lines.
        for j in -2..=2 {
            let q = V(x, z + j as f32 * b * 0.28);
            m.line(
                q - V(a * 0.6, 0.),
                q + V(a * 0.6, 0.),
                0.0365,
                0.05,
                0xcfb884,
            );
        }
    }
    for (x, z, r) in [(-54.4, -42.6, 3.), (-49., -17.6, 2.8)] {
        let q = V(x, z);
        patch(m, q, V(r + 0.7, r + 0.4), 0.0265, 0x629740, 3);
        patch(m, q, V(r, r - 0.3), 0.0325, 0xadcd62, 3);
        m.drum(q, 0.034, 0.006, 0.16, 0x15161c, 12);
        m.rigid(pt(q, 0.), |m| {
            m.drum(q, 0., 2.6, 0.035, 0xfbf8f0, 6);
            m.tri(
                pt(q, 2.6),
                pt(q, 1.95),
                pt(q + V(1., 0.2), 2.28),
                0xd8352c,
                1.,
            );
            for d in [V(0.7, 0.5), V(-0.9, 0.3)] {
                m.drum(q + d, 0.04, 0.11, 0.07, 0xfbf8f0, 7);
            }
        });
    }
}
/// Pavers and a compass mosaic before the museum, in the north-east.
fn plaza(m: &mut Mesh) {
    slab(m, V(45.6, -50.6), V(62.6, -7.6), 0.0245, 0xcfc0a6);
    for i in 0..=17 {
        let x = 45.6 + i as f32;
        m.line(V(x, -50.6), V(x, -7.6), 0.0305, 0.035, 0xa89a86);
    }
    for i in 0..=43 {
        let z = -50.6 + i as f32;
        m.line(V(45.6, z), V(62.6, z), 0.031, 0.035, 0xa89a86);
    }
    for i in 0..70 {
        let q = V(
            46.1 + (hash(i) * 16.).floor(),
            -50.1 + (hash(i + 70) * 42.).floor(),
        );
        slab(
            m,
            q - V(0.47, 0.47),
            q + V(0.47, 0.47),
            0.0275,
            [0xb98d6c, 0xb7a68c, 0xe2d3b6][i as usize % 3],
        );
    }
    // An ammonite laid in the paving, wide as a street.
    let c = V(53., -29.6);
    m.drum(c, 0.03, 0.007, 5., 0xe2d3b6, 48);
    for i in 0..110 {
        let v = |i: i32| {
            let t = i as f32 / 110.;
            c + V(4.7 * (1. - t * 0.92), 0.).rot(t * TAU * 3.)
        };
        m.line(
            v(i),
            v(i + 1),
            0.043,
            0.2 * (1.1 - i as f32 / 130.),
            0x8a5a3c,
        );
        if i % 3 == 0 && i < 80 {
            m.line(v(i), v(i) + (c - v(i)) * 0.24, 0.0435, 0.08, 0xb98d6c);
        }
    }
    // Footprints of something large lead to the doors.
    for i in 0..7 {
        let q = V(49.6 + i as f32 * 1.7, -25.4 + 0.5 * (i % 2) as f32);
        for a in [-0.5, 0., 0.5] {
            m.line(q, q + V(0.6, 0.).rot(a), 0.0445, 0.15, 0x6a5440);
        }
        m.drum(q, 0.034, 0.01, 0.2, 0x6a5440, 10);
    }
}
/// The Esplanade on market day, in the south-west.
fn market_street(m: &mut Mesh) {
    slab(m, V(-76.6, 14.8), V(-45.6, 46.8), 0.0245, 0xcbbd9f);
    slab(m, V(-76.2, 15.2), V(-46., 46.4), 0.0305, 0x8a8488);
    for i in 0..13 {
        let x = -74.8 + i as f32 * 2.4;
        for z in [15.4, 43.4] {
            m.line(V(x, z), V(x, z + 2.8), 0.037, 0.1, PAINT);
        }
    }
    m.line(V(-76., 30.), V(-46., 30.), 0.037, 0.12, 0xffbc27);
    // Chalk drawings, dropped petals and straw.
    for (i, &(x, z)) in [
        (-55., 30.),
        (-66., 30.),
        (-60., 21.),
        (-52., 38.6),
        (-68., 39.),
    ]
    .iter()
    .enumerate()
    {
        let k = [0xf2a0b8, 0xf5d23c, 0x8fd0e0][i % 3];
        m.ring(V(x, z), 0.0425, 1., 0.12, k, 18);
        for j in 0..8 {
            let v = V(1., 0.).rot(j as f32 * TAU / 8.);
            m.line(V(x, z) + v * 1.2, V(x, z) + v * 1.7, 0.0425, 0.12, k);
        }
    }
    for i in 0..260 {
        let p = V(-75.5 + hash(i) * 29., 15.6 + hash(i + 260) * 30.);
        let v = V(0.22, 0.).rot(i as f32);
        m.line(
            p,
            p + v,
            0.044,
            0.05,
            [0xe8c860, 0x77aa52, 0xe8486a, 0xe8c860][i as usize % 4],
        );
    }
}
/// Gravel rings and beds around a pool, in the south-east.
fn rose_garden(m: &mut Mesh) {
    let c = V(60., 30.);
    slab(m, V(46., 15.), V(76., 46.4), 0.0115, 0x81b457);
    m.drum(c, 0.012, 0.013, 14., PATH, 60);
    m.drum(c, 0.012, 0.02, 11.4, 0x629740, 60);
    m.drum(c, 0.012, 0.027, 5.6, PATH, 48);
    for (a, b) in [(V(46., 30.), V(76., 30.)), (V(60., 15.), V(60., 46.4))] {
        m.line(a, b, 0.0455, 2.2, PATH);
    }
    m.ring(c, 0.05, 5.3, 0.2, 0xb98d6c, 48);
    m.ring(c, 0.05, 4.1, 0.12, 0xb98d6c, 48);
    // Curved beds, low enough to run through.
    for i in 0..150 {
        let a = i as f32 * TAU / 150.;
        let v = V(1., 0.).rot(a);
        if v.0.abs() < 0.2 || v.1.abs() < 0.2 {
            continue;
        }
        for (r, off) in [(7.4, 0), (8.6, 1), (10.2, 2)] {
            let p = c + v * r;
            m.drum(
                p,
                0.03,
                0.2 + 0.1 * hash(i + off * 40),
                0.2,
                LEAF[(i % 2) as usize],
                5,
            );
            m.drum(
                p + V(0.06, 0.08),
                0.28,
                0.08,
                0.11,
                ROSES[((i / 9 + off) % 5) as usize],
                6,
            );
        }
    }
}
fn stage(m: &mut Mesh) {
    // A square terrace carries the octagon, so its corners hold a soldier too.
    m.bx(pt(STAGE, 0.55), [10.9, 1.1, 10.9], 0xb7a68c);
    m.bx(pt(STAGE, 1.13), [11., 0.14, 11.], 0xe2d3b6);
    for i in -12..=12 {
        let q = i as f32 * 0.44;
        m.bx(pt(STAGE + V(q, 5.47), 0.55), [0.05, 0.9, 0.06], 0x8d7460);
        m.bx(pt(STAGE + V(-5.47, q), 0.55), [0.06, 0.9, 0.05], 0x8d7460);
    }
    let start = m.0.len();
    bandstand(m, STAGE, false);
    for v in m.0[start..].chunks_exact_mut(6) {
        v[1] += 0.1;
    }
    wolf::cutaway(m, start);
}
/// Gabled roof with its ridge along z. `base` is the eaves, `top` the ridge.
fn gable(m: &mut Mesh, q: V, w: f32, d: f32, base: f32, top: f32, k: u32, wall: u32) {
    let e = |x: f32, z: f32, y: f32| pt(q + V(x, z), y);
    let (a, b) = (w / 2. + 0.4, d / 2.);
    let n = (d * 1.6) as usize;
    tiles(
        m,
        [
            e(-a, -b, base),
            e(-a, b, base),
            e(0., b, top),
            e(0., -b, top),
        ],
        n,
        k,
    );
    tiles(
        m,
        [e(a, b, base), e(a, -b, base), e(0., -b, top), e(0., b, top)],
        n,
        k,
    );
    for s in [-1., 1.] {
        let z = s * (b - 0.12);
        m.tri(
            e(-w / 2., z, base),
            e(w / 2., z, base),
            e(0., z, top - 0.15),
            wall,
            1.,
        );
        // Barge boards.
        for x in [-a, a] {
            m.quad(
                [
                    e(x, s * b, base - 0.12),
                    e(x, s * b, base + 0.2),
                    e(0., s * b, top + 0.12),
                    e(0., s * b, top - 0.2),
                ],
                TRIM,
                1.,
            );
        }
    }
    m.bx(pt(q, top), [0.3, 0.2, d], 0x3a4650);
}
/// Window with frame and glazing bars, `o` at its middle.
fn pane(m: &mut Mesh, o: Pt, d: V, w: f32, h: f32, k: u32) {
    m.oriented(on(o, d, 0., 0., 0.02), [w, h, 0.1], k, d);
    for s in [-1., 1.] {
        m.oriented(
            on(o, d, s * w / 2., 0., 0.06),
            [0.12, h + 0.12, 0.18],
            TRIM,
            d,
        );
        m.oriented(
            on(o, d, 0., s * h / 2., 0.06),
            [w + 0.2, 0.12, 0.22],
            TRIM,
            d,
        );
    }
    m.oriented(on(o, d, 0., 0., 0.05), [0.06, h, 0.08], TRIM, d);
    m.oriented(on(o, d, 0., 0., 0.05), [w, 0.06, 0.08], TRIM, d);
}
/// The golf clubhouse: stone below, timber above and slate over it all.
fn clubhouse(m: &mut Mesh) {
    for (q, w, d, eave, top) in [
        (V(-68.4, -28.), 14.6, 15., 4.4, 8.),
        (V(-69.1, -42.), 12.8, 13., 3.2, 6.),
        (V(-69.1, -14.), 12.8, 13., 3.2, 6.),
    ] {
        m.bx(pt(q, eave / 2.), [w, eave, d], 0xdccdae);
        m.bx(pt(q, 0.55), [w + 0.16, 1.1, d + 0.16], 0x9a8f82);
        m.bx(pt(q, eave - 0.1), [w + 0.2, 0.22, d + 0.1], 0x6a4e39);
        gable(m, q, w, d, eave, top, SHAKE, 0xdccdae);
        // Half timbering on the gable that faces the camera.
        let o = pt(q + V(0., d / 2. - 0.1), 0.);
        for i in -4..=4 {
            let x = i as f32 * w / 9.;
            let h = (top - eave) * (1. - x.abs() / (w / 2.)) - 0.3;
            m.oriented(
                on(o, EAST, x, eave + h / 2., 0.03),
                [0.16, h.max(0.1), 0.1],
                0x6a4e39,
                EAST,
            );
        }
        let n = (w / 2.6) as i32;
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * w - w / 2.;
            pane(
                m,
                on(pt(q + V(0., d / 2.), 0.), EAST, x, 2.1, 0.),
                EAST,
                1.5,
                1.5,
                if i % 2 == 0 { LIT } else { GLASS },
            );
        }
        let n = (d / 2.6) as i32;
        for i in 0..n {
            let z = (i as f32 + 0.5) / n as f32 * d - d / 2.;
            pane(
                m,
                on(pt(q + V(-w / 2., 0.), 0.), SOUTH, z, 2.1, 0.),
                SOUTH,
                1.5,
                1.5,
                if i % 3 == 0 { LIT } else { GLASS },
            );
        }
        // Dormers and chimneys break up the slopes.
        for s in [-1., 1.] {
            for z in [-0.26, 0.26] {
                let c = q + V(s * w * 0.29, z * d);
                let y = eave + (top - eave) * 0.42;
                m.bx(pt(c, y + 0.35), [1.6, 1.3, 1.7], 0xdccdae);
                pane(
                    m,
                    on(pt(c + V(0., 0.85), 0.), EAST, 0., y + 0.4, 0.),
                    EAST,
                    0.8,
                    0.7,
                    LIT,
                );
                m.bx(pt(c, y + 1.05), [2., 0.16, 2.1], SHAKE);
            }
        }
        m.bx(
            pt(q + V(w * 0.16, -d * 0.34), top - 0.4),
            [1.1, 2.4, 1.1],
            0x896062,
        );
        m.bx(
            pt(q + V(w * 0.16, -d * 0.34), top + 0.85),
            [1.3, 0.2, 1.3],
            TRIM,
        );
    }
    // A cupola with a weathervane over the main room.
    let q = V(-68.4, -28.);
    m.bx(pt(q, 8.5), [1.7, 1.6, 1.7], TRIM);
    hip(m, q, 2.3, 2.3, 9.3, 1.2, SHAKE);
    m.drum(q, 10.4, 1.2, 0.04, 0xffbc27, 6);
    let o = [-69.1, 3.7, -7.35];
    m.oriented(o, [12.2, 1.2, 0.16], 0x1d4a34, EAST);
    lettering(
        m,
        on(o, EAST, 0., 0., 0.12),
        EAST,
        "CITY PARK GOLF",
        0.125,
        0xffe6b0,
    );
}
/// East High, red brick and pale terracotta, under its clock tower.
fn school(m: &mut Mesh) {
    let q = V(-63., 7.);
    m.bx(pt(q, 3.), [17.8, 6., 7.8], BRICKS);
    for (y, h, e) in [
        (0.4, 0.8, 0.2),
        (3.1, 0.2, 0.16),
        (5.4, 0.25, 0.2),
        (5.94, 0.16, 0.2),
    ] {
        m.bx(pt(q, y), [17.8 + e, h, 7.8 + e], 0xe7d7bb);
    }
    m.bx(pt(q, 6.), [17.2, 0.06, 7.2], 0x8f8478);
    for i in 0..19 {
        // Battlements along the front and the west side.
        m.bx(
            pt(q + V(-8.6 + i as f32 * 0.956, 3.85), 6.2),
            [0.5, 0.45, 0.25],
            0xe7d7bb,
        );
        if i < 8 {
            m.bx(
                pt(q + V(-8.85, -3.4 + i as f32 * 0.97), 6.2),
                [0.25, 0.45, 0.5],
                0xe7d7bb,
            );
        }
    }
    let front = pt(q + V(0., 3.9), 0.);
    for i in -4..=4 {
        if i == 0 {
            continue;
        }
        let x = i as f32 * 1.75 + if i > 0 { 0.6 } else { -0.6 };
        for y in [1.85, 4.3] {
            pane(
                m,
                on(front, EAST, x, y, 0.),
                EAST,
                1.15,
                1.7,
                if hash(i * 3 + y as i32) > 0.5 {
                    LIT
                } else {
                    GLASS
                },
            );
        }
        m.oriented(
            on(front, EAST, x + 0.875 * i.signum() as f32, 3., 0.08),
            [0.3, 5.4, 0.25],
            0x904c39,
            EAST,
        );
    }
    for i in -1..=1 {
        for y in [1.85, 4.3] {
            pane(
                m,
                on(pt(q + V(-8.9, 0.), 0.), SOUTH, i as f32 * 2.3, y, 0.),
                SOUTH,
                1.4,
                1.7,
                GLASS,
            );
        }
    }
    // Tower: paired buttresses, a clock on each visible face and four pinnacles.
    m.bx(pt(q, 6.6), [4.4, 13.2, 7.9], BRICKS);
    for (y, h) in [(8.2, 0.25), (12.2, 0.3), (13.2, 0.35)] {
        m.bx(pt(q, y), [4.7, h, 8.2], 0xe7d7bb);
    }
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let c = q + V(sx * 2.1, sz * 3.85);
            m.bx(pt(c, 6.9), [0.7, 13.8, 0.7], 0xe7d7bb);
            hip(m, c, 0.9, 0.9, 13.8, 1.5, 0x4f7f72);
        }
    }
    hip(m, q, 3.4, 6.4, 13.3, 1.7, 0x4f7f72);
    m.bx(pt(q, 15.6), [1.2, 1.6, 1.2], 0xe7d7bb);
    hip(m, q, 1.7, 1.7, 16.4, 1.5, 0x4f7f72);
    arch(m, front, EAST, 2., 2., LIT, 0xe7d7bb);
    arch(
        m,
        plus(front, [0., 8.5, 0.]),
        EAST,
        1.7,
        1.6,
        GLASS,
        0xe7d7bb,
    );
    for (o, d) in [
        (plus(front, [0., 6.2, 0.1]), EAST),
        (pt(q + V(-2.25, 0.), 10.4), SOUTH),
    ] {
        for (r, k, out) in [(1.05, 0x3a4650, 0.05), (0.92, 0xfff3d4, 0.08)] {
            for i in 0..24 {
                let v = |i: i32| {
                    let v = V(r, 0.).rot(i as f32 * TAU / 24.);
                    on(o, d, v.0, v.1, out)
                };
                m.tri(on(o, d, 0., 0., out), v(i), v(i + 1), k, 1.);
            }
        }
        m.oriented(on(o, d, 0., 0.3, 0.12), [0.08, 0.65, 0.04], 0x15161c, d);
        m.oriented(on(o, d, 0.2, 0., 0.12), [0.45, 0.08, 0.04], 0x15161c, d);
    }
    for s in [-1., 1.] {
        m.oriented(
            on(front, EAST, s * 5.4, 5.75, 0.2),
            [6., 0.95, 0.1],
            0x7d1f22,
            EAST,
        );
        lettering(
            m,
            on(front, EAST, s * 5.4, 5.75, 0.28),
            EAST,
            if s < 0. { "EAST" } else { "HIGH" },
            0.09,
            0xffe6b0,
        );
    }
}
/// The park's glasshouse. Its barrel roof peaks at six metres.
fn greenhouse(m: &mut Mesh) {
    let q = V(63., 7.);
    m.bx(pt(q, 0.4), [18., 0.8, 8.], 0xe2d3b6);
    m.bx(pt(q, 2.), [17.6, 2.8, 7.6], 0x254458);
    let arc = |i: i32| {
        let a = i as f32 * PI / 10.;
        (-a.cos() * 3.85, 3.3 + a.sin() * 2.6)
    };
    for i in 0..10 {
        let ((z, y), (w, h)) = (arc(i), arc(i + 1));
        for j in 0..12 {
            let x = -8.8 + j as f32 * 17.6 / 12.;
            m.quad(
                [
                    pt(q + V(x, z), y),
                    pt(q + V(x + 1.467, z), y),
                    pt(q + V(x + 1.467, w), h),
                    pt(q + V(x, w), h),
                ],
                [0x254458, 0x214255][(i + j) as usize % 2],
                1.,
            );
        }
        for j in 0..=12 {
            let x = -8.8 + j as f32 * 17.6 / 12.;
            let e = |z: f32, y: f32, d: f32| pt(q + V(x + d, z), y + 0.05);
            m.quad(
                [e(z, y, -0.07), e(z, y, 0.07), e(w, h, 0.07), e(w, h, -0.07)],
                0xfbf8f0,
                1.,
            );
        }
        m.bx(pt(q + V(0., z), y + 0.03), [17.8, 0.08, 0.1], 0xfbf8f0);
        // West end, a fan of glass.
        let e = |z: f32, y: f32| [q.0 - 8.82, y, q.1 + z];
        m.tri(e(0., 3.3), e(z, y), e(w, h), 0x254458, 1.);
    }
    for i in 0..=12 {
        m.bx(
            pt(q + V(-8.8 + i as f32 * 1.467, 3.84), 2.),
            [0.14, 2.8, 0.14],
            0xfbf8f0,
        );
        // Palms and orchids crowd the panes.
        let x = -8.1 + i as f32 * 1.35;
        m.bx(
            pt(q + V(x, 3.83), 1.5),
            [0.9, 1.1 + 0.7 * hash(i), 0.06],
            LEAF[i as usize % 3],
        );
        m.bx(
            pt(q + V(x + 0.2, 3.87), 1.7 + 0.5 * hash(i + 3)),
            [0.24, 0.24, 0.06],
            ROSES[i as usize % 5],
        );
    }
    for i in -2..=1 {
        let z = i as f32 * 1.7 + 0.85;
        m.bx(
            [q.0 - 8.83, 1.5, q.1 + z],
            [0.06, 1.4 + 0.5 * hash(i), 1.2],
            LEAF[(i + 2) as usize % 3],
        );
        m.bx(
            [q.0 - 8.87, 1.9, q.1 + z + 0.2],
            [0.06, 0.26, 0.26],
            ROSES[(i + 2) as usize],
        );
    }
    for i in -2..=2 {
        m.bx(
            [q.0 - 8.86, 2., q.1 + i as f32 * 1.7],
            [0.14, 2.8, 0.14],
            0xfbf8f0,
        );
    }
    for z in [-3.85, 3.85] {
        m.bx(pt(q + V(0., z), 3.36), [18., 0.24, 0.3], 0xfbf8f0);
    }
    m.bx(pt(q, 5.92), [17.8, 0.16, 0.5], 0xfbf8f0);
    m.bx(pt(q + V(0., 4.0), 3.5), [9., 1.05, 0.14], 0x1d4a34);
    lettering(
        m,
        pt(q + V(0., 4.1), 3.5),
        EAST,
        "ROSE GARDEN",
        0.11,
        0xffd8e0,
    );
}
/// Everything with a footprint. What the small arena has too, it draws.
fn place(m: &mut Mesh, Cover(p, r, k): Cover) {
    let west = p.0 < 0.;
    let round = |a: f32, b: f32| (a - b).abs() < 0.01;
    match k {
        26..=30 => {}
        22 if r.0 > 5. => {}
        22 if r.1 > 2. && p.1 > 20. => {
            cover(m, p, r, k);
            m.drum(p, 1.17, 0.9, 0.62, 0xc9b9a0, 14);
            if west {
                // Colorado and her companions, as on the Esplanade.
                m.rigid(pt(p, 2.), |m| {
                    for (v, y, w, h) in [
                        (V(0., 0.), 2.9, 0.62, 1.7),
                        (V(0., 0.), 4., 0.38, 0.45),
                        (V(0.75, 0.2), 1.9, 0.5, 1.2),
                        (V(-0.75, 0.2), 1.9, 0.5, 1.2),
                        (V(0.75, 0.2), 2.7, 0.3, 0.3),
                        (V(-0.75, 0.2), 2.7, 0.3, 0.3),
                    ] {
                        m.bx(pt(p + v, y), [w, h, w * 0.8], 0x4f7a66);
                    }
                    m.oriented(pt(p + V(0.45, 0.), 3.7), [0.14, 1.2, 0.14], 0x4f7a66, EAST);
                    m.oriented(pt(p + V(0.45, 0.), 4.4), [0.5, 0.4, 0.06], 0x4f7a66, EAST);
                });
            } else {
                m.drum(p, 2.05, 0.14, 1.25, TRIM, 24);
                m.drum(p, 2.2, 0.7, 0.24, 0xc9b9a0, 10);
                m.drum(p, 2.9, 0.12, 0.7, TRIM, 20);
            }
        }
        22 if round(r.0, 0.7) => {
            // Hedge that runs away from the camera.
            m.bx(pt(p, 0.58), [1.3, 1.16, 2. * r.1], 0x558b44);
            for i in 0..14 {
                let z = (i as f32 + 0.5) / 14. * 2. * r.1 - r.1;
                m.bx(
                    pt(p + V(0.3 - 0.6 * (i & 1) as f32, z), 1.02),
                    [0.56, 0.36, 0.5],
                    LEAF[i % 3],
                );
                m.bx(
                    pt(p + V(-0.66, z), 0.3 + 0.4 * hash(i as i32)),
                    [0.09, 0.17, 0.17],
                    ROSES[i % 5],
                );
            }
        }
        22 if round(r.0, 1.2) => crate_or_trough(m, p, west),
        23 if round(r.1, 2.3) => {
            let paint = [0x2f7f86, 0xb8342c, 0xe8e2d4, 0x35564a, 0xf0a51e]
                [(p.1.abs() * 1.7 + p.0 * 0.3).abs() as usize % 5];
            street::car(m, p, V(0., if west { 1. } else { -1. }), paint, 0., false);
        }
        23 if round(r.0, 3.) => mound(m, p, west),
        23 if round(r.0, 1.5) => cart(m, p, west),
        24 if round(r.0, 1.2) => {
            // Robert Burns has watched this lake since 1904.
            m.bx(pt(p, 0.2), [2.4, 0.4, 2.4], 0xb7a68c);
            m.bx(pt(p, 1.25), [2.2, 1.9, 2.2], 0xc9b9a0);
            m.bx(pt(p, 2.29), [2.4, 0.22, 2.4], 0xb7a68c);
            m.rigid(pt(p, 2.4), |m| {
                for (y, w, h) in [(2.85, 0.5, 0.95), (3.75, 0.72, 0.95), (4.45, 0.36, 0.4)] {
                    m.bx(pt(p, y), [w, h, w * 0.75], 0x4f6a5a);
                }
            });
            m.bx(pt(p + V(0., 1.12), 1.3), [1.4, 0.6, 0.06], 0xffbc27);
        }
        24 if round(r.1, 1.2) => {
            if west {
                stall(m, p)
            } else {
                pergola(m, p)
            }
        }
        24 if round(r.1, 0.5) && p.0.abs() < 30. => trellis(m, p),
        24 if round(r.1, 0.5) => {
            m.bx(
                pt(p, 1.2),
                [3.9, 2.4, 0.8],
                if west { 0x1d4a34 } else { 0x7a3b22 },
            );
            m.bx(pt(p, 0.2), [4., 0.4, 1.], 0x9a8f82);
            m.bx(pt(p, 2.32), [4., 0.16, 1.], TRIM);
            let o = pt(p + V(0., 0.44), 0.);
            for (y, text, size) in if west {
                [(1.72, "HOLE 18", 0.075), (0.92, "PAR 4", 0.075)]
            } else {
                [(1.72, "DINOSAURS", 0.064), (0.92, "THIS WAY", 0.064)]
            } {
                lettering(m, on(o, EAST, 0., y, 0.), EAST, text, size, 0xffe6b0);
            }
        }
        25 if r.1 > 4. => bus(m, p, west),
        _ => cover(m, p, r, k),
    }
}
fn crate_or_trough(m: &mut Mesh, p: V, west: bool) {
    if west {
        // Palisade peaches, chiles, corn and melons in slatted boxes.
        for i in 0..2 {
            let q = p + V(i as f32 * 1.2 - 0.6, 0.);
            for j in 0..3 {
                m.bx(
                    pt(q, 0.17 + 0.35 * j as f32),
                    [1.16, 0.3, 1.36],
                    [PLANK, 0xe4a566][(i + j) % 2],
                );
            }
            for n in 0..12 {
                let v = V((n % 4) as f32 * 0.27 - 0.4, (n / 4) as f32 * 0.4 - 0.4);
                m.drum(q + v, 1., 0.2, 0.14, [0xf39a4a, 0x5f9a3a][i], 7);
            }
        }
    } else {
        m.bx(pt(p, 0.5), [2.3, 1., 1.3], 0xc9b9a0);
        m.bx(pt(p, 0.92), [2.4, 0.2, 1.4], 0xe2d3b6);
        for n in 0..18 {
            let v = V((n % 6) as f32 * 0.38 - 0.95, (n / 6) as f32 * 0.42 - 0.42);
            m.drum(p + v, 0.9, 0.22, 0.2, LEAF[n % 3], 6);
            m.drum(p + v, 1.1, 0.1, 0.12, ROSES[n % 5], 6);
        }
    }
}
fn mound(m: &mut Mesh, p: V, west: bool) {
    if west {
        // A raised tee behind old railway ties.
        for j in 0..4 {
            m.bx(
                pt(p, 0.2 + 0.4 * j as f32),
                [6. - 0.08 * j as f32, 0.38, 3. - 0.08 * j as f32],
                [0x6a4e39, 0x67442e][j % 2],
            );
        }
        m.bx(pt(p, 1.62), [5.6, 0.16, 2.6], 0xadcd62);
        for x in [-1.6, 1.6] {
            m.drum(p + V(x, 0.8), 1.7, 0.16, 0.16, 0xd8352c, 8);
        }
        m.drum(p + V(0.2, 0.2), 1.7, 0.1, 0.06, 0xfbf8f0, 6);
        return;
    }
    // A block straight from the quarry, with its tenant half uncovered.
    for j in 0..4 {
        let f = j as f32;
        m.bx(
            pt(p + V(0.05 * (f * 2.).sin(), 0.), 0.21 + 0.425 * f),
            [6. - 0.1 * (j % 2) as f32, 0.43, 3. - 0.08 * (j % 2) as f32],
            [0xbd8a62, 0xa9744f, 0xc99a70, 0xb58058][j],
        );
    }
    let bone = |m: &mut Mesh, a: V, b: V, w: f32, y: f32| {
        let d = b - a;
        m.oriented(
            pt(p + (a + b) * 0.5, y),
            [d.len(), 0.09, w],
            0xfff0d2,
            d.unit(),
        );
    };
    for i in 0..9 {
        let f = i as f32;
        let v = |f: f32| V(-2.5 + f * 0.52, 0.5 * (f * 0.55).sin());
        bone(m, v(f), v(f + 1.), 0.2 + 0.03 * f, 1.72);
        if (3..8).contains(&i) {
            for s in [-1., 1.] {
                bone(m, v(f), v(f) + V(-0.2, s * 0.85), 0.09, 1.72);
            }
        }
    }
    bone(m, V(2.1, -0.45), V(2.75, -0.75), 0.7, 1.74);
    // A paleontologist's brushes and flags stayed behind.
    for x in [-2.4, -0.4, 1.6] {
        m.bx(pt(p + V(x, 1.2), 1.95), [0.04, 0.5, 0.04], 0x3a4650);
        m.bx(pt(p + V(x + 0.14, 1.2), 2.12), [0.26, 0.16, 0.03], 0xf08a24);
    }
}
fn cart(m: &mut Mesh, p: V, west: bool) {
    let b = |m: &mut Mesh, x: f32, y: f32, z: f32, s: Pt, k: u32| m.bx(pt(p + V(x, z), y), s, k);
    for x in [-0.95, 0.95] {
        for z in [-0.8, 0.8] {
            b(m, x, 0.3, z, [0.6, 0.6, 0.2], 0x1c1c22);
            b(m, x, 0.3, z * 1.12, [0.28, 0.28, 0.05], 0xa0a7aa);
        }
    }
    if west {
        b(m, 0., 0.48, 0., [3., 0.4, 1.5], 0xfbf8f0);
        b(m, 1.15, 0.8, 0., [0.7, 0.4, 1.5], 0xfbf8f0);
        b(m, -0.2, 0.85, 0., [0.6, 0.3, 1.4], 0x1d4a34);
        b(m, -0.5, 1.15, 0., [0.14, 0.5, 1.4], 0x1d4a34);
        for x in [-0.85, 0.85] {
            for z in [-0.75, 0.75] {
                b(m, x, 1.2, z, [0.07, 0.9, 0.07], 0x99aebb);
            }
        }
        b(m, 0., 1.63, 0., [2.4, 0.14, 1.8], 0xfbf8f0);
        for (z, k) in [(-0.4, 0xd8352c), (0.4, 0x2d5fa0)] {
            b(m, -1.25, 0.95, z, [0.34, 0.9, 0.34], k);
            for i in 0..3 {
                b(
                    m,
                    -1.33 + 0.08 * i as f32,
                    1.5,
                    z,
                    [0.04, 0.4, 0.04],
                    0xa0a7aa,
                );
            }
        }
        return;
    }
    // Popcorn wagon.
    b(m, 0., 0.62, 0., [2.8, 0.6, 1.5], 0xc8352c);
    b(m, 0., 1.2, 0., [2.5, 0.6, 1.3], LIT);
    for i in 0..5 {
        b(
            m,
            -1.2 + 0.6 * i as f32,
            1.2,
            0.67,
            [0.08, 0.62, 0.08],
            TRIM,
        );
    }
    for i in 0..8 {
        b(
            m,
            -1.31 + 0.375 * i as f32,
            1.6,
            0.,
            [0.375, 0.2, 1.8],
            if i % 2 == 0 { 0xc8352c } else { 0xfbf8f0 },
        );
    }
    b(m, 0., 0.62, 0.78, [2.2, 0.36, 0.05], 0xffbc27);
}
fn bus(m: &mut Mesh, p: V, west: bool) {
    let m = &mut m.coat();
    let paint = if west { 0xf4f2ec } else { 0xf5b01e };
    let b = |m: &mut Mesh, x: f32, y: f32, z: f32, s: Pt, k: u32| m.bx(pt(p + V(x, z), y), s, k);
    b(m, 0., 1.75, 0., [2.5, 2.5, 8.8], paint);
    b(m, 0., 0.6, 0., [2.6, 0.4, 9.], 0x23262c);
    b(
        m,
        0.,
        3.08,
        0.,
        [2.4, 0.24, 8.6],
        if west { 0xd9dde0 } else { 0xfbf0d8 },
    );
    for z in [-3., 2.8] {
        for x in [-1.2, 1.2] {
            b(m, x, 0.5, z, [0.24, 1., 1.], 0x1c1c22);
            b(m, x * 1.09, 0.5, z, [0.05, 0.45, 0.45], 0xa0a7aa);
        }
    }
    for i in 0..8 {
        b(
            m,
            -1.26,
            2.2,
            -3.6 + i as f32 * 1.02,
            [0.06, 0.9, 0.86],
            GLASS,
        );
    }
    b(m, 0., 2.1, 4.42, [2.1, 1.1, 0.08], GLASS);
    for x in [-0.95, 0.95] {
        b(m, x, 1., 4.45, [0.3, 0.26, 0.08], 0xfff6ba);
    }
    let o = pt(p + V(-1.3, 0.), 0.);
    if west {
        for (y, k) in [(1.35, 0xc8352c), (1.1, 0x2d5fa0)] {
            b(m, -1.27, y, 0., [0.06, 0.2, 8.8], k);
        }
        b(m, 0., 2.86, 4.44, [1.9, 0.4, 0.08], 0x15161c);
        lettering(m, pt(p + V(0., 4.5), 2.86), EAST, "17 AV", 0.044, 0xffb84a);
    } else {
        for y in [1.05, 1.6] {
            b(m, -1.27, y, 0., [0.06, 0.08, 8.8], 0x15161c);
        }
        lettering(
            m,
            on(o, SOUTH, 0., 1.34, 0.02),
            SOUTH,
            "SCHOOL BUS",
            0.04,
            0x15161c,
        );
    }
    for z in [-2.6, 0.4, 2.8] {
        b(m, 0., 3.2, z, [1.2, 0.03, 0.9], 0x9ca9bb);
    }
}
fn stall(m: &mut Mesh, p: V) {
    let n = ((p.0.abs() - 46.) / 4.6 + (p.1 / 8.6).floor() * 2.) as usize;
    let stripe = [0x2f8172, 0xc8372f, 0xe0a030, 0x2d5fa0, 0x8c4a8e][n % 5];
    m.bx(pt(p + V(0., -0.35), 1.1), [3.8, 2.2, 1.6], 0xcbb994);
    m.bx(pt(p + V(0., 0.5), 0.45), [3.9, 0.9, 1.3], 0xdac59c);
    for i in 0..5 {
        m.bx(
            pt(p + V(i as f32 * 0.78 - 1.56, 1.16), 0.45),
            [0.7, 0.86, 0.05],
            if i % 2 == 0 { stripe } else { 0xfbf8f0 },
        );
    }
    // Three crates of fruit on the counter, tilted towards the shopper.
    for i in 0..3 {
        let q = p + V(i as f32 * 1.24 - 1.24, 0.72);
        m.bx(pt(q, 1.), [1.14, 0.22, 0.86], PLANK);
        let k = [0xf39a4a, 0xd8352c, 0x5f9a3a, 0xf5d23c, 0x7a3f8c, 0xe8486a][(n + i) % 6];
        for j in 0..15 {
            let v = V((j % 5) as f32 * 0.21 - 0.42, (j / 5) as f32 * 0.25 - 0.25);
            m.drum(q + v, 1.08, 0.14, 0.1, k, 6);
        }
    }
    for x in [-1.92, 1.92] {
        for z in [-1.1, 1.1] {
            m.bx(pt(p + V(x, z), 1.1), [0.09, 2.2, 0.09], 0xa0a7aa);
        }
    }
    for i in 0..8 {
        let k = if i % 2 == 0 { stripe } else { 0xfbf8f0 };
        let x = i as f32 * 0.5 - 1.75;
        m.bx(pt(p + V(x, 0.), 2.3), [0.5, 0.2, 2.4], k);
        m.bx(pt(p + V(x, 1.22), 2.1), [0.48, 0.3, 0.04], k);
    }
    m.bx(pt(p + V(1.5, 1.28), 1.5), [0.5, 0.4, 0.05], 0x20302c);
}
fn pergola(m: &mut Mesh, p: V) {
    let n = (p.0 * 1.7 + p.1).abs() as i32;
    m.bx(pt(p, 1.05), [3.5, 2.1, 1.9], 0x558b44);
    for x in [-1.85, 0., 1.85] {
        for z in [-1.05, 1.05] {
            m.bx(pt(p + V(x, z), 1.1), [0.2, 2.2, 0.2], 0xfbf8f0);
        }
    }
    for z in [-1.05, 1.05] {
        m.bx(pt(p + V(0., z), 2.2), [4., 0.18, 0.18], 0xfbf8f0);
    }
    for i in 0..9 {
        m.bx(
            pt(p + V(i as f32 * 0.47 - 1.88, 0.), 2.32),
            [0.13, 0.16, 2.4],
            0xfbf8f0,
        );
    }
    let (a, b) = (ROSES[n as usize % 5], ROSES[(n as usize + 2) % 5]);
    for i in 0..46 {
        let (u, y) = (hash(i + n) * 3.6 - 1.8, 0.2 + hash(i + n + 50) * 1.9);
        let k = if i % 3 == 0 { b } else { a };
        m.oriented(pt(p + V(u, 1.), y), [0.2, 0.2, 0.12], k, V(0.7, 0.71));
        m.bx(pt(p + V(-1.78, u * 0.52), y), [0.1, 0.17, 0.17], k);
        m.drum(
            p + V(u, (hash(i + 9) - 0.5) * 1.9),
            2.2,
            0.14,
            0.13,
            if i % 2 == 0 { k } else { 0x629740 },
            6,
        );
    }
}
fn trellis(m: &mut Mesh, p: V) {
    m.bx(pt(p, 0.3), [4., 0.6, 1.], 0xc9b9a0);
    m.bx(pt(p, 1.4), [3.8, 1.7, 0.5], 0x558b44);
    for i in 0..9 {
        m.bx(
            pt(p + V(i as f32 * 0.47 - 1.88, 0.3), 1.4),
            [0.07, 1.8, 0.07],
            0x1f5f58,
        );
    }
    for y in [0.9, 1.4, 1.9] {
        m.bx(pt(p + V(0., 0.3), y), [3.9, 0.07, 0.07], 0x1f5f58);
    }
    m.bx(pt(p, 2.31), [4., 0.18, 1.], 0x1f5f58);
    for i in 0..30 {
        let q = p + V(hash(i) * 3.7 - 1.85, 0.34);
        m.oriented(
            pt(q, 0.7 + hash(i + 30) * 1.45),
            [0.19, 0.19, 0.1],
            [0x8a4fc0, 0xb48ae0, 0xfbf0e4][i as usize % 3],
            V(0.7, 0.71),
        );
    }
}
fn dress(m: &mut Mesh, layout: &[Cover]) {
    // Bulb strings over the jazz lawn and the market.
    let mut spans = vec![];
    for s in [-1., 1.] {
        spans.extend([
            (V(s * 6.6, 30.6), V(s * 15.4, 34.6)),
            (V(s * 15.4, 34.6), V(s * 25.4, 32.)),
            (V(s * 15.4, 34.6), V(s * 8.4, 43.6)),
            (V(s * 15.4, 34.6), V(s * 20., 42.4)),
            (V(s * 25.4, 32.), V(s * 32.4, 43.)),
        ]);
    }
    spans.push((V(-6.6, 30.6), V(6.6, 30.6)));
    for z in [21.4, 29.6, 38.4] {
        spans.extend([
            (V(-75., z), V(-65.6, z)),
            (V(-65.6, z), V(-54.4, z)),
            (V(-54.4, z), V(-46.4, z)),
        ]);
    }
    let mut poles: Vec<V> = vec![];
    for (a, b) in spans {
        bulbs(m, a, b);
        for p in [a, b] {
            if poles.iter().all(|&q| (q - p).len() > 0.1) {
                m.drum(p, 0., 5., 0.07, 0x3c3a3a, 6);
                poles.push(p);
            }
        }
    }
    let mut lamps = vec![];
    for s in [-1., 1.] {
        for (x, z) in [
            (5., 16.4),
            (16.4, 20.),
            (27.6, 16.4),
            (17., -12.4),
            (28., -15.4),
            (36.4, -8.),
            (36.4, 10.),
            (42.6, -20.),
            (42.6, 4.),
            (36.4, 25.),
            (42.6, 34.4),
            (36.4, -32.),
            (46., -7.),
            (2.4, -28.),
            (2.4, -49.),
        ] {
            lamps.push(V(s * x, z));
        }
    }
    for q in lamps {
        let look = Look {
            glow: 1.6,
            ..Look::of(0xffffff)
        };
        m.model(Model::LAMP, Pose::stand(q, 0., V(1., 0.)), look);
    }
    // Blankets, wherever the lawn leaves room.
    for (i, &(x, z)) in [
        (8., 36.2),
        (15.6, 31.6),
        (23.4, 33.),
        (23.6, 40.),
        (15.8, 42.4),
        (4., 32.6),
        (9.4, 44.4),
        (32.4, 31.8),
        (30., 43.6),
        (20.4, 23.4),
        (27.6, 22.6),
        (10.4, 24.),
        (29.8, -29.6),
        (28.4, -36.8),
        (22., -32.6),
        (29.4, -47.4),
    ]
    .iter()
    .enumerate()
    {
        for (j, s) in [-1., 1.].into_iter().enumerate() {
            let q = V(
                s * x + 0.6 * (hash(i as i32 + 9 * j as i32) - 0.5),
                z + hash(i as i32 + 20 * j as i32) - 0.5,
            );
            if free(layout, q, 1.5) {
                blanket(m, i * 2 + j * 3, q, false);
            }
        }
    }
    // Bikes by the lake, and a rack of them before the school.
    for i in 0..6 {
        bike(m, V(-37.2 + 0.1 * i as f32, -10. - i as f32 * 0.9));
        bike(m, V(-51.6 - i as f32 * 0.01, 2. + i as f32 * 0.9));
    }
    // The end of a fun run, on the east road.
    for x in [36.6, 42.4] {
        m.bx([x, 2.3, 16.8], [0.24, 4.6, 0.24], 0x3a4650);
    }
    m.bx([39.5, 4.7, 16.8], [6.2, 1.1, 0.24], 0xc8352c);
    lettering(m, [39.5, 4.7, 16.96], EAST, "FINISH", 0.1, 0xfff0d2);
    for i in 0..11 {
        for j in 0..3 {
            let q = V(37. + i as f32 * 0.48, 16.2 + j as f32 * 0.48);
            slab(
                m,
                q - V(0.24, 0.24),
                q + V(0.24, 0.24),
                0.0465,
                if (i + j) % 2 == 0 { 0x15161c } else { 0xfbf8f0 },
            );
        }
    }
    // Geese everywhere that nobody is standing yet.
    let mut nests: Vec<V> = vec![];
    for i in 0..170 {
        let q = V(hash(i + 40) * 150. - 75., hash(i + 640) * 100. - 50.);
        if !free(layout, q, 0.8)
            || in_lake(q, 1.4)
            || nests.iter().any(|&n| (n - q).len() < 3.)
            || (q.0.abs() - 39.5).abs() < 3.
        {
            continue;
        }
        nests.push(q);
        goose(m, q, 0., V(1., 0.).rot(i as f32 * 2.4), i % 3 == 0, None);
    }
    goose(m, STAGE + V(3.4, 4.6), 1.2, V(0.3, 0.95), false, None);
    // Tulip beds in the gaps of the groves.
    for (n, &(x, z, r)) in [
        (21.6, -23.8, 0.),
        (30.4, -39.4, 1.5),
        (47., -9.4, 1.3),
        (34.2, 47., 1.3),
        (57.6, -10., 1.3),
    ]
    .iter()
    .enumerate()
    {
        for s in [-1., 1.] {
            if r > 0. && free(layout, V(s * x, z), r) {
                flowerbed(m, n, V(s * x, z), r);
            }
        }
    }
}
/// A Denver square: brick, a porch and a hipped roof.
fn house(m: &mut Mesh, q: V, n: usize) {
    let brick = [0xa85440, 0xc49474, 0x904c39, 0xb49172][n % 4];
    m.bx(pt(q, 2.3), [7., 4.6, 7.6], brick);
    m.bx(pt(q, 0.35), [7.2, 0.7, 7.8], 0xb7a68c);
    m.bx(pt(q, 4.6), [7.6, 0.24, 8.2], TRIM);
    hip(
        m,
        q,
        8.,
        8.6,
        4.7,
        2.1,
        [0x5a5048, 0x6b4a3c, 0x4c5f6b][n % 3],
    );
    for (d, o, w) in [(EAST, V(0., 3.8), 7.), (SOUTH, V(-3.5, 0.), 7.6)] {
        for u in [-0.28, 0.28] {
            for y in [1.5, 3.5] {
                pane(
                    m,
                    on(pt(q + o, 0.), d, u * w, y, 0.),
                    d,
                    1.3,
                    1.2,
                    if hash(n as i32 * 5 + (u * 9.) as i32 + y as i32) > 0.
                        && (n + y as usize) % 2 == 0
                    {
                        LIT
                    } else {
                        GLASS
                    },
                );
            }
        }
    }
    m.bx(pt(q + V(0., 4.7), 2.5), [6.4, 0.2, 2.], TRIM);
    for x in [-3., 3.] {
        m.bx(pt(q + V(x, 5.5), 1.2), [0.35, 2.4, 0.35], TRIM);
    }
    m.bx(pt(q + V(1.6, -1.), 7.), [0.9, 1.8, 0.9], 0x896062);
}
/// The streets around the park, out to where the camera stops.
fn beyond(m: &mut Mesh) {
    skyline(m, 38., 2.1);
    for s in [-1., 1.] {
        // York Street and Colorado Boulevard.
        slab(
            m,
            V(s * 84. - 3.4, -80.),
            V(s * 84. + 3.4, 80.),
            0.026,
            0xcbbd9f,
        );
        slab(
            m,
            V(s * 84. - 3., -80.),
            V(s * 84. + 3., 80.),
            0.032,
            0x454853,
        );
        for i in -25..=25 {
            m.line(
                V(s * 84., i as f32 * 3.),
                V(s * 84., i as f32 * 3. + 1.4),
                0.039,
                0.12,
                0xffbc27,
            );
        }
        for (i, z) in [-47., -12., 18., 41.].into_iter().enumerate() {
            let k = [0xb9c2c8, 0x23486c, 0x8e2320, 0xe8e2d4][i];
            street::car(m, V(s * 84. + 1.5, z + 5. * s), V(0., 1.), k, 0., false);
        }
        for i in 0..9 {
            house(
                m,
                V(s * 94., -46. + i as f32 * 12.),
                i + usize::from(s > 0.),
            );
        }
        for i in 0..7 {
            models::tree(
                m,
                V(s * 78.8, -44. + i as f32 * 15.),
                if s > 0. { 1.7 } else { 1.2 },
            );
        }
    }
    // Seventeenth Avenue in the south, kept low.
    slab(m, V(-81., 57.), V(81., 63.), 0.026, 0xcbbd9f);
    slab(m, V(-80.6, 57.4), V(80.6, 62.6), 0.0325, 0x454853);
    for i in -26..=26 {
        m.line(
            V(i as f32 * 3., 60.),
            V(i as f32 * 3. + 1.4, 60.),
            0.0395,
            0.12,
            0xffbc27,
        );
    }
    for (x, k) in [
        (-60., 0x35564a),
        (-22., 0xb8342c),
        (14., 0xe8e2d4),
        (52., 0x2f7f86),
    ] {
        street::car(m, V(x, 61.3), V(1., 0.), k, 0., false);
    }
    // Neither side of the park road gets a tree in the middle of it.
    let clear = |x: f32| (x.abs() - 39.5).abs() > 4.5;
    for i in -6..=6 {
        let x = i as f32 * 12.;
        house(m, V(x, 71.), (i + 9) as usize);
        if clear(x + 3.) {
            models::tree(m, V(x + 3., 54.8), 1.1);
        }
        if clear(x - 3.) {
            flowerbed(m, (i + 6) as usize, V(x - 3., 54.4), 1.2);
        }
        if clear(x + 5.) {
            models::tree(m, V(x + 5., -56. - 3. * hash(i)), 1.7);
        }
        if clear(x - 1.) {
            spruce(m, V(x - 1., -58. - 4. * hash(i + 3)), 5. + 2. * hash(i));
        }
        if clear(x + 9.) {
            spruce(m, V(x + 9., -63.), 6. + 2. * hash(i + 20));
            table(m, V(x + 9., -53.8));
        }
    }
    // The course runs on behind the clubhouse.
    for (i, x) in [-64., -30., -12., 24., 48.].into_iter().enumerate() {
        patch(m, V(x, -66.), V(8., 5.), 0.0115, 0xadcd62, i as i32);
        patch(m, V(x + 7., -61.6), V(2.4, 1.3), 0.0245, SAND, i as i32);
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    jets(m, lights, V(0., 2.), t);
    // The rose garden's pool spills over two bowls, and a jet marks the formal garden.
    for (q, r, y, n) in [
        (V(60., 30.), 1.25, 2.1, 16),
        (V(60., 30.), 0.7, 3., 10),
        (V(0., -43.5), 0.3, 2.6, 12),
    ] {
        for i in 0..n {
            let v = V(1., 0.).rot(i as f32 * TAU / n as f32 + 0.2 * (t * 1.3).sin());
            let (a, b) = (
                q + v * r,
                q + v * (r + 0.5 + 0.06 * (t * 7. + i as f32).sin()),
            );
            let w = V(-v.1, v.0) * 0.045;
            let low = if y > 2.95 { 2.1 } else { 1.2 };
            m.glow(|m| {
                m.quad(
                    [pt(a - w, y), pt(a + w, y), pt(b + w, low), pt(b - w, low)],
                    0xbfe6ff,
                    0.75,
                );
            });
        }
    }
    // Evening glitter on the lake.
    for i in 0..110 {
        let phase = t * (0.7 + hash(i)) + hash(i + 31) * 9.;
        let on = phase.fract();
        let n = i + 110 * (phase as i32 % 7);
        let p = V(hash(n + 11) * 60. - 30., -9.6 + hash(n + 77) * 23.);
        let w = 0.17 * (on * PI).sin();
        let k = if p.1 < -4. { 0xffc36a } else { 0xffe8c8 };
        m.glow(|m| m.line(p - V(w, 0.), p + V(w, 0.), 0.05, 0.035, k));
    }
    // Families of geese paddle clear of the boats.
    for (i, &(x, z, r)) in [(-4., -6.6, 1.5), (18., 11., 1.3), (-28., -6.6, 1.5)]
        .iter()
        .enumerate()
    {
        for j in 0..2 {
            let a = t * 0.28 + i as f32 * 2. - j as f32 * 0.62;
            let v = V(r, 0.).rot(a);
            goose(
                m,
                V(x + v.0, z + v.1 * 0.6),
                -0.16,
                V(-v.1, v.0 * 0.6).unit(),
                false,
                None,
            );
        }
    }
    flock(
        m,
        V(-100. + (t * 6.) % 210., -9. + 6. * (t * 0.13).sin()),
        t,
    );
    flag(m, HALL, t);
}
