use super::*;
use crate::render::denver::{lettering, sign};
use std::f32::consts::{PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "Capitol Hill, Denver",
    focus: V(-8.5, -21.5),
    reach: 32.,
    ground: 0x77aa52,
    env,
    signs: &[
        (0., -20.5, 6., 13., 0xffc27a),
        (-9., -21., 5., 9., 0xffc27a),
        (9., -21., 5., 9., 0xffc27a),
        (-16., 8., 3.6, 8., 0xffb768),
        (16., 8., 3.6, 8., 0xffb768),
        (-26., -2., 3.6, 8., 0xffb768),
        (26., -2., 3.6, 8., 0xffb768),
    ],
    build,
    live,
};
pub(super) const MARBLE: u32 = 0xefe8d8;
pub(super) const SHADE: u32 = 0xd8cfbc;
pub(super) const JOINT: u32 = 0xb5ab98;
pub(super) const PATH: u32 = 0xc9b28c;
pub(super) const HEDGE: u32 = 0x558b44;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const POOL: u32 = 0x428c9c;
pub(super) const TRUNK: u32 = 0x603e26;
pub(super) const SOIL: u32 = 0x7a5b42;
pub(super) const PINE: u32 = 0xe4a566;
pub(super) const GRANITE: u32 = 0x8d9088;
pub(super) const RAINBOW: [u32; 6] = [0xd8332f, 0xe87f22, 0xf0cc30, 0x2f9950, 0x2c5db8, 0x7a3a9c];
/// Pavilion floor, the height of its cover.
pub(super) const FLOOR: f32 = 2.4;

/// The sun going down behind the Rockies lights the colonnade, which faces west.
fn env() -> Env {
    Env {
        sun: light::toward(-0.62, 0.72, 0.62),
        sun_color: [7.6, 4.9, 2.7],
        sky: [0.60, 0.58, 0.88],
        ground: [0.27, 0.25, 0.20],
        backdrop: [0.035, 0.03, 0.045],
        exposure: 0.58,
        wet: 0.12,
        lamps: 0.9,
        haze: 0.,
        tints: [[0.96, 0.98, 1.10], [1.05, 1.0, 0.93]],
    }
}
/// Turned stonework: rings of (radius, height) joined from the bottom up.
pub(super) fn lathe(m: &mut Mesh, q: V, rings: &[(f32, f32)], k: u32, n: usize) {
    let at = |j: usize, (r, y): (f32, f32)| pt(q + V(r, 0.).rot(j as f32 * TAU / n as f32), y);
    for w in rings.windows(2) {
        for j in 0..n {
            m.quad(
                [at(j, w[0]), at(j + 1, w[0]), at(j + 1, w[1]), at(j, w[1])],
                k,
                1.,
            );
        }
    }
    let top = rings[rings.len() - 1];
    for j in 0..n {
        m.tri(pt(q, top.1), at(j, top), at(j + 1, top), k, 1.);
    }
}
pub(super) fn column(m: &mut Mesh, q: V, y: f32, h: f32, r: f32) {
    m.bx(pt(q, y + 0.1), [r * 2.5, 0.2, r * 2.5], MARBLE);
    lathe(
        m,
        q,
        &[(r * 1.2, y + 0.2), (r * 1.2, y + 0.32), (r, y + 0.4)],
        MARBLE,
        18,
    );
    // Alternate flutes are shaded, which reads as fluting from the air.
    let at = |j: usize, t: f32| {
        pt(
            q + V(r * (1. - 0.16 * t), 0.).rot(j as f32 * TAU / 24.),
            y + 0.4 + (h - 0.85) * t,
        )
    };
    for j in 0..24 {
        for t in [0., 0.5] {
            let s = if j % 2 == 0 { 1. } else { 0.8 };
            m.quad(
                [at(j, t), at(j + 1, t), at(j + 1, t + 0.5), at(j, t + 0.5)],
                MARBLE,
                s,
            );
        }
    }
    let y = y + h;
    lathe(
        m,
        q,
        &[
            (r * 0.86, y - 0.45),
            (r * 0.95, y - 0.36),
            (r * 1.2, y - 0.2),
        ],
        SHADE,
        18,
    );
    m.bx(pt(q, y - 0.1), [r * 2.6, 0.2, r * 2.6], MARBLE);
}
/// Balustrade whose rail tops out `h` above `y`.
pub(super) fn balusters(m: &mut Mesh, a: V, b: V, y: f32, h: f32, d: f32) {
    let (v, l) = ((b - a).unit(), (b - a).len());
    let mid = (a + b) * 0.5;
    m.oriented(pt(mid, y + 0.07), [l, 0.14, d], SHADE, v);
    m.oriented(pt(mid, y + h - 0.08), [l, 0.16, d * 0.72], MARBLE, v);
    let n = (l / 0.42) as i32;
    for i in 0..n {
        let q = a + v * (l * (i as f32 + 0.5) / n as f32);
        if i % 8 == 0 {
            m.oriented(pt(q, y + h / 2.), [0.34, h - 0.02, d * 0.94], MARBLE, v);
        } else {
            let k = h - 0.3;
            lathe(
                m,
                q,
                &[
                    (0.06, y + 0.14),
                    (0.14, y + 0.14 + k * 0.35),
                    (0.06, y + 0.14 + k),
                ],
                MARBLE,
                7,
            );
        }
    }
}
pub(super) fn urn(m: &mut Mesh, q: V, y: f32, k: f32) {
    let ring = [
        (0.2, 0.),
        (0.1, 0.12),
        (0.12, 0.2),
        (0.36, 0.42),
        (0.4, 0.66),
        (0.48, 0.72),
    ];
    m.rigid(pt(q, y), |m| {
        lathe(m, q, &ring.map(|(r, h)| (r * k, y + h * k)), MARBLE, 14);
    });
    rose(m, q, y + 0.62 * k, 0.85 * k, 0xd8456a);
}
pub(super) fn shrub(m: &mut Mesh, q: V, y: f32, size: f32, bloom: u32) {
    let f = V(1., 0.).rot(q.0 * 2.7 + q.1 * 1.9);
    m.model(
        Model::SHRUB,
        Pose::stand(q, y, f).grow(size),
        Look::of(bloom),
    );
}
/// A bush with blooms big enough to read from the camera.
pub(super) fn rose(m: &mut Mesh, q: V, y: f32, size: f32, bloom: u32) {
    shrub(m, q, y, size, bloom);
    let n = (q.0 * 31. + q.1 * 17.).abs() as usize;
    m.rigid(pt(q, y), |m| {
        for i in 0..6 {
            let d = V(0.1 + 0.34 * chance(n + i), 0.).rot(i as f32 * 1.05 + n as f32);
            let h = y + size * (0.62 - 0.5 * d.len());
            m.oriented(
                pt(q + d * size, h),
                [0.16, 0.13, 0.16],
                bloom,
                V(1., 0.).rot(i as f32),
            );
        }
    });
}
pub(super) fn lamp(m: &mut Mesh, q: V) {
    let look = Look {
        glow: 1.6,
        ..Look::of(0xffffff)
    };
    m.model(Model::LAMP, Pose::stand(q, 0., V(1., 0.)), look);
    for i in 0..6 {
        let d = V(0.27, 0.).rot(i as f32 * TAU / 6.);
        shrub(m, q + d, 0., 0.42, [0xf0cc30, 0xd8456a][i % 2]);
    }
}
/// A flat strip along a curve.
pub(super) fn ribbon(
    m: &mut Mesh,
    at: impl Fn(f32) -> V,
    (a, b): (f32, f32),
    y: f32,
    w: f32,
    k: u32,
) {
    const N: usize = 72;
    let p = |i: usize| at(a + (b - a) * i as f32 / N as f32);
    let edge = |i: usize, side: f32| {
        let v = (p(i + 1) - p(i.max(1) - 1)).unit();
        pt(p(i) + V(-v.1, v.0) * (side * w * 0.5), y)
    };
    for i in 0..N {
        m.quad(
            [edge(i, -1.), edge(i + 1, -1.), edge(i + 1, 1.), edge(i, 1.)],
            k,
            1.,
        );
    }
}
/// Scatter that looks random but never changes.
pub(super) fn chance(i: usize) -> f32 {
    ((i as f32 * 12.9898).sin() * 43758.547).fract().abs()
}
pub(super) fn flat(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, k: u32, s: f32) {
    let c = |x: f32, z: f32| pt(q + V(x * w / 2., z * d / 2.), y);
    m.quad([c(-1., -1.), c(1., -1.), c(1., 1.), c(-1., 1.)], k, s);
}

