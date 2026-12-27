use super::cheesman::*;
use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
pub(super) const SCENE: Scene = Scene {
    focus: V(-8.5, -21.5),
    reach: 32.,
    signs: &[
        (0., -20.5, 6., 13., 0xffc27a),
        (-9., -23., 5., 9., 0xffc27a),
        (9., -23., 5., 9., 0xffc27a),
        (0., 26., 4., 10., 0xff7ab0),
        (-50., -30., 3.6, 9., 0xffb768),
        (50., -30., 3.6, 9., 0x9fe8c0),
        (-56., 3.6, 3.6, 9., 0xffb768),
        (56., 3.6, 3.6, 9., 0xffb768),
        (-7., 42., 3.6, 9., 0xffb768),
        (7., 42., 3.6, 9., 0xffb768),
    ],
    build,
    live,
};
const ROAD: u32 = 0x494f54;
const LAWN: u32 = 0x81b457;
const WALLS: [u32; 7] = [
    0xc49474, 0xe2d6bd, 0x904c39, 0xb9c0b4, 0xad5438, 0xd6c6a2, 0x975645,
];
const ROOFS: [u32; 7] = [
    0x4d5560, 0x9c4a34, 0x5f4a44, 0x46544e, 0x5a5f66, 0x7a4336, 0x505a52,
];
type Curve = fn(f32) -> V;
/// Footpaths and their widths on the east side. They repeat at -x.
const PATHS: [(Curve, f32); 7] = [
    (|t| V(13.5 + 28.5 * t, -12. + 5. * t * t), 2.),
    (|t| V(5. + 10. * t, 5.5 + 27. * t), 1.9),
    (|t| V(6. + 36.3 * t, 8.4 - 5.6 * t), 1.7),
    (|t| V(14. + 6. * t, -20. - 13. * t), 1.7),
    (|t| V(3. * (1. - t), 41.6 + 11. * t), 2.4),
    (|t| V(32. + 24. * t, 32. + 18. * t), 1.8),
    (|t| V(33. + 24. * t, -30. - 3. * (t * PI).sin()), 1.8),
];
/// Whether there is grass for `r` around `q`: no drive, street or path.
fn grass(q: V, r: f32) -> bool {
    let q = V(q.0.abs(), q.1);
    let k = V(q.0 / 46., q.1 / 38.).len();
    (k < 0.9 - r / 40. || k > 1.15 + r / 40.)
        && (q.0 - 60.).abs() > 4.6 + r
        && PATHS
            .iter()
            .all(|(f, w)| (0..=24).all(|i| (f(i as f32 / 24.) - q).len() > w / 2. + r))
}
/// The loop drive around the park, scaled by `k`.
fn drive(k: f32, a: f32) -> V {
    V(46. * k * a.sin(), 38. * k * a.cos())
}
/// Lets whatever stands above `y` fade near the player, like `wolf::cutaway`.
fn fade(m: &mut Mesh, (start, first): (usize, usize), y: f32) {
    for t in m.0[start..].chunks_exact_mut(18) {
        if t.chunks_exact(6).any(|v| v[1] > y) {
            t.chunks_exact_mut(6).for_each(|v| v[4] += 4.);
        }
    }
    for i in &mut m.1[first..] {
        i.data[19] = 1.;
    }
}

