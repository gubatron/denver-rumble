use super::*;
const GLASS: u32 = 0x214255;
/// Tinted bus glass. Nobody has the lights on.
const TINT: u32 = 0x14202b;
const IVORY: u32 = 0xffebcc;
const RED: u32 = 0xe2383a;
pub(super) fn build(layout: &[Cover]) -> Mesh {
    let mut m = Mesh(vec![], vec![], Finish::Scenery, vec![]);
    m.bx([0., -0.21, 0.], [118., 0.4, 118.], 0xc2a899);
    // Granite diamonds follow the transit axis. A crosswalk joins the two plazas.
    for i in -7..=7 {
        let x = i as f32 * 2.;
        for j in -13..=13 {
            let z = j as f32 * 2.;
            let c = if i % 3 == 0 {
                0x826e6c
            } else if (i + j) % 2 == 0 {
                0xe9d4bb
            } else {
                0xac9083
            };
            m.quad(
                [
                    [x - 0.97, 0., z],
                    [x, 0., z + 0.97],
                    [x + 0.97, 0., z],
                    [x, 0., z - 0.97],
                ],
                c,
                1.,
            );
        }
    }
    m.bx([0., 0., 0.], [80., 0.025, 7.7], 0x56505a);
    m.bx([0., 0.012, 0.], [8.8, 0.018, 100.], 0x8a8488);
    for side in [-1., 1.] {
        for i in -4..=4 {
            m.bx(
                [side * 5.5, 0.021, i as f32 * 0.83],
                [2., 0.01, 0.44],
                IVORY,
            );
            m.bx(
                [i as f32 * 0.94, 0.027, side * 3.48],
                [0.55, 0.01, 1.47],
                IVORY,
            );
        }
        for x in [0.09, 4.26] {
            m.line(
                V(x * side, -35.),
                V(x * side, 35.),
                0.035,
                0.077,
                if x < 1. { GOLD } else { IVORY },
            );
        }
        for x in [-10., 0., 10.] {
            m.ring(
                V(x, side * 19.3),
                0.055,
                1.46,
                0.12,
                TEAM[usize::from(side > 0.)],
                24,
            );
        }
        m.line(
            V(-15., 23. * side),
            V(15., 23. * side),
            0.043,
            0.16,
            TEAM[usize::from(side > 0.)],
        );
    }
    for &c @ Cover(p, r, k) in layout {
        match k {
            20 => shuttle(&mut m, p),
            21 => shops(&mut m, p, r),
            _ => denver::street_cover(&mut m, c),
        }
    }
    m
}
pub(super) fn shuttle(m: &mut Mesh, p: V) {
    let mut b = |y, w, h, l, c| m.bx(pt(p, y), [w, h, l], c);
    b(0.7, 2.56, 0.94, 8.57, IVORY);
    b(1.13, 2.58, 0.27, 8.59, RED);
    b(1.95, 2.57, 1.38, 8.59, TINT);
    b(2.74, 2.6, 0.24, 8.6, RED);
    b(2.92, 2.53, 0.12, 8.54, IVORY);
    b(3.04, 1.74, 0.12, 3.72, 0x99aebb);
    for s in [-1., 1.] {
        for i in -3..=3 {
            m.bx(
                pt(p + V(s * 1.29, i as f32), 1.93),
                [0.06, 1.39, 0.105],
                DARK,
            );
        }
        for z in [-2.8, 2.8] {
            m.bx(pt(p + V(s * 1.25, z), 0.46), [0.25, 0.89, 0.96], DARK);
            m.bx(pt(p + V(s * 1.39, z), 0.46), [0.065, 0.44, 0.49], 0x94a0b1);
        }
        m.bx(
            pt(p + V(s * 0.86, -4.31 * p.1.signum()), 0.78),
            [0.58, 0.27, 0.085],
            0xfff59b,
        );
        m.drum(p + V(0., s * 1.), 3.11, 0.08, 0.53, GLASS, 10);
    }
}
fn shops(m: &mut Mesh, p: V, r: V) {
    let side = p.0.signum();
    let x = p.0 - side * r.0;
    m.bx(pt(p, 0.4), [2. * r.0, 0.8, 2. * r.1], DARK);
    let first = m.0.len();
    let n = if p.1 == 0. { 1 } else { 3 };
    let d = r.1 * 2. / n as f32;
    for i in 0..n {
        let z = p.1 - r.1 + (i as f32 + 0.5) * d;
        let brick = [0xa85440, 0xdac195, 0x896062][i];
        let awning = [0x057e80, RED, 0xf9a124][i];
        let h = 9. + i as f32;
        m.bx([p.0, h / 2., z], [2. * r.0, h, d], brick);
        m.bx([p.0, h, z], [2. * r.0, 0.18, d], 0x807a78);
        for y in [2., 5.9, 8.] {
            for j in -1..=1 {
                let q = z + j as f32 * d * 0.29;
                m.bx(
                    [x - side * 0.05, y, q],
                    [0.16, if y < 3. { 3. } else { 1.35 }, d * 0.245],
                    GLASS,
                );
                m.bx(
                    [x - side * 0.16, y - 0.72, q],
                    [0.22, 0.12, d * 0.26],
                    IVORY,
                );
            }
        }
        for j in -5..=5 {
            m.bx(
                [x - side * 0.5, 3.57, z + j as f32 * d / 12.],
                [1.13, 0.37, d / 12.],
                if j % 2 == 0 { awning } else { IVORY },
            );
        }
        if side > 0. {
            m.bx([x - 0.14, 4.42, z], [0.27, 1.29, d * 0.98], DARK);
            let start = m.0.len();
            denver::sign(
                m,
                0.,
                4.42,
                if n == 1 {
                    "16TH ST MALL"
                } else {
                    ["CAFE", "BOOKS", "DENVER"][i]
                },
                if n == 1 { 0.102 } else { 0.11 },
                0xffec87,
            );
            for v in m.0[start..].chunks_exact_mut(6) {
                v[2] = z + v[0];
                v[0] = x - 0.29;
            }
        }
    }
    wolf::cutaway(m, first);
}