fn build(m: &mut Mesh, layout: &[Cover]) {
    lawn(m);
    leisure(m);
    pavilion(m);
    pavilion_roof(m);
    for x in [-12.7, 12.7] {
        balusters(m, V(x, -30.7), V(x, -24.2), FLOOR, 0.8, 0.4);
    }
    // Lindens stand around the terrace.
    for (x, z, size) in [(16.5, -25.5, 2.), (21., -27.5, 2.4), (26., -25.5, 1.9)] {
        for s in [-1., 1.] {
            models::tree(m, V(s * x, z), size);
        }
    }
    garden(m);
    graves(m);
    for c in layout {
        cover(m, c);
    }
    neighbours(m);
    mountains(m, 70, 36.);
}
/// Fallen leaves, tufts and wildflowers over a lawn `w` by `d`.
pub(super) fn scatter(m: &mut Mesh, n: usize, w: f32, d: f32) {
    for i in 0..n {
        let p = V((chance(i) - 0.5) * w, (chance(i + 4000) - 0.5) * d);
        let leaf = i % 3 == 0;
        // Fallen linden leaves among longer tufts of grass.
        let k = if leaf {
            [0xc98a2c, 0xb7622b, 0xd9b04a][i / 3 % 3]
        } else {
            0x629740
        };
        let v = V(if leaf { 0.13 } else { 0.24 }, 0.).rot(i as f32);
        m.rigid(pt(p, 0.), |m| {
            m.line(p, p + v, 0.05, if leaf { 0.1 } else { 0.05 }, k);
        });
    }
    for i in 0..n * 2 / 7 {
        // Dandelions and clover, in drifts.
        let p = V(
            (chance(i / 7) - 0.5) * w * 0.9,
            (chance(i / 7 + 700) - 0.5) * d * 0.9,
        ) + V(1.6 * chance(i + 300), 0.).rot(i as f32 * 1.9);
        let k = if i / 7 % 2 == 0 { 0xf3efe2 } else { 0xf0cc30 };
        m.rigid(pt(p, 0.), |m| flat(m, p, 0.1, 0.1, 0.005, k, 1.));
    }
}
/// The loop drive, the paths and the mown lawn.
fn lawn(m: &mut Mesh) {
    for i in -23..=23 {
        if i % 2 == 0 {
            flat(m, V(i as f32 * 2., 2.), 2., 88., 0.001, 0x81b457, 0.94);
        }
    }
    scatter(m, 1500, 90., 70.);
    let ring = |a: f32| V(35. * a.sin(), -20. + 35. * a.cos());
    let ends = (-PI / 2., PI / 2.);
    for (y, w, k) in [(0.012, 7.4, SHADE), (0.019, 6.6, 0x494f54)] {
        ribbon(m, ring, ends, y, w, k);
        for x in [-35., 35.] {
            m.line(V(x, -20.), V(x, -60.), y, w, k);
        }
    }
    for i in 0..44 {
        let a = |d: f32| ring((i as f32 + d) / 44. * PI - PI / 2.);
        m.line(a(0.), a(0.5), 0.028, 0.12, GOLD);
    }
    // Bicycle lane.
    ribbon(
        m,
        |a| V(32.6 * a.sin(), -20. + 32.6 * a.cos()),
        ends,
        0.027,
        0.09,
        PAINT,
    );
    // The jogging trail outside the drive.
    ribbon(
        m,
        |a| V(42.6 * a.sin(), -20. + 42.6 * a.cos()),
        (-1.2, 1.2),
        0.0125,
        1.7,
        PATH,
    );
    // Crusher-fine paths: around the garden and out across the lawn.
    for s in [-1., 1.] {
        ribbon(
            m,
            |t| V(s * (14. + 13. * t), -13.5 + 9. * t * t),
            (0., 1.12),
            0.013,
            2.,
            PATH,
        );
        ribbon(
            m,
            |t| V(s * (3.5 + 2.2 * t), 5. + 7. * t),
            (0., 1.),
            0.013,
            1.7,
            PATH,
        );
        for i in 0..5 {
            // Zebra crossing where the lawn path meets the drive.
            m.line(
                V(s * (4.2 + i as f32 * 0.75), 12.),
                V(s * (4.2 + i as f32 * 0.75), 16.4 - i as f32 * 0.25),
                0.034,
                0.36,
                PAINT,
            );
        }
        for q in [V(16., 8.), V(26., -2.), V(29.5, 20.5), V(14., -12.)] {
            lamp(m, V(s * q.0, q.1));
        }
    }
}
/// A picnic blanket in color `k` with stripes `l`.
pub(super) fn blanket(m: &mut Mesh, q: V, turn: f32, k: u32, l: u32) {
    let u = V(1., 0.).rot(turn);
    let v = V(-u.1, u.0);
    m.rigid(pt(q, 0.), |m| {
        m.line(q - u * 1.2, q + u * 1.2, 0.036, 1.8, k);
        for i in -2..=2 {
            m.line(
                q - u * 1.2 + v * (0.4 * i as f32),
                q + u * 1.2 + v * (0.4 * i as f32),
                0.043,
                0.09,
                l,
            );
        }
    });
}
pub(super) fn wicket(m: &mut Mesh, q: V, k: u32) {
    m.rigid(pt(q, 0.), |m| {
        for e in [-0.16, 0.16] {
            m.bx(pt(q + V(e, 0.), 0.17), [0.035, 0.34, 0.035], PAINT);
        }
        m.bx(pt(q, 0.35), [0.355, 0.035, 0.035], PAINT);
        lathe(
            m,
            q + V(0.5, 0.35),
            &[(0.05, 0.), (0.11, 0.08), (0.05, 0.18)],
            k,
            8,
        );
    });
}
/// Leaves raked by the wind under a tree.
pub(super) fn leaves(m: &mut Mesh, c: V) {
    for i in 0..90 {
        let r = 1.2 + 2.8 * chance(i * 3).sqrt() * chance(i + 5);
        let q = c + V(r, 0.).rot(i as f32 * 2.4);
        if q.0.abs() < 13.6 && q.1 < -13. {
            continue;
        }
        let v = V(0.17, 0.).rot(i as f32);
        m.rigid(pt(q, 0.), |m| {
            m.line(
                q,
                q + v,
                0.052 + 0.0001 * i as f32,
                0.12,
                [0xc98a2c, 0xb7622b, 0xe0b84c, 0x9a4a28][i % 4],
            );
        });
    }
}
/// An evening in the park: all flat, so it is safe to walk on.
fn leisure(m: &mut Mesh) {
    // Blankets and yoga mats.
    for (x, z, turn, k, l) in [
        (18.8, -13.6, 0.3, 0xb8433c, 0xe9dcc0),
        (-19.5, -14.2, -0.4, 0x2f6c8a, 0xe9dcc0),
        (27., -17., 0.7, 0xd9a13a, 0x7a3a9c),
        (-26.8, -18., 0.2, 0x4f7d5a, 0xe9dcc0),
        (-25., 21., 0.1, 0x9b4c74, 0xe9dcc0),
        (13., 21.4, -0.2, 0x2f6c8a, 0xf0b23c),
    ] {
        blanket(m, V(x, z), turn, k, l);
    }
    for i in 0..5 {
        let q = V(-15.5 + 1.25 * i as f32, 21.3 - 0.1 * i as f32);
        flat(m, q, 0.7, 1.9, 0.036, RAINBOW[i], 0.9);
        m.oriented(
            pt(q + V(0., -0.95), 0.07),
            [0.7, 0.12, 0.12],
            RAINBOW[i],
            V(1., 0.),
        );
    }
    // A croquet game in the corner lawn, and tufts the mower missed.
    for (i, (x, z)) in [
        (27.5, 16.5),
        (31., 18.),
        (29.8, 13.4),
        (32., 11.2),
        (28.8, 9.),
    ]
    .into_iter()
    .enumerate()
    {
        for s in [-1., 1.] {
            wicket(m, V(s * x, z), RAINBOW[i]);
        }
    }
    for i in 0..70 {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let q = if i % 4 < 2 {
            V(s * (26.8 + 6.6 * chance(i)), 17.2 + 5.2 * chance(i + 80))
        } else {
            V(s * (14.5 + 13. * chance(i)), -22.5 + 3.2 * chance(i + 80))
        };
        shrub(m, q, -0.05, 0.3 + 0.2 * chance(i + 9), 0xf0cc30);
    }
    // Leaves raked by the wind under each shade tree.
    for (x, z) in [
        (24.5, -12.5),
        (17.5, 19.),
        (21., -23.),
        (29., -19.),
        (15.5, -20.8),
    ] {
        for s in [-1., 1.] {
            leaves(m, V(s * x, z));
            if x < 21. && z > 0. || x == 24.5 {
                m.drum(V(s * x, z), 0.004, 0.02, 1.6, 0x5c5044, 24);
            }
        }
    }
}
/// White Yule marble, open on every side, on a terrace over the garden.
pub(super) fn pavilion(m: &mut Mesh) {
    // Terrace floor, laid in squares, and its ashlar wall.
    m.bx(
        [0., FLOOR / 2. - 0.05, -23.9],
        [26., FLOOR - 0.1, 14.2],
        MARBLE,
    );
    m.bx([0., FLOOR - 0.1, -23.9], [26.1, 0.2, 14.3], MARBLE);
    m.bx([0., 0.2, -23.9], [26.3, 0.4, 14.5], SHADE);
    for i in -12..=12 {
        for j in 0..13 {
            if (i + j) % 2 == 0 {
                flat(
                    m,
                    V(i as f32, -17.8 - j as f32),
                    0.96,
                    0.96,
                    FLOOR + 0.008,
                    MARBLE,
                    0.9,
                );
            }
        }
    }
    for y in [0.85, 1.35, 1.85] {
        m.bx([0., y, -23.9], [26.03, 0.035, 14.23], JOINT);
    }
    for i in -25..=25 {
        for (j, y) in [0.62, 1.1, 1.6, 2.02].into_iter().enumerate() {
            let x = i as f32 + 0.5 * (j % 2) as f32;
            if x.abs() < 12.9 {
                m.bx([x, y, -16.79], [0.03, 0.44, 0.03], JOINT);
            }
        }
    }
    // The colonnade is three bays deep.
    let xs = [-10.6, -6.3, -2.1, 2.1, 6.3, 10.6];
    for (j, z) in [-22., -25.4, -28.8].into_iter().enumerate() {
        for x in xs {
            if j != 1 || f32::abs(x) > 10. {
                column(
                    m,
                    V(x, z),
                    FLOOR,
                    5.6,
                    if f32::abs(x) > 10. { 0.55 } else { 0.47 },
                );
            }
        }
    }
    // Marble seats and the memorial tablet inside.
    m.bx([0., 3.6, -28.], [3.4, 2.4, 0.4], SHADE);
    m.bx([0., 3.7, -27.77], [2.6, 1.7, 0.08], 0x8a6a3c);
    for i in 0..5 {
        m.bx(
            [0., 4.3 - i as f32 * 0.28, -27.71],
            [2. - (i % 2) as f32 * 0.5, 0.07, 0.04],
            GOLD,
        );
    }
    for x in [-6., 6.] {
        m.bx([x, 2.65, -27.6], [3., 0.5, 0.7], MARBLE);
    }
    // Lanterns between the columns.
    for x in [-8.4, -4.2, 0., 4.2, 8.4] {
        m.bx([x, 7.6, -22.], [0.05, 0.9, 0.05], DARK);
        m.bx([x, 7., -22.], [0.34, 0.44, 0.34], 0xffd682);
        m.bx([x, 7.26, -22.], [0.44, 0.1, 0.44], DARK);
    }
}
/// Everything above the columns, apart so that the huge version can fade it.
pub(super) fn pavilion_roof(m: &mut Mesh) {
    let mid = -25.4;
    for (y, h, w, d, k) in [
        (8.2, 0.4, 22.6, 8.1, MARBLE),
        (8.43, 0.1, 22.9, 8.4, SHADE),
        (9.2, 1.5, 22.5, 8., MARBLE),
        (9.98, 0.14, 23., 8.5, SHADE),
        (10.14, 0.2, 23.8, 9.3, MARBLE),
        (10.32, 0.16, 24.1, 9.6, MARBLE),
        (10.55, 0.35, 21.6, 7.2, SHADE),
        (10.85, 0.3, 20.6, 6.2, MARBLE),
    ] {
        m.bx([0., y, mid], [w, h, d], k);
    }
    for i in -28..=28 {
        // Dentils under the cornice.
        m.bx([i as f32 * 0.4, 9.98, -21.02], [0.2, 0.18, 0.24], MARBLE);
    }
    for i in -10..=10 {
        m.bx(
            [-11.35, 9.98, mid + i as f32 * 0.38],
            [0.24, 0.18, 0.2],
            MARBLE,
        );
    }
    // A seamed flat roof with one long skylight, inside a low parapet.
    m.bx([0., 11.02, mid], [20.2, 0.08, 5.8], 0xa9a498);
    for i in -10..=10 {
        m.bx([i as f32 * 0.98, 11.07, mid], [0.05, 0.08, 5.8], 0x8f8b80);
    }
    m.bx([0., 11.2, mid], [12.4, 0.4, 2.], MARBLE);
    m.bx([0., 11.42, mid], [12., 0.1, 1.6], 0x7e9a94);
    for i in -8..=8 {
        m.bx([i as f32 * 0.74, 11.48, mid], [0.06, 0.07, 1.6], MARBLE);
    }
    balusters(m, V(-11.6, -29.75), V(11.6, -29.75), 10.4, 0.62, 0.3);
    for x in [-1., 1.] {
        balusters(
            m,
            V(9.65 * x - 1.95, -21.05),
            V(9.65 * x + 1.95, -21.05),
            10.4,
            0.62,
            0.3,
        );
        m.bx([7.6 * x, 11.4, -21.], [0.5, 2.2, 0.62], MARBLE);
        m.bx([7.6 * x, 12.55, -21.], [0.66, 0.16, 0.8], SHADE);
    }
    for x in [-11.6, 11.6] {
        balusters(m, V(x, -29.75), V(x, -21.05), 10.4, 0.62, 0.3);
        for z in [-21.05, -29.75] {
            m.bx([x, 10.8, z], [0.6, 0.85, 0.6], MARBLE);
            urn(m, V(x, z), 11.2, 1.);
        }
    }
    // The name stands on an attic block, clear of the cornice.
    m.bx([0., 11.4, -21.05], [14.8, 2., 0.5], 0x2f4640);
    m.bx([0., 12.46, -21.05], [15., 0.16, 0.7], MARBLE);
    sign(m, -20.77, 11.4, "CHEESMAN PARK", 0.17, 0xffc45c);
}
/// The long pool and the rose garden on either side of it.
pub(super) fn garden(m: &mut Mesh) {
    // Forecourt and the walks beside the pool.
    flat(m, V(0., -12.6), 27.5, 7.6, 0.014, PATH, 1.);
    flat(m, V(0., -3.2), 9.8, 18., 0.02, PATH, 1.);
    ribbon(
        m,
        |a| V(5.4 * a.sin(), 5.6 + 4. * a.cos()),
        (-PI / 2., PI / 2.),
        0.021,
        1.6,
        PATH,
    );
    // Flush pool with a marble lip. It is only ankle deep.
    flat(m, V(0., -3.2), 7., 15.4, 0.027, MARBLE, 1.);
    flat(m, V(0., -3.2), 6.1, 14.5, 0.034, POOL, 1.);
    // Tiles show through the water.
    for i in 0..5 {
        let r = 2.6 - 0.12 * i as f32;
        for (a, b) in [
            (V(-r, -10. + 0.12 * i as f32), V(r, -10. + 0.12 * i as f32)),
            (V(-r, 3.6 - 0.12 * i as f32), V(r, 3.6 - 0.12 * i as f32)),
        ] {
            if i % 4 == 0 {
                m.line(a, b, 0.04, 0.05, 0xb8efed);
                m.line(
                    V(a.0, -10. + 0.12 * i as f32),
                    V(a.0, 3.6 - 0.12 * i as f32),
                    0.041,
                    0.05,
                    0xb8efed,
                );
                m.line(
                    V(b.0, -10. + 0.12 * i as f32),
                    V(b.0, 3.6 - 0.12 * i as f32),
                    0.041,
                    0.05,
                    0xb8efed,
                );
            }
        }
    }
    for i in 0..15 {
        for x in [-3.28, 3.28] {
            flat(m, V(x, -10. + i as f32), 0.42, 0.03, 0.034, JOINT, 1.);
        }
    }
    for i in 0..30 {
        // Lily pads near the corners.
        let s = if i % 2 == 0 { 1. } else { -1. };
        let z = if i % 4 < 2 { -9.1 } else { 2.7 };
        let q = V(
            s * (2.7 - chance(i) * 1.7),
            z + (chance(i + 90) - 0.5) * 1.7,
        );
        m.drum(q, 0.036, 0.01, 0.17 + 0.08 * chance(i + 7), 0x629740, 8);
        if i % 5 == 0 {
            lathe(m, q, &[(0.03, 0.05), (0.12, 0.12)], 0xf2b8cc, 6);
        }
    }
    for s in [-1., 1.] {
        // Quartered rose beds with edging too low to matter.
        let c = V(s * 12.5, -7.5);
        flat(m, c, 8.4, 7.8, 0.022, PATH, 1.);
        for (i, (x, z)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .into_iter()
            .enumerate()
        {
            let q = c + V(x * 2.8, z * 2.6);
            flat(m, q, 2.5, 2.2, 0.03, HEDGE, 0.8);
            flat(m, q, 2.2, 1.9, 0.038, SOIL, 1.);
            let bloom = [0xd23a4e, 0xf0a4b4, 0xf2e6cf, 0xf0b23c][i];
            for j in 0..9 {
                let d = V((j % 3) as f32 * 0.72 - 0.72, (j / 3) as f32 * 0.6 - 0.6);
                rose(m, q + d, 0.02, 0.62 + 0.16 * chance(j + i), bloom);
            }
        }
    }
}
pub(super) fn sunken(m: &mut Mesh, q: V) {
    for (k, shade) in [(1., 0.9), (0.86, 0.8), (0.7, 0.7)] {
        flat(m, q, 1.2 * k, 2.45 * k, 0.03 - 0.02 * k, 0x77aa52, shade);
    }
    // The far lip catches the evening sun.
    m.line(q + V(-0.5, -1.22), q + V(0.6, -1.22), 0.026, 0.06, 0x81b457);
    m.line(q + V(0.6, -1.22), q + V(0.6, 1.1), 0.026, 0.06, 0x81b457);
}
/// Ground that sank over a coffin nobody moved. Rows still run under the lawn.
fn graves(m: &mut Mesh) {
    for s in [-1., 1.] {
        for i in 0..60 {
            let q = V(
                s * (8.6 + (i % 10) as f32 * 2.05 + 0.2 * chance(i)),
                -1.4 + (i / 10) as f32 * 3.3 + 0.3 * chance(i + 40),
            );
            // The drive and the paths were laid over the rest.
            let far = V(q.0, q.1 + 20.).len();
            if far > 29.8 || chance(i + 60) < 0.16 {
                continue;
            }
            sunken(m, q);
        }
        open_grave(m, V(s * 18.5, 3.1));
    }
    // Stones outside the line, where the hedges never got cleared.
    for (i, (x, z)) in [
        (-29.6, -25.4),
        (-27.4, -24.3),
        (-30.6, -28.),
        (29.8, -26.),
        (28., -24.4),
        (-30.5, 24.2),
        (-27.4, 24.8),
        (30.8, 24.4),
        (27.9, 25.),
    ]
    .into_iter()
    .enumerate()
    {
        headstone(
            m,
            V(x, z),
            0.8 + 0.3 * chance(i),
            0.12 * (chance(i + 9) - 0.5),
        );
    }
}
pub(super) fn headstone(m: &mut Mesh, q: V, h: f32, lean: f32) {
    let at = |x: f32, y: f32, z: f32| [q.0 + x + lean * y * 3., y, q.1 + z - lean * y];
    let top = |i: usize| {
        let a = PI * i as f32 / 8.;
        (0.36 * a.cos(), h - 0.36 + 0.36 * a.sin())
    };
    m.rigid(pt(q, 0.), |m| {
        for i in 0..8 {
            let (a, b) = (top(i), top(i + 1));
            m.quad(
                [
                    at(a.0, 0., 0.09),
                    at(b.0, 0., 0.09),
                    at(b.0, b.1, 0.09),
                    at(a.0, a.1, 0.09),
                ],
                GRANITE,
                1.,
            );
            m.quad(
                [
                    at(a.0, a.1, 0.09),
                    at(b.0, b.1, 0.09),
                    at(b.0, b.1, -0.09),
                    at(a.0, a.1, -0.09),
                ],
                0xb4b7ac,
                1.,
            );
        }
        m.quad(
            [
                at(-0.36, 0., -0.09),
                at(-0.36, 0., 0.09),
                at(-0.36, h - 0.36, 0.09),
                at(-0.36, h - 0.36, -0.09),
            ],
            GRANITE,
            0.8,
        );
        for i in 0..3 {
            let y = h * 0.66 - i as f32 * 0.14;
            m.quad(
                [
                    at(-0.2, y, 0.1),
                    at(0.2, y, 0.1),
                    at(0.2, y + 0.04, 0.1),
                    at(-0.2, y + 0.04, 0.1),
                ],
                0x4c5049,
                1.,
            );
        }
        m.bx(pt(q, 0.05), [1., 0.1, 0.42], 0x767a70);
    });
}
/// Painted on the ground as the fixed camera would see a real hole.
pub(super) fn open_grave(m: &mut Mesh, q: V) {
    let (w, d) = (1.35, 0.62);
    let c = |x: f32, z: f32, y: f32| pt(q + V(x, z), y);
    let (u, v) = (0.5, 0.68);
    flat(m, q, w * 2. + 0.5, d * 2. + 0.4, 0.026, 0x5d4330, 0.9);
    flat(m, q, w * 2., d * 2., 0.033, 0x120d0b, 1.);
    m.quad(
        [
            c(-w, -d, 0.04),
            c(w, -d, 0.04),
            c(w - u, v - d, 0.04),
            c(-w, v - d, 0.04),
        ],
        0x4a3323,
        1.,
    );
    m.quad(
        [
            c(w, -d, 0.04),
            c(w, d, 0.04),
            c(w - u, d, 0.04),
            c(w - u, v - d, 0.04),
        ],
        0x35241a,
        1.,
    );
    // The corner of a lid, pushed aside.
    m.quad(
        [
            c(-0.9, 0.2, 0.046),
            c(0.35, 0.12, 0.046),
            c(0.45, 0.42, 0.046),
            c(-0.8, 0.52, 0.046),
        ],
        0x67442e,
        0.9,
    );
    m.quad(
        [
            c(-0.8, 0.3, 0.05),
            c(0.4, 0.42, 0.05),
            c(0.38, 0.47, 0.05),
            c(-0.82, 0.35, 0.05),
        ],
        0x0a0706,
        1.,
    );
}
/// Cover drawn by this arena, told apart by height, width and side.
pub(super) fn cover(m: &mut Mesh, &Cover(p, r, k): &Cover) {
    let east = p.0 > 0.;
    match (k, (r.0 * 2. * 10.).round() as i32) {
        (22, 130) => basin(m, p, r),
        (22, 70) => {
            m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], SHADE);
            m.bx(pt(p, 1.1), [r.0 * 2. + 0.12, 0.2, r.1 * 2. + 0.12], MARBLE);
            for i in -3..=3 {
                m.bx(pt(p + V(i as f32, r.1), 0.55), [0.8, 0.6, 0.06], JOINT);
            }
            lettering(
                m,
                pt(p + V(0., r.1 + 0.06), 0.57),
                V(1., 0.),
                "SINCE 1890",
                0.062,
                0xffc86a,
            );
        }
        (25, 130) => {
            balusters(m, p - V(r.0, 0.), p + V(r.0, 0.), FLOOR, 0.8, r.1 * 2.);
        }
        (24, 32) => fountain(m, p),
        (22 | 23, 54) => stairs(m, p, r, k),
        (25, 12) => {
            m.bx(pt(p, 2.75), [1.2, 0.7, 1.2], MARBLE);
            m.bx(pt(p, 3.13), [1.3, 0.14, 1.3], SHADE);
            urn(m, p, 3.2, 1.1);
        }
        (23, 50) => {
            // Yew clipped into a wall with two finials.
            m.bx(pt(p, 0.8), [r.0 * 2., 1.6, r.1 * 2.], HEDGE);
            m.bx(
                pt(p, 1.64),
                [r.0 * 2. - 0.3, 0.12, r.1 * 2. - 0.3],
                0x629740,
            );
            for i in 0..26 {
                let q = V((chance(i) - 0.5) * 4.6, r.1 - 0.05);
                shrub(m, p + q, chance(i + 30) * 1.1, 0.5, 0x4f8a3c);
            }
        }
        (25, 20) => linden(m, p, r),
        (22, 12) => {
            let n = (r.1 * 2. / 0.62) as i32;
            m.bx(pt(p, 0.55), [1.2, 1.1, r.1 * 2.], HEDGE);
            m.bx(pt(p, 1.14), [1.1, 0.12, r.1 * 2. - 0.1], 0x629740);
            for i in 0..=n {
                let z = (i as f32 / n as f32 * 2. - 1.) * (r.1 - 0.2);
                for x in [-0.5, 0.5] {
                    rose(m, p + V(x, z), 0.05, 0.72, 0xf3efe2);
                }
            }
        }
        (24, 30) => {
            m.bx(pt(p, 0.45), [3., 0.9, 3.], SHADE);
            m.bx(pt(p, 0.96), [3.1, 0.16, 3.1], MARBLE);
            m.bx(pt(p, 1.6), [1.5, 1.2, 1.5], MARBLE);
            m.bx(pt(p, 2.3), [1.75, 0.2, 1.75], SHADE);
            for i in 0..16 {
                let d = V(1.2, 0.).rot(i as f32 * TAU / 16.);
                let d = d * (1.2 / d.0.abs().max(d.1.abs()));
                rose(m, p + d, 0.9, 0.75, [0xd23a4e, 0xf0a4b4, 0xf2e6cf][i % 3]);
            }
            urn(m, p, 2.4, 1.35);
        }
        (24, 14) => monument(m, p, east),
        (22, 50) => log(m, p, r),
        (22, 34) => spoil(m, p, r, east),
        (22, 40) => picnic(m, p, r, east),
        (25, 38) => {
            if east {
                tool_house(m, p, r)
            } else {
                stall(m, p, r)
            }
        }
        _ => {}
    }
}
/// The fountain under the terrace, fed by three lion heads.
pub(super) fn basin(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], MARBLE);
    m.bx(pt(p, 0.14), [r.0 * 2. + 0.2, 0.28, r.1 * 2. + 0.2], SHADE);
    for z in [-r.1 + 0.2, r.1 - 0.2] {
        m.bx(pt(p + V(0., z), 1.09), [r.0 * 2. + 0.1, 0.22, 0.45], MARBLE);
    }
    for x in [-r.0 + 0.2, r.0 - 0.2] {
        m.bx(pt(p + V(x, 0.), 1.09), [0.45, 0.22, r.1 * 2.], MARBLE);
    }
    flat(m, p, r.0 * 2. - 0.8, r.1 * 2. - 0.8, 1.12, POOL, 1.);
    for i in -4..=4 {
        // Panels along the front, with a rosette in every other one.
        let q = p + V(i as f32 * 1.4, r.1 + 0.01);
        m.bx(pt(q, 0.62), [1.1, 0.5, 0.05], JOINT);
        m.bx(pt(q, 0.62), [0.96, 0.38, 0.08], MARBLE);
        if i % 2 == 0 {
            m.oriented(pt(q, 0.62), [0.22, 0.22, 0.14], SHADE, V(1., 0.));
        }
    }
    for x in [-4., 0., 4.] {
        let q = p + V(x, -r.1 + 0.08);
        m.bx(pt(q, 1.75), [1.5, 1.1, 0.12], SHADE);
        lion(m, pt(q + V(0., 0.1), 1.75));
    }
}
/// A bronze lion head with a ruff for a mane.
pub(super) fn lion(m: &mut Mesh, at: Pt) {
    let p = |a: f32, r: f32, z: f32| plus(at, [r * a.cos(), r * a.sin(), z]);
    m.rigid(at, |m| {
        for i in 0..16 {
            let a = |j: usize| (i + j) as f32 * TAU / 16.;
            let r = |j: usize| if (i + j) % 2 == 0 { 0.52 } else { 0.42 };
            m.quad(
                [
                    p(a(0), r(0), 0.02),
                    p(a(1), r(1), 0.02),
                    p(a(1), 0.26, 0.22),
                    p(a(0), 0.26, 0.22),
                ],
                0x7d5f35,
                0.8 + 0.2 * (i % 2) as f32,
            );
            m.tri(
                plus(at, [0., 0., 0.34]),
                p(a(0), 0.27, 0.22),
                p(a(1), 0.27, 0.22),
                0xa8834c,
                1.,
            );
        }
        m.bx(plus(at, [0., -0.08, 0.36]), [0.22, 0.2, 0.2], 0xa8834c);
        for x in [-0.11, 0.11] {
            m.bx(plus(at, [x, 0.1, 0.32]), [0.06, 0.05, 0.05], DARK);
        }
    });
}
pub(super) fn fountain(m: &mut Mesh, p: V) {
    m.bx(pt(p, 0.35), [3.2, 0.7, 3.2], MARBLE);
    m.bx(pt(p, 0.74), [3.3, 0.14, 3.3], SHADE);
    flat(m, p, 2.7, 2.7, 0.82, POOL, 1.);
    lathe(
        m,
        p,
        &[
            (0.5, 0.8),
            (0.3, 1.),
            (0.34, 1.3),
            (1.15, 1.6),
            (1.25, 1.72),
        ],
        MARBLE,
        20,
    );
    m.drum(p, 1.72, 0.01, 1.12, POOL, 20);
    lathe(
        m,
        p,
        &[(0.22, 1.7), (0.16, 2.), (0.6, 2.3), (0.66, 2.4)],
        MARBLE,
        16,
    );
    m.drum(p, 2.4, 0.01, 0.56, POOL, 16);
    for x in [-1.4, 1.4] {
        for z in [-1.4, 1.4] {
            lathe(
                m,
                p + V(x, z),
                &[(0.2, 0.8), (0.24, 0.95), (0.1, 1.2)],
                SHADE,
                10,
            );
        }
    }
}
pub(super) fn stairs(m: &mut Mesh, p: V, r: V, k: u8) {
    // The lowest step reaches past the cover, where nobody's feet can go.
    let steps: &[(f32, f32, f32)] = if k == 23 {
        &[(1.55, -0.35, 0.7), (2.05, -0.7, 0.35), (1.7, 0.35, 0.7)]
    } else {
        &[(0.4, 0.88, 0.36), (0.8, 0.52, 0.36), (1.2, -0.18, 1.04)]
    };
    let w = r.0 * 2. - 0.8;
    for &(h, z, d) in steps {
        let h = if h == 1.55 { 1.7 } else { h };
        m.bx(pt(p + V(0., z), h / 2.), [w, h, d], MARBLE);
        m.bx(
            pt(p + V(0., z + d / 2.), h - 0.05),
            [w + 0.02, 0.1, 0.07],
            SHADE,
        );
    }
    for s in [-1., 1.] {
        // Solid cheeks carry the balustrade down.
        let q = p + V(s * (r.0 - 0.2), 0.);
        let h = roof_height(k);
        m.bx(pt(q, h / 2.), [0.4, h, r.1 * 2.], SHADE);
        m.bx(pt(q, h + 0.04), [0.5, 0.12, r.1 * 2. + 0.04], MARBLE);
        if k == 22 {
            m.bx(pt(q + V(0., 0.92), 0.5), [0.44, 1., 0.44], SHADE);
            lathe(
                m,
                q + V(0., 0.92),
                &[(0.12, 1.), (0.26, 1.2), (0.24, 1.36), (0.08, 1.5)],
                MARBLE,
                12,
            );
        }
    }
}
/// A trunk with a seat around it. The crown starts above head height.
pub(super) fn linden(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.24), [r.0 * 2., 0.48, r.1 * 2.], 0x8f8a80);
    for z in [-0.75, 0.75] {
        m.bx(pt(p + V(0., z), 0.55), [2.05, 0.12, 0.42], 0x6a4e39);
        m.bx(pt(p + V(z, 0.), 0.55), [0.42, 0.12, 1.1], 0x6a4e39);
    }
    lathe(
        m,
        p,
        &[(0.62, 0.48), (0.4, 0.8), (0.34, 1.7), (0.4, 2.4)],
        TRUNK,
        10,
    );
    models::tree(m, p, 1.5);
}
/// What the city left behind: an obelisk on one side, a broken column on the other.
pub(super) fn monument(m: &mut Mesh, p: V, east: bool) {
    m.bx(pt(p, 0.15), [1.4, 0.3, 1.4], 0x767a70);
    m.bx(pt(p, 0.55), [1.05, 0.5, 1.05], GRANITE);
    m.bx(pt(p, 0.84), [1.2, 0.12, 1.2], 0xb4b7ac);
    if east {
        let c =
            |y: f32, w: f32| [(-w, -w), (w, -w), (w, w), (-w, w)].map(|(x, z)| pt(p + V(x, z), y));
        let (a, b) = (c(0.9, 0.42), c(2.1, 0.27));
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad([a[i], a[j], b[j], b[i]], GRANITE, 1.);
            m.tri(b[i], b[j], pt(p, 2.45), 0xb4b7ac, 1.);
        }
    } else {
        lathe(m, p, &[(0.48, 0.9), (0.4, 1.05), (0.38, 2.1)], 0xb4b7ac, 14);
        m.tri(
            pt(p + V(-0.4, 0.1), 2.1),
            pt(p + V(0.4, 0.3), 2.1),
            pt(p + V(0.1, -0.2), 2.45),
            0xb4b7ac,
            1.,
        );
        // Its top lies in the grass.
        m.oriented(
            pt(p + V(0.2, 1.1), 0.14),
            [0.8, 0.28, 0.28],
            0xb4b7ac,
            V(0.9, 0.3).unit(),
        );
    }
    m.bx(pt(p + V(0., 0.53), 0.56), [0.7, 0.3, 0.04], 0x4c5049);
    for i in 0..5 {
        // Ivy.
        shrub(m, p + V(-0.6 + 0.3 * i as f32, 0.6), 0., 0.4, 0x4f7a3c);
    }
}
pub(super) fn log(m: &mut Mesh, p: V, r: V) {
    let bark = 0x857a6b;
    let ring = |j: usize, t: f32| {
        let a = V(1., 0.).rot(j as f32 * TAU / 14.);
        let lump = 1. + 0.05 * (j as f32 * 2.1 + t * 7.).sin();
        [
            p.0 + (t * 2. - 1.) * r.0,
            0.58 + a.0 * 0.61 * lump,
            p.1 + a.1 * r.1 * 0.96 * lump,
        ]
    };
    for j in 0..14 {
        for i in 0..10 {
            let t = |n: usize| n as f32 / 10.;
            let s = 0.6 + 0.4 * chance(j * 11) + 0.07 * chance(i * 3 + j);
            m.quad(
                [
                    ring(j, t(i)),
                    ring(j + 1, t(i)),
                    ring(j + 1, t(i + 1)),
                    ring(j, t(i + 1)),
                ],
                bark,
                s,
            );
        }
        for (t, x) in [(0., -r.0), (1., r.0)] {
            m.tri([p.0 + x, 0.58, p.1], ring(j, t), ring(j + 1, t), PINE, 1.);
        }
    }
    // Saw rings, stubs and moss.
    for x in [-1.2, 0.9] {
        m.oriented(
            pt(p + V(x, 0.72), 0.95),
            [0.3, 0.3, 0.7],
            bark,
            V(0.9, 0.44).unit(),
        );
    }
    for i in 0..9 {
        shrub(
            m,
            p + V(chance(i) * 4.4 - 2.2, 0.7),
            0.,
            0.4 + 0.2 * chance(i + 5),
            0xe0c060,
        );
    }
}
/// The 1893 contractor packed graves into child-size boxes to bill for more.
pub(super) fn spoil(m: &mut Mesh, p: V, r: V, east: bool) {
    if east {
        for (h, w) in [(0.4, 1.), (0.75, 0.84), (1.02, 0.66), (1.2, 0.44)] {
            m.bx(pt(p, h / 2.), [r.0 * 2. * w, h, r.1 * 2. * w], 0x5c5044);
        }
        for i in 0..90 {
            let q = V(
                (chance(i) - 0.5) * 2. * r.0,
                (chance(i + 99) - 0.5) * 2. * r.1,
            );
            let edge = (q.0 / r.0).abs().max((q.1 / r.1).abs());
            let h = 0.15 + 1.02 * (1.25 - edge * 1.1).clamp(0., 1.);
            let k = [0x64564a, 0x4b4038, 0x7c6c5c][i % 3];
            m.oriented(pt(p + q, h), [0.42, 0.32, 0.36], k, V(1., 0.).rot(i as f32));
        }
        // A shovel left standing.
        m.rigid(pt(p + V(0.5, 0.2), 1.), |m| {
            m.bx(pt(p + V(0.5, 0.2), 1.7), [0.07, 1.4, 0.07], 0xbb7244);
            m.bx(pt(p + V(0.5, 0.2), 2.42), [0.34, 0.08, 0.08], 0xbb7244);
        });
    } else {
        for (y, n) in [(0.2, 3), (0.6, 3), (1., 3)] {
            for i in 0..n {
                let z = (i as f32 - 1.) * 0.72;
                for x in [-0.86, 0.86] {
                    let turn = V(1., 0.).rot(0.06 * (chance((y * 10.) as usize + i * 3) - 0.5));
                    let q = p + V(x, z);
                    m.oriented(pt(q, y), [1.62, 0.36, 0.62], 0xbb8851, turn);
                    m.oriented(pt(q, y + 0.17), [1.68, 0.06, 0.68], 0x6a4e39, turn);
                    for e in [-0.6, 0.6] {
                        m.bx(pt(q + V(e, 0.32), y), [0.07, 0.3, 0.05], DARK);
                    }
                }
            }
        }
    }
    // A lantern for the night shift.
    let q = p + V(-r.0 + 0.1, r.1 + 0.2);
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 0.06), [0.3, 0.12, 0.3], DARK);
        m.bx(pt(q, 0.28), [0.2, 0.32, 0.2], 0xffd682);
        m.bx(pt(q, 0.48), [0.3, 0.08, 0.3], DARK);
    });
}
pub(super) fn picnic(m: &mut Mesh, p: V, r: V, east: bool) {
    for x in [-1.3, 1.3] {
        m.bx(pt(p + V(x, 0.), 0.5), [0.16, 1., 1.3], DARK);
    }
    for z in [-0.66, 0.66] {
        m.bx(pt(p + V(0., z), 0.6), [r.0 * 2., 0.14, 0.32], 0xbb7244);
    }
    for z in [-0.3, 0., 0.3] {
        m.bx(pt(p + V(0., z), 1.12), [r.0 * 2., 0.16, 0.28], 0xe89452);
    }
    if east {
        // Pride starts in this park every June.
        for (i, k) in RAINBOW.into_iter().enumerate() {
            m.bx(
                pt(p + V(0., -0.4 + 0.16 * i as f32), 1.21),
                [2.2, 0.03, 0.16],
                k,
            );
        }
    } else {
        for i in 0..11 {
            for j in 0..5 {
                let k = if (i + j) % 2 == 0 { 0xc8323a } else { MARBLE };
                m.bx(
                    pt(p + V(-1.1 + 0.22 * i as f32, -0.36 + 0.18 * j as f32), 1.21),
                    [0.22, 0.03, 0.18],
                    k,
                );
            }
        }
    }
}
pub(super) fn tool_house(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 1.45), [r.0 * 2., 2.9, r.1 * 2.], 0xad5438);
    m.bx(pt(p, 0.2), [r.0 * 2. + 0.12, 0.4, r.1 * 2. + 0.12], GRANITE);
    m.bx(pt(p, 2.95), [r.0 * 2. + 0.36, 0.2, r.1 * 2. + 0.36], MARBLE);
    m.bx(
        pt(p, 3.11),
        [r.0 * 2. + 0.1, 0.18, r.1 * 2. + 0.1],
        0x4a5a55,
    );
    for (x, k) in [(-0.95, 0x67442e), (0.35, 0x67442e)] {
        m.bx(pt(p + V(x, r.1 + 0.02), 1.25), [1.15, 2.1, 0.1], k);
        for i in -1..=1 {
            m.bx(
                pt(p + V(x + i as f32 * 0.36, r.1 + 0.08), 1.25),
                [0.05, 2., 0.04],
                TRUNK,
            );
        }
    }
    m.bx(pt(p + V(1.4, r.1), 1.7), [0.62, 0.9, 0.14], GLASS);
    for z in [-0.7, 0.7] {
        m.bx(pt(p + V(-r.0, z), 1.7), [0.14, 1., 0.8], GLASS);
        m.bx(pt(p + V(-r.0 - 0.05, z), 1.15), [0.22, 0.12, 1.], MARBLE);
    }
    // Roofing felt in strips, too thin to trip on.
    for i in -4..=4 {
        m.bx(
            pt(p + V(i as f32 * 0.42, 0.), 3.205),
            [0.03, 0.012, r.1 * 2.],
            GRANITE,
        );
    }
    // Rakes against the wall.
    for i in 0..3 {
        m.bx(
            pt(p + V(-r.0 - 0.15, -0.15 + 0.16 * i as f32), 0.9),
            [0.05, 1.8, 0.05],
            PINE,
        );
    }
}
pub(super) fn stall(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.6), [r.0 * 2., 1.2, r.1 * 2.], 0x2b6f74);
    m.bx(
        pt(p, 1.26),
        [r.0 * 2. + 0.16, 0.14, r.1 * 2. + 0.16],
        MARBLE,
    );
    m.bx(pt(p, 2.1), [r.0 * 2. - 0.7, 1.6, r.1 * 2. - 0.9], 0x2a3a3e);
    for x in [-1.8, 1.8] {
        for z in [-1.3, 1.3] {
            m.bx(pt(p + V(x, z), 2.1), [0.1, 1.7, 0.1], MARBLE);
        }
    }
    let w = r.0 * 2. / 6.;
    for (i, k) in RAINBOW.into_iter().enumerate() {
        let x = -r.0 + w * (i as f32 + 0.5);
        m.bx(pt(p + V(x, 0.), 3.09), [w, 0.22, r.1 * 2. + 0.1], k);
        m.bx(pt(p + V(x, r.1 + 0.14), 2.82), [w, 0.42, 0.08], k);
    }
    for (i, k) in [0xe8e3d2, 0xd8456a, 0xf0b23c, 0x5fa8c8]
        .into_iter()
        .enumerate()
    {
        m.bx(
            pt(p + V(-1.2 + 0.8 * i as f32, r.1 - 0.15), 1.5),
            [0.3, 0.36, 0.26],
            k,
        );
    }
}

