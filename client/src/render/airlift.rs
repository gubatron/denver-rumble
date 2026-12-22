use super::*;
pub(super) fn plane(m: &mut Mesh, p: V, f: V, t: f32) {
    let side = V(-f.1, f.0);
    // Big enough for everyone who jumps out of it.
    let k = 1.6;
    let q = |x: f32, z: f32, y: f32| pt(p + (f * x + side * z) * k, DROP_HEIGHT + y * k);
    let mut part =
        |x, z, y, l: f32, w: f32, h: f32, c| m.oriented(q(x, z, y), [l * k, h * k, w * k], c, f);
    part(0., 0., 0., 10.5, 2.1, 1.9, 0x415771);
    part(0., 0., 0.91, 9.8, 1.79, 0.36, 0x96afc1);
    part(5.5, 0., -0.04, 1., 1.75, 1.38, 0x33435c);
    part(5.16, 0., 0.57, 0.82, 1.93, 0.67, 0x102438);
    part(-5.2, 0., 0.56, 2., 1.3, 1.33, 0x415771);
    part(-5.4, 0., 1.94, 1.28, 0.29, 1.79, 0xff752c);
    part(-5.13, 0., 1.17, 1.75, 6.4, 0.23, 0xaac6d3);
    for s in [-1., 1.] {
        for j in 0..8 {
            part(
                0.7 - j as f32 * 0.19,
                s * (j as f32 + 0.72),
                0.56,
                3.1 - j as f32 * 0.17,
                1.02,
                0.41,
                if j == 7 { 0xff752c } else { 0x617c96 },
            );
        }
        for j in -4..4 {
            part(j as f32, s * 1.052, 0.12, 0.38, 0.08, 0.41, 0x172436);
        }
        for z in [2.54, 5.14] {
            part(1.25, s * z, 0., 3.1, 0.98, 1.12, 0x24354a);
            part(2.74, s * z, 0., 0.24, 1., 1.13, GOLD);
        }
    }
    for z in [-5.14, -2.54, 2.54, 5.14] {
        for i in 0..3 {
            let a = t * 36. + i as f32 * 2.094;
            let blade = |d: f32, w: f32| {
                q(
                    2.93,
                    z + d * a.cos() - w * a.sin(),
                    d * a.sin() + w * a.cos(),
                )
            };
            m.quad(
                [
                    blade(0., -0.09),
                    blade(1.24, -0.12),
                    blade(1.24, 0.12),
                    blade(0., 0.09),
                ],
                0xd6e7ed,
                1.,
            );
        }
    }
}
pub(super) fn canopy(m: &mut Mesh, a: &Player) {
    let q = a.p;
    let point = |i: i32, r: f32, h: f32| {
        pt(
            q + V(r, 0.).rot(i as f32 * std::f32::consts::TAU / 12.),
            a.height + h,
        )
    };
    for i in 0..12 {
        let c = if i % 3 == 0 { 0xffeece } else { TEAM[a.team] };
        m.tri(
            pt(q, a.height + 5.82),
            point(i, 1.85, 5.37),
            point(i + 1, 1.85, 5.37),
            c,
            1.,
        );
        m.quad(
            [
                point(i, 1.85, 5.37),
                point(i + 1, 1.85, 5.37),
                point(i + 1, 2.62, 4.51),
                point(i, 2.62, 4.51),
            ],
            c,
            0.82,
        );
        if i % 2 == 0 {
            m.quad(
                [
                    point(i, 2.56, 4.51),
                    point(i, 2.68, 4.51),
                    point(i, 0.41, 1.15),
                    point(i, 0.34, 1.15),
                ],
                IVORY,
                1.,
            );
        }
    }
}
const IVORY: u32 = 0xf9f6e4;
