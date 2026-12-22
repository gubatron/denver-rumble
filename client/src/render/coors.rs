use super::colorado::{BRICK, CREAM, GREEN};
use super::denver::sign;
use super::*;
pub(super) fn ballpark(m: &mut Mesh) {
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
        pavilion(m, V(17. * side, -20.), side, 6);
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
    home_plate(m);
}
/// Brick wing with a steel gate in every bay. `side` is the way it runs from the middle.
pub(super) fn pavilion(m: &mut Mesh, q: V, side: f32, bays: i32) {
    let wide = bays as f32 * 3.;
    // Gate D brick pavilions, arched steel windows and ticket gates.
    m.bx([q.0, 2.73, q.1], [wide, 5.46, 6.], BRICK);
    for y in [0.45, 3.8, 5.45] {
        m.bx([q.0, y, q.1], [wide + 0.1, 0.25, 6.18], CREAM);
    }
    for j in 0..bays {
        let x = q.0 + side * (j as f32 * 3. - wide / 2. + 1.5);
        m.bx([x, 1.66, q.1 + 3.04], [2.14, 3.32, 0.18], GREEN);
        m.bx([x, 4.58, q.1 + 3.05], [2.12, 0.96, 0.22], 0x273846);
        for n in -3..=3 {
            m.bx(
                [x + n as f32 * 0.29, 1.55, q.1 + 3.19],
                [0.055, 3., 0.07],
                0x8daaa3,
            );
        }
        m.bx([x, 3.42, q.1 + 3.48], [2.5, 0.23, 1.13], 0x493469);
        m.bx([x, 6.35, q.1 + 3.], [0.12, 2.1, 0.12], DARK);
        m.bx(
            [x + 0.52, 7.05, q.1 + 3.],
            [1., 0.63, 0.06],
            if j % 2 == 0 { 0x7044a6 } else { CREAM },
        );
    }
}
/// The home plate entrance, with its clock. Its front stands at z = -15.
pub(super) fn home_plate(m: &mut Mesh) {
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