/// Windows with a sill and a glazing bar on the two sides the camera sees.
pub(super) fn windows(m: &mut Mesh, q: V, (w, d): (f32, f32), y: f32, h: f32, gap: f32) {
    for (len, wide, face) in [(w, true, d / 2.), (d, false, -w / 2.)] {
        let n = (len / gap) as i32;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * len - len / 2.;
            let mut b = |o: f32, y: f32, l: f32, h: f32, t: f32, k: u32| {
                if wide {
                    m.bx(pt(q + V(a, face + o), y), [l, h, t], k)
                } else {
                    m.bx(pt(q + V(face - o, a), y), [t, h, l], k)
                }
            };
            b(0.02, y, gap * 0.52, h, 0.1, GLASS);
            b(0.08, y, 0.06, h, 0.05, MARBLE);
            b(0.08, y - h / 2., gap * 0.64, 0.1, 0.2, MARBLE);
            b(0.05, y + h / 2. + 0.06, gap * 0.6, 0.14, 0.12, SHADE);
        }
    }
}
pub(super) fn hip(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, h: f32, k: u32) {
    let (a, b) = (w / 2. + 0.3, d / 2. + 0.3);
    let e = (a.min(b) * 0.85).min(a);
    let c = |x: f32, z: f32, y: f32| pt(q + V(x, z), y);
    let (long, short) = ((a - e).max(0.), (b - e).max(0.));
    let lo = [c(-a, -b, y), c(a, -b, y), c(a, b, y), c(-a, b, y)];
    let hi = [
        c(-long, -short, y + h),
        c(long, -short, y + h),
        c(long, short, y + h),
        c(-long, short, y + h),
    ];
    for i in 0..4 {
        let j = (i + 1) % 4;
        // Courses of slate.
        for n in 0..5 {
            let mix =
                |a: Pt, b: Pt, t: f32| -> Pt { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) };
            let (t, u) = (n as f32 / 5., (n + 1) as f32 / 5.);
            m.quad(
                [
                    mix(lo[i], hi[i], t),
                    mix(lo[j], hi[j], t),
                    mix(lo[j], hi[j], u),
                    mix(lo[i], hi[i], u),
                ],
                k,
                if n % 2 == 0 { 1. } else { 0.84 },
            );
        }
    }
    m.quad(hi, k, 1.);
}
/// One of the big Capitol Hill houses along Humboldt and High.
pub(super) fn mansion(m: &mut Mesh, q: V, (w, d, h): (f32, f32, f32), wall: u32, roof: u32) {
    m.bx(pt(q, h / 2.), [w, h, d], wall);
    m.bx(pt(q, 0.25), [w + 0.2, 0.5, d + 0.2], GRANITE);
    m.bx(pt(q, h), [w + 0.5, 0.2, d + 0.5], MARBLE);
    for (i, y) in [h * 0.28, h * 0.74].into_iter().enumerate() {
        windows(m, q, (w, d), y, h * 0.27, 1.5 + 0.2 * i as f32);
    }
    m.bx(pt(q, h * 0.51), [w + 0.1, 0.12, d + 0.1], MARBLE);
    hip(m, q, w, d, h + 0.1, h * 0.42, roof);
    // Chimneys, dormers and a columned porch.
    for x in [-w * 0.32, w * 0.34] {
        m.bx(
            pt(q + V(x, -d * 0.15), h * 1.3),
            [0.6, h * 0.5, 0.8],
            0x904c39,
        );
        m.bx(pt(q + V(x, -d * 0.15), h * 1.56), [0.75, 0.12, 0.95], SHADE);
    }
    for x in [-w * 0.18, w * 0.18] {
        let p = q + V(x, d * 0.33);
        m.bx(pt(p, h * 1.16), [1., 0.8, 0.9], MARBLE);
        m.bx(pt(p + V(0., 0.46), h * 1.16), [0.6, 0.52, 0.06], GLASS);
        m.bx(pt(p, h * 1.16 + 0.45), [1.2, 0.14, 1.1], roof);
    }
    let p = q + V(0., d / 2. + 0.9);
    m.bx(pt(p, h * 0.46), [w * 0.5, 0.2, 1.9], MARBLE);
    m.bx(pt(p, 0.15), [w * 0.5, 0.3, 1.9], SHADE);
    for i in 0..4 {
        lathe(
            m,
            p + V((i as f32 / 3. - 0.5) * w * 0.45, 0.75),
            &[(0.14, 0.3), (0.11, h * 0.45)],
            MARBLE,
            8,
        );
    }
}
/// Mid-rise flats with a balcony on every floor.
pub(super) fn flats(m: &mut Mesh, q: V, (w, d): (f32, f32), floors: usize, wall: u32, trim: u32) {
    let h = floors as f32 * 1.7 + 0.4;
    m.bx(pt(q, h / 2.), [w, h, d], wall);
    for i in 0..floors {
        let y = i as f32 * 1.7 + 1.2;
        windows(m, q, (w, d), y, 0.95, 1.35);
        m.bx(pt(q, y - 0.85), [w + 0.08, 0.12, d + 0.08], trim);
        if i > 0 {
            for x in [-w * 0.3, w * 0.3] {
                let p = q + V(x, d / 2. + 0.45);
                m.bx(pt(p, y - 0.72), [1.9, 0.12, 0.9], trim);
                m.bx(pt(p + V(0., 0.42), y - 0.32), [1.9, 0.6, 0.06], 0x8daaa3);
            }
        }
    }
    m.bx(pt(q, h), [w + 0.4, 0.35, d + 0.4], trim);
    m.bx(pt(q, h + 0.2), [w - 0.4, 0.1, d - 0.4], 0x57534e);
    m.bx(
        pt(q + V(w * 0.2, -d * 0.1), h + 0.8),
        [w * 0.3, 1.2, d * 0.35],
        wall,
    );
    for i in 0..3 {
        m.bx(
            pt(q + V(-w * 0.3 + i as f32 * 1.1, d * 0.15), h + 0.45),
            [0.8, 0.5, 0.8],
            0x92a1a6,
        );
    }
}
/// The Botanic Gardens' tropical conservatory next door: panes in a concrete lattice.
pub(super) fn conservatory(m: &mut Mesh, q: V) {
    let (w, l, h) = (5.2, 6.8, 7.2);
    m.bx(pt(q, 0.5), [l * 2. + 0.8, 1., w * 2. + 0.8], SHADE);
    let at = |u: f32, v: f32, out: f32| -> Pt {
        let a = u * PI;
        // The shell flares out towards both ends.
        let k = out + 0.94 + 0.06 * (v * 2. - 1.).powi(2);
        [
            q.0 + (v * 2. - 1.) * l,
            1. + h * k * a.sin(),
            q.1 + a.cos() * w * k,
        ]
    };
    const N: usize = 12;
    for i in 0..N {
        for j in 0..=12 {
            for half in 0..2 {
                let u = (i as f32 + half as f32 * 0.5 + 0.5) / N as f32;
                let v = (j as f32 + half as f32 * 0.5) / 12.;
                if v > 1. || u > 1. {
                    continue;
                }
                let d = |k: f32, out: f32| {
                    [(-0.5, 0.), (0., -0.5), (0.5, 0.), (0., 0.5)].map(|(a, b)| {
                        at(
                            (u + a * k / N as f32).clamp(0., 1.),
                            (v + b * k / 12.).clamp(0., 1.),
                            out,
                        )
                    })
                };
                m.quad(d(1., 0.), MARBLE, 1.);
                m.quad(d(0.72, 0.012), GLASS, 1.);
            }
        }
    }
    for v in [0., 1.] {
        for i in 0..N {
            let (a, b) = (
                at(i as f32 / N as f32, v, 0.),
                at((i + 1) as f32 / N as f32, v, 0.),
            );
            m.tri([a[0], 1., q.1], a, b, GLASS, 1.);
        }
    }
}
fn neighbours(m: &mut Mesh) {
    // Behind the pavilion: old trees, then the towers on the far side of the park.
    for i in 0..19 {
        let x = i as f32 * 3.4 - 30.6;
        models::tree(m, V(x, -34. - 2.5 * chance(i)), 2.1 + 0.8 * chance(i + 20));
    }
    conservatory(m, V(20., -41.));
    flats(m, V(-1., -46.), (10., 7.), 8, 0xd9cbb0, MARBLE);
    flats(m, V(-14., -44.), (8.5, 7.), 5, 0xc49474, SHADE);
    mansion(m, V(-25., -43.), (9., 7., 4.6), 0xad5438, 0x5f4a44);
    flats(m, V(45.5, -30.), (10., 9.), 9, 0xe4ddcd, 0xb9b2a4);
    flats(m, V(44.5, -16.), (9., 8.), 6, 0x904c39, SHADE);
    mansion(m, V(44., -4.5), (8.5, 8., 4.8), 0xc9b896, 0x9c4a34);
    mansion(m, V(44., 8.), (8.5, 8., 4.6), 0x975645, 0x4d5560);
    flats(m, V(45., 21.), (9., 9.), 5, 0xd8d2c4, 0x7d8a84);
    // Lower on the near sides, so nothing hides the edge of play.
    for (i, z) in [-33., -20., -8., 4., 16., 28.].into_iter().enumerate() {
        let wall = [0xc49474, 0xe2d6bd, 0x904c39, 0xb9c0b4, 0xad5438, 0xd6c6a2][i];
        let roof = [0x4d5560, 0x9c4a34, 0x5f4a44, 0x46544e, 0x5a5f66, 0x7a4336][i];
        mansion(m, V(-46., z), (8.5, 7.5, 3.8), wall, roof);
    }
    for i in 0..11 {
        let z = i as f32 * 5. - 28.;
        models::tree(m, V(39.3, z), 1.6 + 0.6 * chance(i));
        models::tree(m, V(-39.6, z + 2.), 1.2 + 0.3 * chance(i + 3));
    }
    // A street along the foot of the park.
    for (y, w, k) in [(0.03, 9., SHADE), (0.037, 6.2, 0x494f54)] {
        flat(m, V(0., 30.5), 100., w, y, k, 1.);
    }
    for i in -14..=14 {
        m.line(
            V(i as f32 * 3.4, 30.5),
            V(i as f32 * 3.4 + 1.6, 30.5),
            0.045,
            0.12,
            GOLD,
        );
    }
    for (i, x) in [-33., -24., -12.5, -5., 9., 15.5, 27., 36.]
        .into_iter()
        .enumerate()
    {
        let k = [0x35564a, 0xb9c2c8, 0x8e2320, 0x23486c, 0xd9d2c0][i % 5];
        street::car(
            m,
            V(x, if i % 2 == 0 { 28.6 } else { 32.4 }),
            V(if i % 2 == 0 { -1. } else { 1. }, 0.),
            k,
            0.04,
            false,
        );
    }
    for (x, z, f) in [
        (35.6, -14., V(0., 1.)),
        (-35.6, -24., V(0., -1.)),
        (-36.4, -11., V(0.24, 0.97)),
    ] {
        street::car(m, V(x, z), f.unit(), 0xd9d2c0, 0.02, false);
    }
    for i in 0..17 {
        models::tree(
            m,
            V(i as f32 * 5.2 - 41.6, 24.9 + chance(i)),
            0.9 + 0.35 * chance(i + 8),
        );
    }
    // Crows' favourite bench.
    for x in [-20., -8., 8., 20.] {
        m.rigid([x, 0., 24.2], |m| {
            m.bx([x, 0.5, 24.2], [2., 0.1, 0.5], 0x6a4e39);
            m.bx([x, 0.85, 24.45], [2., 0.4, 0.08], 0x6a4e39);
            for s in [-0.8, 0.8] {
                m.bx([x + s, 0.25, 24.2], [0.08, 0.5, 0.5], DARK);
            }
        });
    }
}
/// The protected view: foothills and the snowy Front Range past the near edge.
pub(super) fn mountains(m: &mut Mesh, n: usize, z: f32) {
    let h = |i: usize, j: usize| {
        let (x, t) = (i as f32, j as f32 / 9.);
        let peaks =
            0.55 + 0.25 * (x * 0.37).sin() + 0.2 * (x * 0.9 + 1.).sin() + 0.16 * (x * 2.3).sin();
        let jag = 0.35 * (chance(i * 13 + j * 7) - 0.4);
        (t * PI * 0.62).sin().max(0.) * (peaks + jag * t).max(0.15) * 8.5
    };
    let at = |i: usize, j: usize| {
        [
            (i as f32 - n as f32 / 2.) * 1.6,
            h(i, j),
            z + j as f32 * 1.7,
        ]
    };
    for i in 0..n {
        for j in 0..10 {
            let y = (h(i, j) + h(i + 1, j + 1)) / 2.;
            let k = if y > 5.4 {
                0xf1f0ee
            } else if y > 3.4 {
                0x76828c
            } else if y > 1.4 {
                0x5e6b62
            } else {
                0x4c6a4c
            };
            let s = 0.82 + 0.18 * chance(i * 5 + j);
            m.tri(at(i, j), at(i + 1, j), at(i + 1, j + 1), k, 1.);
            m.tri(at(i, j), at(i + 1, j + 1), at(i, j + 1), k, s);
        }
    }
}

