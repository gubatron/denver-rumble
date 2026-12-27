use super::denver::lettering;
use super::tennyson::*;
use super::*;
pub(super) const SCENE: Scene = Scene {
    focus: V(-8.8, -21.6),
    reach: 27.,
    signs: &[
        (0., -17.5, 4., 13., 0xffb45c),
        (-19.5, -18.3, 3., 9., 0xffc078),
        (-33.4, -22., 3.1, 8., 0xffa45c),
        (19.5, -18.3, 3., 9., 0xffc078),
        (-14., 8.2, 2.8, 8., 0xffb768),
        (14., 8.2, 2.8, 8., 0xffb768),
        (-25., 18.5, 4.5, 11., 0xffa850),
        (25., 18.5, 4.5, 11., 0xffa850),
        (0., 17., 4., 11., 0xff9a70),
        (-60., -17., 4., 12., 0xffb768),
        (60., -17., 4., 12., 0xffb768),
        (-35., 24., 3., 9., 0xffc078),
        (35., 24., 3., 9., 0xffc078),
        (62., 33., 4.5, 12., 0xffa850),
        (31., 33., 4.5, 12., 0xffa850),
        (-33., -40., 4., 12., 0xffd9a0),
        (33., -40., 4., 12., 0xc8f0a0),
    ],
    build,
    live,
};
const WALK: u32 = 0x7f786e;
const LAWN: u32 = 0x77aa52;
const SOIL: u32 = 0x6b4b36;
const HUGE_BBQ: V = V(-31., -23. - PIT_DEPTH);
const HUGE_CAT: V = V(-19.5, -20. - APRON);
/// The street grid is the small arena's, three units further south.
const SHIFT: V = V(0., 3.);

