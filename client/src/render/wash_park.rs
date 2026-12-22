use super::colorado::{CREAM, GREEN};
use super::denver::sign;
use super::*;
/// Volleyball court, 10 by 8, with its net along x.
pub(super) fn court(m: &mut Mesh, q: V, ball: V) {
    // Thin nets, like court lines, are non-solid.
    let V(cx, z) = q;
    for x in [cx - 5., cx + 5.] {
        m.line(V(x, z - 4.), V(x, z + 4.), 0.03, 0.095, CREAM);
        m.drum(V(x, z), 0., 2.54, 0.075, 0xffbc22, 6);
    }
    for dz in [-4., 4.] {
        m.line(V(cx - 5., z + dz), V(cx + 5., z + dz), 0.03, 0.095, CREAM);
    }
    for n in 0..=4 {
        m.bx(
            [cx, 1.15 + 0.31 * n as f32, z],
            [10., if n == 4 { 0.11 } else { 0.032 }, 0.04],
            if n == 4 { CREAM } else { DARK },
        );
    }
    for j in -12..=12 {
        m.bx([cx + j as f32 * 0.4, 1.76, z], [0.024, 1.23, 0.023], DARK);
    }
    m.drum(ball, 0.03, 0.27, 0.21, 0xffd343, 10);
}
pub(super) fn meadow(m: &mut Mesh) {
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
                models::tree(m, p, 1.75 + 0.3 * (p.0 * 1.3 + p.1).sin());
            }
        }
        let q = V(0., side * 6.);
        court(m, q, q + V(3.7 * side, 1.));
    }
    for x in [-5., 5.] {
        m.bx([x, 2.1, -24.], [0.45, 4.2, 0.45], 0x603e26);
    }
    m.bx([0., 2.75, -24.], [12., 3.7, 0.37], 0x67442e);
    m.bx([0., 2.78, -23.77], [11.66, 3.24, 0.11], GREEN);
    sign(m, -23.65, 3.24, "WASH PARK", 0.184, CREAM);
    sign(m, -23.65, 1.81, "THE BIG FIELD", 0.085, GOLD);
}