fn build(m: &mut Mesh, layout: &[Cover]) {
    roads(m);
    park(m);
    garden(m);
    pavilion(m);
    let start = m.mark();
    pavilion_roof(m);
    fade(m, start, 0.);
    botanic(m);
    walled_garden(m);
    cemetery(m);
    playground(m);
    festival(m);
    for c in layout {
        cover_huge(m, c);
    }
    beyond(m);
}
/// Loop drive, streets and paths. Sidewalks lie under every roadway.
fn roads(m: &mut Mesh) {
    let all = (0., TAU);
    for i in -24..=24 {
        // Mowing stripes.
        flat(m, V(i as f32 * 4., 0.), 2., 150., 0.001, LAWN, 0.94);
    }
    for (k, y, w, c) in [
        (1.13, 0.0075, 1.8, PATH),
        (1., 0.0135, 7.6, SHADE),
        (1., 0.0255, 6.6, ROAD),
        (0.945, 0.044, 0.09, PAINT),
    ] {
        ribbon(m, |a| drive(k, a), all, y, w, c);
    }
    for i in -4..=4 {
        let x = i as f32 * 0.8;
        m.line(V(x, 35.), V(x, 41.), 0.05, 0.4, PAINT);
    }
    for i in 0..84 {
        let a = |d: f32| drive(1., (i as f32 + d) / 84. * TAU);
        m.line(a(0.), a(0.5), 0.044, 0.12, GOLD);
    }
    for s in [-1., 1.] {
        for (a, b) in [
            (V(60. * s, -76.), V(60. * s, 76.)),
            (V(-105., 57. * s), V(105., 57. * s)),
        ] {
            let l = (b - a).len();
            let u = (b - a).unit();
            m.line(a, b, 0.0195, 9.2, SHADE);
            m.line(a, b, 0.0315, 7., ROAD);
            for i in 0..(l / 3.4) as i32 {
                let q = a + u * (i as f32 * 3.4);
                m.line(q, q + u * 1.6, 0.044, 0.12, GOLD);
            }
        }
        // The way in from the street, with crossings at each end.
        m.line(V(49. * s, 0.), V(56.6 * s, 0.), 0.0195, 7.2, SHADE);
        m.line(V(48.6 * s, 0.), V(57. * s, 0.), 0.0375, 5.8, ROAD);
        for i in -3..=3 {
            let z = i as f32 * 0.78;
            m.line(V(50.2 * s, z), V(52.2 * s, z), 0.044, 0.4, PAINT);
            let x = i as f32 * 0.8;
            m.line(V(60. * s + x, 47.), V(60. * s + x, 49.6), 0.05, 0.4, PAINT);
        }
        // Alley behind the houses.
        m.line(V(78.4 * s, -76.), V(78.4 * s, 76.), 0.0255, 3.4, 0x8a8488);
        for (f, w) in PATHS {
            ribbon(
                m,
                |t| {
                    let q = f(t);
                    V(s * q.0, q.1)
                },
                (0., 1.),
                0.0075,
                w,
                PATH,
            );
        }
        for q in [
            V(16., -14.2),
            V(38.6, -9.),
            V(15., 12.),
            V(33., 9.),
            V(20.5, -29.6),
            V(37., 14.5),
            V(7., 43.6),
            V(56., 3.6),
            V(56., -28.),
            V(49.9, -30.4),
            V(55.5, 38.),
            V(20., 28.5),
            V(64.6, -8.),
            V(64.6, 22.),
            V(64.6, -36.),
            V(27.5, 24.),
        ] {
            lamp(m, V(s * q.0, q.1));
        }
    }
}
/// What lies about on the lawns.
fn park(m: &mut Mesh) {
    scatter(m, 3200, 150., 102.);
    for (i, (x, z)) in [
        (23.5, -7.),
        (32.8, -5.7),
        (15.2, 9.8),
        (16., 24.2),
        (28.5, 22.),
        (17.6, 29.6),
        (6.8, 32.6),
        (22., 16.5),
        (22., -23.5),
        (13.5, -48.6),
        (30., 41.5),
        (29.5, -41.2),
        (37.5, 8.),
    ]
    .into_iter()
    .enumerate()
    {
        for s in [-1., 1.] {
            let n = i * 2 + usize::from(s > 0.);
            let k = [0xb8433c, 0x2f6c8a, 0xd9a13a, 0x4f7d5a, 0x9b4c74][n % 5];
            let q = V(s * x + 1.5 * chance(n + 70), z);
            blanket(m, q, chance(n) * 2. - 1., k, 0xe9dcc0);
            if n % 3 == 0 {
                hamper(m, q + V(0.4, 0.3));
            }
        }
    }
    for (x, z) in [
        (20.5, -26.5),
        (26.5, -13.),
        (30.5, 1.6),
        (18.5, 12.5),
        (32.5, 19.),
        (53., -9.5),
        (36., -45.),
        (18., -46.),
        (53., 25.5),
        (28., 46.),
    ] {
        for s in [-1., 1.] {
            leaves(m, V(s * x, z));
            m.drum(V(s * x, z), 0.004, 0.02, 1.6, 0x5c5044, 24);
        }
    }
    // Rows from the old cemetery still show beside the garden and the lawn.
    for i in 0..64 {
        let q = V(
            16.5 + (i % 8) as f32 * 2.6 + 0.3 * chance(i),
            -1.6 + (i % 16 / 8) as f32 * 3.4 + 0.3 * chance(i + 40),
        );
        if chance(i + 60) > 0.2 {
            let row = V((i / 32 * 2) as f32 - 1., 1.);
            let q = if i / 16 % 2 == 0 {
                V(q.0 * row.0, q.1)
            } else {
                V((q.0 - 2.) * row.0, q.1 + 25.6)
            };
            if grass(q, 1.2) && (V(q.0.abs(), q.1) - V(24.3, 2.2)).len() > 2.4 {
                sunken(m, q);
            }
        }
    }
    for s in [-1., 1.] {
        open_grave(m, V(s * 24.3, 2.2));
    }
    // Sand volleyball, with nets thin enough to walk and shoot through.
    for s in [-1., 1.] {
        let c = V(s * 28.5, 9.3);
        let (x, z) = (4.6, 2.4);
        flat(m, c, 11., 6.4, 0.0135, 0xd9c08c, 1.);
        for e in [-1., 1.] {
            m.line(c + V(-x, z * e), c + V(x, z * e), 0.022, 0.08, 0x2f6c8a);
            m.line(c + V(x * e, -z), c + V(x * e, z), 0.022, 0.08, 0x2f6c8a);
            m.drum(c + V(0., (z + 0.4) * e), 0., 2.2, 0.06, 0xf0cc30, 6);
        }
        for i in 0..5 {
            m.bx(
                pt(c, 1.2 + 0.22 * i as f32),
                [0.03, 0.03, 5.6],
                if i == 4 { MARBLE } else { DARK },
            );
        }
        for i in -14..=14 {
            m.bx(
                pt(c + V(0., i as f32 * 0.2), 1.64),
                [0.02, 0.88, 0.02],
                DARK,
            );
        }
    }
    for (i, (x, z)) in [
        (37., -10.5),
        (36., -12.8),
        (32., -18.8),
        (30., -20.5),
        (28.5, -18.),
    ]
    .into_iter()
    .enumerate()
    {
        for s in [-1., 1.] {
            wicket(m, V(s * x, z), RAINBOW[i]);
        }
    }
    for i in 0..220 {
        // Ragged tufts at the edges the mower cannot reach.
        let a = i as f32 / 220. * TAU;
        let k = if i % 2 == 0 { 0.885 } else { 1.19 };
        let q = drive(k + 0.03 * chance(i), a);
        if q.0.abs() > 55. || q.0.abs() < 9. && q.1 > 0. {
            continue;
        }
        shrub(m, q, -0.05, 0.3 + 0.3 * chance(i + 9), 0xf0cc30);
    }
}
fn hamper(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 0.16), [0.42, 0.24, 0.3], 0xbb8851);
        m.bx(pt(q, 0.3), [0.46, 0.05, 0.34], 0xbb7244);
        m.bx(pt(q + V(0.45, 0.2), 0.1), [0.08, 0.2, 0.08], 0x2f6b4a);
    });
}
/// An irregular pond, too shallow to matter.
fn pond(m: &mut Mesh, c: V, r: V) {
    for (y, k, color) in [(0.022, 1.12, SHADE), (0.029, 1., POOL)] {
        let at = |i: usize| {
            let a = i as f32 * TAU / 40.;
            let w = k * (1. + 0.1 * (a * 3.).sin() + 0.06 * (a * 5. + 1.).sin());
            pt(c + V(a.cos() * r.0 * w, a.sin() * r.1 * w), y)
        };
        for i in 0..40 {
            m.tri(pt(c, y), at(i), at(i + 1), color, 1.);
        }
    }
    for i in 0..26 {
        let q = c + V(r.0 * 0.85 * chance(i).sqrt(), 0.).rot(i as f32 * 2.4);
        let q = V(q.0, c.1 + (q.1 - c.1) * r.1 / r.0);
        m.drum(q, 0.036, 0.008, 0.2 + 0.3 * chance(i + 7), 0x629740, 8);
        if i % 3 == 0 {
            m.rigid(pt(q, 0.), |m| {
                lathe(
                    m,
                    q,
                    &[(0.04, 0.05), (0.15, 0.14)],
                    [0xf2b8cc, 0xf3efe2, 0xb98ad0][i / 3 % 3],
                    7,
                )
            });
        }
    }
}
/// A strip of planting, low enough to step over.
fn border_bed(m: &mut Mesh, q: V, w: f32, d: f32, blooms: &[u32]) {
    flat(m, q, w, d, 0.022, HEDGE, 0.8);
    flat(m, q, w - 0.25, d - 0.25, 0.029, SOIL, 1.);
    let (nx, nz) = ((w / 0.62) as i32, (d / 0.62) as i32);
    for i in 0..nx {
        for j in 0..nz {
            let f = |i: i32, n: i32, w: f32| ((i as f32 + 0.5) / n as f32 - 0.5) * (w - 0.2);
            let k = blooms[(if nx > nz {
                i * blooms.len() as i32 / nx
            } else {
                j * blooms.len() as i32 / nz
            }) as usize];
            rose(m, q + V(f(i, nx, w), f(j, nz, d)), 0., 0.55, k);
        }
    }
}
/// North-east: the Botanic Gardens.
fn botanic(m: &mut Mesh) {
    flat(m, V(47., -40.5), 18., 14.6, 0.0135, PATH, 1.);
    pond(m, V(38., -36.), V(2.7, 1.5));
    pond(m, V(53.2, -33.8), V(1.8, 0.8));
    pond(m, V(30.5, -48.), V(3.2, 1.6));
    border_bed(m, V(47.5, -31.1), 4.2, 1.3, &[0xb98ad0, 0xd23a4e, 0xf0b23c]);
    border_bed(
        m,
        V(42., -47.8),
        7.,
        1.3,
        &[0xf0b23c, 0xe87f22, 0xd23a4e, 0xb98ad0],
    );
    border_bed(m, V(52., -47.8), 6., 1.3, &[0xf3efe2, 0xf0a4b4, 0xb98ad0]);
}
/// North-west: the grounds of a Capitol Hill mansion.
fn walled_garden(m: &mut Mesh) {
    flat(m, V(-47., -40.5), 17.4, 14., 0.0135, 0xb9a58c, 1.);
    for i in -8..=8 {
        for z in [-34.2, -47.] {
            m.bx([-47. + i as f32, 0.02, z], [0.94, 0.02, 0.9], 0xa89c8a);
        }
    }
    border_bed(m, V(-37., -35.), 2.6, 1.3, &[0xf3efe2]);
    border_bed(m, V(-47.5, -31.2), 5., 1.3, &[0xf0a4b4, 0xf3efe2, 0xf0a4b4]);
    border_bed(m, V(-30.5, -48.), 6., 1.3, &[0xd23a4e, 0xf3efe2, 0xd23a4e]);
    border_bed(m, V(-52.5, -33.6), 3., 1.3, &[0xb98ad0]);
}
/// South-west: the corner of Mount Prospect cemetery that nobody cleared.
fn cemetery(m: &mut Mesh) {
    for i in 0..45 {
        let q = V(-55. + (i % 9) as f32 * 2.6, 28.5 + (i / 9) as f32 * 4.6);
        if grass(q, 1.2) && chance(i + 3) > 0.25 {
            sunken(m, q);
        }
    }
    for q in [V(-34.5, 45.), V(-46., 34.2), V(-41.2, 47.)] {
        open_grave(m, q);
    }
    flat(m, V(-48.5, 42.4), 3., 2.4, 0.0135, GRANITE, 0.9);
}
/// South-east: soft surfacing, swings and chalk.
fn playground(m: &mut Mesh) {
    for (x, z, r, k) in [
        (48.5, 40., 5.6, 0x3f7f8c),
        (44.6, 43.2, 3., 0xd98a3a),
        (52.4, 43.4, 2.6, 0x7aa84e),
        (47.5, 34.8, 2.4, 0xd9b04a),
    ] {
        let y = 0.0135 + 0.006 * (k % 3) as f32;
        m.drum(V(x, z), y - 0.004, 0.004, r, k, 36);
    }
    for i in 0..9 {
        // Hopscotch.
        let z = 28.2 + i as f32 * 0.6;
        let xs: &[f32] = if i % 3 == 1 { &[-0.3, 0.3] } else { &[0.] };
        for x in xs {
            flat(
                m,
                V(49.6 + x, z - 0.4),
                0.54,
                0.54,
                0.044,
                RAINBOW[i % 6],
                1.,
            );
        }
    }
    // Swings: poles and chains, nothing to hide behind.
    let c = V(52.6, 38.);
    for z in [-1.9, 1.9] {
        for x in [-0.7, 0.7] {
            m.quad(
                [
                    pt(c + V(x - 0.05, z), 0.),
                    pt(c + V(x + 0.05, z), 0.),
                    pt(c + V(0.05, z), 2.6),
                    pt(c + V(-0.05, z), 2.6),
                ],
                0xd8332f,
                1.,
            );
        }
    }
    m.bx(pt(c, 2.6), [0.1, 0.1, 4.], 0xd8332f);
    for z in [-0.9, 0.9] {
        for e in [-0.22, 0.22] {
            m.bx(pt(c + V(0., z + e), 1.55), [0.025, 2.1, 0.025], DARK);
        }
        m.bx(pt(c + V(0., z), 0.52), [0.24, 0.05, 0.5], DARK);
    }
    // A plastic slide, open underneath, off the west side of the play house.
    let c = V(45.4, 39.);
    for i in 0..6 {
        let y = |i: i32| 1.7 * (1. - i as f32 / 6.).powf(1.4) + 0.05;
        let x = |i: i32| 0.85 - 0.42 * i as f32;
        let p = |i: i32, z: f32, up: f32| pt(c + V(x(i), z), y(i) + up);
        m.quad(
            [
                p(i, -0.35, 0.),
                p(i + 1, -0.35, 0.),
                p(i + 1, 0.35, 0.),
                p(i, 0.35, 0.),
            ],
            0xf0cc30,
            1.,
        );
        for z in [-0.35, 0.35] {
            m.quad(
                [
                    p(i, z, 0.),
                    p(i + 1, z, 0.),
                    p(i + 1, z, 0.18),
                    p(i, z, 0.18),
                ],
                0xe87f22,
                1.,
            );
        }
    }
}
/// Pride on the great lawn: chalk rainbow, bunting and a stage.
fn festival(m: &mut Mesh) {
    for (i, k) in RAINBOW.into_iter().enumerate() {
        ribbon(
            m,
            |a| {
                V(0., 30.8)
                    + V(
                        (3.2 + 0.42 * i as f32) * a.cos(),
                        (3.2 + 0.42 * i as f32) * a.sin() * 0.6,
                    )
            },
            (PI, TAU),
            0.022,
            0.4,
            k,
        );
    }
    for s in [-1., 1.] {
        // Poles hold strings of flags between the stage and the tents.
        let (a, b) = (V(s * 5.6, 22.), V(s * 13.4, 25.5));
        for q in [a, b] {
            m.drum(q, 0., 4., 0.06, 0x8d9088, 6);
        }
        for i in 0..14 {
            let t = |i: f32| i / 14.;
            let at = |f: f32, drop: f32| {
                let y = 3.9 - 1. * (t(f) * PI).sin() - drop;
                pt(a + (b - a) * t(f), y)
            };
            let i = i as f32;
            m.quad(
                [at(i, 0.), at(i + 1., 0.), at(i + 1., 0.04), at(i, 0.04)],
                DARK,
                1.,
            );
            m.tri(
                at(i + 0.15, 0.),
                at(i + 0.85, 0.),
                at(i + 0.5, 0.5),
                RAINBOW[i as usize % 6],
                1.,
            );
        }
    }
}

