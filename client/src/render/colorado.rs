use super::denver::{sign, street_cover};
use super::*;
const GREEN: u32 = 0x164944;
const CREAM: u32 = 0xffedc9;
const BRICK: u32 = 0xad5438;
pub(super) fn build(level: Level, walls: &[Cover]) -> Mesh {
    let mut m = Mesh::default();
    let ground = match level {
        Level::MeowWolf => 0x726b80,
        Level::Coors => 0xc79e80,
        Level::RedRocks => 0xac6948,
        _ => 0x77aa52,
    };
    m.bx([0., -0.2, 0.], [145., 0.39, 145.], ground);
    match level {
        Level::Coors => ballpark(&mut m),
        Level::RedRocks => concert(&mut m),
        Level::MeowWolf => wolf::site(&mut m, walls),
        Level::WashPark => meadow(&mut m),
        _ => unreachable!(),
    }
    for &c @ Cover(p, r, k) in walls {
        if (5..=8).contains(&k) {
            street_cover(&mut m, c);
            continue;
        }
        if k < 9 || k >= 18 {
            continue;
        }
        let h = roof_height(k);
        m.shadow(p, r.0 * 2., r.1 * 2., h);
        match k {
            9 => {
                // concrete bollards set in a ticket counter
                m.bx(pt(p, 0.76), [r.0 * 2., 1.52, r.1 * 2.], BRICK);
                m.bx(pt(p, 1.55), [r.0 * 2. + 0.12, 0.19, r.1 * 2. + 0.12], CREAM);
                m.bx(pt(p, 1.11), [r.0 * 2. + 0.04, 0.18, r.1 * 2. + 0.04], GREEN);
            }
            10 => {}
            11..=14 => rock_cover(&mut m, p, r, k),
            _ => park_cover(&mut m, p, r, k),
        }
    }
    for side in [-1., 1.] {
        let team = TEAM[usize::from(side > 0.)];
        for z in [-13., 0., 13.] {
            m.ring(V(31. * side, z), 0.055, 1.6, 0.12, team, 28);
        }
        for (a, b) in [
            (V(-34., 23. * side), V(34., 23. * side)),
            (V(34. * side, -23.), V(34. * side, 23.)),
        ] {
            m.line(a, b, 0.06, 0.12, CREAM);
        }
    }
    m
}
fn ballpark(m: &mut Mesh) {
    for i in -17..18 {
        let x = i as f32 * 2.;
        m.line(V(x, -18.), V(x, 23.), 0., 0.04, 0xa07761);
        m.line(V(-34., x), V(34., x), 0., 0.035, 0xab8168);
    }
    // Street, crosswalks and an inlaid baseball diamond in the forecourt.
    m.bx([0., 0., 14.], [110., 0.02, 9.], 0x454853);
    for z in [9.5, 18.5, 13.88, 14.12] {
        m.line(
            V(-34., z),
            V(34., z),
            0.025,
            0.11,
            if z > 13. && z < 15. { GOLD } else { PAINT },
        );
    }
    let bases = [V(0., 7.), V(8., -1.), V(0., -9.), V(-8., -1.)];
    for i in 0..4 {
        m.line(bases[i], bases[(i + 1) % 4], 0.013, 0.24, CREAM);
        m.oriented(pt(bases[i], 0.025), [1., 0.02, 1.], CREAM, V(0.707, 0.707));
    }
    let center = V(0., -1.);
    m.drum(center, 0.01, 0.01, 2.9, 0xefe3cd, 48);
    for side in [-1., 1.] {
        for j in -6..=6 {
            let z = j as f32 * 0.36;
            let q = center + V(side * (1.25 + z * z * 0.105), z);
            m.line(
                q - V(0.19, 0.1 * side),
                q + V(0.19, 0.1 * side),
                0.03,
                0.105,
                0xc34437,
            );
        }
        for i in -3..=3 {
            let p = V(17. * side, 14. + i as f32 * 1.13);
            m.line(p - V(1.65, 0.), p + V(1.65, 0.), 0.03, 0.55, PAINT);
        }
        // Gate D brick pavilions, arched steel windows and ticket gates.
        m.bx([17. * side, 2.73, -20.], [18., 5.46, 6.], BRICK);
        for y in [0.45, 3.8, 5.45] {
            m.bx([17. * side, y, -20.], [18.1, 0.25, 6.18], CREAM);
        }
        for j in 0..6 {
            let x = side * (9.5 + j as f32 * 3.);
            m.bx([x, 1.66, -16.96], [2.14, 3.32, 0.18], GREEN);
            m.bx([x, 4.58, -16.95], [2.12, 0.96, 0.22], 0x273846);
            for n in -3..=3 {
                m.bx(
                    [x + n as f32 * 0.29, 1.55, -16.81],
                    [0.055, 3., 0.07],
                    0x8daaa3,
                );
            }
            m.bx([x, 3.42, -16.52], [2.5, 0.23, 1.13], 0x493469);
            m.bx([x, 6.35, -17.], [0.12, 2.1, 0.12], DARK);
            m.bx(
                [x + 0.52, 7.05, -17.],
                [1., 0.63, 0.06],
                if j % 2 == 0 { 0x7044a6 } else { CREAM },
            );
        }
        for i in 0..4 {
            let x = side * (5. + i as f32 * 9.);
            m.bx(
                [x, 2.55, 29.],
                [8.6, 5.1, 8.],
                if i % 2 == 0 { BRICK } else { 0xbda384 },
            );
            m.bx([x, 5.13, 29.], [8.8, 0.28, 8.2], CREAM);
            m.bx([x, 5.3, 29.], [8.1, 0.14, 7.5], DARK);
        }
        for z in [-15., -5., 5., 15.] {
            m.bx([42. * side, 3., z], [9., 6., 9.7], 0x975645);
            m.bx([42. * side, 6., z], [9.25, 0.25, 9.85], 0xb4a996);
        }
    }
    for j in 0..12 {
        let f = j as f32;
        m.bx(
            [0., 5.8 + f * 0.34, -24. - f * 0.74],
            [54., 0.49, 0.81],
            if j == 7 { 0x8654ae } else { GREEN },
        );
    }
    m.bx([0., 4.4, -19.], [16., 8.8, 8.], BRICK);
    for x in [-7.5, -4.9, -2.45, 0., 2.45, 4.9, 7.5] {
        m.bx([x, 4.6, -14.98], [0.54, 9.2, 0.45], 0xc4603d);
        m.bx([x, 9.2, -14.95], [0.78, 0.26, 0.72], CREAM);
    }
    for i in -3..3 {
        let x = i as f32 * 2.48 + 1.24;
        m.bx([x, 1.86, -14.86], [1.88, 3.72, 0.13], 0x112d32);
        m.bx([x, 5.4, -14.86], [1.82, 2.34, 0.14], GREEN);
        for j in 0..12 {
            let p = |n| {
                let v = V(0.91, 0.).rot(n as f32 * std::f32::consts::PI / 12.);
                [x + v.0, 6.54 + v.1, -14.76]
            };
            m.tri([x, 6.54, -14.76], p(j), p(j + 1), GREEN, 1.);
        }
        for n in -2..=2 {
            m.bx(
                [x + n as f32 * 0.32, 1.72, -14.76],
                [0.075, 3.44, 0.08],
                0x70938b,
            );
            m.bx(
                [x + n as f32 * 0.32, 5.63, -14.73],
                [0.055, 2.74, 0.08],
                0x9bb7a6,
            );
        }
        m.bx([x, 5.8, -14.72], [1.85, 0.08, 0.1], CREAM);
    }
    for y in [4., 7.7, 8.9] {
        m.bx([0., y, -15.], [16.2, 0.21, 0.67], CREAM);
    }
    m.bx([0., 4., -14.35], [16.1, 0.34, 2.1], GREEN);
    sign(m, -13.28, 4.02, "HOME PLATE", 0.049, CREAM);
    m.bx([0., 9., -18.9], [16., 0.27, 7.5], GREEN);
    m.bx([0., 9.3, -14.58], [15.5, 2.2, 0.18], 0x0d3935);
    sign(m, -14.46, 9.34, "COORS FIELD", 0.201, 0xffefd4);
    for (r, z, k) in [(1.82, -14.31, GREEN), (1.6, -14.25, CREAM)] {
        let p = |i| {
            let v = V(r, 0.).rot(i as f32 * std::f32::consts::TAU / 36.);
            [v.0, 6.23 + v.1, z]
        };
        for j in 0..36 {
            m.tri([0., 6.23, z], p(j), p(j + 1), k, 1.);
        }
    }
    for j in 0..12 {
        let v = V(1.36, 0.).rot(j as f32 * std::f32::consts::TAU / 12.);
        m.bx([v.0, 6.23 + v.1, -14.19], [0.13, 0.15, 0.08], DARK);
    }
    for (x, y) in [(0.95, 0.62), (-0.73, 0.33)] {
        m.quad(
            [
                [-0.06, 6.3, -14.1],
                [0.06, 6.15, -14.1],
                [x + 0.06, 6.23 + y, -14.1],
                [x - 0.06, 6.34 + y, -14.1],
            ],
            DARK,
            1.,
        );
    }
}

