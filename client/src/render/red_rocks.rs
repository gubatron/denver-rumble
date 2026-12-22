use super::denver::sign;
use super::*;
// Layered, tilted sandstone fins around the amphitheatre.
pub(super) fn fin(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, lean: f32) {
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
pub(super) fn concert(m: &mut Mesh) {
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
    stage(m);
}
/// Performance deck with a backlit mountain mural, truss and line arrays.
pub(super) fn stage(m: &mut Mesh) {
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
