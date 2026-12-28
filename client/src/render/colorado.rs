use super::denver::street_cover;
use super::*;
pub(super) const GREEN: u32 = 0x164944;
pub(super) const CREAM: u32 = 0xffedc9;
pub(super) const BRICK: u32 = 0xad5438;
pub(super) fn build(level: Level, walls: &[Cover]) -> Mesh {
    let mut m = Mesh(vec![], vec![], Finish::Scenery, vec![]);
    let ground = match level {
        Level::MeowWolf => 0x726b80,
        Level::Coors => 0xc79e80,
        Level::RedRocks => 0xac6948,
        _ => 0x77aa52,
    };
    m.bx([0., -0.2, 0.], [145., 0.39, 145.], ground);
    match level {
        Level::Coors => coors::ballpark(&mut m),
        Level::RedRocks => red_rocks::concert(&mut m),
        Level::MeowWolf => wolf::site(&mut m, walls),
        Level::WashPark => wash_park::meadow(&mut m),
        _ => unreachable!(),
    }
    covers(&mut m, walls);
    bounds(&mut m, level.reach(false));
    m
}
/// Cover that every arena shares, kinds 5 to 17.
pub(super) fn covers(m: &mut Mesh, walls: &[Cover]) {
    for &c @ Cover(p, r, k) in walls {
        if (5..=8).contains(&k) {
            street_cover(m, c);
            continue;
        }
        if k < 9 || k >= 18 {
            continue;
        }
        match k {
            9 => {
                // concrete bollards set in a ticket counter
                m.bx(pt(p, 0.76), [r.0 * 2., 1.52, r.1 * 2.], BRICK);
                m.bx(pt(p, 1.55), [r.0 * 2. + 0.12, 0.19, r.1 * 2. + 0.12], CREAM);
                m.bx(pt(p, 1.11), [r.0 * 2. + 0.04, 0.18, r.1 * 2. + 0.04], GREEN);
            }
            10 => {}
            11..=14 => rock_cover(m, p, r, k),
            _ => park_cover(m, p, r, k),
        }
    }
}
/// Team rings at both ends and the line around the arena.
pub(super) fn bounds(m: &mut Mesh, half: V) {
    for side in [-1., 1.] {
        for z in [-13., 0., 13.] {
            let team = tone(usize::from(side > 0.));
            m.ring(V(31. * side, z), 0.055, 1.6, 0.12, team, 28);
        }
    }
    border(m, half);
}
pub(super) fn border(m: &mut Mesh, r: V) {
    for side in [-1., 1.] {
        for (a, b) in [
            (V(-r.0, r.1 * side), V(r.0, r.1 * side)),
            (V(r.0 * side, -r.1), V(r.0 * side, r.1)),
        ] {
            m.line(a, b, 0.06, 0.12, CREAM);
        }
    }
}
fn rock_cover(m: &mut Mesh, p: V, r: V, k: u8) {
    let h = roof_height(k);
    if k <= 12 {
        for side in [-1., 1.] {
            red_rocks::fin(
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
