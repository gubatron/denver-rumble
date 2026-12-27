use super::denver::lettering;
use super::*;
use super::{larimer::tube, zoo::dot};
use std::f32::consts::{PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "Berkeley, Denver",
    focus: V(-8.8, -24.6),
    reach: 27.,
    ground: 0xa39b8e,
    env,
    signs: &[
        (0., -20.5, 4., 13., 0xffb45c),
        (-18., -18.5, 3., 9., 0xffc078),
        (-30.6, -22.4, 3.1, 8., 0xffa45c),
        (18., -18.5, 3., 9., 0xffc078),
        (-14., 5.2, 2.8, 8., 0xffb768),
        (14., 5.2, 2.8, 8., 0xffb768),
        (-24., 15.5, 4.5, 11., 0xffa850),
        (24., 15.5, 4.5, 11., 0xffa850),
        (0., 14., 4., 11., 0xff9a70),
    ],
    build,
    live,
};
pub(super) const IRON: u32 = 0x243239;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const LIT: u32 = 0xffd682;
pub(super) const STEEL: u32 = 0x91959c;
pub(super) const CREAM: u32 = 0xf1e4c8;
pub(super) const MAROON: u32 = 0x904c39;
pub(super) const JADE: u32 = 0x5d9a80;
pub(super) const OAK: u32 = 0xbb7244;
pub(super) const PINE: u32 = 0xe4a566;
pub(super) const BLACKTOP: u32 = 0x494f54;
pub(super) const BULB: u32 = 0xffc46a;
/// Front of the theater.
const F: f32 = -23.3;