/// `nod` above zero is a bird with its head up. Too small to pass for cover.
pub(super) fn goose(m: &mut Mesh, q: V, f: V, nod: f32) {
    let up = (nod * 3.).clamp(0., 1.);
    m.rigid(pt(q, 0.), |m| {
        let mut b = |x: f32, y: f32, size: Pt, k| m.oriented(pt(q + f * x, y), size, k, f);
        b(-0.02, 0.27, [0.5, 0.2, 0.26], 0x7b6a58);
        b(0.2, 0.25, [0.16, 0.18, 0.2], 0xcdbfa8);
        b(-0.32, 0.29, [0.16, 0.07, 0.14], 0x2a2724);
        b(
            0.27 + 0.1 * (1. - up),
            0.3 + 0.17 * up,
            [0.08, 0.3, 0.08],
            0x1c1b1c,
        );
        let y = 0.12 + 0.52 * up;
        b(0.36 + 0.06 * (1. - up), y, [0.18, 0.1, 0.1], 0x1c1b1c);
        b(
            0.33 + 0.06 * (1. - up),
            y - 0.01,
            [0.06, 0.07, 0.115],
            0xf3efe2,
        );
    });
}
/// Both fountains and the pool.
pub(super) fn water(m: &mut Mesh, t: f32) {
    // Water falls from the lion heads and down the tiers.
    for (n, x) in [-4., 0., 4.].into_iter().enumerate() {
        m.rigid([x, 1.75, -16.62], |m| {
            for i in 0..10 {
                let u = (t * 1.5 + chance(i + n * 10)).fract();
                let q = [
                    x + (chance(i + 50) - 0.5) * 0.16,
                    1.66 - 0.55 * u * u,
                    -16.2 + 0.7 * u,
                ];
                m.bx(q, [0.06, 0.18, 0.06], 0xc2f9ff);
            }
        });
    }
    for i in 0..36 {
        let u = (t * 1.1 + chance(i + 200)).fract();
        let d = V(1., 0.).rot(i as f32 * TAU / 36.);
        let (r, y) = match i % 3 {
            0 => (0.3 * u, 2.4 + 3.2 * u * (1. - u)),
            1 => (0.62 + 0.3 * u, 2.4 - 0.7 * u * u),
            _ => (1.22 + 0.3 * u, 1.72 - 0.9 * u * u),
        };
        m.bx(pt(V(0., -4.5) + d * r, y), [0.05, 0.13, 0.05], 0xc2f9ff);
    }
    // Rings spreading on the long pool.
    for i in 0..5 {
        let u = (t * 0.35 + i as f32 * 0.2).fract();
        let q = V(chance(i + 11) * 3.6 - 1.8, [-9., -8., 0., 1.4, 2.8][i]);
        for j in 0..14 {
            let v = |j: usize| q + V(0.1 + 0.8 * u, 0.).rot(j as f32 * TAU / 14.);
            m.line(v(j), v(j + 1), 0.044, 0.05 * (1. - u), 0xc2f9ff);
        }
    }
}
/// Flying at the angle `a` of its circle.
pub(super) fn crow(m: &mut Mesh, q: V, a: f32, t: f32) {
    let size = 0.72;
    let f = V(0., 1.).rot(a);
    let (y, side) = (7. + 0.5 * t.sin(), V(-f.1, f.0));
    let flap = 0.34 * (t * 7.).sin();
    m.rigid(pt(q, y), |m| {
        for s in [-1., 1.] {
            let tip = pt(q + side * (0.95 * s * size) - f * 0.2, y + flap);
            m.tri(
                pt(q + f * (0.3 * size), y),
                tip,
                pt(q - f * (0.28 * size), y),
                0x17181d,
                1.,
            );
        }
        m.tri(
            pt(q + f * (0.55 * size), y),
            pt(q - f * (0.6 * size) + side * (0.17 * size), y),
            pt(q - f * (0.6 * size) - side * (0.17 * size), y),
            0x17181d,
            1.,
        );
    });
}
/// Something pale that comes and goes.
pub(super) fn wisp(m: &mut Mesh, lights: &mut Vec<Light>, q: V, t: f32, phase: f32) {
    let k = (0.5 + 0.5 * (t * 0.43 + phase).sin()).powi(2);
    lights.push(light::light(q, 1.1, 5.5, 0x7dffd0, 13. * k));
    let r = 0.05 + 0.1 * k;
    let y = 1.3 + 0.2 * (t * 1.3).sin();
    m.rigid(pt(q, y), |m| {
        m.glow(|m| m.oriented(pt(q, y), [r, r * 1.6, r], 0x9dffe0, V(1., 0.).rot(t)));
    });
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    water(m, t);
    // Canada geese graze every lawn in Denver.
    for i in 0..11 {
        let home = [V(28.5, 13.), V(-27.5, -5.), V(20., -15.4), V(-19.5, 12.)][i % 4];
        let a = t * 0.05 * (1. + chance(i)) + i as f32 * 2.1;
        let q = home + V(1. + 1.5 * chance(i + 6), 0.).rot(a);
        goose(m, q, V(0., 1.).rot(a), (t * 0.7 + i as f32 * 1.3).sin());
    }
    // Crows wheel over the graves.
    for i in 0..4 {
        let a = t * (0.32 + 0.04 * i as f32) + i as f32 * 1.7;
        let q = V(if i < 2 { -21. } else { 21. }, 2.) + V(5. + i as f32, 0.).rot(a);
        crow(m, q, a, t + i as f32);
    }
    // Lanterns gutter by the graves. Now and then something pale drifts between them.
    for s in [-1., 1.] {
        let flicker = 0.85 + 0.15 * (t * 11. + s).sin() * (t * 7.3).sin();
        lights.push(light::light(
            V(s * 18.5 - 1.6, 2.2),
            0.8,
            5.,
            0xffa848,
            9. * flicker,
        ));
        let a = t * 0.21 + s;
        let q = V(s * 20.5, 3.5) + V(4.5 * a.cos(), 3.6 * (a * 1.7).sin());
        wisp(m, lights, q, t, s * 2.);
    }
}
