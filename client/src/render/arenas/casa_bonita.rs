use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "West Colfax, Lakewood",
    focus: V(-8.4, -27.4),
    reach: 34.5,
    ground: 0x56505a,
    env,
    signs: &[
        (-4.6, -15.6, 5., 11., 0xff8fa8),
        (4.6, -15.6, 5., 11., 0xff8fa8),
        (0., -15.2, 13.5, 11., 0xffb868),
        (-20.4, -16.2, 3.4, 10., 0x48d8f0),
        (20.6, -17., 2.8, 9., 0xff8a30),
        (0., -7., 3., 8., 0x70d0ff),
        (-15., 3., 6.5, 14., 0xffcf98),
        (15., 3., 6.5, 14., 0xffcf98),
    ],
    build,
    live,
};
pub(super) const PINK: u32 = 0xf08d9e;
pub(super) const ROSE: u32 = 0xd66f88;
pub(super) const CREAM: u32 = 0xfff0dc;
pub(super) const TILE: u32 = 0xb5523a;
pub(super) const GILT: u32 = 0xffb727;
pub(super) const IRON: u32 = 0x27242c;
pub(super) const TEAL: u32 = 0x1f9a96;
pub(super) const WARM: u32 = 0xffd682;
pub(super) const NIGHT: u32 = 0x1c1218;
pub(super) const PALM: u32 = 0x4c8c48;
pub(super) const LEAF: u32 = 0x3f7a44;
pub(super) const X: V = V(1., 0.);
/// Foot of the name sign. The bulbs in `live` hang from it too.
pub(super) const SIGN: Pt = [-8.5, 4.8, -18.9];
/// Reading direction of a wall that faces -x.
pub(super) const WEST: V = V(0., 1.);
/// The sun is about to drop behind Green Mountain and everything turns pink.
fn env() -> Env {
    Env {
        sun: light::toward(-0.86, 0.66, 0.5),
        sun_color: [5.4, 2.75, 2.1],
        sky: [0.76, 0.62, 0.82],
        ground: [0.36, 0.2, 0.22],
        backdrop: [0.05, 0.018, 0.035],
        exposure: 0.68,
        wet: 0.35,
        lamps: 1.5,
        haze: 0.,
        tints: [[1.02, 0.95, 1.1], [1.06, 0.99, 0.94]],
    }
}
/// Repeatable noise from 0 to 1.
pub(super) fn dice(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43_758.547).rem_euclid(1.)
}
/// Glazed or enamelled things shine. Plain scenery is plaster.
pub(super) fn gloss(m: &mut Mesh, f: impl FnOnce(&mut Mesh)) {
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    f(m);
    m.2 = old;
}
pub(super) fn slab(m: &mut Mesh, x: f32, z: f32, w: f32, d: f32, y: f32, k: u32) {
    let (w, d) = (w / 2., d / 2.);
    m.quad(
        [
            [x - w, y, z - d],
            [x + w, y, z - d],
            [x + w, y, z + d],
            [x - w, y, z + d],
        ],
        k,
        1.,
    );
}
/// A turned shape: (height, radius) from the bottom up.
pub(super) fn lathe(m: &mut Mesh, p: V, profile: &[(f32, f32)], k: u32, n: usize) {
    for w in profile.windows(2) {
        for i in 0..n {
            let at =
                |i: usize, (y, r): (f32, f32)| pt(p + V(r, 0.).rot(i as f32 * TAU / n as f32), y);
            m.quad(
                [at(i, w[0]), at(i + 1, w[0]), at(i + 1, w[1]), at(i, w[1])],
                k,
                1.,
            );
        }
    }
}
pub(super) fn ball(m: &mut Mesh, c: Pt, r: f32, k: u32) {
    let p: [_; 6] = std::array::from_fn(|i| {
        let a = PI * (i as f32 / 5. - 0.5);
        (c[1] + r * a.sin(), r * a.cos())
    });
    lathe(m, V(c[0], c[2]), &p, k, 9);
}
/// A square bar between any two points.
pub(super) fn rod(m: &mut Mesh, a: Pt, b: Pt, w: f32, k: u32) {
    let d = V(b[0] - a[0], b[2] - a[2]);
    let side = if d.len() > 0.01 {
        V(-d.1, d.0) * (w * 0.5 / d.len())
    } else {
        V(w * 0.5, 0.)
    };
    let steep = (b[1] - a[1]).abs() > d.len();
    let up = if steep {
        pt(
            if d.len() > 0.01 {
                d * (w * 0.5 / d.len())
            } else {
                V(0., w * 0.5)
            },
            0.,
        )
    } else {
        [0., w * 0.5, 0.]
    };
    let c = |p: Pt, i: usize| {
        let (s, t) = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)][i % 4];
        plus(plus(p, pt(side * s, 0.)), up.map(|v| v * t))
    };
    for i in 0..4 {
        m.quad([c(a, i), c(a, i + 1), c(b, i + 1), c(b, i)], k, 1.);
    }
}
/// A point on a wall: `u` along it, `y` up, `out` in front of it.
pub(super) fn on(o: Pt, d: V, u: f32, y: f32, out: f32) -> Pt {
    [
        o[0] + d.0 * u - d.1 * out,
        o[1] + y,
        o[2] + d.1 * u + d.0 * out,
    ]
}
/// A box on a wall, sized along, up and out of it.
pub(super) fn block(m: &mut Mesh, o: Pt, d: V, (u, y, out): (f32, f32, f32), size: Pt, k: u32) {
    m.oriented(on(o, d, u, y, out), size, k, d);
}
/// Arched opening `w` wide and `h` high on a wall, with a raised surround.
pub(super) fn arch(m: &mut Mesh, o: Pt, d: V, w: f32, h: f32, pane: u32, trim: u32) {
    let r = w / 2.;
    let spring = h - r;
    let t = (w * 0.13).clamp(0.09, 0.3);
    let at = |u: f32, y: f32, out: f32| on(o, d, u, y, out);
    m.quad(
        [
            at(-r, 0., 0.03),
            at(r, 0., 0.03),
            at(r, spring, 0.03),
            at(-r, spring, 0.03),
        ],
        pane,
        1.,
    );
    for i in 0..14 {
        let v = |i: usize, r: f32| V(r, 0.).rot(PI * i as f32 / 14.);
        let (a, b, c, e) = (v(i, r), v(i + 1, r), v(i + 1, r + t), v(i, r + t));
        m.tri(
            at(0., spring, 0.03),
            at(a.0, spring + a.1, 0.03),
            at(b.0, spring + b.1, 0.03),
            pane,
            1.,
        );
        let f = |v: V, out: f32| at(v.0, spring + v.1, out);
        m.quad([f(a, 0.2), f(b, 0.2), f(c, 0.2), f(e, 0.2)], trim, 1.);
        m.quad([f(a, 0.), f(b, 0.), f(b, 0.2), f(a, 0.2)], trim, 1.);
        m.quad([f(e, 0.), f(c, 0.), f(c, 0.2), f(e, 0.2)], trim, 1.);
    }
    for s in [-1., 1.] {
        block(
            m,
            o,
            d,
            (s * (r + t / 2.), spring / 2., 0.1),
            [t, spring, 0.2],
            trim,
        );
        block(
            m,
            o,
            d,
            (s * (r + t / 2.), spring, 0.13),
            [t * 1.7, 0.14, 0.3],
            trim,
        );
    }
    block(
        m,
        o,
        d,
        (0., h + t * 0.4, 0.17),
        [t * 1.3, t * 1.9, 0.3],
        trim,
    );
}
/// Window with an arch, iron grille and a sill. Lit ones glow.
pub(super) fn window(m: &mut Mesh, o: Pt, d: V, w: f32, h: f32, lit: bool) {
    arch(m, o, d, w, h, if lit { WARM } else { 0x273846 }, CREAM);
    for i in -1..=1 {
        block(
            m,
            o,
            d,
            (i as f32 * w * 0.27, h * 0.45, 0.09),
            [0.05, h * 0.9, 0.05],
            IRON,
        );
    }
    for y in [0.25, 0.5, 0.75] {
        block(m, o, d, (0., h * y, 0.1), [w, 0.05, 0.05], IRON);
    }
    block(m, o, d, (0., -0.08, 0.2), [w * 1.5, 0.16, 0.42], CREAM);
}
/// Barrel tiles running down a small roof in front of a wall.
pub(super) fn tiles(m: &mut Mesh, o: Pt, d: V, w: f32, out: f32, drop: f32) {
    let n = (w / 0.24) as i32;
    let at = |u: f32, y: f32, out: f32| on(o, d, u, y, out);
    m.quad(
        [
            at(-w / 2., 0., 0.),
            at(w / 2., 0., 0.),
            at(w / 2., -drop, out),
            at(-w / 2., -drop, out),
        ],
        0x8f3f2e,
        1.,
    );
    for i in 0..n {
        let u = (i as f32 + 0.5) * w / n as f32 - w / 2.;
        let k = [TILE, 0xc4644a, 0xa84a35][(dice(u + o[0]) * 2.99) as usize];
        for (a, b, y) in [(-0.09, 0., 0.1), (0., 0.09, 0.1)] {
            let y = |v: f32| if v == 0. { y } else { 0. };
            m.quad(
                [
                    at(u + a, y(a), 0.),
                    at(u + b, y(b), 0.),
                    at(u + b, y(b) - drop, out),
                    at(u + a, y(a) - drop, out),
                ],
                k,
                1.,
            );
        }
    }
    block(
        m,
        o,
        d,
        (0., -drop - 0.06, out - 0.06),
        [w, 0.12, 0.1],
        CREAM,
    );
}
/// A mission gable: slices whose top follows `top`, with a coping.
pub(super) fn gable(m: &mut Mesh, o: Pt, d: V, w: f32, thick: f32, top: impl Fn(f32) -> f32) {
    let n = 36;
    for i in 0..n {
        let u = |i: i32| w * (i as f32 / n as f32 - 0.5);
        let (a, b) = (u(i), u(i + 1));
        let y = |u: f32| top(2. * u / w);
        for out in [0., -thick] {
            m.quad(
                [
                    on(o, d, a, 0., out),
                    on(o, d, b, 0., out),
                    on(o, d, b, y(b), out),
                    on(o, d, a, y(a), out),
                ],
                PINK,
                1.,
            );
        }
        let lip = |u: f32, h: f32, out: f32| on(o, d, u, y(u) + h, out);
        let (f, g) = (0.14, -thick - 0.14);
        m.quad(
            [
                lip(a, 0.16, f),
                lip(b, 0.16, f),
                lip(b, 0.16, g),
                lip(a, 0.16, g),
            ],
            CREAM,
            1.,
        );
        m.quad(
            [
                lip(a, -0.1, f),
                lip(b, -0.1, f),
                lip(b, 0.16, f),
                lip(a, 0.16, f),
            ],
            CREAM,
            1.,
        );
    }
    for s in [-1., 1.] {
        block(
            m,
            o,
            d,
            (s * w / 2., top(1.) / 2., -thick / 2.),
            [0.1, top(1.), thick],
            CREAM,
        );
    }
}
/// Pointed finial on a small pedestal.
pub(super) fn finial(m: &mut Mesh, p: V, y: f32, s: f32) {
    m.rigid(pt(p, y), |m| spike(m, p, y, s));
}
pub(super) fn spike(m: &mut Mesh, p: V, y: f32, s: f32) {
    m.bx(pt(p, y + 0.2 * s), [0.62 * s, 0.4 * s, 0.62 * s], CREAM);
    let shape = [
        (0.4, 0.14),
        (0.55, 0.3),
        (0.85, 0.34),
        (1.1, 0.16),
        (1.2, 0.2),
        (1.75, 0.),
    ];
    lathe(m, p, &shape.map(|(h, r)| (y + h * s, r * s)), CREAM, 10);
}
/// Mexican fan palm: a curved trunk and drooping fronds.
pub(super) fn palm(m: &mut Mesh, q: V, base: f32, h: f32) {
    m.rigid(pt(q, base), |m| {
        let seed = dice(q.0 * 3.1 + q.1);
        let lean = V(0.5, 0.).rot(seed * TAU);
        let at = |t: f32| pt(q + lean * (t * t), base + h * t);
        for i in 0..9 {
            let (a, b) = (at(i as f32 / 9.), at((i + 1) as f32 / 9.));
            let r = 0.2 - 0.08 * i as f32 / 9.;
            for j in 0..7 {
                let c = |p: Pt, j: i32, r: f32| plus(p, pt(V(r, 0.).rot(j as f32 * TAU / 7.), 0.));
                m.quad(
                    [
                        c(a, j, r + 0.05),
                        c(a, j + 1, r + 0.05),
                        c(b, j + 1, r),
                        c(b, j, r),
                    ],
                    if i % 2 == 0 { 0x8c6a4c } else { 0x775840 },
                    1.,
                );
            }
        }
        let top = at(1.);
        // A skirt of dry leaves hangs under the green ones.
        lathe(
            m,
            V(top[0], top[2]),
            &[(top[1] - 1.1, 0.2), (top[1] - 0.7, 0.36), (top[1], 0.14)],
            0x9a7a4c,
            9,
        );
        for i in 0..23 {
            let a = i as f32 * 2.4 + seed * 6.;
            let up = 0.95 - (i % 3) as f32 * 0.5;
            let (d, len) = (X.rot(a), 1.9 + 0.6 * dice(a));
            let side = V(-d.1, d.0);
            let p = |t: f32| (d * (len * t), top[1] + up * t * 1.2 - 1.5 * t * t);
            for j in 0..4 {
                let (t, u) = (j as f32 / 4., (j + 1) as f32 / 4.);
                let wide = |t: f32| 0.3 * (t * PI * 0.93 + 0.12).sin();
                let ((a, ya), (b, yb)) = (p(t), p(u));
                let o = V(top[0], top[2]);
                for s in [-1., 1.] {
                    m.quad(
                        [
                            pt(o + a, ya),
                            pt(o + b, yb),
                            pt(o + b + side * (s * wide(u)), yb - 0.16),
                            pt(o + a + side * (s * wide(t)), ya - 0.16),
                        ],
                        if (i + j) % 3 == 0 { LEAF } else { PALM },
                        1.,
                    );
                }
            }
        }
    });
}
/// Agave rosette.
pub(super) fn agave(m: &mut Mesh, q: V, y: f32, s: f32) {
    m.rigid(pt(q, y), |m| {
        for i in 0..11 {
            let d = X.rot(i as f32 * 2.4);
            let n = V(-d.1, d.0) * (0.11 * s);
            let tip = pt(
                q + d * (s * (0.35 + 0.03 * i as f32)),
                y + s * (0.95 - i as f32 * 0.055),
            );
            let mid = d * (0.16 * s);
            m.tri(pt(q + n, y), pt(q + mid, y + 0.25 * s), tip, 0x6fa093, 1.);
            m.tri(pt(q - n, y), pt(q + mid, y + 0.25 * s), tip, 0x5b8c80, 1.);
        }
    });
}
pub(super) fn barrel(m: &mut Mesh, q: V, y: f32, h: f32) {
    let r = h * 0.36;
    lathe(
        m,
        q,
        &[
            (y, r * 0.8),
            (y + h * 0.5, r),
            (y + h, r * 0.8),
            (y + h, 0.),
        ],
        0x67442e,
        12,
    );
    for t in [0.18, 0.8] {
        lathe(
            m,
            q,
            &[(y + h * t, r * 0.97), (y + h * (t + 0.09), r * 0.99)],
            0x83949b,
            12,
        );
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    restaurant(m);
    hall(m);
    tower(m);
    fountain(m);
    neighbours(m);
    colfax(m);
    dressing(m);
    for &c in layout {
        object(m, c);
    }
}
/// Draws one piece of cover. The size tells objects of one kind apart.
pub(super) fn object(m: &mut Mesh, Cover(p, r, k): Cover) {
    let left = p.0 < 0.;
    let (w, d) = (r.0 * 2., r.1 * 2.);
    match k {
        27 if left => cliff(m, p, w, d),
        27 => cave(m, p, w, d, "BLACK BART'S"),
        25 if p.0 == 0. && p.1 > 0. => taco_truck(m, p),
        25 if w > 8. => coach(m, p, w, d, left),
        25 if w > 4. => stand(m, p, w, d, left),
        24 => van(m, p, w, d, left),
        23 if w > 4. => lowrider(m, p, if left { 0x7a2fb0 } else { 0x118a7a }),
        23 => {
            // Six cars, six colors.
            let n = ((p.0.abs() - 10.) / 5.4).round() as usize + if left { 0 } else { 3 };
            let k = [0x8e2320, 0x2f8f86, 0xe0a030, 0xd9d2c0, 0x3a4a8c, 0xd8703a][n % 6];
            street::car(m, p, V(0., if p.1 > 3. { -1. } else { 1. }), k, 0., false);
        }
        22 if p.0 == 0. => {}
        22 if w > 6. && left => pool(m, p, w, d),
        22 if w > 6. => loot(m, p, w, d),
        22 if d < 1. => plaza_wall(m, p, w, d),
        22 if d < 1.7 => table(m, p, w, d),
        22 if w < 3. => {
            m.bx(pt(p, 0.55), [w, 1.1, d], PINK);
            m.bx(pt(p, 0.12), [w + 0.1, 0.24, d + 0.1], TILE);
            m.bx(pt(p, 1.12), [w + 0.08, 0.16, d + 0.08], CREAM);
            m.bx(pt(p, 1.17), [w - 0.4, 0.1, d - 0.4], 0x5a4030);
            gloss(m, |m| talavera(m, p, w, d, 0.62));
            palm(m, p, 1.1, 6.4);
            for i in 0..4 {
                agave(
                    m,
                    p + V(0.72, 0.).rot(i as f32 * PI / 2. + 0.78),
                    1.18,
                    0.62,
                );
            }
        }
        22 => carts(m, p, w, d),
        _ => {}
    }
}
/// A band of painted tiles around a box.
pub(super) fn talavera(m: &mut Mesh, p: V, w: f32, d: f32, y: f32) {
    for (dir, len, out) in [(X, w, d / 2.), (WEST, d, w / 2.)] {
        let n = (len / 0.24) as i32;
        for i in 0..n {
            let u = (i as f32 + 0.5) * len / n as f32 - len / 2.;
            let o = pt(p, y);
            block(
                m,
                o,
                dir,
                (u, 0., out + 0.015),
                [0.22, 0.3, 0.04],
                if i % 2 == 0 { 0x1d5fae } else { CREAM },
            );
            m.oriented(
                on(o, dir, u, 0., out + 0.04),
                [0.09, 0.13, 0.03],
                if i % 2 == 0 { 0xffc53d } else { 0xd9483b },
                dir,
            );
        }
    }
}
pub(super) fn ground(m: &mut Mesh) {
    // Plaza of clay pavers with cream courses.
    slab(m, 0., -15.2, 58., 17.4, 0.006, 0xc6a88a);
    for i in 0..=58 {
        slab(m, i as f32 - 29., -15.2, 0.035, 17.4, 0.013, 0x8d7260);
    }
    for i in 0..17 {
        slab(m, 0., -22.9 + i as f32, 58., 0.035, 0.02, 0x8d7260);
    }
    // Scraps of bunting left over from every birthday.
    for i in 0..110 {
        let n = i as f32;
        let q = V(dice(n + 3.) * 56. - 28., dice(n + 70.) * 13. - 20.);
        let d = X.rot(n) * 0.13;
        let k = [0xe8407a, 0x2fa3c4, 0xffc53d, 0x6fae3c][i % 4];
        let c = |d: V| pt(q + d, 0.054);
        let u = V(-d.1, d.0);
        m.rigid(pt(q, 0.054), |m| {
            m.quad([c(d), c(u), c(d * -1.), c(u * -1.)], k, 1.)
        });
    }
    for x in [-14.6, -7.3, 7.3, 14.6] {
        slab(m, x, -13., 0.5, 13., 0.027, CREAM);
    }
    slab(m, 0., -6.55, 58., 0.35, 0.034, 0xd8cdbb);
    slab(m, 0., -6.2, 58., 0.24, 0.028, 0xe8b52e);
    // Glazed star around the fountain and a red carpet to the door.
    let c = V(0., -10.6);
    m.drum(c, 0.03, 0.006, 5., CREAM, 48);
    for i in 0..16 {
        let d = X.rot(i as f32 * TAU / 16.);
        let k = [0x1d5fae, 0xd9483b, TEAL, 0xffc53d][i % 4];
        let w = d.rot(0.19) * 3.9;
        m.quad(
            [
                pt(c + d * 2.6, 0.044),
                pt(c + w, 0.044),
                pt(c + d * 4.8, 0.044),
                pt(c + d.rot(-0.19) * 3.9, 0.044),
            ],
            k,
            1.,
        );
    }
    m.ring(c, 0.051, 4.9, 0.12, 0x1d5fae, 48);
    slab(m, 0., -15.6, 2.4, 3., 0.045, 0xa81e35);
    for s in [-1., 1.] {
        slab(m, s * 1.1, -15.6, 0.1, 3., 0.0515, GILT);
    }
    // Two double rows of bays share a line down the middle.
    for s in [-1., 1.] {
        for i in 0..8 {
            slab(
                m,
                s * (9.6 + i as f32 * 2.7),
                3.1,
                0.12,
                9.8,
                0.012,
                0xe8e4d6,
            );
        }
        slab(m, s * 19.05, 3.1, 19., 0.12, 0.019, 0xe8e4d6);
        // Accessible bays by the plaza, as painted wheelchairs.
        let q = V(s * 13.65, 0.2);
        slab(m, q.0, q.1, 2.2, 2.6, 0.018, 0x2464a8);
        m.ring(q + V(-0.1, 0.35), 0.026, 0.55, 0.13, CREAM, 18);
        slab(m, q.0 - 0.2, q.1 - 0.35, 0.16, 1., 0.033, CREAM);
        slab(m, q.0 + 0.15, q.1 + 0.05, 0.7, 0.14, 0.033, CREAM);
        m.drum(q + V(-0.2, -1.), 0.026, 0.006, 0.17, CREAM, 12);
        // Traffic arrows in the aisles.
        for (x, z, f) in [
            (8., 7.6, 1.),
            (20., 12.2, -1.),
            (3.5, 15.6, 1.),
            (27., 13., -1.),
        ] {
            let (x, f) = (x * s, f * s);
            slab(m, x, z, 1.6, 0.2, 0.015, 0xe8e4d6);
            m.tri(
                [x + f * 1.5, 0.015, z],
                [x + f * 0.7, 0.015, z - 0.5],
                [x + f * 0.7, 0.015, z + 0.5],
                0xe8e4d6,
                1.,
            );
        }
        // Concrete stops at the head of every bay.
        for i in 0..7 {
            for z in [2.75, 3.45] {
                m.bx(
                    [s * (10.95 + i as f32 * 2.7), 0.06, z],
                    [1.7, 0.12, 0.2],
                    0xb9b2a6,
                );
            }
        }
        // Zebra from the lot to the fountain.
        for i in 0..6 {
            slab(
                m,
                s * (0.4 + i as f32 * 0.8),
                -5.2,
                0.42,
                1.8,
                0.012,
                0xe8e4d6,
            );
        }
        slab(m, s * 28., 6., 0.7, 0.7, 0.012, 0x2b2b30);
        for i in -2..=2 {
            slab(m, s * 28. + i as f32 * 0.13, 6., 0.05, 0.6, 0.018, 0x92a1a6);
        }
    }
    // Worn and patched asphalt.
    wear(m, 90, V(-38., -4.5), V(76., 24.));
    for (x, z, w, d) in [
        (-24., 5.5, 5., 3.),
        (7.5, 14.5, 3.4, 5.),
        (28.5, 1., 4., 6.),
        (-7., 17., 6., 2.4),
    ] {
        slab(m, x, z, w, d, 0.0025, 0x454853);
    }
}
pub(super) fn restaurant(m: &mut Mesh) {
    m.bx([0., 4., -23.5], [28., 8., 9.], PINK);
    // Flat roof behind the parapet, with the kitchen's machinery.
    m.bx([0., 8.02, -25.], [27., 0.1, 6.], 0x8d8078);
    for i in 0..8 {
        m.bx(
            [i as f32 * 3.6 - 12.6, 8.09, -24.],
            [0.08, 0.08, 7.6],
            0x6d625e,
        );
    }
    for (x, z, y) in [
        (-11., -24.8, 8.1),
        (-6.6, -24.8, 8.1),
        (6.6, -24.8, 8.1),
        (11., -24.8, 8.1),
    ] {
        skylight(m, x, z, y);
    }
    for s in [-1., 1.] {
        let o = [s * 8.5, 0., -19.];
        m.bx([s * 8.5, 0.3, -18.95], [11., 0.6, 0.3], TILE);
        m.bx([s * 8.5, 4.35, -18.93], [11.1, 0.24, 0.34], CREAM);
        m.bx([s * 8.5, 7.9, -18.9], [11.2, 0.3, 0.46], CREAM);
        for i in 0..28 {
            m.bx(
                [s * (3.2 + i as f32 * 0.4), 7.62, -18.86],
                [0.18, 0.24, 0.24],
                CREAM,
            );
        }
        // Ground-floor windows under a clay-tile roof, niches between pilasters.
        for i in 0..5 {
            let at = plus(o, [i as f32 * 2.2 - 4.4, 0.95, 0.]);
            let lit = (i + usize::from(s > 0.)) % 3 != 1;
            m.rigid(at, |m| window(m, at, X, 1.15, 2.05, lit));
        }
        tiles(m, [s * 8.5, 4.2, -18.95], X, 10.8, 1.1, 0.62);
        for i in 0..6 {
            let u = i as f32 * 2.2 - 5.5;
            block(m, o, X, (u, 2.2, 0.14), [0.42, 4.2, 0.34], CREAM);
            block(m, o, X, (u, 3.4, 0.62), [0.16, 0.16, 0.9], 0x6a4e39);
            let at = plus(o, [u, 2.55, 0.42]);
            m.rigid(at, |m| {
                m.bx(plus(at, [0., 0.17, 0.]), [0.2, 0.34, 0.2], WARM)
            });
        }
        // The west and east ends.
        let side = [s * 14., 0., -21.4];
        let d = if s < 0. { WEST } else { V(0., -1.) };
        for u in [-1.2, 1.2] {
            for (y, h) in [(1., 2.05), (5.05, 1.6)] {
                let at = plus(side, [0., y, u]);
                m.rigid(at, |m| window(m, at, d, 1.1, h, (u > 0.) == (y < 2.)));
            }
        }
        block(m, side, d, (0., 4.35, 0.1), [4.9, 0.24, 0.3], CREAM);
        block(m, side, d, (0., 7.9, 0.1), [4.9, 0.3, 0.4], CREAM);
        // Scalloped mission parapet.
        gable(m, [s * 8.5, 8., -19.1], X, 11., 0.5, |u| {
            let u = u.abs();
            if u < 0.4 {
                1.1 + 1.25 * (1. - (u / 0.4).powi(2)).sqrt()
            } else if u < 0.62 {
                1.1
            } else {
                0.35 + 0.75
                    * (1. - ((u - 0.62) / 0.38).powi(2)).max(0.).sqrt()
                    * f32::from(u < 0.97)
            }
        });
        for x in [3.4, 13.6] {
            finial(m, V(s * x, -19.3), 8.3, 1.);
        }
    }
    // The name on the west wing, the menu's four words on the east.
    let o = [-8.5, 6.05, -18.9];
    m.rigid(SIGN, |m| {
        block(m, o, X, (0., 0., 0.08), [10.7, 2.5, 0.2], CREAM);
        block(m, o, X, (0., 0., 0.16), [10.4, 2.24, 0.2], 0x4d0c2c);
        lettering(m, [-8.75, 6.05, -18.6], X, "CASA BONITA", 0.146, 0xffe2a0);
    });
    let o = [8.5, 0., -19.];
    for i in 0..5 {
        let at = plus(o, [i as f32 * 2.2 - 4.4, 5.05, 0.]);
        m.rigid(at, |m| window(m, at, X, 1.05, 1.6, i % 2 == 0));
    }
    // Rosettes in both gables.
    for s in [-1., 1.] {
        let c = V(s * 8.5, 9.35);
        m.rigid([c.0, c.1, -19.1], |m| {
            for (r, out, k) in [(0.6, 0.06, CREAM), (0.44, 0.1, ROSE), (0.18, 0.14, GILT)] {
                for i in 0..20 {
                    let v = |i: usize| V(r, 0.).rot(i as f32 * TAU / 20.);
                    let (a, b) = (c + v(i), c + v(i + 1));
                    let z = -19.1 + out;
                    m.tri([c.0, c.1, z], [a.0, a.1, z], [b.0, b.1, z], k, 1.);
                }
            }
        });
    }
}
pub(super) fn ledge(m: &mut Mesh, c: V, y: f32, w: f32) {
    m.bx(pt(c, y), [w + 0.3, 0.2, w + 0.3], CREAM);
    m.bx(pt(c, y + 0.22), [w + 0.7, 0.26, w + 0.7], CREAM);
    m.bx(pt(c, y + 0.42), [w + 0.4, 0.14, w + 0.4], TILE);
}
pub(super) fn tower(m: &mut Mesh) {
    let c = V(0., -20.);
    m.bx(pt(c, 6.), [5.8, 12., 5.8], PINK);
    m.bx(pt(c, 0.35), [6.05, 0.7, 6.05], TILE);
    ledge(m, c, 5.75, 5.8);
    ledge(m, c, 11.7, 5.8);
    for (x, z) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)] {
        for i in 0..19 {
            let w = if i % 2 == 0 { 0.72 } else { 0.5 };
            let y = 0.95 + i as f32 * 0.58;
            if (5.4..6.2).contains(&y) {
                continue;
            }
            m.bx(
                pt(c + V(x * (2.96 - w / 2.), z * (2.96 - w / 2.)), y),
                [w, 0.5, w],
                CREAM,
            );
        }
        finial(m, c + V(x * 2.75, z * 2.75), 12.2, 1.15);
    }
    // Carved portal: studded doors between twisted columns.
    let o = [0., 0., -17.1];
    block(m, o, X, (0., 2.65, 0.06), [4.4, 5.3, 0.2], CREAM);
    arch(m, plus(o, [0., 0., 0.14]), X, 2.3, 4., 0x67442e, 0xf3d9b8);
    for i in -3..=3 {
        block(
            m,
            o,
            X,
            (i as f32 * 0.33, 1.6, 0.2),
            [0.05, 3.2, 0.06],
            0x3c2418,
        );
        for y in [0.7, 1.5, 2.3] {
            block(
                m,
                o,
                X,
                (i as f32 * 0.33 + 0.16, y, 0.22),
                [0.09, 0.09, 0.08],
                GILT,
            );
        }
    }
    block(m, o, X, (0., 1.5, 0.22), [0.09, 3., 0.09], IRON);
    for s in [-1., 1.] {
        for i in 0..22 {
            let y = 0.55 + i as f32 * 0.17;
            m.oriented(
                [s * 1.82, y, -16.82],
                [0.3, 0.17, 0.3],
                if i % 2 == 0 { CREAM } else { 0xf0b9b4 },
                X.rot(i as f32 * 0.42),
            );
        }
        m.bx([s * 1.82, 0.24, -16.8], [0.5, 0.48, 0.5], CREAM);
        m.bx([s * 1.82, 4.38, -16.8], [0.54, 0.24, 0.54], CREAM);
        m.bx([s * 2.55, 2.75, -16.85], [0.26, 0.5, 0.26], WARM);
        m.bx([s * 2.55, 3.07, -16.85], [0.34, 0.12, 0.34], IRON);
    }
    m.bx([0., 4.62, -16.85], [4.5, 0.24, 0.6], CREAM);
    // Upper windows on the faces we see, with little balconies.
    for (o, d) in [([0., 7.3, -17.1], X), ([-2.9, 7.3, -20.], WEST)] {
        block(m, o, d, (0., 1.6, 0.04), [3., 3.9, 0.12], 0xf7b3b4);
        window(
            m,
            plus(on(o, d, 0., 0., 0.08), [0., 0., 0.]),
            d,
            1.5,
            2.9,
            true,
        );
        block(m, o, d, (0., -0.25, 0.42), [2.7, 0.2, 0.9], CREAM);
        for i in -5..=5 {
            block(
                m,
                o,
                d,
                (i as f32 * 0.25, 0.2, 0.8),
                [0.05, 0.7, 0.05],
                IRON,
            );
        }
        block(m, o, d, (0., 0.55, 0.8), [2.6, 0.08, 0.1], IRON);
        for u in [-1.75, 1.75] {
            block(m, o, d, (u, 1.5, 0.08), [0.3, 3.8, 0.24], CREAM);
        }
    }
    for y in [2., 4.] {
        window(m, [-2.9, y - 0.9, -20.], WEST, 0.9, 1.4, y > 3.);
    }
    // The belfry and dome keep their proportions, so the tower stays a tower
    // however wide its base grows.
    m.rigid(pt(c, 12.1), |m| crown(m, c));
}
pub(super) fn crown(m: &mut Mesh, c: V) {
    // Belfry, open on four sides.
    let (w, y) = (4.5, 12.2);
    m.bx(pt(c, y + 0.2), [w + 0.2, 0.5, w + 0.2], CREAM);
    for (x, z) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)] {
        m.bx(
            pt(c + V(x, z) * (w / 2. - 0.5), y + 2.),
            [1., 3.8, 1.],
            PINK,
        );
        for (dx, dz) in [(0., 0.5), (-0.5, 0.)] {
            m.bx(
                pt(
                    c + V(x * (w / 2. - 0.5) + dx, z * (w / 2. - 0.5) + dz),
                    y + 2.,
                ),
                [0.42, 3.6, 0.42],
                CREAM,
            );
        }
        spike(m, c + V(x, z) * (w / 2. - 0.15), 16.6, 0.9);
    }
    for d in [X, WEST, V(-1., 0.), V(0., -1.)] {
        let o = on(pt(c, y), d, 0., 0., w / 2.);
        for i in 0..12 {
            let v = |i: usize| V(1.25, 0.).rot(PI * i as f32 / 12.);
            let (a, b) = (v(i), v(i + 1));
            let f = |v: V, out: f32| on(o, d, v.0, 2.2 + v.1, out);
            for out in [0., -0.6] {
                m.quad(
                    [
                        f(a, out),
                        f(b, out),
                        on(o, d, b.0, 4., out),
                        on(o, d, a.0, 4., out),
                    ],
                    PINK,
                    1.,
                );
            }
            m.quad(
                [f(a, 0.1), f(b, 0.1), f(b * 1.14, 0.1), f(a * 1.14, 0.1)],
                CREAM,
                1.,
            );
            m.quad([f(a, 0.1), f(b, 0.1), f(b, -0.6), f(a, -0.6)], CREAM, 1.);
        }
        block(m, o, d, (0., 0.95, -0.1), [2.5, 0.12, 0.12], CREAM);
        for i in -4..=4 {
            block(
                m,
                o,
                d,
                (i as f32 * 0.29, 0.65, -0.1),
                [0.1, 0.6, 0.1],
                CREAM,
            );
        }
    }
    gloss(m, |m| {
        let bell = [
            (2.9, 0.1),
            (2.75, 0.4),
            (2.2, 0.55),
            (1.55, 0.7),
            (1.3, 0.95),
        ];
        lathe(m, c, &bell.map(|(h, r)| (y + h, r)), 0xc98b2c, 18);
        ball(m, pt(c, y + 1.25), 0.17, IRON);
    });
    m.bx(pt(c, y + 3.1), [3.6, 0.2, 0.2], 0x6a4e39);
    ledge(m, c, 16.2, w);
    // Drum, gilded dome, lantern and the figure of Cuauhtemoc with his spear.
    lathe(
        m,
        c,
        &[(16.7, 1.9), (17.1, 1.9), (17.1, 1.7), (18.7, 1.7)],
        PINK,
        24,
    );
    for i in 0..8 {
        let d = X.rot(i as f32 * TAU / 8.);
        arch(
            m,
            on(pt(c, 17.25), d, 0., 0., 1.66),
            d,
            0.62,
            1.2,
            WARM,
            CREAM,
        );
        let q = c + X.rot((i as f32 + 0.5) * TAU / 8.) * 1.76;
        m.drum(q, 17.1, 1.6, 0.12, CREAM, 8);
    }
    lathe(
        m,
        c,
        &[(18.65, 1.7), (18.7, 2.15), (18.9, 2.2), (19., 1.95)],
        CREAM,
        32,
    );
    gloss(m, |m| {
        let dome: [_; 10] = std::array::from_fn(|i| {
            let a = i as f32 / 9. * 1.36;
            (19. + 2.05 * a.sin(), 1.9 * a.cos())
        });
        lathe(m, c, &dome, GILT, 32);
        for i in 0..12 {
            let d = X.rot(i as f32 * TAU / 12.);
            for w in dome.windows(2) {
                rod(
                    m,
                    pt(c + d * w[0].1, w[0].0 + 0.03),
                    pt(c + d * w[1].1, w[1].0 + 0.03),
                    0.13,
                    0xd98a14,
                );
            }
        }
        lathe(
            m,
            c,
            &[
                (20.9, 0.55),
                (21.1, 0.6),
                (21.15, 0.38),
                (21.6, 0.36),
                (21.65, 0.52),
                (21.8, 0.5),
                (21.8, 0.),
            ],
            GILT,
            14,
        );
        let y = 21.8;
        for s in [-1., 1.] {
            rod(
                m,
                [s * 0.2, y, -20.],
                [s * 0.25, y + 1.050, -20.],
                0.17,
                GILT,
            );
        }
        lathe(
            m,
            c,
            &[
                (y + 0.750, 0.450),
                (y + 1.125, 0.300),
                (y + 1.800, 0.405),
                (y + 1.980, 0.150),
            ],
            GILT,
            10,
        );
        ball(m, pt(c, y + 2.205), 0.25, GILT);
        rod(
            m,
            [0.330, y + 1.725, -20.],
            [0.825, y + 1.950, -19.9],
            0.11,
            GILT,
        );
        rod(
            m,
            [-0.330, y + 1.725, -20.],
            [-0.630, y + 1.125, -19.8],
            0.11,
            GILT,
        );
        rod(
            m,
            [0.930, y + 0.150, -19.9],
            [0.750, y + 3.600, -19.9],
            0.09,
            GILT,
        );
        for i in -4..=4 {
            let a = i as f32 * 0.32;
            rod(
                m,
                pt(c, y + 2.250),
                [0.93 * a.sin(), y + 2.250 + 0.93 * a.cos(), -20.08],
                0.1,
                if i % 2 == 0 { GILT } else { TEAL },
            );
        }
        lathe(
            m,
            V(-0.63, -19.6),
            &[(y + 0.750, 0.), (y + 0.825, 0.390), (y + 0.930, 0.)],
            GILT,
            12,
        );
    });
}
/// The old stone fountain, shipped from Mexico in pieces.
pub(super) fn fountain(m: &mut Mesh) {
    let c = V(0., -10.6);
    let (w, st) = (5.6, 0xe5d2b8);
    for s in [-1., 1.] {
        m.bx(pt(c + V(0., s * 2.55), 0.55), [w, 1.1, 0.5], st);
        m.bx(pt(c + V(s * 2.55, 0.), 0.55), [0.5, 1.1, w], st);
        m.bx(pt(c + V(0., s * 2.52), 1.13), [w + 0.1, 0.14, 0.62], CREAM);
        m.bx(pt(c + V(s * 2.52, 0.), 1.13), [0.62, 0.14, w + 0.1], CREAM);
    }
    m.bx(pt(c, 0.12), [w + 0.24, 0.24, w + 0.24], CREAM);
    slab(m, c.0, c.1, 4.7, 4.7, 1.02, 0x428c9c);
    gloss(m, |m| talavera(m, c, w, w, 0.6));
    for i in 0..4 {
        let q = c + V(3.56, 0.).rot(PI / 4. + i as f32 * PI / 2.);
        lathe(
            m,
            q,
            &[
                (1.2, 0.2),
                (1.3, 0.12),
                (1.45, 0.34),
                (1.7, 0.38),
                (1.72, 0.),
            ],
            TILE,
            12,
        );
        agave(m, q, 1.7, 0.5);
    }
    m.bx(pt(c, 0.95), [1.6, 1.9, 1.6], st);
    m.bx(pt(c, 1.9), [1.75, 0.16, 1.75], CREAM);
    m.rigid(pt(c, 1.9), |m| {
        lathe(
            m,
            c,
            &[
                (1.9, 0.5),
                (2.1, 0.3),
                (2.3, 0.42),
                (2.55, 1.3),
                (2.75, 1.45),
                (2.8, 1.35),
                (2.72, 0.),
            ],
            st,
            24,
        );
        lathe(
            m,
            c,
            &[
                (2.7, 0.3),
                (3.1, 0.18),
                (3.3, 0.3),
                (3.5, 0.72),
                (3.62, 0.76),
                (3.58, 0.),
            ],
            st,
            20,
        );
        lathe(
            m,
            c,
            &[(3.55, 0.16), (3.9, 0.1), (4., 0.2), (4.2, 0.2), (4.5, 0.)],
            CREAM,
            12,
        );
        m.drum(c, 2.74, 0.02, 1.3, 0xb8efed, 24);
        m.drum(c, 3.59, 0.02, 0.68, 0xb8efed, 20);
    });
}
/// Broken rock around a solid core. `open` keeps a gap in the middle of the front.
pub(super) fn crag(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, open: f32) {
    let (nx, nz, rows) = (11, 8, 9);
    let n = 2 * (nx + nz);
    // Walk around the footprint, pushing every point of the face in or out.
    let at = |i: usize, j: usize| -> Pt {
        let i = i % n;
        let (u, v) = match i {
            i if i < nx => (i as f32 / nx as f32, 1.),
            i if i < nx + nz => (1., 1. - (i - nx) as f32 / nz as f32),
            i if i < 2 * nx + nz => (1. - (i - nx - nz) as f32 / nx as f32, 0.),
            i => (0., (i - 2 * nx - nz) as f32 / nz as f32),
        };
        let (x, z) = ((u - 0.5) * w, (v - 0.5) * d);
        let y = j as f32 / rows as f32;
        let seed = (i * 31 + j * 57) as f32 + p.0;
        let mouth = i > 0 && i < nx && x.abs() < open + 0.4 && y < 0.8;
        let dent = if mouth {
            0.2
        } else {
            0.5 * dice(seed) * (0.5 + 0.5 * y)
        };
        let q = V(x * (1. - dent * 2. / w), z * (1. - dent * 2. / d));
        let edge = if j == 0 || j == rows {
            0.
        } else {
            dice(seed + 9.) - 0.5
        };
        pt(p + q, h * y + edge * 0.45)
    };
    let ks = [0xac6948, 0xa66143, 0xc65d39, 0xac6948];
    for j in 0..rows {
        for i in 0..n {
            let k = ks[(dice((i * 7 + j * 13) as f32) * 3.99) as usize];
            let shade = 0.86 + 0.24 * dice((i + j * 77) as f32);
            m.tri(at(i, j), at(i + 1, j), at(i + 1, j + 1), k, shade);
            m.tri(at(i, j), at(i + 1, j + 1), at(i, j + 1), k, shade * 0.94);
        }
    }
    for i in 0..n {
        m.tri(pt(p, h), at(i, rows), at(i + 1, rows), 0xac6948, 0.95);
    }
    // Boulders around the foot, scrub on top.
    for i in 0..12 {
        let c = at(i * n / 12 + 1, 0);
        let q = V(c[0], c[2]);
        if (q.0 - p.0).abs() < open + 0.5 && q.1 > p.1 {
            continue;
        }
        let r = 0.22 + 0.25 * dice(i as f32 + p.0);
        lathe(
            m,
            q,
            &[
                (0., r),
                (r * 0.7, r * 0.95),
                (r * 1.25, r * 0.5),
                (r * 1.35, 0.),
            ],
            0xa66143,
            6,
        );
    }
    for i in 0..7 {
        let q = p + V(
            (dice(i as f32 + p.0) - 0.5) * (w - 1.6),
            -d * (0.1 + 0.25 * dice(i as f32)),
        );
        agave(m, q, h - 0.02, 0.5 + 0.3 * dice(i as f32 + 3.));
    }
}
pub(super) fn cliff(m: &mut Mesh, p: V, w: f32, d: f32) {
    crag(m, p, w, d, 6., 0.);
    let front = p.1 + d / 2.;
    // The fall comes over a notch at the top, beside the divers' ledge.
    slab(m, p.0 + 0.9, front - 1.2, 1.9, 2.5, 6.015, 0x428c9c);
    m.quad(
        [
            [p.0 - 0.05, 6., front + 0.1],
            [p.0 + 1.85, 6., front + 0.1],
            [p.0 + 2.05, 1.1, front + 0.3],
            [p.0 - 0.25, 1.1, front + 0.3],
        ],
        0xb8efed,
        1.,
    );
    m.bx([p.0 - 1.7, 5.94, front + 0.35], [1.1, 0.14, 1.5], 0xbb8851);
    for s in [-1., 1.] {
        rod(
            m,
            [p.0 - 1.7 + s * 0.5, 6., front - 0.35],
            [p.0 - 1.7 + s * 0.5, 6.9, front - 0.35],
            0.07,
            0x6a4e39,
        );
    }
    palm(m, p + V(-2.4, -1.), 5.9, 3.);
    palm(m, p + V(2.5, -1.2), 5.9, 2.4);
    for x in [-2.9, 2.75] {
        m.rigid([p.0 + x, 2.6, front], |m| {
            rod(
                m,
                [p.0 + x, 2.6, front + 0.02],
                [p.0 + x, 3.5, front + 0.24],
                0.09,
                0x6a4e39,
            );
            ball(m, [p.0 + x, 3.6, front + 0.26], 0.16, 0xff8531);
        });
    }
}
pub(super) fn pool(m: &mut Mesh, p: V, w: f32, d: f32) {
    slab(m, p.0, p.1, w - 0.6, d - 0.5, 1.1, 0x428c9c);
    m.bx(pt(p, 0.5), [w - 0.6, 1., d - 0.5], 0x7a4a36);
    for (dir, len, out) in [(X, w, d / 2.), (WEST, d, w / 2.), (V(0., -1.), d, w / 2.)] {
        let n = (len / 0.75) as i32;
        for i in 0..n {
            let u = (i as f32 + 0.5) * len / n as f32 - len / 2.;
            let k = [0xac6948, 0xa66143, 0xc76842][(dice(u + out) * 2.99) as usize];
            block(
                m,
                pt(p, 0.),
                dir,
                (u, 0.6 - 0.08 * dice(u), out - 0.26),
                [len / n as f32 + 0.04, 1.2 - 0.16 * dice(u), 0.5],
                k,
            );
        }
    }
}
pub(super) fn cave(m: &mut Mesh, p: V, w: f32, d: f32, name: &str) {
    crag(m, p, w, d, 6., 1.35);
    let o = pt(p + V(0., d / 2.), 0.);
    // A timbered mouth, a lantern, and something watching from inside.
    arch(m, plus(o, [0., 0., -0.22]), X, 2.5, 3.5, NIGHT, 0x8a4a30);
    for s in [-1., 1.] {
        block(m, o, X, (s * 1.5, 1.8, 0.05), [0.32, 3.6, 0.34], 0x67442e);
    }
    block(m, o, X, (0., 3.72, 0.1), [3.7, 0.34, 0.42], 0x603e26);
    let at = plus(o, [-1.05, 2.9, 0.3]);
    m.rigid(at, |m| {
        m.bx(plus(at, [0., 0.2, 0.]), [0.24, 0.4, 0.24], 0xffb038)
    });
    let at = plus(o, [0.4, 1.7, -0.12]);
    m.rigid(at, |m| {
        for s in [-1., 1.] {
            block(m, at, X, (s * 0.16, 0.05, 0.), [0.14, 0.08, 0.04], 0xffce36);
        }
    });
    m.rigid(plus(o, [0., 4.1, 0.2]), |m| {
        for (i, k) in [0x67442e, 0x6a4e39, 0x603e26].into_iter().enumerate() {
            block(
                m,
                o,
                X,
                (0., 4.32 + i as f32 * 0.5, 0.2),
                [5.4 - i as f32 * 0.2, 0.47, 0.14],
                k,
            );
        }
        lettering(m, plus(o, [0., 5.06, 0.3]), X, name, 0.07, 0xffdd84);
        lettering(m, plus(o, [0., 4.33, 0.3]), X, "CAVE", 0.045, 0xffdd84);
    });
    palm(m, p + V(-2.4, -1.3), 5.9, 2.6);
}
pub(super) fn crate_box(m: &mut Mesh, p: V, h: f32, w: f32) {
    m.bx(pt(p, h / 2.), [w, h, w], 0xbb8851);
    for (d, s) in [(X, 1.), (WEST, 1.)] {
        for (u, y, l, t) in [
            (0., 0.08, w, 0.16),
            (0., h - 0.08, w, 0.16),
            (-w / 2. + 0.08, h / 2., 0.16, h),
            (w / 2. - 0.08, h / 2., 0.16, h),
        ] {
            block(
                m,
                pt(p, 0.),
                d,
                (u, y, s * w / 2. + 0.02),
                [l + 0.03, t, 0.07],
                0x6a4e39,
            );
        }
    }
}
pub(super) fn loot(m: &mut Mesh, p: V, w: f32, d: f32) {
    // Crates at the ends, open chests of coins between them.
    m.bx(pt(p, 0.5), [w - 0.3, 1., d - 0.3], 0x67442e);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            crate_box(m, p + V(x * (w / 2. - 0.78), z * (d / 2. - 0.78)), 1.2, 1.5);
        }
    }
    for z in [-1., 1.] {
        for x in [-0.85, 0.85] {
            let q = p + V(x, z * (d / 2. - 0.65));
            m.bx(pt(q, 0.5), [1.55, 1., 1.2], 0x8a2f2a);
            for u in [-0.6, 0., 0.6] {
                m.bx(pt(q + V(u, 0.), 0.5), [0.14, 1.04, 1.26], GILT);
            }
            m.bx(pt(q, 1.02), [1.6, 0.14, 1.25], GILT);
            gloss(m, |m| {
                for i in 0..22 {
                    let n = i as f32 + x;
                    let at = q + V((dice(n) - 0.5) * 1.2, (dice(n + 40.) - 0.5) * 0.85);
                    m.drum(
                        at,
                        1.06 + 0.1 * dice(n + 9.),
                        0.05,
                        0.15,
                        if i % 5 == 0 { 0xe8eef2 } else { GILT },
                        8,
                    );
                }
                ball(m, pt(q + V(0.3, 0.1), 1.15), 0.13, 0xd0204a);
                ball(m, pt(q + V(-0.35, -0.1), 1.15), 0.12, 0x20a070);
            });
        }
    }
    barrel(m, p + V(0., d / 2. - 0.3), 0., 1.15);
}
/// A mariachi in a charro suit, seen from the plaza.
pub(super) fn mariachi(m: &mut Mesh, q: V, y: f32, part: usize) {
    let suit = [0x22202c, 0x7a1f34, 0x22202c][part];
    let at = |x: f32, h: f32, z: f32| [q.0 + x, y + h, q.1 + z];
    for s in [-1., 1.] {
        rod(m, at(s * 0.13, 0., 0.), at(s * 0.1, 0.72, 0.), 0.19, suit);
        rod(
            m,
            at(s * 0.2, 0.05, 0.08),
            at(s * 0.17, 0.7, 0.08),
            0.04,
            0xe8eef2,
        );
    }
    m.bx(at(0., 0.95, 0.), [0.46, 0.55, 0.28], suit);
    m.bx(at(0., 0.98, 0.15), [0.16, 0.44, 0.05], CREAM);
    m.bx(at(0., 1.16, 0.18), [0.26, 0.11, 0.06], 0xd9302e);
    ball(m, at(0., 1.4, 0.), 0.16, 0xb87850);
    let p = q;
    lathe(
        m,
        p,
        &[
            (y + 1.56, 0.38),
            (y + 1.48, 0.32),
            (y + 1.52, 0.17),
            (y + 1.76, 0.1),
            (y + 1.78, 0.),
        ],
        0xf0dcae,
        16,
    );
    lathe(m, p, &[(y + 1.565, 0.4), (y + 1.6, 0.38)], GILT, 16);
    match part {
        0 => {
            // guitarron
            for (x, h, r) in [(-0.14, 0.82, 0.25), (0.1, 0.92, 0.2)] {
                for i in 0..14 {
                    let v = |i: usize| V(r, 0.).rot(i as f32 * TAU / 14.);
                    let (a, b) = (v(i), v(i + 1));
                    m.tri(
                        at(x, h, 0.3),
                        at(x + a.0, h + a.1, 0.3),
                        at(x + b.0, h + b.1, 0.3),
                        0xe4a566,
                        1.,
                    );
                    m.quad(
                        [
                            at(x + a.0, h + a.1, 0.3),
                            at(x + b.0, h + b.1, 0.3),
                            at(x + b.0, h + b.1, 0.12),
                            at(x + a.0, h + a.1, 0.12),
                        ],
                        0x67442e,
                        1.,
                    );
                }
            }
            rod(m, at(0.2, 0.96, 0.3), at(0.72, 1.18, 0.3), 0.08, 0x67442e);
            rod(m, at(-0.28, 1.15, 0.), at(-0.2, 0.85, 0.34), 0.12, suit);
            rod(m, at(0.28, 1.15, 0.), at(0.52, 1.08, 0.3), 0.12, suit);
        }
        1 => {
            rod(m, at(0.05, 1.34, 0.18), at(0.12, 1.36, 0.72), 0.07, GILT);
            rod(m, at(0.12, 1.36, 0.72), at(0.14, 1.37, 0.86), 0.24, GILT);
            for s in [-1., 1.] {
                rod(m, at(s * 0.28, 1.12, 0.), at(0.08, 1.3, 0.42), 0.12, suit);
            }
        }
        _ => {
            rod(m, at(0.08, 1.2, 0.16), at(0.42, 1.18, 0.34), 0.17, 0xbb7244);
            rod(
                m,
                at(0.42, 1.18, 0.34),
                at(0.68, 1.17, 0.46),
                0.06,
                0x603e26,
            );
            rod(m, at(0.05, 1.05, 0.5), at(0.6, 1.4, 0.1), 0.035, CREAM);
            rod(m, at(0.28, 1.12, 0.), at(0.62, 1.12, 0.4), 0.12, suit);
            rod(m, at(-0.28, 1.12, 0.), at(0.02, 1.02, 0.5), 0.12, suit);
        }
    }
}
/// A tiled pavilion: the mariachi bandstand, or the sopapilla counter.
pub(super) fn stand(m: &mut Mesh, p: V, w: f32, d: f32, music: bool) {
    let k = if music { TEAL } else { 0xe8732c };
    m.bx(pt(p, 0.22), [w, 0.44, d], CREAM);
    m.bx(pt(p + V(0., -d / 2. + 0.12), 1.5), [w - 0.1, 2.6, 0.2], k);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (w / 2. - 0.16), z * (d / 2. - 0.16)), 1.4),
                [0.26, 2.4, 0.26],
                CREAM,
            );
        }
        m.bx(
            pt(p + V(x * (w / 2. - 0.14), 0.), 0.75),
            [0.14, 0.7, d - 0.3],
            k,
        );
    }
    if music {
        // Open rafters, so the band can be seen from above.
        for z in [-1., 0., 1.] {
            m.bx(
                pt(p + V(0., z * (d / 2. - 0.14)), 2.94),
                [w, 0.22, 0.2],
                0x6a4e39,
            );
        }
        for i in 0..=5 {
            let x = (i as f32 / 5. - 0.5) * (w - 0.16);
            m.bx(pt(p + V(x, 0.), 3.12), [0.1, 0.16, d + 0.3], 0xbb7244);
        }
    } else {
        m.bx(pt(p, 3.02), [w - 0.2, 0.34, d - 0.2], CREAM);
        m.bx(pt(p, 3.12), [w - 0.6, 0.16, d - 0.6], TILE);
    }
    for (dir, len, out) in [(X, w, d / 2.), (WEST, d, w / 2.)] {
        if !music {
            tiles(
                m,
                on(pt(p, 3.14), dir, 0., 0., out - 0.42),
                dir,
                len + 0.3,
                0.62,
                0.42,
            );
        }
        // Bulbs under the eaves.
        let n = (len / 0.45) as i32;
        for i in 0..=n {
            let at = on(pt(p, 2.5), dir, (i - n / 2) as f32 * 0.45, 0., out + 0.02);
            m.rigid(at, |m| m.bx(at, [0.1; 3], 0xffdd84));
        }
    }
    let front = d / 2.;
    if music {
        gloss(m, |m| {
            for (i, x) in [-1.3, 0.05, 1.35].into_iter().enumerate() {
                let q = p + V(x, 0.35);
                m.rigid(pt(q, 0.44), |m| {
                    let start = m.0.len();
                    mariachi(m, q, 0.44, i);
                    // Small enough to stand under the rafters in both sizes.
                    for v in m.0[start..].chunks_exact_mut(6) {
                        for (v, o) in v.iter_mut().zip(pt(q, 0.44)) {
                            *v = o + (*v - o) * 0.86;
                        }
                    }
                });
            }
        });
        for i in 0..9 {
            // Paper fans on the back wall.
            let x = i as f32 * 0.5 - 2.;
            let at = pt(p + V(x, -front + 0.25), 1.9 + 0.1 * (i % 2) as f32);
            let k = [0xd9302e, 0xffc53d, CREAM][i % 3];
            m.rigid(at, |m| {
                block(m, at, X, (0., 0.17, 0.), [0.34, 0.34, 0.05], k)
            });
        }
        m.bx(
            pt(p + V(0., front - 0.06), 0.24),
            [w - 0.6, 0.3, 0.16],
            0xd9302e,
        );
        return;
    }
    m.bx(
        pt(p + V(0., front - 0.45), 0.8),
        [w - 0.4, 1.1, 0.8],
        0xf6c7b5,
    );
    m.bx(
        pt(p + V(0., front - 0.45), 1.38),
        [w - 0.3, 0.1, 0.95],
        0xe4a566,
    );
    gloss(m, |m| talavera(m, p, w - 0.5, d - 0.1, 0.8));
    for x in [-1.5, -0.5, 1.2] {
        plate(m, p + V(x, front - 0.4), 1.44, 1.2);
    }
    honey(m, p + V(0.4, front - 0.4), 1.44, 1.6);
    m.rigid(pt(p + V(0., front + 0.3), 2.65), |m| {
        m.bx(
            pt(p + V(0., front + 0.3), 3.),
            [w - 0.5, 0.7, 0.1],
            0x7a1f34,
        );
        lettering(
            m,
            pt(p + V(0., front + 0.38), 3.),
            X,
            "SOPAPILLAS",
            0.064,
            0xffe9b0,
        );
    });
}
/// Puffy pillows of fried dough on a plate.
pub(super) fn plate(m: &mut Mesh, q: V, y: f32, s: f32) {
    m.rigid(pt(q, y), |m| {
        gloss(m, |m| {
            lathe(
                m,
                q,
                &[(y, 0.18 * s), (y + 0.04, 0.34 * s), (y + 0.05, 0.)],
                CREAM,
                14,
            )
        });
        for i in 0..3 {
            let c = q + V(0.13 * s, 0.).rot(i as f32 * TAU / 3. + q.0);
            let (y, r) = (y + 0.04 + 0.035 * i as f32, 0.19 * s);
            let d = X.rot(i as f32 * 1.1 + q.1);
            let at = |j: usize| pt(c + d.rot(j as f32 * PI / 2.) * r, y + 0.03);
            for j in 0..4 {
                m.tri(at(j), at(j + 1), pt(c, y + 0.2 * s), 0xe0a04c, 1.);
            }
        }
    });
}
/// The honey bear.
pub(super) fn honey(m: &mut Mesh, q: V, y: f32, s: f32) {
    m.rigid(pt(q, y), |m| {
        gloss(m, |m| {
            let shape = [
                (0., 0.1),
                (0.02, 0.14),
                (0.17, 0.13),
                (0.22, 0.08),
                (0.27, 0.11),
                (0.34, 0.08),
                (0.36, 0.04),
            ];
            lathe(m, q, &shape.map(|(h, r)| (y + h * s, r * s)), 0xe8920c, 10);
            lathe(
                m,
                q,
                &[
                    (y + 0.35 * s, 0.06 * s),
                    (y + 0.44 * s, 0.02 * s),
                    (y + 0.46 * s, 0.),
                ],
                0xffd21c,
                8,
            );
            for x in [-0.07, 0.07] {
                ball(m, pt(q + V(x * s, 0.), y + 0.34 * s), 0.035 * s, 0xe8920c);
            }
        });
    });
}
/// Cantina table. Its little flag, raised for more sopapillas, moves in `live`.
pub(super) fn table(m: &mut Mesh, p: V, w: f32, d: f32) {
    let k = if p.1 < -5. { TEAL } else { 0xd9483b };
    m.bx(pt(p, 1.13), [w, 0.14, d], 0xe89452);
    m.bx(pt(p, 1.135), [w * 0.36, 0.15, d + 0.03], k);
    m.bx(pt(p, 0.55), [w - 0.5, 1.02, d - 0.5], 0x67442e);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (w / 2. - 0.14), z * (d / 2. - 0.14)), 0.53),
                [0.2, 1.06, 0.2],
                k,
            );
        }
        // Benches tuck under the edge.
        m.bx(
            pt(p + V(0., x * (d / 2. - 0.1)), 0.55),
            [w - 0.6, 0.1, 0.34],
            0xe4a566,
        );
        plate(m, p + V(x * 0.95, 0.28), 1.21, 1.1);
        m.bx(pt(p + V(x * 0.95, -0.42), 1.22), [0.6, 0.03, 0.4], 0xb0342f);
    }
    honey(m, p + V(0.3, 0.3), 1.21, 1.);
    gloss(m, |m| {
        lathe(
            m,
            p + V(-0.35, -0.3),
            &[(1.2, 0.13), (1.34, 0.17), (1.35, 0.)],
            0x8c1f1a,
            10,
        )
    });
}
pub(super) fn plaza_wall(m: &mut Mesh, p: V, w: f32, d: f32) {
    m.bx(pt(p, 0.5), [w, 1., d - 0.14], PINK);
    m.bx(pt(p, 0.1), [w + 0.02, 0.2, d], TILE);
    m.bx(pt(p, 1.03), [w, 0.12, d], CREAM);
    let n = (w / 0.2) as i32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * w / n as f32 - w / 2.;
        m.bx(
            pt(p + V(x, 0.), 1.13),
            [0.165, 0.14, d + 0.12],
            if i % 3 == 0 { 0xc4644a } else { TILE },
        );
    }
    // Pierced quatrefoils, dark inside.
    for i in -2..=2 {
        let q = pt(p + V(i as f32, d / 2. - 0.07), 0.58);
        m.rigid(q, |m| {
            for (x, y) in [(0.1, 0.), (-0.1, 0.), (0., 0.1), (0., -0.1)] {
                m.bx(plus(q, [x, y, 0.]), [0.19, 0.19, 0.03], 0x6b2436);
            }
        });
    }
    for x in [-1., 1.] {
        m.bx(
            pt(p + V(x * (w / 2. - 0.3), 0.), 0.55),
            [0.6, 1.1, d],
            CREAM,
        );
    }
}
pub(super) fn cart(m: &mut Mesh, q: V, k: u32) {
    let at = |x: f32, y: f32, z: f32| pt(q + V(x, z), y);
    let (a, b) = (0.5, 1.02);
    for z in [-0.33, 0.33] {
        for y in [0.62, 0.78, 0.94] {
            rod(m, at(-a, y, z), at(a * 0.8, y - 0.03, z * 0.8), 0.035, k);
        }
        for i in 0..5 {
            let x = i as f32 * 0.21 - 0.42;
            rod(m, at(x, 0.5, z * 0.85), at(x, b, z), 0.03, k);
        }
        rod(m, at(-a, 0.2, z), at(-a, b, z), 0.05, k);
        rod(m, at(-a, 0.2, z), at(a * 0.8, 0.2, z * 0.8), 0.05, k);
        for x in [-0.45, 0.36] {
            m.bx(at(x, 0.09, z * 0.9), [0.17, 0.17, 0.07], IRON);
        }
    }
    m.bx(at(0., 0.5, 0.), [0.85, 0.04, 0.56], k);
    rod(
        m,
        at(-a - 0.1, b, -0.36),
        at(-a - 0.1, b, 0.36),
        0.08,
        0xd9302e,
    );
    for y in [0.65, 0.85] {
        rod(m, at(a * 0.8, y, -0.27), at(a * 0.8, y, 0.27), 0.035, k);
    }
}
pub(super) fn carts(m: &mut Mesh, p: V, w: f32, d: f32) {
    slab(m, p.0, p.1, w, d, 0.02, 0x7d7a78);
    let rail = 0x99aebb;
    for z in [-1., 1.] {
        for y in [0.35, 0.72, 1.15] {
            m.bx(pt(p + V(0., z * (d / 2. - 0.05)), y), [w, 0.09, 0.09], rail);
        }
        for i in 0..5 {
            m.bx(
                pt(
                    p + V(
                        i as f32 * (w - 0.1) / 4. - w / 2. + 0.05,
                        z * (d / 2. - 0.05),
                    ),
                    0.6,
                ),
                [0.1, 1.2, 0.1],
                rail,
            );
        }
        for i in 0..9 {
            cart(
                m,
                p + V(i as f32 * 0.42 - 1.62, z * 0.41),
                if i % 4 == 0 { 0x9ca9bb } else { 0x93aabe },
            );
        }
    }
    let q = p + V(-w / 2. + 0.05, 0.);
    m.bx(pt(q, 1.0), [0.08, 0.36, d], 0x2464a8);
}
pub(super) fn wheel(m: &mut Mesh, c: Pt, r: f32, white: bool) {
    m.rigid([c[0], c[1] - r, c[2]], |m| {
        // A disc facing the camera, just proud of the body.
        for (r, z, k) in [
            (r, 0., 0x17171b),
            (r * 0.72, 0.012, if white { 0xf2efe6 } else { 0x17171b }),
            (r * 0.5, 0.024, 0xc9d2d8),
        ] {
            for i in 0..16 {
                let v = |i: usize| V(r, 0.).rot(i as f32 * TAU / 16.);
                let (a, b) = (v(i), v(i + 1));
                m.tri(
                    plus(c, [0., 0., z]),
                    plus(c, [a.0, a.1, z]),
                    plus(c, [b.0, b.1, z]),
                    k,
                    1.,
                );
            }
        }
    });
}
/// Rows of windows, lamps and bumpers shared by everything boxy on wheels.
pub(super) fn boxy(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, k: u32, low: u32) {
    let front = p.1 + d / 2.;
    m.bx(pt(p, h * 0.5 + 0.16), [w - 0.06, h - 0.36, d - 0.1], k);
    m.bx(pt(p, 0.5), [w, 0.34, d], low);
    m.bx(pt(p, h - 0.08), [w - 0.3, 0.16, d - 0.3], CREAM);
    m.bx(pt(p, 0.2), [w - 0.8, 0.3, d - 0.4], IRON);
    for x in [-1., 1.] {
        wheel(
            m,
            [p.0 + x * (w / 2. - 1.25), 0.44, front + 0.015],
            0.44,
            false,
        );
        m.bx(
            pt(p + V(x * (w / 2. - 0.02), 0.), 0.36),
            [0.14, 0.22, d - 0.1],
            0x92a1a6,
        );
        for z in [-0.8, 0.8] {
            m.bx(
                pt(p + V(x * w / 2., z * (d / 2. - 0.2)), 0.72),
                [0.08, 0.2, 0.26],
                if x < 0. { WARM } else { 0xff2727 },
            );
        }
    }
    // Windscreen towards -x.
    m.bx(
        pt(p + V(-w / 2. + 0.02, 0.), h * 0.64),
        [0.08, h * 0.32, d - 0.5],
        0x273846,
    );
}
pub(super) fn taco_truck(m: &mut Mesh, p: V) {
    gloss(m, |m| boxy(m, p, 7., 2.6, 3.2, TEAL, 0xe8486a));
    let o = pt(p + V(0.5, 1.3), 0.);
    // Service window with an awning, shelf and menu.
    block(m, o, X, (0., 1.85, 0.), [3.5, 1.05, 0.08], 0xffce36);
    for u in [-1.1, 0.1, 1.] {
        block(m, o, X, (u, 1.7, 0.06), [0.42, 0.7, 0.04], 0x5b3a30);
    }
    block(m, o, X, (0., 1.28, 0.22), [3.7, 0.08, 0.5], 0x99aebb);
    for i in 0..12 {
        let u = i as f32 * 0.32 - 1.76;
        m.quad(
            [
                on(o, X, u - 0.16, 2.62, 0.02),
                on(o, X, u + 0.16, 2.62, 0.02),
                on(o, X, u + 0.16, 2.3, 0.85),
                on(o, X, u - 0.16, 2.3, 0.85),
            ],
            if i % 2 == 0 { CREAM } else { 0xd9302e },
            1.,
        );
    }
    for (i, k) in [0xd9302e, 0xe8b52e, 0x4c8c48].into_iter().enumerate() {
        let q = p + V(1.2 + i as f32 * 0.22, 1.72);
        m.rigid(pt(q, 1.33), |m| m.drum(q, 1.33, 0.26, 0.07, k, 8));
    }
    m.bx(pt(p + V(-2.3, 1.33), 1.9), [1., 1.3, 0.06], CREAM);
    for i in 0..5 {
        m.bx(
            pt(p + V(-2.3, 1.37), 2.35 - i as f32 * 0.22),
            [0.76, 0.06, 0.03],
            if i == 0 { 0xd9302e } else { 0x5b3a30 },
        );
    }
    // The name lies along the edge of the roof.
    m.rigid(pt(p + V(0.4, 1.24), 2.56), |m| {
        m.bx(pt(p + V(0.4, 1.24), 2.9), [4.1, 0.72, 0.16], 0x7a1f34);
        lettering(m, pt(p + V(0.4, 1.34), 2.92), X, "TACOS", 0.074, 0xffce36);
    });
    m.bx(pt(p + V(2., -0.4), 3.2), [0.9, 0.12, 0.9], 0x99aebb);
    m.bx(pt(p + V(-1.4, 0.), 3.19), [1.2, 0.08, 1.2], 0x83949b);
    for x in [-1.35, 2.35] {
        // Hot-sauce stripes in the paint.
        m.bx(pt(p + V(x, 1.27), 1.05), [0.5, 0.12, 0.05], GILT);
    }
}
pub(super) fn coach(m: &mut Mesh, p: V, w: f32, d: f32, tour: bool) {
    let (k, low) = if tour {
        (0xf2ede2, 0xd8487a)
    } else {
        (0xf2a313, 0xf2a313)
    };
    gloss(m, |m| {
        boxy(m, p, w, d, 3.2, k, low);
        let o = pt(p + V(0., d / 2.), 0.);
        for i in 0..8 {
            block(
                m,
                o,
                X,
                (i as f32 * 0.92 - 3.05, 2.2, -0.02),
                [0.76, 0.78, 0.08],
                0x273846,
            );
            block(
                m,
                pt(p + V(0., -d / 2.), 0.),
                V(-1., 0.),
                (i as f32 * 0.92 - 3.2, 2.2, -0.02),
                [0.76, 0.78, 0.08],
                0x273846,
            );
        }
        if tour {
            // Sunset stripes.
            for (i, k) in [0xd8487a, 0xf08a3c, 0xffc53d].into_iter().enumerate() {
                block(
                    m,
                    o,
                    X,
                    (0., 1.45 - i as f32 * 0.17, -0.03),
                    [w - 0.2, 0.13, 0.08],
                    k,
                );
            }
        } else {
            for y in [1.05, 1.62] {
                block(m, o, X, (0., y, -0.03), [w - 0.2, 0.09, 0.08], IRON);
            }
            // The stop sign folds against the driver's side.
            let at = plus(o, [-3.75, 1.35, 0.04]);
            m.rigid(at, |m| m.bx(at, [0.4, 0.4, 0.05], 0xd9302e));
        }
    });
    for x in [-2.4, 0.4, 2.8] {
        m.bx(pt(p + V(x, 0.), 3.17), [0.9, 0.1, 0.9], 0x9ca9bb);
    }
    let o = pt(p + V(0., d / 2. + 0.03), 1.33);
    if !tour {
        let at = plus(o, [0.4, 0., 0.]);
        m.rigid(at, |m| lettering(m, at, X, "FIELD TRIP", 0.028, NIGHT));
    }
}
pub(super) fn van(m: &mut Mesh, p: V, w: f32, d: f32, left: bool) {
    let m = &mut m.coat();
    let k = if left { 0xf0ead8 } else { 0x4b7fb0 };
    let front = d / 2.;
    gloss(m, |m| {
        m.bx(pt(p + V(0.5, 0.), 1.35), [w - 1., 2.1, d], k);
        m.bx(pt(p + V(-w / 2. + 0.55, 0.), 0.95), [1.1, 1.3, d - 0.12], k);
        m.bx(
            pt(p + V(-w / 2. + 0.75, 0.), 1.75),
            [0.6, 0.7, d - 0.3],
            0x273846,
        );
        m.bx(pt(p, 0.3), [w - 0.1, 0.24, d - 0.2], IRON);
        for x in [-1.45, 1.4] {
            wheel(m, [p.0 + x, 0.4, p.1 + front + 0.015], 0.4, false);
        }
        m.bx(
            pt(p + V(-1.6, front - 0.04), 1.6),
            [0.6, 0.5, 0.06],
            0x273846,
        );
        let c = if left { 0xd9483b } else { 0xffc53d };
        m.bx(pt(p + V(0.5, front), 0.75), [w - 1.05, 0.16, 0.06], c);
        // A stack of tortillas, or a big lime, for whoever cannot read.
        let o = pt(p + V(0.55, front + 0.03), 1.55);
        m.rigid(o, |m| {
            for (r, k, z) in [
                (0.52, c, 0.),
                (0.43, if left { 0xf0c878 } else { 0x6fae3c }, 0.012),
                (0.12, CREAM, 0.024),
            ] {
                for i in 0..18 {
                    let v = |i: usize| V(r, 0.).rot(i as f32 * TAU / 18.);
                    let (a, b) = (v(i), v(i + 1));
                    m.tri(
                        plus(o, [0., 0., z]),
                        plus(o, [a.0, a.1, z]),
                        plus(o, [b.0, b.1, z]),
                        k,
                        1.,
                    );
                }
            }
        });
    });
    for z in [-0.7, 0.7] {
        m.bx(pt(p + V(-w / 2., z), 0.85), [0.08, 0.2, 0.3], WARM);
        m.bx(pt(p + V(w / 2., z), 0.85), [0.08, 0.3, 0.16], 0xff2727);
    }
}
/// A sixties two-door on hydraulics, candy paint and whitewalls.
pub(super) fn lowrider(m: &mut Mesh, p: V, k: u32) {
    gloss(m, |m| {
        m.bx(pt(p, 0.68), [5.2, 0.5, 1.92], k);
        m.bx(pt(p, 0.98), [5.05, 0.16, 1.8], k);
        m.bx(pt(p, 0.4), [4.7, 0.2, 1.7], IRON);
        // Cabin with raked glass under a cream roof.
        let (lo, hi) = (1.04, 1.62);
        let c = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
        for z in [-1., 1.] {
            m.quad(
                [
                    c(-1., lo, z * 0.84),
                    c(1.5, lo, z * 0.84),
                    c(1.05, hi, z * 0.7),
                    c(-0.45, hi, z * 0.7),
                ],
                0x273846,
                1.,
            );
            m.bx(c(0.35, 1.33, z * 0.79), [0.08, 0.56, 0.08], k);
        }
        m.quad(
            [
                c(-1., lo, -0.84),
                c(-1., lo, 0.84),
                c(-0.45, hi, 0.7),
                c(-0.45, hi, -0.7),
            ],
            0x273846,
            1.,
        );
        m.quad(
            [
                c(1.5, lo, -0.84),
                c(1.5, lo, 0.84),
                c(1.05, hi, 0.7),
                c(1.05, hi, -0.7),
            ],
            0x273846,
            1.,
        );
        m.bx(c(0.3, 1.65, 0.), [1.62, 0.1, 1.46], CREAM);
        for z in [-1., 1.] {
            m.bx(c(0., 0.72, z * 0.965), [5.1, 0.07, 0.03], 0xe6ecef);
            m.bx(c(-2.61, 0.74, z * 0.62), [0.05, 0.2, 0.42], 0xfff6ba);
            m.bx(c(2.61, 0.74, z * 0.62), [0.05, 0.16, 0.5], 0xff2727);
        }
        for x in [-2.6, 2.6] {
            m.bx(c(x, 0.5, 0.), [0.14, 0.14, 1.94], 0xe6ecef);
        }
        // Pinstriped flames on the hood and fender.
        for i in 0..4 {
            let z = i as f32 * 0.4 - 0.6;
            m.tri(
                c(-2.45, 1.065, z - 0.17),
                c(-2.45, 1.065, z + 0.17),
                c(-1.3 - 0.2 * (i % 2) as f32, 1.065, z),
                GILT,
                1.,
            );
        }
        for i in 0..3 {
            let y = 0.58 + i as f32 * 0.12;
            m.tri(
                c(-2.3, y - 0.06, 0.985),
                c(-2.3, y + 0.06, 0.985),
                c(-0.9 - 0.2 * (i % 2) as f32, y, 0.985),
                GILT,
                1.,
            );
        }
        for x in [-1.65, 1.65] {
            wheel(m, plus(pt(p, 0.36), [x, 0., 0.97]), 0.36, true);
        }
    });
}
/// Storefronts of the shopping center on both sides of the restaurant.
pub(super) fn neighbours(m: &mut Mesh) {
    let shops = [
        (-18.6, 9., 5.4, 0xd8b48c, 0x2f7f86, "PANADERIA"),
        (-28., 9.6, 4.8, 0xc9c1ae, 0x8e2f3c, "THRIFT"),
        (-38., 10.2, 5.6, 0xb49172, 0x3a5f9a, "BINGO"),
        (18.6, 9., 5.4, 0xd8b48c, 0x3f7a4a, "PINATAS"),
        (28., 9.6, 4.8, 0xe0d2b8, 0xb8582c, "RECORDS"),
        (38., 10.2, 5.6, 0xad5438, 0x5a3f86, "LAUNDRY"),
    ];
    for (n, (x, w, h, wall, trim, name)) in shops.into_iter().enumerate() {
        let z = -24.2;
        shop(m, n, [x, h, z], [w, 12.], [wall, trim], name);
    }
    // Paper goods in front of the pinata shop.
    for (i, k) in [0xd8487a, 0x2fa3c4, 0xffc53d, 0x6fae3c]
        .into_iter()
        .enumerate()
    {
        let c = [16.4 + i as f32 * 1.5, 2.55, -22.7];
        m.rigid(c, |m| {
            gloss(m, |m| ball(m, c, 0.24, k));
            for j in 0..6 {
                let a = j as f32 * TAU / 6.;
                rod(m, c, plus(c, [a.cos() * 0.46, a.sin() * 0.46, 0.]), 0.09, k);
            }
            rod(m, c, plus(c, [0., 0.7, 0.]), 0.02, IRON);
        });
    }
    // More of the lot east and west, with its own cars and trees.
    for s in [-1., 1.] {
        for i in 0..9 {
            slab(
                m,
                s * 38.5,
                i as f32 * 2.7 - 7.5,
                5.2,
                0.12,
                0.012,
                0xe8e4d6,
            );
            if dice(i as f32 * 1.7 + s) > 0.42 && i < 8 {
                let k = [0xd9d2c0, 0x8e2320, 0x23486c, 0xb9c2c8, 0x3c3f46]
                    [(dice(i as f32 + s * 9.) * 4.99) as usize];
                street::car(
                    m,
                    V(s * 38.5, i as f32 * 2.7 - 6.15),
                    V(s, 0.),
                    k,
                    0.,
                    false,
                );
            }
        }
        m.bx([s * 43.4, 0.08, 4.], [3.6, 0.18, 34.], 0xbdb3a4);
        m.bx([s * 43.4, 0.14, 4.], [3.2, 0.12, 33.6], 0x81b457);
        for i in 0..7 {
            models::tree(
                m,
                V(s * (43.4 + 0.5 * dice(i as f32)), i as f32 * 4.9 - 11.),
                1.1 + 0.6 * dice(i as f32 + s),
            );
        }
        for i in 0..4 {
            let z = i as f32 * 11. - 14.;
            let h = 3.4 + dice(z + s) * 1.2;
            m.bx(
                [s * 52., h / 2., z],
                [11., h, 10.],
                [0xb49172, 0xd9cdb8, 0x896062, 0xe0b08a][i],
            );
            m.bx([s * 52., h, z], [11.3, 0.24, 10.3], CREAM);
            m.bx([s * 52., h + 0.12, z], [10.4, 0.14, 9.4], 0x77706c);
            m.bx([s * 52., h + 0.6, z + 1.], [2., 0.9, 1.6], 0x92a1a6);
        }
    }
}
/// West Colfax, the longest commercial street in the country.
pub(super) fn colfax(m: &mut Mesh) {
    slab(m, 0., 23.4, 120., 3., 0.008, 0xc4bbac);
    for i in -30..=30 {
        slab(m, i as f32 * 2., 23.7, 0.05, 2.2, 0.015, 0x8f877c);
    }
    m.bx([0., 0., 25.], [120., 0.16, 0.24], 0xd8cfc0);
    slab(m, 0., 31.4, 120., 12.6, 0.004, 0x404851);
    for z in [31.2, 31.5] {
        slab(m, 0., z, 120., 0.1, 0.012, 0xf0b428);
    }
    for i in -20..20 {
        for z in [28.2, 34.5] {
            slab(m, i as f32 * 3., z, 1.5, 0.1, 0.012, 0xe8e4d6);
        }
    }
    for (i, (x, z)) in [
        (-31., 26.7),
        (-12., 29.7),
        (9., 26.7),
        (27., 29.7),
        (-22., 33.),
        (3., 36.),
        (19., 33.),
    ]
    .into_iter()
    .enumerate()
    {
        let k = [
            0xd9d2c0, 0x8e2320, 0x23486c, 0xb9c2c8, 0x35564a, 0xf0a51e, 0x3c3f46,
        ][i];
        street::car(
            m,
            V(x, z),
            V(if z > 31. { 1. } else { -1. }, 0.),
            k,
            0.,
            false,
        );
    }
    // Low motels and diners across the street, mostly seen from the roof.
    slab(m, 0., 39.2, 120., 3., 0.01, 0xc4bbac);
    for i in 0..9 {
        let x = i as f32 * 11.5 - 46.;
        let h = 3. + 1.1 * dice(x);
        let k = [0xe0b08a, 0x89b8ae, 0xd9cdb8, 0xad5438, 0xe6d9a8][i % 5];
        m.bx([x, h / 2., 45.], [10.4, h, 8.6], k);
        m.bx([x, h, 45.], [10.8, 0.24, 9.], CREAM);
        m.bx([x, h + 0.12, 45.], [9.8, 0.14, 8.], 0x77706c);
        m.bx([x + 2., h + 0.6, 44.], [1.8, 0.9, 1.5], 0x92a1a6);
        m.bx([x - 2.6, h + 0.4, 46.], [1.2, 0.5, 1.2], 0x8996aa);
    }
    // Boomerang motel sign, a relic of old US 40.
    m.rigid([-18., 0., 39.4], |m| {
        rod(m, [-18., 0., 39.4], [-18., 6., 39.4], 0.22, 0x92a1a6);
        m.bx([-18., 5.1, 39.4], [4.6, 1.3, 0.3], 0x1c5c66);
        lettering(m, [-18., 5.1, 39.6], X, "MOTEL", 0.1, 0xff467d);
    });
}
/// Palms, lamp posts, bunting, ropes and the street sign.
pub(super) fn dressing(m: &mut Mesh) {
    for s in [-1., 1.] {
        for (x, z, h) in [
            (16., -20.4, 7.4),
            (28.4, -20.5, 7.),
            (31.5, -9.8, 6.),
            (25.8, -20.8, 5.6),
        ] {
            palm(m, V(s * x, z), 0., h);
            m.ring(V(s * x, z), 0.04, 0.55, 0.16, CREAM, 14);
            m.drum(V(s * x, z), 0.028, 0.008, 0.5, 0x5a4030, 14);
        }
        // Twin-headed poles light the lot from the line between the bays.
        let q = V(s * 19.05, 3.1);
        lamp_post(m, q);
        // Paper bunting over the plaza, from the planters to the fountain side.
        let (a, b) = ([s * 16.6, 6.2, -7.4], [s * 6.7, 4.9, -7.2]);
        bunting(m, a, b);
    }
    queue(m);
    // The shopping center's old pylon by the road.
    let q = V(36.2, 21.4);
    pylon(m, q);
    // Street sign and bus stop on Colfax.
    palm(m, V(4.6, -17.), 0., 5.2);
    let q = V(-29.5, 24.3);
    street_sign(m, q);
    let q = V(11.5, 24.2);
    bus_stop(m, q);
    // Gravel islands at the ends of the rows, flush enough to run across.
    for s in [-1., 1.] {
        for x in [8.3, 29.8] {
            let q = V(s * x, 3.1);
            gravel(m, q);
        }
        // Cones around the van that is unloading, with its boxes of limes.
        for (x, z) in [(20.9, 8.6), (20.9, 11.4), (27.8, 11.6)] {
            let q = V(s * x, z);
            cone(m, q);
        }
    }
    // Speed table and stop bar on the way out.
    for i in 0..6 {
        slab(m, (i as f32 - 2.5) * 0.7, 18.2, 0.34, 1.3, 0.018, 0xf0b428);
    }
    slab(m, 0., 20.9, 4.2, 0.35, 0.018, 0xe8e4d6);
    // A few carts that never made it back.
    for (x, z) in [(29.8, 3.2), (-30.4, 9.), (-20.6, 21.8), (32.4, 15.)] {
        m.rigid([x, 0., z], |m| cart(m, V(x, z), 0x93aabe));
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    bulbs(m, t);
    lights.push(light::light(
        V(-8.5, -16.4),
        6.4,
        9.,
        0xffb070,
        15. + 2. * (t * 11.).sin(),
    ));
    jets(m, t);
    falls(m, t);
    for (i, (x, z)) in [(-23.4, -10.6), (23.4, -10.6), (-4.6, -3.4), (4.6, -3.4)]
        .into_iter()
        .enumerate()
    {
        flag(m, V(x, z), i, t);
    }
    // The 16 bus works its way along Colfax.
    let x = (t * 5.).rem_euclid(110.) - 55.;
    let p = V(x, 33.);
    city_bus(m, p);
    lights.push(light::light(p + V(6., 0.), 0.9, 7., 0xfff0c8, 14.));
}
/// Walks to the ledge, waits for the applause, dives and swims out of sight.
pub(super) fn diver(m: &mut Mesh, t: f32) {
    let u = t.rem_euclid(7.);
    let (x, edge) = (-22.7, -18.1);
    let fall = (u - 3.) / 1.15;
    let skin = 0xb87850;
    if fall >= 1. {
        // Rings spread where the diver went in.
        let s = (u - 4.15) * 1.1;
        if s < 1.3 {
            let q = V(x, edge + 1.1);
            m.rigid(pt(q, 1.13), |m| {
                for r in [s * 0.75 + 0.1, s * 0.45] {
                    m.ring(q, 1.13, r, 0.07, 0xf4ffff, 16);
                }
                let up = (s * 2.4 * (1. - s)).max(0.);
                for i in 0..8 {
                    let d = X.rot(i as f32 * TAU / 8.) * (0.2 + s * 0.35);
                    m.bx(pt(q + d, 1.15 + up), [0.1, 0.18, 0.1], 0xf4ffff);
                }
            });
        }
        return;
    }
    let f = fall.max(0.);
    let walk = (u / 2.).min(1.);
    let z = edge - 1.6 * (1. - walk) + 1.1 * f;
    let y = 6.9 + 1.9 * f - 7. * f * f;
    // Head over heels: the body turns from upright to straight down.
    let a = PI * f.min(0.75) / 0.75;
    let (s, c) = a.sin_cos();
    let at = |side: f32, h: f32| [x + side, y + h * c, z + h * s];
    m.rigid([x, y - 0.9, z], |m| {
        for i in [-1., 1.] {
            rod(m, at(i * 0.12, -0.88), at(i * 0.09, -0.1), 0.16, skin);
            let reach = if f > 0. {
                0.95
            } else {
                0.42 + 0.42 * (u * 2.).sin().abs()
            };
            rod(
                m,
                at(i * 0.24, 0.42),
                at(i * (0.5 - 0.35 * f), reach),
                0.11,
                skin,
            );
        }
        rod(m, at(0., -0.18), at(0., 0.02), 0.36, 0xd8283c);
        rod(m, at(0., 0.02), at(0., 0.5), 0.36, skin);
        rod(m, at(0., 0.55), at(0., 0.8), 0.24, 0x2c1c16);
    });
}
/// Skylights glow from the dining rooms, with pipes and vents between.
pub(super) fn skylight(m: &mut Mesh, x: f32, z: f32, y: f32) {
    m.bx([x, y + 0.16, z], [2., 0.32, 1.5], CREAM);
    m.bx([x, y + 0.34, z], [1.7, 0.08, 1.2], WARM);
    m.bx([x, y + 0.4, z], [0.07, 0.06, 1.3], IRON);
    m.rigid([x + 2.1, y, z + 1.], |m| {
        m.drum(V(x + 2.1, z + 1.), y, 0.8, 0.16, 0x92a1a6, 12);
        m.drum(V(x + 2.1, z + 1.), y + 0.8, 0.12, 0.27, 0x92a1a6, 12);
    });
}
/// The big plain hall behind the front.
pub(super) fn hall(m: &mut Mesh) {
    m.bx([0., 5., -33.], [30., 10., 10.], ROSE);
    m.bx([0., 10.05, -33.], [30.4, 0.3, 10.4], CREAM);
    for (x, z, w) in [
        (-10., -32., 3.),
        (-4.5, -34., 2.2),
        (6., -32.5, 3.4),
        (11., -34., 2.),
    ] {
        m.rigid([x, 10.2, z], |m| {
            m.bx([x, 10.9, z], [w, 1.5, 2.], 0x99aebb);
            m.drum(V(x, z), 11.65, 0.12, 0.7, 0x27242c, 16);
            m.bx([x + w * 0.7, 10.4, z], [w * 0.8, 0.4, 0.5], 0x8996aa);
        });
    }
    for i in 0..8 {
        m.bx(
            [i as f32 * 4. - 14., 10.22, -33.],
            [0.08, 0.08, 9.6],
            0x8d8078,
        );
    }
    m.bx([0., 10.2, -33.], [29.4, 0.06, 9.6], 0xa3948a);
    for (x, z) in [(-12., -30.2), (0., -30.4)] {
        skylight(m, x, z, 10.2);
    }
}
/// A storefront facing +z: center, roof height and front, then width and depth.
pub(super) fn shop(
    m: &mut Mesh,
    n: usize,
    [x, h, z]: Pt,
    [w, d]: [f32; 2],
    [wall, trim]: [u32; 2],
    name: &str,
) {
    m.bx([x, h / 2., z - d / 2.], [w, h, d], wall);
    m.bx([x, h + 0.06, z - d / 2.], [w + 0.1, 0.24, d + 0.2], CREAM);
    m.bx(
        [x, h + 0.14, z - d / 2.],
        [w - 0.6, 0.14, d - 0.6],
        [0x77706c, 0x8a7a70, 0x6f7478][n % 3],
    );
    for i in 1..(w / 2.4) as usize {
        let u = x - w / 2. + i as f32 * 2.4;
        m.bx([u, h + 0.22, z - d / 2.], [0.07, 0.05, d - 0.8], 0x645c58);
    }
    skylight(m, x - w * 0.22, z - d * 0.7, h + 0.2);
    m.bx([x, h - 0.75, z + 0.06], [w - 0.3, 1.2, 0.2], trim);
    let at = [x, h - 0.75, z + 0.2];
    m.rigid(at, |m| lettering(m, at, X, name, 0.068, 0xfff0c8));
    let bays = 7;
    for i in 0..bays {
        let u = x + (i as f32 - 3.) * (w - 0.6) / 7.;
        let lit = (i + n) % 3 != 0;
        m.bx(
            [u, 1.7, z + 0.03],
            [(w - 1.6) / 7., 2.5, 0.12],
            if lit { WARM } else { 0x214255 },
        );
        m.bx([u, 1.7, z + 0.12], [0.07, 2.5, 0.06], 0x83949b);
        m.bx([u, 2.35, z + 0.12], [(w - 1.6) / 7., 0.07, 0.06], 0x83949b);
        m.bx([u, 0.28, z + 0.08], [(w - 0.7) / 7., 0.46, 0.2], 0x8d6f5d);
        if lit {
            // Silhouettes of goods and posters in the window.
            for j in 0..3 {
                let s = 0.3 + 0.5 * dice(u + j as f32);
                m.bx(
                    [u + (j as f32 - 1.) * 0.34, 0.55 + s / 2., z + 0.11],
                    [0.24, s, 0.03],
                    [0xb0503c, 0x3b6a70, 0x7a4a6a][j],
                );
            }
        }
    }
    // Walkway roof on posts.
    m.bx([x, 3.3, z + 0.65], [w, 0.22, 1.3], 0xe4dccb);
    m.bx([x, 3.3, z + 1.3], [w, 0.34, 0.1], trim);
    for i in -3..=3 {
        m.bx(
            [x + i as f32 * w / 7., 3.17, z + 0.7],
            [0.4, 0.05, 0.4],
            0xfff6ba,
        );
    }
    for i in 0..(d / 3.6) as usize {
        let u = x + (dice(n as f32 * 5. + i as f32) - 0.5) * (w - 3.);
        let v = z - 2.5 - i as f32 * 3.2;
        m.rigid([u, h + 0.2, v], |m| {
            m.bx([u, h + 0.75, v], [1.8, 1., 1.4], 0x92a1a6);
            m.drum(V(u, v), h + 1.25, 0.08, 0.5, IRON, 14);
            m.bx([u + 1.5, h + 0.35, v], [1.4, 0.3, 0.4], 0x8996aa);
        });
    }
}
/// Twin-headed lamp for a parking lot.
pub(super) fn lamp_post(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., 0.7, 0.26, 0xe8b52e, 14);
        rod(m, pt(q, 0.6), pt(q, 7.4), 0.15, 0x4a4650);
        rod(
            m,
            pt(q + V(-1.3, 0.), 7.4),
            pt(q + V(1.3, 0.), 7.4),
            0.1,
            0x4a4650,
        );
        for x in [-1.4, 1.4] {
            m.bx(pt(q + V(x, 0.), 7.4), [0.8, 0.14, 0.4], 0x4a4650);
            m.bx(pt(q + V(x, 0.), 7.31), [0.64, 0.06, 0.3], 0xfff6ba);
        }
    });
}
/// Paper cutouts on a sagging line, with a pole under its far end.
pub(super) fn bunting(m: &mut Mesh, a: Pt, b: Pt) {
    let at = |t: f32| -> Pt {
        let v: Pt = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        [v[0], v[1] - 1.1 * (PI * t).sin(), v[2]]
    };
    rod(m, [b[0], 0., b[2]], b, 0.09, 0x4a4650);
    for i in 0..20 {
        let (p, q) = (at(i as f32 / 20.), at((i + 1) as f32 / 20.));
        rod(m, p, q, 0.025, CREAM);
        let k = [0xe8407a, 0x2fa3c4, 0xffc53d, 0x6fae3c, 0xf07a2c][i % 5];
        let low = |p: Pt| plus(p, [0., -0.42, 0.]);
        let mid: Pt = std::array::from_fn(|j| p[j] + (q[j] - p[j]) * 0.8);
        m.rigid(p, |m| m.quad([p, mid, low(mid), low(p)], k, 1.));
    }
}
/// The line for a table, out of the door and around.
pub(super) fn queue(m: &mut Mesh) {
    let posts = [
        V(1.7, -16.4),
        V(1.7, -14.6),
        V(3.4, -14.6),
        V(5.1, -14.6),
        V(6.8, -14.9),
        V(6.8, -16.4),
        V(5.4, -16.4),
    ];
    m.rigid([1.7, 0., -15.5], |m| {
        for (i, &q) in posts.iter().enumerate() {
            gloss(m, |m| {
                lathe(
                    m,
                    q,
                    &[
                        (0., 0.22),
                        (0.05, 0.2),
                        (0.07, 0.04),
                        (0.95, 0.04),
                        (1., 0.09),
                        (1.06, 0.),
                    ],
                    GILT,
                    10,
                );
                if let Some(&e) = posts.get(i + 1) {
                    for j in 0..6 {
                        let at = |j: i32| {
                            let t = j as f32 / 6.;
                            pt(q + (e - q) * t, 0.92 - 0.3 * (PI * t).sin())
                        };
                        rod(m, at(j), at(j + 1), 0.07, 0xb01c38);
                    }
                }
            });
        }
    });
}
pub(super) fn pylon(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for x in [-1.5, 1.5] {
            rod(
                m,
                pt(q + V(x, 0.), 0.),
                pt(q + V(x, 0.), 8.6),
                0.28,
                0x92a1a6,
            );
        }
        m.bx(pt(q, 7.6), [4.4, 1.9, 0.4], 0x1d4f8a);
        lettering(m, pt(q + V(0., 0.24), 7.85), X, "JCRS", 0.15, 0xfff0c8);
        m.bx(pt(q, 6.1), [4., 0.8, 0.34], CREAM);
        lettering(m, pt(q + V(0., 0.2), 6.1), X, "SHOPPING", 0.066, 0xc02838);
        m.bx(pt(q, 5.2), [4., 0.7, 0.34], 0xf0a0ae);
    });
}
pub(super) fn street_sign(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        rod(m, pt(q, 0.), pt(q, 3.6), 0.1, 0x92a1a6);
        m.bx(pt(q + V(1.1, 0.), 3.4), [2.7, 0.5, 0.06], 0x1f6b43);
        lettering(m, pt(q + V(1.1, 0.05), 3.4), X, "W COLFAX", 0.045, CREAM);
    });
}
pub(super) fn bus_stop(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for x in [-1.6, 1.6] {
            rod(
                m,
                pt(q + V(x, 0.), 0.),
                pt(q + V(x, 0.), 2.4),
                0.1,
                0x4a4650,
            );
        }
        m.bx(pt(q, 2.45), [3.7, 0.1, 1.2], 0x2464a8);
        m.bx(pt(q, 0.5), [2.4, 0.1, 0.4], 0xbb7244);
    });
}
/// A planted strip of gravel, flush enough to run across.
pub(super) fn gravel(m: &mut Mesh, q: V) {
    m.bx(pt(q, 0.02), [1.3, 0.05, 7.6], 0xd8cfc0);
    slab(m, q.0, q.1, 1., 7.3, 0.052, 0x9a7a62);
    for i in 0..6 {
        let q = q + V(
            (dice(i as f32 + q.0.abs()) - 0.5) * 0.4,
            i as f32 * 1.25 - 3.1,
        );
        if i % 2 == 0 {
            agave(m, q, 0.04, 0.75);
        } else {
            m.rigid(pt(q, 0.), |m| {
                lathe(m, q, &[(0., 0.26), (0.2, 0.24), (0.32, 0.)], 0xb49a84, 6)
            });
        }
    }
}
pub(super) fn cone(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 0.03), [0.42, 0.06, 0.42], IRON);
        lathe(m, q, &[(0.05, 0.16), (0.3, 0.1)], 0xf0641e, 10);
        lathe(m, q, &[(0.3, 0.1), (0.42, 0.075)], CREAM, 10);
        lathe(
            m,
            q,
            &[(0.42, 0.075), (0.62, 0.03), (0.62, 0.)],
            0xf0641e,
            10,
        );
    });
}
/// Tar in the cracks and oil under the engines, scattered over a rectangle.
pub(super) fn wear(m: &mut Mesh, count: usize, at: V, span: V) {
    for i in 0..count {
        let n = i as f32;
        let mut q = at + V(dice(n) * span.0, dice(n + 90.) * span.1);
        let mut d = X.rot(dice(n + 7.) * TAU);
        for j in 0..6 {
            let e = q + d * (0.5 + dice(n + j as f32 * 9.));
            m.line(q, e, 0.004, 0.07, 0x26262c);
            q = e;
            d = d.rot(dice(n * 3. + j as f32) * 1.6 - 0.8);
        }
        if i % 2 == 0 {
            m.drum(
                at + V(dice(n + 50.) * span.0, dice(n + 20.) * span.1),
                0.001,
                0.007,
                0.25 + 0.4 * dice(n),
                0x2d2d34,
                12,
            );
        }
    }
}
/// Bulbs chase around the name.
pub(super) fn bulbs(m: &mut Mesh, t: f32) {
    m.rigid(SIGN, |m| {
        m.glow(|m| {
            for i in 0..44 {
                let on = (i + (t * 7.) as i32) % 4 == 0;
                let (x, y) = match i {
                    0..17 => (i as f32 * 0.65 - 5.2, 1.18),
                    17..22 => (5.27, 1.18 - (i - 16) as f32 * 0.39),
                    22..39 => (5.2 - (i - 22) as f32 * 0.65, -1.18),
                    _ => (-5.27, (i - 38) as f32 * 0.39 - 1.18),
                };
                let (c, r) = ([x - 8.5, 6.05 + y, -18.6], if on { 0.11 } else { 0.065 });
                m.quad(
                    [
                        plus(c, [-r, -r, 0.]),
                        plus(c, [r, -r, 0.]),
                        plus(c, [r, r, 0.]),
                        plus(c, [-r, r, 0.]),
                    ],
                    if on { 0xfff3c0 } else { 0xc8742c },
                    1.,
                );
            }
        });
    });
}
/// Jets from the fountain's rim, and water spilling from bowl to bowl.
pub(super) fn jets(m: &mut Mesh, t: f32) {
    let c = V(0., -10.6);
    for i in 0..12 {
        let d = X.rot(i as f32 * TAU / 12.);
        let beat = 0.9 + 0.12 * (t * 3. + i as f32 * 1.7).sin();
        let p = |u: f32| {
            pt(
                c + d * (2.1 - 1.15 * u),
                1.05 + beat * (6.4 * u * (1. - u)) + 0.7 * u,
            )
        };
        for j in 0..5 {
            rod(m, p(j as f32 / 5.), p((j + 1) as f32 / 5.), 0.06, 0xc2f9ff);
        }
    }
    // The bowls keep their shape, so what spills from them does too.
    m.rigid(pt(c, 1.9), |m| {
        for i in 0..12 {
            let d = X.rot(i as f32 * TAU / 12.);
            for (r, hi, lo) in [(0.74, 3.55, 2.78), (1.42, 2.72, 1.4)] {
                let u = (t * 1.9 + i as f32 * 0.37).fract();
                let y = hi - (hi - lo) * u * u;
                rod(
                    m,
                    pt(c + d * (r + 0.1 * u), y),
                    pt(c + d * (r + 0.1 * u + 0.02), (y + 0.42).min(hi)),
                    0.07,
                    0xc2f9ff,
                );
            }
        }
    });
}
/// The waterfall, in falling ribbons over foam, and its diver.
pub(super) fn falls(m: &mut Mesh, t: f32) {
    let (x, z) = (-20.1, -18.7);
    for i in 0..26 {
        let n = i as f32;
        let u = (t * (0.75 + 0.3 * dice(n)) + dice(n + 30.)).fract();
        let y = 6. - 4.8 * u;
        let q = x + (dice(n + 60.) - 0.5) * 1.9;
        let long = 0.4 + 0.9 * u;
        let out = z + 0.03 + 0.22 * u;
        m.quad(
            [
                [q - 0.05, y, out],
                [q + 0.05, y, out],
                [q + 0.05, (y + long).min(6.), out - 0.05],
                [q - 0.05, (y + long).min(6.), out - 0.05],
            ],
            0xf4ffff,
            1.,
        );
    }
    for i in 0..9 {
        let n = i as f32;
        let s = 0.12 + 0.12 * (t * 5. + n * 2.1).sin().abs();
        m.bx(
            [
                x + (n - 4.) * 0.25,
                1.12 + s * 0.5,
                z + 0.35 + 0.12 * (n * 2.).sin(),
            ],
            [0.24, s, 0.24],
            0xf4ffff,
        );
    }
    diver(m, t);
}
/// A little flag that goes up when somebody wants more sopapillas.
pub(super) fn flag(m: &mut Mesh, q: V, i: usize, t: f32) {
    let up = (((t * 0.7 + i as f32 * 1.6).sin() + 0.3) * 2.).clamp(0., 1.);
    let y = 1.5 + 0.75 * up;
    m.rigid(pt(q, 1.2), |m| {
        rod(m, pt(q, 1.2), pt(q, 2.5), 0.04, 0x8996aa);
        for (j, k) in [0x1f8a4c, 0xf6f2ea, 0xc8283c].into_iter().enumerate() {
            let at = |j: usize, h: f32| {
                pt(
                    q + V(j as f32 * 0.17, 0.06 * (t * 7. + j as f32).sin()),
                    y + h,
                )
            };
            m.quad(
                [at(j, -0.17), at(j + 1, -0.17), at(j + 1, 0.17), at(j, 0.17)],
                k,
                1.,
            );
        }
    });
}
pub(super) fn city_bus(m: &mut Mesh, p: V) {
    m.rigid(pt(p, 0.), |m| {
        m.bx(pt(p, 1.6), [8., 2.5, 2.3], 0xf2f2ee);
        m.bx(pt(p + V(0., 1.16), 0.75), [8., 0.4, 0.06], 0xc8283c);
        m.bx(pt(p + V(0., 1.16), 1.95), [7.4, 0.85, 0.06], 0x273846);
        m.bx(pt(p, 0.3), [7.2, 0.5, 2.1], IRON);
        m.bx(pt(p + V(4., 0.), 1.95), [0.06, 1.2, 1.9], 0x273846);
        m.glow(|m| m.bx(pt(p + V(4.02, 0.), 0.7), [0.06, 0.2, 1.9], 0xfff0c0));
    });
}
/// Draws something elsewhere: scaled, turned (radians) and moved, with nothing
/// distorted.
pub(super) fn place(m: &mut Mesh, k: f32, turn: f32, to: V, f: impl FnOnce(&mut Mesh)) {
    let (a, b, c) = (m.0.len(), m.1.len(), m.3.len());
    f(m);
    let at = |x: f32, y: f32, z: f32| pt((V(x, z) * k).rot(turn) + to, y * k);
    for v in m.0[a..].chunks_exact_mut(6) {
        let p = at(v[0], v[1], v[2]);
        v[..3].copy_from_slice(&p);
    }
    for i in &mut m.1[b..] {
        for j in 0..4 {
            let d = &mut i.data;
            let v = (V(d[j], d[8 + j]) * k).rot(turn);
            (d[j], d[4 + j], d[8 + j]) = (v.0, d[4 + j] * k, v.1);
        }
        i.data[3] += to.0;
        i.data[11] += to.1;
    }
    for r in &mut m.3[c..] {
        r.1 = at(r.1[0], r.1[1], r.1[2]);
    }
}