/// First Friday at sundown: a rosy sky, with the string lights just on.
fn env() -> Env {
    Env {
        sun: light::toward(-0.95, 0.88, 0.22),
        sun_color: [4.9, 3.1, 2.2],
        sky: [0.50, 0.52, 0.92],
        ground: [0.30, 0.22, 0.21],
        backdrop: [0.025, 0.018, 0.03],
        exposure: 0.76,
        wet: 0.,
        lamps: 1.35,
        haze: 0.,
        tints: [[0.98, 0.97, 1.09], [1.06, 1.0, 0.94]],
    }
}
/// Draw something elsewhere, a quarter turn round if asked.
pub(super) fn moved(m: &mut Mesh, by: V, turn: bool, f: impl FnOnce(&mut Mesh)) {
    let (a, b, c) = (m.0.len(), m.1.len(), m.3.len());
    f(m);
    let go = |x: f32, z: f32| {
        let q = if turn { V(-z, x) } else { V(x, z) };
        q + by
    };
    for v in m.0[a..].chunks_exact_mut(6) {
        let q = go(v[0], v[2]);
        (v[0], v[2]) = (q.0, q.1);
    }
    for i in &mut m.1[b..] {
        let q = go(i.data[3], i.data[11]);
        if turn {
            for j in 0..3 {
                (i.data[j], i.data[8 + j]) = (-i.data[8 + j], i.data[j]);
            }
        }
        (i.data[3], i.data[11]) = (q.0, q.1);
    }
    for (_, at) in &mut m.3[c..] {
        let q = go(at[0], at[2]);
        *at = pt(q, at[1]);
    }
}
/// Flat paint or paving between two corners.
pub(super) fn flat(m: &mut Mesh, x: [f32; 2], z: [f32; 2], y: f32, c: u32) {
    m.quad(
        [
            [x[0], y, z[0]],
            [x[1], y, z[0]],
            [x[1], y, z[1]],
            [x[0], y, z[1]],
        ],
        c,
        1.,
    );
}
/// Upright panel that faces the viewer.
pub(super) fn panel(m: &mut Mesh, at: Pt, w: f32, h: f32, c: u32) {
    let p = |x, y| plus(at, [x * w / 2., y * h / 2., 0.]);
    m.quad([p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], c, 1.);
}
/// Disc that faces the viewer, for wheels, logos and flowers.
pub(super) fn disc(m: &mut Mesh, at: Pt, r: f32, c: u32, n: usize) {
    let p = |i: usize| {
        let v = V(r, 0.).rot(i as f32 * TAU / n as f32);
        plus(at, [v.0, v.1, 0.])
    };
    for i in 0..n {
        m.tri(at, p(i), p(i + 1), c, 1.);
    }
}
/// Rod between two points.
pub(super) fn rod(m: &mut Mesh, a: Pt, b: Pt, r: f32, c: u32) {
    for d in [[r, 0., r], [0., r, 0.]] {
        let e = d.map(|v: f32| -v);
        m.quad([plus(a, d), plus(b, d), plus(b, e), plus(a, e)], c, 1.);
    }
}
pub(super) fn bulb(m: &mut Mesh, at: Pt, r: f32, c: u32) {
    let ring = [[r, 0., 0.], [0., 0., r], [-r, 0., 0.], [0., 0., -r]];
    let gem = |m: &mut Mesh| {
        for i in 0..4 {
            let (a, b) = (plus(at, ring[i]), plus(at, ring[(i + 1) % 4]));
            for y in [r, -r] {
                m.tri(a, b, plus(at, [0., y, 0.]), c, 1.);
            }
        }
    };
    m.rigid(at, |m| m.glow(gem));
}
/// Bulbs on a sagging wire.
pub(super) fn string(m: &mut Mesh, a: Pt, b: Pt, sag: f32, n: usize) {
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        let mut p: Pt = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t);
        p[1] -= sag * 4. * t * (1. - t);
        p
    };
    for i in 0..n {
        rod(m, at(i), at(i + 1), 0.018, IRON);
        if i > 0 {
            bulb(m, plus(at(i), [0., -0.12, 0.]), 0.11, BULB);
        }
    }
}
pub(super) fn shrub(m: &mut Mesh, q: V, h: f32, size: f32, c: u32) {
    let f = V(1., 0.).rot(q.0 * 5. + q.1);
    m.model(Model::SHRUB, Pose::stand(q, h, f).grow(size), Look::of(c));
}
/// Sloped cloth in stripes, with a valance.
pub(super) fn awning(m: &mut Mesh, x: f32, w: f32, y: f32, z: f32, d: f32, c: [u32; 2]) {
    let n = (w / 0.42) as usize;
    let s = w / n as f32;
    for i in 0..n {
        let l = x - w / 2. + s * i as f32;
        let k = c[i % 2];
        let (lo, r) = (y - 0.62, l + s);
        m.quad(
            [[l, y, z], [r, y, z], [r, lo, z + d], [l, lo, z + d]],
            k,
            1.,
        );
        m.bx([l + s / 2., lo - 0.12, z + d], [s, 0.26, 0.05], k);
    }
}
/// Framed window with a sill, lintel and mullions on a wall that faces +z.
pub(super) fn window(m: &mut Mesh, at: Pt, w: f32, h: f32, bars: i32, trim: u32) {
    let [x, y, z] = at;
    m.bx([x, y, z], [w, h, 0.1], GLASS);
    for s in [-1., 1.] {
        m.bx([x + s * w / 2., y, z + 0.08], [0.11, h, 0.2], trim);
    }
    m.bx([x, y + h / 2., z + 0.1], [w + 0.3, 0.2, 0.26], trim);
    m.bx([x, y - h / 2., z + 0.13], [w + 0.36, 0.13, 0.34], trim);
    for i in 1..bars {
        let dx = (i as f32 / bars as f32 - 0.5) * w;
        m.bx([x + dx, y, z + 0.07], [0.06, h, 0.06], trim);
    }
    m.bx([x, y + h * 0.16, z + 0.075], [w, 0.06, 0.06], trim);
}
/// Ground floor of a shop: bulkheads, display windows and a door set between.
pub(super) fn shopfront(m: &mut Mesh, x: f32, w: f32, z: f32, h: f32, trim: u32, door: u32) {
    m.bx([x, h / 2., z], [w, h, 0.1], IRON);
    let side = (w - 1.5) / 2.;
    for s in [-1., 1.] {
        let q = x + s * (0.75 + side / 2.);
        m.bx([q, h * 0.56, z + 0.06], [side, h * 0.62, 0.1], GLASS);
        m.bx([q, 0.35, z + 0.2], [side, 0.7, 0.34], trim);
        m.bx([q, 0.72, z + 0.24], [side + 0.06, 0.09, 0.46], CREAM);
        // A warm strip shows that somebody is in.
        panel(m, [q, h * 0.72, z + 0.13], side - 0.5, 0.13, LIT);
        for i in 0..=2 {
            let dx = (i as f32 - 1.) * side / 2.;
            m.bx([q + dx, h / 2., z + 0.16], [0.1, h, 0.16], trim);
        }
        m.bx([q, h * 0.8, z + 0.17], [side, 0.09, 0.14], trim);
    }
    m.bx([x, h * 0.41, z + 0.08], [1.1, h * 0.82, 0.12], door);
    m.bx([x, h * 0.48, z + 0.16], [0.72, h * 0.5, 0.04], GLASS);
    m.bx([x + 0.42, h * 0.38, z + 0.2], [0.06, 0.4, 0.07], 0xb8a060);
    m.bx([x, h - 0.05, z + 0.12], [w, 0.24, 0.34], trim);
}
/// Roof deck, parapet and the machinery every old roof collects.
pub(super) fn roof(m: &mut Mesh, x: f32, z: f32, w: f32, d: f32, h: f32, cap: u32) {
    m.bx([x, h + 0.02, z], [w - 0.3, 0.1, d - 0.3], 0x6d7479);
    for s in [-1., 1.] {
        m.bx([x + s * (w / 2. - 0.12), h + 0.22, z], [0.3, 0.44, d], cap);
        m.bx([x, h + 0.22, z + s * (d / 2. - 0.12)], [w, 0.44, 0.3], cap);
    }
    m.bx(
        [x + w * 0.2, h + 0.55, z - d * 0.12],
        [1.7, 0.95, 1.3],
        0x92a1a6,
    );
    m.drum(V(x + w * 0.2, z - d * 0.12), h + 1.02, 0.07, 0.42, IRON, 14);
    m.bx(
        [x - w * 0.22, h + 0.24, z - d * 0.2],
        [1.5, 0.34, 1.9],
        STEEL,
    );
    m.bx(
        [x - w * 0.22, h + 0.43, z - d * 0.2],
        [1.2, 0.07, 1.6],
        GLASS,
    );
    m.drum(V(x - w * 0.05, z + d * 0.2), h, 0.8, 0.14, 0x9caabd, 9);
}
/// Paintings on any wall. `at` turns wall units and a layer into a place.
pub(super) fn mural(m: &mut Mesh, at: &dyn Fn(f32, f32, f32) -> Pt, w: f32, h: f32, theme: usize) {
    let rect = |m: &mut Mesh, a: V, b: V, l: f32, c: u32| {
        m.quad(
            [
                at(a.0, a.1, l),
                at(b.0, a.1, l),
                at(b.0, b.1, l),
                at(a.0, b.1, l),
            ],
            c,
            1.,
        );
    };
    let blob = |m: &mut Mesh, q: V, r: f32, l: f32, c: u32, n: usize| {
        for i in 0..n {
            let p = |i: usize| q + V(r, 0.).rot(i as f32 * TAU / n as f32);
            let (a, b) = (p(i), p(i + 1));
            m.tri(at(q.0, q.1, l), at(a.0, a.1, l), at(b.0, b.1, l), c, 1.);
        }
    };
    let skies: [[u32; 6]; 3] = [
        [0xf6b04a, 0xf39a4c, 0xee7d55, 0xd9606a, 0xa94f85, 0x6d4591],
        [0x1f8f8d, 0x1b8390, 0x18748f, 0x17648b, 0x1a5482, 0x224476],
        [0xf5cf63, 0xf3c35f, 0xf0b45c, 0xeaa45c, 0xe3935f, 0xd98264],
    ];
    for (i, &c) in skies[theme % 3].iter().enumerate() {
        let y = |i: usize| h * i as f32 / 6.;
        rect(m, V(0., y(i)), V(w, y(i + 1)), 1., c);
    }
    match theme % 3 {
        0 => {
            // Sun behind the Front Range, foothills and an evergreen row.
            blob(m, V(w * 0.63, h * 0.62), h * 0.21, 2., 0xffe9a8, 26);
            for (l, base, tall, c) in [
                (3., 0.36, 0.42, 0x5b4a8c),
                (4., 0.22, 0.3, 0x2f6d86),
                (5., 0.08, 0.2, 0x1f5a55),
            ] {
                let n = (w / h * 3.) as usize + 1;
                let y = |i: usize| {
                    h * (base + tall * ((i * 7 + l as usize * 3) % 5) as f32 / 5. * (i % 2) as f32)
                };
                for i in 0..n {
                    let x = |i: usize| w * i as f32 / n as f32;
                    m.quad(
                        [
                            at(x(i), 0., l),
                            at(x(i + 1), 0., l),
                            at(x(i + 1), y(i + 1), l),
                            at(x(i), y(i), l),
                        ],
                        c,
                        1.,
                    );
                    if l == 3. && i % 2 == 1 {
                        // Snow on the summits.
                        let (q, s) = (x(i), w / n as f32 * 0.26);
                        m.tri(
                            at(q, y(i), 3.4),
                            at(q - s, y(i) - tall * h * 0.2, 3.4),
                            at(q + s, y(i) - tall * h * 0.2, 3.4),
                            0xf4f0ff,
                            1.,
                        );
                    }
                }
            }
        }
        1 => {
            // Columbines, the state flower.
            let n = (w / h * 1.7) as usize + 1;
            for i in 0..n {
                let q = V(
                    w * (i as f32 + 0.5) / n as f32,
                    h * if i % 2 == 0 { 0.62 } else { 0.4 },
                );
                let r = h * 0.17;
                rect(m, V(q.0 - 0.05, 0.), V(q.0 + 0.05, q.1), 2., 0x7cc06a);
                for j in 0..5 {
                    let d = V(0., 1.).rot(j as f32 * TAU / 5.);
                    let e = V(0., 1.).rot((j as f32 + 0.5) * TAU / 5.);
                    let tip = q + d * (r * 1.75);
                    m.quad(
                        [
                            at(q.0, q.1, 3.),
                            at(q.0 + e.0 * r, q.1 + e.1 * r, 3.),
                            at(tip.0, tip.1, 3.),
                            at(q.0 - e.0 * r * 0.2, q.1 - e.1 * r * 0.2, 3.),
                        ],
                        if i % 3 == 1 { 0xc65bb0 } else { 0x7f8df0 },
                        1.,
                    );
                    blob(m, q + e * (r * 0.62), r * 0.42, 4., 0xfaf5ea, 9);
                }
                blob(m, q, r * 0.3, 5., 0xffc83c, 10);
            }
        }
        _ => {
            // Papel-picado colors: rolling bands, then a flock overhead.
            let n = 18;
            for (l, c) in [0xd6453d, 0x1d8f8a, 0x2b4c86, 0xf4efe0].iter().enumerate() {
                let y = |i: usize| {
                    h * (0.52 - l as f32 * 0.13
                        + 0.1 * (i as f32 * 0.7 + l as f32 * 1.3).sin().abs())
                };
                for i in 0..n {
                    let x = |i: usize| w * i as f32 / n as f32;
                    let k = 2. + l as f32;
                    m.quad(
                        [
                            at(x(i), 0., k),
                            at(x(i + 1), 0., k),
                            at(x(i + 1), y(i + 1), k),
                            at(x(i), y(i), k),
                        ],
                        *c,
                        1.,
                    );
                }
            }
            for i in 0..5 {
                let q = V(
                    w * (0.14 + 0.18 * i as f32),
                    h * (0.78 + 0.08 * (i as f32 * 2.).sin()),
                );
                for s in [-1., 1.] {
                    m.tri(
                        at(q.0, q.1, 3.),
                        at(q.0 + s * h * 0.15, q.1 + h * 0.09, 3.),
                        at(q.0 + s * h * 0.04, q.1 + h * 0.06, 3.),
                        IRON,
                        1.,
                    );
                }
            }
        }
    }
}
/// A mural on a wall that faces +z, from its lower left corner.
pub(super) fn mural_front(m: &mut Mesh, at: Pt, w: f32, h: f32, theme: usize) {
    let f = move |u: f32, v: f32, l: f32| plus(at, [u, v, l * 0.014]);
    mural(m, &f, w, h, theme);
}
/// A mural on a wall that faces -x, from its far lower corner.
pub(super) fn mural_side(m: &mut Mesh, at: Pt, w: f32, h: f32, theme: usize) {
    let f = move |u: f32, v: f32, l: f32| plus(at, [-l * 0.014, v, u]);
    mural(m, &f, w, h, theme);
}
/// Whimsical terra cotta reader from the theater's third floor.
pub(super) fn gnome(m: &mut Mesh, x: f32, y: f32, z: f32) {
    m.bx([x, y, z], [1.25, 1.9, 0.16], JADE);
    m.bx([x, y, z + 0.08], [1., 1.62, 0.08], 0xf0d9a0);
    m.bx([x, y - 0.3, z + 0.14], [0.62, 0.75, 0.12], 0x3767a0);
    m.bx([x, y - 0.68, z + 0.16], [0.8, 0.16, 0.14], 0x8c4a2e);
    disc(m, [x, y + 0.22, z + 0.2], 0.2, 0xe5b088, 12);
    m.bx([x, y + 0.04, z + 0.15], [0.26, 0.2, 0.1], 0xf4f0ff);
    let hat = z + 0.21;
    m.tri(
        [x - 0.27, y + 0.32, hat],
        [x + 0.27, y + 0.32, hat],
        [x + 0.05, y + 0.76, hat],
        0xc93a2c,
        1.,
    );
    m.bx([x, y - 0.22, z + 0.23], [0.5, 0.3, 0.06], CREAM);
    m.bx([x, y - 0.22, z + 0.27], [0.04, 0.3, 0.03], 0x8c4a2e);
}
/// Onion dome, turned on a lathe.
pub(super) fn onion(m: &mut Mesh, q: V, y: f32, size: f32, c: u32) {
    let shape = [
        (0.42, 0.),
        (0.62, 0.22),
        (0.68, 0.45),
        (0.55, 0.75),
        (0.3, 1.02),
        (0.1, 1.28),
        (0.03, 1.75),
    ];
    for w in shape.windows(2) {
        let ((r, a), (s, b)) = (w[0], w[1]);
        for i in 0..16 {
            let v = |r: f32, i: usize, h: f32| {
                pt(q + V(r * size, 0.).rot(i as f32 * TAU / 16.), y + h * size)
            };
            let k = if i % 4 == 0 { GOLD } else { c };
            m.quad(
                [v(r, i, a), v(r, i + 1, a), v(s, i + 1, b), v(s, i, b)],
                k,
                1.,
            );
        }
    }
}
/// Corners of the blade sign: two faces that meet at the street.
const BLADE: [V; 3] = [V(-1.4, F + 0.7), V(0., F + 2.3), V(1.4, F + 0.7)];
/// The Oriental, 1927, after the National Register photographs.
/// Low arched hall behind the three-storey front.
pub(super) fn auditorium(m: &mut Mesh, deep: f32) {
    let back = F - 5. - deep;
    m.bx([0., 3.6, F - 5. - deep / 2.], [24., 7.2, deep], 0xc49474);
    for i in 0..12 {
        let x = |i: usize| -12. + 2. * i as f32;
        let y = |i: usize| 7.2 + 2.3 * (1. - (x(i) / 12.).powi(2));
        m.quad(
            [
                [x(i), y(i), F - 5.],
                [x(i + 1), y(i + 1), F - 5.],
                [x(i + 1), y(i + 1), back],
                [x(i), y(i), back],
            ],
            if i % 2 == 0 { 0x6d7479 } else { 0x646b71 },
            1.,
        );
    }
    for i in 0..(deep / 5.) as usize {
        for s in [-1., 1.] {
            let (x, z) = (s * (3. + 4. * (i % 2) as f32), F - 9. - 4. * i as f32);
            m.drum(V(x, z), 8.4, 1.5, 0.42, 0x9caabd, 14);
            m.drum(V(x, z), 9.9, 0.16, 0.62, 0x83949b, 14);
        }
    }
    for i in 0..(deep / 3.) as usize {
        let z = F - 6.5 - i as f32 * 3.;
        m.bx([-12.05, 3.6, z], [0.4, 7.4, 0.8], 0x975645);
        m.bx([-12.1, 7.3, z], [0.6, 0.24, 1.], CREAM);
    }
    m.bx([-12., 7.35, F - 5. - deep / 2.], [0.4, 0.3, deep], 0x904c39);
}
pub(super) fn theater(m: &mut Mesh) {
    m.bx([0., 5.3, F - 2.6], [24.6, 10.6, 5.2], 0xad5438);
    m.bx([0., 10.66, F - 2.7], [24., 0.1, 4.6], 0x6d7479);
    m.bx([6., 11.2, F - 3.2], [1.8, 1., 1.4], 0x92a1a6);
    m.drum(V(-6., F - 3.4), 10.6, 1.4, 0.2, 0x9caabd, 9);
    // Third floor stucco goes round the west corner for one bay.
    m.bx([-12.32, 8.3, F - 2.6], [0.12, 2.9, 3.4], 0xe9d6ac);
    for (x, h, d, c) in [
        (12.4, 1.9, 1.3, JADE),
        (12.44, 1.6, 1., 0xf0d9a0),
        (12.48, 0.8, 0.6, 0x3767a0),
    ] {
        m.bx([-x, 8.3, F - 2.6], [0.1, h, d], c);
    }
    m.bx([-12.36, 10.2, F - 2.6], [0.2, 0.75, 3.6], CREAM);
    for side in [-1., 1.] {
        let x = side * 7.4;
        // Shops at street level under a mottled green course.
        shopfront(m, x, 6.8, F + 0.05, 3.3, JADE, OAK);
        let cloth = [0x2f6d5c, CREAM];
        awning(m, x, 6.8, 3.55, F + 0.1, 1.5, cloth);
        m.bx([x, 3.75, F + 0.1], [6.8, 0.42, 0.4], JADE);
        // Second floor: triple windows over tiled spandrels.
        m.bx([x, 4.3, F + 0.06], [6.8, 0.7, 0.12], CREAM);
        for i in -6..=6 {
            let q = x + i as f32 * 0.5;
            let c = [JADE, 0xf0c65a, 0x3767a0][(i + 6) as usize % 3];
            m.bx([q, 4.3, F + 0.13], [0.3, 0.32, 0.08], c);
        }
        for i in -1..=1 {
            let q = x + i as f32 * 2.24;
            window(m, [q, 5.55, F + 0.05], 1.85, 1.55, 3, CREAM);
        }
        m.bx([x, 6.6, F + 0.16], [6.9, 0.22, 0.42], JADE);
        // Third floor: cream stucco in a white frame, with the two readers.
        m.bx([x, 8.35, F + 0.06], [6.8, 3.2, 0.12], 0xe9d6ac);
        for y in [6.85, 9.88] {
            m.bx([x, y, F + 0.14], [6.8, 0.2, 0.2], CREAM);
        }
        for s in [-1., 1.] {
            m.bx([x + s * 3.32, 8.35, F + 0.14], [0.2, 3.1, 0.2], CREAM);
            gnome(m, x + s * 2.2, 8.4, F + 0.14);
        }
        window(m, [x, 8.35, F + 0.1], 2., 1.8, 4, MAROON);
        // White glazed cornice with scrollwork.
        m.bx([x, 10.35, F + 0.12], [6.9, 0.8, 0.3], CREAM);
        m.bx([x, 10.8, F + 0.16], [7.1, 0.16, 0.5], CREAM);
        for i in -5..=5 {
            let c = if i % 2 == 0 { JADE } else { 0xd58a3c };
            disc(m, [x + i as f32 * 0.6, 10.35, F + 0.28], 0.2, c, 12);
        }
        // Dark red brick piers stand proud and rise over the roof.
        for (px, w, h) in [(3.35, 1.3, 12.6), (11.55, 1.5, 12.)] {
            let px = side * px;
            m.bx([px, h / 2., F - 0.1], [w, h, 1.], MAROON);
            for y in [0.4, 3.75, h - 0.5] {
                m.bx([px, y, F - 0.08], [w + 0.14, 0.22, 1.12], JADE);
            }
            m.bx([px, h + 0.06, F - 0.1], [w + 0.24, 0.24, 1.24], CREAM);
            for s in [-1., 1.] {
                m.bx(
                    [px + s * w * 0.36, 7., F + 0.44],
                    [0.14, 5.6, 0.1],
                    0xad5438,
                );
            }
        }
        // Round-arched stucco panels in the inner piers.
        let px = side * 3.35;
        m.bx([px, 8.2, F + 0.42], [0.62, 4.2, 0.06], 0xe9d6ac);
        disc(m, [px, 10.3, F + 0.45], 0.31, 0xe9d6ac, 18);
        m.bx([px, 7.6, F + 0.45], [0.4, 1.9, 0.05], GLASS);
        for i in -3..=3 {
            m.bx(
                [px, 7.6 + i as f32 * 0.26, F + 0.49],
                [0.4, 0.05, 0.03],
                CREAM,
            );
        }
        // Lit doors, posters and the canted entrance walls.
        m.bx([side * 2.2, 1.7, F + 0.12], [1.1, 3.4, 0.3], 0x9c3f33);
        m.bx([side * 2.2, 1.85, F + 0.3], [0.86, 1.6, 0.08], GOLD);
        let ad = if side < 0. { 0x2f7f98 } else { 0xb64a7c };
        m.bx([side * 2.2, 1.85, F + 0.35], [0.72, 1.44, 0.06], ad);
        disc(m, [side * 2.2, 2.05, F + 0.4], 0.24, 0xffe9a8, 14);
        m.bx([side * 0.82, 1.45, F + 0.14], [1.4, 2.9, 0.12], 0x6b2c22);
        for s in [-0.36, 0.36] {
            m.bx([side * 0.82 + s, 1.55, F + 0.22], [0.52, 2.2, 0.06], GLASS);
            panel(m, [side * 0.82 + s, 2.3, F + 0.27], 0.34, 0.4, LIT);
        }
    }
    // Center bay: shaped lintel, polychrome panels and the stepped parapet.
    m.bx([0., 8.35, F + 0.06], [5.3, 3.3, 0.12], 0xe9d6ac);
    m.bx([0., 6.6, F + 0.12], [5.3, 0.5, 0.24], JADE);
    window(m, [0., 8.1, F + 0.1], 2.4, 1.8, 4, CREAM);
    m.bx([0., 9.35, F + 0.2], [3.2, 0.5, 0.3], 0xd58a3c);
    m.bx([0., 9.72, F + 0.2], [1.9, 0.34, 0.3], JADE);
    for s in [-1., 1.] {
        m.bx([s * 1.95, 8.2, F + 0.18], [0.7, 2.2, 0.2], 0x3767a0);
        m.bx([s * 1.95, 8.2, F + 0.29], [0.4, 1.8, 0.08], 0xf0c65a);
    }
    m.bx([0., 10.7, F - 0.1], [5.4, 1.6, 0.7], CREAM);
    m.bx([0., 11.7, F - 0.1], [3.2, 0.7, 0.64], CREAM);
    for i in -4..=4 {
        let c = if i % 2 == 0 { 0xc9503a } else { JADE };
        disc(m, [i as f32 * 0.56, 10.8, F + 0.29], 0.22, c, 12);
    }
    // Canopy marquee over the entrance, angled at both ends.
    let edge = MARQUEE;
    let mid = V(0., F + 1.4);
    for i in 0..5 {
        let (a, b) = (edge[i], edge[(i + 1) % 5]);
        for (y, c) in [(5.62, 0x8a2d26), (4.1, 0xfff0cc)] {
            m.tri(pt(mid, y), pt(a, y), pt(b, y), c, 1.);
        }
        if i == 4 {
            continue;
        }
        let along = (b - a).unit();
        let long = (b - a).len();
        let c = (a + b) * 0.5;
        m.oriented(pt(c, 4.85), [long, 1.44, 0.12], 0xfff3dc, along);
        for y in [4.12, 5.6] {
            m.oriented(pt(c, y), [long + 0.1, 0.2, 0.26], 0xb3352b, along);
        }
    }
    // Scrolled crest along the top, as the first marquee had.
    for i in -5..=5 {
        let h = 0.75 - 0.1 * (i as f32).abs();
        m.bx(
            [i as f32 * 0.5, 5.7 + h / 2., F + 3.35],
            [0.36, h, 0.1],
            GOLD,
        );
    }
    let z = F + 3.55;
    lettering(m, [0., 4.86, z], V(1., 0.), "FIRST FRIDAY", 0.09, 0xd0281c);
    // Minaret blade sign, tied back to the piers.
    let y = [6.1, 15.6];
    for w in [[0, 1], [1, 2]] {
        let (a, b) = (BLADE[w[0]], BLADE[w[1]]);
        let (l, c) = ((b - a).unit(), (a + b) * 0.5);
        let wide = (b - a).len();
        let out = V(-l.1, l.0);
        let mid = (y[0] + y[1]) / 2.;
        m.oriented(pt(c, mid), [wide, y[1] - y[0], 0.14], 0x9e2a22, l);
        let q = c + out * 0.06;
        m.oriented(pt(q, mid), [wide - 0.3, 9.2, 0.1], 0x17404a, l);
        let q = c + out * 0.2;
        for (i, ch) in "ORIENTAL".chars().enumerate() {
            let at = pt(q, y[1] - 1.2 - i as f32 * 1.1);
            // Wide strokes, so that the name reads from across the street.
            lettering(m, at, l * 2.3, ch.encode_utf8(&mut [0; 4]), 0.078, 0xffa23a);
        }
    }
    let q = V(0., F + 1.15);
    m.oriented(pt(q, 10.85), [1.3, 9.4, 0.5], 0x9e2a22, V(1., 0.));
    m.drum(q, 15.6, 0.22, 1.25, GOLD, 20);
    m.drum(q, 15.82, 0.3, 0.6, 0x9e2a22, 20);
    onion(m, q, 16.1, 1.25, 0x2a8f86);
    for s in [-1., 1.] {
        onion(m, V(s * 1.2, F + 0.85), 15.8, 0.5, 0x2a8f86);
        for h in [9., 12.2] {
            let a = [s * 0.8, h, F + 0.8];
            rod(m, a, [s * 3.3, h + 0.4, F - 0.2], 0.035, IRON);
        }
    }
}
/// Plan of the marquee, from the left end round to the right.
const MARQUEE: [V; 5] = [
    V(-4.3, F),
    V(-3.5, F + 3.4),
    V(0., F + 3.42),
    V(3.5, F + 3.4),
    V(4.3, F),
];
/// Two-storey brick shops that step out to the sidewalk.
pub(super) fn block(m: &mut Mesh, p: V, r: V, deep: f32, name: &str) {
    let h = 6.;
    let left = p.0 < 0.;
    let (x, z, w) = (p.0, p.1 + r.1, r.0 * 2.);
    let back = z - deep;
    let wall = if left { 0xb49172 } else { 0x975645 };
    m.bx([x, h / 2., (z + back) / 2.], [w, h, z - back], wall);
    roof(m, x, (z + back) / 2., w, z - back, h, CREAM);
    let trim = if left { 0x2c5a50 } else { 0x2b3f66 };
    shopfront(m, x, w - 0.9, z + 0.02, 2.75, trim, 0xc9503a);
    m.bx([x, 3.12, z + 0.16], [w - 0.3, 0.62, 0.3], trim);
    let cloth = [if left { 0xc9503a } else { 0x2f8f98 }, CREAM];
    lettering(m, [x, 3.12, z + 0.36], V(1., 0.), name, 0.075, 0xffe0a0);
    for s in [-1., 1.] {
        awning(m, x + s * 2.3, 2.9, 2.85, z + 0.2, 1., cloth);
        m.bx(
            [x + s * (w / 2. - 0.24), h / 2., z + 0.1],
            [0.48, h, 0.3],
            wall,
        );
    }
    for i in -1..=1 {
        window(m, [x + i as f32 * 2.3, 4.55, z + 0.04], 1.3, 1.5, 2, CREAM);
    }
    // Corbelled brick under the cornice.
    for i in 0..16 {
        let q = x - w / 2. + (i as f32 + 0.5) * w / 16.;
        m.bx([q, 5.62, z + 0.14], [0.24, 0.3, 0.26], wall);
    }
    m.bx([x, 5.88, z + 0.18], [w + 0.2, 0.26, 0.5], CREAM);
    // What the window displays: spines, or album covers.
    for i in 0..22 {
        let s = if i < 11 { -1. } else { 1. };
        let q = x + s * 2.25 + ((i % 11) as f32 - 5.) * 0.2;
        let c = [0xc9503a, 0xf0c65a, 0x3767a0, 0x5d9a80, 0xe9e0cc][i * 7 % 5];
        let tall = 0.42 + 0.06 * (i * 5 % 4) as f32;
        m.bx([q, 0.95 + tall / 2., z + 0.18], [0.15, tall, 0.08], c);
    }
    mural_side(
        m,
        [x - w / 2. - 0.02, 0.5, back + 0.6],
        deep - 1.,
        4.9,
        usize::from(!left),
    );
}
/// Local z = 0 is the glass. The apron ends at the collision boundary.
pub(super) const APRON: f32 = 1.95;
pub(super) const CAT: V = V(-18., -20. - APRON);
const INK: u32 = 0x211c25;
const TEAL: u32 = 0x164042;

