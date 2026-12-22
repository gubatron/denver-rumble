use super::art_museum::*;
use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
pub(super) const SCENE: Scene = Scene {
    focus: V(-25., -44.5),
    reach: 58.,
    signs: &[],
    build,
    live,
};
const LAWN: u32 = 0x629740;
const ROAD: u32 = 0x494f54;

/// Draws something designed around `from` at another spot, larger by `k`.
fn place(m: &mut Mesh, from: V, to: V, k: Pt, f: impl FnOnce(&mut Mesh)) {
    let (start, first) = (m.0.len(), m.3.len());
    f(m);
    let moved = |p: Pt| {
        [
            to.0 + (p[0] - from.0) * k[0],
            p[1] * k[1],
            to.1 + (p[2] - from.1) * k[2],
        ]
    };
    for v in m.0[start..].chunks_exact_mut(6) {
        let p = moved([v[0], v[1], v[2]]);
        v[..3].copy_from_slice(&p);
    }
    for (_, at) in &mut m.3[first..] {
        *at = moved(*at);
    }
}
/// Tall buildings open up around the player, from head height, where `which`
/// says so.
fn open_up(m: &mut Mesh, which: fn(V) -> bool, f: impl FnOnce(&mut Mesh)) {
    let start = m.0.len();
    f(m);
    for t in m.0[start..].chunks_exact_mut(18) {
        let mid = V(t[0] + t[6] + t[12], t[2] + t[8] + t[14]) * (1. / 3.);
        if t[1].max(t[7]).max(t[13]) > 2.6 && which(mid) {
            for v in t.chunks_exact_mut(6) {
                v[4] += 4.;
            }
        }
    }
}
/// Flat ground from corner `a` to corner `b`.
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    let c = (a + b) * 0.5;
    m.bx(pt(c, y / 2.), [b.0 - a.0, y, b.1 - a.1], k);
}
fn streets(m: &mut Mesh) {
    for s in [-1., 1.] {
        // 13th runs under the prow, Acoma past the library.
        slab(
            m,
            V(s * 33.5 - 7., -56.),
            V(s * 33.5 + 7., -21.),
            0.03,
            ROAD,
        );
        slab(
            m,
            V(s * 67.5 - 4.2, -56.),
            V(s * 67.5 + 4.2, 57.),
            0.026,
            ROAD,
        );
        for i in 0..15 {
            let z = -53. + i as f32 * 2.2;
            m.line(V(s * 33.5, z), V(s * 33.5, z + 1.2), 0.036, 0.14, GOLD);
        }
        for i in 0..50 {
            let z = -54. + i as f32 * 2.2;
            m.line(V(s * 67.5, z), V(s * 67.5, z + 1.2), 0.036, 0.14, GOLD);
        }
        for i in 0..8 {
            let x = s * 33.5 - 6. + i as f32 * 1.7;
            m.line(V(x, -24.4), V(x, -21.8), 0.038, 0.8, PAINT);
            for z in [19.6, 30.2] {
                let x = s * 67.5 - 3.6 + i as f32 * 1.03;
                m.line(V(x, z), V(x, z + 1.8), 0.038, 0.5, PAINT);
            }
        }
        for x in [63.1, 71.9] {
            for z in [-15.6, 40.8] {
                let d = if z < 0. { 73. } else { 24. };
                m.bx([s * x, 0.03, z], [0.3, 0.06, d], PALE);
            }
        }
    }
    slab(m, V(-79., 22.), V(79., 29.4), 0.032, ROAD);
    for i in 0..70 {
        let x = -77. + i as f32 * 2.2;
        m.line(V(x, 25.7), V(x + 1.2, 25.7), 0.038, 0.14, GOLD);
    }
    for z in [21.9, 29.5] {
        m.bx([0., 0.03, z], [126., 0.06, 0.3], PALE);
    }
    for x in [0., 28., -28.] {
        for i in 0..6 {
            let z = 22.8 + i as f32 * 1.15;
            m.line(V(x - 1.4, z), V(x + 1.4, z), 0.04, 0.6, PAINT);
        }
    }
    // Colfax to the north, 11th to the south.
    slab(m, V(-100., -64.), V(100., -55.), 0.034, 0x41475a);
    slab(m, V(-100., 54.), V(100., 62.), 0.034, 0x41475a);
    for i in 0..60 {
        let x = -98. + i as f32 * 3.3;
        for z in [-59.5, 58.] {
            m.line(V(x, z), V(x + 1.7, z), 0.042, 0.14, GOLD);
        }
    }
    for i in 0..9 {
        let x = -70. + i as f32 * 17.;
        let k = [0x8e2320, 0xb9c2c8, 0x23486c, 0xf0a51e, 0xd9d2c0][i % 5];
        for z in [-56.4, 55.4] {
            street::car(m, V(x + z * 0.05, z), V(1., 0.), k, 0.04, false);
        }
    }
}
fn ground(m: &mut Mesh, layout: &[Cover]) {
    paving(m, V(-78., -53.3), V(78., 54.));
    // Bands of dark and pale stone fan out from the museum door.
    for (i, (a, b)) in [
        (V(-62., 20.), V(-6., -30.)),
        (V(-34., 21.), V(2., -30.)),
        (V(-8., 21.), V(10., -30.)),
        (V(20., 21.), V(14., -30.)),
        (V(44., 21.), V(18., -30.)),
        (V(62., 6.), V(22., -30.)),
        (V(-62., -8.), V(62., -18.)),
        (V(-62., 14.), V(62., 7.)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.015 + i as f32 * 0.0014;
        m.line(a, b, y, 0.55, if i % 2 == 0 { 0x5c5b60 } else { 0xb9ad98 });
    }
    // Ripples of stone around the welcome center.
    for (i, r) in [8.5, 10.6, 12.7].into_iter().enumerate() {
        let k = [0xb9ad98, 0x5c5b60][i % 2];
        m.ring(V(-53., -23.), 0.027, r, 0.5, k, 48);
    }
    // The library's lawn, cut by paths. A grove for the concrete museum.
    for (a, b) in [
        (V(31., -17.5), V(45.5, -8.6)),
        (V(47.5, -14.5), V(62., -8.6)),
        (V(31., -6.4), V(45.5, 5.8)),
        (V(47.5, -6.4), V(62., 5.8)),
        (V(-44., 45.4), V(-62., 52.)),
        (V(-39.5, 31.), V(-26., 41.)),
        (V(-39.5, 43.), V(-26., 52.)),
    ] {
        let (a, b) = (V(a.0.min(b.0), a.1), V(a.0.max(b.0), b.1));
        slab(m, a - V(0.25, 0.25), b + V(0.25, 0.25), 0.026, PALE);
        slab(m, a, b, 0.034, LAWN);
        for i in 0..5 {
            let f = i as f32 + a.0;
            let q = a + V((b.0 - a.0) * chance(f, 1.), (b.1 - a.1) * chance(f, 2.));
            snow(m, q, 0.04, 0.8 + chance(f, 3.));
        }
    }
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        // Not behind cars, where it would look like part of them.
        let car = k == 7 || (k == 23 && r.1 > 2.);
        if k < 27 && !car {
            let y = 0.046 + (i % 3) as f32 * 0.002;
            snow(m, p + V(r.0 + 0.2, -r.1 * 0.4), y, 0.7 + r.1.min(3.) * 0.35);
        }
    }
    for i in 0..150 {
        let f = i as f32;
        let p = V(chance(f, 5.) * 150. - 75., chance(f, 9.) * 100. - 50.);
        // Traffic keeps the roads clear.
        let x = p.0.abs();
        let road = (20.5..30.8).contains(&p.1)
            || (61.8..73.2).contains(&x)
            || (p.1 < -20. && (25.5..41.5).contains(&x));
        if road {
            continue;
        }
        snow(m, p, 0.052, 0.35 + 1.1 * chance(f, 13.).powi(2));
    }
    chalk(m);
    leaves(m, 1300, V(76., 52.));
    for i in 0..34 {
        let f = i as f32;
        drain(
            m,
            (chance(f, 31.) * 2. - 1.) * 60.,
            [-19.5, 20.4, 31.4, 9.4][i % 4],
        );
    }
    // Two flush fountains in the south court.
    for x in [-5., 5.] {
        let q = V(x, 39.5);
        m.drum(q, 0.03, 0.02, 1.9, 0x428c9c, 32);
        m.ring(q, 0.056, 1.9, 0.3, PALE, 32);
    }
}
/// Where each quarter gets its name from.
fn quarters(m: &mut Mesh) {
    // The museum itself, larger than in the small arena and against the edge.
    let grow = [1.35, 1.15, 1.35];
    let (from, to) = (V(27.5, -32.2), V(0., -40.5));
    // Its front stays whole, so that it never dissolves behind a fight at the
    // door. The far sides would hide the street, so they open up.
    let far = |p: V| p.1 < -33.;
    open_up(m, far, |m| place(m, from, to, grow, hamilton));
    place(m, from, to, grow, |m| {
        // Glass shops fill the corners under the leaning walls.
        for (x, z, w, d) in [(38.8, -26.6, 10.2, 4.2), (12.4, -30.5, 2.8, 11.6)] {
            m.bx([x, 1.6, z], [w, 3.2, d], GLASS);
            m.bx([x, 3.3, z], [w + 0.3, 0.24, d + 0.3], STEEL);
            m.bx([x, 3.45, z], [w, 0.06, d], SNOW);
            for i in 0..=(w / 1.3) as i32 {
                m.bx(
                    [x - w / 2. + i as f32 * 1.27, 1.6, z + d / 2.],
                    [0.1, 3.2, 0.12],
                    STEEL,
                );
            }
            for i in 0..=(d / 1.3) as i32 {
                m.bx(
                    [x - w / 2., 1.6, z + d / 2. - i as f32 * 1.3],
                    [0.12, 3.2, 0.1],
                    STEEL,
                );
            }
        }
        m.bx([39., 2.5, -24.4], [6., 0.9, 0.12], 0x1d262e);
        lettering(
            m,
            [39., 2.5, -24.3],
            V(1., 0.),
            "MUSEUM SHOP",
            0.08,
            0xffe6b4,
        );
    });
    open_up(m, |_| true, |m| place(m, from, to, grow, prow));
    open_up(m, |_| true, bridge);
    ropes(m, V(-18., -28.4), 21);
    // Dark floors, for when the walls open up.
    for (x, z, w, d) in [
        (2., -41., 36., 18.),
        (-53., -43.2, 12., 11.6),
        (53., -43.2, 12., 11.6),
        (-53., -23., 7., 7.),
        (53., -23., 7., 7.),
        (-52., 39., 21., 9.),
        (52., 39., 21., 9.),
        (-18., 40., 12., 8.),
        (18., 40., 12., 8.),
    ] {
        m.bx([x, 0.5, z], [w, 1., d], 0x3a3c3e);
    }
    // North west: Ponti's two towers fill their corner, folds and all.
    open_up(
        m,
        |_| true,
        |m| {
            for (x, z, w, d, h, seed) in [
                (-49., -42.4, 7., 17.6, 21., 0.),
                (-57., -43.4, 7., 15.6, 17.5, 1.),
                (-53., -40., 8., 12., 13.6, 2.),
            ] {
                let c = V(x, z);
                let (a, b) = (w / 2., d / 2.);
                let ring = [
                    V(-a, b - 0.9),
                    V(-a * 0.35, b),
                    V(a * 0.3, b - 0.8),
                    V(a - 0.8, b),
                    V(a, b * 0.45),
                    V(a - 0.7, 0.),
                    V(a, -b),
                    V(-a, -b),
                    V(-a + 0.7, -b * 0.4),
                    V(-a, b * 0.2),
                ]
                .map(|v| c + v);
                fortress(m, &ring, c, h, seed);
            }
        },
    );
    open_up(m, |_| true, |m| welcome(m, V(-53., -23.), 5.6));
    welcome_sign(m, V(-53., -15.4));
    // North east: the library's blocks and its drum.
    open_up(
        m,
        |_| true,
        |m| {
            for (x, z, w, d, h, k) in [
                (49.4, -45.4, 7.8, 11.6, 11.6, LIMESTONE),
                (57., -44., 7., 14.4, 9.6, LIMESTONE),
                (48.5, -36.6, 6., 6., 13.6, 0x5d7f68),
                (54.2, -36.2, 5.4, 5.2, 9., 0xa85440),
                (58.7, -36.6, 3.6, 6., 7., 0x4f6f86),
            ] {
                block(m, V(x, z), V(w, d), h, k);
            }
            place(m, V(41.5, -1.6), V(53., -23.), [1.45, 1.05, 1.45], |m| {
                rotunda(m, V(41.5, -1.6))
            });
        },
    );
    let back = |p: V| p.1 < 43.6;
    // South west, concrete. South east, yellow tile.
    open_up(m, back, |m| {
        place(m, V(0., 0.), V(-52., 39.), [1.045, 1., 1.], |m| {
            still(m, V(0., 0.))
        });
        kirkland(m, V(52., 39.));
    });
    m.bx([-52., 3.3, 44.16], [13., 1.2, 0.16], 0x6f6c67);
    lettering(
        m,
        [-52., 3.3, 44.3],
        V(1., 0.),
        "CLYFFORD STILL",
        0.12,
        0xf3f6fa,
    );
    m.bx([52., 2.9, 43.95], [9., 1.2, 0.2], 0x4a3a1c);
    lettering(m, [52., 2.9, 44.1], V(1., 0.), "KIRKLAND", 0.15, 0xffe6b4);
    for (s, k, name) in [(-1., 0x904c39, "CLAY"), (1., 0xc49474, "PRINTS")] {
        open_up(m, back, |m| {
            walkup(m, V(18. * s, 40.), V(12.7, 8.8), 4.6, k, false)
        });
        m.bx([18. * s, 2.55, 44.55], [6., 0.9, 0.14], 0x23282e);
        lettering(m, [18. * s, 2.55, 44.66], V(1., 0.), name, 0.1, 0xffe6b4);
    }
}
/// A glass bridge crosses 13th Avenue from the towers to the museum.
fn bridge(m: &mut Mesh) {
    let (a, b, z) = (-46., -21., -47.4);
    let (x, w) = ((a + b) / 2., b - a);
    m.bx([x, 5., z], [w, 0.4, 3.4], STEEL);
    m.bx([x, 6.4, z], [w, 2.4, 3.], GLASS);
    m.bx([x, 7.75, z], [w, 0.34, 3.5], STEEL);
    m.bx([x, 7.95, z], [w, 0.08, 3.2], SNOW);
    let bays = 10;
    for i in 0..=bays {
        let x = a + w * i as f32 / bays as f32;
        m.bx([x, 6.4, z], [0.16, 2.5, 3.16], PALE);
        if i < bays {
            // Braces lean in turn, like the panels of the museum.
            let (lo, hi) = if i % 2 == 0 { (5.2, 7.6) } else { (7.6, 5.2) };
            let next = x + w / bays as f32;
            stick(m, [x, lo, z + 1.56], [next, hi, z + 1.56], 0.13, STEEL);
        }
    }
}
/// Civic Center's Greek theatre: two rings of columns round an open stage.
fn theatre(m: &mut Mesh, p: V) {
    let (stone, light) = (0xc9c6bf, 0xe0ddd4);
    for (y, r) in [(0.03, 11.), (0.25, 9.8), (0.47, 8.6)] {
        m.drum(p, y, 0.22, r, if y > 0.3 { light } else { stone }, 48);
    }
    m.ring(p, 0.705, 5., 0.5, 0xb9ad98, 48);
    let n = 14;
    for i in 0..=n {
        let a = PI * i as f32 / n as f32;
        let d = V(a.cos(), -a.sin());
        let side = V(-d.1, d.0);
        for r in [6.4, 8.2] {
            m.bx(pt(p + d * r, 0.85), [0.9, 0.34, 0.9], stone);
            m.drum(p + d * r, 1., 4.6, 0.32, light, 10);
            m.bx(pt(p + d * r, 5.7), [0.9, 0.26, 0.9], light);
        }
        m.oriented(pt(p + d * 7.3, 6.2), [1.75, 0.8, 2.7], stone, side);
        m.oriented(pt(p + d * 7.3, 6.7), [1.85, 0.2, 3.], light, side);
        m.oriented(pt(p + d * 7.3, 6.83), [1.8, 0.06, 2.7], SNOW, side);
    }
    // A square pavilion ends each wing.
    for x in [-7.6, 7.6] {
        let q = p + V(x, 1.4);
        m.bx(pt(q, 3.4), [3.2, 5.8, 2.6], stone);
        m.bx(pt(q + V(0., 1.32), 3.), [1.3, 4., 0.1], 0x8b5a52);
        m.bx(pt(q, 6.7), [3.7, 0.8, 3.1], light);
        m.bx(pt(q, 7.13), [3.5, 0.07, 2.9], SNOW);
    }
}
/// The city goes on beyond the edge.
fn beyond(m: &mut Mesh) {
    let bricks = [0x904c39, 0xc49474, 0xa85440, 0xbda384, 0xb49172];
    for i in 0..7 {
        let (f, z) = (i as f32, -46. + i as f32 * 16.);
        let h = 4.4 + 1.6 * chance(f, 3.);
        walkup(m, V(-84.5, z), V(11., 14.), h, bricks[i % 5], i % 2 == 0);
        let h = 6.5 + 4. * chance(f, 8.);
        walkup(
            m,
            V(84.5, z),
            V(11., 14.),
            h,
            bricks[(i + 2) % 5],
            i % 2 == 1,
        );
    }
    for i in 0..12 {
        let x = -77. + i as f32 * 14.;
        let h = 4.2 + 0.8 * chance(i as f32, 5.);
        walkup(
            m,
            V(x, 68.),
            V(12.6, 9.),
            h,
            bricks[(i * 2) % 5],
            i % 2 == 0,
        );
    }
    // Civic Center: lawns, the statehouse and the curved city hall.
    slab(m, V(-95., -92.), V(95., -65.5), 0.03, LAWN);
    slab(m, V(-95., -72.), V(95., -69.), 0.036, PALE);
    place(m, V(0., 0.), V(33.5, -73.), [1.7, 1.25, 1.7], |m| {
        capitol(m, V(0., 0.))
    });
    theatre(m, V(-33.5, -68.));
    for i in -9..=9 {
        let a = i as f32 * 0.085;
        let p = V(-33.5, -106.) + V(a.sin() * 24., a.cos() * 24.);
        let along = V(a.cos(), -a.sin());
        m.oriented(pt(p, 3.6), [2.2, 7.2, 4.], 0xc9c6bf, along);
        m.oriented(pt(p, 7.3), [2.3, 0.5, 4.6], 0xe0ddd4, along);
        let out = V(a.sin(), a.cos()) * 2.4;
        m.drum(p + out, 0., 7., 0.34, 0xe0ddd4, 10);
        m.oriented(pt(p + out * 0.86, 3.4), [1.2, 4.6, 0.1], GLASS, along);
    }
    m.bx([-33.5, 10., -83.], [3.4, 6., 3.4], 0xc9c6bf);
    m.bx([-33.5, 13.6, -83.], [2.4, 2.4, 2.4], 0xe0ddd4);
    m.drum(V(-33.5, -83.), 14.8, 1.4, 0.8, 0xe6a823, 16);
}
fn dressing(m: &mut Mesh) {
    for s in [-1., 1.] {
        for i in 0..9 {
            let z = -48. + i as f32 * 7.6;
            street_tree(m, V(s * 62., z), 4.4 + 0.8 * chance(z, s));
            street_tree(m, V(s * 78., z + 3.), 4.4 + 0.8 * chance(s, z));
            lamp(m, V(s * 72.6, z + 5.));
        }
        for i in 0..6 {
            let x = s * (7. + i as f32 * 10.);
            street_tree(m, V(x + 2.5 * s, 20.6), 3.9);
            street_tree(m, V(x, 30.6), 3.8);
            lamp(m, V(x + 5. * s, 30.4));
            lamp(m, V(x - 2.6 * s, 20.8));
            // The theatre and the statehouse stand between these.
            if !(2..4).contains(&i) {
                m.rigid(pt(V(x, -66.8), 0.), |m| spruce(m, V(x, -66.8), 6.));
            }
            street_tree(m, V(x + 5., -53.), 4.8);
        }
        for z in [-48., -40., -33., -26.] {
            lamp(m, V(s * 41.6, z));
            // The last one would crowd a planter.
            if z < -30. {
                street_tree(m, V(s * 25.2, z + 1.), 4.4);
            }
        }
        bike_racks(m, V(s * 47. - 2., 20.7));
        for i in 0..12 {
            let q = V(s * 33.5 - 6.6 + i as f32 * 1.2, -20.6);
            m.rigid(pt(q, 0.), |m| m.drum(q, 0., 0.95, 0.12, STEEL, 10));
        }
    }
    let colors = [0xc22a22, 0x4f746a, 0xe0a52c, 0x1f6f8f];
    for (i, x) in [-46., -40.5, -22.6, 21.6, 40.5, 45.5]
        .into_iter()
        .enumerate()
    {
        banner(m, V(x, -19.6), colors[i % 4]);
    }
    // Golden trees make the grove.
    for i in 0..11 {
        let f = i as f32;
        let q = V(
            -27.5 - (f * 4.7) % 11.6,
            31.8 + (i / 3) as f32 * 5.6 + chance(f, 2.),
        );
        let clear = [(-30., 34.5), (-36.5, 38.5), (-29.5, 43.), (-36.5, 47.)];
        if clear
            .iter()
            .all(|&(x, z)| (q.0 - x).abs() > 2.7 || (q.1 - z).abs() > 2.3)
        {
            m.rigid(pt(q, 0.), |m| bare_tree(m, q, 0.03, 5.2));
        }
    }
    // Strings of pennants over the market.
    for (a, b) in [
        (V(26.2, 32.), V(39.8, 36.)),
        (V(26.2, 40.6), V(39.8, 36.)),
        (V(26.2, 40.6), V(39.8, 44.6)),
        (V(26.2, 48.6), V(39.8, 44.6)),
    ] {
        for q in [a, b] {
            m.bx(pt(q, 2.4), [0.12, 4.8, 0.12], 0x33393f);
        }
        let at = |t: f32| mix(pt(a, 4.7), pt(b, 4.7), t);
        let sag = |t: f32| plus(at(t), [0., -2.4 * t * (1. - t), 0.]);
        for i in 0..14 {
            let t = i as f32 / 14.;
            let (p, q) = (sag(t), sag(t + 1. / 14.));
            stick(m, p, q, 0.03, 0x33393f);
            let k = colors[i % 4];
            m.tri(
                p,
                mix(p, q, 0.7),
                plus(mix(p, q, 0.35), [0., -0.55, 0.]),
                k,
                1.,
            );
        }
    }
    for (i, (x, z)) in [
        (27., 38.6),
        (33.6, 41.),
        (39.4, 41.5),
        (33., 31.4),
        (-14., -27.6),
        (24.4, -17.6),
        (46., 8.6),
        (-46., 8.6),
        (-31., 13.6),
        (60.5, 10.),
        (10.8, 34.),
        (-10.8, 34.),
    ]
    .into_iter()
    .enumerate()
    {
        m.rigid([x, 0., z], |m| easel(m, V(x, z), i));
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m, layout);
    streets(m);
    quarters(m);
    beyond(m);
    dressing(m);
    sweep(m, V(0., -19.), V(0., -16.));
    frame(m, 1.);
    for c in layout {
        // The low museums and galleries are drawn above.
        if c.2 != 26 || c.1.0 < 3. {
            cover(m, c);
        }
    }
}
fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    flurry(m, 420, V(78., 54.), t);
    pigeons(m, V(-30., -27.), t);
    pigeons(m, V(4., 36.), -t);
    mobile(m, V(-61., 9.), t);
    mobile(m, V(61.4, -17.), t);
    // Fountain jets rise and fall in turn. Too thin to hide behind.
    for x in [-5., 5.] {
        for i in 0..7 {
            let q = V(x, 39.5) + V(if i == 0 { 0. } else { 1.2 }, 0.).rot(i as f32 * TAU / 6.);
            let h = 0.5 + 0.7 * (0.5 + 0.5 * (t * 2. + i as f32 * 1.05).sin());
            stick(m, pt(q, 0.04), pt(q, h), 0.05, 0xc2f9ff);
        }
    }
    for i in 0..6 {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let x = ((t * 6. + i as f32 * 33.).rem_euclid(200.) - 100.) * s;
        let z = if i < 3 { -60.2 } else { 58.8 };
        let k = [0x8e2320, 0xd9d2c0, 0x23486c, 0xf0a51e, 0xb9c2c8, 0x35564a][i];
        street::car(m, V(x, z + 1.2 * s), V(s, 0.), k, 0.05, false);
    }
}