fn cover_huge(m: &mut Mesh, c: &Cover) {
    let &Cover(p, r, k) = c;
    let east = p.0 > 0.;
    let south = p.1 > 27.;
    match (k, (r.0 * 20.).round() as i32) {
        // The pavilion draws these itself.
        (24, 260) | (26, 34) | (28, 11 | 13) => {}
        (22, 90) => stage(m, p, r),
        (25, 90) => backdrop(m, p, r),
        (23, 80) => gate(m, p, r),
        (24, 16) => trellis(m, p, r),
        (22, 30) => {
            if south && !east {
                stones(m, p, r)
            } else {
                bench(m, p, r, east)
            }
        }
        (23, 20) => {
            let n = (p.0 * 1.3 + p.1 * 2.7).abs() as usize;
            let k = [0xb9c2c8, 0x23486c, 0x8e2320, 0x35564a, 0xd9d2c0][n % 5];
            street::car(
                m,
                p,
                V(0., if p.0.abs() > 60. { 1. } else { -1. }),
                k,
                0.,
                false,
            );
        }
        (25, 26) => bus(m, p, r),
        (28, 144) => {
            let start = m.mark();
            if east {
                conservatory(m, p);
            } else {
                mansion(m, p - V(0., 0.95), (13.6, 9.2, 5.6), 0xb49172, 0x5a4a48);
                m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], 0xa68a70);
            }
            fade(m, start, 1.6);
        }
        (27, 90) => {
            let start = m.mark();
            let n = ((p.1 + 43.) / 14.5).round() as usize % 7;
            if east {
                let wall = [
                    0xd9cbb0, 0x904c39, 0xe4ddcd, 0xc49474, 0xb9c0b4, 0xad5438, 0xd8d2c4,
                ][n];
                flats(
                    m,
                    p,
                    (8.8, 8.),
                    3 + n % 2,
                    wall,
                    if n % 2 == 0 { MARBLE } else { SHADE },
                );
                m.bx(pt(p, 0.3), [9., 0.6, 9.], GRANITE);
            } else {
                mansion(m, p - V(0., 0.95), (8.6, 7., 4.3), WALLS[n], ROOFS[n]);
                m.bx(pt(p, 0.2), [9., 0.4, 9.], GRANITE);
            }
            fade(m, start, 1.3);
        }
        (22, 42) => garden_wall(m, p, r),
        (25, 44) => {
            if east {
                play_house(m, p, r)
            } else {
                vault(m, p, r)
            }
        }
        (24, 14) if south && east => {
            // A climbing post of coloured drums.
            for (i, k) in RAINBOW.into_iter().enumerate() {
                m.bx(
                    pt(p, 0.2 + 0.4 * i as f32),
                    [1.4 - 0.1 * (i % 2) as f32, 0.4, 1.4 - 0.1 * (i % 2) as f32],
                    k,
                );
            }
        }
        // The dig is in the cemetery. Elsewhere the same heap is logs or sand.
        (22, 34) if south => spoil(m, p, r, !east),
        _ => cover(m, c),
    }
}
fn stage(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.55), [r.0 * 2., 1.1, r.1 * 2.], 0x2a3038);
    for i in -9..=8 {
        m.bx(
            pt(p + V(i as f32 * 0.5 + 0.25, 0.), 1.14),
            [0.47, 0.12, r.1 * 2.],
            0x524054,
        );
    }
    for (i, k) in RAINBOW.into_iter().enumerate() {
        m.bx(
            pt(p + V(-3.75 + 1.5 * i as f32, r.1 + 0.02), 0.6),
            [1.42, 0.9, 0.06],
            k,
        );
    }
    // Truss on thin legs. Speakers stay below knee height at the lip.
    for x in [-4.3, 4.3] {
        for z in [-2.2, 2.2] {
            m.bx(pt(p + V(x, z), 2.9), [0.1, 3.4, 0.1], 0x91959c);
        }
        m.bx(pt(p + V(x, 0.), 4.6), [0.14, 0.14, 4.5], 0x91959c);
    }
    m.bx(pt(p + V(0., 2.2), 4.6), [8.7, 0.16, 0.16], 0x91959c);
    for i in 0..8 {
        let q = p + V(-3.8 + 1.09 * i as f32, 2.25);
        m.bx(pt(q, 4.4), [0.24, 0.26, 0.24], DARK);
        m.bx(
            pt(q, 4.25),
            [0.18, 0.05, 0.18],
            if i % 2 == 0 { 0xffb038 } else { 0xff467d },
        );
    }
}
fn backdrop(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 1.6), [r.0 * 2., 3.2, r.1 * 2. - 0.1], 0x23202c);
    for (i, k) in RAINBOW.into_iter().enumerate() {
        m.bx(
            pt(p + V(0., r.1), 1.36 + 0.1 * i as f32),
            [8.8, 0.09, 0.06],
            k,
        );
    }
    lettering(
        m,
        pt(p + V(0., r.1 + 0.08), 2.55),
        V(1., 0.),
        "PRIDE",
        0.12,
        0xffd0e4,
    );
}
fn gate(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.8), [r.0 * 2., 1.6, r.1 * 2. - 0.2], SHADE);
    m.bx(pt(p, 1.62), [r.0 * 2., 0.16, r.1 * 2.], MARBLE);
    m.bx(pt(p, 0.15), [r.0 * 2. + 0.2, 0.3, r.1 * 2. + 0.2], GRANITE);
    m.bx(pt(p + V(0., r.1 - 0.08), 0.92), [6.6, 0.9, 0.06], 0x2f4640);
    lettering(
        m,
        pt(p + V(0., r.1 - 0.02), 0.92),
        V(1., 0.),
        "CHEESMAN PARK",
        0.075,
        0xffc45c,
    );
}
/// Climbing roses over a timber frame.
fn trellis(m: &mut Mesh, p: V, r: V) {
    let n = (r.1 * 2. / 1.1) as i32;
    models::hedge(m, p, 0., r.0 * 2. - 0.5, 2., r.1 * 2. - 0.3, HEDGE);
    for i in 0..=n {
        let z = (i as f32 / n as f32 * 2. - 1.) * (r.1 - 0.08);
        for x in [-r.0 + 0.08, r.0 - 0.08] {
            m.bx(pt(p + V(x, z), 1.1), [0.13, 2.2, 0.13], MARBLE);
            rose(
                m,
                p + V(x, z),
                0.2 + 1.1 * chance(i as usize),
                0.9,
                0xd23a4e,
            );
            rose(m, p + V(x, z), 1.4, 0.8, 0xf0a4b4);
        }
        m.bx(pt(p + V(0., z), 2.32), [r.0 * 2. + 0.3, 0.16, 0.14], MARBLE);
    }
    for x in [-r.0 + 0.08, r.0 - 0.08] {
        m.bx(pt(p + V(x, 0.), 2.2), [0.14, 0.14, r.1 * 2.], MARBLE);
    }
}
fn bench(m: &mut Mesh, p: V, r: V, east: bool) {
    m.bx(
        pt(p, 0.55),
        [r.0 * 2., 1.1, r.1 * 2.],
        if east { 0xad5438 } else { SHADE },
    );
    m.bx(pt(p, 1.13), [r.0 * 2. + 0.1, 0.14, r.1 * 2. + 0.1], MARBLE);
    for z in [-0.3, 0., 0.3] {
        // The seat along the front stays inside the margin feet cannot enter.
        m.bx(
            pt(p + V(0., r.1 + 0.2 + z * 0.3), 0.5),
            [r.0 * 2. - 0.3, 0.07, 0.07],
            0x6a4e39,
        );
    }
}
/// Three tall headstones on one kerb.
fn stones(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.2), [r.0 * 2., 0.4, r.1 * 2.], 0x767a70);
    for i in -1..=1 {
        let q = p + V(i as f32 * 0.98, 0.);
        let k = [0xb4b7ac, GRANITE, 0xcfc9b8][(i + 1) as usize];
        m.bx(pt(q, 0.75), [0.8, 0.9, 0.5], k);
        m.bx(pt(q, 1.16), [0.62, 0.1, 0.46], k);
        for j in 0..3 {
            m.bx(
                pt(q + V(0., 0.26), 0.95 - 0.15 * j as f32),
                [0.46, 0.05, 0.02],
                0x4c5049,
            );
        }
        shrub(m, q + V(0.2, 0.55), 0., 0.35, 0xf3efe2);
    }
}
/// Route 10 runs past the park, in white with red and blue.
fn bus(m: &mut Mesh, p: V, r: V) {
    let m = &mut m.coat();
    let (w, l) = (r.0 * 2., r.1 * 2.);
    let b = &mut |m: &mut Mesh, x: f32, y: f32, z: f32, s: Pt, k| m.bx(pt(p + V(x, z), y), s, k);
    b(m, 0., 0.95, 0., [w - 0.08, 1.2, l], 0xe9eaec);
    b(m, 0., 2.05, 0., [w - 0.16, 1.1, l - 0.14], 0x184159);
    b(m, 0., 2.82, 0., [w - 0.08, 0.5, l], 0xe9eaec);
    b(m, 0., 3.12, -0.6, [w - 0.7, 0.16, l * 0.6], 0xc9ccd0);
    b(m, 0., 1.02, 0., [w - 0.02, 0.2, l + 0.02], 0xc8323a);
    b(m, 0., 0.74, 0., [w - 0.02, 0.18, l + 0.02], 0x23486c);
    for i in -3..=3 {
        for x in [-1., 1.] {
            b(
                m,
                x * (r.0 - 0.07),
                2.05,
                i as f32 * 1.25,
                [0.06, 1.1, 0.12],
                0xe9eaec,
            );
        }
    }
    for z in [-2.8, 2.9] {
        for x in [-1., 1.] {
            for i in 0..12 {
                let v = |i: i32| V(0.5, 0.).rot(i as f32 * TAU / 12.);
                let at = |v: V| [p.0 + x * (r.0 + 0.01), 0.5 + v.0, p.1 + z + v.1];
                m.tri(at(V(0., 0.)), at(v(i)), at(v(i + 1)), 0x1b1c20, 1.);
            }
        }
    }
    m.bx(pt(p + V(0., r.1), 2.82), [1.9, 0.36, 0.06], DARK);
    lettering(
        m,
        pt(p + V(0., r.1 + 0.05), 2.82),
        V(1., 0.),
        "10",
        0.035,
        0xffb038,
    );
    for x in [-0.9, 0.9] {
        b(m, x, 0.62, r.1, [0.3, 0.18, 0.06], 0xfff59b);
    }
}
fn garden_wall(m: &mut Mesh, p: V, r: V) {
    let k = if p.0 > 0. { 0xad5438 } else { 0xa89c8a };
    m.bx(pt(p, 0.52), [r.0 * 2., 1.04, r.1 * 2. - 0.12], k);
    m.bx(pt(p, 1.12), [r.0 * 2., 0.16, r.1 * 2.], MARBLE);
    for x in [-1., 0., 1.] {
        m.bx(
            pt(p + V(x * (r.0 - 0.25), 0.), 0.55),
            [0.5, 1.1, r.1 * 2.],
            SHADE,
        );
    }
    for i in 0..5 {
        shrub(
            m,
            p + V(-1.6 + 0.8 * i as f32, r.1 + 0.15),
            0.,
            0.6,
            [0xf0b23c, 0xd8456a][i % 2],
        );
    }
}
/// The family vault nobody claimed.
fn vault(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.15), [w, 0.3, d], 0x767a70);
    m.bx(pt(p, 1.5), [w - 0.4, 2.7, d - 0.4], GRANITE);
    m.bx(pt(p, 2.9), [w, 0.3, d], 0xb4b7ac);
    m.bx(pt(p, 3.12), [w - 0.5, 0.16, d - 0.5], 0x9ba096);
    let f = r.1 - 0.16;
    for x in [-1.5, -0.8, 0.8, 1.5] {
        lathe(
            m,
            p + V(x, f),
            &[(0.2, 0.3), (0.16, 0.5), (0.14, 2.6), (0.22, 2.76)],
            0xc3c5ba,
            12,
        );
    }
    m.bx(pt(p + V(0., f - 0.04), 1.3), [1.1, 2., 0.1], 0x15181a);
    // One bronze door stands ajar.
    m.bx(pt(p + V(-0.32, f + 0.04), 1.3), [0.5, 1.94, 0.08], 0x4f6a5c);
    m.oriented(
        pt(p + V(0.62, f + 0.16), 1.3),
        [0.5, 1.94, 0.08],
        0x4f6a5c,
        V(0.5, 0.87),
    );
    lettering(
        m,
        pt(p + V(0., r.1 + 0.02), 2.9),
        V(1., 0.),
        "1859",
        0.03,
        0xc9c2a0,
    );
    for z in [-0.9, 0.9] {
        m.bx(pt(p + V(-r.0 + 0.18, z), 1.6), [0.08, 1.1, 0.5], DARK);
    }
    for i in 0..16 {
        let q = p + V(-r.0 + 0.1, chance(i) * d * 0.9 - d * 0.45);
        shrub(m, q, 2. * chance(i + 20), 0.55, 0x4f7a3c);
    }
}
fn play_house(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.8), [w, 1.6, d], 0xe4a566);
    for i in 0..7 {
        m.bx(
            pt(p + V(0., 0.), 0.2 + 0.23 * i as f32),
            [w + 0.03, 0.03, d + 0.03],
            0x6a4e39,
        );
    }
    m.bx(pt(p, 1.66), [w, 0.14, d], 0x2c5db8);
    m.bx(pt(p, 2.3), [w - 0.9, 1.2, d - 0.9], 0x23486c);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (r.0 - 0.12), z * (r.1 - 0.12)), 2.3),
                [0.18, 1.5, 0.18],
                0xf0cc30,
            );
        }
        // Round portholes.
        for i in 0..14 {
            let v = |i: usize| V(0.42, 0.).rot(i as f32 * TAU / 14.);
            let at = |v: V| pt(p + V(x * 1.1 + v.0, r.1 + 0.03), 0.85 + v.1);
            m.tri(at(V(0., 0.)), at(v(i)), at(v(i + 1)), 0x1b2430, 1.);
        }
    }
    for i in 0..4 {
        m.bx(
            pt(p + V(-1.65 + 1.1 * i as f32, 0.), 3.1),
            [1.1, 0.2, d],
            [0xd8332f, 0xf0cc30][i % 2],
        );
    }
}