fn storefront(m: &mut Mesh, w: f32, d: f32, wall: u32, trim: u32) {
    m.bx([0., 2.25, -d / 2.], [w, 4.5, d], wall);
    roof(m, 0., -d / 2., w, d, 4.5, trim);
    for (y, h, z, c) in [
        (0.26, 0.52, 0.12, trim),
        (2.96, 0.14, 0.22, INK),
        (4.28, 0.18, 0.18, trim),
        (4.48, 0.12, 0.32, wall),
    ] {
        m.bx([0., y, z / 2.], [w, h, z], c);
    }
    for s in [-1., 1.] {
        let x = s * 2.15;
        m.bx([x, 1.69, 0.06], [2.86, 2.48, 0.14], trim);
        // Amber transom, darker display recess and reflected strip of sky.
        m.glow(|m| {
            panel(m, [x, 1.64, 0.135], 2.65, 2.13, 0xa95629);
            panel(m, [x, 2.53, 0.14], 2.65, 0.32, 0xffbb62);
        });
        for u in [-1., 0., 1.] {
            panel(m, [x + u * 0.82, 2.53, 0.15], 0.055, 0.34, trim);
        }
        m.bx([x, 2.33, 0.19], [2.7, 0.09, 0.12], trim);
        m.bx([x, 0.53, 0.24], [2.9, 0.13, 0.48], wall);
        m.bx([s * 0.72, 1.48, 0.13], [0.13, 2.96, 0.28], trim);
        for y in [0.22, 2.84] {
            m.bx([s * 0.72, y, 0.15], [0.23, 0.2, 0.34], wall);
        }
    }
    m.bx([0., 1.42, 0.08], [1.32, 2.84, 0.22], trim);
    panel(m, [0., 1.77, 0.2], 1., 1.66, GLASS);
    m.bx([0.5, 1.23, 0.25], [0.05, 0.42, 0.09], GOLD);
    m.bx([0., 0.04, APRON / 2.], [w, 0.08, APRON], 0x634638);
    for i in 0..10 {
        m.bx(
            [0., 0.09, 0.1 + i as f32 * 0.194],
            [w, 0.04, 0.18],
            [0x916045, 0x855436, 0x885941][i % 3],
        );
    }
}

fn ears(m: &mut Mesh, at: Pt, r: f32, fur: u32) {
    for s in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| plus(at, [s * x * r, y * r, z * r]);
        m.tri(p(0.1, 0.55, 0.), p(1., 0.2, 0.), p(0.94, 1.48, 0.), fur, 1.);
        m.tri(
            p(0.45, 0.65, 0.03),
            p(0.86, 0.5, 0.03),
            p(0.84, 1.19, 0.03),
            0xd97a66,
            1.,
        );
    }
}
fn sleeper(m: &mut Mesh, at: Pt, fur: u32) {
    let p = |x, y, z| plus(at, [x, y, z]);
    dot(m, p(0.1, 0.2, 0.), [0.48, 0.24, 0.22], fur);
    dot(m, p(-0.26, 0.25, 0.095), [0.24, 0.22, 0.2], fur);
    ears(m, p(-0.26, 0.25, 0.16), 0.235, fur);
    for s in [-1., 1.] {
        panel(
            m,
            p(-0.26 + s * 0.102, 0.25, 0.29),
            0.118,
            0.028,
            if fur == INK { LIT } else { INK },
        );
        dot(
            m,
            p(-0.26 + s * 0.105, 0.063, 0.22),
            [0.105, 0.065, 0.1],
            CREAM,
        );
    }
    for x in [0., 0.14, 0.28] {
        rod(m, p(x, 0.425, 0.), p(x + 0.04, 0.32, 0.18), 0.032, MAROON);
    }
    tube(
        m,
        p(0.47, 0.17, 0.09),
        p(0.04, 0.08, 0.23),
        0.084,
        0.055,
        fur,
        6,
    );
}
pub(super) fn cat_cafe(m: &mut Mesh, w: f32, d: f32) {
    storefront(m, w, d, 0xb77152, TEAL);
    for i in 0..3 {
        let x = if i == 1 { 0.18 } else { -0.16 };
        let y = 1.22 + i as f32 * 0.48;
        disc(m, [x, y, 0.22], 0.095, LIT, 8);
        for j in -1..=1 {
            disc(
                m,
                [x + j as f32 * 0.106, y + 0.17 - 0.04 * (j * j) as f32, 0.22],
                0.045,
                LIT,
                6,
            );
        }
    }
    m.bx([0., 3.61, 0.16], [7.91, 1.18, 0.33], TEAL);
    for y in [3.09, 4.13] {
        panel(m, [0., y, 0.34], 7.72, 0.04, GOLD);
    }
    lettering(
        m,
        [0.54, 3.6, 0.35],
        V(1., 0.),
        "THE CAT CAFE",
        0.088,
        0xffd495,
    );
    // Enamel shop cat, pink nose and whiskers.
    disc(m, [-3.18, 3.83, 0.38], 0.77, GOLD, 20);
    disc(m, [-3.18, 3.83, 0.39], 0.72, INK, 20);
    ears(m, [-3.18, 3.83, 0.4], 0.73, INK);
    disc(m, [-3.18, 3.7, 0.42], 0.085, 0xf19187, 6);
    for s in [-1., 1.] {
        disc(m, [-3.18 + s * 0.29, 3.95, 0.41], 0.115, LIT, 9);
        panel(m, [-3.18 + s * 0.29, 3.95, 0.42], 0.038, 0.19, INK);
        for y in [-0.1, 0.1] {
            rod(
                m,
                [-3.18 + s * 0.25, 3.63, 0.43],
                [-3.18 + s * 0.89, 3.63 + y, 0.43],
                0.021,
                CREAM,
            );
        }
    }
    m.bx([-2.14, 1.43, 0.32], [2.65, 0.09, 0.39], OAK);
    sleeper(m, [-2.7, 1.48, 0.32], INK);
    sleeper(m, [-1.56, 0.61, 0.34], 0xe58534);
    for i in 0..15 {
        m.drum(V(2.22, 0.31), 0.6 + i as f32 * 0.077, 0.072, 0.103, PINE, 7);
    }
    for (x, y, c) in [(1.67, 1.04, 0x697389), (2.63, 1.72, CREAM)] {
        m.bx([x, y, 0.34], [1.32, 0.12, 0.45], 0x673825);
        sleeper(m, [x, y + 0.06, 0.32], c);
    }
    // Two little bistro tables behind a low rail.
    for s in [-1., 1.] {
        let q = V(s * 2.25, 1.14);
        m.drum(q, 0.11, 0.72, 0.067, IRON, 7);
        m.drum(q, 0.8, 0.09, 0.51, PINE, 12);
        m.drum(q, 0.89, 0.17, 0.1, CREAM, 8);
        for x in [1.06, 1.58, 2.1, 2.62, 3.14, 3.66] {
            m.bx([s * x, 0.5, 1.87], [0.05, 0.8, 0.05], TEAL);
        }
        m.bx([s * 2.36, 0.9, 1.87], [2.71, 0.065, 0.09], TEAL);
    }
    m.bx([-3.29, 0.81, 1.81], [1.34, 1.43, 0.15], PINE);
    panel(m, [-3.29, 0.82, 1.898], 1.21, 1.31, 0x162728);
    for (y, text) in [(1.11, "PURR"), (0.57, "OVER")] {
        lettering(m, [-3.29, y, 1.91], V(1., 0.), text, 0.044, CREAM);
    }
    sleeper(m, [2.51, 4.94, -0.06], 0xf39742);
}
pub(super) fn tail(m: &mut Mesh, q: V, t: f32) {
    let mut a = pt(q + V(2.95, 0.04), 5.09);
    for i in 0..8 {
        let u = (i + 1) as f32 / 8.;
        let b = pt(
            q + V(
                2.95 + 0.46 * u * (t * 2.7 - u).sin(),
                0.05 + 0.44 * (u * 4.).min(1.),
            ),
            5.09 - 0.84 * u * u,
        );
        tube(
            m,
            a,
            b,
            0.072,
            0.069,
            [0xeb8232, 0xa2401c, 0xffac55][i % 3],
            6,
        );
        a = b;
    }
}

