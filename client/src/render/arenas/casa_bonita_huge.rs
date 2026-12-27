use super::casa_bonita::X;
use super::casa_bonita::*;
use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
/// The restaurant is a third larger here, and the shopping center, a stretch of
/// Colfax and the light rail fill the ground around it.
pub(super) const SCENE: Scene = Scene {
    focus: V(-10.9, -28.4),
    reach: 45.,
    signs: &[
        (-6., -13., 6.5, 13., 0xff8fa8),
        (6., -13., 6.5, 13., 0xff8fa8),
        (0., -12.4, 17.5, 13., 0xffb868),
        (0., 1.4, 3.6, 10., 0x70d0ff),
        (1.2, -40.6, 4., 12., 0x48d8f0),
        (-24.6, -43.6, 3., 10., 0xff8a30),
        (24.6, -43.6, 3., 10., 0xff8a30),
        (-19., 11.3, 6.5, 14., 0xffcf98),
        (19., 11.3, 6.5, 14., 0xffcf98),
        (-46.9, -9.5, 6.5, 14., 0xffcf98),
        (46.9, -9.5, 6.5, 14., 0xffcf98),
        (-68., -9.5, 6.5, 14., 0xffcf98),
        (68., -9.5, 6.5, 14., 0xffcf98),
        (-41., 6.6, 6.5, 14., 0xffcf98),
        (41., 6.6, 6.5, 14., 0xffcf98),
        (-62., 6.6, 6.5, 14., 0xffcf98),
        (62., 6.6, 6.5, 14., 0xffcf98),
        (-27., 40.6, 3., 13., 0xff5a94),
        (27., 40.6, 3., 13., 0x40e0d8),
        (-53., 40., 3.6, 11., 0xffb060),
        (53., 40., 3.6, 11., 0xffe0a0),
        (-43., -39.5, 4., 13., 0xffa850),
        (-61., -39.5, 4., 13., 0xffa850),
        (43., -39.5, 4., 13., 0xc080ff),
        (61., -39.5, 4., 13., 0x50d0ff),
    ],
    build,
    live,
};
const PAINT_LINE: u32 = 0xe8e4d6;
/// Where the restaurant, the fountain and the cliff go, and their scale.
const HOUSE: (f32, V) = (1.3, V(0., 7.2));
const BOWLS: (f32, V) = (1.4, V(0., 10.84));
const CLIFF: (f32, V) = (1.36, V(28.56, -19.74));
fn build(m: &mut Mesh, layout: &[Cover]) {
    plaza(m);
    lots(m);
    street(m);
    south(m);
    north(m);
    beyond(m);
    let start = m.0.len();
    place(m, HOUSE.0, 0., HOUSE.1, |m| {
        restaurant(m);
        tower(m);
        queue(m);
        palm(m, V(4.6, -17.), 0., 5.2);
        for s in [-1., 1.] {
            palm(m, V(s * 15.6, -17.6), 0., 6.6);
        }
    });
    // The roof, the dome and the rear wall fade for players in the alley behind.
    // The facade stays whole for those in front.
    for v in m.0[start..].chunks_exact_mut(18) {
        if (0..3).all(|i| v[i * 6 + 1] > 9.) || (0..3).all(|i| v[i * 6 + 2] < -28.5) {
            for i in 0..3 {
                v[i * 6 + 4] += 4.;
            }
        }
    }
    place(m, BOWLS.0, 0., BOWLS.1, fountain);
    place(m, CLIFF.0, 0., CLIFF.1, |m| {
        cliff(m, V(-21., -21.), 6.4, 4.4);
        pool(m, V(-21., -17.2), 6.4, 3.2);
    });
    for &c in layout {
        cover(m, c);
    }
}
/// Cover that only the huge arena has. The rest is shared with the small one.
fn cover(m: &mut Mesh, c: Cover) {
    let Cover(p, r, k) = c;
    let left = p.0 < 0.;
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let n = p.0.abs() as usize;
    match k {
        28..=30 => {}
        23 | 26 if p.0 == 0. && p.1 > -44. && p.1 != -31.9 => {}
        26 if p.0 == 0. => {
            let start = m.0.len();
            kitchens(m, p, w, d);
            wolf::cutaway(m, start);
        }
        26 if p.1 > 0. => corner(m, p, w, d, left),
        26 => {
            let (name, colors) = match (n, left) {
                (34, true) => ("PANADERIA", [0xd8b48c, 0x2f7f86]),
                (52, true) => ("THRIFT", [0xc9c1ae, 0x8e2f3c]),
                (_, true) => ("BINGO", [0xb49172, 0x3a5f9a]),
                (34, _) => ("PINATAS", [0xd8b48c, 0x3f7a4a]),
                (52, _) => ("RECORDS", [0xe0d2b8, 0xb8582c]),
                _ => ("LAUNDRY", [0xad5438, 0x5a3f86]),
            };
            shop(m, n, [p.0, 4.5, p.1 + r.1], [w, d], colors, name);
        }
        27 => cave(m, p, w, d, if left { "BLACK BART'S" } else { "LOST GOLD" }),
        25 if w == 20. => train(m, p, w, d),
        25 if w == 18. => rooms(m, p, w, d, left),
        25 if d == 10. => wing(m, p, w, d, left),
        25 if w == 5. && left => stall(m, p, w, d),
        25 if w == 5. => container(m, p, w, d),
        25 if p.0 == 0. && p.1 > 20. => rapid(m, p, w, d),
        24 if w == 11. => arts_sign(m, p, w, d),
        24 if w == 6. => shelter(m, p, w, d),
        23 if d > 5. => {
            let k = [0x7a2fb0, 0x118a7a, 0xc8283c, 0x1f5fc0, 0xe0782a, 0x2f9a4c][n / 5 % 6];
            let turn = if n % 2 == 0 { PI / 2. } else { -PI / 2. };
            place(m, 1., turn, p, |m| {
                if left {
                    lowrider(m, V(0., 0.), k);
                } else {
                    pickup(m, k, n);
                }
            });
        }
        23 if w == 3. && p.1 < 0. => dumpster(m, p, w, d),
        23 if w == 3. && left => tires(m, p, w, d),
        23 if w == 3. => pump(m, p, w, d),
        _ => object(m, c),
    }
}
/// Everything underfoot in front of the restaurant.
fn plaza(m: &mut Mesh) {
    slab(m, 0., -7.4, 57., 21.6, 0.006, 0xc6a88a);
    for i in 0..=57 {
        slab(m, i as f32 - 28.5, -7.4, 0.035, 21.6, 0.013, 0x8d7260);
    }
    for i in 0..22 {
        slab(m, 0., i as f32 - 18., 57., 0.035, 0.02, 0x8d7260);
    }
    for x in [-18., -9.4, 9.4, 18.] {
        slab(m, x, -6., 0.55, 18., 0.027, CREAM);
    }
    slab(m, 0., 3.3, 57., 0.35, 0.034, 0xd8cdbb);
    slab(m, 0., 3.65, 57., 0.24, 0.028, 0xe8b52e);
    let c = V(0., -4.);
    m.drum(c, 0.03, 0.006, 6.9, CREAM, 48);
    for i in 0..20 {
        let d = X.rot(i as f32 * TAU / 20.);
        let k = [0x1d5fae, 0xd9483b, TEAL, 0xffc53d][i % 4];
        m.quad(
            [
                pt(c + d * 4., 0.044),
                pt(c + d.rot(0.15) * 5.5, 0.044),
                pt(c + d * 6.7, 0.044),
                pt(c + d.rot(-0.15) * 5.5, 0.044),
            ],
            k,
            1.,
        );
    }
    m.ring(c, 0.051, 6.8, 0.14, 0x1d5fae, 48);
    slab(m, 0., -12.9, 3., 4., 0.045, 0xa81e35);
    for s in [-1., 1.] {
        slab(m, s * 1.4, -12.9, 0.12, 4., 0.0515, GILT);
        for i in 0..7 {
            slab(
                m,
                s * (0.4 + i as f32 * 0.8),
                4.9,
                0.42,
                2.,
                0.012,
                PAINT_LINE,
            );
        }
        bunting(m, [s * 25.2, 6.2, -5.], [s * 8.2, 5., 1.8]);
        bunting(m, [s * 25.2, 6.2, -5.], [s * 17.4, 5.4, -14.8]);
        for (x, z, h) in [(27.6, -13., 7.), (30., 0.6, 6.), (24.6, -18.2, 7.6)] {
            palm(m, V(s * x, z), 0., h);
            m.ring(V(s * x, z), 0.04, 0.55, 0.16, CREAM, 14);
        }
    }
    scraps(m, V(-28., -17.), V(56., 20.), 140);
}
/// Scraps of bunting left over from every birthday.
fn scraps(m: &mut Mesh, at: V, span: V, count: usize) {
    for i in 0..count {
        let n = i as f32 + at.0;
        let q = at + V(dice(n + 3.) * span.0, dice(n + 70.) * span.1);
        let d = X.rot(n) * 0.13;
        let u = V(-d.1, d.0);
        let k = [0xe8407a, 0x2fa3c4, 0xffc53d, 0x6fae3c][i % 4];
        m.quad([d, u, d * -1., u * -1.].map(|d| pt(q + d, 0.054)), k, 1.);
    }
}
/// Two rows of bays, nose to nose about `z`, from `x` on in steps of 2.7.
fn bays(m: &mut Mesh, x: f32, z: f32, count: usize, deep: f32) {
    let s = x.signum();
    let w = count as f32 * 2.7;
    for i in 0..=count {
        slab(
            m,
            x + s * i as f32 * 2.7,
            z,
            0.12,
            deep * 2.,
            0.012,
            PAINT_LINE,
        );
    }
    slab(m, x + s * w / 2., z, w, 0.12, 0.019, PAINT_LINE);
    for i in 0..count {
        let q = x + s * (i as f32 + 0.5) * 2.7;
        for d in [-0.35, 0.35] {
            m.bx([q, 0.06, z + d], [1.7, 0.12, 0.2], 0xb9b2a6);
        }
    }
    for end in [-1.35, w + 1.35] {
        for row in [-1., 1.] {
            place(
                m,
                0.68,
                0.,
                V(x + s * end, z + row * deep * 0.48 - 2.1),
                |m| {
                    gravel(m, V(0., 3.1));
                },
            );
        }
    }
}
fn arrow(m: &mut Mesh, x: f32, z: f32, f: f32) {
    slab(m, x, z, 1.6, 0.2, 0.015, PAINT_LINE);
    m.tri(
        [x + f * 1.5, 0.015, z],
        [x + f * 0.7, 0.015, z - 0.5],
        [x + f * 0.7, 0.015, z + 0.5],
        PAINT_LINE,
        1.,
    );
}
fn lots(m: &mut Mesh) {
    wear(m, 150, V(-76., 4.), V(152., 28.));
    for s in [-1., 1.] {
        wear(m, 45, V(if s < 0. { -76. } else { 30. }, -19.), V(46., 23.));
        bays(m, s * 9.6, 11.3, 6, 4.9);
        bays(m, s * 30.7, -9.5, 16, 4.9);
        bays(m, s * 33.4, 6.7, 15, 5.4);
        for (x, z) in [
            (19.05, 11.3),
            (46.9, -9.5),
            (68.5, -9.5),
            (41.5, 6.7),
            (62.95, 6.7),
        ] {
            lamp_post(m, V(s * x, z));
        }
        // Accessible bays by the plaza.
        let q = V(s * 13.65, 8.6);
        slab(m, q.0, q.1, 2.2, 2.6, 0.024, 0x2464a8);
        m.ring(q + V(-0.1, 0.35), 0.032, 0.55, 0.13, CREAM, 18);
        slab(m, q.0 - 0.2, q.1 - 0.35, 0.16, 1., 0.039, CREAM);
        slab(m, q.0 + 0.15, q.1 + 0.05, 0.7, 0.14, 0.039, CREAM);
        for (x, z, f) in [
            (31., -1.6, 1.),
            (55.4, -2.6, -1.),
            (70., -0.8, 1.),
            (45., 15.6, 1.),
            (65., 16., -1.),
            (26., 16.8, -1.),
            (34., -16., 1.),
            (58., -16., -1.),
        ] {
            arrow(m, s * x, z, s * f);
        }
        // A walk along the storefronts.
        slab(m, s * 51., -19.6, 50., 3.8, 0.0095, 0xc4bbac);
        for i in 0..=25 {
            slab(
                m,
                s * (26. + i as f32 * 2.),
                -19.6,
                0.05,
                3.8,
                0.0155,
                0x8f877c,
            );
        }
        for (x, z) in [(68.4, 12.2), (68.4, 15.), (74.6, 15.4), (30.4, 9.6)] {
            cone(m, V(s * x, z));
        }
        for (x, z) in [
            (29.4, 14.8),
            (47.6, 12.8),
            (73.4, 0.4),
            (54., -4.2),
            (29., -15.4),
            (24.6, 5.8),
        ] {
            m.rigid([s * x, 0., z], |m| cart(m, V(s * x, z), 0x93aabe));
        }
        for (x, z, w, d) in [
            (36., 11., 5., 3.),
            (60., -5., 7., 2.4),
            (48., 14.6, 4., 3.),
            (72., -14., 4., 5.),
            (24., 14., 3., 3.),
        ] {
            slab(m, s * x, z, w, d, 0.0025, 0x454853);
        }
    }
    // West: cruise night, with a checkered finish. East: a school's chalk games.
    for i in 0..14 {
        for j in 0..3 {
            let k = if (i + j) % 2 == 0 { 0x1c1c22 } else { CREAM };
            slab(
                m,
                -30.6 + j as f32 * 0.6,
                -3.9 + i as f32 * 0.6,
                0.6,
                0.6,
                0.0125,
                k,
            );
        }
    }
    for i in 0..8 {
        let q = V(
            30.4 + f32::from(u8::from(i % 3 == 2)) * 0.5,
            -3.6 + i as f32 * 0.75,
        );
        let k = [0xf28ab0, 0x8ad0f0, 0xffd860][i % 3];
        slab(m, q.0, q.1, 0.68, 0.68, 0.0125, k);
        if i % 3 == 2 {
            slab(m, q.0 - 1., q.1, 0.68, 0.68, 0.0125, k);
        }
    }
}
/// West Colfax, four lanes and a turn lane.
fn street(m: &mut Mesh) {
    pylon(m, V(38.4, 20.1));
    for z in [20.3, 32.2] {
        slab(m, 0., z, 230., 1.9, 0.008, 0xc4bbac);
        for i in -57..=57 {
            slab(m, i as f32 * 2., z, 0.05, 1.9, 0.015, 0x8f877c);
        }
    }
    slab(m, 0., 26.2, 230., 10., 0.0045, 0x404851);
    for z in [21.3, 31.2] {
        m.bx([0., 0., z], [230., 0.14, 0.2], 0xd8cfc0);
    }
    for z in [24.6, 27.] {
        for d in [-0.12, 0.12] {
            slab(m, 0., z + d, 230., 0.1, 0.012, 0xf0b428);
        }
    }
    for x in [-26.6, 0., 26.6, 50., -50.] {
        // Turn arrows.
        slab(m, x, 25.8, 1.6, 0.2, 0.013, PAINT_LINE);
        arrow(m, x, 25.8, if x < 0. { -1. } else { 1. });
    }
    for x in [-5.4, 5.4, -60., 60.] {
        for i in 0..11 {
            slab(m, x, 21.8 + i as f32 * 0.9, 2.6, 0.5, 0.019, PAINT_LINE);
        }
    }
    for s in [-1., 1.] {
        // Signals reach over the lanes on thin arms.
        for (x, z, f) in [(7.4, 20.8, 1.), (61.8, 32., -1.)] {
            let q = V(s * x, z);
            m.rigid(pt(q, 0.), |m| {
                rod(m, pt(q, 0.), pt(q, 5.4), 0.16, 0x4a4650);
                rod(m, pt(q, 5.2), pt(q + V(0., f * 4.), 5.4), 0.1, 0x4a4650);
                for d in [2.2, 3.8] {
                    let q = pt(q + V(0., f * d), 5.);
                    m.bx(q, [0.26, 0.8, 0.26], 0x22242a);
                    for (y, k) in [(0.24, 0xff2727), (0., 0x5a4a20), (-0.24, 0x1c4a34)] {
                        m.bx(plus(q, [-0.14, y, 0.]), [0.04, 0.17, 0.17], k);
                    }
                }
            });
        }
        bus_stop(m, V(s * 20.6, 20.2));
        bus_stop(m, V(s * 52., 32.6));
        street_sign(m, V(s * 44., 20.));
        // Hydrants, bins and newspaper boxes.
        for (i, x) in [10.4, 24.6, 34.6, 42., 56.6, 72.].into_iter().enumerate() {
            let q = V(s * x, if i % 2 == 0 { 32.8 } else { 20.6 });
            m.rigid(pt(q, 0.), |m| match i % 3 {
                0 => {
                    let shape = [
                        (0., 0.18),
                        (0.5, 0.16),
                        (0.52, 0.2),
                        (0.62, 0.17),
                        (0.74, 0.),
                    ];
                    lathe(m, q, &shape, 0xd8b02a, 10);
                }
                1 => {
                    m.bx(pt(q, 0.45), [0.4, 0.9, 0.36], 0x2464a8);
                    m.bx(pt(q + V(0., 0.19), 0.62), [0.3, 0.3, 0.03], CREAM);
                }
                _ => lathe(m, q, &[(0., 0.22), (0.75, 0.27), (0.78, 0.)], 0x3f6a50, 12),
            });
        }
    }
}
/// Single-story kitchens behind the dining rooms.
fn kitchens(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 2.3), [w, 4.6, d], ROSE);
    m.bx(pt(p, 4.55), [w + 0.2, 0.2, d + 0.2], CREAM);
    m.bx(pt(p, 4.62), [w - 0.6, 0.08, d - 0.6], 0x8d8078);
    for i in 0..6 {
        let x = i as f32 * 5.6 - 14.;
        m.rigid(pt(p + V(x, 0.), 4.6), |m| {
            m.bx(pt(p + V(x, 0.2), 5.1), [2.1, 1., 1.7], 0x99aebb);
            m.drum(p + V(x, 0.2), 5.6, 0.1, 0.6, IRON, 16);
            m.bx(pt(p + V(x + 1.7, 0.2), 4.85), [1.4, 0.4, 0.4], 0x8996aa);
            m.drum(p + V(x + 2.6, -1.), 4.6, 1.5, 0.2, 0x92a1a6, 12);
        });
    }
}
/// The two-story block on the corner: a pawn shop, or a tattoo parlor.
fn corner(m: &mut Mesh, p: V, w: f32, d: f32, left: bool) {
    let (k, trim, name) = if left {
        (0xad5438, 0xd8a820, "PAWN")
    } else {
        (0x3d5a70, 0xd8487a, "TATTOO")
    };
    shop(m, 7, [p.0, 4.5, p.1 + d / 2.], [w, d], [k, trim], name);
    // A mural covers the side that faces the street's traffic.
    let o = pt(p + V(-w / 2., 0.), 0.);
    mural(m, o, WEST, d - 0.4, 3.8, left as usize);
}
/// Bands, a sun and mountains, as painted all over the 40 West district.
fn mural(m: &mut Mesh, o: Pt, d: V, w: f32, h: f32, n: usize) {
    let sets = [
        [0x3a2a6a, 0xd8487a, 0xf08a3c, 0xffd860, 0x1f9a96],
        [0x0f5a7a, 0x2fa3c4, 0xf6e6c8, 0xe8407a, 0x3f7a44],
        [0x7a1f34, 0xe8732c, 0xffc53d, 0xfff0dc, 0x2464a8],
        [0x203a5a, 0x6a4aa0, 0xe87ab0, 0xffd0a0, 0x118a7a],
    ][n % 4];
    block(m, o, d, (0., h / 2. + 0.1, 0.02), [w, h, 0.05], sets[0]);
    let at = |u: f32, y: f32, out: f32| on(o, d, u * w, 0.1 + y * h, out);
    for i in 0..18 {
        // Rays behind a low sun.
        let v = |i: usize| V(1., 0.).rot(PI * i as f32 / 18.);
        let (a, b) = (v(i), v(i + 1));
        let r = if i % 2 == 0 { 0.47 } else { 0.3 };
        let (c, k) = (0.1, if i % 2 == 0 { sets[1] } else { sets[2] });
        m.tri(
            at(c, 0.3, 0.055),
            at((c + a.0 * r).min(0.5), 0.3 + a.1 * 0.68, 0.055),
            at((c + b.0 * r).min(0.5), 0.3 + b.1 * 0.68, 0.055),
            k,
            1.,
        );
        m.tri(
            at(c, 0.3, 0.065),
            at(c + a.0 * 0.14, 0.3 + a.1 * 0.36, 0.065),
            at(c + b.0 * 0.14, 0.3 + b.1 * 0.36, 0.065),
            sets[3],
            1.,
        );
    }
    for (x, r, y, k) in [
        (-0.3, 0.2, 0.62, sets[4]),
        (0.02, 0.24, 0.5, sets[1]),
        (0.32, 0.18, 0.56, sets[4]),
    ] {
        m.tri(
            at(x - r, 0., 0.075),
            at(x + r, 0., 0.075),
            at(x, y, 0.075),
            k,
            1.,
        );
        m.tri(
            at(x - r * 0.3, y * 0.7, 0.082),
            at(x + r * 0.3, y * 0.7, 0.082),
            at(x, y, 0.082),
            CREAM,
            1.,
        );
    }
}
/// Motel rooms, or the long side of a chrome diner.
fn rooms(m: &mut Mesh, p: V, w: f32, d: f32, motel: bool) {
    let o = pt(p + V(0., d / 2.), 0.);
    if motel {
        m.bx(pt(p, 1.5), [w, 3., d], 0x7fc4bc);
        roof(m, p, w, d, 0xf0e2c8);
        for i in 0..6 {
            let u = i as f32 * 2.9 - 7.25;
            let k = [0xe8407a, 0xffc53d, 0xf07a2c][i % 3];
            block(m, o, X, (u - 0.6, 1.1, 0.03), [0.85, 2.1, 0.1], k);
            block(
                m,
                o,
                X,
                (u + 0.55, 1.4, 0.03),
                [1.1, 1.1, 0.1],
                if i % 3 == 1 { 0x273846 } else { WARM },
            );
            block(m, o, X, (u + 0.55, 0.65, 0.25), [1.1, 0.5, 0.4], 0x99aebb);
            block(m, o, X, (u - 0.6, 2.35, 0.1), [0.2, 0.2, 0.2], 0xfff6ba);
            // A metal chair outside every door.
            let q = p + V(u - 1.35, d / 2. + 0.5);
            m.rigid(pt(q, 0.), |m| {
                m.bx(pt(q, 0.35), [0.5, 0.08, 0.45], k);
                m.bx(pt(q + V(0., -0.22), 0.65), [0.5, 0.55, 0.07], k);
                m.bx(pt(q, 0.17), [0.4, 0.32, 0.06], 0x92a1a6);
            });
        }
        return;
    }
    gloss(m, |m| {
        m.bx(pt(p, 1.45), [w, 2.9, d], 0xdfe6e8);
        for y in [0.5, 0.75, 2.45] {
            m.bx(pt(p, y), [w + 0.08, 0.13, d + 0.08], 0xd8283c);
        }
    });
    roof(m, p, w, d, 0xc8283c);
    for i in 0..9 {
        block(
            m,
            o,
            X,
            (i as f32 * 1.9 - 7.6, 1.6, 0.03),
            [1.6, 1.2, 0.1],
            WARM,
        );
        block(
            m,
            o,
            X,
            (i as f32 * 1.9 - 7.6, 1.2, 0.09),
            [0.06, 0.5, 0.04],
            0x8a2f2a,
        );
    }
    block(m, o, X, (0., 1.15, 0.1), [2., 2.3, 0.14], 0x273846);
}
/// Flat roof at 3.2 with a lit edge.
fn roof(m: &mut Mesh, p: V, w: f32, d: f32, k: u32) {
    m.bx(pt(p, 3.05), [w + 0.5, 0.3, d + 0.5], k);
    m.bx(pt(p, 3.17), [w - 0.2, 0.08, d - 0.2], 0x8d8078);
    for i in 0..(w.max(d) / 4.) as usize {
        let u = i as f32 * 4. - w.max(d) / 2. + 2.;
        let q = p + if w > d { V(u, 0.) } else { V(0., u) };
        m.rigid(pt(q, 3.2), |m| m.bx(pt(q, 3.4), [1.2, 0.4, 1.], 0x92a1a6));
    }
}
/// The short leg of the court, seen from inside it.
fn wing(m: &mut Mesh, p: V, w: f32, d: f32, motel: bool) {
    let o = pt(p + V(-w / 2., 0.), 0.);
    let k = if motel { 0x7fc4bc } else { 0xdfe6e8 };
    m.bx(pt(p, 1.5), [w, 3., d], k);
    roof(m, p, w, d, if motel { 0xf0e2c8 } else { 0xc8283c });
    for i in 0..3 {
        let u = i as f32 * 3.1 - 3.1;
        block(
            m,
            o,
            WEST,
            (u - 0.6, 1.1, 0.03),
            [0.85, 2.1, 0.1],
            if motel { 0xe8407a } else { 0x273846 },
        );
        block(m, o, WEST, (u + 0.6, 1.4, 0.03), [1.1, 1.1, 0.1], WARM);
    }
    let o = pt(p + V(0., d / 2.), 0.);
    if motel {
        block(m, o, X, (0., 1.5, 0.03), [2.8, 1.6, 0.1], WARM);
        m.rigid(plus(o, [0., 2.6, 0.1]), |m| {
            lettering(m, plus(o, [0., 2.6, 0.1]), X, "OFFICE", 0.05, 0xffce36)
        });
    } else {
        mural(m, o, X, w - 0.4, 2.6, 2);
    }
}
/// A sheet of letters taller than a soldier, for the 40 West Arts District.
fn arts_sign(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 0.15), [w, 0.3, d], 0xb9b2a6);
    m.bx(pt(p, 1.35), [w - 0.1, 2.1, d - 0.5], 0x3a2a6a);
    m.bx(pt(p, 2.35), [w, 0.12, d - 0.3], 0xffc53d);
    let o = pt(p + V(0., d / 2. - 0.25), 0.);
    for (i, c) in ["4", "0", "W", "E", "S", "T"].into_iter().enumerate() {
        let k = [0xff467d, 0xffb038, 0xffce36, 0x23efdf, 0x2595ff, 0xc08adf][i];
        let u = i as f32 * 1.55 - 4.5 + if i > 1 { 1.1 } else { 0. };
        lettering(m, plus(o, [u + 0.2, 1.3, 0.05]), X, c, 0.2, k);
    }
}
fn shelter(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 0.12), [w, 0.24, d], 0xb9b2a6);
    m.bx(
        pt(p + V(0., -d / 2. + 0.1), 1.25),
        [w - 0.2, 2., 0.1],
        0x2a5a70,
    );
    m.bx(pt(p, 0.62), [w - 1., 0.8, d - 0.5], 0xbb8851);
    for x in [-1., 1.] {
        m.bx(
            pt(p + V(x * (w / 2. - 0.2), 0.), 1.2),
            [0.16, 2.2, 0.8],
            0x4a4650,
        );
    }
    m.bx(pt(p, 2.33), [w, 0.14, d], 0xe07b28);
    let at = pt(p + V(0., d / 2. + 0.05), 1.95);
    m.bx(plus(at, [0., 0., -0.08]), [2.4, 0.5, 0.08], 0x1d2f4a);
    lettering(m, at, X, "LAMAR", 0.05, 0xfff0c8);
}
/// A light-rail car of the W Line: white, with an orange nose and dark glass.
fn train(m: &mut Mesh, p: V, w: f32, d: f32) {
    gloss(m, |m| {
        m.bx(pt(p, 1.65), [w - 0.5, 2.6, d - 0.06], 0xf0efe8);
        m.bx(pt(p, 0.45), [w - 0.9, 0.6, d - 0.3], IRON);
        m.bx(pt(p, 3.05), [w - 0.8, 0.28, d - 0.4], 0xc9d2d8);
        for s in [-1., 1.] {
            m.bx(
                pt(p + V(s * (w / 2. - 0.3), 0.), 1.4),
                [0.6, 1.9, d - 0.2],
                0xe8732c,
            );
            m.bx(
                pt(p + V(s * (w / 2. - 0.06), 0.), 2.05),
                [0.12, 0.9, d - 0.5],
                0x273846,
            );
            for z in [-0.8, 0.8] {
                let k = if s < 0. { 0xfff6ba } else { 0xff2727 };
                m.bx(pt(p + V(s * w / 2., z), 0.95), [0.08, 0.18, 0.3], k);
            }
        }
        let o = pt(p + V(0., d / 2.), 0.);
        block(m, o, X, (0., 1.05, -0.02), [w - 0.8, 0.2, 0.06], 0xe8732c);
        for i in 0..9 {
            let u = (i as f32 - 4.) * (w - 1.6) / 9.;
            if i % 3 == 1 {
                block(m, o, X, (u, 1.5, -0.01), [1.3, 2.1, 0.07], 0xc9d2d8);
                for s in [-0.32, 0.32] {
                    block(m, o, X, (u + s, 1.7, 0.02), [0.5, 1.4, 0.07], 0x273846);
                }
            } else {
                block(
                    m,
                    o,
                    X,
                    (u, 2., 0.),
                    [1.75, 0.95, 0.07],
                    if i % 4 == 0 { WARM } else { 0x273846 },
                );
            }
        }
        // The joint in the middle.
        m.bx(pt(p, 1.7), [0.5, 2.62, d], 0x3a3a42);
    });
    for x in [-5., 4.] {
        m.bx(pt(p + V(x, 0.), 3.17), [2.6, 0.08, 1.4], 0x92a1a6);
    }
    let q = p + V(1.2, 0.);
    m.rigid(pt(q, 3.2), |m| {
        rod(m, pt(q, 3.2), pt(q + V(0.8, 0.), 3.9), 0.07, IRON);
        rod(m, pt(q + V(0.8, 0.), 3.9), pt(q, 4.7), 0.07, IRON);
        rod(
            m,
            pt(q + V(0., -0.8), 4.7),
            pt(q + V(0., 0.8), 4.7),
            0.07,
            IRON,
        );
    });
}
/// The number 16 at its stop.
fn rapid(m: &mut Mesh, p: V, w: f32, d: f32) {
    gloss(m, |m| {
        boxy(m, p, w, d, 3.2, 0xf4f3ee, 0xc8283c);
        let o = pt(p + V(0., d / 2.), 0.);
        for i in 0..7 {
            block(
                m,
                o,
                X,
                (i as f32 * 1.08 - 3.1, 2., -0.02),
                [0.94, 0.95, 0.08],
                if i == 3 { WARM } else { 0x273846 },
            );
        }
        block(m, o, X, (0., 1.25, -0.03), [w - 0.2, 0.16, 0.08], 0x1f4f9a);
    });
    m.bx(pt(p, 3.17), [2.4, 0.1, 1.5], 0x92a1a6);
    let at = pt(p + V(2.6, d / 2. + 0.05), 2.72);
    m.bx(plus(at, [0., 0., -0.06]), [2.4, 0.42, 0.06], 0x1a1c22);
    lettering(m, at, X, "16 COLFAX", 0.036, 0xffb038);
}
/// A square-body pickup in a 5.2 by 2 footprint, loaded for the weekend.
fn pickup(m: &mut Mesh, k: u32, n: usize) {
    let c = |x: f32, y: f32, z: f32| [x, y, z];
    gloss(m, |m| {
        m.bx(c(0., 0.72, 0.), [5.16, 0.6, 1.9], k);
        m.bx(c(0., 0.42, 0.), [4.8, 0.2, 1.7], IRON);
        m.bx(c(-0.35, 1.32, 0.), [1.5, 0.7, 1.7], k);
        m.bx(c(-0.35, 1.36, 0.), [1.56, 0.42, 1.5], 0x273846);
        m.bx(c(-0.35, 1.36, 0.), [1.2, 0.42, 1.74], 0x273846);
        m.bx(c(1.5, 1.05, 0.), [2.1, 0.08, 1.5], 0x2c2a30);
        for z in [-0.88, 0.88] {
            m.bx(c(1.5, 1.14, z), [2.15, 0.26, 0.14], k);
            m.bx(c(0., 0.78, z * 1.09), [5.1, 0.12, 0.03], CREAM);
        }
        m.bx(c(2.52, 1.0, 0.), [0.1, 0.54, 1.8], k);
        for x in [-2.6, 2.6] {
            m.bx(c(x, 0.52, 0.), [0.12, 0.16, 1.9], 0xe6ecef);
        }
        for z in [-0.7, 0.7] {
            m.bx(c(-2.6, 0.82, z), [0.05, 0.22, 0.3], 0xfff6ba);
            m.bx(c(2.6, 0.82, z), [0.05, 0.22, 0.16], 0xff2727);
        }
        for x in [-1.6, 1.6] {
            wheel(m, [x, 0.42, 0.97], 0.42, false);
            // The same wheel on whichever side faces the camera when turned.
            m.bx(c(x, 0.4, -0.93), [0.74, 0.74, 0.08], 0x17171b);
        }
    });
    if n % 2 == 0 {
        for (x, z) in [(0.9, -0.35), (1.6, 0.3), (2.1, -0.4)] {
            m.bx(c(x, 1.38, z), [0.6, 0.55, 0.6], 0xbb8851);
        }
    } else {
        for x in [0.9, 1.5, 2.1] {
            m.bx(c(x, 1.36, 0.), [0.5, 0.5, 1.3], 0xd8b860);
        }
    }
}
fn dumpster(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 0.85), [w, 1.4, d], 0x2f6a4c);
    for i in 0..6 {
        m.bx(
            pt(p + V(i as f32 * 0.55 - 1.38, d / 2.), 0.8),
            [0.1, 1.2, 0.1],
            0x255640,
        );
    }
    for x in [-0.75, 0.75] {
        m.bx(pt(p + V(x, 0.), 1.62), [1.45, 0.14, d + 0.1], 0x22242a);
    }
    m.bx(pt(p, 0.12), [w - 0.4, 0.2, d - 0.3], IRON);
}
/// Stacked tires, whitewalls out.
fn tires(m: &mut Mesh, p: V, w: f32, d: f32) {
    for x in [-1., 0., 1.] {
        let q = p + V(x * w / 3., 0.);
        m.bx(pt(q, 0.8), [0.8, 1.6, d - 0.3], 0x17171b);
        for i in 0..5 {
            let y = i as f32 * 0.34;
            let shape = [
                (y, 0.44),
                (y + 0.06, 0.5),
                (y + 0.26, 0.5),
                (y + 0.33, 0.42),
                (y + 0.33, 0.2),
            ];
            lathe(m, q, &shape, 0x24242a, 18);
            lathe(
                m,
                q,
                &[(y + 0.332, 0.4), (y + 0.334, 0.33)],
                if i % 2 == 0 { 0xf2efe6 } else { 0xd8283c },
                18,
            );
        }
    }
}
/// Two old pumps on an island, with glowing globes.
fn pump(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 0.12), [w, 0.24, d], 0xd8cfc0);
    m.bx(pt(p, 0.6), [w - 0.4, 0.9, 0.3], 0x92a1a6);
    for x in [-0.95, 0.95] {
        gloss(m, |m| {
            m.bx(pt(p + V(x, 0.), 0.95), [0.9, 1.46, 0.8], 0xd8283c);
            m.bx(pt(p + V(x, 0.4), 1.25), [0.62, 0.5, 0.05], CREAM);
            m.bx(pt(p + V(x, 0.42), 0.7), [0.5, 0.3, 0.05], GILT);
        });
        let q = pt(p + V(x, 0.), 1.68);
        m.rigid(q, |m| ball(m, plus(q, [0., 0.24, 0.]), 0.26, 0xfff6ba));
    }
}
/// Market stall under a striped cloth.
fn stall(m: &mut Mesh, p: V, w: f32, d: f32) {
    let n = p.0.abs() as usize;
    let k = [0xd9302e, 0x1f8a4c, 0xe8732c, 0x2464a8, 0xd8487a][n / 5 % 5];
    m.bx(pt(p + V(0., -0.2), 0.55), [w - 0.2, 1.1, d - 0.5], 0x67442e);
    m.bx(pt(p + V(0., -d / 2. + 0.12), 1.6), [w - 0.2, 2.4, 0.12], k);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (w / 2. - 0.1), z * (d / 2. - 0.1)), 1.45),
                [0.12, 2.9, 0.12],
                0x6a4e39,
            );
        }
    }
    let at = |u: f32, y: f32, z: f32| pt(p + V(u, z), y);
    for i in 0..10 {
        let (a, b) = (
            i as f32 * w / 10. - w / 2.,
            (i + 1) as f32 * w / 10. - w / 2.,
        );
        let c = if i % 2 == 0 { CREAM } else { k };
        for (y0, z0, y1, z1) in [
            (3.2, -0.5, 2.8, d / 2. + 0.1),
            (3.2, -0.5, 2.95, -d / 2.),
            (2.8, d / 2. + 0.1, 2.5, d / 2. + 0.14),
        ] {
            m.quad(
                [at(a, y0, z0), at(b, y0, z0), at(b, y1, z1), at(a, y1, z1)],
                c,
                1.,
            );
        }
    }
    // Sloping crates of fruit, chiles, flowers and pots.
    for i in 0..6 {
        let x = i as f32 * 0.78 - 1.95;
        let q = p + V(x, d / 2. - 0.45);
        m.bx(pt(q, 0.75), [0.7, 0.5, 0.8], 0xbb8851);
        let c = [0xe8782a, 0xc8202c, 0x6fae3c, 0xffd23c, 0xe8407a, 0x7a3a8c][(i + n) % 6];
        gloss(m, |m| {
            for j in 0..6 {
                let b = q + V((j % 3) as f32 * 0.2 - 0.2, (j / 3) as f32 * 0.3 - 0.15);
                m.rigid(pt(b, 1.), |m| ball(m, pt(b, 1.04), 0.13, c));
            }
        });
    }
}
/// Shipping containers turned into studios, painted on the sides we see.
fn container(m: &mut Mesh, p: V, w: f32, d: f32) {
    let n = p.0.abs() as usize;
    let k = [0x2464a8, 0xd8487a, 0x1f9a96, 0xe8a020][n / 5 % 4];
    m.bx(pt(p, 1.6), [w, 3.2, d], k);
    for i in 0..12 {
        m.bx(
            pt(p + V(i as f32 * w / 12. - w / 2. + 0.2, 0.), 3.17),
            [0.14, 0.08, d - 0.2],
            0xd9cdb8,
        );
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (w / 2. - 0.06), z * (d / 2. - 0.06)), 1.6),
                [0.2, 3.22, 0.2],
                0xd9cdb8,
            );
        }
    }
    mural(m, pt(p + V(0., d / 2.), 0.), X, w - 0.4, 2.8, n / 5);
    let o = pt(p + V(-w / 2., 0.), 0.);
    block(m, o, WEST, (0., 1.5, 0.03), [1.1, 2.2, 0.08], WARM);
    block(m, o, WEST, (0., 1.5, 0.08), [0.07, 2.2, 0.06], IRON);
}
fn south(m: &mut Mesh) {
    // Courts of colored concrete behind the sidewalk.
    slab(m, 0., 39.4, 152., 12.6, 0.0035, 0xa39a90);
    slab(m, 0., 39.4, 24., 12.4, 0.0062, 0xb9a58f);
    m.drum(V(0., 41.6), 0., 0.0128, 1., 0xffc53d, 32);
    for i in 0..7 {
        let k = [0xd8487a, 0xf08a3c, 0xffc53d, 0x1f9a96, 0x2464a8, 0x6a4aa0][i % 6];
        m.ring(
            V(0., 41.6),
            0.013 + i as f32 * 0.0001,
            1. + i as f32 * 0.42,
            0.42,
            k,
            40,
        );
    }
    for s in [-1., 1.] {
        slab(
            m,
            s * 27.,
            40.6,
            27.6,
            13.4,
            0.0062,
            if s < 0. { 0xd8c3a4 } else { 0xb8b4ac },
        );
        for i in 0..14 {
            slab(
                m,
                s * 27. - 13. + i as f32 * 2.,
                40.6,
                0.05,
                13.4,
                0.013,
                0x8d7260,
            );
        }
        slab(m, s * 53.5, 39., 21., 10., 0.0062, 0x9a948c);
        slab(m, s * 69., 39.8, 11., 13., 0.0062, 0xb9a58f);
        for (x, z, h) in [
            (16.8, 34.6, 6.6),
            (14.6, 45., 5.6),
            (43.4, 34.6, 6.2),
            (62., 43.4, 6.),
        ] {
            palm(m, V(s * x, z), 0., h);
            m.ring(V(s * x, z), 0.04, 0.55, 0.16, CREAM, 14);
        }
        for x in [11., 44., 74.6] {
            models::tree(m, V(s * x, 45.4), 1.25);
        }
    }
    // The motel's pool is flush with the deck, with loungers and lights.
    let c = V(-26.6, 41.6);
    slab(m, c.0, c.1, 9.4, 4.6, 0.02, CREAM);
    slab(m, c.0, c.1, 8.6, 3.8, 0.028, 0x428c9c);
    for i in 0..7 {
        slab(
            m,
            c.0 - 3.6 + i as f32 * 1.2,
            c.1,
            0.06,
            3.7,
            0.035,
            0xb8efed,
        );
    }
    for i in 0..5 {
        let q = c + V(i as f32 * 1.9 - 3.8, 3.2);
        m.rigid(pt(q, 0.), |m| {
            let k = [0xe8407a, 0xffc53d, 0x1f9a96][i % 3];
            m.bx(pt(q, 0.28), [0.62, 0.1, 1.3], k);
            m.quad(
                [
                    pt(q + V(-0.31, -0.6), 0.33),
                    pt(q + V(0.31, -0.6), 0.33),
                    pt(q + V(0.31, -1.1), 0.75),
                    pt(q + V(-0.31, -1.1), 0.75),
                ],
                k,
                1.,
            );
            m.bx(pt(q, 0.12), [0.5, 0.22, 1.1], CREAM);
        });
    }
    // The diner's court is a checkerboard with a jukebox stage painted on it.
    for i in 0..14 {
        for j in 0..5 {
            if (i + j) % 2 == 0 {
                slab(
                    m,
                    19.4 + i as f32 * 1.2,
                    39.6 + j as f32 * 1.2,
                    1.2,
                    1.2,
                    0.02,
                    if j % 2 == 0 { 0xc8283c } else { 0x2a2a30 },
                );
            }
        }
    }
    for (x, text, k, back) in [
        (-20.4, "MOTEL", 0xff467d, 0x1c5c66),
        (20.4, "DINER", 0x23efdf, 0x7a1f34),
        (63., "GAS", 0xffce36, 0x8a2f2a),
        (-63., "TIRES", 0xffb038, 0x2a3a5a),
    ] {
        neon(m, V(x, 33.8), text, k, back);
    }
    // Two tracks on ballast, with wires overhead.
    slab(m, 0., 48.8, 230., 6.4, 0.0062, 0x8a7d74);
    for i in -110..=110 {
        for z in [47.4, 50.] {
            m.bx([i as f32, 0.015, z], [0.32, 0.04, 2.3], 0x6a4e39);
        }
    }
    for z in [47.4, 50.] {
        for d in [-0.72, 0.72] {
            m.bx([0., 0.05, z + d], [230., 0.06, 0.09], 0x9caabd);
        }
        m.bx([0., 5.4, z], [230., 0.03, 0.03], IRON);
    }
    for i in -6..=6 {
        let q = V(i as f32 * 16. + 4., 51.9);
        rod(m, pt(q, 0.), pt(q, 6.), 0.16, 0x4a4650);
        rod(m, pt(q, 5.7), pt(q + V(0., -5.2), 5.7), 0.09, 0x4a4650);
    }
    for s in [-1., 1.] {
        // Crossing gates, raised, where the side streets meet the line.
        for z in [45.4, 52.2] {
            let q = V(s * 32., z);
            m.rigid(pt(q, 0.), |m| {
                rod(m, pt(q, 0.), pt(q, 2.4), 0.14, 0x92a1a6);
                for i in 0..6 {
                    let (a, b) = (i as f32 * 0.6, (i + 1) as f32 * 0.6);
                    let at = |t: f32| pt(q + V(s * t * 0.3, 0.), 1.1 + t * 0.95);
                    rod(
                        m,
                        at(a),
                        at(b),
                        0.1,
                        if i % 2 == 0 { 0xd8283c } else { CREAM },
                    );
                }
            });
        }
        slab(m, s * 32., 48.8, 4., 6.4, 0.0725, 0x56505a);
    }
}
/// Neon on a pole, with a boomerang behind the word.
fn neon(m: &mut Mesh, q: V, text: &str, k: u32, back: u32) {
    m.rigid(pt(q, 0.), |m| {
        for x in [-0.5, 0.5] {
            rod(
                m,
                pt(q + V(x, 0.), 0.),
                pt(q + V(x, 0.), 6.4),
                0.16,
                0x92a1a6,
            );
        }
        m.bx(pt(q, 5.3), [text.len() as f32 * 0.72 + 0.5, 1.4, 0.3], back);
        lettering(m, pt(q + V(0., 0.18), 5.3), X, text, 0.112, k);
        m.glow(|m| {
            for i in 0..5 {
                let (a, b) = (
                    V(1.9 - i as f32 * 0.7, 6.3 + i as f32 * 0.14),
                    V(1.2 - i as f32 * 0.7, 6.44 + i as f32 * 0.14),
                );
                m.quad(
                    [
                        [q.0 + a.0, a.1, q.1 + 0.1],
                        [q.0 + b.0, b.1, q.1 + 0.1],
                        [q.0 + b.0, b.1 + 0.22, q.1 + 0.1],
                        [q.0 + a.0, a.1 + 0.22, q.1 + 0.1],
                    ],
                    0xffb038,
                    1.,
                );
            }
        });
    });
}
/// Behind the restaurant: the garden, the market and the painters' yard.
fn north(m: &mut Mesh) {
    slab(m, 0., -45.4, 66., 13.6, 0.003, 0x81b457);
    m.bx([0., 0., -38.6], [66., 0.12, 0.2], 0xd8cfc0);
    wear(m, 34, V(-76., -38.), V(152., 6.));
    // Flagstones wander between the pool, the caves and the alley.
    for i in 0..70 {
        let n = i as f32;
        let u = n / 69. * 2. - 1.;
        let q = V(u * 29., -41. + (u * 7.).sin() * 1. + 0.6 * dice(n));
        let k = [0xcdb79c, 0xb9a58f, 0xd8c3a4][i % 3];
        m.oriented(pt(q, 0.01), [0.8, 0.04, 0.7], k, X.rot(n));
    }
    for s in [-1., 1.] {
        // Loading bays in the alley behind the kitchens.
        for i in 0..5 {
            slab(
                m,
                s * (3. + i as f32 * 3.4),
                -36.2,
                0.12,
                3.4,
                0.0125,
                0xf0b428,
            );
        }
        arrow(m, s * 20.6, -36.6, -s);
    }
    // Marigolds and dahlias between the tables.
    for s in [-1., 1.] {
        for (i, (x, z)) in [
            (12., -44.4),
            (18.6, -49.6),
            (20., -40.6),
            (9., -45.4),
            (28.6, -44.6),
            (31., -50.),
        ]
        .into_iter()
        .enumerate()
        {
            for j in 0..7 {
                let q = V(s * x, z) + V(0.3 + 0.7 * dice(j as f32 + x), 0.).rot(j as f32 * 2.4);
                let k = [0xffa51e, 0xe8407a, 0xffd860][(i + j) % 3];
                m.rigid(pt(q, 0.), |m| {
                    models::tuft(m, q, 0., 0.31, 0.22, [LEAF, 0x558b44, 0x76a352]);
                    models::bloom(m, q, 0.28, 0.18, k);
                });
            }
        }
        // Chalk lines guide cars past the pumps and into the tire bays.
        for z in [35.4, 38.5, 41.6] {
            slab(m, s * 53.5, z, 13., 0.12, 0.0125, 0xf0b428);
        }
        arrow(m, s * 48., 43., s);
    }
    // Sand, stones and agaves around the water.
    m.drum(V(0., -44.), 0., 0.012, 7.2, 0xd8b98c, 40);
    for i in 0..26 {
        let q = V(0., -44.) + V(5.6 + 1.6 * dice(i as f32), 0.).rot(i as f32 * TAU / 26.);
        if q.1 < -50. {
            continue;
        }
        if i % 3 == 0 {
            agave(m, q, 0., 0.7);
        } else {
            m.rigid(pt(q, 0.), |m| {
                lathe(m, q, &[(0., 0.32), (0.22, 0.28), (0.36, 0.)], 0xa66143, 6)
            });
        }
    }
    for s in [-1., 1.] {
        for (x, z, h) in [
            (7.4, -50., 7.4),
            (14.6, -50.2, 6.4),
            (19.4, -46.4, 6.),
            (30., -48., 6.6),
            (13., -37.4, 5.4),
            (30.6, -40.4, 5.2),
        ] {
            palm(m, V(s * x, z), 0., h);
        }
        for (a, b) in [
            (V(13., -37.4), V(4.6, -39.2)),
            (V(30.6, -40.4), V(17.8, -39.)),
        ] {
            lights_on_a_string(m, pt(a, 5.2), pt(b, 4.2));
        }
    }
    // Market on terracotta, yard on painted concrete.
    slab(m, -55., -41.4, 42., 19.6, 0.0092, 0xb8744f);
    for i in 0..21 {
        slab(m, -75. + i as f32 * 2., -41.4, 0.05, 19.6, 0.0155, 0x8a4a34);
        if i < 10 {
            slab(m, -55., -50.4 + i as f32 * 2., 42., 0.05, 0.0165, 0x8a4a34);
        }
    }
    slab(m, 55., -41.4, 42., 19.6, 0.0092, 0xa9a4a0);
    for i in 0..9 {
        // One long serpent of color runs across the yard.
        let k = [
            0x3a2a6a, 0xd8487a, 0xf08a3c, 0xffc53d, 0x1f9a96, 0x2464a8, 0xe87ab0, 0xfff0dc,
            0x118a7a,
        ][i];
        for j in 0..42 {
            let at = |j: usize| {
                let x = 34.4 + j as f32;
                V(x, -43.4 + 3.4 * ((x - 34.) * 0.22).sin() + i as f32 * 0.62)
            };
            m.line(at(j), at(j + 1), 0.0155 + i as f32 * 0.0004, 0.62, k);
        }
    }
    for x in [-70., -58., -46., -36.] {
        lights_on_a_string(m, [x, 4.6, -39.4], [x + 10., 4.6, -43.2]);
        rod(m, [x, 0., -39.4], [x, 4.6, -39.4], 0.09, 0x4a4650);
    }
    for (i, x) in [36.4, 50.6, 57.4, 70.4].into_iter().enumerate() {
        // Paint buckets, spray cans and a ladder.
        for j in 0..4 {
            let q = V(x + dice(j as f32 + x) * 1.6, -42.6 + j as f32 * 0.5);
            let k = [0xd8487a, 0xffc53d, 0x1f9a96, 0x2464a8][(i + j) % 4];
            m.rigid(pt(q, 0.), |m| {
                lathe(
                    m,
                    q,
                    &[(0., 0.17), (0.36, 0.19), (0.37, 0.16), (0.33, 0.)],
                    k,
                    10,
                )
            });
        }
    }
    for x in [-73., -62.4, -52.4, -42.4] {
        // Clay pots and a pinata tree between the stalls.
        for j in 0..3 {
            let q = V(x + j as f32 * 0.7, -42. + dice(x + j as f32));
            let r = 0.24 + 0.1 * dice(j as f32 * x);
            m.rigid(pt(q, 0.), |m| {
                lathe(
                    m,
                    q,
                    &[
                        (0., r * 0.6),
                        (r, r),
                        (r * 1.7, r * 0.6),
                        (r * 1.9, r * 0.75),
                        (r * 1.8, 0.),
                    ],
                    [TILE, 0x1d5fae, 0xe8b52e][j],
                    12,
                )
            });
        }
    }
    scraps(m, V(-75., -50.), V(40., 18.), 90);
    // Service alley between the shops and the market.
    for s in [-1., 1.] {
        for x in [33., 44., 62.] {
            m.rigid([s * x, 0., -31.6], |m| {
                for j in 0..3 {
                    m.bx(
                        [s * x + j as f32 * 0.5, 0.2 + 0.1 * j as f32, -31.7],
                        [0.5, 0.4, 0.4],
                        0xbb8851,
                    );
                }
            });
        }
    }
}
fn lights_on_a_string(m: &mut Mesh, a: Pt, b: Pt) {
    let at = |t: f32| -> Pt {
        let v: Pt = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        [v[0], v[1] - 0.8 * (PI * t).sin(), v[2]]
    };
    for i in 0..12 {
        let (p, q) = (at(i as f32 / 12.), at((i + 1) as f32 / 12.));
        rod(m, p, q, 0.025, IRON);
        m.rigid(p, |m| m.bx(plus(p, [0., -0.08, 0.]), [0.13; 3], 0xffdd84));
    }
}
/// A Lakewood bungalow facing +z.
fn house(m: &mut Mesh, n: usize) {
    let wall = [0xe6d9a8, 0xad5438, 0xa8bcae, 0xd9cdb8, 0xc99a8c, 0x9fb0c0][n % 6];
    let top = [0x5f5350, 0x6d4a40, 0x505a60][n % 3];
    let (w, d) = (7.4, 6.2);
    m.bx([0., 1.4, 0.], [w, 2.8, d], wall);
    m.bx([0., 0.2, 0.], [w + 0.2, 0.4, d + 0.2], 0x9a8a7c);
    let (e, f, h) = (w / 2. + 0.5, d / 2. + 0.6, 4.6);
    for s in [-1., 1.] {
        m.quad(
            [[-e, 2.7, s * f], [e, 2.7, s * f], [e, h, 0.], [-e, h, 0.]],
            top,
            1.,
        );
        m.tri(
            [s * (w / 2.), 2.7, -d / 2.],
            [s * (w / 2.), 2.7, d / 2.],
            [s * (w / 2.), h - 0.2, 0.],
            wall,
            0.95,
        );
        m.quad(
            [
                [-e, 2.55, s * f],
                [e, 2.55, s * f],
                [e, 2.72, s * f],
                [-e, 2.72, s * f],
            ],
            CREAM,
            1.,
        );
    }
    let o = [0., 0., d / 2.];
    block(
        m,
        o,
        X,
        (-0.4, 1.2, 0.04),
        [0.95, 2., 0.1],
        [0x8e2320, 0x23486c, TEAL][n % 3],
    );
    for u in [-2.4, 1.9] {
        block(m, o, X, (u, 1.55, 0.04), [1.5, 1.1, 0.1], CREAM);
        block(
            m,
            o,
            X,
            (u, 1.55, 0.08),
            [1.3, 0.9, 0.08],
            if (n + u as usize) % 3 == 0 {
                0x273846
            } else {
                WARM
            },
        );
    }
    m.bx([-0.4, 0.25, d / 2. + 0.8], [2.6, 0.3, 1.6], 0xb9b2a6);
    m.bx([-0.4, 2.45, d / 2. + 0.8], [2.8, 0.14, 1.7], top);
    for x in [-1.6, 0.8] {
        m.bx([x, 1.3, d / 2. + 1.5], [0.14, 2.2, 0.14], CREAM);
    }
    m.bx([2.2, 4.2, -1.], [0.7, 1.6, 0.7], 0x904c39);
    m.bx([-0.4, 0.015, d / 2. + 3.3], [1.1, 0.04, 3.4], 0xc4bbac);
}
/// Lakewood outside the line: Pierce Street, bungalows, the gulch.
fn beyond(m: &mut Mesh) {
    // Grass and a street along the north edge.
    slab(m, 0., -72., 230., 40.6, 0.0015, 0x81b457);
    slab(m, 0., -55.4, 230., 5.6, 0.0075, 0x56505a);
    for i in -28..28 {
        slab(m, i as f32 * 4., -55.4, 1.6, 0.1, 0.0135, 0xf0b428);
    }
    for (row, z) in [(0, -65.), (1, -80.)] {
        for i in 0..11 {
            let x = i as f32 * 11.4 - 57. + row as f32 * 4.;
            place(m, 1., 0., V(x, z), |m| house(m, i * 5 + row));
            if i % 2 == row {
                models::tree(m, V(x + 5.7, z + 2.5), 1.3 + 0.5 * dice(x));
            }
        }
    }
    for s in [-1., 1.] {
        // Pierce and Lamar streets, running north and south.
        slab(m, s * 82.6, -14., 8., 78., 0.0055, 0x404851);
        for d in [-0.12, 0.12] {
            slab(m, s * 82.6 + d, -14., 0.1, 78., 0.0125, 0xf0b428);
        }
        slab(m, s * 77.4, -14., 2., 66., 0.0095, 0xc4bbac);
        slab(m, s * 87.8, -14., 2., 66., 0.0095, 0xc4bbac);
        slab(m, s * 101., -16., 24., 66., 0.0025, 0x81b457);
        for i in 0..5 {
            let z = i as f32 * 12. - 44.;
            place(m, 1., s * PI / 2., V(s * 95., z), |m| house(m, i * 7 + 3));
            models::tree(m, V(s * 90.4, z + 6.), 1.4 + 0.4 * dice(z + s));
        }
        for (x, z) in [(80.6, -34.), (84.6, -8.), (80.6, 10.)] {
            street::car(
                m,
                V(s * x, z),
                V(0., if x > 82. { 1. } else { -1. }),
                [0xd9d2c0, 0x8e2320, 0x3a4a8c][(z.abs() as usize) % 3],
                0.,
                false,
            );
        }
        for (x, z, k) in [(84., 23., 0xf0a51e), (92., 28.7, 0x35564a)] {
            street::car(m, V(s * x, z), V(-1., 0.), k, 0., false);
        }
        // Corner blocks across Colfax.
        shop(
            m,
            3,
            [s * 92., 4.6, 43.4],
            [16., 9.],
            [0xc9c1ae, 0x3f7a4a],
            if s < 0. { "TACOS" } else { "BOOKS" },
        );
    }
    // South of the line the gulch winds past cottonwoods and a bike path.
    slab(m, 0., 74., 230., 43.4, 0.0015, 0x629740);
    for i in 0..110 {
        let at = |i: usize| {
            let x = i as f32 * 2. - 110.;
            V(x, 60.6 + 2.2 * (x * 0.09).sin())
        };
        m.line(at(i), at(i + 1), 0.0075, 3.6, 0xb49a78);
        m.line(at(i), at(i + 1), 0.0145, 2.2, 0x428c9c);
        let up = V(0., -4.4);
        m.line(at(i) + up, at(i + 1) + up, 0.0085, 1.5, 0xc4bbac);
    }
    for i in 0..26 {
        let n = i as f32;
        let x = n * 7.4 - 92.;
        let bank = 60.6 + 2.2 * (x * 0.09).sin();
        models::tree(
            m,
            V(x, bank + if i % 2 == 0 { 3.4 } else { 5.6 }),
            1.3 + 0.7 * dice(n),
        );
        let q = V(x + 3., bank + 1.9);
        m.rigid(pt(q, 0.), |m| {
            lathe(m, q, &[(0., 0.5), (0.3, 0.42), (0.5, 0.)], 0x9a8a7c, 6)
        });
    }
    for i in 0..12 {
        place(m, 1., PI, V(i as f32 * 11.4 - 62., 73.), |m| {
            house(m, i * 3 + 1)
        });
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    place(m, HOUSE.0, 0., HOUSE.1, |m| bulbs(m, t));
    place(m, BOWLS.0, 0., BOWLS.1, |m| jets(m, t));
    place(m, CLIFF.0, 0., CLIFF.1, |m| falls(m, t));
    lights.push(light::light(
        V(-11., -14.6),
        8.,
        11.,
        0xffb070,
        17. + 2. * (t * 11.).sin(),
    ));
    for (i, (x, z)) in [(22.4, -12.), (20.2, -3.8), (6.4, 4.8), (16., -41.6)]
        .into_iter()
        .enumerate()
    {
        for s in [-1., 1.] {
            flag(m, V(s * x, z), i + usize::from(s > 0.) * 4, t);
        }
    }
    // Crossing lights take turns along the W Line.
    m.glow(|m| {
        for s in [-1., 1.] {
            for i in 0..2 {
                let on = (t * 1.6) as i32 % 2 == i;
                let x = s * 32. + (i as f32 - 0.5) * 0.7;
                m.bx(
                    [x, 2.7, 45.5],
                    [0.3; 3],
                    if on { 0xff2727 } else { 0x4a1414 },
                );
            }
        }
    });
    // The bus loops through the streets outside the line.
    let z = (t * 5.).rem_euclid(80.) - 54.;
    place(m, 1., PI / 2., V(-84.6, z), |m| city_bus(m, V(0., 0.)));
}