// Layered, tilted sandstone fins around the amphitheatre.
fn fin(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, lean: f32) {
    let section = |i: usize, j: usize| {
        let t = i as f32 / 7.;
        let v = V(1., 0.).rot((j % 9) as f32 * std::f32::consts::TAU / 9.);
        let r = (1. - 0.57 * t) * (1. + 0.09 * (j as f32 * 3. + t * 10.).sin());
        [
            p.0 + v.0 * w * r + lean * t,
            h * t * (1. + 0.11 * v.1 + 0.16 * v.0),
            p.1 + v.1 * d * r,
        ]
    };
    for j in 0..9 {
        for i in 0..7 {
            m.quad(
                [
                    section(i, j),
                    section(i, j + 1),
                    section(i + 1, j + 1),
                    section(i + 1, j),
                ],
                [
                    0x923c2c, 0xbc583b, 0xc76842, 0xa9462a, 0xd96c42, 0xb64d30, 0xea8450,
                ][i],
                0.83 + 0.17 * (j as f32 * 0.8).sin(),
            );
        }
        m.tri(
            section(7, j),
            section(7, j + 1),
            [p.0 + lean, h, p.1],
            0xf7995e,
            1.,
        );
    }
}
fn rock_cover(m: &mut Mesh, p: V, r: V, k: u8) {
    let h = roof_height(k);
    if k <= 12 {
        for side in [-1., 1.] {
            fin(
                m,
                p + V(side * r.0 * 0.57, 0.),
                r.0 * 0.68,
                r.1 * 1.17,
                h * 0.88,
                side * 0.17,
            );
        }
        for i in 0..4 {
            let q = i as f32;
            m.bx(
                pt(p + V(0.08 * q - 0.12, 0.), h * (q + 0.5) * 0.25),
                [r.0 * (2. - 0.1 * q), h * 0.25, r.1 * (2. - q * 0.08)],
                [0x903729, 0xc65d39, 0xab492f, 0xe7804c][i],
            );
        }
    } else if k == 13 {
        m.bx(pt(p, h / 2.), [r.0 * 2., h, r.1 * 2.], 0x171923);
        for z in [-r.1, r.1] {
            for y in [0.45, 1.62] {
                m.bx(pt(p + V(0., z), y), [r.0 * 1.72, 0.77, 0.08], 0x343445);
            }
        }
        for x in [-0.75, 0.75] {
            m.bx(
                pt(p + V(x, 0.), h / 2.),
                [0.1, h + 0.06, r.1 * 2.1],
                0x91959c,
            );
        }
    } else {
        m.bx(pt(p, 0.49), [r.0 * 2., 0.98, r.1 * 2.], 0x835242);
        for z in [-0.44, 0., 0.44] {
            m.bx(pt(p + V(0., z), 1.11), [r.0 * 2., 0.28, 0.4], 0xe4a566);
        }
        for x in [-2.8, 2.8] {
            m.bx(pt(p + V(x, 0.), 0.79), [0.12, 1.1, 1.5], DARK);
        }
    }
}
fn concert(m: &mut Mesh) {
    for side in [-1., 1.] {
        for i in -4..=5 {
            let z = i as f32 * 6.;
            fin(
                m,
                V(side * 40., z),
                4.8,
                6.,
                7. + (z * 0.6).sin() * 3.,
                side * 1.7,
            );
        }
        for i in 0..5 {
            fin(
                m,
                V(side * (12. + 5. * i as f32), -28.),
                4.5,
                5.3,
                9. + (i as f32 * 4.).sin() * 4.,
                -side * 2.,
            );
        }
        fin(m, V(side * 12., -25.), 3.3, 3., 12., side * 2.2);
        fin(m, V(side * 16., -24.), 4., 3.8, 8.6, side * 2.2);
        fin(m, V(side * 7., -26.), 5., 2.7, 11., side * 2.2);
        for i in 0..6 {
            let x = (i as f32 * 5. + 2.7) * side;
            for j in 0..10 {
                let z = j as f32 * 2.37 + 0.23 - x.abs() * 0.14;
                m.line(V(x - 2.4, z), V(x + 2.4, z), 0.01, 0.12, 0x82513c);
                m.line(
                    V(x - 2.4, z + 0.14),
                    V(x + 2.4, z + 0.14),
                    0.012,
                    0.05,
                    0xecac75,
                );
            }
        }
        for x in [1., 10., 21., 30.] {
            m.line(V(side * x, -1.), V(side * x, 23.), 0.021, 0.17, 0xffb74f);
        }
    }
    for i in 0..9 {
        m.bx(
            [0., (i as f32) * 0.73, 25. + i as f32 * 1.5],
            [62., 0.6, 1.49],
            0xa66143,
        );
    }
    // Performance deck with a backlit mountain mural, truss and line arrays.
    m.bx([0., 0.57, -18.], [20., 1.14, 9.6], 0x302633);
    for j in -9..=9 {
        m.bx([j as f32, 1.16, -18.], [0.96, 0.04, 9.5], 0x524054);
    }
    m.bx([0., 4.86, -23.45], [20.8, 9.72, 0.78], 0x231c37);
    for j in 0..14 {
        m.bx(
            [0., 2.35 + j as f32 * 0.48, -23.],
            [16., 0.49, 0.15],
            0xfd8044 - j * 0x090300,
        );
    }
    for j in 0..36 {
        let p = |i| {
            let v = V(2.46, 0.).rot(i as f32 * std::f32::consts::TAU / 36.);
            [v.0, 5.1 + v.1, -22.84]
        };
        m.tri([0., 5.1, -22.84], p(j), p(j + 1), 0xffdd84, 1.);
    }
    for i in -3..=3 {
        let x = i as f32 * 2.33;
        m.tri(
            [x - 3., 2., -22.78],
            [x + 3., 2., -22.78],
            [x, 4.3 + (x * 2.).sin() * 1.1, -22.78],
            0x582a54,
            1.,
        );
    }
    m.bx([0., 4.7, -22.62], [15.9, 2.35, 0.16], 0x301934);
    sign(m, -22.52, 4.7, "RED ROCKS", 0.226, 0xffcf7c);
    for side in [-1., 1.] {
        for x in [8.6, 9.8] {
            m.bx([x * side, 5., -22.36], [0.25, 10., 0.26], DARK);
        }
        for i in 0..8 {
            m.bx(
                [side * 9.23, i as f32 + 2., -22.19],
                [1.48, 0.75, 0.9],
                0x101623,
            );
            m.bx(
                [side * 9.23, i as f32 + 1.77, -21.71],
                [1.25, 0.04, 0.05],
                0xc08adf,
            );
        }
    }
    m.bx([0., 9.61, -22.55], [21., 0.55, 1.3], DARK);
    for i in -7..=7 {
        let x = i as f32 * 1.08;
        let k = if i % 2 == 0 { 0xffb038 } else { 0xff467d };
        m.bx([x, 9.14, -21.97], [0.54, 0.58, 0.66], 0x141326);
        m.bx([x, 9.14, -21.61], [0.42, 0.4, 0.09], k);
        m.drum(V(x, -13.61), 1.19, 0.08, 0.12, k, 8);
    }
}