/// A painted hull with pointed stems, sheer strakes and two thwarts.
fn canoe(m: &mut Mesh) {
    let p = |i: usize, y: f32| {
        let u = i as f32 / 5. - 1.;
        [
            u * 3.43,
            5.23 + 0.45 * u * u + y * (1. - u * u),
            0.1 + 0.46 * (1. - u * u),
        ]
    };
    for i in 0..10 {
        for (lo, hi, c) in [
            (-0.31, -0.14, 0x8d291e),
            (-0.14, 0.18, 0xdf4621),
            (0.18, 0.25, PINE),
        ] {
            m.quad([p(i, lo), p(i + 1, lo), p(i + 1, hi), p(i, hi)], c, 1.);
        }
        let far = |j| {
            let [x, y, z] = p(j, 0.25);
            [x, y, 0.2 - z]
        };
        m.quad(
            [p(i, 0.25), p(i + 1, 0.25), far(i + 1), far(i)],
            0x603e26,
            1.,
        );
        for [a, b] in [[p(i, 0.25), p(i + 1, 0.25)], [far(i), far(i + 1)]] {
            tube(m, a, b, 0.049, 0.049, 0xea5423, 6);
        }
    }
    for i in [3, 7] {
        let a = p(i, 0.25);
        rod(m, a, plus(a, [0., 0., 0.2 - 2. * a[2]]), 0.075, PINE);
        m.bx([a[0], 4.97, 0.08], [0.1, 0.68, 0.48], IRON);
    }
}
fn tent(m: &mut Mesh) {
    // Two-tone fly pulled back from the mesh inner.
    let apex = [2.55, 1.76, 1.55];
    let back = [2.55, 1.69, 0.46];
    for s in [-1., 1.] {
        let a = [2.55 + s * 1.18, 0.14, 1.87];
        let b = [a[0], 0.14, 0.42];
        let fold = [2.55 + s * 0.79, 0.85, 1.78];
        let rear = [fold[0], 0.82, 0.44];
        m.quad([a, b, rear, fold], 0xb84015, 1.);
        m.quad([fold, rear, back, apex], 0xff8b22, 1.);
        let hem = [2.55 + s * 0.79, 0.14, 1.87];
        m.tri(apex, hem, [2.55, 0.14, 1.87], 0x162126, 1.);
        m.tri(apex, fold, hem, 0xe65417, 1.);
        m.tri(hem, fold, a, 0xffad38, 1.);
        for (u, v) in [(a, fold), (fold, apex), (hem, apex), (a, b)] {
            rod(m, u, v, 0.024, CREAM);
        }
        rod(m, a, [2.55, 0.14, 1.87], 0.058, INK);
    }
    rod(m, apex, back, 0.04, IRON);
}
fn gear_window(m: &mut Mesh) {
    for (x, c) in [(-3.04, 0xd54126), (-2.31, TEAL)] {
        m.bx([x, 1.38, 0.29], [0.62, 1.04, 0.29], c);
        dot(m, [x, 1.89, 0.29], [0.35, 0.2, 0.17], c);
        m.bx([x, 1.22, 0.46], [0.48, 0.43, 0.13], 0x342e27);
        for s in [-1., 1.] {
            m.bx([x + s * 0.17, 1.7, 0.45], [0.056, 0.55, 0.04], INK);
            panel(m, [x + s * 0.17, 1.64, 0.49], 0.096, 0.09, STEEL);
        }
        panel(m, [x, 1.25, 0.54], 0.15, 0.12, PINE);
    }
    for (x, r, c) in [
        (-1.44, 0.31, 0xffb41c),
        (2.47, 0.18, IRON),
        (3.05, 0.18, IRON),
    ] {
        let rope = x < 0.;
        for j in 0..if rope { 3 } else { 1 } {
            let p = |i: usize| {
                let (s, b) = (i as f32 * TAU / 14.).sin_cos();
                [
                    x + s * (r - j as f32 * 0.054),
                    1.54 + b * (0.65 - j as f32 * 0.061),
                    0.31,
                ]
            };
            for i in 0..14 {
                rod(m, p(i), p(i + 1), 0.031, c);
            }
        }
        if rope {
            m.bx([x, 2.05, 0.33], [0.15, 0.39, 0.1], TEAL);
        } else {
            for i in -2..=2 {
                panel(m, [x, 1.54 + i as f32 * 0.16, 0.3], 0.32, 0.039, CREAM);
            }
            m.bx([x, 1.51, 0.36], [0.17, 0.38, 0.13], 0xc94d25);
        }
    }
    for x in [1.09, 1.42, 1.75] {
        m.bx([x, 1.44, 0.29], [0.164, 1.67, 0.093], 0x145564);
        dot(m, [x, 2.21, 0.32], [0.095, 0.1, 0.08], 0xe34819);
        for y in [0.84, 1.94, 2.09] {
            panel(m, [x, y, 0.35], 0.16, 0.086, BULB);
        }
        m.bx([x, 1.33, 0.38], [0.13, 0.39, 0.09], INK);
    }
}
pub(super) fn wild_gear(m: &mut Mesh, w: f32, d: f32) {
    storefront(m, w, d, 0x603e26, 0x112728);
    // Salvaged cedar with old nail heads and split grain.
    for i in 0..10 {
        let x = -w / 2. - 0.01;
        let y = 0.24 + i as f32 * 0.45;
        let z = -d + 0.2;
        let k = [0x67442e, 0x513c30, 0x6a4e39, 0x603e26][i % 4];
        m.quad(
            [
                [x, y - 0.21, z],
                [x, y - 0.21, 0.],
                [x, y + 0.21, 0.],
                [x, y + 0.21, z],
            ],
            k,
            1.,
        );
        let l = -1.1 - (i * 3 % 7) as f32;
        rod(
            m,
            [x - 0.02, y, l],
            [x - 0.02, y + 0.06, l - 1.3],
            0.016,
            0x302820,
        );
        for u in [-0.23, -3.6, -7.] {
            dot(m, [x, y, u], [0.033; 3], IRON);
        }
        let q = [x - 0.08, y, -0.45 - (i * 7 % 5) as f32 * 0.32];
        dot(m, q, [0.14, 0.116, 0.2], [0xce4223, JADE, BULB][i % 3]);
        dot(m, plus(q, [-0.134, 0., 0.]), [0.034; 3], IRON);
    }
    m.bx([0., 3.61, 0.16], [7.84, 1.14, 0.33], 0x122825);
    lettering(m, [0.76, 3.68, 0.35], V(1., 0.), "WILD GEAR", 0.094, LIT);
    for (x, y, z, c) in [(-3.09, 4.09, 0.36, JADE), (-2.55, 3.88, 0.37, CREAM)] {
        m.tri([x - 0.61, 3.21, z], [x, y, z], [x + 0.61, 3.21, z], c, 1.);
        m.tri(
            [x - 0.18, y - 0.25, z + 0.01],
            [x, y, z + 0.01],
            [x + 0.18, y - 0.25, z + 0.01],
            0xffffff,
            1.,
        );
    }
    canoe(m);
    gear_window(m);
    tent(m);
}

const SOOT: u32 = 0x17191c;
const PIPE: V = V(-4.16, 1.94);

/// The firebox sits lower than the cook chamber. The far end draws the smoke.
fn smoker(m: &mut Mesh) {
    let mut metal = m.coat();
    let m = &mut metal;
    for x in [-3.35, -1.16] {
        for z in [1.53, 2.35] {
            m.bx([x, 0.65, z], [0.1, 1.08, 0.1], SOOT);
        }
        disc(m, [x, 0.36, 2.44], 0.28, SOOT, 12);
        disc(m, [x, 0.36, 2.45], 0.1, STEEL, 9);
    }
    m.bx([-2.25, 0.51, 1.94], [2.5, 0.08, 0.9], IRON);
    for (a, b, y, r) in [(-3.74, -0.81, 1.37, 0.61), (-0.91, -0.06, 0.84, 0.4)] {
        tube(m, [b, y, 1.94], [a, y, 1.94], r, r, SOOT, 16);
        for x in [a + 0.06, b - 0.06] {
            tube(
                m,
                [x, y, 1.94],
                [x + 0.068, y, 1.94],
                r + 0.025,
                r + 0.025,
                0x453b36,
                16,
            );
        }
    }
    for x in [-2.85, -1.68] {
        for dx in [-0.48, 0.48] {
            rod(m, [x + dx, 1.39, 2.56], [x + dx, 1.82, 2.37], 0.022, IRON);
            rod(m, [x + dx, 1.82, 2.37], [x + dx, 1.97, 2.07], 0.022, IRON);
        }
        m.bx([x, 1.41, 2.61], [0.68, 0.07, 0.13], PINE);
        disc(m, [x, 1.74, 2.47], 0.106, CREAM, 10);
        rod(m, [x, 1.74, 2.49], [x + 0.034, 1.81, 2.49], 0.015, INK);
    }
    m.bx([-2.25, 1.13, 2.72], [2.99, 0.08, 0.48], 0x332c28);
    for i in 0..4 {
        panel(
            m,
            [-0.72 + i as f32 * 0.14, 0.84, 2.36],
            0.056,
            0.16,
            0xff8531,
        );
    }
    tube(m, [-3.68, 1.61, 1.94], pt(PIPE, 1.61), 0.16, 0.16, SOOT, 10);
    m.drum(PIPE, 1.55, 1.8, 0.142, SOOT, 12);
    for y in [1.98, 3.26] {
        m.drum(PIPE, y, 0.095, 0.18, 0x4c3e34, 12);
    }
    m.drum(PIPE, 3.36, 0.01, 0.126, 0x090807, 10);
}
/// End grain, bark and the pale faces of fresh splits.
fn firewood(m: &mut Mesh) {
    for i in 0..4 {
        for j in 0..5 - i {
            let x = -3.78 + (j as f32 + i as f32 * 0.5) * 0.31;
            let y = 0.25 + i as f32 * 0.255;
            let z = 3.48 - 0.045 * ((i * 5 + j) % 3) as f32;
            tube(m, [x, y, 2.89], [x, y, z], 0.154, 0.155, 0x603e26, 6);
            disc(m, [x, y, z + 0.01], 0.132, [PINE, OAK, 0xbb8851][j % 3], 6);
            m.tri(
                [x, y, z + 0.02],
                [x + 0.13, y, z + 0.02],
                [x + 0.06, y + 0.11, z + 0.02],
                CREAM,
                1.,
            );
        }
    }
}
fn picnic(m: &mut Mesh, q: V) {
    for s in [-1., 1.] {
        let x = s * 0.77;
        for t in [-1., 1.] {
            rod(
                m,
                pt(q + V(x, t * 0.55), 0.11),
                pt(q + V(x, -t * 0.24), 0.86),
                0.062,
                0x603e26,
            );
        }
        m.bx(pt(q + V(x, 0.), 0.43), [0.11, 0.12, 1.49], IRON);
        m.bx(pt(q + V(0., s * 0.67), 0.53), [2.3, 0.1, 0.29], OAK);
    }
    for i in -1..=1 {
        m.bx(
            pt(q + V(0., i as f32 * 0.26), 0.87),
            [2.34, 0.1, 0.25],
            PINE,
        );
    }
    for x in [-0.59, 0.45] {
        let p = q + V(x, 0.);
        m.oriented(pt(p, 0.94), [0.69, 0.02, 0.52], 0xe5a58b, V(0.99, x * 0.31));
        for j in -1..=1 {
            m.bx(
                pt(p + V(j as f32 * 0.12, 0.), 0.99),
                [0.1, 0.08, 0.31],
                0x673425,
            );
        }
    }
    m.drum(q, 0.92, 0.27, 0.07, 0x992317, 7);
    m.drum(q, 1.19, 0.08, 0.033, CREAM, 6);
}
fn longhorn(m: &mut Mesh) {
    let ivory = 0xf1d29a;
    for s in [-1., 1.] {
        let p = |x, y| [s * x, y, 0.19];
        tube(m, p(0.22, 5.85), p(1.14, 5.76), 0.21, 0.135, ivory, 8);
        tube(m, p(1.14, 5.76), p(1.74, 6.01), 0.136, 0.087, ivory, 8);
        tube(m, p(1.74, 6.01), p(2.02, 6.49), 0.09, 0.004, ivory, 8);
        dot(m, p(0.43, 5.57), [0.21, 0.21, 0.19], ivory);
        dot(m, [s * 0.43, 5.58, 0.34], [0.141, 0.132, 0.11], INK);
        dot(m, [s * 0.126, 5.11, 0.39], [0.066, 0.12, 0.069], INK);
    }
    tube(m, [0., 5., 0.18], [0., 5.87, 0.18], 0.2, 0.48, ivory, 8);
    dot(m, [0., 5.87, 0.18], [0.5, 0.27, 0.46], ivory);
}

pub(super) const PIT_DEPTH: f32 = 3.65;
const BBQ: V = V(-28.2, -23.4 - PIT_DEPTH);
pub(super) fn barbecue(m: &mut Mesh, w: f32, d: f32) {
    storefront(m, w, d, 0x975645, SOOT);
    for i in 0..9 {
        m.bx(
            [0., 0.09, APRON + 0.09 + i as f32 * 0.188],
            [w, 0.04, 0.177],
            [0x603e26, 0x6a4e39][i % 2],
        );
    }
    // Weathered corrugated fascia and a return along the west wall.
    let mut metal = m.coat();
    // Fold one sheet instead of closing every rib with hidden faces.
    for (n, side) in [(60, false), (24, true)] {
        let step = if side { 0.21 } else { w / n as f32 };
        for i in 0..n {
            let c = [0x83402d, 0x674337, 0x764633, 0x915239, 0x663b2b][i % 5];
            let p = |u: f32, y: f32| {
                let x = (i as f32 + u) * step;
                let relief = if u == 0.5 { 0.084 } else { 0.022 };
                if side {
                    [-w / 2. - relief, y, -x]
                } else {
                    [x - w / 2., y, 0.13 + relief]
                }
            };
            for (a, b) in [(0., 0.5), (0.5, 1.)] {
                metal.quad([p(a, 2.95), p(b, 2.95), p(b, 4.37), p(a, 4.37)], c, 1.);
            }
            if !side && i % 3 == 0 {
                let h = 0.12 + 0.063 * (i % 7) as f32;
                metal.tri(
                    plus(p(0.5, 4.35), [0., 0., 0.01]),
                    plus(p(1., 4.35), [0., 0., 0.01]),
                    plus(p(0.5, 4.35 - h), [0., 0., 0.01]),
                    0xa8582e,
                    1.,
                );
            }
        }
    }
    drop(metal);
    m.bx([0., 3.67, 0.29], [8.13, 1.29, 0.17], 0x23191a);
    lettering(
        m,
        [0., 3.67, 0.4],
        V(1., 0.),
        "TOAST OAK BBQ",
        0.097,
        0xff5028,
    );
    for s in [-1., 1.] {
        panel(m, [0., 3.67 + s * 0.581, 0.4], 7.97, 0.046, 0xff8531);
        panel(m, [s * 3.97, 3.67, 0.4], 0.043, 1.17, 0xff8531);
        for i in 0..4 {
            m.bx(
                [s * (1.3 + i as f32 * 0.57), 1.46, 0.16],
                [0.053, 1.83, 0.06],
                SOOT,
            );
        }
    }
    longhorn(m);
    smoker(m);
    firewood(m);
    for x in [-3.95, -2.29] {
        m.bx([x, 0.59, 3.23], [0.064, 0.98, 0.071], IRON);
    }
    picnic(m, V(2.37, 1.09));
    picnic(m, V(2.37, 2.81));
}
/// The arena pass draws opaque triangles. Thin the ribbons at both ends.
pub(super) fn chimney(m: &mut Mesh, q: V, t: f32) {
    for j in 0..3 {
        let phase = j as f32 / 3.;
        let age = (t * 0.31 + phase).fract();
        let at = |i: usize, s: f32| {
            let v = i as f32 / 7.;
            let h = age + v * 0.46;
            let width = (PI * v).sin() * (0.16 + 0.32 * h) * (1. - age) * (age * 12.).min(1.);
            let x = -1.48 * h + 0.34 * h * (h * 9. - t * 2.).sin() + s * width;
            pt(q + PIPE + V(x, phase * 0.08 + h * 0.14), 3.36 + h * 2.44)
        };
        for i in 0..7 {
            m.quad(
                [at(i, -1.), at(i, 1.), at(i + 1, 1.), at(i + 1, -1.)],
                0xe3d8ce,
                0.99 - i as f32 * 0.019,
            );
        }
    }
}

