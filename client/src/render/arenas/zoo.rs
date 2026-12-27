use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "City Park, Denver",
    focus: V(-6.6, -28.),
    reach: 29.,
    ground: 0x77aa52,
    env,
    signs: &[],
    build,
    live,
};
pub(super) const PATH: u32 = 0xcfae86;
pub(super) const CURB: u32 = 0x94674a;
pub(super) const SAND: u32 = 0xe0bd84;
pub(super) const TEAL: u32 = 0x0f5a5c;
pub(super) const IVORY: u32 = 0xfff0d2;
pub(super) const TIMBER: u32 = 0x67442e;
pub(super) const HEDGE: u32 = 0x558b44;
pub(super) const POND: u32 = 0x428c9c;
pub(super) const SHALLOW: u32 = 0xb8efed;
pub(super) const INK: u32 = 0x23262b;
pub(super) const FUR: u32 = 0x75492b;
pub(super) const TAWNY: u32 = 0xd69c4c;
pub(super) const GREY: u32 = 0x92929a;
/// Buff and rust beds, cast from the cliffs near Morrison.
pub(super) const STRATA: [u32; 6] = [0xc79a6c, 0xb57f54, 0xd8b284, 0xa96d49, 0xcfa274, 0xbd8a5e];
pub(super) const PARTY: [u32; 6] = [0xe8503a, 0xffb52e, 0x1f9aa8, 0x7cb342, 0xf47fa4, 0x5b6bc0];

/// Late morning, a high clean sun behind the viewer's left shoulder.
fn env() -> Env {
    Env {
        sun: light::toward(-0.62, 1.2, 0.3),
        sun_color: [6.5, 6.0, 5.0],
        sky: [0.55, 0.80, 1.15],
        ground: [0.32, 0.28, 0.18],
        backdrop: [0.03, 0.045, 0.035],
        exposure: 0.48,
        wet: 0.,
        lamps: 0.,
        haze: 0.,
        tints: [[0.97, 1.0, 1.05], [1.05, 1.0, 0.93]],
    }
}