fn park_cover(m: &mut Mesh, p: V, r: V, k: u8) {
    if k == 15 {
        let color = if p.1 < 0. { 0x1684ae } else { 0xde5241 };
        for x in [-1.86, 1.86] {
            for z in [-1.34, 1.34] {
                m.bx(pt(p + V(x, z), 1.22), [0.1, 2.44, 0.1], CREAM);
            }
        }
        m.bx(pt(p, 0.7), [4., 1.4, 3.], 0x3b605a);
        m.bx(pt(p, 2.33), [4.25, 0.33, 3.24], color);
        for i in 0..4 {
            let a = |j| {
                pt(
                    p + V(
                        if j % 4 < 2 { -2.13 } else { 2.13 },
                        if (1..=2).contains(&(j % 4)) {
                            1.62
                        } else {
                            -1.62
                        },
                    ),
                    2.49,
                )
            };
            m.tri(a(i), a(i + 1), pt(p, 3.15), color, 0.72 + 0.12 * i as f32);
        }
    } else if k == 16 {
        for x in [-1., 1.] {
            m.bx(pt(p + V(x, 0.), 0.56), [0.19, 1.12, 1.22], DARK);
        }
        for z in [-0.69, 0.69] {
            m.bx(pt(p + V(0., z), 0.64), [r.0 * 2., 0.16, 0.33], 0xbb7244);
        }
        for z in [-0.34, 0., 0.34] {
            m.bx(pt(p + V(0., z), 1.21), [r.0 * 2., 0.22, 0.31], 0xe89452);
        }
    } else {
        m.bx(pt(p, 0.58), [2., 1.16, 2.], 0x1e6991);
        m.bx(pt(p, 1.29), [2.07, 0.29, 2.07], CREAM);
        m.bx(pt(p + V(0., 1.04), 0.88), [0.68, 0.12, 0.09], DARK);
    }
}
fn meadow(m: &mut Mesh) {
    for j in -11..12 {
        let x = j as f32 * 3.;
        if j % 2 == 0 {
            m.line(V(x, -23.), V(x, 23.), 0., 3., 0x81b457);
        }
    }
    for i in 0..1800 {
        let p = V(
            (i * 3911 % 6701) as f32 / 100. - 33.5,
            (i * 2203 % 4507) as f32 / 100. - 22.5,
        );
        m.line(
            p,
            p + V(0.12, 0.02),
            0.009,
            0.041,
            if i % 4 == 0 { 0xadcd62 } else { 0x629740 },
        );
    }
    for side in [-1., 1.] {
        for j in 0..40 {
            let v = |i| V(32. * side, 0.).rot(i as f32 * std::f32::consts::PI / 40.);
            let a = |i| V(v(i).0, v(i).1 * 0.69);
            m.line(a(j), a(j + 1), 0.012, 2.34, 0xddb983);
        }
        for i in -6..=6 {
            let q = V(i as f32 * 6., side * (28. + (i as f32).sin() * 1.3));
            for p in [q, V(q.1 * 1.41, q.0)] {
                m.shadow(p, 3.8, 3., 6.);
                m.drum(p, 0., 3.3, 0.34, 0x684329, 8);
                for j in 0..5 {
                    let a = V(1.35, 0.).rot(j as f32 * 2.4);
                    m.drum(
                        p + a,
                        2.12 + j as f32 * 0.46,
                        2.24,
                        1.92,
                        [0x1f633d, 0x387f46, 0x508938, 0x549941, 0x75ac42][j],
                        8,
                    );
                }
            }
        }
        // Thin nets, like court lines, are non-solid.
        let z = side * 6.;
        for x in [-5., 5.] {
            m.line(V(x, z - 4.), V(x, z + 4.), 0.03, 0.095, CREAM);
            m.drum(V(x, z), 0., 2.54, 0.075, 0xffbc22, 6);
        }
        for dz in [-4., 4.] {
            m.line(V(-5., z + dz), V(5., z + dz), 0.03, 0.095, CREAM);
        }
        for n in 0..=4 {
            m.bx(
                [0., 1.15 + 0.31 * n as f32, z],
                [10., if n == 4 { 0.11 } else { 0.032 }, 0.04],
                if n == 4 { CREAM } else { DARK },
            );
        }
        for j in -12..=12 {
            m.bx([j as f32 * 0.4, 1.76, z], [0.024, 1.23, 0.023], DARK);
        }
        m.drum(V(3.7 * side, z + 1.), 0.03, 0.27, 0.21, 0xffd343, 10);
    }
    for x in [-5., 5.] {
        m.bx([x, 2.1, -24.], [0.45, 4.2, 0.45], 0x603e26);
    }
    m.bx([0., 2.75, -24.], [12., 3.7, 0.37], 0x67442e);
    m.bx([0., 2.78, -23.77], [11.66, 3.24, 0.11], GREEN);
    sign(m, -23.65, 3.24, "WASH PARK", 0.184, CREAM);
    sign(m, -23.65, 1.81, "THE BIG FIELD", 0.085, GOLD);
}