/// Everything past the line: streets, houses and the mountains.
fn beyond(m: &mut Mesh) {
    for i in 0..15 {
        let x = i as f32 * 11. - 77.;
        models::tree(m, V(x + 3. * chance(i), 52.6), 1. + 0.3 * chance(i + 8));
        models::tree(
            m,
            V(x + 4. * chance(i + 30), -62.6),
            1.7 + 0.8 * chance(i + 50),
        );
    }
    for i in 0..12 {
        let x = i as f32 * 15.6 - 86.;
        let q = V(x, -69.5);
        let n = i % 7;
        if i % 3 == 1 {
            flats(m, q, (11., 8.), 5 + i % 4, WALLS[n], MARBLE);
        } else {
            mansion(m, q, (9.5, 7.5, 4.8), WALLS[n], ROOFS[n]);
        }
    }
    for i in 0..8 {
        let z = i as f32 * 15.5 - 52.;
        mansion(
            m,
            V(-86.5, z),
            (8.5, 7.5, 3.8),
            WALLS[(i + 2) % 7],
            ROOFS[(i + 4) % 7],
        );
        if i % 2 == 0 {
            flats(
                m,
                V(87., z),
                (9.5, 9.),
                5 + i % 3,
                WALLS[(i + 3) % 7],
                SHADE,
            );
        } else {
            mansion(
                m,
                V(87., z),
                (9., 8., 4.8),
                WALLS[(i + 1) % 7],
                ROOFS[i % 7],
            );
        }
        models::tree(m, V(-81.6, z + 7.), 1.2);
        models::tree(m, V(81.8, z + 7.4), 1.7);
    }
    for i in 0..14 {
        let x = i as f32 * 13.2 - 88. + 5. * chance(i);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let k = [0x35564a, 0xb9c2c8, 0x8e2320, 0x23486c, 0xd9d2c0][i % 5];
        street::car(m, V(x, 57. - 1.8 * side), V(-side, 0.), k, 0.04, false);
        street::car(m, V(-x, -57. - 1.8 * side), V(-side, 0.), k, 0.04, false);
    }
    mountains(m, 130, 62.5);
}

fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    water(m, t);
    for i in 0..11 {
        let home = [
            V(31., -9.),
            V(-24., 17.5),
            V(31., -35.8),
            V(-31., -42.),
            V(27., 18.5),
        ][i % 5];
        let a = t * 0.05 * (1. + chance(i)) + i as f32 * 2.1;
        let q = home + V(1. + 1.4 * chance(i + 6), 0.).rot(a);
        goose(m, q, V(0., 1.).rot(a), (t * 0.7 + i as f32 * 1.3).sin());
    }
    for i in 0..6 {
        let a = t * (0.26 + 0.03 * i as f32) + i as f32 * 1.7;
        let c = if i < 4 { V(-46., 40.) } else { V(24., 2.) };
        crow(m, c + V(5. + 1.4 * i as f32, 0.).rot(a), a, t + i as f32);
    }
    let flicker = 0.85 + 0.15 * (t * 11.).sin() * (t * 7.3).sin();
    lights.push(light::light(V(-36.1, 44.), 0.8, 5., 0xffa848, 9. * flicker));
    lights.push(light::light(
        V(-48.2, 41.8),
        1.2,
        5.,
        0x7dffd0,
        7. * flicker,
    ));
    let a = t * 0.17;
    wisp(
        m,
        lights,
        V(-46., 40.) + V(8. * a.cos(), 6. * (a * 1.7).sin()),
        t,
        0.,
    );
    wisp(
        m,
        lights,
        V(24. + 6. * (a * 1.3).sin(), 1.5 + 2.4 * a.cos()),
        t,
        2.,
    );
    // The stage lights chase through the rainbow.
    for i in 0..3 {
        let k = RAINBOW[((t * 0.8) as usize + i * 2) % 6];
        lights.push(light::light(V(-3. + 3. * i as f32, 25.4), 3.6, 7., k, 16.));
    }
}