/// A model animal's own frame: forward, up and sideways from its feet.
pub(super) struct Toy<'a> {
    m: &'a mut Mesh,
    q: V,
    y: f32,
    f: V,
    s: f32,
    /// Sides of every round part.
    pub(super) n: usize,
}
pub(super) fn toy(m: &mut Mesh, q: V, y: f32, turn: f32, s: f32) -> Toy<'_> {
    let f = V(1., 0.).rot(turn);
    Toy {
        m,
        q,
        y,
        f,
        s,
        n: 10,
    }
}
/// A toy that keeps its proportions in the stretched arena.
pub(super) fn put(m: &mut Mesh, q: V, y: f32, turn: f32, s: f32, f: impl FnOnce(&mut Toy)) {
    m.rigid(pt(q, y), |m| f(&mut toy(m, q, y, turn, s)));
}
impl Toy<'_> {
    pub(super) fn at(&self, p: Pt) -> Pt {
        let v = self.q + self.f * (p[0] * self.s) + V(-self.f.1, self.f.0) * (p[2] * self.s);
        pt(v, self.y + p[1] * self.s)
    }
    pub(super) fn ball(&mut self, c: Pt, r: Pt, k: u32) {
        let (n, rows) = (self.n, self.n / 2 + 1);
        let p = |i: usize, j: usize| {
            let (a, b) = (PI * i as f32 / rows as f32, TAU * j as f32 / n as f32);
            let w = a.sin();
            [
                c[0] + r[0] * w * b.cos(),
                c[1] - r[1] * a.cos(),
                c[2] + r[2] * w * b.sin(),
            ]
        };
        for j in 0..n {
            for i in 0..rows {
                let [a, b, c, d] =
                    [p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)].map(|p| self.at(p));
                if i > 0 {
                    self.m.tri(a, b, c, k, 1.);
                }
                if i + 1 < rows {
                    self.m.tri(a, c, d, k, 1.);
                }
            }
        }
    }
    pub(super) fn limb(&mut self, a: Pt, b: Pt, ra: f32, rb: f32, k: u32) {
        let (a, b, s, n) = (self.at(a), self.at(b), self.s, self.n.min(8));
        rod(self.m, a, b, ra * s, rb * s, k, n);
    }
    /// Flat five-petal flower.
    pub(super) fn bloom(&mut self, k: u32) {
        let p = |i: usize, r: f32| {
            let v = V(r, 0.).rot(i as f32 * TAU / 10.);
            [v.0, 0.03, v.1]
        };
        for i in 0..5 {
            let q = [
                [0.; 3],
                p(i * 2, 0.1),
                p(i * 2 + 1, 0.16),
                p(i * 2 + 2, 0.1),
            ]
            .map(|p| self.at(p));
            self.m.quad(q, k, 1.);
        }
    }
    /// Four legs, spread forward and sideways.
    pub(super) fn legs(&mut self, f: f32, w: f32, h: f32, r: f32, k: u32) {
        for x in [-f, f] {
            for z in [-w, w] {
                self.limb([x, h, z], [x, 0., z], r * 1.15, r * 0.9, k);
            }
        }
    }
    pub(super) fn eyes(&mut self, f: f32, y: f32, w: f32, r: f32) {
        let n = std::mem::replace(&mut self.n, 6);
        for z in [-w, w] {
            self.ball([f, y, z], [r; 3], INK);
        }
        self.n = n;
    }
}
/// Small round thing, cheap enough to scatter.
pub(super) fn dot(m: &mut Mesh, at: Pt, r: Pt, k: u32) {
    let mut t = toy(m, V(at[0], at[2]), at[1], 0., 1.);
    t.n = 6;
    t.ball([0.; 3], r, k);
}
/// Tapered round bar between two points, closed at `b`.
pub(super) fn rod(m: &mut Mesh, a: Pt, b: Pt, ra: f32, rb: f32, k: u32, n: usize) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
    let d = d.map(|x| x / l);
    // Any two directions across the bar.
    let u = if d[1].abs() > 0.9 {
        [1., 0., 0.]
    } else {
        [0., 1., 0.]
    };
    let cross = |a: Pt, b: Pt| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let v = cross(d, u);
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let v = v.map(|x| x / len);
    let w = cross(d, v);
    let p = |c: Pt, r: f32, i: usize| {
        let (s, t) = (TAU * i as f32 / n as f32).sin_cos();
        std::array::from_fn(|j| c[j] + r * (v[j] * t + w[j] * s))
    };
    for i in 0..n {
        m.quad(
            [p(a, ra, i), p(a, ra, i + 1), p(b, rb, i + 1), p(b, rb, i)],
            k,
            1.,
        );
        m.tri(b, p(b, rb, i), p(b, rb, i + 1), k, 1.);
    }
}
pub(super) fn elephant(t: &mut Toy, k: u32, trunk: bool) {
    t.n = 12;
    t.legs(0.82, 0.42, 1.4, 0.27, k);
    t.ball([0., 1.75, 0.], [1.45, 0.96, 0.84], k);
    t.ball([1.5, 2.15, 0.], [0.62, 0.68, 0.56], k);
    // Asian elephants have small ears and a double dome.
    for z in [-1., 1.] {
        t.ball([1.5, 2.62, 0.2 * z], [0.34, 0.24, 0.26], k);
        t.ball([1.2, 2.05, 0.66 * z], [0.36, 0.56, 0.11], k);
        t.limb(
            [1.85, 1.75, 0.25 * z],
            [2.45, 1.45, 0.3 * z],
            0.09,
            0.03,
            IVORY,
        );
    }
    t.limb([-1.35, 1.95, 0.], [-1.6, 0.9, 0.], 0.07, 0.05, k);
    t.eyes(1.95, 2.3, 0.38, 0.07);
    if trunk {
        nose(t, k, 0.);
    }
}
pub(super) fn nose(t: &mut Toy, k: u32, swing: f32) {
    let p = [
        [1.95, 2., 0.],
        [2.25, 1.45, swing * 0.1],
        [2.32 + swing * 0.1, 0.85, swing * 0.3],
        [2.6 + swing * 0.3, 0.4 + swing.abs() * 0.3, swing * 0.5],
    ];
    for i in 0..3 {
        let r = 0.28 - 0.06 * i as f32;
        t.limb(p[i], p[i + 1], r, r - 0.06, k);
    }
}
pub(super) fn rhino(t: &mut Toy) {
    t.n = 14;
    let k = 0x857c74;
    t.legs(0.72, 0.36, 0.8, 0.2, k);
    t.ball([0., 1.1, 0.], [1.25, 0.66, 0.6], k);
    // Folds of armour at the shoulder and hip.
    for x in [-0.6, 0.62] {
        t.ball([x, 1.14, 0.], [0.34, 0.68, 0.64], 0x766d66);
    }
    t.limb([1.05, 1.15, 0.], [1.95, 0.75, 0.], 0.42, 0.22, k);
    t.limb([1.85, 0.9, 0.], [2.1, 1.45, 0.], 0.13, 0.02, 0xd8cdb8);
    for z in [-0.2, 0.2] {
        t.limb([1.2, 1.45, z], [1.15, 1.75, z * 1.3], 0.1, 0.04, k);
    }
    t.eyes(1.6, 1.1, 0.27, 0.05);
}
pub(super) fn giraffe(t: &mut Toy, graze: f32) {
    let (k, spot) = (0xf2cb82, 0xa05c28);
    t.legs(0.66, 0.26, 2.1, 0.13, k);
    t.ball([0., 2.4, 0.], [1.05, 0.6, 0.45], k);
    let top = [1.55 + graze, 4.6 - graze * 0.5, 0.];
    t.limb([0.65, 2.5, 0.], top, 0.33, 0.17, k);
    t.limb(
        [0.45, 2.8, 0.],
        [top[0] - 0.17, top[1] + 0.1, 0.],
        0.08,
        0.06,
        spot,
    );
    t.ball([top[0] + 0.22, top[1] + 0.1, 0.], [0.42, 0.2, 0.18], k);
    t.ball(
        [top[0] + 0.56, top[1] + 0.03, 0.],
        [0.14, 0.13, 0.13],
        0xc89a68,
    );
    for z in [-0.1, 0.1] {
        t.limb(
            [top[0], top[1] + 0.2, z],
            [top[0] - 0.05, top[1] + 0.52, z],
            0.04,
            0.06,
            spot,
        );
        t.limb(
            [top[0] - 0.05, top[1] + 0.12, z],
            [top[0] - 0.12, top[1] + 0.2, z * 4.],
            0.07,
            0.02,
            k,
        );
    }
    t.eyes(top[0] + 0.25, top[1] + 0.18, 0.16, 0.04);
    t.limb([-1., 2.6, 0.], [-1.25, 1.6, 0.], 0.04, 0.07, spot);
    let n = std::mem::replace(&mut t.n, 5);
    for i in 0..18 {
        let (u, v) = (i as f32 * 2.4, (i % 3) as f32 * 0.7 - 0.35);
        let x = (i as f32 / 17. * 2. - 1.) * 0.85;
        let r = (1. - (x / 1.05f32).powi(2)).sqrt();
        let (s, c) = (v + 0.25 * u.sin()).sin_cos();
        for z in [-1., 1.] {
            t.ball(
                [x, 2.4 + 0.58 * r * s, 0.44 * r * c * z],
                [0.15, 0.13, 0.05],
                spot,
            );
        }
    }
    for i in 0..6 {
        let u = i as f32 / 6. + 0.08;
        let c = [0.65 + (top[0] - 0.65) * u, 2.5 + (top[1] - 2.5) * u];
        for z in [-1., 1.] {
            t.ball([c[0], c[1], z * (0.3 - 0.15 * u)], [0.12, 0.14, 0.05], spot);
        }
    }
    t.n = n;
}
pub(super) fn lion(t: &mut Toy, mane: bool, lying: bool) {
    let k = TAWNY;
    let h = if lying { 0.42 } else { 1. };
    if lying {
        for z in [-0.26, 0.26] {
            t.limb([0.5, 0.2, z], [1.25, 0.1, z], 0.15, 0.12, k);
            t.ball([-0.6, 0.3, z * 1.3], [0.4, 0.3, 0.18], k);
        }
    } else {
        t.legs(0.62, 0.22, 0.9, 0.13, k);
    }
    t.ball([0., h, 0.], [0.98, 0.42, 0.38], k);
    let c = [1.0, h + 0.42, 0.];
    if mane {
        t.ball([c[0] - 0.14, c[1], 0.], [0.36, 0.56, 0.52], 0x8f4a1e);
        t.ball([c[0] - 0.3, c[1] - 0.18, 0.], [0.4, 0.52, 0.42], 0x6d3516);
    }
    t.ball(c, [0.32, 0.3, 0.28], k);
    t.ball([c[0] + 0.28, c[1] - 0.08, 0.], [0.17, 0.13, 0.15], 0xf0d3a0);
    t.ball([c[0] + 0.42, c[1] - 0.03, 0.], [0.05, 0.05, 0.07], INK);
    for z in [-0.24, 0.24] {
        t.ball([c[0] + 0.02, c[1] + 0.3, z], [0.07, 0.11, 0.1], k);
    }
    t.eyes(c[0] + 0.27, c[1] + 0.09, 0.12, 0.04);
    t.limb([-0.9, h, 0.], [-1.45, h * 0.5, 0.25], 0.06, 0.04, k);
    t.ball([-1.5, h * 0.5, 0.27], [0.13, 0.1, 0.1], 0x6d3516);
}
pub(super) fn bear(t: &mut Toy, k: u32, upright: bool) {
    t.n = 14;
    let c = if upright {
        for z in [-0.32, 0.32] {
            t.limb([0., 0.8, z], [0.1, 0., z], 0.28, 0.2, k);
            t.limb([0.1, 1.85, z * 1.4], [0.65, 1.45, z * 1.5], 0.2, 0.14, k);
        }
        t.ball([0., 1.35, 0.], [0.55, 0.95, 0.6], k);
        [0.12, 2.5, 0.]
    } else {
        t.legs(0.62, 0.32, 0.8, 0.21, k);
        t.ball([0., 1., 0.], [1.08, 0.58, 0.56], k);
        // A grizzly's shoulder hump.
        t.ball([0.5, 1.28, 0.], [0.48, 0.45, 0.42], k);
        [1.2, 1.12, 0.]
    };
    t.ball(c, [0.38, 0.35, 0.36], k);
    t.limb(
        [c[0] + 0.2, c[1] - 0.06, 0.],
        [c[0] + 0.58, c[1] - 0.12, 0.],
        0.19,
        0.12,
        0xc09468,
    );
    t.ball([c[0] + 0.6, c[1] - 0.08, 0.], [0.06, 0.06, 0.08], INK);
    for z in [-0.26, 0.26] {
        t.ball([c[0] - 0.05, c[1] + 0.32, z], [0.08, 0.13, 0.13], k);
    }
    t.eyes(c[0] + 0.31, c[1] + 0.1, 0.15, 0.045);
}
/// Bactrian, with two humps.
pub(super) fn camel(t: &mut Toy) {
    let (k, wool) = (0xc4935a, 0x8a5c33);
    t.legs(0.62, 0.26, 1.2, 0.12, k);
    t.ball([0., 1.5, 0.], [1.02, 0.5, 0.45], k);
    for x in [-0.42, 0.4] {
        t.ball([x, 2., 0.], [0.27, 0.42, 0.25], wool);
    }
    t.limb([0.85, 1.5, 0.], [1.3, 1.45, 0.], 0.26, 0.2, k);
    t.limb([1.28, 1.4, 0.], [1.5, 2.3, 0.], 0.2, 0.14, wool);
    t.ball([1.7, 2.35, 0.], [0.36, 0.18, 0.17], k);
    t.eyes(1.72, 2.44, 0.15, 0.04);
}
pub(super) fn zebra(t: &mut Toy) {
    let (k, stripe) = (0xf6f2e6, INK);
    t.legs(0.52, 0.2, 0.95, 0.1, k);
    t.limb([-0.75, 1.2, 0.], [0.72, 1.2, 0.], 0.4, 0.38, k);
    t.ball([-0.72, 1.2, 0.], [0.24, 0.4, 0.4], k);
    t.ball([0.7, 1.22, 0.], [0.24, 0.38, 0.37], k);
    t.limb([0.72, 1.32, 0.], [1.2, 2., 0.], 0.27, 0.16, k);
    t.limb([1.12, 2., 0.], [1.66, 1.78, 0.], 0.19, 0.11, k);
    t.ball([1.68, 1.77, 0.], [0.11, 0.11, 0.11], stripe);
    t.limb([0.55, 1.5, 0.], [1.08, 2.25, 0.], 0.07, 0.07, stripe);
    for i in 0..7 {
        let x = i as f32 * 0.21 - 0.68;
        t.limb([x, 1.2, 0.], [x + 0.09, 1.2, 0.], 0.41, 0.41, stripe);
    }
    for i in 0..3 {
        let u = i as f32 * 0.13;
        t.limb(
            [0.86 + u, 1.52 + u * 1.42, 0.],
            [0.9 + u, 1.58 + u * 1.42, 0.],
            0.24 - u * 0.2,
            0.23 - u * 0.2,
            stripe,
        );
    }
    for x in [-0.52, 0.52] {
        for z in [-0.2, 0.2] {
            for y in [0.3, 0.55, 0.78] {
                t.limb([x, y, z], [x, y + 0.08, z], 0.115, 0.115, stripe);
            }
            t.limb([x, 0.1, z], [x, 0., z], 0.11, 0.12, stripe);
        }
    }
    for z in [-0.12, 0.12] {
        t.limb([1.1, 2.12, z], [1.05, 2.36, z * 1.3], 0.06, 0.02, k);
    }
    t.limb([-0.9, 1.35, 0.], [-1.1, 0.7, 0.], 0.04, 0.07, stripe);
}
pub(super) fn flamingo(t: &mut Toy, sip: bool) {
    let k = 0xff7d95;
    t.n = 6;
    t.limb([0., 0.95, 0.06], [0., 0., 0.06], 0.03, 0.025, 0xf2a08c);
    t.limb([0., 0.95, -0.06], [-0.2, 0.6, -0.06], 0.03, 0.025, 0xf2a08c);
    t.limb(
        [-0.2, 0.6, -0.06],
        [0.04, 0.55, -0.06],
        0.025,
        0.025,
        0xf2a08c,
    );
    t.ball([0., 1.08, 0.], [0.38, 0.22, 0.2], k);
    t.limb([-0.25, 1.1, 0.], [-0.55, 0.98, 0.], 0.13, 0.03, 0xff5a7a);
    let neck: [Pt; 4] = if sip {
        [
            [0.3, 1.12, 0.],
            [0.62, 1.2, 0.],
            [0.68, 0.6, 0.],
            [0.72, 0.3, 0.],
        ]
    } else {
        [
            [0.3, 1.12, 0.],
            [0.58, 1.3, 0.],
            [0.36, 1.62, 0.],
            [0.52, 1.9, 0.],
        ]
    };
    for i in 0..3 {
        t.limb(neck[i], neck[i + 1], 0.07, 0.055, k);
    }
    let h = neck[3];
    t.ball(h, [0.12, 0.09, 0.08], k);
    t.limb(
        [h[0] + 0.08, h[1], 0.],
        [h[0] + 0.26, h[1] - 0.12, 0.],
        0.05,
        0.03,
        IVORY,
    );
    t.limb(
        [h[0] + 0.22, h[1] - 0.09, 0.],
        [h[0] + 0.28, h[1] - 0.2, 0.],
        0.04,
        0.015,
        INK,
    );
}
pub(super) fn penguin(t: &mut Toy) {
    t.n = 8;
    t.ball([0., 0.5, 0.], [0.27, 0.48, 0.27], INK);
    t.ball([0.08, 0.46, 0.], [0.23, 0.4, 0.2], IVORY);
    t.ball([0.02, 1., 0.], [0.18, 0.19, 0.17], INK);
    t.limb([0.15, 1., 0.], [0.36, 0.96, 0.], 0.06, 0.02, 0xff9f2e);
    for z in [-1., 1.] {
        t.limb([0., 0.8, 0.22 * z], [-0.05, 0.3, 0.4 * z], 0.09, 0.03, INK);
        t.ball([0.12, 0.04, 0.12 * z], [0.15, 0.05, 0.09], 0xff9f2e);
        t.ball([0.1, 1.02, 0.12 * z], [0.07, 0.07, 0.06], IVORY);
    }
}
pub(super) fn gorilla(t: &mut Toy) {
    t.n = 14;
    let k = 0x34363c;
    for z in [-1., 1.] {
        t.limb([0.5, 1.25, 0.42 * z], [0.8, 0., 0.5 * z], 0.24, 0.17, k);
        t.limb([-0.5, 0.7, 0.3 * z], [-0.4, 0., 0.34 * z], 0.24, 0.17, k);
    }
    t.ball([0.1, 1., 0.], [0.78, 0.55, 0.55], k);
    t.ball([-0.25, 1.05, 0.], [0.5, 0.52, 0.5], 0x9a9da3);
    t.ball([0.78, 1.55, 0.], [0.32, 0.36, 0.3], k);
    t.ball([0.98, 1.45, 0.], [0.17, 0.2, 0.2], 0x5d5a5c);
    t.eyes(1.08, 1.6, 0.1, 0.035);
}
pub(super) fn seal(t: &mut Toy, k: u32) {
    t.limb([-0.95, 0.12, 0.], [-0.2, 0.32, 0.], 0.1, 0.36, k);
    t.limb([-0.2, 0.32, 0.], [0.38, 0.72, 0.], 0.36, 0.24, k);
    t.limb([0.36, 0.7, 0.], [0.52, 1.18, 0.], 0.25, 0.15, k);
    t.ball([0.58, 1.25, 0.], [0.22, 0.17, 0.16], k);
    t.ball([0.78, 1.24, 0.], [0.06, 0.06, 0.08], INK);
    for z in [-1., 1.] {
        t.limb([0.1, 0.4, 0.2 * z], [0.3, 0.03, 0.62 * z], 0.13, 0.05, k);
        t.limb(
            [-0.9, 0.1, 0.05 * z],
            [-1.25, 0.05, 0.25 * z],
            0.09,
            0.04,
            k,
        );
    }
}
pub(super) fn meerkat(t: &mut Toy) {
    t.n = 6;
    let k = 0xc99f68;
    t.limb([0., 0., 0.], [0.02, 0.55, 0.], 0.13, 0.09, k);
    t.ball([0.05, 0.64, 0.], [0.13, 0.11, 0.1], k);
    t.limb([0.12, 0.63, 0.], [0.24, 0.6, 0.], 0.05, 0.02, 0x6a4630);
    t.eyes(0.12, 0.68, 0.06, 0.03);
    t.limb([-0.05, 0.06, 0.], [-0.4, 0.04, 0.1], 0.04, 0.02, k);
}
pub(super) fn tortoise(t: &mut Toy) {
    t.legs(0.36, 0.3, 0.22, 0.12, 0x9a8a5c);
    t.ball([0., 0.28, 0.], [0.58, 0.4, 0.46], 0x6d5a32);
    for i in 0..5 {
        let v = V(0.34, 0.).rot(i as f32 * TAU / 5.);
        t.ball([v.0, 0.5, v.1 * 0.8], [0.16, 0.08, 0.14], 0xb39552);
    }
    t.ball([0., 0.64, 0.], [0.17, 0.07, 0.15], 0xb39552);
    t.limb([0.45, 0.25, 0.], [0.78, 0.42, 0.], 0.1, 0.1, 0x9a8a5c);
}
pub(super) fn goat(t: &mut Toy) {
    let k = 0xb89470;
    t.legs(0.36, 0.14, 0.55, 0.07, k);
    t.ball([0., 0.72, 0.], [0.55, 0.28, 0.24], k);
    t.limb([0.4, 0.8, 0.], [0.62, 1.12, 0.], 0.15, 0.11, k);
    t.limb([0.56, 1.15, 0.], [0.86, 1.04, 0.], 0.13, 0.08, 0xe8d6bc);
    // Bighorn curls.
    for z in [-1., 1.] {
        t.limb(
            [0.58, 1.24, 0.08 * z],
            [0.34, 1.32, 0.2 * z],
            0.09,
            0.08,
            0x7d6448,
        );
        t.limb(
            [0.34, 1.32, 0.2 * z],
            [0.28, 1.05, 0.27 * z],
            0.08,
            0.06,
            0x7d6448,
        );
        t.limb(
            [0.28, 1.05, 0.27 * z],
            [0.5, 0.95, 0.3 * z],
            0.06,
            0.02,
            0x7d6448,
        );
    }
}
/// These wander wherever they like here.
pub(super) fn peacock(t: &mut Toy) {
    t.n = 8;
    let k = 0x1c4fb0;
    t.ball([0., 0.5, 0.], [0.34, 0.24, 0.2], k);
    t.limb([0.2, 0.6, 0.], [0.36, 1.02, 0.], 0.12, 0.06, k);
    t.ball([0.38, 1.08, 0.], [0.1, 0.08, 0.07], k);
    t.limb([0.45, 1.07, 0.], [0.58, 1.04, 0.], 0.03, 0.01, IVORY);
    for z in [-0.08, 0.08] {
        t.limb([0., 0.35, z], [0., 0., z], 0.03, 0.03, 0x9a8a6c);
    }
    for i in 0..13 {
        let a = (i as f32 / 12. - 0.5) * 2.7;
        let p = |r: f32, da: f32, x: f32| [x, 0.45 + r * (a + da).cos(), r * (a + da).sin()];
        let q = [
            p(0.1, 0., -0.2),
            p(1.1, -0.12, -0.42),
            p(1.22, 0., -0.45),
            p(1.1, 0.12, -0.42),
        ]
        .map(|p| t.at(p));
        t.m.quad(q, if i % 2 == 0 { 0x1c9a78 } else { 0x15806c }, 1.);
        t.ball(p(1., 0., -0.36), [0.03, 0.08, 0.08], 0x2d6fe0);
        t.ball(p(1., 0., -0.33), [0.03, 0.04, 0.04], 0xffb52e);
    }
}
pub(super) fn bison(t: &mut Toy, k: u32, back: u32) {
    t.n = 12;
    t.legs(0.8, 0.4, 0.9, 0.2, k);
    t.ball([-0.4, 1.35, 0.], [1.2, 0.8, 0.72], back);
    t.ball([0.62, 1.7, 0.], [0.98, 1.08, 0.86], k);
    t.ball([1.55, 1.2, 0.], [0.55, 0.66, 0.5], k);
    t.limb([1.6, 0.8, 0.], [1.6, 0.3, 0.], 0.25, 0.06, k);
    for z in [-1., 1.] {
        t.limb([1.45, 1.6, 0.4 * z], [1.5, 1.7, 0.75 * z], 0.1, 0.08, IVORY);
        t.limb(
            [1.5, 1.7, 0.75 * z],
            [1.55, 2.05, 0.78 * z],
            0.08,
            0.02,
            IVORY,
        );
    }
    t.limb([-1.5, 1.6, 0.], [-1.75, 0.9, 0.], 0.08, 0.1, k);
}