/// Bars across a street that runs left to right (`turn` false) or away.
fn crossing(m: &mut Mesh, at: V, n: i32, turn: bool, bright: bool) {
    for i in 0..n {
        let c = if bright {
            [0xc9503a, 0xf0b63c, 0x2f8f98, 0xe8e2d4][i as usize % 4]
        } else {
            0xe8e2d4
        };
        let a = (i as f32 - (n - 1) as f32 / 2.) * 1.25;
        let (x, z, w, d) = if turn {
            (at.0 + a, at.1, 0.35, 1.2)
        } else {
            (at.0, at.1 + a, 1.2, 0.35)
        };
        flat(m, [x - w, x + w], [z - d, z + d], 0.034, c);
    }
}
/// Joints between slabs, from corner `a` to corner `b`.
fn slabs(m: &mut Mesh, a: V, b: V, step: f32) {
    for i in 0..=((b.0 - a.0) / step) as i32 {
        let x = a.0 + i as f32 * step;
        m.line(V(x, a.1), V(x, b.1), 0.018, 0.05, WALK);
    }
    for i in 0..=((b.1 - a.1) / step) as i32 {
        let z = a.1 + i as f32 * step;
        m.line(V(a.0, z), V(b.0, z), 0.024, 0.05, WALK);
    }
}
/// The corners nobody would photograph, which people still fight in.
fn back_lots(m: &mut Mesh) {
    // A painted court behind the theater, for the crew and their buskers.
    slabs(m, V(-12.8, -51.4), V(12.8, -37.6), 1.6);
    for s in [-1., 1.] {
        let q = V(s * 8.6, -45.);
        for (i, c) in [0x2f6f86, 0xf0b63c, 0xc9503a, CREAM]
            .into_iter()
            .enumerate()
        {
            m.drum(
                q,
                0.022,
                0.006 * (i + 1) as f32,
                2.9 - i as f32 * 0.7,
                c,
                32,
            );
        }
        for i in 0..10 {
            let d = V(1., 0.).rot(i as f32 * std::f32::consts::TAU / 10.);
            m.line(q + d * 3.2, q + d * 3.9, 0.034, 0.22, 0x2f8f98);
        }
        // Lots beside and behind the shops: slabs, and painted stalls.
        slabs(
            m,
            V(f32::min(s * 67., s * 75.8), -32.4),
            V(f32::max(s * 67., s * 75.8), -20.2),
            2.2,
        );
        slabs(
            m,
            V(f32::min(s * 5.8, s * 18.), 20.6),
            V(f32::max(s * 5.8, s * 18.), 28.4),
            2.,
        );
        slabs(
            m,
            V(f32::min(s * 50.4, s * 63.8), 23.4),
            V(f32::max(s * 50.4, s * 63.8), 28.4),
            2.,
        );
        slabs(
            m,
            V(f32::min(s * 26., s * 41.4), -35.4),
            V(f32::max(s * 26., s * 41.4), -32.2),
            1.6,
        );
        for i in 0..4 {
            let z = -31.4 + i as f32 * 2.7;
            m.line(V(s * 75.8, z), V(s * 73.4, z), 0.032, 0.1, PAINT);
        }
        for i in 0..5 {
            let x = s * (28.4 + i as f32 * 2.7);
            m.line(V(x, 28.4), V(x, 25.2), 0.032, 0.1, PAINT);
        }
    }
    yard_lights(m, V(-12.4, -50.6), V(12.4, -43.), false);
    // Shuffleboard and a beanbag pitch in the brewery's yard.
    for (x, c) in [(20.4, 0x2f6f86), (31.4, 0xa85440), (61.6, 0x2f8f98)] {
        flat(m, [x - 2.8, x + 2.8], [45.8, 49.2], 0.032, c);
        for z in [46., 49.] {
            m.line(V(x - 2.6, z), V(x + 2.6, z), 0.04, 0.08, CREAM);
        }
        for s in [-1., 1.] {
            disc_flat(m, V(x + s * 1.7, 47.5), 0.9, CREAM);
            disc_flat(m, V(x + s * 1.7, 47.5), 0.55, 0xf0b63c);
        }
    }
}
fn disc_flat(m: &mut Mesh, q: V, r: f32, c: u32) {
    m.drum(q, 0.03, if r > 0.6 { 0.01 } else { 0.017 }, r, c, 20);
}
fn ground(m: &mut Mesh) {
    // Tennyson, West 44th and the two side streets.
    flat(m, [-125., 125.], [-7.2, 7.2], 0.01, BLACKTOP);
    flat(m, [-5.2, 5.2], [7.2, 125.], 0.01, BLACKTOP);
    for x in [-46., 46.] {
        for z in [[-125., -7.2], [7.2, 125.]] {
            flat(m, [x - 4., x + 4.], z, 0.01, BLACKTOP);
        }
    }
    for z in [-0.75, 0.75] {
        flat(m, [-125., 125.], [z - 0.24, z + 0.24], 0.017, 0x6a6c6c);
        flat(m, [-125., 125.], [z - 0.05, z + 0.05], 0.024, 0x9caabd);
    }
    for s in [-1., 1.] {
        let x = |a: f32| s * a;
        // Scored walks either side of Tennyson, with a brick band at the curb.
        for i in 0..=78 {
            let q = i as f32;
            let w = if i % 4 == 0 { 0.05 } else { 0.028 };
            if (41.5..50.5).contains(&q) {
                continue;
            }
            m.line(V(x(q), -20.), V(x(q), -8.2), 0.004, w, WALK);
            if q > 5.6 {
                m.line(V(x(q), 8.5), V(x(q), 13.5), 0.004, w, WALK);
            }
        }
        for (from, to) in [(0., 41.8), (50.2, 100.)] {
            for i in 0..12 {
                let z = -20. + i as f32;
                m.line(V(x(from), z), V(x(to), z), 0.01, 0.03, WALK);
            }
            let from = f32::max(from, 5.8);
            for i in 0..6 {
                let z = 8.5 + i as f32;
                m.line(V(x(from), z), V(x(to), z), 0.01, 0.03, WALK);
            }
            flat(m, [x(from), x(to)], [7.7, 8.5], 0.014, 0xa07663);
            flat(
                m,
                [x(from - 5.8 * f32::from(from < 6.)), x(to)],
                [-8.2, -7.5],
                0.014,
                0xa07663,
            );
            let (mid, long) = ((from + to) / 2., to - from);
            m.bx([x(mid), 0.02, 7.32], [long, 0.05, 0.24], 0xc9c2b4);
            let (mid, long) = if from < 6. { (20.9, 41.8) } else { (mid, long) };
            m.bx([x(mid), 0.02, -7.32], [long, 0.05, 0.24], 0xc9c2b4);
        }
        m.bx([x(5.32), 0.02, 46.], [0.24, 0.05, 77.], 0xc9c2b4);
        for q in [41.9, 50.1] {
            m.bx([x(q), 0.02, 46.], [0.24, 0.05, 77.], 0xc9c2b4);
            m.bx([x(q), 0.02, -46.], [0.24, 0.05, 77.], 0xc9c2b4);
        }
        for d in [-0.09, 0.09] {
            m.line(V(x(46.) + d, 14.), V(x(46.) + d, 85.), 0.022, 0.09, GOLD);
            m.line(V(x(46.) + d, -14.), V(x(46.) + d, -85.), 0.022, 0.09, GOLD);
        }
        m.line(V(x(0.09), 32.), V(x(0.09), 85.), 0.022, 0.09, GOLD);
        // Stalls, and a crossing at every corner.
        for q in [8.9, 15.7, 23.3, 30., 37., 53.2, 58.6, 66., 73.] {
            for z in [-1., 1.] {
                m.line(V(x(q), z * 7.1), V(x(q), z * 4.5), 0.02, 0.1, PAINT);
                m.line(
                    V(x(q) - 0.5, z * 4.5),
                    V(x(q) + 0.5, z * 4.5),
                    0.027,
                    0.1,
                    PAINT,
                );
            }
        }
        crossing(m, V(x(6.8), 0.), 11, false, true);
        crossing(m, V(x(40.4), 0.), 11, false, false);
        crossing(m, V(x(51.6), 0.), 11, false, false);
        crossing(m, V(x(46.), 9.), 6, true, false);
        crossing(m, V(x(46.), -9.), 6, true, false);
        crossing(m, V(x(2.4), 9.), 4, true, false);
        // Alleys behind the shops.
        for (a, b) in [(5.6, 41.8), (50.2, 100.)] {
            flat(m, [x(a), x(b)], [28.6, 32.4], 0.012, 0x8f897c);
            m.line(V(x(a), 30.5), V(x(b), 30.5), 0.02, 0.35, 0x7a7469);
        }
        flat(m, [x(18.6), x(33.)], [13.6, 28.4], 0.008, 0xb7a383);
        for i in 0..60 {
            let q = V(
                x(19. + (i * 37 % 137) as f32 * 0.1),
                14. + (i * 53 % 141) as f32 * 0.1,
            );
            let c = [0xd3c4a6, 0x93846a, 0xa8b39a][i % 3];
            m.line(q, q + V(0.13, 0.05), 0.014, 0.1, c);
        }
        // Cedar decks behind the two-storey shops further out.
        for i in 0..14 {
            let q = x(64.2 + i as f32 * 0.72);
            m.line(V(q, 15.), V(q, 27.6), 0.012, 0.66, 0xa87b58);
        }
        // Dead ends of the outer walks are planted.
        flat(m, [x(78.), x(100.)], [-60., -20.5], 0.012, LAWN);
        flat(m, [x(78.), x(100.)], [33., 85.], 0.013, LAWN);
        flat(m, [x(50.5), x(100.)], [55., 85.], 0.016, LAWN);
        flat(m, [x(5.6), x(41.5)], [55., 85.], 0.016, LAWN);
        flat(m, [x(12.), x(41.5)], [-85., -53.], 0.016, LAWN);
        flat(m, [x(50.5), x(100.)], [-85., -53.], 0.016, LAWN);
    }
    // Leaves and utility cuts, spread over the whole neighborhood.
    for i in 0..1500 {
        let q = V(
            (i * 3911 % 15101) as f32 / 100. - 75.5,
            (i * 2203 % 10103) as f32 / 100. - 50.5,
        );
        if q.1.abs() < 6. {
            continue;
        }
        let d = V(0.055, 0.).rot(i as f32);
        m.line(
            q - d,
            q + d,
            0.04,
            0.06,
            [0xb58a4a, 0x9a6444, 0x8c7f4e][i % 3],
        );
    }
    for (x, z, w, d) in [
        (-20., -3., 5., 1.1),
        (9., 3.4, 1.2, 3.),
        (29., 2.4, 4., 1.),
        (-46., 20., 1.4, 6.),
        (45., -24., 1.6, 4.),
        (-61., 3.5, 5., 1.2),
        (47., 34., 1.5, 5.),
        (1.8, 24., 1.4, 4.),
    ] {
        flat(
            m,
            [x - w / 2., x + w / 2.],
            [z - d / 2., z + d / 2.],
            0.017,
            0x404851,
        );
    }
    west(m);
    east(m);
    back_lots(m);
}
/// Cesar Chavez Park in the north, front gardens in the south.
fn west(m: &mut Mesh) {
    flat(m, [-41.6, -13.], [-52., -35.6], 0.012, LAWN);
    flat(m, [-76., -50.4], [-52., -32.6], 0.012, LAWN);
    // Curving gravel paths through the grass.
    for i in 0..28 {
        let p = |i: usize| {
            let t = i as f32;
            V(-13. - t, -41. + 1.6 * (t * 0.42).sin())
        };
        m.line(p(i), p(i + 1) + V(-0.1, 0.), 0.02, 1.5, 0xc9b593);
    }
    m.drum(V(-22.5, -44.), 0.014, 0.008, 4.8, 0xc98a5a, 30);
    // Basketball court with painted keys.
    flat(m, [-75., -61.6], [-50., -37.6], 0.02, 0x2f6f86);
    flat(m, [-74.2, -62.4], [-49.2, -38.4], 0.028, 0xc27a4a);
    for z in [-49.2, -43.8, -38.4] {
        m.line(V(-74.2, z), V(-62.4, z), 0.036, 0.1, CREAM);
    }
    for x in [-74.2, -62.4] {
        m.line(V(x, -49.2), V(x, -38.4), 0.036, 0.1, CREAM);
    }
    m.ring(V(-68.3, -43.8), 0.044, 1.5, 0.1, CREAM, 28);
    for (z, d) in [(-49.6, 1.), (-38., -1.)] {
        flat(
            m,
            [-69.8, -66.8],
            [z + d * 0.4, z + d * 3.6],
            0.044,
            0x2f6f86,
        );
        m.drum(V(-68.3, z), 0., 3.2, 0.08, IRON, 8);
        m.bx([-68.3, 3.3, z + d * 0.35], [1.7, 1.1, 0.08], CREAM);
        m.bx([-68.3, 3.1, z + d * 0.41], [0.6, 0.45, 0.06], 0xc9503a);
        m.rigid([-68.3, 2.85, z + d * 0.8], |m| {
            m.ring(V(-68.3, z + d * 0.8), 2.85, 0.32, 0.06, 0xd96c2c, 14);
        });
    }
    // Yards between the bungalows, each with a path to the alley.
    for (a, b) in [(6.2, 41.4), (50.6, 76.)] {
        flat(m, [-b, -a], [32.4, 55.], 0.014, LAWN);
    }
    for x in [-15., -26.5, -37., -56., -67.5] {
        flat(m, [x - 0.6, x + 0.6], [42., 55.], 0.024, 0xb9b0a0);
        flat(m, [x - 1.8, x + 1.8], [44.6, 51.], 0.02, 0xa9a294);
        for i in 0..3 {
            let q = V(x - 2.4 + i as f32 * 2.4, 33.3);
            shrub(m, q, 0., 0.8, [0xffb52e, 0xd04ae0, 0xf4f0ff][i % 3]);
        }
    }
}
/// Community garden in the north, the brewery's yard in the south.
fn east(m: &mut Mesh) {
    flat(m, [13., 41.6], [-52., -35.6], 0.012, 0xb99f78);
    flat(m, [50.4, 76.], [-52., -32.6], 0.012, 0xb99f78);
    // Rows of vegetables, all lower than a boot.
    for (x, z, w) in [
        (16.5, -39.4, 5.),
        (25.5, -49., 5.),
        (39.4, -48.6, 2.4),
        (68., -43.6, 11.),
    ] {
        for i in 0..5 {
            let z = z + (i as f32 - 2.) * 1.05;
            flat(
                m,
                [x - w / 2., x + w / 2.],
                [z - 0.36, z + 0.36],
                0.022,
                SOIL,
            );
            for j in 0..(w / 0.62) as usize {
                let q = V(x - w / 2. + 0.3 + j as f32 * 0.62, z);
                let c = [0x6fae4a, 0x9b3f5a, 0x4f8f4a, 0xd98a2b, 0x86b84f][i];
                m.rigid(pt(q, 0.), |m| {
                    for a in 0..3 {
                        let d = V(0.2, 0.).rot(a as f32 * 2.1 + j as f32);
                        m.tri(pt(q, 0.03), pt(q + d, 0.2), pt(q + d.rot(0.9), 0.05), c, 1.);
                    }
                });
            }
        }
    }
    for (a, b) in [(6.2, 41.4), (50.6, 76.)] {
        flat(m, [a, b], [32.4, 55.], 0.014, 0xa39c92);
        for i in 0..((b - a) / 3.) as i32 {
            let x = a + i as f32 * 3.;
            m.line(V(x, 32.4), V(x, 55.), 0.02, 0.05, WALK);
        }
        for i in 0..7 {
            let z = 33. + i as f32 * 3.2;
            m.line(V(a, z), V(b, z), 0.026, 0.05, WALK);
        }
    }
    // Hops climb wires over the open part of the yard.
    for i in 0..5 {
        let x = 9.9;
        let z = 35. + i as f32 * 3.;
        m.drum(V(x, z), 0., 4.2, 0.06, OAK, 6);
        for j in 0..7 {
            let y = 0.6 + j as f32 * 0.5;
            let q = V(x, z) + V(0.12 * (j as f32 * 2.).sin(), 0.12 * (j as f32 * 2.).cos());
            m.rigid(pt(q, y), |m| {
                m.oriented(pt(q, y), [0.3, 0.26, 0.3], 0x6f9f3f, V(0.8, 0.6));
            });
        }
    }
}
/// Low flat-roofed shed: a garage in the lanes, a store in the gardens.
fn shed(m: &mut Mesh, p: V, r: V) {
    let n = (p.0 * 3.1 + p.1).abs() as usize;
    let c = [0xd8cfbd, 0x7d9a8c, 0xb0563c, 0x5f7f95][n % 4];
    m.bx(pt(p, 1.14), [r.0 * 2. - 0.16, 2.28, r.1 * 2. - 0.16], c);
    m.bx(pt(p, 2.32), [r.0 * 2., 0.16, r.1 * 2.], 0x59636b);
    for i in 0..8 {
        // Clapboards.
        let y = 0.24 + i as f32 * 0.27;
        m.bx(pt(p, y), [r.0 * 2. - 0.1, 0.04, r.1 * 2. - 0.1], 0xb7ae9c);
    }
    let z = r.1 - 0.05;
    m.bx(pt(p + V(-0.2, z), 0.95), [2.5, 1.9, 0.08], CREAM);
    for i in 0..4 {
        for j in 0..4 {
            let q = p + V(-1.13 + j as f32 * 0.62, z + 0.05);
            let c = if i == 3 { GLASS } else { 0xe4dac4 };
            m.bx(pt(q, 0.3 + i as f32 * 0.44), [0.52, 0.34, 0.05], c);
        }
    }
    m.bx(pt(p + V(-r.0 + 0.05, 0.), 1.3), [0.1, 0.8, 1.1], GLASS);
    bulb(m, pt(p + V(1.4, z + 0.12), 1.9), 0.1, 0xffe2ae);
}
/// Climbing tower with a slide: a solid base, bright and scuffed.
fn playset(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 1.1), [r.0 * 2. - 0.3, 2.2, r.1 * 2. - 0.3], 0x2f8f98);
    m.bx(pt(p, 2.3), [r.0 * 2., 0.2, r.1 * 2.], 0xf0b63c);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let q = p + V(x * (r.0 - 0.12), z * (r.1 - 0.12));
            m.drum(q, 0., 2.9, 0.12, 0xc9503a, 10);
        }
    }
    let z = r.1 - 0.08;
    for i in 0..5 {
        for j in 0..4 {
            let x = -1.9 + i as f32 * 0.95;
            let y = 0.4 + j as f32 * 0.48;
            let c = [0xf0c65a, 0xc9503a, 0xf1e4c8, 0x7cc06a][(i * 3 + j) % 4];
            disc(m, pt(p + V(x, z), y), 0.13, c, 9);
        }
    }
    // Portholes on the shaded side, and a slide drawn along the wall.
    for i in 0..3 {
        let q = p + V(-r.0 + 0.1, -1.2 + i as f32 * 1.2);
        m.bx(pt(q, 1.2), [0.12, 0.7, 0.7], 0xf1e4c8);
        m.bx(pt(q + V(-0.05, 0.), 1.2), [0.1, 0.46, 0.46], IRON);
    }
}
/// Glasshouse for the community garden.
fn glasshouse(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.35), [r.0 * 2., 0.7, r.1 * 2.], 0x975645);
    m.bx(pt(p, 1.45), [r.0 * 2. - 0.2, 1.6, r.1 * 2. - 0.2], 0x7fb5a8);
    for s in [-1., 1.] {
        let e = |x: f32| [pt(p + V(x, s * (r.1 + 0.05)), 2.2), pt(p + V(x, 0.), 3.2)];
        let (a, b) = (e(-r.0), e(r.0));
        m.quad([a[0], b[0], b[1], a[1]], 0x8fc4b8, 1.);
        for i in 0..=10 {
            let q = e(-r.0 + i as f32 * r.0 / 5.);
            rod(
                m,
                plus(q[0], [0., 0.03, 0.]),
                plus(q[1], [0., 0.03, 0.]),
                0.045,
                CREAM,
            );
            let x = -r.0 + i as f32 * r.0 / 5.;
            m.bx(
                pt(p + V(x, s * (r.1 - 0.06)), 1.45),
                [0.08, 1.6, 0.1],
                CREAM,
            );
        }
        m.bx(
            pt(p + V(0., s * (r.1 - 0.02)), 2.22),
            [r.0 * 2., 0.1, 0.14],
            CREAM,
        );
        let w = pt(p + V(s * (r.0 - 0.04), 0.), 2.2);
        m.tri(
            plus(w, [0., 0., -r.1]),
            plus(w, [0., 0., r.1]),
            plus(w, [0., 1., 0.]),
            0x7fb5a8,
            1.,
        );
    }
    // Seedlings and grow lamps show through the panes.
    for i in 0..9 {
        let x = -r.0 + 0.8 + i as f32 * 0.8;
        m.bx(pt(p + V(x, r.1 - 0.05), 0.95), [0.5, 0.4, 0.06], 0x4f8f4a);
        panel(m, pt(p + V(x, r.1 - 0.02), 1.95), 0.5, 0.08, LIT);
    }
    m.bx(pt(p + V(1.2, r.1), 1.1), [1., 2., 0.12], OAK);
}
/// Park pavilion, its walls painted by neighborhood children.
fn pavilion(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 1.4), [r.0 * 2. - 0.5, 2.8, r.1 * 2. - 0.5], 0xe6ddc9);
    let at = pt(p + V(-r.0 + 0.5, r.1 - 0.22), 0.35);
    mural_front(m, at, r.0 * 2. - 1., 2.1, 0);
    let at = pt(p + V(-r.0 + 0.22, -r.1 + 0.4), 0.35);
    mural_side(m, at, r.1 * 2. - 0.8, 2.1, 1);
    for i in 0..4 {
        let k = i as f32;
        m.bx(
            pt(p, 2.76 + k * 0.13),
            [r.0 * 2. + 0.2 - k * 1.2, 0.14, r.1 * 2. + 0.2 - k * 0.9],
            [0x8d3b2e, 0x9a4535][i % 2],
        );
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let q = p + V(x * (r.0 - 0.1), z * (r.1 - 0.1));
            m.bx(pt(q, 1.35), [0.24, 2.7, 0.24], 0x6a4e39);
        }
    }
}
/// Fermenting tanks on a slab, joined by a catwalk.
fn tanks(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.15), [r.0 * 2., 0.3, r.1 * 2.], 0xa9a294);
    for i in 0..6 {
        let q = p + V((i % 2) as f32 * 3.5 - 1.75, ((i / 2) as f32 - 1.) * 2.6);
        m.drum(q, 0.3, 0.5, 0.75, 0x83949b, 14);
        m.drum(q, 0.8, 2.9, 1.2, 0xcdd4d6, 24);
        for y in [1.3, 2.9] {
            m.drum(q, y, 0.12, 1.23, 0xaeb7ba, 24);
        }
        m.drum(q, 3.7, 0.35, 0.95, 0xdde2e3, 24);
        m.drum(q, 4.05, 0.4, 0.22, 0x83949b, 10);
        m.bx(pt(q + V(0., 1.2), 1.7), [0.6, 0.7, 0.08], 0x2f6d5c);
        m.rigid(pt(q + V(0., 1.25), 1.7), |m| {
            disc(m, pt(q + V(0., 1.27), 1.7), 0.2, 0xf0c65a, 12)
        });
    }
    m.bx(pt(p, 2.4), [0.9, 0.1, r.1 * 2. - 0.3], 0x59636b);
    for s in [-0.45, 0.45] {
        m.bx(
            pt(p + V(s, 0.), 3.3),
            [0.05, 0.05, r.1 * 2. - 0.3],
            0xf0b63c,
        );
        for j in 0..5 {
            let z = (j as f32 - 2.) * r.1 * 0.46;
            m.bx(pt(p + V(s, z), 2.85), [0.05, 0.9, 0.05], 0xf0b63c);
        }
    }
}
/// Brick hall with a sawtooth roof. `name` hangs on the front.
fn sawtooth(m: &mut Mesh, p: V, r: V, wall: u32, name: &str) {
    let h = 3.3;
    m.bx(pt(p, h / 2.), [r.0 * 2. - 0.2, h, r.1 * 2. - 0.2], wall);
    let step = r.1 * 2. / 3.;
    for i in 0..3 {
        let z = -r.1 + i as f32 * step;
        let q = |x: f32, dz: f32, y: f32| pt(p + V(x * r.0, z + dz), y);
        m.quad(
            [
                q(-1., 0., h),
                q(1., 0., h),
                q(1., step - 0.3, 4.6),
                q(-1., step - 0.3, 4.6),
            ],
            0x59636b,
            1.,
        );
        m.quad(
            [
                q(-1., step, h),
                q(1., step, h),
                q(1., step - 0.3, 4.6),
                q(-1., step - 0.3, 4.6),
            ],
            GLASS,
            1.,
        );
        for s in [-1., 1.] {
            m.tri(q(s, 0., h), q(s, step, h), q(s, step - 0.3, 4.6), wall, 1.);
        }
        for j in -3..=3 {
            let x = j as f32 / 3.02;
            rod(m, q(x, step + 0.03, h), q(x, step - 0.26, 4.6), 0.04, CREAM);
        }
        m.bx(
            pt(p + V(0., z + step - 0.28), 4.58),
            [r.0 * 2. + 0.1, 0.1, 0.2],
            CREAM,
        );
    }
    let z = p.1 + r.1 - 0.08;
    for s in [-1., 1.] {
        m.bx([p.0 + s * 1.9, 1.25, z], [2.6, 2.3, 0.1], GLASS);
        for j in 0..=4 {
            m.bx(
                [p.0 + s * 1.9, 0.12 + j as f32 * 0.56, z + 0.07],
                [2.6, 0.06, 0.07],
                IRON,
            );
            let x = p.0 + s * 1.9 - 1.3 + j as f32 * 0.65;
            m.bx([x, 1.25, z + 0.07], [0.06, 2.3, 0.07], IRON);
        }
        panel(m, [p.0 + s * 1.9, 1.95, z + 0.08], 2.2, 0.13, LIT);
    }
    m.bx([p.0, 2.83, z + 0.03], [r.0 * 2. - 0.6, 0.62, 0.14], IRON);
    lettering(m, [p.0, 2.83, z + 0.15], V(1., 0.), name, 0.075, 0xffc46a);
    for j in 0..3 {
        let q = p + V(-r.0 + 0.06, (j as f32 - 1.) * 2.3);
        m.bx(pt(q, 1.7), [0.12, 1.4, 1.4], GLASS);
        m.bx(pt(q + V(-0.05, 0.), 0.95), [0.2, 0.12, 1.6], CREAM);
    }
}
/// Red barn for the oak barrels.
fn barn(m: &mut Mesh, p: V, r: V) {
    let red = 0xa03a2c;
    m.bx(pt(p, 1.3), [r.0 * 2. - 0.4, 2.6, r.1 * 2. - 0.4], red);
    let side = [(r.0, 2.5), (r.0 * 0.62, 3.9), (0., 4.6)];
    let (a, b) = (p.1 - r.1, p.1 + r.1);
    for s in [-1., 1.] {
        for w in side.windows(2) {
            let ((x, y), (u, v)) = (w[0], w[1]);
            let q = |x: f32, y: f32, z: f32| [p.0 + s * x, y, z];
            m.quad(
                [q(x, y, a), q(x, y, b), q(u, v, b), q(u, v, a)],
                0x5d666b,
                1.,
            );
            for j in 0..9 {
                let z = a + (j as f32 + 0.5) * (b - a) / 9.;
                rod(m, q(x, y + 0.03, z), q(u, v + 0.03, z), 0.03, 0x4a5257);
            }
            let z = b - 0.2;
            m.quad(
                [q(x, 2.5, z), q(x, y, z), q(u, v, z), q(u, 2.5, z)],
                red,
                1.,
            );
        }
    }
    let z = b - 0.17;
    for s in [-1., 1.] {
        let x = p.0 + s * 0.95;
        m.bx([x, 1.2, z], [1.8, 2.4, 0.1], 0x8b3125);
        for (dx, w, h, y) in [
            (0., 1.8, 0.14, 2.35),
            (0., 1.8, 0.14, 0.1),
            (0.85, 0.14, 2.4, 1.2),
            (-0.85, 0.14, 2.4, 1.2),
        ] {
            m.bx([x + dx, y, z + 0.07], [w, h, 0.05], CREAM);
        }
        rod(
            m,
            [x - 0.8, 0.15, z + 0.1],
            [x + 0.8, 2.3, z + 0.1],
            0.06,
            CREAM,
        );
        rod(
            m,
            [x + 0.8, 0.15, z + 0.1],
            [x - 0.8, 2.3, z + 0.1],
            0.06,
            CREAM,
        );
    }
    m.bx([p.0, 3.4, z], [0.9, 0.8, 0.1], GLASS);
    m.bx([p.0, 2.95, z + 0.05], [1.2, 0.1, 0.14], CREAM);
    bulb(m, [p.0, 2.75, z + 0.2], 0.13, 0xffe2ae);
}
/// Clipped hedge, or in the brewery yard a low run of barrels.
fn hedge(m: &mut Mesh, p: V, r: V) {
    if p.0 < 0. {
        m.bx(pt(p, 0.55), [r.0 * 2. - 0.1, 1.1, r.1 * 2. - 0.1], 0x558b44);
        for i in 0..5 {
            let q = p + V(0., -r.1 + 0.5 + i as f32);
            shrub(m, q, 0.7, 1.1, 0xf4f0ff);
        }
        return;
    }
    m.bx(pt(p, 0.08), [r.0 * 2., 0.16, r.1 * 2.], OAK);
    for i in 0..6 {
        let q = p + V(0., -r.1 + 0.45 + i as f32 * 0.82);
        m.drum(q, 0.16, 1.04, 0.36, 0x9a6238, 14);
        for y in [0.3, 0.62, 0.95] {
            m.drum(q, y, 0.07, 0.375, IRON, 14);
        }
    }
}
/// Sandstone boulders set in a ring of gravel.
fn boulders(m: &mut Mesh, p: V, r: V) {
    for (x, z, w, h) in [
        (-0.6, 0.1, 1.6, 1.7),
        (0.7, -0.2, 1.5, 1.35),
        (0.3, 0.5, 1.2, 0.9),
    ] {
        for i in 0..4 {
            let k = 1. - i as f32 * 0.13;
            let d = V(1., 0.).rot(x * 3. + i as f32 * 0.3);
            m.oriented(
                pt(p + V(x, z) * r.0 * 0.66, h * (i as f32 + 0.5) / 4.),
                [w * k, h / 4., r.1 * 1.3 * k],
                [0x903729, 0xc65d39, 0xab492f, 0xe7804c][i],
                d,
            );
        }
    }
}
fn people_things(m: &mut Mesh) {
    // Easels, bicycles and sandwich boards, all slight enough to step round.
    for s in [-1., 1.] {
        for (i, q) in [
            V(13.7, -19.4),
            V(25.4, -19.4),
            V(36.6, -20.4),
            V(52.6, -19.2),
            V(68.2, -19.4),
            V(9.6, 27.2),
        ]
        .into_iter()
        .enumerate()
        {
            let q = V(s * q.0, q.1);
            m.rigid(pt(q, 0.), |m| easel(m, q, i + usize::from(s > 0.)));
        }
        for (x, z) in [(32., -9.4), (62.8, 9.6), (52.5, 28.), (71., -36.4)] {
            for i in 0..5 {
                let c = [0xc9503a, 0x3fa7b0, 0xf0c65a, 0xe8e2d4][(i + x as usize) % 4];
                let q = V(s * (x + i as f32 * 0.62), z);
                m.rigid(pt(q, 0.), |m| bicycle(m, q, c));
            }
        }
    }
}
fn beyond(m: &mut Mesh) {
    for s in [-1., 1.] {
        for (i, x) in [12., 24., 36., 57., 69., 81., 93.].into_iter().enumerate() {
            let n = i + if s > 0. { 2 } else { 0 };
            moved(m, V(s * x, 61.), false, |m| bungalow(m, 0., 0., n));
            moved(m, V(s * x, -61.), false, |m| bungalow(m, 0., 0., n + 1));
            models::tree(m, V(s * (x + 5.8), 55.6), 1.2);
            models::tree(m, V(s * (x + 5.8), -55.5), 1.5);
            models::tree(m, V(s * x, -71.), 1.9);
        }
        for (i, z) in [-46., -34., 34., 46.].into_iter().enumerate() {
            bungalow(m, s * 86., z, i + usize::from(s > 0.));
            models::tree(m, V(s * 79.6, z + 5.8), 1.2);
        }
        // Tennyson runs on past both ends of the fight.
        low_shop(m, s * 84.5, -20.5, [11., 9.], [0xb49172, CREAM], "BAKERY");
        low_shop(m, s * 84.5, 21., [11., 8.], [0x8a5a6e, CREAM], "YOGA");
        for (i, x) in [80., 87., 94.].into_iter().enumerate() {
            wagon(m, V(s * x, -5.8), i + 1);
            wagon(m, V(s * x, 5.8), i + 3);
        }
        for z in [-13., 12.] {
            models::tree(m, V(s * 80., z), 1.4);
            models::tree(m, V(s * 93., z), 1.4);
        }
        for z in [58., -58.] {
            models::tree(m, V(s * 40.4, z), 1.3);
            models::tree(m, V(s * 51.8, z), 1.3);
        }
    }
    models::tree(m, V(-7.4, 56.), 1.4);
    models::tree(m, V(7.4, 56.), 1.4);
    // North of the alley, the backs of the next street over.
    bungalow(m, 0., -61., 3);
}
/// Draw a building that fades near the player, except within 0.7 of `front`.
/// The foundation stays, so there is always something to see where it blocks.
fn see_through(m: &mut Mesh, p: V, r: V, front: f32, f: impl FnOnce(&mut Mesh)) {
    m.bx(pt(p, 0.4), [r.0 * 2. - 0.5, 0.8, r.1 * 2. - 0.5], 0x968373);
    let start = m.0.len();
    f(m);
    for v in m.0[start..].chunks_exact_mut(18) {
        if v[2].min(v[8]).min(v[14]) < front - 0.7 {
            for i in [4, 10, 16] {
                v[i] += 4.;
            }
        }
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    beyond(m);
    people_things(m);
    moved(m, SHIFT, false, |m| {
        mosaic(m);
        evening(m);
        festoons(m, 10);
        theater(m);
    });
    see_through(m, V(0., -31.9), V(11.9, 5.9), -20., |m| {
        moved(m, SHIFT, false, |m| auditorium(m, 12.))
    });
    for s in [-1., 1.] {
        yard_lights(m, V(18.9 * s, 14.), V(28.6 * s, 27.6), true);
        yard_lights(m, V(63.6 * s, 15.6), V(74.4 * s, 27.6), true);
    }
    // The yard and the garden are lit too. The park has lamps along its path.
    yard_lights(m, V(10.6, 33.), V(41., 43.4), false);
    yard_lights(m, V(51.4, 33.), V(74.6, 43.4), false);
    yard_lights(m, V(15., -47.4), V(40.6, -37.4), true);
    for q in [
        V(-16., -42.6),
        V(-28., -39.4),
        V(-38., -43.2),
        V(-59.8, -36.),
        V(-60.4, -50.),
    ] {
        post(m, q, 4.2);
    }
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        let west = p.0 < 0.;
        match k {
            22 if p.0 == 0. && p.1 == 17. => super::tennyson::stage(m, p, r),
            22 if r.0 < 1. => hedge(m, p, r),
            22 => planter(m, p, r),
            23 if r.1 > 2. => moved(m, p, true, |m| wagon(m, V(0., 0.), i)),
            23 if r.0 > 2. => wagon(m, p, i),
            23 if r.0 < 1. => utility_box(m, p, r),
            23 if west && p.0 < -60. => boulders(m, p, r),
            23 => kegs(m, p, r),
            24 if r.0 > 2.2 && west => playset(m, p, r),
            24 => shed(m, p, r),
            25 if p.len() == 0. => streetcar(m, p, r),
            25 if r.0 > 5. => stage_house(m, p, r),
            25 if r.0 > 4.2 => {
                let name = match (west, p.1 < 0.) {
                    (true, true) => "SKATES",
                    (false, true) => "SEEDS",
                    (true, false) => "TAPROOM",
                    (false, false) => "GALLERY",
                };
                corner(m, p, r, name)
            }
            25 if r.0 > 3.5 && west => pavilion(m, p, r),
            25 if r.0 > 3.5 => glasshouse(m, p, r),
            25 if r.0 > 3. => food_truck(m, p, r),
            25 => art_tent(m, p, r, i),
            26 if p.0 == HUGE_BBQ.0 && p.1 < 0. => {
                let inset = V(0., PIT_DEPTH / 2.);
                see_through(m, p - inset, r - inset, HUGE_BBQ.1, |m| {
                    moved(m, HUGE_BBQ, false, |m| {
                        barbecue(m, 2. * r.0, 2. * r.1 - PIT_DEPTH)
                    })
                });
            }
            27 if p.1 < 0. => {
                let glass = V(p.0, p.1 + r.1 - APRON);
                let inset = V(0., APRON / 2.);
                see_through(m, p - inset, r - inset, glass.1, |m| {
                    moved(m, glass, false, |m| {
                        let shop = if west { cat_cafe } else { wild_gear };
                        shop(m, 2. * r.0, 2. * r.1 - APRON)
                    })
                });
            }
            26.. if p.0 != 0. => {
                // Round tanks fade whole. Everything else keeps its front.
                let round = !west && p.0 as i32 == 26;
                let front = if round { 99. } else { p.1 + r.1 };
                see_through(m, p, r, front, |m| building(m, p, r, k, i));
            }
            _ => {}
        }
    }
}
/// Low brick rooms behind the auditorium, with the loading door and posters.
fn stage_house(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 1.55), [r.0 * 2. - 0.1, 3.1, r.1 * 2. - 0.1], 0xad5438);
    m.bx(pt(p, 3.12), [r.0 * 2., 0.16, r.1 * 2.], 0x6d7479);
    for i in 0..7 {
        let q = p + V(-r.0 + 0.04, 0.);
        let z = -r.1 + 0.4 + i as f32 * 0.53;
        let c = [0x2f7f98, 0xf0c65a, 0xb64a7c, 0xe8e2d4][i % 4];
        m.bx(pt(q + V(-0.02, z), 1.3), [0.05, 0.75, 0.46], c);
    }
    m.bx(pt(p + V(3., 0.), 3.15), [1.7, 0.1, 1.3], STEEL);
    m.bx(pt(p + V(-3., 0.4), 3.15), [2.4, 0.08, 1.2], GLASS);
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    chimney(m, HUGE_BBQ, t);
    tail(m, HUGE_CAT, t);
    moved(m, SHIFT, false, |m| chasers(m, t));
    for (q, late) in [
        (V(-23.4, -21.6), 0.),
        (V(36.4, 24.6), 2.),
        (V(-31.6, 34.6), 4.),
    ] {
        m.rigid(pt(q, 0.), |m| dog(m, q, t + late));
    }
    let pulse = 12. + 2.5 * (t * 2.2).sin();
    lights.push(light::light(V(0., -16.3), 7., 13., 0xff8a3a, pulse));
}
/// Shops, houses and halls, told apart by height and by quarter.
fn building(m: &mut Mesh, p: V, r: V, k: u8, i: usize) {
    let west = p.0 < 0.;
    let north = p.1 < 0.;
    match k {
        26 if r.0 > 4. => {
            let (c, name) = match (west, north) {
                (_, true) => ([0xe2a23f, MAROON], "GELATO"),
                (true, false) => ([0xa85440, CREAM], "PIZZA"),
                (false, false) => ([0x5b6f8c, CREAM], "VINTAGE"),
            };
            low_shop(m, p.0, p.1 + r.1 - 0.1, [r.0 * 2., r.1 * 2. - 0.1], c, name);
        }
        26 if west => bungalow(m, p.0, p.1, i),
        26 => match p.0 as i32 {
            15 => sawtooth(m, p, r, 0x975645, "BREWERY"),
            37 | 67 => barn(m, p, r),
            56 => sawtooth(m, p, r, 0xe6ddc9, "STUDIO"),
            _ => tanks(m, p, r),
        },
        27 => block(m, p, r, 12., if west { "FLOWERS" } else { "BIKES" }),
        30 if p.0 != 0. => moved(m, V(p.0, -18.9 + 23.9), false, |m| {
            flats(m, if west { -0.01 } else { 0.01 })
        }),
        _ => {}
    }
}