/// One-storey shop with its front at `z`.
pub(super) fn low_shop(m: &mut Mesh, x: f32, z: f32, [w, d]: [f32; 2], c: [u32; 2], name: &str) {
    let h = 4.4;
    m.bx([x, h / 2., z - d / 2.], [w, h, d], c[0]);
    roof(m, x, z - d / 2., w, d, h, c[1]);
    shopfront(m, x, w - 1.4, z + 0.02, 2.9, OAK, IRON);
    m.bx([x, 3.6, z + 0.12], [w - 0.6, 0.8, 0.2], IRON);
    lettering(m, [x, 3.6, z + 0.28], V(1., 0.), name, 0.09, 0xffd9a0);
}
/// East patio, just beyond the playable sidewalk.
pub(super) fn cafe(m: &mut Mesh, x: f32) {
    let z = -27.2;
    low_shop(m, x, z, [11., 10.], [0xe2a23f, MAROON], "GELATO");
    flat(m, [x - 5.4, x + 5.4], [z, -23.4], 0.012, 0xb88d72);
    // Patio behind the line: railing, tables and umbrellas.
    for i in 0..=8 {
        let q = x - 5.2 + i as f32 * 1.3;
        m.bx([q, 0.5, -23.6], [0.07, 1., 0.07], IRON);
    }
    for y in [0.45, 1.] {
        m.bx([x, y, -23.6], [10.4, 0.06, 0.06], IRON);
    }
    for i in -1..=1 {
        let q = V(x + i as f32 * 3.3, -25.2);
        let c = [0xc9503a, CREAM, 0x2f8f98][(i + 1) as usize];
        m.rigid(pt(q, 0.), |m| table(m, q, c));
    }
    for i in 0..6 {
        let q = V(x - 4.8 + i as f32 * 1.9, -23.9);
        m.bx(pt(q, 0.26), [1.3, 0.5, 0.45], OAK);
        shrub(m, q, 0.5, 0.75, [0xffb52e, 0xff5a4a, 0xd04ae0][i % 3]);
    }
}
pub(super) fn table(m: &mut Mesh, q: V, shade: u32) {
    m.drum(q, 0.72, 0.06, 0.48, CREAM, 14);
    m.drum(q, 0., 0.72, 0.06, IRON, 6);
    for i in 0..3 {
        let d = V(0.85, 0.).rot(i as f32 * TAU / 3. + q.0);
        m.oriented(pt(q + d, 0.45), [0.4, 0.07, 0.4], 0xc9503a, d.unit());
        m.oriented(
            pt(q + d * 1.22, 0.75),
            [0.05, 0.55, 0.4],
            0xc9503a,
            d.unit(),
        );
        m.drum(q + d, 0., 0.44, 0.05, IRON, 5);
    }
    m.drum(q, 0.7, 1.9, 0.04, OAK, 6);
    for i in 0..8 {
        let v = |i: usize| pt(q + V(1.35, 0.).rot(i as f32 * TAU / 8.), 2.15);
        let k = if i % 2 == 0 { shade } else { CREAM };
        m.tri(v(i), v(i + 1), pt(q, 2.72), k, 1.);
    }
}
/// The new Tennyson: apartments in boxes of brick, panel and cedar.
pub(super) fn flats(m: &mut Mesh, x: f32) {
    let (z, w, h) = (-23.9, 12., 11.6);
    let left = x < 0.;
    m.bx([x, h / 2., z - 6.], [w, h, 12.], 0x59636b);
    roof(m, x, z - 6., w, 12., h, IRON);
    shopfront(m, x, 11., z + 0.05, 3., IRON, OAK);
    m.bx([x, 3.3, z + 0.5], [w, 0.3, 1.2], OAK);
    for i in 0..3 {
        let q = x + (i as f32 - 1.) * 3.9;
        let skin = [0x904c39, 0xd9d6cc, 0xbb7244][if left { i } else { 2 - i }];
        let deep = [0.5, 0.2, 0.7][i];
        m.bx([q, 7.5, z + deep / 2.], [3.7, 7.8, deep], skin);
        for f in 0..3 {
            let y = 4.95 + f as f32 * 2.6;
            window(m, [q, y, z + deep + 0.03], 2.4, 1.7, 3, IRON);
            if (i + f) % 2 == 0 {
                // Balcony with a slatted rail and somebody's plants.
                let e = z + deep + 0.75;
                m.bx([q, y - 1.05, e], [3., 0.14, 1.4], IRON);
                m.bx([q, y - 0.2, e + 0.66], [3., 0.07, 0.07], STEEL);
                for j in 0..=12 {
                    let dx = -1.45 + j as f32 * 0.242;
                    m.bx([q + dx, y - 0.6, e + 0.66], [0.035, 0.8, 0.035], STEEL);
                }
                shrub(m, V(q - 1., e + 0.2), y - 0.98, 0.7, 0xff5a4a);
            }
        }
    }
    if !left {
        // The big wall over the one-storey neighbor is Berkeley's best canvas.
        mural_side(m, [x - w / 2. - 0.02, 4.8, z - 11.4], 11., 6.2, 1);
    }
}
pub(super) fn wheel(m: &mut Mesh, at: Pt, r: f32) {
    m.bx(at, [r * 1.9, r * 1.5, 0.2], IRON);
    m.bx(at, [r * 1.5, r * 1.9, 0.2], IRON);
    disc(m, plus(at, [0., 0., 0.11]), r, 0x1b2126, 16);
    disc(m, plus(at, [0., 0., 0.125]), r * 0.58, STEEL, 10);
}
/// Mountain wagon with cladding, roof rails and the weekend on top.
pub(super) fn wagon(m: &mut Mesh, p: V, n: usize) {
    let c = [0x2f5b46, 0x3f6f9a, 0xd8d4c6, 0x8d3b2e, 0x7b8a74, 0x9a7b4c][n % 6];
    let f = if n % 2 == 0 { 1. } else { -1. };
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    // Slabs between a lower and an upper outline: x, height, half width.
    let mut slab = |a: [f32; 4], b: [f32; 4], k: u32, top: u32| {
        let q = |s: [f32; 4], i: usize| {
            let x = if i == 0 || i == 3 { s[0] } else { s[1] };
            let z = if i < 2 { s[3] } else { -s[3] };
            pt(p + V(x * f, z), s[2])
        };
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad([q(a, i), q(a, j), q(b, j), q(b, i)], k, 1.);
        }
        m.quad([q(b, 0), q(b, 1), q(b, 2), q(b, 3)], top, 1.);
    };
    slab(
        [-2.2, 2.2, 0.22, 0.95],
        [-2.25, 2.25, 0.5, 0.97],
        DARK,
        DARK,
    );
    slab([-2.22, 2.22, 0.5, 0.94], [-2.2, 2.14, 0.9, 0.94], c, c);
    slab([-2.2, 2.14, 0.9, 0.94], [-2.14, 1.24, 1.05, 0.89], c, c);
    slab(
        [-2.12, 1.24, 1.03, 0.87],
        [-1.95, 0.5, 1.47, 0.76],
        GLASS,
        c,
    );
    slab([-1.98, 0.54, 1.46, 0.77], [-1.92, 0.46, 1.52, 0.73], c, c);
    for x in [-2.05, -0.95, 0.1] {
        // Pillars lean with the glass.
        for z in [-1., 1.] {
            let a = pt(p + V(x * f, z * 0.87), 0.98);
            let b = pt(p + V((x + 0.17) * f, z * 0.75), 1.46);
            rod(m, a, b, 0.05, c);
        }
    }
    for x in [-1.4, 1.5] {
        for z in [-1., 1.] {
            let q = pt(p + V(x * f, z * 0.88), 0.36);
            wheel(m, q, 0.37);
        }
    }
    m.bx(pt(p + V(-0.75 * f, 0.), 1.02), [0.05, 0.04, 1.86], DARK);
    for z in [-0.6, 0.6] {
        m.bx(pt(p + V(-0.75 * f, z), 1.56), [1.9, 0.06, 0.06], DARK);
        m.bx(
            pt(p + V(2.16 * f, z * 1.1), 0.7),
            [0.1, 0.17, 0.42],
            0xfff3d0,
        );
        m.bx(
            pt(p + V(-2.2 * f, z * 1.2), 0.74),
            [0.08, 0.28, 0.24],
            0xb92020,
        );
    }
    m.bx(pt(p + V(2.2 * f, 0.), 0.66), [0.08, 0.2, 0.7], DARK);
    // Green mountains on white: a Colorado plate.
    m.bx(pt(p + V(-2.26 * f, 0.), 0.62), [0.04, 0.17, 0.4], 0x2d6b48);
    match n % 3 {
        0 => m.bx(pt(p + V(-0.7 * f, -0.2), 1.64), [2.3, 0.16, 0.7], IRON),
        1 => {
            // Kayak, keel up.
            for (a, b, w) in [(-2.1, -1.3, 0.), (-1.3, 0.3, 0.3), (0.3, 1.1, 0.3)] {
                let e = if a < -2. || b > 1. { 0. } else { w };
                let (l, r) = if b > 1. { (0.3, e) } else { (w, 0.3) };
                let q = |x: f32, z: f32, y: f32| pt(p + V(x * f, z), y);
                for s in [-1., 1.] {
                    m.quad(
                        [
                            q(a, 0., 1.72),
                            q(b, 0., 1.72),
                            q(b, s * r, 1.56),
                            q(a, s * l, 1.56),
                        ],
                        0xf08a24,
                        1.,
                    );
                }
            }
        }
        _ => {
            for z in [-0.35, 0.25] {
                m.bx(pt(p + V(-0.75 * f, z), 1.62), [2.2, 0.08, 0.3], PINE);
                m.bx(pt(p + V(-0.75 * f, z), 1.67), [2.2, 0.03, 0.08], 0xc9503a);
            }
        }
    }
    m.2 = old;
}
/// Denver Tramway car on the Berkeley line, back for the evening.
pub(super) fn streetcar(m: &mut Mesh, p: V, r: V) {
    let m = &mut m.coat();
    let w = r.0 * 2.;
    let yellow = 0xe5a227;
    let mut b = |x: f32, y: f32, z: f32, s: Pt, c: u32| m.bx(pt(p + V(x, z), y), s, c);
    b(0., 0.32, 0., [w - 1.6, 0.4, 1.9], IRON);
    b(0., 0.95, 0., [w - 0.3, 0.9, r.1 * 2. - 0.1], yellow);
    b(0., 1.42, 0., [w - 0.24, 0.1, r.1 * 2.], MAROON);
    b(0., 0.56, 0., [w - 0.24, 0.12, r.1 * 2.], MAROON);
    b(0., 1.95, 0., [w - 0.4, 1., r.1 * 2. - 0.24], GLASS);
    b(0., 2.56, 0., [w - 0.3, 0.3, r.1 * 2. - 0.1], CREAM);
    b(0., 2.76, 0., [w, 0.14, r.1 * 2.], 0x59443a);
    b(0., 2.92, 0., [w - 0.7, 0.2, r.1 * 2. - 0.7], 0x6a5146);
    b(0., 3.08, 0., [w - 1.6, 0.24, 1.2], 0x59443a);
    for i in 0..=10 {
        let x = -r.0 + 0.3 + i as f32 * (w - 0.6) / 10.;
        for z in [-1., 1.] {
            b(x, 1.95, z * (r.1 - 0.1), [0.13, 1.02, 0.1], CREAM);
            if i % 2 == 1 {
                b(x, 0.95, z * (r.1 - 0.03), [0.05, 0.7, 0.05], 0xb97f18);
            }
        }
    }
    for s in [-1., 1.] {
        b(s * (r.0 - 0.14), 2.05, 0., [0.12, 0.8, 1.7], GLASS);
        b(s * (r.0 - 0.1), 0.36, 0., [0.2, 0.3, 2.], IRON);
        b(s * (r.0 - 0.07), 1.1, 0., [0.12, 0.34, 0.34], LIT);
        b(s * (r.0 - 0.75), 1.25, r.1 - 0.04, [0.8, 2.1, 0.08], OAK);
        b(s * (r.0 - 0.75), 1.7, r.1, [0.5, 0.9, 0.06], GLASS);
    }
    for x in [-2.9, -1.9, 1.9, 2.9] {
        wheel(m, pt(p + V(x, 1.02), 0.38), 0.36);
    }
    rod(
        m,
        pt(p + V(1., 0.), 3.2),
        pt(p + V(-3.6, 0.), 5.2),
        0.035,
        IRON,
    );
    m.bx(pt(p + V(0., r.1 - 0.03), 2.56), [3.7, 0.36, 0.08], IRON);
    let at = pt(p + V(0., r.1 + 0.06), 2.56);
    lettering(m, at, V(1., 0.), "BERKELEY", 0.062, 0xffe0a0);
    let at = pt(p + V(0., r.1 + 0.02), 1.);
    lettering(m, at, V(1., 0.), "5", 0.08, 0x6b2c22);
}
pub(super) fn food_truck(m: &mut Mesh, p: V, r: V) {
    let left = p.0 < 0.;
    let c = if left { 0x1f9a94 } else { 0xd1492f };
    let w = r.0 * 2.;
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    let mut b = |x: f32, y: f32, z: f32, s: Pt, c: u32| m.bx(pt(p + V(x, z), y), s, c);
    b(0., 0.45, 0., [w - 0.2, 0.3, 2.3], DARK);
    b(-0.6, 1.8, 0., [w - 1.2, 2.5, 2.5], c);
    b(-0.6, 0.95, 0., [w - 1.16, 0.3, 2.54], CREAM);
    b(-0.6, 3.1, 0., [w - 1.2, 0.18, 2.6], CREAM);
    // Cab.
    b(2.68, 1.05, 0., [1.1, 1.2, 2.3], c);
    b(2.6, 2., 0., [0.9, 0.9, 2.2], GLASS);
    b(2.55, 2.5, 0., [1.05, 0.16, 2.3], c);
    b(3.2, 0.95, 0.75, [0.1, 0.25, 0.35], 0xfff3d0);
    b(3.2, 0.95, -0.75, [0.1, 0.25, 0.35], 0xfff3d0);
    b(3.2, 0.5, 0., [0.12, 0.22, 2.4], STEEL);
    // Serving hatch: lit kitchen, counter, shelf of bottles, chalk menu.
    b(-0.7, 2.1, 1.25, [3.1, 1.1, 0.06], IRON);
    b(-0.7, 1.46, 1.29, [3.4, 0.09, 0.18], STEEL);
    b(1.55, 1.95, 1.27, [0.8, 1.2, 0.06], IRON);
    for i in 0..5 {
        b(1.55, 2.35 - i as f32 * 0.2, 1.31, [0.55, 0.06, 0.02], CREAM);
    }
    for i in 0..9 {
        let k = [0xc9503a, 0xf0c65a, 0x5d9a80][i % 3];
        b(-1.9 + i as f32 * 0.3, 1.66, 1.3, [0.11, 0.3, 0.1], k);
    }
    m.2 = old;
    panel(m, pt(p + V(-0.7, 1.29), 2.45), 2.8, 0.22, LIT);
    let cloth = if left { 0xf0c65a } else { 0x2f6d5c };
    awning(m, p.0 - 0.7, 3.4, 3.05, p.1 + 1.26, 0.3, [cloth, CREAM]);
    for x in [-2.1, 2.1] {
        wheel(m, pt(p + V(x, 1.12), 0.42), 0.42);
    }
    m.drum(p + V(-2.2, -0.5), 3.1, 0.35, 0.2, STEEL, 10);
    m.bx(pt(p + V(0.6, -0.4), 3.2), [1.1, 0.12, 0.9], STEEL);
    let name = if left { "TACOS" } else { "GREEN CHILE" };
    let at = pt(p + V(-0.6, 1.42), 0.94);
    lettering(
        m,
        at,
        V(1., 0.),
        name,
        if left { 0.072 } else { 0.066 },
        0xfff0cc,
    );
}
/// Paintings for walls, easels and tents.
pub(super) fn canvas(m: &mut Mesh, at: Pt, w: f32, h: f32, n: usize) {
    m.bx(
        at,
        [w + 0.12, h + 0.12, 0.05],
        if n % 2 == 0 { OAK } else { IRON },
    );
    let q = plus(at, [-w / 2., -h / 2., 0.02]);
    mural_front(m, q, w, h, n);
}
pub(super) fn art_tent(m: &mut Mesh, p: V, r: V, n: usize) {
    let shade = usize::from(p.0 > 0.) + 2 * usize::from(p.1 < -10.);
    let c = [0xf3efe4, 0x2f8f98, 0xe06a4e, 0xf0c65a][shade];
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            m.bx(
                pt(p + V(x * (r.0 - 0.06), z * (r.1 - 0.06)), 1.2),
                [0.09, 2.4, 0.09],
                CREAM,
            );
        }
    }
    // Walls of dark cloth with work hung on every side that shows.
    m.bx(
        pt(p, 1.12),
        [r.0 * 2. - 0.24, 2.24, r.1 * 2. - 0.3],
        0x4a4f58,
    );
    for i in 0..3 {
        let x = (i as f32 - 1.) * 1.2;
        let at = pt(p + V(x, r.1 - 0.1), 1.35 - 0.12 * (i % 2) as f32);
        canvas(m, at, 0.86, 0.9 + 0.3 * (i % 2) as f32, n + i);
    }
    for i in 0..2 {
        let at = pt(p + V(-r.0 + 0.09, -1.1 + i as f32 * 1.2), 0.85);
        mural_side(m, at, 0.95, 0.95, n + i + 1);
    }
    m.bx(
        pt(p + V(0., r.1 - 0.05), 0.42),
        [r.0 * 2. - 0.5, 0.1, 0.3],
        OAK,
    );
    let e = |i: usize, y: f32| {
        let s = [V(-1., -1.), V(1., -1.), V(1., 1.), V(-1., 1.)][i % 4];
        pt(p + V(s.0 * (r.0 + 0.08), s.1 * (r.1 + 0.08)), y)
    };
    for i in 0..4 {
        m.tri(
            e(i, 2.5),
            e(i + 1, 2.5),
            pt(p, 3.2),
            c,
            0.86 + 0.05 * i as f32,
        );
        m.quad(
            [e(i, 2.2), e(i + 1, 2.2), e(i + 1, 2.5), e(i, 2.5)],
            c,
            0.94,
        );
    }
}
/// Raised timber or tile boxes full of flowers. Tops are level enough to stand on.
pub(super) fn planter(m: &mut Mesh, p: V, r: V) {
    let h = 1.2;
    let tiled = r.0 < 1.8;
    let farm = p.1 > 18.;
    let side = if tiled {
        0x2f6f86
    } else if farm {
        0x9caabd
    } else {
        0x6a4e39
    };
    m.bx(
        pt(p, h * 0.42),
        [r.0 * 2. - 0.12, h * 0.84, r.1 * 2. - 0.12],
        side,
    );
    if tiled {
        // Broken-tile mosaic made by the neighbors.
        for i in 0..44 {
            let (col, row) = (i % 11, i / 11);
            let c = [0xf0c65a, 0xc9503a, 0x5d9a80, 0xf1e4c8, 0x3fa7b0][(i * 7 + row) % 5];
            let y = 0.18 + row as f32 * 0.22;
            let x = -r.0 + 0.25 + col as f32 * 0.25;
            panel(m, pt(p + V(x, r.1 - 0.04), y), 0.19, 0.16, c);
            if col < 6 {
                let z = -r.1 + 0.2 + col as f32 * 0.24;
                m.bx(pt(p + V(-r.0 + 0.05, z), y), [0.05, 0.16, 0.18], c);
            }
        }
    } else {
        let n = (r.0 * 2. / 0.5) as i32;
        for i in 0..=n {
            let x = (i as f32 / n as f32 * 2. - 1.) * (r.0 - 0.1);
            let c = if farm { 0x83949b } else { OAK };
            m.bx(pt(p + V(x, r.1 - 0.05), h * 0.42), [0.2, h * 0.84, 0.1], c);
        }
        for i in 0..4 {
            let z = (i as f32 / 1.5 - 1.) * (r.1 - 0.12);
            m.bx(
                pt(p + V(-r.0 + 0.04, z), h * 0.42),
                [0.08, h * 0.84, 0.2],
                OAK,
            );
        }
    }
    let cap = if tiled { CREAM } else { PINE };
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(0., s * (r.1 - 0.12)), 1.08),
            [r.0 * 2., 0.2, 0.24],
            cap,
        );
        m.bx(
            pt(p + V(s * (r.0 - 0.12), 0.), 1.08),
            [0.24, 0.2, r.1 * 2.],
            cap,
        );
    }
    m.bx(
        pt(p, 1.06),
        [r.0 * 2. - 0.4, 0.14, r.1 * 2. - 0.4],
        0x558b44,
    );
    // Few but full: every shrub is a detailed model.
    let n = (r.0 * 2.4) as i32;
    for i in 0..n {
        let s = (p.0 + i as f32 * 2.3).sin();
        let x = ((i as f32 + 0.5) / n as f32 * 2. - 1.) * (r.0 - 0.3);
        for z in [-0.4, 0.4] {
            let c = [0xffb52e, 0xff5a4a, 0xd04ae0, 0xf4f0ff]
                [(i + p.0 as i32).unsigned_abs() as usize % 4];
            shrub(
                m,
                p + V(x + z * 0.3, z * r.1 + s * 0.08),
                1.02,
                1.45 + 0.2 * s,
                c,
            );
        }
        if farm {
            // Sunflowers lean towards the light.
            let q = p + V(x, s * 0.3);
            let top = pt(q + V(0., 0.12), 2.1 + 0.3 * s);
            m.rigid(pt(q, 1.1), |m| {
                rod(m, pt(q, 1.1), top, 0.025, 0x558b44);
                disc(m, plus(top, [0., 0., 0.03]), 0.25, 0xffbc27, 11);
                disc(m, plus(top, [0., 0., 0.05]), 0.12, 0x4a2c1a, 9);
            });
        }
    }
}
pub(super) fn stage(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.52), [r.0 * 2. - 0.16, 1.04, r.1 * 2. - 0.16], IRON);
    for i in 0..10 {
        let x = -r.0 + (i as f32 + 0.5) * r.0 / 5.;
        m.bx(
            pt(p + V(x, 0.), 1.12),
            [r.0 / 5. - 0.03, 0.16, r.1 * 2.],
            OAK,
        );
    }
    // Bunting in papel-picado colors.
    for i in 0..14 {
        let x = -r.0 + (i as f32 + 0.5) * r.0 / 7.;
        let c = [0xc9503a, 0xf0c65a, 0x2f8f98, 0xb64a7c][i % 4];
        let q = |dx: f32, y: f32| pt(p + V(x + dx, r.1 + 0.02), y);
        m.tri(q(-0.17, 1.02), q(0.17, 1.02), q(0., 0.6), c, 1.);
        let z = -r.1 + (i as f32 + 0.5) * r.1 / 7.;
        let q = |dz: f32, y: f32| pt(p + V(-r.0 - 0.02, z + dz), y);
        m.tri(q(-0.12, 1.02), q(0.12, 1.02), q(0., 0.6), c, 1.);
    }
    // Rug, microphone, guitar stand and a small amp. All too slight to hide behind.
    flat(
        m,
        [p.0 - 1.3, p.0 + 1.3],
        [p.1 - 0.9, p.1 + 0.9],
        1.212,
        0x8d3b2e,
    );
    flat(
        m,
        [p.0 - 1.1, p.0 + 1.1],
        [p.1 - 0.7, p.1 + 0.7],
        1.22,
        0xd9b36a,
    );
    rod(m, pt(p, 1.2), pt(p, 2.7), 0.025, IRON);
    rod(m, pt(p, 2.7), pt(p + V(0.3, 0.3), 2.85), 0.025, IRON);
    let g = p + V(1.4, -0.7);
    m.rigid(pt(g, 1.2), |m| {
        disc(m, pt(g, 1.55), 0.28, 0xe89452, 14);
        disc(m, pt(g + V(0., 0.01), 1.92), 0.2, 0xe89452, 14);
        disc(m, pt(g + V(0., 0.02), 1.7), 0.09, IRON, 10);
        rod(m, pt(g, 1.9), pt(g, 2.75), 0.04, 0x603e26);
    });
    m.bx(pt(p + V(-1.7, -1.1), 1.45), [0.7, 0.5, 0.4], 0x59443a);
}
/// Denver paints its utility boxes.
pub(super) fn utility_box(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.07), [r.0 * 2., 0.14, r.1 * 2.], 0x968373);
    m.bx(
        pt(p, 0.86),
        [r.0 * 2. - 0.12, 1.58, r.1 * 2. - 0.12],
        0x1b8390,
    );
    m.bx(pt(p, 1.62), [r.0 * 2., 0.16, r.1 * 2.], 0xf0c65a);
    let n = usize::from(p.0 > 0.);
    let at = pt(p + V(-r.0 + 0.12, r.1 - 0.05), 0.2);
    mural_front(m, at, r.0 * 2. - 0.24, 1.3, 1 - n);
    let at = pt(p + V(-r.0 + 0.05, -r.1 + 0.12), 0.2);
    mural_side(m, at, r.1 * 2. - 0.24, 1.3, 1 - n);
}
pub(super) fn kegs(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.07), [r.0 * 2., 0.14, r.1 * 2.], OAK);
    for i in 0..24 {
        let (a, b, up) = (i % 4, i / 4 % 3, i / 12);
        let q = p + V((a as f32 - 1.5) * r.0 * 0.5, (b as f32 - 1.) * r.1 * 0.66);
        let y = 0.14 + up as f32 * 0.78;
        let c = if (a + b + up) % 5 == 0 {
            0x83949b
        } else {
            0xd6dadb
        };
        m.drum(q, y, 0.76, 0.29, c, 14);
        m.drum(q, y + 0.33, 0.1, 0.298, [0xc9503a, 0x2f6d5c][i % 2], 14);
        m.drum(q, y + 0.76, 0.02, 0.07, IRON, 8);
    }
}
/// Corner shops on the south side. Their flat roofs are good perches.
pub(super) fn corner(m: &mut Mesh, p: V, r: V, name: &str) {
    let left = p.0 < 0.;
    let (w, d, h) = (r.0 * 2., r.1 * 2., 3.2);
    let wall = if left { 0xa85440 } else { 0xe6ddc9 };
    let (x, z) = (p.0, p.1 + r.1);
    m.bx([x, h / 2. - 0.04, p.1], [w - 0.1, h - 0.08, d - 0.1], wall);
    m.bx([x, h - 0.05, p.1], [w - 0.5, 0.1, d - 0.5], 0x7b7f80);
    let cap = if left { CREAM } else { 0x2b3f66 };
    for s in [-1., 1.] {
        m.bx([x + s * (r.0 - 0.13), h - 0.06, p.1], [0.28, 0.24, d], cap);
        m.bx([x, h - 0.06, p.1 + s * (r.1 - 0.13)], [w, 0.24, 0.28], cap);
    }
    // Duckboards, solar panels and a hatch lie flat on the roof.
    for i in 0..9 {
        m.bx(
            [x - 3.4 + i as f32 * 0.3, h + 0.02, p.1 + 1.2],
            [0.24, 0.05, 1.8],
            PINE,
        );
    }
    for i in 0..6 {
        let q = [
            x + 0.6 + (i % 3) as f32 * 1.15,
            h + 0.05,
            p.1 - 1.4 + (i / 3) as f32 * 1.6,
        ];
        m.bx(q, [1.06, 0.08, 1.5], 0x214255);
    }
    if left {
        // Taproom: roll-up doors open on the beer garden.
        for i in 0..3 {
            let q = x - 2.75 + i as f32 * 2.75;
            m.bx([q, 1.2, z], [2.3, 2.3, 0.12], GLASS);
            for j in 0..=3 {
                m.bx(
                    [q, 0.12 + j as f32 * 0.74, z + 0.07],
                    [2.3, 0.07, 0.08],
                    IRON,
                );
                let dx = -1.12 + j as f32 * 0.747;
                m.bx([q + dx, 1.2, z + 0.07], [0.07, 2.3, 0.08], IRON);
            }
            panel(m, [q, 1.95, z + 0.075], 1.8, 0.14, LIT);
        }
        m.bx([x, 2.76, z + 0.04], [6.6, 0.56, 0.14], IRON);
        let at = [x, 2.76, z + 0.16];
        lettering(m, at, V(1., 0.), name, 0.068, 0xffb84a);
        mural_side(m, [x - r.0 + 0.03, 0.3, p.1 - 2.7], 5.4, 2.5, 0);
    } else {
        // Gallery: the back wall is a painting, with a red door.
        mural_front(m, [x - r.0 + 0.3, 0.3, z - 0.03], 6.2, 2.5, 2);
        m.bx([x + 2.8, 1.2, z], [1.3, 2.4, 0.16], 0xc9503a);
        m.bx([x + 2.8, 1.45, z + 0.07], [0.8, 1.3, 0.06], GLASS);
        m.bx([x + 2.8, 2.76, z + 0.05], [2.9, 0.5, 0.16], 0x2b3f66);
        let at = [x + 2.8, 2.76, z + 0.17];
        lettering(m, at, V(1., 0.), name, 0.06, 0xffe0a0);
        mural_side(m, [x - r.0 + 0.03, 0.3, p.1 - 2.7], 5.4, 2.5, 1);
    }
}
/// Brick bungalow with a low gable, as on every side street in Berkeley.
pub(super) fn bungalow(m: &mut Mesh, x: f32, z: f32, n: usize) {
    let wall = [0xb49172, 0x975645, 0xe6ddc9, 0xc49474, 0x6f8f8a][n % 5];
    let tile = [0x5a4a48, 0x47565c, 0x6b4a3c][n % 3];
    let (w, d, h) = (7.2, 7.6, 2.3);
    m.bx([x, h / 2., z], [w, h, d], wall);
    m.bx([x, 0.2, z], [w + 0.2, 0.4, d + 0.2], 0x968373);
    // Shingle courses climb to a ridge that runs away from the alley.
    for s in [-1., 1.] {
        for i in 0..6 {
            let e = |i: usize| (4.2 * (1. - i as f32 / 6.), h - 0.15 + 1.95 * i as f32 / 6.);
            let ((a, y), (b, t)) = (e(i), e(i + 1));
            let k = 0.88 + 0.07 * (i % 3) as f32;
            let q = |x1: f32, y: f32, zz: f32| [x + s * x1, y, z + zz];
            m.quad(
                [
                    q(a, y + 0.05, -4.3),
                    q(a, y + 0.05, 4.3),
                    q(b, t, 4.3),
                    q(b, t, -4.3),
                ],
                tile,
                k,
            );
        }
    }
    let gable = z + d / 2.;
    m.tri(
        [x - 3.6, h, gable],
        [x + 3.6, h, gable],
        [x, h + 1.7, gable],
        CREAM,
        1.,
    );
    for i in -3..=3 {
        let q = i as f32 * 0.8;
        let tall = 1.6 * (1. - q.abs() / 3.6);
        m.bx(
            [x + q, h + tall / 2., gable + 0.03],
            [0.08, tall, 0.06],
            0xb7a88c,
        );
    }
    for s in [-1., 1.] {
        window(m, [x + s * 1.9, 1.35, gable + 0.03], 1.4, 1.2, 2, CREAM);
        // Side windows face the neighbor's lilacs.
        m.bx(
            [x - w / 2. - 0.03, 1.4, z + s * 1.9],
            [0.1, 1.1, 1.5],
            GLASS,
        );
        m.bx(
            [x - w / 2. - 0.08, 0.8, z + s * 1.9],
            [0.2, 0.12, 1.7],
            CREAM,
        );
    }
    m.bx([x, 1.05, gable + 0.04], [1., 2.1, 0.12], 0xc9503a);
    m.bx([x, 0.15, gable + 0.7], [2., 0.3, 1.3], 0x968373);
    m.bx([x + 1.7, 3.4, z - 1.4], [0.9, 2.4, 0.8], 0x904c39);
    m.bx([x + 1.7, 4.62, z - 1.4], [1.05, 0.16, 0.95], CREAM);
}
/// Bicycle that leans in a rack. Thin enough to walk through.
pub(super) fn bicycle(m: &mut Mesh, p: V, c: u32) {
    let at = |z: f32, y: f32| pt(p + V(0.07 * y, z), y);
    for z in [-0.52, 0.52] {
        for i in 0..14 {
            let v = |i: usize| {
                let v = V(0.34, 0.).rot(i as f32 * TAU / 14.);
                at(z + v.0, 0.36 + v.1)
            };
            rod(m, v(i), v(i + 1), 0.025, IRON);
        }
    }
    for (a, b) in [
        ((-0.52, 0.36), (-0.2, 0.82)),
        ((-0.2, 0.82), (0.36, 0.86)),
        ((0.36, 0.86), (0.52, 0.36)),
        ((-0.2, 0.82), (-0.02, 0.34)),
        ((-0.02, 0.34), (0.36, 0.86)),
        ((-0.52, 0.36), (-0.02, 0.34)),
    ] {
        rod(m, at(a.0, a.1), at(b.0, b.1), 0.03, c);
    }
    m.bx(at(-0.22, 0.95), [0.14, 0.06, 0.3], IRON);
    m.bx(at(0.38, 1.0), [0.5, 0.04, 0.05], IRON);
}
pub(super) fn easel(m: &mut Mesh, p: V, n: usize) {
    for x in [-0.4, 0.4] {
        rod(
            m,
            pt(p + V(x, 0.2), 0.),
            pt(p + V(x * 0.3, 0.), 1.9),
            0.03,
            OAK,
        );
    }
    rod(m, pt(p + V(0., -0.6), 0.), pt(p, 1.8), 0.03, OAK);
    canvas(m, pt(p + V(0., 0.16), 1.2), 0.95, 1.05, n);
}
pub(super) fn paving(m: &mut Mesh) {
    // Tennyson runs left to right. West 44th meets it opposite the theater.
    flat(m, [-72., 72.], [-10.2, 4.2], 0.01, BLACKTOP);
    flat(m, [-5.2, 5.2], [4.2, 72.], 0.01, BLACKTOP);
    for i in -44..=44 {
        let x = i as f32;
        let w = if i % 4 == 0 { 0.05 } else { 0.028 };
        m.line(V(x, -23.4), V(x, -11.2), 0.004, w, 0x7f786e);
        if x.abs() > 5.6 {
            m.line(V(x, 5.5), V(x, 10.5), 0.004, w, 0x7f786e);
        }
    }
    for i in 0..18 {
        let z = if i < 12 {
            -23. + i as f32
        } else {
            i as f32 - 6.
        };
        for s in [-1., 1.] {
            let a = if z > 0. { 5.8 } else { 0. };
            m.line(V(s * a, z), V(s * 72., z), 0.01, 0.03, 0x7f786e);
        }
    }
    // Early autumn leaves, thickest along the walks.
    for i in 0..620 {
        let x = (i * 3911 % 6701) as f32 / 100. - 33.5;
        let deep = (i * 2203 % 1297) as f32 / 100.;
        let z = if i % 3 == 0 { 4.8 + deep } else { -23.2 + deep };
        let d = V(0.055, 0.).rot(i as f32);
        let c = [0xb58a4a, 0x9a6444, 0x8c7f4e][i % 3];
        m.line(V(x, z) - d, V(x, z) + d, 0.04, 0.06, c);
    }
    // Rails of the old Berkeley line show through the asphalt.
    for z in [-3.75, -2.25] {
        flat(m, [-72., 72.], [z - 0.24, z + 0.24], 0.017, 0x6a6c6c);
        flat(m, [-72., 72.], [z - 0.05, z + 0.05], 0.024, 0x9caabd);
    }
    for s in [-1., 1.] {
        // Brick band and curb, then the parking stalls.
        flat(m, [s * 5.8, s * 72.], [4.7, 5.5], 0.012, 0xa07663);
        m.bx([s * 38.7, 0.02, 4.32], [66., 0.05, 0.24], 0xc9c2b4);
        m.bx([s * 5.32, 0.02, 38.], [0.24, 0.05, 67.], 0xc9c2b4);
        for i in 0..8 {
            let x = s * (8.9 + i as f32 * 7.3);
            m.line(V(x, -10.1), V(x, -7.5), 0.02, 0.1, PAINT);
            m.line(V(x - 0.5, -7.5), V(x + 0.5, -7.5), 0.027, 0.1, PAINT);
            m.line(V(x, 4.1), V(x, 1.5), 0.02, 0.1, PAINT);
            m.line(V(x - 0.5, 1.5), V(x + 0.5, 1.5), 0.027, 0.1, PAINT);
        }
        // Crosswalks painted for the art walk.
        for i in 0..11 {
            let c = [0xc9503a, 0xf0b63c, 0x2f8f98, 0xe8e2d4][i % 4];
            let z = -9.6 + i as f32 * 1.28;
            flat(m, [s * 5.9, s * 8.3], [z, z + 0.72], 0.034, c);
        }
        for i in 0..5 {
            let x = s * (0.5 + i as f32 * 0.98);
            flat(m, [x, x + s * 0.55], [4.6, 7.], 0.034, 0xe8e2d4);
        }
        m.line(V(s * 0.09, 18.), V(s * 0.09, 70.), 0.022, 0.09, GOLD);
        // Beer garden gravel, back yards and the alley.
        flat(m, [s * 18.4, s * 35.], [10.5, 24.6], 0.008, 0xb7a383);
        flat(m, [s * 5.6, s * 72.], [25., 28.6], 0.012, 0x8f897c);
        flat(m, [s * 5.6, s * 72.], [28.6, 72.], 0.008, 0x77aa52);
        for i in 0..70 {
            let q = V(
                s * (18.8 + (i * 37 % 157) as f32 * 0.1),
                10.8 + (i * 53 % 134) as f32 * 0.1,
            );
            let c = [0xd3c4a6, 0x93846a, 0xa8b39a][i % 3];
            m.line(q, q + V(0.13, 0.05), 0.014, 0.1, c);
        }
        m.drum(V(s * 9.5, -0.6), 0.012, 0.01, 0.45, STEEL, 20);
    }
    flat(m, [-72., 72.], [-11.2, -10.5], 0.012, 0xa07663);
    m.bx([0., 0.02, -10.32], [144., 0.05, 0.24], 0xc9c2b4);
    mosaic(m);
}
pub(super) fn mosaic(m: &mut Mesh) {
    // Painted street art where the two streets meet: a compass of petals.
    for i in 0..16 {
        let d = V(1., 0.).rot(i as f32 * PI / 8.);
        let e = V(-d.1, d.0);
        let c = [0xc9503a, 0xf0b63c, 0x2f8f98, 0xe8e2d4][i % 4];
        let o = V(0., -13.9 - 3.4);
        m.quad(
            [
                pt(o + d * 0.7, 0.018),
                pt(o + d * 1.7 + e * 0.32, 0.018),
                pt(o + d * 2.6, 0.018),
                pt(o + d * 1.7 - e * 0.32, 0.018),
            ],
            c,
            1.,
        );
    }
    m.ring(V(0., -17.3), 0.018, 2.8, 0.14, 0x2f6f86, 40);
}
/// Things people leave out on a First Friday: signs, ropes and chalk.
pub(super) fn evening(m: &mut Mesh) {
    for s in [-1., 1.] {
        for i in 0..3 {
            let q = V(s * 3., -21.6 + i as f32 * 1.5);
            m.drum(q, 0., 0.05, 0.2, GOLD, 12);
            m.drum(q, 0.05, 0.9, 0.035, GOLD, 7);
            if i < 2 {
                let e = q + V(0., 1.5);
                let mid = pt(q + V(0., 0.75), 0.6);
                rod(m, pt(q, 0.9), mid, 0.035, 0x9c2a2a);
                rod(m, mid, pt(e, 0.9), 0.035, 0x9c2a2a);
            }
        }
        // Folding chalkboards stand by the doors.
        for (i, q) in [V(20.6, -19.2), V(9.2, 18.3), V(16.4, 5.)]
            .into_iter()
            .enumerate()
        {
            let q = V(s * q.0, q.1);
            m.rigid(pt(q, 0.), |m| {
                for d in [-1., 1.] {
                    let at = |x: f32, y: f32, e: f32| pt(q + V(x, d * ((1. - y) * 0.28 + e)), y);
                    m.quad(
                        [
                            at(-0.36, 0., 0.),
                            at(0.36, 0., 0.),
                            at(0.36, 1., 0.),
                            at(-0.36, 1., 0.),
                        ],
                        OAK,
                        1.,
                    );
                    m.quad(
                        [
                            at(-0.3, 0.2, 0.02),
                            at(0.3, 0.2, 0.02),
                            at(0.3, 0.92, 0.02),
                            at(-0.3, 0.92, 0.02),
                        ],
                        IRON,
                        1.,
                    );
                    for j in 0..4 {
                        let y = 0.32 + j as f32 * 0.14;
                        let w = 0.12 + 0.05 * ((i + j) % 3) as f32;
                        let c = [CREAM, 0xf0c65a, 0x7fc7c0][j % 3];
                        m.quad(
                            [
                                at(-w, y, 0.035),
                                at(w, y, 0.035),
                                at(w, y + 0.05, 0.035),
                                at(-w, y + 0.05, 0.035),
                            ],
                            c,
                            1.,
                        );
                    }
                }
            });
        }
        // Hopscotch on the walk, and children's suns and flowers on the street.
        for i in 0..8 {
            let q = V(s * 10.2, 6.1 + i as f32 * 0.55);
            for x in if i % 3 == 2 {
                vec![-0.28, 0.28]
            } else {
                vec![0.]
            } {
                let c = [0xe58fb0, 0x8fc7e0, 0xf0d27a][i % 3];
                let q = q + V(x, 0.);
                for (a, b) in [
                    (V(-0.25, -0.25), V(0.25, -0.25)),
                    (V(0.25, -0.25), V(0.25, 0.25)),
                    (V(0.25, 0.25), V(-0.25, 0.25)),
                    (V(-0.25, 0.25), V(-0.25, -0.25)),
                ] {
                    m.line(q + a, q + b, 0.018, 0.05, c);
                }
            }
        }
        for (i, q) in [
            V(27.5, -6.2),
            V(9.8, -5.4),
            V(17.6, -0.6),
            V(30., 0.6),
            V(3., 9.4),
            V(3.2, 19.5),
        ]
        .into_iter()
        .enumerate()
        {
            let q = V(s * q.0, q.1);
            let c = [0xe58fb0, 0x8fc7e0, 0xf0d27a, 0xb9dca0][i % 4];
            m.ring(q, 0.03, 0.42, 0.07, c, 16);
            if i % 2 == 1 {
                for j in 0..6 {
                    let d = V(0.68, 0.).rot(j as f32 * TAU / 6.);
                    m.ring(q + d, 0.024, 0.25, 0.06, 0xe8e2d4, 9);
                }
                m.line(q + V(0., 0.95), q + V(0.15, 1.9), 0.03, 0.07, 0xb9dca0);
                continue;
            }
            for j in 0..10 {
                let d = V(1., 0.).rot(j as f32 * TAU / 10.);
                let far = 0.82 + 0.16 * (j % 2) as f32;
                m.line(
                    q + d * 0.55,
                    q + d * far,
                    0.03,
                    0.07,
                    if i % 2 == 0 { c } else { 0xe8e2d4 },
                );
            }
        }
    }
    // Hydrants and parking meters keep the curb company.
    for q in [V(-29.4, 5.), V(9.2, -10.9), V(-9.2, -10.9), V(29.4, 5.)] {
        m.rigid(pt(q, 0.), |m| {
            m.drum(q, 0., 0.08, 0.2, 0xb9962c, 12);
            m.drum(q, 0.08, 0.5, 0.13, 0xe0b23a, 12);
            m.drum(q, 0.58, 0.12, 0.16, 0xe8e2d4, 12);
            m.bx(pt(q, 0.4), [0.42, 0.13, 0.13], 0xe8e2d4);
            m.bx(pt(q, 0.42), [0.13, 0.15, 0.42], 0xe8e2d4);
        });
    }
    for i in 0..8 {
        let x = 12.2 + (i / 2) as f32 * 5.6;
        let q = V(
            if i % 2 == 0 { x } else { -x },
            if i % 4 < 2 { 4.75 } else { -10.8 },
        );
        m.rigid(pt(q, 0.), |m| {
            m.drum(q, 0., 1.1, 0.035, STEEL, 7);
            m.bx(pt(q, 1.22), [0.18, 0.3, 0.14], 0x3b4a55);
            m.bx(pt(q + V(0., 0.07), 1.27), [0.12, 0.1, 0.03], CREAM);
        });
    }
    // Utility cuts patched a shade darker, and drains by the curb.
    for (x, z, w, d) in [
        (-20., -6., 5., 1.1),
        (9., 0.4, 1.2, 3.),
        (27., -0.6, 4., 1.),
        (-29., 2., 3., 1.4),
    ] {
        flat(
            m,
            [x - w / 2., x + w / 2.],
            [z - d / 2., z + d / 2.],
            0.017,
            0x404851,
        );
    }
    for x in [-31., -9., 9., 31.] {
        m.bx([x, 0.014, 3.95], [1.1, 0.03, 0.36], IRON);
    }
}
pub(super) fn post(m: &mut Mesh, q: V, h: f32) {
    m.drum(q, 0., h, 0.07, IRON, 8);
    m.drum(q, 0., 0.5, 0.14, IRON, 8);
    bulb(m, pt(q, h + 0.1), 0.2, 0xffe2ae);
}
/// Lamp posts at the curbs carry bulbs across the street, `n` spans each way.
pub(super) fn festoons(m: &mut Mesh, n: i32) {
    // Every other post stands across the street. None stands in a side street.
    let at = |i: i32| V(i as f32 * 3.6, if i % 2 == 0 { -11.6 } else { 5.1 });
    let road = |q: V| (41.9..50.1).contains(&q.0.abs());
    for i in -2 * n..=2 * n {
        let q = at(i);
        if road(q) {
            continue;
        }
        post(m, q, 6.3);
        if i < 2 * n && !road(at(i + 1)) {
            string(m, pt(q, 6.2), pt(at(i + 1), 6.2), 1.1, 17);
        }
        if i % 2 != 0 {
            continue;
        }
        // Neighborhood banners.
        let q = q + V(0.5, 0.);
        let c = [0x2f6f86, 0xc9503a, 0x5d9a80][(i / 2).rem_euclid(3) as usize];
        m.bx(pt(q, 4.4), [0.8, 1.7, 0.05], c);
        disc(m, plus(pt(q, 4.6), [0., 0., 0.04]), 0.26, 0xf0c65a, 14);
        m.bx(plus(pt(q, 3.85), [0., 0., 0.03]), [0.8, 0.16, 0.05], CREAM);
    }
}
/// Four posts with bulbs round a yard, and across it if nothing is in the way.
pub(super) fn yard_lights(m: &mut Mesh, a: V, b: V, cross: bool) {
    let c = [a, V(b.0, a.1), b, V(a.0, b.1)];
    for i in 0..4 {
        post(m, c[i], 4.4);
        string(m, pt(c[i], 4.3), pt(c[(i + 1) % 4], 4.3), 0.5, 12);
    }
    if cross {
        string(m, pt(c[0], 4.3), pt(c[2], 4.3), 0.8, 16);
    }
}
pub(super) fn around(m: &mut Mesh) {
    cafe(m, 28.2);
    moved(m, BBQ, false, |m| barbecue(m, 11., 10.));
    auditorium(m, 18.);
    theater(m);
    for s in [-1., 1.] {
        flats(m, s * 40.4);
        // Narrow courts between the theater and its neighbors.
        for i in 0..3 {
            let q = V(s * (12.9 + 0.35 * i as f32), -23.7 - i as f32 * 1.5);
            m.rigid(pt(q, 0.), |m| easel(m, q, i));
        }
        let q = V(s * 23.2, -23.7);
        m.rigid(pt(q, 0.), |m| easel(m, q, 4));
        for i in 0..5 {
            let c = [0xc9503a, 0x3fa7b0, 0xf0c65a, 0xe8e2d4][i % 4];
            let q = V(s * (29.3 + i as f32 * 0.62), -12.3);
            m.rigid(pt(q, 0.), |m| bicycle(m, q, c));
        }
        for i in 0..3 {
            let x = s * (29.6 + i as f32);
            rod(m, [x, 0.7, -12.9], [x, 0.7, -11.7], 0.04, STEEL);
            for z in [-12.9, -11.7] {
                rod(m, [x, 0., z], [x, 0.7, z], 0.04, STEEL);
            }
        }
        for (i, x) in [10., 20.5, 31., 41.5].into_iter().enumerate() {
            bungalow(m, s * x, 34.5, i + if s > 0. { 2 } else { 0 });
            // Back fences along the alley, with a gate gap.
            for j in 0..7 {
                let q = s * (x - 3.9 + j as f32 * 0.8);
                m.bx([q, 0.55, 29.2], [0.72, 1.1, 0.08], 0x6a4e39);
            }
            models::tree(m, V(s * (x + 5.2), 31.), 1.2 + 0.25 * (i % 2) as f32);
            models::tree(m, V(s * (x - 1.), 42.5), 1.9);
        }
        for i in 0..5 {
            let z = 8. + i as f32 * 4.;
            models::tree(m, V(s * 7.2, 31. + i as f32 * 6.), 1.3);
            shrub(m, V(s * 35.3, z), 0., 1.3, 0xf4f0ff);
        }
        // Parked cars run on up the street and along the side street.
        for (i, x) in [38., 44., 51.].into_iter().enumerate() {
            wagon(m, V(s * x, -8.8), i + 1);
            wagon(m, V(s * x, 2.8), i + 3);
        }
        for x in [36., 46.] {
            models::tree(m, V(s * x, -13.6), 1.5);
            models::tree(m, V(s * x, 7.4), 1.35);
        }
    }
    // The east end has another brick row, with a wall painted for its street.
    m.bx([44., 3.2, 16.4], [13., 6.4, 13.], 0xc49474);
    roof(m, 44., 16.4, 13., 13., 6.4, CREAM);
    mural_side(m, [37.46, 0.6, 10.2], 12.4, 5.2, 2);
    lettering(
        m,
        [37.36, 4.7, 16.4],
        V(0., 1.),
        "TENNYSON ST",
        0.15,
        0xfff0cc,
    );
    // The west end stays low so that it never hides the fight.
    for z in [11.4, 21.6] {
        bungalow(m, -43., z, z as usize);
        models::tree(m, V(-37.8, z + 4.), 1.);
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    paving(m);
    around(m);
    evening(m);
    festoons(m, 5);
    for s in [-1., 1.] {
        yard_lights(m, V(19.2 * s, 11.2), V(30.5 * s, 23.6), true);
    }
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        match k {
            22 if p.0 == 0. => stage(m, p, r),
            22 => planter(m, p, r),
            23 if r.0 > 2. => wagon(m, p, i),
            23 if r.0 < 1. => utility_box(m, p, r),
            23 => kegs(m, p, r),
            25 if p.0 == 0. => streetcar(m, p, r),
            25 if r.0 > 4. => corner(m, p, r, if p.0 < 0. { "TAPROOM" } else { "GALLERY" }),
            25 if r.0 > 3. => food_truck(m, p, r),
            25 => art_tent(m, p, r, i),
            27 if p.0 < 0. => moved(m, CAT, false, |m| cat_cafe(m, 8., 13. - APRON)),
            27 => moved(m, V(p.0, p.1 + r.1 - APRON), false, |m| {
                wild_gear(m, 2. * r.0, 13. - APRON)
            }),
            _ => {}
        }
    }
}
/// Somebody's dog waits by the patio rail, and is glad to see everyone.
pub(super) fn dog(m: &mut Mesh, q: V, t: f32) {
    let coat = 0xc98a4b;
    let mut b = |x: f32, y: f32, z: f32, s: Pt, c: u32| m.bx(pt(q + V(x, z), y), s, c);
    b(0., 0.42, 0., [0.62, 0.26, 0.26], coat);
    for x in [-0.22, 0.22] {
        for z in [-0.09, 0.09] {
            b(x, 0.16, z, [0.08, 0.32, 0.08], CREAM);
        }
    }
    let nod = 0.03 * (t * 1.7).sin();
    b(-0.38, 0.66 + nod, 0., [0.26, 0.26, 0.26], coat);
    b(-0.54, 0.6 + nod, 0., [0.16, 0.12, 0.14], CREAM);
    b(-0.62, 0.64 + nod, 0., [0.04, 0.05, 0.07], IRON);
    b(-0.28, 0.5, 0., [0.08, 0.1, 0.3], 0xc9503a);
    for z in [-0.13, 0.13] {
        b(-0.32, 0.8 + nod, z, [0.1, 0.16, 0.06], 0x8a5a2e);
    }
    let wag = 0.16 * (t * 13.).sin() * (0.6 + 0.4 * (t * 0.8).sin());
    rod(
        m,
        pt(q + V(0.3, 0.), 0.5),
        pt(q + V(0.52, wag), 0.8),
        0.035,
        coat,
    );
}
/// The theater's running lights.
pub(super) fn chasers(m: &mut Mesh, t: f32) {
    // Bulbs chase round the marquee and up the blade.
    let step = (t * 7.) as usize;
    for w in MARQUEE.windows(2).take(4) {
        let n = ((w[1] - w[0]).len() / 0.36) as usize;
        for i in 0..n {
            let q = w[0] + (w[1] - w[0]) * ((i as f32 + 0.5) / n as f32);
            let out = V(q.0 * 0.02, 0.17);
            for (y, k) in [(5.6, i), (4.12, n - i)] {
                let on = (k + step) % 3 == 0;
                let c = if on { 0xffe9b0 } else { 0x8a5a26 };
                bulb(m, pt(q + out, y), if on { 0.1 } else { 0.07 }, c);
            }
        }
    }
    for i in 0..26 {
        let y = 6.4 + i as f32 * 0.35;
        for q in [BLADE[0] + V(-0.06, 0.1), BLADE[1] + V(0., 0.16)] {
            let on = (i + 40 - step % 4) % 4 < 2;
            bulb(m, pt(q, y), 0.08, if on { 0xffe9b0 } else { 0x7a3a20 });
        }
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    chimney(m, BBQ, t);
    tail(m, CAT, t);
    chasers(m, t);
    for (q, late) in [(V(-22.9, -23.9), 0.), (V(33.9, -23.9), 2.)] {
        m.rigid(pt(q, 0.), |m| dog(m, q, t + late));
    }
    let pulse = 12. + 2.5 * (t * 2.2).sin();
    lights.push(light::light(V(0., F + 4.), 7., 13., 0xff8a3a, pulse));
}

#[test]
fn tennyson_budget() {
    for hill in [false, true] {
        let s = State {
            level: Level::Tennyson,
            hill,
            ..Default::default()
        };
        let scene = scene(s.level, hill).unwrap();
        let m = super::build(s.level, scene, &s.plan().0, hill);
        let mut live = Mesh::default();
        (scene.live)(&mut live, &mut vec![], 1.);
        let (baseline, animated) = if hill {
            (498_540, 4002)
        } else {
            (217_680, 3660)
        };
        assert!(live.0.len() / 6 <= animated * 5 / 4);
        assert!(m.0.len() / 6 <= baseline * 5 / 4);
        println!("{hill}: static {} live {}", m.0.len() / 6, live.0.len() / 6);
    }
}