pub(super) fn disc(m: &mut Mesh, p: V, y: f32, r: V, k: u32, n: usize) {
    let v = |i: usize| {
        let a = V(1., 0.).rot(TAU * i as f32 / n as f32);
        pt(p + V(a.0 * r.0, a.1 * r.1), y)
    };
    for i in 0..n {
        m.tri(pt(p, y), v(i), v(i + 1), k, 1.);
    }
}
/// Every stretch of paving: both ends, half the width and which walk it is in.
pub(super) type Paving = Vec<(V, V, f32, usize)>;
/// How far a point is outside a stretch. Negative on the paving.
pub(super) fn outside(p: V, &(a, b, r, _): &(V, V, f32, usize)) -> f32 {
    let (d, q) = (b - a, p - a);
    let u = ((q.0 * d.0 + q.1 * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0., 1.);
    (q - d * u).len() - r
}
/// Curbs all lie under all paving, so crossings need no special care.
pub(super) fn walk(m: &mut Mesh, all: &mut Paving, points: &[V], w: f32) {
    // Round the corners off.
    let mut line = points.to_vec();
    for _ in 0..2 {
        let mut next = vec![line[0]];
        for p in line.windows(2) {
            next.push(p[0] + (p[1] - p[0]) * 0.25);
            next.push(p[0] + (p[1] - p[0]) * 0.75);
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    let last = line.len() - 1;
    let side = |i: usize| {
        let d = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
        V(-d.1, d.0).unit()
    };
    for (y, r, k) in [(0.006, w * 0.5 + 0.25, CURB), (0.014, w * 0.5, PATH)] {
        for p in [line[0], line[last]] {
            disc(m, p, y, V(r, r), k, 36);
        }
        for i in 0..last {
            let (a, b, u, v) = (line[i], line[i + 1], side(i) * r, side(i + 1) * r);
            m.quad([a + u, b + v, b - v, a - u].map(|p| pt(p, y)), k, 1.);
        }
    }
    let id = all.last().map_or(0, |p| p.3 + 1);
    all.extend(line.windows(2).map(|p| (p[0], p[1], w * 0.5, id)));
}
/// Ledges of stratified rock with a flat top at `h`. `r` is half the footprint.
pub(super) fn rock(m: &mut Mesh, p: V, y: f32, r: V, h: f32, taper: f32, seed: f32) {
    let n = 14;
    let rows = (h / 0.5).ceil().max(2.) as usize;
    let at = |i: usize, j: usize, y: f32| {
        let a = V(1., 0.).rot(TAU * j as f32 / n as f32);
        // Squarish, to fill the cover beneath.
        let q = (a.0.powi(6) + a.1.powi(6)).powf(-1. / 6.);
        let (f, g) = (i as f32, (j % n) as f32);
        let rough =
            0.96 + 0.03 * (g * 2.3 + seed * 5.).sin() + 0.035 * (f * 4.1 + g * 0.8 + seed).sin()
                - taper * f / rows as f32;
        pt(p + V(a.0 * r.0, a.1 * r.1) * (q * rough), y)
    };
    let dy = h / rows as f32;
    for i in 0..rows {
        let (lo, hi) = (y + dy * i as f32, y + dy * (i + 1) as f32);
        let k = STRATA[(i + (seed * 7.) as usize) % 6];
        for j in 0..n {
            m.quad(
                [
                    at(i, j, lo),
                    at(i, j + 1, lo),
                    at(i, j + 1, hi),
                    at(i, j, hi),
                ],
                k,
                1.,
            );
            m.tri(pt(p, hi), at(i, j, hi), at(i, j + 1, hi), k, 1.06);
        }
    }
}
pub(super) fn tufts(m: &mut Mesh, p: V, y: f32, r: f32, n: usize, seed: f32) {
    for i in 0..n {
        let a = i as f32 * 2.4 + seed;
        let q = p + V(r * ((i as f32 + 0.5) / n as f32).sqrt(), 0.).rot(a);
        for j in 0..5 {
            let v = V(0.24, 0.).rot(a + j as f32 * 1.26);
            let w = V(-v.1, v.0) * 0.28;
            m.tri(
                pt(q + w, y),
                pt(q - w, y),
                pt(q + v, y + 0.42),
                [0x81b457, 0x629740][j % 2],
                1.,
            );
        }
    }
}
pub(super) fn shrub(m: &mut Mesh, q: V, y: f32, size: f32, bloom: u32) {
    let f = V(1., 0.).rot(q.0 * 3.1 + q.1);
    m.model(
        Model::SHRUB,
        Pose::stand(q, y, f).grow(size),
        Look::of(bloom),
    );
}
pub(super) fn pine(m: &mut Mesh, q: V, h: f32) {
    m.rigid(pt(q, 0.), |m| {
        rod(m, pt(q, 0.), pt(q, h * 0.3), 0.18, 0.16, TIMBER, 6);
        for i in 0..5 {
            let u = i as f32 / 5.;
            let r = h * 0.27 * (1. - u * 0.8);
            let y = h * (0.16 + u * 0.68);
            rod(
                m,
                pt(q, y),
                pt(q, y + h * 0.26),
                r,
                0.03,
                [0x2f6b3c, 0x3a7a45][i % 2],
                9,
            );
        }
    });
}
pub(super) fn rail(m: &mut Mesh, a: V, b: V, h: f32) {
    let n = ((b - a).len() / 2.).round().max(1.);
    for i in 0..=n as usize {
        let q = a + (b - a) * (i as f32 / n);
        rod(m, pt(q, 0.), pt(q, h), 0.09, 0.08, TIMBER, 6);
    }
    for u in [0.45, 0.9] {
        rod(m, pt(a, h * u), pt(b, h * u), 0.045, 0.045, 0xbb8851, 5);
    }
}
/// Name board on two log posts.
pub(super) fn board(m: &mut Mesh, q: V, y: f32, text: &str, size: f32, k: u32) {
    m.rigid(pt(q, 0.), |m| {
        let w = text.len() as f32 * 6. * size + 0.7;
        for x in [-1., 1.] {
            let p = q + V(x * w * 0.46, -0.12);
            rod(m, pt(p, 0.), pt(p, y + size * 7.5), 0.17, 0.14, TIMBER, 8);
        }
        m.bx(pt(q, y), [w + 0.2, size * 13.4, 0.18], 0xbb8851);
        m.bx(pt(q + V(0., 0.07), y), [w, size * 12., 0.16], k);
        lettering(m, [q.0, y, q.1 + 0.18], V(1., 0.), text, size, IVORY);
    });
}

fn build(m: &mut Mesh, layout: &[Cover]) {
    grounds(m, layout);
    gate(m);
    roundabout(m);
    for &Cover(p, r, k) in layout {
        let east = p.0 > 0.;
        match (k, (r.0 * 20.).round() as u32) {
            (25, 44) => hut(m, p, r, if east { "SNACKS" } else { "TICKETS" }, 0),
            (25, 40) => hut(m, p, r, if east { "GIFTS" } else { "MAPS" }, 1),
            (25, 50) => topiary(m, p, r, east),
            (24, 80) => goats(m, p, r),
            (24, 36) => lookout(m, p, r),
            (24, 54) => shuttle(m, p, r, east),
            (23, 24) => log(m, p, r),
            (23, 50) => bamboo(m, p, r),
            (22, 30) if r.1 < 2.5 => feed(m, p, r, east),
            (22, 30) => yard(m, p, r, east),
            (22, 70) => pool(m, p, r, east),
            (22, 48) => crocodile(m, p, east),
            _ => {}
        }
    }
    north(m);
    sides(m);
    south(m);
}
/// Paw print set in the gate plaza.
pub(super) fn medallion(m: &mut Mesh, c: V) {
    for (r, k) in [(2.5, TEAL), (2.3, IVORY), (1.9, 0xe8903a)] {
        let y = 0.02 + (2.5 - r) * 0.02;
        disc(m, c, y, V(r, r), k, 40);
    }
    // One great paw print.
    disc(m, c + V(0., 0.45), 0.04, V(0.85, 0.7), IVORY, 40);
    for i in 0..4 {
        let v = V(0., -1.15).rot((i as f32 - 1.5) * 0.55);
        disc(m, c + V(0., 0.3) + v, 0.04, V(0.28, 0.36), IVORY, 40);
    }
}
/// The part of the carousel that stands still.
pub(super) fn roundabout(m: &mut Mesh) {
    m.drum(V(0., 0.), 0., 0.3, 4.35, 0xb5482f, 40);
    m.ring(V(0., 0.), 0.31, 4.2, 0.16, 0xffb52e, 40);
    m.drum(V(0., 0.), 0.3, 2.5, 1.35, IVORY, 12);
    for i in 0..12 {
        // Mirrors and painted panels around the machinery.
        let d = V(1., 0.).rot(TAU * i as f32 / 12.);
        m.oriented(
            pt(d * 1.36, 1.5),
            [0.08, 1.9, 0.56],
            if i % 2 == 0 { 0xc8e4ec } else { TEAL },
            d,
        );
    }
}
fn grounds(m: &mut Mesh, layout: &[Cover]) {
    // Mown stripes, then winding paths and plazas.
    for i in -11..=11 {
        if i % 2 == 0 {
            m.line(
                V(i as f32 * 4., -46.),
                V(i as f32 * 4., 46.),
                0.,
                4.,
                0x81b457,
            );
        }
    }
    let oval = |rx: f32, rz: f32| {
        (0..=20)
            .map(|i| V(1., 0.).rot(TAU * i as f32 / 20.))
            .map(|v| V(v.0 * rx, v.1 * rz))
            .collect::<Vec<_>>()
    };
    let all = &mut vec![];
    walk(m, all, &oval(6.8, 6.6), 4.2);
    walk(m, all, &oval(22.4, 14.8), 4.);
    walk(m, all, &[V(-10., -16.4), V(10., -16.4)], 5.6);
    walk(m, all, &[V(0., -7.), V(0., -16.)], 7.4);
    walk(m, all, &[V(0., 7.), V(0., 14.)], 3.);
    for side in [-1., 1.] {
        let p = |x: f32, z: f32| V(x * side, z);
        walk(
            m,
            all,
            &[p(7., 2.), p(13., 5.4), p(24., 4.6), p(34., 0.)],
            3.2,
        );
        walk(
            m,
            all,
            &[p(6., -4.), p(13., -6.), p(22., -4.4), p(31., -8.)],
            2.6,
        );
        walk(m, all, &[p(16., -13.), p(23., -18.4), p(32., -18.)], 3.);
        walk(m, all, &[p(16., 12.), p(22., 18.), p(32., 18.)], 2.8);
        walk(m, all, &[p(31., -20.), p(31., 20.)], 5.);
        trail(
            m,
            &[
                p(3., -17.6),
                p(12.6, -16.2),
                p(16., -13.6),
                p(23., -18.),
                p(30., -18.),
            ],
            0x1f7f86,
        );
        trail(
            m,
            &[p(8.4, 2.6), p(14., 5.), p(24., 4.4), p(31., 1.)],
            0xd8642a,
        );
        trail(
            m,
            &[
                p(4., 13.8),
                p(12., 13.),
                p(18., 13.4),
                p(23., 18.),
                p(30., 18.),
            ],
            0xb8425f,
        );
    }
    for (i, (x, z)) in [(-9.2, -8.8), (8.8, -8.8), (-15., 8.), (15., 8.)]
        .into_iter()
        .enumerate()
    {
        fingerpost(m, V(x, z), i);
    }
    for (x, z) in [
        (4.4, -12.9),
        (14.6, -18.7),
        (28.2, -10.),
        (14.8, -3.4),
        (28.2, 3.2),
        (5., 8.2),
        (13.8, 14.8),
        (28.2, 12.),
    ] {
        for q in [V(x, z), V(-x, z)] {
            lamp(m, q);
        }
    }
    plant(m, all, layout, V(33.6, 23.1), 5200);
    medallion(m, V(0., -16.));
    for i in 0..1500 {
        // Meadow blades and flowers outside the fence, where nobody treads.
        let q = V(
            (i * 3911 % 9601) as f32 / 100. - 48.,
            (i * 2203 % 9203) as f32 / 100. - 46.,
        );
        if q.0.abs() < 35. && q.1.abs() < 24.5 {
            continue;
        }
        let k = [0xadcd62, 0x629740, 0x81b457, 0xf4d03f][i % 4];
        m.line(q, q + V(0.15, 0.05), 0.012, 0.09, k);
    }
    railroad(m, LOOP, 180);
    for side in [-1., 1.] {
        rail(m, V(-35., 24.6 * side), V(35., 24.6 * side), 1.);
        rail(m, V(35.2 * side, -24.6), V(35.2 * side, 24.6), 1.);
        // Banners between the fence and the line.
        for i in 0..6 {
            let q = V(i as f32 * 12. - 30., 23.8 * side);
            banner(m, q, PARTY[(i + usize::from(side > 0.) * 2) % 6]);
        }
        for i in 0..18 {
            let x = i as f32 * 3.9 - 33.;
            let bloom = [0xffb52e, 0xff5a4a, 0xf4f0ff, 0xd04ae0][i % 4];
            if side > 0. || x.abs() > 9. {
                shrub(m, V(x, 24.1 * side), 0., 1.5, bloom);
            }
        }
    }
}
pub(super) fn lamp(m: &mut Mesh, q: V) {
    let pose = Pose::stand(q, 0., V(1., 0.));
    m.model(Model::LAMP, pose, Look::of(0xffffff));
}
pub(super) fn fingerpost(m: &mut Mesh, q: V, n: usize) {
    m.rigid(pt(q, 0.), |m| {
        rod(m, pt(q, 0.), pt(q, 2.9), 0.07, 0.06, TIMBER, 7);
        dot(m, pt(q, 2.95), [0.12; 3], 0xffb52e);
        for i in 0..3 {
            let f = V(1., 0.).rot([0.3, 2.6, 5.5][i] + n as f32 * 0.7);
            let (c, y) = (q + f * 0.55, 2.6 - i as f32 * 0.36);
            let k = PARTY[(i * 2 + n) % 6];
            m.oriented(pt(c, y), [0.9, 0.26, 0.07], k, f);
            m.oriented(pt(c, y), [0.6, 0.06, 0.09], IVORY, f);
            m.oriented(pt(c + f * 0.5, y), [0.14, 0.15, 0.07], k, f);
        }
    });
}
/// Slab joints on the walks, and beds of grass, clover and flowers between them.
pub(super) fn plant(m: &mut Mesh, all: &Paving, layout: &[Cover], half: V, n: usize) {
    let mut run = 0.;
    for w in all {
        let (d, l) = ((w.1 - w.0).unit(), (w.1 - w.0).len());
        while run < l {
            let (q, v) = (w.0 + d * run, V(-d.1, d.0) * (w.2 - 0.02));
            let clear = |p: V| all.iter().all(|o| o.3 == w.3 || outside(p, o) > 0.);
            if clear(q + v) && clear(q - v) {
                m.line(q - v, q + v, 0.0195, 0.06, 0xb18f6a);
            }
            run += 1.7;
        }
        run -= l;
    }
    // Nothing here depends on paving more than a unit away, so look only at what is
    // close to each square of ground.
    const SQUARE: f32 = 4.;
    let count = |r: f32| (2. * r / SQUARE) as usize + 1;
    let wide = count(half.0);
    let beds: Vec<Paving> = (0..wide * count(half.1))
        .map(|i| {
            let at = V((i % wide) as f32 + 0.5, (i / wide) as f32 + 0.5) * SQUARE - half;
            let close = |w: &&_| outside(at, w) < 1. + SQUARE * 0.71;
            all.iter().filter(close).copied().collect()
        })
        .collect();
    for i in 0..n {
        // Even scatter without clumps.
        let at = |k: f64| (i as f64 * k).fract() as f32 * 2. - 1.;
        let q = V(at(0.754_877_67) * half.0, at(0.569_840_29) * half.1);
        let bed = (q + half) * (1. / SQUARE);
        let bed = &beds[bed.1 as usize * wide + bed.0 as usize];
        let gap = bed.iter().map(|w| outside(q, w)).fold(9., f32::min);
        let wall = |&Cover(p, r, _): &Cover| {
            let d = q - p;
            (d.0.abs() - r.0).max(d.1.abs() - r.1)
        };
        let near = layout.iter().map(wall).fold(9., f32::min);
        if near < 0.15 || q.len() < 4.7 {
            continue;
        }
        if gap > 0.7 && (0.4..0.9).contains(&near) && i % 7 == 0 {
            let bloom = [0xffb52e, 0xff5a4a, 0xf4f0ff][i % 3];
            shrub(m, q, 0., 1., bloom);
        }
        let v = V(1., 0.).rot(i as f32 * 2.4);
        if gap < 0. {
            // Grit and stray leaves.
            if i % 7 == 0 && gap < -0.1 {
                let k = [0xb8946c, 0xe0c49c, 0x9aa858][i % 3];
                m.line(q, q + v * 0.13, 0.021, 0.08, k);
            }
        } else if gap > 0.36 {
            // Flowers hug the curbs and the cover. Open grass stays short.
            let edge = gap < 0.95 || near < 0.7;
            let n = if edge { 4 } else { 2 };
            for j in 0..n {
                let v = v.rot(j as f32 * TAU / n as f32) * if edge { 0.26 } else { 0.15 };
                let w = V(-v.1, v.0) * 0.3;
                let h = if edge { 0.3 } else { 0.12 };
                let k = [0x629740, 0x81b457, 0xadcd62][(i + j) % 3];
                m.tri(pt(q + w, 0.), pt(q - w, 0.), pt(q + v, h), k, 1.);
            }
            if edge && i % 3 != 0 {
                let patch = ((q.0 * 0.21).sin() + (q.1 * 0.33).cos() + 2.) as usize % 4;
                let k = [0xffc93c, 0xff5f6d, 0xfafafa, 0xb45ce0][patch];
                m.rigid(pt(q, 0.3), |m| toy(m, q, 0.3, 0., 1.).bloom(k));
            }
        }
    }
}
pub(super) fn banner(m: &mut Mesh, q: V, k: u32) {
    m.rigid(pt(q, 0.), |m| {
        rod(m, pt(q, 0.), pt(q, 3.3), 0.06, 0.05, TEAL, 6);
        m.bx(pt(q + V(0.42, 0.), 2.55), [0.72, 1.3, 0.05], k);
        m.bx(pt(q + V(0.42, 0.), 1.86), [0.72, 0.12, 0.06], IVORY);
        // A paw in white.
        for (x, y, r) in [
            (0., 2.4, 0.16),
            (-0.18, 2.64, 0.07),
            (0., 2.72, 0.07),
            (0.18, 2.64, 0.07),
        ] {
            dot(m, pt(q + V(0.42 + x, 0.02), y), [r, r, 0.03], IVORY);
        }
    });
}
pub(super) fn trail(m: &mut Mesh, p: &[V], k: u32) {
    for w in p.windows(2) {
        let (d, n) = ((w[1] - w[0]).unit(), ((w[1] - w[0]).len() / 1.1) as usize);
        for i in 0..n {
            let s = if i % 2 == 0 { 0.24 } else { -0.24 };
            let q = w[0] + d * (i as f32 * 1.1) + V(-d.1, d.0) * s;
            m.line(q - d * 0.1, q + d * 0.1, 0.026, 0.24, k);
            for j in [-1., 0., 1.] {
                let toe = q + d * (0.2 - 0.04 * f32::abs(j)) + V(-d.1, d.0) * (j * 0.11);
                m.line(toe - d * 0.045, toe + d * 0.045, 0.026, 0.08, k);
            }
        }
    }
}
/// Ballast, sleepers and rails for the little railroad.
pub(super) fn railroad(m: &mut Mesh, half: V, n: usize) {
    for i in 0..n {
        let (a, d) = track(i as f32 / n as f32, half);
        let (b, _) = track((i + 1) as f32 / n as f32, half);
        m.line(a - d * 0.2, b + d * 0.2, 0.03, 2., 0x9b8f84);
        m.oriented(pt(a, 0.06), [0.26, 0.09, 1.6], 0x6a4e39, d);
        let side = V(-d.1, d.0) * 0.5;
        for s in [-1., 1.] {
            m.line(a + side * s, b + side * s, 0.14, 0.09, 0x9caabd);
        }
    }
}
/// Straights of the railroad, from the middle to where the bends start.
pub(super) const LOOP: V = V(32.4, 21.4);
/// The railroad's rounded rectangle, by fraction of a lap: place and heading.
pub(super) fn track(u: f32, V(w, h): V) -> (V, V) {
    let r = 5.2;
    let sides = [w * 2., h * 2., w * 2., h * 2.];
    let bend = r * PI * 0.5;
    let mut s = u.rem_euclid(1.) * (4. * (w + h) + 4. * bend);
    let mut d = V(1., 0.);
    let corners = [V(w, -h), V(w, h), V(-w, h), V(-w, -h)];
    for (c, l) in corners.into_iter().zip(sides) {
        let out = V(d.1, -d.0);
        if s < l {
            return (c + out * r + d * (s - l), d);
        }
        s -= l;
        if s < bend {
            let a = s / r;
            return (c + out.rot(a) * r, d.rot(a));
        }
        s -= bend;
        d = V(-d.1, d.0);
    }
    (V(-w, -h - r), V(1., 0.))
}

pub(super) fn gate(m: &mut Mesh) {
    let z = -21.4;
    // Ticket hall behind the arches, shaded by a timber canopy.
    m.bx([0., 2.1, z - 0.3], [15.2, 4.2, 2.8], 0xe6cfa6);
    m.bx([0., 0.25, z], [15.9, 0.5, 3.5], 0x9b7a5c);
    for x in [-7_f32, -2.5, 2.5, 7.] {
        // Stacked sandstone piers.
        let w = if x.abs() > 5. { 1.9 } else { 1.2 };
        rock(m, V(x, z + 0.2), 0., V(w * 0.56, 1.75), 4.7, 0.06, x.abs());
    }
    for x in [-4.75, 4.75] {
        // Ticket windows.
        m.bx([x, 1.9, z + 1.14], [3., 1.7, 0.1], 0x254458);
        for i in -1..=1 {
            m.bx([x + i as f32, 1.9, z + 1.22], [0.1, 1.8, 0.1], TEAL);
        }
        m.bx([x, 1.02, z + 1.35], [3.1, 0.14, 0.6], 0xbb8851);
        m.bx([x, 0.7, z + 1.15], [3.1, 0.6, 0.2], TEAL);
        for i in 0..8 {
            let k = if i % 2 == 0 { 0xe8903a } else { IVORY };
            let a = x - 1.6 + i as f32 * 0.4;
            let q = [
                [a, 3.2, z + 1.15],
                [a + 0.4, 3.2, z + 1.15],
                [a + 0.4, 2.8, z + 1.95],
                [a, 2.8, z + 1.95],
            ];
            m.quad(q, k, 1.);
            m.bx([a + 0.2, 2.72, z + 1.95], [0.38, 0.2, 0.04], k);
        }
    }
    // Iron gates cut with reeds, and turnstiles.
    m.bx([0., 1.9, z + 1.14], [3.7, 3.6, 0.08], 0x1d3a3c);
    for i in -7..=7 {
        let x = i as f32 * 0.24;
        let h = 2.6 + 0.7 * (1. - (x / 1.8).powi(2));
        m.bx([x, 0.3 + h * 0.5, z + 1.26], [0.06, h, 0.06], 0xffb52e);
    }
    for x in [-1.3, 0., 1.3] {
        m.bx([x, 0.55, z + 1.5], [0.3, 1.1, 0.5], 0x91959c);
        for a in [-0.3, 0.3] {
            rod(
                m,
                [x, 0.9, z + 1.5],
                [x + 0.5, 0.9 + a, z + 1.6],
                0.035,
                0.035,
                0x91959c,
                5,
            );
        }
    }
    canopy(m);
}
/// Curved timber canopy, then the sign.
pub(super) fn canopy(m: &mut Mesh) {
    let z = -21.4;
    for i in -9..=9 {
        let x = i as f32 * 0.86;
        let y = 4.55 + 0.5 * (1. - (x / 8.).powi(2));
        m.bx([x, y, z], [0.2, 0.26, 4.1], TIMBER);
        m.bx([x + 0.43, y + 0.16, z], [0.7, 0.09, 3.9], 0x2f7d78);
    }
    m.bx([0., 4.5, z + 1.95], [16.2, 0.3, 0.22], TIMBER);
    for x in [-6.6, -2.3, 2.3, 6.6] {
        m.bx([x, 5.7, z + 1.4], [0.18, 2.2, 0.18], INK);
    }
    m.bx([0., 6.15, z + 1.6], [15.1, 2.75, 0.24], 0xffb52e);
    m.bx([0., 6.15, z + 1.68], [14.8, 2.45, 0.24], TEAL);
    lettering(
        m,
        [0., 6.15, z + 1.84],
        V(1., 0.),
        "DENVER ZOO",
        0.226,
        0xfff0d2,
    );
    // A parade of painted animals walks along the top.
    let y = 7.52;
    let z = z + 1.6;
    m.bx([0., y - 0.02, z], [15.1, 0.12, 0.8], TIMBER);
    put(m, V(-5.6, z), y, PI, 0.62, |t| elephant(t, 0xe8903a, true));
    put(m, V(-2.6, z), y, PI, 0.72, zebra);
    put(m, V(-0.2, z), y, PI, 0.56, |t| giraffe(t, 0.));
    put(m, V(2.5, z), y, PI, 0.8, |t| lion(t, true, false));
    put(m, V(4.8, z), y, PI, 0.76, |t| bear(t, FUR, false));
    put(m, V(6.6, z), y, PI, 0.85, penguin);
}
pub(super) fn goats(m: &mut Mesh, p: V, r: V) {
    rock(m, p, 0., r, 2.4, 0.05, 1.3 + p.0 * 0.03);
    tufts(m, p, 2.4, 2.4, 11, p.0);
    shrub(m, p + V(0.9, -0.7), 2.4, 1.5, 0x7a9a50);
    shrub(m, p + V(-0.8, 0.9), 2.4, 1.2, 0x7a9a50);
    for i in 0..4 {
        // Weathered joints in the slab.
        let q = p + V(i as f32 * 1.4 - 2.3, -1.1);
        m.line(q, q + V(0.5, 1.2), 2.408, 0.05, 0x8a5a3c);
        m.line(q + V(0.5, 1.2), q + V(0.2, 2.1), 2.408, 0.04, 0x8a5a3c);
    }
    put(m, p + V(-2.7, 0.7), 2.4, 1.9, 0.9, goat);
    put(m, p + V(2.8, -0.4), 2.4, 2.8, 0.75, goat);
}
pub(super) fn lookout(m: &mut Mesh, p: V, r: V) {
    rock(m, p, 0., r, 2.4, 0.06, 0.4 + p.0 * 0.02);
    rock(m, p + V(-r.0, r.1) * 0.74, 0., V(0.5, 0.5), 0.8, 0.2, 2.);
    tufts(m, p, 2.4, 1., 4, 1.);
}
pub(super) fn hut(m: &mut Mesh, p: V, r: V, name: &str, style: usize) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let wall = [0xf0d9ab, 0x2f8f94][style];
    m.bx(pt(p, 0.2), [w, 0.4, d], 0x9b7a5c);
    m.bx(pt(p, 1.45), [w - 0.2, 2.3, d - 0.2], wall);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let q = p + V(x * (r.0 - 0.12), z * (r.1 - 0.12));
            rod(m, pt(q, 0.), pt(q, 2.7), 0.13, 0.12, TIMBER, 8);
        }
    }
    // Serving hatch, shutters, counter and goods.
    let f = p + V(0., r.1 - 0.08);
    m.bx(pt(f, 1.5), [w * 0.62, 1., 0.1], 0x273846);
    m.bx(pt(f + V(0., 0.04), 0.93), [w * 0.7, 0.12, 0.3], 0xbb8851);
    for i in 0..6 {
        let q = f + V((i as f32 - 2.5) * w * 0.1, 0.06);
        m.bx(pt(q, 1.12), [0.2, 0.26, 0.16], PARTY[i]);
    }
    for i in 0..5 {
        // Side cladding seen from the left.
        let q = p + V(-r.0 + 0.09, (i as f32 - 2.) * d * 0.17);
        m.bx(
            pt(q, 1.45),
            [0.06, 2.1, d * 0.15],
            [0xbb8851, 0xe4a566][i % 2],
        );
    }
    let q = p + V(-r.0 + 0.04, 0.);
    m.bx(pt(q, 1.6), [0.06, 0.9, d * 0.34], 0x273846);
    // Thatch in combed courses, flat along the ridge.
    let straw = [0xc99a4a, 0xb98638, 0xd8ab5c, 0xc08f40];
    for i in 0..6 {
        let u = i as f32;
        let k = if style == 0 {
            straw[i % 4]
        } else {
            [0xe8503a, IVORY][i % 2]
        };
        m.bx(
            pt(p, 2.6 + u * 0.1),
            [w + 0.45 - u * 0.32, 0.15, d + 0.45 - u * 0.32],
            k,
        );
    }
    // Combed straw, or striped canvas, on the flat top.
    let (tw, td) = (w - 1.2, d - 1.2);
    for i in 0..9 {
        let q = p + V((i as f32 - 4.) * tw / 9., 0.);
        let k = if style == 0 {
            straw[(i * 3 + 1) % 4]
        } else {
            [0xe8503a, IVORY][i % 2]
        };
        m.bx(pt(q, 3.17), [tw / 9. - 0.02, 0.12, td], k);
    }
    let n = name.len() as f32;
    m.rigid(pt(f + V(0., 0.3), 2.36), |m| {
        m.bx(pt(f + V(0., 0.32), 2.36), [n * 0.42 + 0.3, 0.66, 0.1], TEAL);
        lettering(m, [f.0, 2.36, f.1 + 0.39], V(1., 0.), name, 0.07, IVORY);
    });
}
pub(super) fn topiary(m: &mut Mesh, p: V, r: V, east: bool) {
    m.bx(pt(p, 0.22), [r.0 * 2., 0.44, r.1 * 2.], 0xc79a6c);
    m.bx(pt(p, 0.42), [r.0 * 2. - 0.3, 0.16, r.1 * 2. - 0.3], HEDGE);
    let mut t = toy(
        m,
        p + V(0.35, 0.),
        0.4,
        PI - 0.06,
        if east { 1.03 } else { 0.98 },
    );
    t.n = 14;
    if east {
        bison(&mut t, HEDGE, 0x81b457);
    } else {
        elephant(&mut t, HEDGE, true);
    }
    for i in 0..12 {
        let v = V(1., 0.).rot(i as f32 * TAU / 12.);
        let q = p + V(v.0 * (r.0 - 0.35), v.1 * (r.1 - 0.35));
        shrub(m, q, 0.45, 0.62, [0xff5a4a, 0xffb52e, 0xf47fa4][i % 3]);
    }
}
pub(super) fn shuttle(m: &mut Mesh, p: V, r: V, east: bool) {
    // Open-sided shuttle in zebra or tiger stripes.
    let (base, stripe) = if east {
        (0xf39a2c, INK)
    } else {
        (0xf6f2e6, INK)
    };
    m.bx(pt(p, 0.72), [r.0 * 2. - 0.1, 0.75, r.1 * 2. - 0.1], base);
    m.bx(pt(p, 0.35), [r.0 * 2. - 0.3, 0.3, r.1 * 2. - 0.3], INK);
    for i in 0..15 {
        let x = (i as f32 / 14. * 2. - 1.) * (r.0 - 0.25);
        let lean = 0.12 * (i as f32 * 1.9).sin();
        for (y, dx) in [(0.55, 0.), (0.87, lean)] {
            m.bx(
                pt(p + V(x + dx, 0.), y),
                [0.13, 0.36, r.1 * 2. - 0.04],
                stripe,
            );
        }
        let q = p + V(x, 0.);
        m.bx(pt(q, 2.36), [0.15, 0.09, r.1 * 2. + 0.03], stripe);
    }
    m.bx(pt(p, 2.33), [r.0 * 2., 0.12, r.1 * 2.], base);
    for x in [-1.75, -0.65, 0.45, 1.55] {
        m.bx(pt(p + V(x, 0.), 1.15), [0.6, 0.18, 1.8], 0x1f9aa8);
        m.bx(pt(p + V(x - 0.26, 0.), 1.42), [0.12, 0.6, 1.8], 0x1f9aa8);
    }
    for x in [-1., -0.33, 0.33, 1.] {
        for z in [-1., 1.] {
            let q = p + V(x * (r.0 - 0.12), z * (r.1 - 0.12));
            rod(m, pt(q, 1.), pt(q, 2.3), 0.05, 0.05, 0x91959c, 6);
        }
    }
    for x in [-1.75, 1.75] {
        for z in [-1., 1.] {
            let q = p + V(x, z * (r.1 - 0.16));
            rod(
                m,
                pt(q, 0.38),
                pt(q + V(0., z * 0.16), 0.38),
                0.38,
                0.38,
                INK,
                14,
            );
            rod(
                m,
                pt(q, 0.38),
                pt(q + V(0., z * 0.18), 0.38),
                0.18,
                0.18,
                0x91959c,
                10,
            );
        }
    }
    let front = p + V(r.0 - 0.1, 0.);
    m.bx(pt(front, 1.55), [0.06, 0.9, 1.9], 0x254458);
}
pub(super) fn log(m: &mut Mesh, p: V, r: V) {
    // A fallen cottonwood, hollow at both ends.
    let n = 18;
    let at = |z: f32, i: usize, u: f32| {
        let a = V(1., 0.).rot(TAU * i as f32 / n as f32);
        let f = u * (1. + 0.035 * ((i % n) as f32 * 4.3 + z).sin());
        let x = 0.12 * (z * 0.9).sin();
        pt(p + V(a.0 * r.0 * 0.96 * f + x, z), 0.85 + a.1 * 0.85 * f)
    };
    let l = r.1;
    for i in 0..n {
        for j in 0..8 {
            let (a, b) = (l * (j as f32 / 4. - 1.), l * ((j + 1) as f32 / 4. - 1.));
            let k = [TIMBER, 0x603e26, 0x6a4e39][(i + j / 3) % 3];
            m.quad(
                [
                    at(a, i, 1.),
                    at(a, i + 1, 1.),
                    at(b, i + 1, 1.),
                    at(b, i, 1.),
                ],
                k,
                1.,
            );
        }
        for s in [-1., 1.] {
            let z = l * s;
            m.quad(
                [
                    at(z, i, 1.),
                    at(z, i + 1, 1.),
                    at(z, i + 1, 0.72),
                    at(z, i, 0.72),
                ],
                0xe4a566,
                1.,
            );
            m.tri(
                pt(p + V(0., z), 0.85),
                at(z, i, 0.72),
                at(z, i + 1, 0.72),
                0x2c1c12,
                1.,
            );
        }
    }
    for i in 0..6 {
        let z = i as f32 - 2.5;
        let mut t = toy(m, p + V(0.35 * (z * 3.).sin(), z), 1.6, 0., 1.);
        t.ball([0.; 3], [0.5, 0.11, 0.42], 0x629740);
    }
    for z in [-1.9, 1.4] {
        let q = p + V(-0.85, z);
        rod(
            m,
            pt(q, 1.1),
            pt(q + V(-0.45, 0.2), 1.6),
            0.2,
            0.12,
            TIMBER,
            7,
        );
    }
}
pub(super) fn bamboo(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.25), [r.0 * 2., 0.5, r.1 * 2.], 0x9b5a3c);
    m.bx(pt(p, 0.5), [r.0 * 2. - 0.2, 0.1, r.1 * 2. - 0.2], 0x4c3524);
    for i in 0..44 {
        let u = i as f32;
        let q = p + V(
            ((u * 0.618).fract() * 2. - 1.) * (r.0 - 0.16),
            ((u * 0.367).fract() * 2. - 1.) * (r.1 - 0.16),
        );
        let h = 1.45 + 0.25 * (u * 2.7).sin();
        let k = [0x9fbf4a, 0x7da63a, 0xb9cc62][i % 3];
        rod(m, pt(q, 0.4), pt(q, h), 0.07, 0.06, k, 6);
        for j in 0..5 {
            let v = V(0.42, 0.).rot(u + j as f32 * 1.26);
            let w = V(-v.1, v.0) * 0.24;
            let y = h - 0.12 * j as f32;
            m.tri(
                pt(q + w, y),
                pt(q - w, y),
                pt(q + v, y - 0.18),
                [0x6fa03c, 0x81b457][j % 2],
                1.,
            );
        }
    }
}
pub(super) fn feed(m: &mut Mesh, p: V, r: V, east: bool) {
    // Breakfast for the elephants: hay on one side, crates of produce on the other.
    let straw = [0xe2b94e, 0xd3a63c, 0xecc863];
    for i in 0..3 {
        for j in 0..2 {
            let q = p + V((j as f32 - 0.5) * r.0, (i as f32 - 1.) * r.1 * 0.667);
            let size = [r.0 - 0.06, 0.6, r.1 * 0.667 - 0.06];
            if east && (i + j) % 2 == 0 {
                m.bx(pt(q, 0.55), [size[0], 1.1, size[2]], 0xbb8851);
                for y in [0.2, 0.55, 0.9] {
                    m.bx(pt(q, y), [size[0] + 0.05, 0.22, size[2] + 0.05], 0xe4a566);
                }
                let k = [0xd9362b, 0x7cb342, 0xffa726][i];
                for a in 0..9 {
                    let v = V((a % 3) as f32 - 1., (a / 3) as f32 - 1.) * 0.4;
                    dot(m, pt(q + v, 1.06), [0.2, 0.17, 0.2], k);
                }
                continue;
            }
            for y in [0.3, 0.9] {
                m.bx(pt(q, y), size, straw[(i + j + (y > 0.5) as usize) % 3]);
                for x in [-0.4, 0.4] {
                    m.bx(pt(q + V(x, 0.), y), [0.05, 0.62, size[2] + 0.03], 0xa3402c);
                }
            }
        }
    }
}
pub(super) fn yard(m: &mut Mesh, p: V, r: V, east: bool) {
    // Raised desert yard: meerkats east, tortoises west.
    rock(m, p, 0., r, 1.05, 0., p.0.abs());
    m.bx(pt(p, 1.12), [r.0 * 2. - 0.5, 0.16, r.1 * 2. - 0.5], SAND);
    for (x, z, s) in [(0.5, -1.7, 0.5), (-0.5, 0.2, 0.42), (0.6, 1.8, 0.45)] {
        toy(m, p + V(x, z), 1.18, 0., 1.).ball([0.; 3], [s, 0.2, s], 0xc99a62);
        disc(m, p + V(x - 0.12, z + 0.1), 1.385, V(0.13, 0.12), INK, 40);
    }
    if east {
        for (x, z, a) in [
            (-0.8, -1.9, 2.4),
            (-0.4, -1.1, 1.8),
            (0.4, 0.9, 2.9),
            (-0.9, 1.7, 2.),
            (0.8, -0.4, 1.),
        ] {
            put(m, p + V(x, z), 1.2, a, 1.15, meerkat);
        }
    } else {
        for (x, z, a, s) in [
            (-0.4, -1.2, 2.1, 0.95),
            (0.2, 1.1, 2.8, 1.1),
            (0.9, -0.3, 1., 0.55),
        ] {
            put(m, p + V(x, z), 1.2, a, s, tortoise);
        }
    }
    tufts(m, p + V(0.6, 2.2), 1.2, 0.4, 2, 0.);
}
pub(super) fn pool(m: &mut Mesh, p: V, r: V, east: bool) {
    m.bx(pt(p, 0.18), [r.0 * 2., 0.36, r.1 * 2.], 0x8b959b);
    m.bx(
        pt(p, 0.64),
        [r.0 * 2. - 0.24, 0.8, r.1 * 2. - 0.24],
        0x4fb4cc,
    );
    m.bx(
        pt(p, 1.02),
        [r.0 * 2. - 0.3, 0.14, r.1 * 2. - 0.3],
        0xb8efed,
    );
    // Rim, and the frames of the viewing windows.
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(0., s * (r.1 - 0.17)), 1.1),
            [r.0 * 2., 0.2, 0.34],
            0xe9e4d8,
        );
        m.bx(
            pt(p + V(s * (r.0 - 0.17), 0.), 1.1),
            [0.34, 0.2, r.1 * 2.],
            0xe9e4d8,
        );
        for i in -2..=2 {
            let q = p + V(i as f32 * r.0 * 0.485, s * (r.1 - 0.1));
            m.bx(pt(q, 0.65), [0.16, 0.8, 0.18], 0xe9e4d8);
            let q = p + V(s * (r.0 - 0.1), i as f32 * r.1 * 0.47);
            m.bx(pt(q, 0.65), [0.18, 0.8, 0.16], 0xe9e4d8);
        }
    }
    // Swimmers behind the glass.
    for i in 0..4 {
        let k = if east { INK } else { 0x6a5848 };
        let q = p + V((i as f32 - 1.5) * r.0 * 0.485, r.1 - 0.1);
        toy(m, q, 0.65 + 0.1 * (i as f32 * 2.).sin(), 0., 1.).ball([0.; 3], [0.38, 0.13, 0.04], k);
    }
    rock(m, p + V(0.9, -0.5), 0.9, V(1.6, 1.1), 0.5, 0.15, 3.);
    rock(m, p + V(1.6, -0.9), 1.3, V(0.8, 0.6), 0.45, 0.15, 4.);
    if east {
        for (x, z, y, a) in [
            (0., 0.1, 1.4, 2.2),
            (0.6, -0.5, 1.4, 1.7),
            (1.2, 0.1, 1.4, 1.2),
            (1.6, -0.9, 1.75, 1.9),
            (2., -0.2, 1.4, 2.7),
            (-2.4, 1.95, 1.2, 1.4),
        ] {
            put(m, p + V(x, z), y, a, 0.85, penguin);
        }
    } else {
        put(m, p + V(0.6, -0.1), 1.4, 2.2, 1.05, |t| seal(t, 0x5c4a3e));
        put(m, p + V(1.7, -0.7), 1.75, 1.4, 0.8, |t| seal(t, 0x7a6350));
        // One of them has the ball.
        put(m, p + V(0.6, -0.1), 1.4, 2.2, 1.05, |t| {
            t.ball([0.8, 1.6, 0.], [0.24; 3], 0xe8503a);
            t.ball([0.8, 1.6, 0.], [0.245, 0.09, 0.245], IVORY);
        });
    }
}
pub(super) fn crocodile(m: &mut Mesh, p: V, east: bool) {
    // Sculptures that children climb on.
    let (k, back) = if east {
        (0x5f9a3c, 0x44752a)
    } else {
        (0xb8862f, 0x8f6420)
    };
    m.bx(pt(p, 0.05), [4.8, 0.1, 1.6], 0xc0563a);
    let mut t = toy(m, p, 0.08, 0., 1.);
    t.ball([-0.2, 0.55, 0.], [1.35, 0.53, 0.68], k);
    t.limb([-1.2, 0.5, 0.], [-2.3, 0.2, 0.35], 0.42, 0.08, k);
    t.limb([0.8, 0.55, 0.], [2.3, 0.34, 0.], 0.46, 0.24, k);
    t.limb([0.9, 0.7, 0.], [2.2, 1., 0.], 0.36, 0.2, k);
    t.limb([1., 0.6, 0.], [2.1, 0.64, 0.], 0.28, 0.15, 0xe05a5a);
    for i in 0..6 {
        let x = 1.35 + i as f32 * 0.17;
        for z in [-0.2, 0.2] {
            t.limb([x, 0.5, z], [x, 0.76, z], 0.05, 0.01, IVORY);
        }
    }
    for z in [-1., 1.] {
        t.ball([1.05, 1.06, 0.2 * z], [0.15, 0.13, 0.13], IVORY);
        t.ball([1.14, 1.08, 0.22 * z], [0.08, 0.08, 0.07], INK);
        for x in [-0.9, 0.55] {
            t.limb([x, 0.45, 0.45 * z], [x + 0.2, 0.05, 0.7 * z], 0.17, 0.13, k);
        }
        for i in 0..8 {
            let x = i as f32 * 0.27 - 1.35;
            let h = 1.02 - 0.3 * (x + 0.2).powi(2);
            t.limb(
                [x, h - 0.1, 0.16 * z],
                [x - 0.05, h + 0.1, 0.18 * z],
                0.12,
                0.02,
                back,
            );
        }
    }
}

fn north(m: &mut Mesh) {
    // Predator Ridge, the first thing past the gate.
    disc(m, V(0., -34.), 0.018, V(9.5, 6.), SAND, 40);
    for (x, z, w, d, h) in [
        (0., -36., 4.6, 2.6, 2.6),
        (-3.4, -37.4, 2.6, 2., 4.2),
        (3., -38., 3.4, 2., 5.4),
        (5.6, -34.6, 2., 1.6, 1.6),
        (-6., -34., 1.6, 1.3, 1.1),
    ] {
        rock(m, V(x, z), 0., V(w, d), h, 0.16, x * 0.13 + 2.);
    }
    put(m, V(-0.6, -34.7), 2.6, 1.6, 1.35, |t| lion(t, true, true));
    put(m, V(2.4, -35.), 2.6, 2.4, 1.2, |t| lion(t, false, false));
    put(m, V(5.6, -34.4), 1.6, 2., 1.15, |t| lion(t, false, true));
    put(m, V(-3.4, -36.8), 4.2, 1.2, 1.2, |t| lion(t, true, false));
    put(m, V(-1.8, -31.4), 0.03, 2.8, 0.7, |t| lion(t, false, false));
    acacia(m, V(-7.4, -37.), 5.);
    acacia(m, V(8., -39.), 5.6);
    board(m, V(0., -28.4), 1.3, "PREDATOR RIDGE", 0.11, 0xa8482a);

    // Bear Mountain: banded cliffs, terraces, a stream and a moat.
    disc(m, V(23., -32.6), 0.018, V(13., 5.), 0xc9a878, 40);
    for (x, z, w, d, h, t) in [
        (13.6, -38., 3.4, 3.6, 6., 0.16),
        (18.4, -40., 4., 4., 9.4, 0.22),
        (23.6, -41., 4.4, 4., 11.5, 0.26),
        (28.8, -39.6, 4., 4.2, 8.4, 0.2),
        (33.4, -37.6, 3.4, 4., 6.2, 0.16),
        (16.6, -35., 2.8, 1.8, 2.8, 0.12),
        (21., -36.2, 2.8, 1.8, 4.4, 0.14),
        (26.8, -35.8, 3., 1.9, 3.4, 0.12),
        (31.8, -33.6, 2.4, 1.6, 2., 0.12),
        (24., -34., 1.4, 0.9, 1.1, 0.12),
    ] {
        rock(m, V(x, z), 0., V(w, d), h, t, x * 0.17);
    }
    // The stream falls down the middle into a pool.
    for i in 0..7 {
        let x = 23.1 + i as f32 * 0.24;
        let k = [0xc2f9ff, 0xf4fbff, SHALLOW][i % 3];
        let sway = 0.12 * (i as f32 * 2.1).sin();
        m.bx([x, 4.2, -36.7 + sway], [0.26, 8.4, 0.22], k);
        m.bx([x, 0.7, -33. + sway], [0.26, 1.2, 0.2], k);
        toy(m, V(x, -32.6 + sway), 0.08, 0., 1.).ball([0.; 3], [0.22, 0.12, 0.2], 0xf4fbff);
    }
    for (x, z, y) in [
        (13.2, -38.4, 6.),
        (18., -40.4, 9.4),
        (24.4, -41.6, 11.5),
        (29.4, -40., 8.4),
        (33., -38., 6.2),
    ] {
        // Junipers find a hold on every ledge.
        for i in 0..4 {
            let v = V(1.5 - 0.2 * i as f32, 0.).rot(i as f32 * 1.8 + x);
            shrub(m, V(x, z) + v, y, 1.7, 0x7a9a50);
        }
        tufts(m, V(x, z), y, 2., 7, x);
    }
    disc(m, V(23.4, -31.4), 0.028, V(4.8, 1.9), 0xb98d62, 40);
    disc(m, V(23.4, -31.4), 0.038, V(4.4, 1.6), SHALLOW, 40);
    disc(m, V(23.4, -31.4), 0.044, V(3.95, 1.20), POND, 40);
    put(m, V(18.2, -31.4), 0.03, 1.7, 1.25, |t| bear(t, FUR, false));
    put(m, V(28.8, -31.8), 0.03, 1.9, 1.2, |t| {
        bear(t, 0x8a5a34, true)
    });
    put(m, V(26.8, -35.2), 3.4, 1.8, 1.15, |t| {
        bear(t, 0x5d3a22, false)
    });
    put(m, V(20.6, -30.), 0.03, 0.4, 0.65, |t| {
        bear(t, 0x8a5a34, false)
    });
    put(m, V(16.4, -34.6), 2.8, 1.2, 1.05, |t| {
        bear(t, 0x31292a, false)
    });
    for i in 0..13 {
        rock(
            m,
            V(11. + i as f32 * 2., -28.5),
            0.,
            V(1.05, 0.4),
            0.75,
            0.05,
            i as f32,
        );
    }
    board(m, V(15.6, -28.), 1.75, "BEAR MOUNTAIN", 0.11, 0x35563a);
    for (x, z, h) in [
        (10.4, -41., 6.),
        (12., -44., 7.4),
        (17., -46., 8.),
        (31., -45., 8.4),
        (36.6, -42., 7.),
        (38., -34., 5.6),
        (35.8, -31.4, 4.),
        (11., -34.4, 4.),
    ] {
        pine(m, V(x, z), h);
    }

    // Toyota Elephant Passage: yards, bathing pool, crossing and pavilion.
    disc(m, V(-23., -35.), 0.018, V(14., 7.6), SAND, 40);
    disc(m, V(-15.6, -32.4), 0.028, V(4.7, 2.7), 0xa9835f, 40);
    disc(m, V(-15.6, -32.4), 0.038, V(4.3, 2.3), SHALLOW, 40);
    disc(m, V(-15.6, -32.4), 0.044, V(3.85, 1.90), POND, 40);
    pavilion(m, V(-17., -40.6));
    for x in [-34., -25.6] {
        rock(m, V(x, -36.), 0., V(1.7, 1.8), 3., 0.1, x * 0.1 + 4.);
    }
    m.bx([-29.8, 2.85, -36.], [8., 0.4, 2.8], 0x8a6a4c);
    for s in [-1., 1.] {
        rail_high(
            m,
            V(-34.4, -36. + 1.35 * s),
            V(-25.2, -36. + 1.35 * s),
            3.05,
        );
    }
    for i in 0..5 {
        let q = V(-32.4 + i as f32 * 1.3, -34.7);
        for j in 0..3 {
            let a = pt(q + V(j as f32 * 0.35, 0.), 2.7);
            rod(
                m,
                a,
                plus(a, [0.1, -0.5 - 0.2 * j as f32, 0.1]),
                0.09,
                0.02,
                0x629740,
                5,
            );
        }
    }
    put(m, V(-30.2, -36.), 3.05, 0.05, 0.92, |t| {
        elephant(t, GREY, true)
    });
    put(m, V(-21.4, -33.4), 0.03, 2.75, 1.2, |t| {
        elephant(t, GREY, false)
    });
    put(m, V(-14.4, -32.6), -0.4, 2.5, 1.05, |t| {
        elephant(t, 0x85858f, false)
    });
    put(m, V(-22.8, -30.4), 0.03, 2.5, 0.55, |t| {
        elephant(t, 0xa0a0a6, true)
    });
    put(m, V(-29.6, -31.6), 0.03, 0.7, 1.15, rhino);
    for i in 0..9 {
        // Tall steel-post fence, as thin as the real one.
        let x = -9.6 - i as f32 * 3.2;
        rod(m, [x, 0., -28.4], [x, 2., -28.4], 0.11, 0.1, 0x5a4636, 7);
    }
    for y in [0.5, 1., 1.5, 1.9] {
        rod(
            m,
            [-9.6, y, -28.4],
            [-35.2, y, -28.4],
            0.03,
            0.03,
            0x91959c,
            4,
        );
    }
    board(m, V(-20., -28.), 2.7, "ELEPHANT PASSAGE", 0.12, 0x7a3b1e);
    for (x, z) in [
        (-10.6, -36.),
        (-24.6, -41.),
        (-33., -41.4),
        (-36.6, -33.),
        (-11., -43.),
    ] {
        palm(m, V(x, z), 5.2 + (x * 1.7).sin());
    }
    for i in 0..13 {
        let q = V(i as f32 * 8. - 48., -47. + 1.4 * (i as f32 * 2.).sin());
        models::tree(m, q, 2. + 0.3 * (i as f32 * 1.3).sin());
    }
}
pub(super) fn rail_high(m: &mut Mesh, a: V, b: V, y: f32) {
    for i in 0..=6 {
        let q = a + (b - a) * (i as f32 / 6.);
        rod(m, pt(q, y), pt(q, y + 0.7), 0.07, 0.06, TIMBER, 6);
    }
    for h in [0.35, 0.68] {
        rod(m, pt(a, y + h), pt(b, y + h), 0.05, 0.05, 0xbb8851, 5);
    }
}
pub(super) fn pavilion(m: &mut Mesh, p: V) {
    // Elephant house: deep tiled roofs in three lifts over timber screens.
    m.bx(pt(p, 1.7), [11., 3.4, 5.], 0xd9a05c);
    for i in 0..9 {
        let q = p + V(i as f32 * 1.35 - 5.4, 2.55);
        rod(m, pt(q, 0.), pt(q, 3.5), 0.16, 0.14, 0x8e3b24, 8);
    }
    for i in 0..4 {
        let q = p + V(i as f32 * 2.7 - 4.05, 2.5);
        m.bx(pt(q, 1.4), [2., 2.6, 0.12], 0x3a2a20);
        for j in 0..5 {
            m.bx(
                pt(q + V(j as f32 * 0.4 - 0.8, 0.08), 1.4),
                [0.1, 2.6, 0.1],
                0xbb8851,
            );
        }
    }
    for (y, w, d) in [(3.4, 13.4, 7.4), (4.9, 9.4, 5.), (6.2, 5.6, 3.)] {
        hip(m, p, y, V(w * 0.5, d * 0.5), 1.25);
        m.bx(pt(p, y + 1.3), [w * 0.58, 0.8, d * 0.5], 0xe8c98c);
    }
    rod(m, pt(p, 7.4), pt(p, 8.9), 0.16, 0.02, 0xffb52e, 8);
}
/// Hipped roof with flared eaves and tile courses.
pub(super) fn hip(m: &mut Mesh, p: V, y: f32, r: V, h: f32) {
    let ring = |u: f32| {
        let k = 1. - 0.5 * u;
        let y = y + h * u.powf(1.4);
        [V(-1., -1.), V(1., -1.), V(1., 1.), V(-1., 1.)]
            .map(|c| pt(p + V(c.0 * r.0, c.1 * r.1) * k, y))
    };
    for i in 0..6 {
        let (a, b) = (ring(i as f32 / 6.), ring((i + 1) as f32 / 6. + 0.03));
        for j in 0..4 {
            let n = (j + 1) % 4;
            m.quad([a[j], a[n], b[n], b[j]], [0x2f7a5c, 0x3b8c69][i % 2], 1.);
        }
    }
    let e = ring(0.);
    for j in 0..4 {
        rod(m, e[j], e[(j + 1) % 4], 0.12, 0.12, 0xffb52e, 6);
    }
    m.quad(ring(1.), 0x2f7a5c, 1.);
}
pub(super) fn palm(m: &mut Mesh, q: V, h: f32) {
    m.rigid(pt(q, 0.), |m| {
        let top = pt(q + V(0.5, 0.2), h);
        rod(m, pt(q, 0.), top, 0.2, 0.13, 0x9a7650, 7);
        for i in 0..9 {
            let v = V(1., 0.).rot(i as f32 * TAU / 9.);
            let w = V(-v.1, v.0) * 0.28;
            let c = V(top[0], top[2]);
            let k = [0x558b44, 0x81b457][i % 2];
            let (a, b) = (c + v * 1.1, c + v * 2.2);
            m.quad(
                [
                    pt(c, h),
                    pt(a + w, h + 0.35),
                    pt(b, h - 0.7),
                    pt(a - w, h + 0.35),
                ],
                k,
                1.,
            );
        }
    });
}
pub(super) fn acacia(m: &mut Mesh, q: V, h: f32) {
    m.rigid(pt(q, 0.), |m| {
        rod(m, pt(q, 0.), pt(q, h * 0.55), 0.24, 0.17, TIMBER, 7);
        for i in 0..4 {
            let v = V(h * 0.24, 0.).rot(i as f32 * 1.57 + q.0);
            rod(
                m,
                pt(q, h * 0.5),
                pt(q + v, h * 0.84),
                0.14,
                0.07,
                TIMBER,
                6,
            );
            toy(m, q + v, h * 0.88, 0., 1.).ball(
                [0.; 3],
                [h * 0.27, 0.32, h * 0.24],
                [0x558b44, 0x629740][i % 2],
            );
        }
    });
}
fn sides(m: &mut Mesh) {
    // East: giraffes and zebras on the savanna, facing the field.
    disc(m, V(47., -6.), 0.018, V(7.6, 17.), 0xd8bd74, 40);
    for (x, z, a, s, g) in [
        (42., -14., 2.6, 1.1, 0.),
        (44.6, -8., 3.5, 1.2, 0.3),
        (43.4, 1.6, 2.9, 0.8, 0.),
        (48., -2., 2.3, 1.15, 0.),
    ] {
        put(m, V(x, z), 0.03, a, s, |t| giraffe(t, g));
    }
    for (x, z, a) in [
        (41.6, -4.2, 2.2),
        (42.8, 6.2, 3.6),
        (45.6, 5., 2.7),
        (42., -19., 3.),
    ] {
        put(m, V(x, z), 0.03, a, 1., zebra);
    }
    for (x, z, h) in [
        (47., -13., 5.6),
        (46.6, 9., 5.2),
        (50., 3., 6.4),
        (49., -20., 5.),
    ] {
        acacia(m, V(x, z), h);
    }
    tufts(m, V(45., -4.), 0.02, 8., 46, 0.);
    for (x, z, s) in [(41., 0., 1.), (48., -8., 1.6), (43., 12., 1.2)] {
        rock(m, V(x, z), 0., V(s, s * 0.8), s * 0.8, 0.16, x);
    }
    // Feeding platform with leafy branches.
    m.bx([40.9, 1.1, -10.6], [2.2, 0.2, 3.], 0xbb8851);
    for (x, z) in [(40., -12.), (40., -9.2), (41.8, -12.), (41.8, -9.2)] {
        rod(m, [x, 0., z], [x, 2., z], 0.1, 0.1, TIMBER, 6);
    }
    for z in [18_f32, 24., 31.] {
        models::tree(m, V(44. + (z * 1.3).sin() * 2., z), 1.9);
    }

    // Groves in the corners.
    for i in 0..34 {
        let u = i as f32;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let z = if i % 4 < 2 {
            19. + (u * 0.77).fract() * 24.
        } else {
            -21. - (u * 0.77).fract() * 22.
        };
        let q = V(side * (40. + (u * 0.618).fract() * 9.), z);
        if (q - V(43.4, 21.)).len() < 7. {
            continue;
        }
        match i % 3 {
            0 => pine(m, q, 3.4 + (u * 0.37).fract() * 2.6),
            1 => shrub(m, q, 0., 2.6, PARTY[i % 6]),
            _ => models::tree(m, q, 1.2 + (u * 0.29).fract() * 0.8),
        }
    }
    // Camels rest by the south-east lawn.
    disc(m, V(43.4, 21.), 0.018, V(4.6, 5.), SAND, 40);
    for (x, z, a, s) in [(42.2, 19.4, 2.4, 1.), (43.8, 23., 3., 0.85)] {
        put(m, V(x, z), 0.03, a, s, camel);
    }

    // West: the flamingo pond, low enough to look across.
    disc(m, V(-44., 0.), 0.018, V(6., 16.), 0xc9b083, 40);
    disc(m, V(-44., 0.), 0.028, V(5.4, 15.2), SHALLOW, 40);
    disc(m, V(-44., 0.), 0.034, V(4.95, 14.80), POND, 40);
    disc(m, V(-44.6, -3.), 0.046, V(1.9, 4.), 0x81b457, 40);
    for i in 0..17 {
        let u = i as f32;
        let q = V(-42.6 + 2.1 * (u * 2.3).sin(), -12.4 + u * 1.5);
        put(m, q, 0.03, u * 2.1, 1.05 + 0.15 * (u * 1.7).sin(), |t| {
            flamingo(t, i % 3 == 1)
        });
    }
    for i in 0..26 {
        let v = V(1., 0.).rot(i as f32 * TAU / 26.);
        let q = V(-44. + v.0 * 5.8, v.1 * 15.7);
        if i % 2 == 0 {
            rock(m, q, 0., V(0.5, 0.45), 0.34, 0.15, i as f32);
        } else {
            for j in 0..6 {
                let w = V(0.3, 0.).rot(j as f32 * 1.1);
                let top = pt(q + w * 1.5, 1.1 + 0.2 * (j as f32).sin());
                rod(m, pt(q + w, 0.), top, 0.04, 0.02, 0x629740, 4);
                rod(m, top, plus(top, [0., 0.25, 0.]), 0.06, 0.06, 0x6a4326, 5);
            }
        }
    }
    for z in [-24_f32, -30., 19., 25., 32., 39.] {
        models::tree(m, V(-44. + (z * 0.9).sin() * 2.4, z), 1.7);
    }
}
fn south(m: &mut Mesh) {
    // West half: the sea lion lagoon. Its boards face the viewer.
    disc(m, V(-20., 34.), 0.018, V(13., 5.8), 0xe3ddcf, 40);
    disc(m, V(-20., 34.), 0.028, V(12., 5.), SHALLOW, 40);
    disc(m, V(-20., 34.), 0.034, V(11.55, 4.60), POND, 40);
    for (x, z, w, d, h) in [
        (-22., 33., 3., 1.8, 1.2),
        (-19.6, 34.2, 1.8, 1.4, 0.7),
        (-13., 35., 1.6, 1.1, 0.8),
        (-28.4, 35.4, 1.9, 1.2, 0.9),
    ] {
        rock(m, V(x, z), 0., V(w, d), h, 0.14, x);
    }
    for (x, z, y, a, k) in [
        (-23., 33., 1.2, 1.2, 0x5c4a3e),
        (-20.9, 32.8, 1.2, 2.4, 0x7a6350),
        (-19.4, 34.4, 0.7, 0.8, 0x4a3c34),
        (-13., 35., 0.8, 2., 0x5c4a3e),
        (-28.4, 35.4, 0.9, 0.5, 0x7a6350),
    ] {
        put(m, V(x, z), y, a, 1.1, |t| seal(t, k));
    }
    for (x, z) in [(-25.6, 31.2), (-16., 31.4)] {
        let mut t = toy(m, V(x, z), 0.02, 0.4, 1.);
        t.ball([0.; 3], [0.7, 0.2, 0.24], 0x5c4a3e);
    }
    // East half: the great mesh tents of Primate Panorama.
    disc(m, V(20., 35.), 0.018, V(14., 6.6), 0x629740, 40);
    for (x, z, r, h) in [(12.6, 34.6, 5.6, 5.), (24., 35.4, 6.8, 6.)] {
        tent(m, V(x, z), r, h);
    }
    for (x, z, a, s) in [
        (11.2, 32.8, 2.3, 1.1),
        (14.2, 34.4, 2.9, 0.9),
        (22., 33., 2.1, 1.25),
        (26., 34.6, 2.4, 1.05),
        (24.4, 31.9, 1.7, 0.6),
    ] {
        put(m, V(x, z), 0.03, a, s, gorilla);
    }
    for (x, z) in [(10., 36.), (20., 36.6), (27.6, 32.6)] {
        climber(m, x, z);
    }
    // Peacocks have the lawn between them.
    for (x, z, a) in [
        (-2.4, 28.8, 1.2),
        (3.2, 30.6, 2.),
        (-34., 28.6, 0.9),
        (34.4, 29.4, 1.7),
    ] {
        put(m, V(x, z), 0.02, a, 1.25, peacock);
    }
    disc(m, V(0.4, 34.), 0.02, V(3.6, 3.), CURB, 40);
    disc(m, V(0.4, 34.), 0.03, V(3.4, 2.8), 0x5a4030, 40);
    for i in 0..46 {
        // Bands of color around the tree.
        let r = [3., 2.3, 1.6][i % 3];
        let v = V(r, 0.).rot(i as f32 * TAU / 46. * 3.);
        shrub(
            m,
            V(0.4 + v.0, 34. + v.1 * 0.82),
            0.,
            1.2,
            [0xffb52e, 0xff5a4a, 0xf47fa4][i % 3],
        );
    }
    // Picnic rugs on the lawn.
    for (x, z, a, k) in [
        (-4.6, 32., 0.3, 0xd9362b),
        (5.4, 38., 1., 0x2f7fb8),
        (-3.8, 38.6, 0.7, 0xe8903a),
    ] {
        rug(m, V(x, z), a, k);
    }
    models::tree(m, V(0.4, 34.), 1.5);
    for i in 0..13 {
        let q = V(i as f32 * 8. - 48., 44.6 + 1.2 * (i as f32 * 2.3).sin());
        models::tree(m, q, 1.5);
    }
}
pub(super) fn rug(m: &mut Mesh, q: V, a: f32, k: u32) {
    let V(x, z) = q;
    let f = V(1., 0.).rot(a);
    m.rigid([x, 0., z], |m| {
        m.oriented([x, 0.03, z], [2.2, 0.04, 1.7], k, f);
        for i in -2..=2 {
            m.oriented(
                pt(V(x, z) + f * (i as f32 * 0.42), 0.055),
                [0.14, 0.02, 1.7],
                IVORY,
                f,
            );
        }
        m.oriented(pt(V(x, z) + f * 0.6, 0.22), [0.5, 0.34, 0.36], 0xbb8851, f);
    });
}
pub(super) fn climber(m: &mut Mesh, x: f32, z: f32) {
    m.rigid([x, 0., z], |m| {
        for (dx, dz) in [(-1., 0.), (1., 0.4)] {
            rod(
                m,
                [x + dx, 0., z + dz],
                [x + dx, 2.4, z + dz],
                0.13,
                0.1,
                TIMBER,
                7,
            );
        }
        rod(
            m,
            [x - 1.3, 2.3, z],
            [x + 1.4, 2.4, z + 0.4],
            0.09,
            0.09,
            0xbb8851,
            6,
        );
        rod(
            m,
            [x, 2.3, z + 0.2],
            [x, 0.9, z + 0.2],
            0.03,
            0.03,
            0xd8b86a,
            4,
        );
    });
}
pub(super) fn tent(m: &mut Mesh, p: V, r: f32, h: f32) {
    // Cable net slung from a mast, light enough to see through.
    let n = 14;
    rod(m, pt(p, 0.), pt(p, h), 0.13, 0.1, 0x91959c, 8);
    let at = |i: usize, u: f32| {
        let v = V(r, 0.).rot(i as f32 * TAU / n as f32);
        pt(p + v * u, 1.1 + (h - 1.1) * (1. - u).powf(1.7))
    };
    for i in 0..n {
        rod(
            m,
            pt(p + V(r, 0.).rot(i as f32 * TAU / n as f32), 0.),
            at(i, 1.),
            0.07,
            0.06,
            0x91959c,
            5,
        );
        for j in 0..6 {
            let (a, b) = (j as f32 / 6., (j + 1) as f32 / 6.);
            rod(m, at(i, a), at(i, b), 0.022, 0.022, 0x6d7a72, 3);
            rod(m, at(i, b), at(i + 1, b), 0.018, 0.018, 0x6d7a72, 3);
        }
    }
}

/// Whatever turns, rolls or sways.
fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    carousel(m, t * 0.35);
    train(m, t * 0.02 + 0.13, LOOP);
    for (q, turn, s, k, phase) in [
        (V(-21.4, -33.4), 2.75, 1.2, GREY, 0.),
        (V(-14.4, -32.6), 2.5, 1.05, 0x85858f, 2.),
    ] {
        let y = if phase > 0. { -0.4 } else { 0.03 };
        put(m, q, y, turn, s, |e| {
            e.n = 5;
            nose(e, k, (t * 1.1 + phase).sin());
        });
    }
}
pub(super) fn carousel(m: &mut Mesh, a: f32) {
    let n = 24;
    let (r, y) = (4., 2.74);
    for i in 0..n {
        let p = |j: usize, r: f32, y: f32| pt(V(r, 0.).rot(a + TAU * j as f32 / n as f32), y);
        let k = [0xe8503a, IVORY, 0x1f9aa8, IVORY][i % 4];
        m.quad(
            [
                p(i, r, y),
                p(i + 1, r, y),
                p(i + 1, 1.2, 3.3),
                p(i, 1.2, 3.3),
            ],
            k,
            1.,
        );
        m.tri(
            p(i, 1.2, 3.3),
            p(i + 1, 1.2, 3.3),
            [0., 3.75, 0.],
            0xffb52e,
            1.,
        );
        // Scalloped valance.
        let k = if i % 2 == 0 { 0xffb52e } else { 0xb5482f };
        m.quad(
            [
                p(i, r, y),
                p(i + 1, r, y),
                p(i + 1, r, y - 0.2),
                p(i, r, y - 0.2),
            ],
            k,
            1.,
        );
        let mid = pt(
            V(r, 0.).rot(a + TAU * (i as f32 + 0.5) / n as f32),
            y - 0.42,
        );
        m.tri(p(i, r, y - 0.2), p(i + 1, r, y - 0.2), mid, k, 1.);
    }
    // Hide, trim, neck length and mane of each mount.
    let herd = [
        (0xf2cb82, 0xa05c28, 0.34),
        (0xf6f2e6, INK, 0.26),
        (TAWNY, 0x8f4a1e, 0.2),
        (0x8a5a3a, IVORY, 0.28),
        (0xff7d95, 0xffffff, 0.32),
        (GREY, 0xe8903a, 0.12),
        (0xf39a2c, INK, 0.2),
        (0xe9eef2, 0x1f9aa8, 0.2),
    ];
    for (i, (k, trim, neck)) in herd.into_iter().enumerate() {
        let u = a + TAU * i as f32 / 8.;
        let q = V(3.62, 0.).rot(u);
        rod(m, pt(q, 0.3), pt(q, 2.8), 0.035, 0.035, GOLD, 3);
        let lift = 0.42 + 0.16 * (a * 5. + i as f32 * 2.4).sin();
        // Scaled about the saddle, so that no head goes through the canopy.
        m.rigid(pt(q, 0.6), |m| {
            let mut t = toy(m, q, lift, u + PI * 0.5, 0.92);
            t.n = 5;
            t.limb([-0.5, 0.75, 0.], [0.48, 0.8, 0.], 0.27, 0.25, k);
            t.limb([0.36, 0.85, 0.], [0.62, 1.1 + neck, 0.], 0.2, 0.13, k);
            t.limb(
                [0.52, 1.12 + neck, 0.],
                [0.95, 1. + neck, 0.],
                0.17,
                0.09,
                k,
            );
            t.limb([0.26, 0.95, 0.], [0.5, 1.2 + neck, 0.], 0.09, 0.09, trim);
            t.limb(
                [-0.14, 0.78, 0.],
                [0.16, 0.78, 0.],
                0.31,
                0.31,
                PARTY[i % 6],
            );
            t.n = 3;
            for (x, d) in [(-0.4, -0.25), (0.4, 0.3)] {
                for z in [-0.15, 0.15] {
                    t.limb([x, 0.65, z], [x + d, 0.1, z], 0.1, 0.06, k);
                }
            }
        });
    }
}
pub(super) fn train(m: &mut Mesh, u: f32, half: V) {
    let lap = 4. * (half.0 + half.1) + TAU * 5.2;
    for i in 0..5 {
        let (q, f) = track(u - i as f32 * 3.1 / lap, half);
        if i > 0 {
            // Drawbars reach the carriage ahead.
            let (ahead, _) = track(u - (i as f32 - 1.) * 3.1 / lap, half);
            rod(m, pt(q, 0.4), pt(ahead, 0.4), 0.05, 0.05, INK, 3);
        }
        m.rigid(pt(q, 0.), |m| {
            let side = V(-f.1, f.0);
            let mut b = |x: f32, y: f32, z: f32, size: Pt, k: u32| {
                m.oriented(pt(q + f * x + side * z, y), size, k, f)
            };
            if i > 0 {
                let k = [0xe8503a, 0xffb52e, 0x1f9aa8, 0x7cb342][i - 1];
                b(0., 0.38, 0., [2.7, 0.2, 1.2], INK);
                b(0., 0.72, 0., [2.6, 0.5, 1.3], k);
                b(0., 1.95, 0., [2.8, 0.1, 1.5], IVORY);
                for x in [-1.2, 1.2] {
                    for z in [-0.58, 0.58] {
                        b(x, 1.4, z, [0.07, 1.1, 0.07], GOLD);
                    }
                }
                for x in [-0.7, 0.3] {
                    b(x, 1.12, 0., [0.14, 0.5, 1.1], TIMBER);
                }
                return;
            }
            b(0., 0.42, 0., [2.8, 0.24, 1.1], INK);
            b(-0.85, 1.1, 0., [0.95, 1.2, 1.25], 0xb3261e);
            b(-0.85, 1.78, 0., [1.2, 0.12, 1.5], INK);
            b(1.5, 0.3, 0., [0.3, 0.3, 1.2], GOLD);
            let at = |x: f32, y: f32| pt(q + f * x, y);
            rod(m, at(-0.4, 0.95), at(1.25, 0.95), 0.42, 0.42, 0x1f6b4f, 9);
            rod(m, at(1.25, 0.95), at(1.32, 0.95), 0.3, 0.28, GOLD, 8);
            rod(m, at(0.95, 1.3), at(0.95, 1.95), 0.13, 0.24, INK, 7);
            rod(m, at(0.35, 1.3), at(0.35, 1.58), 0.17, 0.1, GOLD, 7);
            for x in [-0.8, 0., 0.8] {
                for s in [-1., 1.] {
                    let c = q + f * x + side * (0.56 * s);
                    rod(
                        m,
                        pt(c, 0.36),
                        pt(c + side * (0.1 * s), 0.36),
                        0.3,
                        0.3,
                        0xb3261e,
                        7,
                    );
                }
            }
            // Three soft puffs drift back from the funnel.
            for j in 0..3 {
                let v = (u * 90. + j as f32 / 3.).fract();
                let mut puff = toy(
                    m,
                    q + f * (0.95 - v * 2.4),
                    2.1 + v * 1.3,
                    0.,
                    0.14 + 0.26 * v,
                );
                puff.n = 5;
                puff.ball([0.; 3], [1.; 3], 0xf3f1ec);
            }
        });
    }
}
#[test]
fn zoo_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 1.);
    assert!(
        m.0.len() / 18 <= 2000,
        "{} moving triangles",
        m.0.len() / 18
    );
    m.clear();
    build(&mut m, &Level::Zoo.layout());
    assert!(m.0.len() / 18 < 150_000, "{} triangles", m.0.len() / 18);
    for i in 0..100 {
        let (a, b) = (
            track(i as f32 / 100., LOOP).0,
            track((i + 1) as f32 / 100., LOOP).0,
        );
        assert!((a - b).len() < 3., "the line breaks at {i}");
    }
}
