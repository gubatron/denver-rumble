use super::*;
use std::f32::consts::{PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "Downtown Denver",
    focus: V(-7.5, -20.5),
    reach: 25.,
    ground: 0x5c5450,
    env,
    // The sign, then pools of warmth under the canopy of bulbs.
    signs: &[
        (0., -15., 5., 14., 0xffb45c),
        (-13., -15.5, 5.5, 14., 0xffb668),
        (13., -15.5, 5.5, 14., 0xffb668),
        (-23., -3., 6.5, 13., 0xffb668),
        (23., -3., 6.5, 13., 0xffb668),
        (0., 5., 6.5, 14., 0xffb668),
        (-14., 13., 6.5, 13., 0xffb668),
        (14., 13., 6.5, 13., 0xffb668),
    ],
    build,
    live,
};
/// A clear summer night after a shower. The moon is cool, the bulbs are warm.
fn env() -> Env {
    Env {
        sun: light::toward(-0.62, 1.1, 0.5),
        sun_color: [2.3, 2.15, 2.35],
        sky: [0.40, 0.41, 0.60],
        ground: [0.34, 0.23, 0.15],
        backdrop: [0.008, 0.009, 0.022],
        exposure: 1.08,
        wet: 0.9,
        lamps: 1.9,
        haze: 0.,
        tints: [[0.95, 0.97, 1.10], [1.06, 1.0, 0.93]],
    }
}
pub(super) const IRON: u32 = 0x1c2726;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const CREAM: u32 = 0xf0e2c4;
pub(super) const SAND: u32 = 0xcdb591;
pub(super) const WARM: u32 = 0xffb85e;
pub(super) const LEAVES: u32 = 0x558b44;
/// Front of the Victorian block.
const FRONT: f32 = -20.4;

// ---- Shapes ----
fn less(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mix(a: Pt, b: Pt, t: f32) -> Pt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn cross(a: Pt, b: Pt) -> Pt {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: Pt) -> Pt {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-5);
    a.map(|v| v / l)
}
/// Tapered round bar between any two points, closed at `b`.
pub(super) fn tube(m: &mut Mesh, a: Pt, b: Pt, ra: f32, rb: f32, k: u32, n: usize) {
    let d = norm(less(b, a));
    let u = norm(cross(
        d,
        if d[1].abs() > 0.8 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        },
    ));
    let v = cross(d, u);
    let at = |c: Pt, r: f32, i: usize| {
        let (s, q) = (i as f32 * TAU / n as f32).sin_cos();
        std::array::from_fn(|j| c[j] + (u[j] * q + v[j] * s) * r)
    };
    for i in 0..n {
        m.quad(
            [
                at(a, ra, i),
                at(a, ra, i + 1),
                at(b, rb, i + 1),
                at(b, rb, i),
            ],
            k,
            1.,
        );
        if rb > 0.03 {
            m.tri(b, at(b, rb, i), at(b, rb, i + 1), k, 1.);
        }
    }
}
pub(super) fn ball(m: &mut Mesh, c: Pt, r: f32, k: u32, n: usize) {
    let rows = (n / 2).max(2);
    let at = |i: usize, j: usize| {
        let (a, b) = (i as f32 * TAU / n as f32, j as f32 * PI / rows as f32);
        plus(
            c,
            [a.cos() * b.sin() * r, b.cos() * r, a.sin() * b.sin() * r],
        )
    };
    for i in 0..n {
        for j in 0..rows {
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                k,
                1.,
            );
        }
    }
}
/// A wall seen from its own front: `u` along it, `y` up, `d` out of it.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub o: V,
    pub a: V,
}
impl Face {
    pub fn p(&self, u: f32, y: f32, d: f32) -> Pt {
        pt(self.o + self.a * u + V(-self.a.1, self.a.0) * d, y)
    }
    pub fn bx(&self, m: &mut Mesh, [u, y, d]: Pt, size: Pt, k: u32) {
        m.oriented(self.p(u, y, d), size, k, self.a);
    }
    pub fn pane(&self, m: &mut Mesh, [u, y, d]: Pt, w: f32, h: f32, k: u32, s: f32) {
        let (a, b) = (w / 2., h / 2.);
        let q = [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(x, v)| self.p(u + x, y + v, d));
        m.quad(q, k, s);
    }
    pub fn disc(&self, m: &mut Mesh, [u, y, d]: Pt, r: f32, k: u32) {
        let at = |i: usize| {
            let (s, c) = (i as f32 * TAU / 24.).sin_cos();
            self.p(u + c * r, y + s * r, d)
        };
        for i in 0..24 {
            m.tri(self.p(u, y, d), at(i), at(i + 1), k, 1.);
        }
    }
    /// Clock face with its hands at ten past ten.
    fn clock(&self, m: &mut Mesh, [u, y, d]: Pt, r: f32) {
        self.disc(m, [u, y, d], r * 1.16, IRON);
        self.disc(m, [u, y, d + 0.02], r * 1.07, GOLD);
        m.glow(|m| {
            self.disc(m, [u, y, d + 0.04], r, 0x9c835a);
        });
        for i in 0..12 {
            let (s, c) = (i as f32 * TAU / 12.).sin_cos();
            let w = r * if i % 3 == 0 { 0.17 } else { 0.1 };
            self.pane(
                m,
                [u + c * r * 0.8, y + s * r * 0.8, d + 0.06],
                w,
                w,
                IRON,
                1.,
            );
        }
        for (a, l) in [(150_f32, 0.5), (35., 0.74)] {
            let (s, c) = a.to_radians().sin_cos();
            let (x, z) = (s * r * 0.06, c * r * 0.06);
            let (e, f) = (u + c * r * l, y + s * r * l);
            m.quad(
                [
                    self.p(u - x, y + z, d + 0.08),
                    self.p(u + x, y - z, d + 0.08),
                    self.p(e + x * 0.5, f - z * 0.5, d + 0.08),
                    self.p(e - x * 0.5, f + z * 0.5, d + 0.08),
                ],
                IRON,
                1.,
            );
        }
    }
}

// ---- The Victorian block ----
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Crown {
    Plain,
    /// Pointed gable with a date stone.
    Gable(&'static str),
    /// Slate mansard with dormers, as on Lincoln Hall.
    Mansard,
    /// Four little minarets, as Gallup-Stanbury first had.
    Minarets,
    /// Iron filigree along a heavy cornice, as on the Granite Building.
    Filigree,
}
#[derive(Clone, Copy)]
pub(super) struct House {
    pub u: f32,
    pub w: f32,
    pub floors: &'static [f32],
    pub bays: usize,
    /// Rise of the window heads: 0 is flat, 1 a half circle.
    pub arch: f32,
    pub wall: u32,
    pub trim: u32,
    pub shop: u32,
    pub awning: u32,
    pub crown: Crown,
    /// Rough stone courses instead of plain piers.
    pub cut: bool,
}
/// Flat wall with an arched hole: the part above the curve, its soffit and a hood.
fn arched(m: &mut Mesh, f: &Face, u: f32, y: f32, top: f32, r: f32, rise: f32, h: &House) {
    let at = |j: usize, k: f32| {
        let (s, c) = (PI - j as f32 * PI / 8.).sin_cos();
        (u + c * r * k, y + s * r * rise * k)
    };
    for j in 0..8 {
        let (a, b) = (at(j, 1.), at(j + 1, 1.));
        m.quad(
            [
                f.p(a.0, a.1, 0.),
                f.p(b.0, b.1, 0.),
                f.p(b.0, top, 0.),
                f.p(a.0, top, 0.),
            ],
            h.wall,
            1.,
        );
        m.quad(
            [
                f.p(a.0, a.1, 0.),
                f.p(b.0, b.1, 0.),
                f.p(b.0, b.1, -0.4),
                f.p(a.0, a.1, -0.4),
            ],
            h.trim,
            0.8,
        );
        let (c, d) = (at(j, 1.24), at(j + 1, 1.24));
        m.quad(
            [
                f.p(a.0, a.1, 0.1),
                f.p(b.0, b.1, 0.1),
                f.p(d.0, d.1, 0.1),
                f.p(c.0, c.1, 0.1),
            ],
            h.trim,
            1.,
        );
        m.quad(
            [
                f.p(c.0, c.1, 0.1),
                f.p(d.0, d.1, 0.1),
                f.p(d.0, d.1, 0.),
                f.p(c.0, c.1, 0.),
            ],
            h.trim,
            0.9,
        );
    }
    f.bx(m, [u, y + r * rise * 1.12, 0.1], [0.2, 0.36, 0.2], h.trim);
}
fn upper(m: &mut Mesh, f: &Face, h: &House, y0: f32, tall: f32) {
    let bay = h.w / h.bays as f32;
    let ww = bay * 0.56;
    let (sill, head) = (y0 + 0.62, y0 + tall - 0.42);
    let spring = head - ww * 0.5 * h.arch;
    f.bx(m, [h.u, y0 + 0.31, -0.23], [h.w, 0.62, 0.42], h.wall);
    f.bx(m, [h.u, y0 + tall - 0.21, -0.23], [h.w, 0.42, 0.42], h.wall);
    f.bx(m, [h.u, y0 + 0.06, 0.03], [h.w, 0.14, 0.14], h.trim);
    for i in 0..=h.bays {
        let edge = i == 0 || i == h.bays;
        let w = (bay - ww) * if edge { 0.5 } else { 1. };
        let u = h.u - h.w / 2.
            + i as f32 * bay
            + if i == 0 {
                w / 2.
            } else if edge {
                -w / 2.
            } else {
                0.
            };
        if h.cut {
            let n = (tall / 0.68) as usize;
            for j in 0..n {
                let t = tall / n as f32;
                let out = if j % 2 == 0 { 0.05 } else { 0. };
                let k = [0xa79a92, 0x978a86, 0xb3a59a][(i * 5 + j * 3) % 3];
                f.bx(
                    m,
                    [u, y0 + (j as f32 + 0.5) * t, out - 0.18],
                    [w + out, t - 0.03, 0.5],
                    k,
                );
            }
        } else {
            f.bx(m, [u, y0 + tall / 2., -0.2], [w, tall, 0.44], h.wall);
            f.bx(m, [u, spring, 0.05], [w + 0.06, 0.14, 0.14], h.trim);
        }
    }
    for i in 0..h.bays {
        let u = h.u - h.w / 2. + (i as f32 + 0.5) * bay;
        let mid = (sill + head) / 2.;
        f.pane(m, [u, mid, -0.36], ww, head - sill, GLASS, 1.);
        // Sashes, a lace blind and the sill.
        f.bx(m, [u, mid, -0.3], [0.07, head - sill, 0.08], CREAM);
        f.bx(
            m,
            [u, sill + (spring - sill) * 0.52, -0.28],
            [ww, 0.09, 0.1],
            CREAM,
        );
        for s in [-1., 1.] {
            f.bx(
                m,
                [u + s * (ww / 2. - 0.04), mid, -0.27],
                [0.08, head - sill, 0.1],
                CREAM,
            );
        }
        f.bx(m, [u, sill, 0.04], [ww + 0.2, 0.12, 0.16], h.trim);
        if h.arch > 0. {
            arched(m, f, u, spring, head, ww / 2., h.arch, h);
        } else {
            f.bx(m, [u, head + 0.1, 0.06], [ww + 0.3, 0.26, 0.2], h.trim);
            f.bx(m, [u, head + 0.26, 0.12], [ww + 0.36, 0.08, 0.2], h.trim);
        }
    }
}
fn shopfront(m: &mut Mesh, f: &Face, h: &House) {
    let tall = h.floors[0];
    let n = (h.w / 2.1).round().max(3.) as usize;
    let bay = h.w / n as f32;
    let glass = tall - 1.35;
    for i in 0..=n {
        let u = h.u - h.w / 2. + (i as f32 * bay).clamp(0.16, h.w - 0.16);
        f.bx(m, [u, tall / 2., -0.1], [0.3, tall, 0.4], h.shop);
        for (y, w) in [(0.2, 0.46), (glass + 0.42, 0.42)] {
            f.bx(m, [u, y, 0.], [w, 0.26, 0.42], h.trim);
        }
    }
    for i in 0..n {
        let u = h.u - h.w / 2. + (i as f32 + 0.5) * bay;
        let door = i == n / 2;
        // Lit rooms: brightest at the ceiling lamps, with goods in the window.
        for (j, s) in [0.30, 0.42, 0.62, 0.9].into_iter().enumerate() {
            let t = glass / 4.;
            m.glow(|m| {
                f.pane(
                    m,
                    [u, 0.45 + (j as f32 + 0.5) * t, -0.36],
                    bay,
                    t,
                    if i % 3 == 1 { 0xffc37a } else { 0xff9d4a },
                    s,
                )
            });
        }
        if door {
            f.bx(
                m,
                [u, glass * 0.46, -0.24],
                [bay * 0.62, glass * 0.92, 0.12],
                h.shop,
            );
            f.pane(
                m,
                [u, glass * 0.55, -0.16],
                bay * 0.4,
                glass * 0.56,
                GLASS,
                1.,
            );
            f.bx(
                m,
                [u + bay * 0.24, glass * 0.45, -0.12],
                [0.06, 0.4, 0.08],
                GOLD,
            );
            f.bx(m, [u, 0.06, 0.2], [bay * 0.8, 0.12, 0.5], SAND);
        } else {
            f.bx(m, [u, 0.3, -0.12], [bay - 0.2, 0.6, 0.26], h.shop);
            f.bx(m, [u, 0.3, 0.03], [bay - 0.6, 0.32, 0.06], h.trim);
            for j in 0..4 {
                let v = u + (j as f32 - 1.5) * bay * 0.2;
                let t = 0.35 + 0.5 * ((v * 7.).sin() * 0.5 + 0.5);
                let k = [0x7c2f33, 0x2f5a5c, 0xc79a4a, 0x4a3450][(i + j) % 4];
                f.bx(m, [v, 0.6 + t / 2., -0.28], [0.26, t, 0.1], k);
            }
            f.bx(
                m,
                [u, 0.6 + glass * 0.36, -0.2],
                [0.06, glass * 0.8, 0.09],
                h.shop,
            );
        }
        f.bx(m, [u, glass + 0.02, -0.16], [bay, 0.12, 0.16], h.shop);
        // Awnings over the outer bays, striped and with a scalloped edge.
        if h.awning != 0 && !door {
            for j in 0..6 {
                let v = u + (j as f32 - 2.5) * bay * 0.155;
                let w = bay * 0.0775;
                let k = if j % 2 == 0 { h.awning } else { CREAM };
                let (y, z) = (glass + 0.36, glass - 0.12);
                m.quad(
                    [
                        f.p(v - w, z, 0.85),
                        f.p(v + w, z, 0.85),
                        f.p(v + w, y, 0.05),
                        f.p(v - w, y, 0.05),
                    ],
                    k,
                    1.,
                );
                m.quad(
                    [
                        f.p(v - w, z - 0.22, 0.85),
                        f.p(v + w, z - 0.22, 0.85),
                        f.p(v + w, z, 0.85),
                        f.p(v - w, z, 0.85),
                    ],
                    k,
                    0.85,
                );
            }
        }
    }
    f.bx(m, [h.u, tall - 0.5, -0.05], [h.w, 0.66, 0.5], h.shop);
    f.bx(
        m,
        [h.u, tall - 0.12, 0.12],
        [h.w + 0.04, 0.16, 0.44],
        h.trim,
    );
    f.bx(m, [h.u, tall - 0.86, 0.06], [h.w, 0.1, 0.5], h.trim);
}
fn cornice(m: &mut Mesh, f: &Face, h: &House, y: f32) {
    let w = h.w;
    f.bx(m, [h.u, y - 0.34, 0.02], [w, 0.5, 0.3], h.trim);
    f.bx(m, [h.u, y + 0.1, 0.18], [w + 0.06, 0.16, 0.56], h.trim);
    f.bx(m, [h.u, y + 0.28, 0.24], [w + 0.1, 0.18, 0.76], h.shop);
    f.bx(m, [h.u, y + 0.41, 0.2], [w + 0.14, 0.09, 0.9], h.trim);
    let n = (w / 0.5) as usize;
    for i in 0..n {
        let u = h.u - w / 2. + (i as f32 + 0.5) * w / n as f32;
        f.bx(m, [u, y - 0.06, 0.24], [0.1, 0.17, 0.26], h.trim);
    }
    for i in 0..=h.bays * 2 {
        let u = h.u - w / 2. + (i as f32 * w / (h.bays * 2) as f32).clamp(0.12, w - 0.12);
        f.bx(m, [u, y - 0.16, 0.28], [0.1, 0.36, 0.36], h.shop);
        f.bx(m, [u, y - 0.44, 0.22], [0.1, 0.34, 0.24], h.shop);
    }
}
fn crown(m: &mut Mesh, f: &Face, h: &House, y: f32) {
    let w = h.w;
    match h.crown {
        Crown::Plain => {
            f.bx(m, [h.u, y + 0.62, -0.1], [w * 0.4, 0.5, 0.3], h.trim);
            f.bx(m, [h.u, y + 0.9, -0.06], [w * 0.44, 0.12, 0.44], h.shop);
        }
        Crown::Gable(date) => {
            let (a, top) = (w * 0.27, y + 2.1);
            for (d, k, s) in [(0.36, h.shop, 1.), (0.42, h.trim, 0.78)] {
                m.tri(
                    f.p(h.u - a * s, y + 0.5, d),
                    f.p(h.u + a * s, y + 0.5, d),
                    f.p(h.u, y + 0.5 + (top - y - 0.5) * s, d),
                    k,
                    1.,
                );
            }
            for s in [-1., 1.] {
                let (p, q) = (
                    f.p(h.u + s * a * 1.08, y + 0.5, 0.),
                    f.p(h.u, top + 0.1, 0.),
                );
                tube(m, p, q, 0.13, 0.13, h.trim, 4);
                m.quad(
                    [
                        f.p(h.u + s * a, y + 0.5, 0.36),
                        f.p(h.u, top, 0.36),
                        f.p(h.u, top, -0.9),
                        f.p(h.u + s * a, y + 0.5, -0.9),
                    ],
                    h.trim,
                    0.9,
                );
            }
            denver::lettering(m, f.p(h.u, y + 0.92, 0.46), f.a, date, 0.062, 0x6a3a1c);
            tube(
                m,
                f.p(h.u, top, 0.1),
                f.p(h.u, top + 0.9, 0.1),
                0.09,
                0.02,
                GOLD,
                6,
            );
        }
        Crown::Mansard => {
            for j in 0..7 {
                let g = |j: usize| {
                    let t = j as f32 / 7.;
                    (y + 0.48 + 2.5 * t, 0.1 - 1.25 * t.powf(0.7))
                };
                let (a, b) = (g(j), g(j + 1));
                let e = w / 2.;
                m.quad(
                    [
                        f.p(h.u - e, a.0, a.1),
                        f.p(h.u + e, a.0, a.1),
                        f.p(h.u + e, b.0, b.1),
                        f.p(h.u - e, b.0, b.1),
                    ],
                    if j % 3 == 1 { 0x77666a } else { 0x5c5a60 },
                    1.,
                );
                // Closed ends.
                for s in [-e, e] {
                    m.quad(
                        [
                            f.p(h.u + s, a.0, a.1),
                            f.p(h.u + s, a.0, -9.),
                            f.p(h.u + s, b.0, -9.),
                            f.p(h.u + s, b.0, b.1),
                        ],
                        0x5c5a60,
                        0.9,
                    );
                }
            }
            f.bx(m, [h.u, y + 3., -5.1], [w, 0.16, 7.9], 0x5d5552);
            f.bx(m, [h.u, y + 3.08, -1.12], [w + 0.1, 0.2, 0.3], h.trim);
            for i in 0..(w / 0.3) as i32 {
                let u = h.u - w / 2. + 0.15 + i as f32 * 0.3;
                f.bx(m, [u, y + 3.36, -1.1], [0.05, 0.42, 0.05], IRON);
            }
            f.bx(m, [h.u, y + 3.48, -1.1], [w, 0.06, 0.06], IRON);
            for i in 0..h.bays {
                let u = h.u - w / 2. + (i as f32 + 0.5) * w / h.bays as f32;
                f.bx(m, [u, y + 1.3, -0.5], [1.34, 1.6, 1.3], h.trim);
                f.pane(m, [u, y + 1.25, 0.17], 0.8, 1.2, GLASS, 1.);
                f.bx(m, [u, y + 1.25, 0.2], [0.07, 1.2, 0.07], CREAM);
                tube(
                    m,
                    f.p(u, y + 2.05, -1.),
                    f.p(u, y + 2.05, 0.28),
                    0.6,
                    0.6,
                    0x5c5a60,
                    12,
                );
                f.disc(m, [u, y + 2.12, 0.31], 0.32, h.trim);
            }
        }
        Crown::Minarets => {
            for i in 0..4 {
                let u = h.u + (i as f32 / 1.5 - 1.) * (w / 2. - 0.4);
                f.bx(m, [u, y + 0.95, 0.1], [0.66, 1., 0.66], h.wall);
                f.bx(m, [u, y + 1.5, 0.1], [0.84, 0.14, 0.84], h.trim);
                let p = |h| f.p(u, h, 0.1);
                tube(m, p(y + 1.55), p(y + 1.95), 0.26, 0.4, h.trim, 10);
                tube(m, p(y + 1.95), p(y + 2.7), 0.4, 0.06, 0x487171, 10);
                tube(m, p(y + 2.7), p(y + 3.2), 0.05, 0.02, GOLD, 5);
            }
            f.bx(m, [h.u, y + 0.75, -0.05], [w - 0.8, 0.55, 0.2], h.wall);
            f.bx(m, [h.u, y + 1.05, -0.05], [w - 0.8, 0.12, 0.36], h.trim);
        }
        Crown::Filigree => {
            let n = (w / 0.62) as usize;
            for i in 0..=n {
                let u = h.u - w / 2. + i as f32 * w / n as f32;
                f.bx(m, [u, y + 0.85, 0.5], [0.06, 0.8, 0.06], IRON);
                if i < n {
                    let c = u + w / n as f32 / 2.;
                    for j in 0..8 {
                        let q = |j: usize| {
                            let (s, c2) = (j as f32 * TAU / 8.).sin_cos();
                            f.p(c + c2 * 0.24, y + 0.84 + s * 0.24, 0.5)
                        };
                        tube(m, q(j), q(j + 1), 0.025, 0.025, IRON, 3);
                    }
                }
            }
            for v in [0.52, 1.2] {
                f.bx(m, [h.u, y + v, 0.5], [w, 0.07, 0.09], IRON);
            }
            for i in 0..=h.bays {
                let u = h.u - w / 2. + i as f32 * w / h.bays as f32;
                f.bx(m, [u, y + 0.9, 0.5], [0.24, 0.96, 0.24], h.trim);
                ball(m, f.p(u, y + 1.52, 0.5), 0.19, h.trim, 8);
            }
        }
    }
}
pub(super) fn house(m: &mut Mesh, f: &Face, h: &House) {
    shopfront(m, f, h);
    let mut y = h.floors[0];
    for &tall in &h.floors[1..] {
        upper(m, f, h, y, tall);
        y += tall;
    }
    cornice(m, f, h, y);
    crown(m, f, h, y);
}
/// Party walls, roof and what stands on it. `inset` leaves room for a side front.
pub(super) fn core(m: &mut Mesh, f: &Face, h: &House, depth: f32, inset: f32) {
    let y: f32 = h.floors.iter().sum();
    let (u, w) = (h.u + inset / 2., h.w - inset);
    f.bx(
        m,
        [u, y / 2., -0.42 - depth / 2.],
        [w - 0.02, y, depth],
        h.wall,
    );
    if h.crown == Crown::Mansard {
        return;
    }
    f.bx(
        m,
        [u, y + 0.03, -0.42 - depth / 2.],
        [w - 0.5, 0.1, depth - 0.5],
        0x6b625a,
    );
    for i in 1..6 {
        let d = -0.42 - depth * i as f32 / 6.;
        f.bx(m, [u, y + 0.09, d], [w - 0.6, 0.03, 0.08], 0x4c453f);
    }
    // A skylight over the stair.
    f.bx(m, [u - w * 0.18, y + 0.3, -8.4], [1.7, 0.5, 2.2], IRON);
    m.glow(|m| {
        let q = [(-0.7, -0.95), (0.7, -0.95), (0.7, 0.95), (-0.7, 0.95)];
        let q = q.map(|(a, b)| f.p(u - w * 0.18 + a, y + 0.57, -8.4 + b));
        m.quad(q, 0xffb060, 0.4);
    });
    for s in [-1., 1.] {
        f.bx(
            m,
            [u + s * (w / 2. - 0.14), y + 0.2, -0.42 - depth / 2.],
            [0.28, 0.5, depth],
            h.trim,
        );
    }
    f.bx(m, [u - w * 0.2, y + 0.55, -4.5], [1.6, 0.9, 1.3], 0x92a1a6);
    m.drum(
        f.o + f.a * (u - w * 0.2) + V(-f.a.1, f.a.0) * -4.5,
        y + 1.,
        0.08,
        0.5,
        DARK,
        12,
    );
    f.bx(m, [u + w * 0.24, y + 0.9, -6.2], [0.9, 1.8, 0.8], h.wall);
    f.bx(m, [u + w * 0.24, y + 1.85, -6.2], [1.1, 0.16, 1.], h.trim);
    f.bx(m, [u + w * 0.06, y + 0.3, -8.], [2., 0.5, 1.6], 0x83949b);
}
pub(super) const BLOCK: [House; 6] = [
    House {
        u: -22.9,
        w: 11.,
        floors: &[4.1, 2.9, 2.8, 2.7],
        bays: 5,
        arch: 1.,
        wall: 0x9d908b,
        trim: 0xb3a596,
        shop: 0x2c3a40,
        awning: 0,
        crown: Crown::Filigree,
        cut: true,
    },
    House {
        u: -14.,
        w: 6.8,
        floors: &[3.9, 3.2, 2.9],
        bays: 3,
        arch: 0.,
        wall: 0xbda384,
        trim: 0xcdb994,
        shop: 0x24504a,
        awning: 0x1f5d50,
        crown: Crown::Gable(""),
        cut: false,
    },
    House {
        u: -7.1,
        w: 7.,
        floors: &[4., 3.3, 3.],
        bays: 4,
        arch: 1.,
        wall: 0xad5438,
        trim: 0xc9b083,
        shop: 0x5b2028,
        awning: 0x7d2630,
        crown: Crown::Minarets,
        cut: false,
    },
    House {
        u: 7.1,
        w: 7.,
        floors: &[4., 3.1, 3.],
        bays: 4,
        arch: 0.42,
        wall: 0x47695f,
        trim: 0xc7b27e,
        shop: 0x1f3f3c,
        awning: 0xb98a35,
        crown: Crown::Plain,
        cut: false,
    },
    House {
        u: 14.,
        w: 6.8,
        floors: &[3.9, 3.2, 2.7],
        bays: 3,
        arch: 1.,
        wall: 0xc49474,
        trim: 0xd2bd98,
        shop: 0x2b3d5c,
        awning: 0x2d4a78,
        crown: Crown::Gable(""),
        cut: false,
    },
    House {
        u: 22.9,
        w: 11.,
        floors: &[4., 3.1, 2.9],
        bays: 5,
        arch: 0.42,
        wall: 0x904c39,
        trim: 0xcdb994,
        shop: 0x3a2b26,
        awning: 0x355f44,
        crown: Crown::Mansard,
        cut: false,
    },
];
/// George Kettle's shop, now a vaulted, painted passage to the courtyards.
pub(super) fn arcade(m: &mut Mesh, f: &Face) {
    let h = House {
        u: 0.,
        w: 7.2,
        floors: &[5.6, 3.],
        bays: 5,
        arch: 1.,
        trim: CREAM,
        shop: 0x6b3a26,
        ..BLOCK[2]
    };
    let h = House {
        wall: 0x896062,
        awning: 0,
        crown: Crown::Gable("1873"),
        ..h
    };
    f.bx(m, [0., 7.1, -6.5], [7.2, 3., 12.], h.wall);
    f.bx(m, [0., 2.8, -9.], [7.2, 5.6, 7.], h.wall);
    f.bx(m, [0., 8.66, -6.5], [6.8, 0.1, 11.6], 0x6b625a);
    for s in [-1., 1.] {
        f.bx(m, [s * 2.95, 2.8, -2.9], [1.3, 5.6, 6.], h.wall);
        for (y, w) in [(0.3, 1.5), (2.95, 1.44)] {
            f.bx(m, [s * 2.9, y, 0.08], [w, 0.3, 0.3], h.trim);
        }
        // Gas lanterns beside the arch.
        let q = f.p(s * 2.95, 2.3, 0.45);
        f.bx(m, [s * 2.95, 2.75, 0.3], [0.08, 0.08, 0.5], IRON);
        m.glow(|m| f.bx(m, [s * 2.95, 2.3, 0.45], [0.24, 0.4, 0.24], 0xffa648));
        tube(
            m,
            plus(q, [0., 0.2, 0.]),
            plus(q, [0., 0.48, 0.]),
            0.24,
            0.04,
            IRON,
            6,
        );
    }
    arched(m, f, 0., 3., 5.6, 2.3, 1., &h);
    // The vault: painted panels between gilt ribs, lit from below.
    for z in 0..6 {
        let (a, b) = (-0.4 - z as f32 * 0.8, -1.2 - z as f32 * 0.8);
        for j in 0..10 {
            let g = |j: usize, r: f32| {
                let (s, c) = (j as f32 * PI / 10.).sin_cos();
                (c * r, 3. + s * r)
            };
            let (p, q) = (g(j, 2.3), g(j + 1, 2.3));
            let k = [0x3b6ea8, 0xd98a3a, 0xb8483a, 0xe8c878, 0x3f8a78][(z * 2 + j) % 5];
            m.glow(|m| {
                m.quad(
                    [
                        f.p(p.0, p.1, a),
                        f.p(q.0, q.1, a),
                        f.p(q.0, q.1, b),
                        f.p(p.0, p.1, b),
                    ],
                    k,
                    0.42,
                )
            });
        }
        for s in [-1., 1.] {
            m.glow(|m| {
                f.bx(
                    m,
                    [s * 2.27, 1.5, (a + b) / 2.],
                    [0.04, 2.8, 0.74],
                    if z % 2 == 0 { 0x5c3420 } else { 0x7a4a28 },
                )
            });
        }
    }
    // Checkered marble under the lanterns, which is what the camera sees most.
    for i in 0..9 {
        for j in 0..10 {
            let q = V(i as f32 * 0.5 - 2., f.o.1 - 0.3 - j as f32 * 0.5);
            let k = if (i + j) % 2 == 0 { 0xf0c088 } else { 0x9a4a30 };
            m.glow(|m| flat(m, q, 0.49, 0.49, 0.03, k));
        }
    }
    m.glow(|m| {
        f.pane(m, [0., 1.5, -5.2], 4.6, 3., 0xd98a42, 0.4);
        for j in 0..3 {
            f.disc(
                m,
                [0., 4.6 - j as f32 * 0.1, -0.9 - j as f32 * 1.6],
                0.16,
                0xffd08a,
            );
        }
    });
    // Wrought iron gates close the mouth.
    for i in -11..=11 {
        let x = i as f32 * 0.2;
        let y = 2.7 - 0.5 * (x / 2.2).abs() + if i % 2 == 0 { 0.15 } else { 0. };
        f.bx(m, [x, y / 2., 0.], [0.045, y, 0.045], IRON);
        f.bx(m, [x, y + 0.05, 0.], [0.08, 0.12, 0.05], GOLD);
    }
    for y in [0.25, 1.2, 2.1] {
        f.bx(m, [0., y, 0.], [4.5, 0.07, 0.07], IRON);
    }
    upper(m, f, &h, 5.6, 3.);
    cornice(m, f, &h, 8.6);
    crown(m, f, &h, 8.6);
}

// ---- Skyline ----
/// The Daniels & Fisher campanile, a short walk up from here.
pub(super) fn clock_tower(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        let f = Face { o: q, a: V(1., 0.) };
        let brick = 0xc49474;
        m.bx(pt(q, 8.), [4.4, 16., 4.4], brick);
        for (y, w, h) in [
            (5., 4.7, 0.3),
            (12., 4.7, 0.3),
            (15.9, 5.1, 0.5),
            (18.8, 4.6, 0.4),
            (21., 3.8, 0.3),
        ] {
            m.bx(pt(q, y), [w, h, w], CREAM);
        }
        m.bx(pt(q, 17.4), [4., 2.8, 4.], brick);
        m.bx(pt(q, 20.), [3.3, 2., 3.3], CREAM);
        let west = Face { o: q, a: V(0., 1.) };
        for f in [f, west] {
            for j in 0..7 {
                for u in [-1.2, 0., 1.2] {
                    f.pane(m, [u, 1.8 + j as f32 * 1.42, 2.22], 0.5, 0.95, GLASS, 1.);
                }
            }
            f.clock(m, [0., 14., 2.24], 1.35);
            for u in [-1.2, -0.4, 0.4, 1.2] {
                m.glow(|m| f.pane(m, [u, 17.3, 2.02], 0.5, 1.9, WARM, 0.5));
            }
        }
        // Steep pyramid roof with a lantern on top.
        let at = |x: f32, z: f32| pt(q + V(x, z), 21.1);
        let tip = pt(q, 26.);
        for (a, b) in [
            ((-1.8, 1.8), (1.8, 1.8)),
            ((-1.8, -1.8), (-1.8, 1.8)),
            ((1.8, 1.8), (1.8, -1.8)),
        ] {
            m.tri(at(a.0, a.1), at(b.0, b.1), tip, 0x6f7f78, 1.);
        }
        m.glow(|m| ball(m, tip, 0.35, 0xffd08a, 8));
    });
}
/// The "Cash Register": a glass tower whose roof steps back in two curves.
pub(super) fn cash_register(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        let west = Face { o: q, a: V(0., 1.) };
        let south = Face { o: q, a: V(1., 0.) };
        let (stone, half, deep) = (0x9a7a70, 4.4, 3.);
        let arc = |t: f32| (t * PI / 2.).sin() * 2.7;
        // Two quarter curves with an upright step between them.
        for (from, to, base) in [(-half, -1.2, 12.5), (-1.2, half, 15.8)] {
            let n = 8;
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let (x, z) = (from + (to - from) * a, from + (to - from) * b);
                let (ya, yb) = (base + arc(a), base + arc(b));
                let wall = [(x, 0.), (z, 0.), (z, yb), (x, ya)].map(|(u, y)| south.p(u, y, deep));
                m.quad(wall, GLASS, 1.);
                let roof = [(x, ya, deep), (z, yb, deep), (z, yb, -deep), (x, ya, -deep)];
                m.quad(roof.map(|(u, y, d)| south.p(u, y, d)), GLASS, 1.);
                // Granite rim along the curve, and glazing bars over it.
                for d in [deep, -deep] {
                    tube(
                        m,
                        south.p(x, ya, d),
                        south.p(z, yb, d),
                        0.2,
                        0.2,
                        0xc09a8c,
                        5,
                    );
                }
                tube(
                    m,
                    south.p(x, ya, deep),
                    south.p(x, ya, -deep),
                    0.07,
                    0.07,
                    stone,
                    4,
                );
                south.bx(m, [x, ya / 2., deep + 0.03], [0.16, ya, 0.1], stone);
            }
            for d in [-1.5, 0., 1.5] {
                for i in 0..n {
                    let g = |i: usize| {
                        let t = i as f32 / n as f32;
                        south.p(from + (to - from) * t, base + arc(t), d)
                    };
                    tube(m, g(i), g(i + 1), 0.06, 0.06, stone, 4);
                }
            }
        }
        west.pane(m, [0., 6.25, half], deep * 2., 12.5, GLASS, 1.);
        m.glow(|m| west.pane(m, [0., 15.5, 1.22], deep * 2., 0.5, WARM, 0.6));
        for j in 1..12 {
            let y = j as f32 * 1.1;
            south.bx(m, [0., y, deep + 0.04], [half * 2., 0.3, 0.09], stone);
            west.bx(m, [0., y, half + 0.04], [deep * 2., 0.3, 0.09], stone);
        }
    });
}
/// Lower rows seen from above: parapets, skylights and terraces.
pub(super) fn roofs(m: &mut Mesh, q: V, w: f32, d: f32, h: f32, n: usize) {
    let wall = [0x904c39, 0xbda384, 0xad5438, 0x896062, 0xc49474][n % 5];
    m.bx(pt(q, h / 2.), [w, h, d], wall);
    m.bx(
        pt(q, h + 0.02),
        [w - 0.6, 0.1, d - 0.6],
        [0x6e665e, 0x7a6c5e, 0x5f5a58][n % 3],
    );
    for s in [-1., 1.] {
        m.bx(
            pt(q + V(s * (w / 2. - 0.12), 0.), h + 0.2),
            [0.34, 0.5, d],
            SAND,
        );
        m.bx(
            pt(q + V(0., s * (d / 2. - 0.12)), h + 0.22),
            [w + 0.1, 0.54, 0.4],
            CREAM,
        );
    }
    if n % 2 == 0 {
        // Roof terrace with tables and bulbs.
        m.bx(
            pt(q + V(0., -d * 0.2), h + 0.12),
            [w * 0.8, 0.12, d * 0.45],
            0x67442e,
        );
        for i in 0..3 {
            let p = q + V((i as f32 - 1.) * w * 0.25, -d * 0.2);
            m.drum(p, h + 0.15, 0.6, 0.3, 0xbb7244, 10);
            for s in [-1., 1.] {
                m.bx(pt(p + V(s * 0.8, 0.), h + 0.4), [0.36, 0.5, 0.36], IRON);
            }
            m.glow(|m| ball(m, pt(p, h + 0.85), 0.1, WARM, 5));
        }
    } else {
        for i in 0..2 {
            let p = q + V((i as f32 - 0.5) * w * 0.4, -d * 0.2);
            m.bx(pt(p, h + 0.3), [1.8, 0.5, 2.6], IRON);
            m.glow(|m| {
                m.quad(
                    [
                        V(-0.75, 1.15),
                        V(0.75, 1.15),
                        V(0.75, -1.15),
                        V(-0.75, -1.15),
                    ]
                    .map(|v| pt(p + v, h + 0.57)),
                    0xffc27a,
                    0.35,
                )
            });
            for z in [-0.4, 0.4] {
                m.bx(pt(p + V(0., z), h + 0.58), [1.8, 0.06, 0.07], IRON);
            }
        }
    }
    let p = q + V(w * 0.2, d * 0.24);
    m.bx(pt(p, h + 0.6), [2.2, 1., 1.6], 0x92a1a6);
    m.drum(p, h + 1.1, 0.1, 0.6, DARK, 12);
    m.bx(
        pt(q + V(-w * 0.28, d * 0.26), h + 0.7),
        [0.9, 1.4, 0.9],
        wall,
    );
}

// ---- Street furniture ----
/// Five globes on a fluted iron post, with a hanging basket.
pub(super) fn lamp(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., 0.35, 0.24, IRON, 10);
        tube(m, pt(q, 0.3), pt(q, 3.7), 0.11, 0.07, IRON, 8);
        for i in 0..4 {
            let v = V(0.52, 0.).rot(i as f32 * PI / 2.);
            tube(m, pt(q, 3.3), pt(q + v, 3.45), 0.04, 0.04, IRON, 4);
            m.glow(|m| ball(m, pt(q + v, 3.66), 0.19, 0xffd9a0, 6));
        }
        m.glow(|m| ball(m, pt(q, 3.98), 0.25, 0xffd9a0, 6));
        for s in [-1., 1.] {
            basket(m, q + V(s * 0.42, 0.), 2.45);
        }
    });
}
pub(super) fn basket(m: &mut Mesh, q: V, h: f32) {
    m.model(
        Model::SHRUB,
        Pose::stand(q, h - 0.15, V(1., 0.).rot(q.0)).grow(0.81),
        Look::of(0xd8437a),
    );
    for i in 0..6 {
        let v = V(0.21, 0.).rot(i as f32 * 2.4);
        models::bloom(
            m,
            q + v,
            h + 0.09 - i as f32 * 0.036,
            0.092,
            [0xd8437a, 0xf2ead8, 0x9a56c8][i % 3],
        );
    }
}
/// Clipped boxwood with flowers in an iron-railed planter, 1.2 high.
pub(super) fn hedge(m: &mut Mesh, p: V, r: V) {
    let long = r.0 > r.1;
    m.bx(pt(p, 0.32), [r.0 * 2., 0.64, r.1 * 2.], 0x3a2b26);
    m.bx(pt(p, 0.64), [r.0 * 2. + 0.06, 0.1, r.1 * 2. + 0.06], SAND);
    models::hedge(m, p, 0.64, r.0 * 2. - 0.16, 0.56, r.1 * 2. - 0.16, LEAVES);
    let (l, w) = if long { (r.0, r.1) } else { (r.1, r.0) };
    let at = |a: f32, b: f32| p + if long { V(a, b) } else { V(b, a) };
    let n = (l * 4.) as i32;
    for i in 0..n {
        for s in [-1., 1.] {
            let a = (i as f32 + 0.5) / n as f32 * 2. * l - l;
            let k = [0xe8486e, 0xf6e7c0, 0xf0a030, 0xb868d8][(i + s as i32 + 4) as usize % 4];
            let b = s * w * (0.35 + 0.25 * (a * 5.).sin());
            models::bloom(m, at(a, b), 1.14, 0.136, k);
            if i % 2 == 0 {
                m.bx(pt(at(a, s * (w + 0.01)), 0.34), [0.07, 0.4, 0.07], GOLD);
            }
        }
    }
}
/// Granite horse trough, still running, with iron lion heads.
fn trough(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.2), [r.0 * 2., 0.4, r.1 * 2.], 0x8f8580);
    m.bx(
        pt(p, 0.66),
        [r.0 * 2. - 0.16, 0.6, r.1 * 2. - 0.16],
        0xa79a92,
    );
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(s * (r.0 - 0.12), 0.), 1.07),
            [0.24, 0.26, r.1 * 2.],
            0xc4b6a6,
        );
        m.bx(
            pt(p + V(0., s * (r.1 - 0.16)), 1.07),
            [r.0 * 2. - 0.4, 0.26, 0.32],
            0xc4b6a6,
        );
        for i in -2..=2 {
            let q = p + V(s * r.0 * 0.92, i as f32 * 1.05);
            ball(m, pt(q, 0.7), 0.17, IRON, 7);
            ball(m, pt(q + V(s * 0.12, 0.), 0.66), 0.09, GOLD, 6);
        }
    }
    flat(m, p, r.0 * 2. - 0.4, r.1 * 2. - 0.5, 1.08, 0x428c9c);
    // Bronze spout in the middle, and lilies.
    m.drum(p, 1., 0.2, 0.26, 0x487171, 12);
    ball(m, pt(p, 1.3), 0.14, GOLD, 8);
    for i in 0..9 {
        let q = p + V((i as f32 * 2.3).sin() * 0.32, (i as f32 - 4.) * 0.5);
        m.drum(q, 1.09, 0.02, 0.13, 0x4b8a4a, 9);
        if i % 3 == 0 {
            ball(m, pt(q, 1.14), 0.07, 0xf6d9e6, 5);
        }
    }
}
/// Table for four inside a planter box, under a square market umbrella.
pub(super) fn umbrella(m: &mut Mesh, p: V, r: V) {
    let k = if p.1 > 0. {
        0xb98a35
    } else if p.0.abs() < 12. {
        0x1d5b52
    } else {
        0x8c2630
    };
    m.bx(pt(p, 0.06), [r.0 * 2., 0.12, r.1 * 2.], 0x603e26);
    for s in [-1., 1.] {
        for (v, w, d) in [
            (V(0., s * (r.1 - 0.16)), r.0 * 2., 0.32),
            (V(s * (r.0 - 0.16), 0.), 0.32, r.1 * 2. - 0.64),
        ] {
            m.bx(pt(p + v, 0.45), [w, 0.78, d], 0x2c2624);
            models::hedge(m, p + v, 0.78, w - 0.06, 0.34, d - 0.04, LEAVES);
        }
        for i in 0..7 {
            let a = (i as f32 - 3.) * 0.5;
            ball(
                m,
                pt(p + V(a, s * (r.1 - 0.16)), 1.14),
                0.1,
                [0xe8486e, 0xf6e7c0][(i % 2) as usize],
                4,
            );
            ball(
                m,
                pt(p + V(s * (r.0 - 0.16), a * 0.86), 1.14),
                0.1,
                [0xf0a030, 0xf6e7c0][(i % 2) as usize],
                4,
            );
        }
    }
    m.drum(p, 0.12, 0.85, 0.12, IRON, 8);
    m.drum(p, 0.95, 0.07, 0.78, CREAM, 20);
    for i in 0..4 {
        let v = V(1., 0.).rot(i as f32 * PI / 2. + 0.78);
        m.oriented(pt(p + v * 1.02, 0.55), [0.4, 0.1, 0.4], 0x7a2a2c, v);
        m.oriented(pt(p + v * 1.22, 0.85), [0.07, 0.6, 0.4], IRON, v);
        m.drum(p + v * 0.45, 1.02, 0.02, 0.15, 0xffffff, 8);
    }
    m.glow(|m| ball(m, pt(p + V(0.2, 0.25), 1.14), 0.09, 0xffc060, 6));
    tube(m, pt(p, 1.), pt(p, 3.3), 0.05, 0.05, 0xbb8851, 6);
    // Canopy: a shallow pyramid with a valance and a bulb at each corner.
    let c = |i: usize, y: f32, s: f32| {
        let (x, z) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i % 4];
        pt(p + V(x * r.0 * s, z * r.1 * s), y)
    };
    for i in 0..4 {
        let (a, b, tip) = (c(i, 2.72, 1.), c(i + 1, 2.72, 1.), pt(p, 3.24));
        for j in 0..6 {
            let g = |j: usize| mix(a, b, j as f32 / 6.);
            m.tri(g(j), g(j + 1), tip, if j % 2 == 0 { k } else { CREAM }, 1.);
        }
        m.quad(
            [
                c(i, 2.46, 1.),
                c(i + 1, 2.46, 1.),
                c(i + 1, 2.72, 1.),
                c(i, 2.72, 1.),
            ],
            CREAM,
            1.,
        );
        tube(m, c(i, 2.74, 1.), pt(p, 3.26), 0.03, 0.03, CREAM, 4);
        m.glow(|m| ball(m, c(i, 2.36, 0.98), 0.09, WARM, 5));
    }
    ball(m, pt(p, 3.32), 0.1, GOLD, 6);
}
/// Glass dining room: iron ribs, lit tables and a gently pitched glass roof.
fn conservatory(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.3), [r.0 * 2., 0.6, r.1 * 2.], 0x24433e);
    m.bx(pt(p, 0.62), [r.0 * 2. + 0.06, 0.1, r.1 * 2. + 0.06], SAND);
    for (a, w, l) in [(V(1., 0.), r.1, r.0), (V(0., 1.), r.0, r.1)] {
        for s in [-1., 1.] {
            let f = Face { o: p, a: a * s };
            for (j, k) in [0.16, 0.26, 0.4].into_iter().enumerate() {
                m.glow(|m| {
                    f.pane(
                        m,
                        [0., 1. + j as f32 * 0.68, w - 0.1],
                        l * 2. - 0.1,
                        0.68,
                        0xffa552,
                        k,
                    )
                });
            }
            let n = (l * 1.6) as i32;
            for i in -n..=n {
                let u = i as f32 / n as f32 * (l - 0.05);
                f.bx(m, [u, 1.7, w - 0.03], [0.08, 2.2, 0.1], CREAM);
                // Diners and candles in silhouette.
                if i % 2 != 0 {
                    f.pane(m, [u, 1.05, w - 0.08], 0.36, 0.62, 0x38251e, 1.);
                    f.disc(m, [u, 1.5, w - 0.08], 0.15, 0x38251e);
                }
            }
            for y in [1.9, 2.62] {
                f.bx(m, [0., y, w - 0.03], [l * 2., 0.09, 0.12], CREAM);
            }
        }
    }
    m.bx(pt(p, 2.8), [r.0 * 2. + 0.1, 0.2, r.1 * 2. + 0.1], CREAM);
    // Roof panes between ribs, up to a flat ridge at the height people stand on.
    let n = 8;
    for i in 0..n {
        let g = |i: usize| p.0 - r.0 + i as f32 * r.0 * 2. / n as f32;
        for s in [-1., 1.] {
            m.quad(
                [
                    [g(i), 2.9, p.1 + s * r.1],
                    [g(i + 1), 2.9, p.1 + s * r.1],
                    [g(i + 1), 3.18, p.1 + s * 0.5],
                    [g(i), 3.18, p.1 + s * 0.5],
                ],
                if i % 2 == 0 { 0x6f9088 } else { 0x7b9c92 },
                1.,
            );
            tube(
                m,
                [g(i), 2.93, p.1 + s * r.1],
                [g(i), 3.2, p.1 + s * 0.5],
                0.05,
                0.05,
                CREAM,
                4,
            );
        }
    }
    m.bx(pt(p, 3.12), [r.0 * 2., 0.16, 1.05], CREAM);
    for i in 0..17 {
        let x = (i as f32 / 8. - 1.) * r.0;
        m.glow(|m| ball(m, pt(p + V(x, r.1 + 0.1), 2.74), 0.075, WARM, 5));
    }
}
const BLOOMS: [u32; 5] = [0xf0477c, 0xf7efe0, 0xf4b32c, 0xa65ad2, 0xe8552e];
/// Victorian market stand, goods out front and a striped roof.
pub(super) fn stand(m: &mut Mesh, p: V, r: V, name: &str, goods: [u32; 5], stripe: u32) {
    m.bx(pt(p, 0.55), [r.0 * 2., 1.1, r.1 * 2.], 0x2b5a50);
    m.bx(pt(p, 1.5), [r.0 * 2. - 0.5, 0.9, r.1 * 2. - 0.6], 0x24302e);
    m.glow(|m| m.bx(pt(p, 1.86), [r.0 * 2. - 0.4, 0.1, r.1 * 2. - 0.5], WARM));
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            m.bx(
                pt(p + V(sx * (r.0 - 0.1), sz * (r.1 - 0.1)), 1.5),
                [0.12, 1.5, 0.12],
                CREAM,
            );
        }
    }
    for i in 0..10 {
        let x = (i as f32 / 9. * 2. - 1.) * (r.0 - 0.2);
        for (s, h) in [(1., 1.22), (-1., 1.22), (0.78, 1.45)] {
            let k = goods[(i * 3 + h as usize) % 5];
            for j in 0..3 {
                ball(
                    m,
                    pt(
                        p + V(x + (j as f32 - 1.) * 0.1, s * (r.1 - 0.2)),
                        h + (j % 2) as f32 * 0.09,
                    ),
                    0.12,
                    k,
                    5,
                );
            }
        }
    }
    for i in 0..8 {
        let w = r.0 / 4.;
        let x = p.0 - r.0 + (i as f32 + 0.5) * w;
        m.bx(
            [x, 2.28, p.1],
            [w, 0.24, r.1 * 2.],
            if i % 2 == 0 { stripe } else { CREAM },
        );
    }
    for s in [-1., 1.] {
        m.bx(pt(p + V(0., s * r.1), 2.1), [r.0 * 2., 0.22, 0.06], CREAM);
    }
    denver::lettering(
        m,
        pt(p + V(0., r.1 + 0.05), 0.62),
        V(1., 0.),
        name,
        0.066,
        0xffdca0,
    );
}
/// Wine barrels from the cellars, two high.
fn barrels(m: &mut Mesh, p: V, r: V) {
    let long = r.0 > r.1;
    let l = if long { r.0 } else { r.1 };
    let n = (l * 2. / 1.).round() as i32;
    m.bx(pt(p, 0.06), [r.0 * 2., 0.12, r.1 * 2.], 0x603e26);
    for i in 0..n {
        let a = ((i as f32 + 0.5) / n as f32 * 2. - 1.) * l;
        for s in [-1., 1.] {
            let q = p + if long { V(a, s * 0.4) } else { V(s * 0.4, a) };
            for (y, h) in [(0.12, 0.76), (0.9, 0.78)] {
                tube(m, pt(q, y), pt(q, y + h / 2.), 0.36, 0.45, 0xbb7244, 12);
                tube(m, pt(q, y + h / 2.), pt(q, y + h), 0.45, 0.36, 0xbb7244, 12);
                for t in [0.16, 0.8] {
                    tube(
                        m,
                        pt(q, y + h * t),
                        pt(q, y + h * t + 0.06),
                        0.43,
                        0.43,
                        IRON,
                        12,
                    );
                }
            }
        }
    }
    // A plank bar on top, with bottles.
    m.bx(pt(p, 1.67), [r.0 * 2., 0.07, r.1 * 2.], 0xbb7244);
    m.bx(
        pt(p, 1.71),
        [r.0 * 2. - 0.5, 0.02, r.1 * 2. - 0.5],
        0xead9b8,
    );
    for i in 0..7 {
        let a = (i as f32 / 3. - 1.) * (l - 0.4);
        let b = (i as f32 * 2.3).sin() * 0.3;
        let q = p + if long { V(a, b) } else { V(b, a) };
        let k = [0x2f5a3c, 0x5a1c28, 0xd8c890][i % 3];
        tube(m, pt(q, 1.7), pt(q, 1.94), 0.07, 0.07, k, 7);
        tube(m, pt(q, 1.94), pt(q, 2.1), 0.05, 0.03, k, 6);
    }
}
/// Iron street clock on a stepped granite base.
fn street_clock(m: &mut Mesh, p: V, r: V) {
    for (y, h, s, k) in [
        (0.2, 0.4, 1., 0x8f8580),
        (0.55, 0.4, 0.94, 0xa79a92),
        (0.92, 0.36, 0.9, 0x8f8580),
        (1.14, 0.12, 0.98, 0xc9b9a6),
    ] {
        m.bx(pt(p, y), [r.0 * 2. * s, h, r.1 * 2. * s], k);
    }
    for a in [V(1., 0.), V(0., 1.)] {
        let f = Face { o: p, a };
        f.bx(m, [0., 0.72, r.1 * 0.94], [1.3, 0.42, 0.08], GOLD);
        f.bx(m, [0., 0.72, r.1 * 0.96], [1.16, 0.3, 0.08], IRON);
    }
    m.rigid(pt(p, 1.2), |m| {
        m.drum(p, 1.2, 0.3, 0.34, IRON, 12);
        tube(m, pt(p, 1.4), pt(p, 4.5), 0.17, 0.1, IRON, 10);
        for y in [2.1, 3.3, 4.3] {
            m.drum(p, y, 0.12, 0.2, GOLD, 10);
        }
        m.bx(pt(p, 5.2), [1.5, 1.5, 1.5], IRON);
        for a in [V(1., 0.), V(0., 1.)] {
            Face { o: p, a }.clock(m, [0., 5.2, 0.78], 0.62);
        }
        tube(m, pt(p, 5.95), pt(p, 6.5), 0.8, 0.12, IRON, 4);
        tube(m, pt(p, 6.5), pt(p, 7.1), 0.08, 0.02, GOLD, 6);
    });
}
/// Open landau and a grey horse, facing east.
fn carriage(m: &mut Mesh, p: V) {
    let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
    let (body, seat) = (0x7a1f2c, 0xead9b8);
    m.bx(at(-1.6, 0.95, 0.), [2.5, 0.5, 1.4], body);
    for z in [-0.7, 0.7] {
        m.bx(at(-1.6, 1.24, z), [2.5, 0.16, 0.1], body);
        m.bx(at(-1.6, 1.34, z), [2.52, 0.05, 0.12], GOLD);
    }
    m.bx(at(-1.5, 1.21, 0.), [1.6, 0.04, 1.3], 0x3a2024);
    m.bx(at(-2.75, 1.32, 0.), [0.5, 0.76, 1.5], IRON);
    m.bx(at(-2.3, 1.36, 0.), [0.5, 0.3, 1.2], seat);
    m.bx(at(-0.55, 1.4, 0.), [0.5, 0.6, 1.3], body);
    m.bx(at(-0.55, 1.67, 0.), [0.6, 0.08, 1.3], seat);
    m.bx(at(-0.1, 1., 0.), [0.5, 0.1, 1.2], IRON);
    for (x, w) in [(-2.45, 0.72), (-0.55, 0.56)] {
        tube(m, at(x, w, -0.85), at(x, w, 0.85), 0.06, 0.06, IRON, 6);
        for z in [-0.8, 0.8] {
            m.rigid(at(x, 0., z), |m| {
                for i in 0..14 {
                    let g = |i: usize| {
                        let (s, c) = (i as f32 * TAU / 14.).sin_cos();
                        at(x + c * (w - 0.05), w + s * (w - 0.05), z)
                    };
                    tube(m, g(i), g(i + 1), 0.055, 0.055, CREAM, 4);
                    if i % 2 == 0 {
                        tube(m, at(x, w, z), g(i), 0.03, 0.03, GOLD, 4);
                    }
                }
            });
        }
    }
    for z in [-0.72, 0.72] {
        m.glow(|m| m.bx(at(-0.18, 1.55, z), [0.16, 0.26, 0.16], WARM));
        tube(
            m,
            at(-0.1, 0.75, z * 0.7),
            at(2.7, 1.05, z * 0.62),
            0.04,
            0.04,
            0x603e26,
            5,
        );
    }
    // The horse keeps its build in proportion to its height.
    m.rigid(at(1.7, 0., 0.), |m| {
        horse(m, p, 0., [0xd9d4c8, 0x4a4642, body, 0xc8283a])
    });
}
/// Coat, mane, tack and plume. It stands ahead of `p`, with its feet at `y`.
pub(super) fn horse(m: &mut Mesh, p: V, y: f32, [coat, dark, body, plume]: [u32; 4]) {
    let at = |x: f32, h: f32, z: f32| pt(p + V(x, z), y + h);

    tube(m, at(0.72, 1.3, 0.), at(1.4, 1.27, 0.), 0.3, 0.41, coat, 12);
    tube(
        m,
        at(1.4, 1.27, 0.),
        at(2.35, 1.32, 0.),
        0.41,
        0.34,
        coat,
        12,
    );
    ball(m, at(0.8, 1.31, 0.), 0.37, coat, 10);
    ball(m, at(2.35, 1.32, 0.), 0.35, coat, 10);
    tube(
        m,
        at(2.35, 1.4, 0.),
        at(2.8, 2.15, 0.),
        0.29,
        0.17,
        coat,
        10,
    );
    tube(m, at(2.72, 2.2, 0.), at(3.2, 1.9, 0.), 0.18, 0.1, coat, 8);
    tube(
        m,
        at(2.2, 1.68, 0.),
        at(2.66, 2.36, 0.),
        0.09,
        0.07,
        dark,
        5,
    );
    for z in [-0.09, 0.09] {
        tube(m, at(2.72, 2.3, z), at(2.7, 2.52, z), 0.05, 0.01, coat, 4);
    }
    tube(m, at(0.52, 1.45, 0.), at(0.36, 0.6, 0.), 0.1, 0.05, dark, 6);
    for (x, k) in [(0.8, -0.1), (2.3, 0.08)] {
        for z in [-0.2, 0.2] {
            tube(m, at(x, 1.15, z), at(x + k, 0.6, z), 0.14, 0.08, coat, 7);
            tube(m, at(x + k, 0.6, z), at(x, 0.1, z), 0.075, 0.07, coat, 7);
            m.drum(p + V(x, z), y, 0.13, 0.1, dark, 7);
        }
    }
    m.bx(at(1.55, 1.32, 0.), [0.14, 0.78, 0.86], body);
    tube(m, at(2.05, 1., 0.), at(2.3, 1.72, 0.), 0.44, 0.36, body, 12);
    // Red plume.
    tube(
        m,
        at(2.72, 2.4, 0.),
        at(2.66, 2.85, 0.),
        0.03,
        0.1,
        plume,
        6,
    );
}
/// The name of the place on an iron arch in front of the arcade.
pub(super) fn gateway(m: &mut Mesh, z: f32) {
    for s in [-1., 1.] {
        let x = s * 7.2;
        m.bx([x, 0.45, z], [0.5, 0.9, 0.5], IRON);
        for d in [-0.16, 0.16] {
            tube(m, [x + d, 0.8, z], [x + d, 8.6, z], 0.07, 0.07, IRON, 6);
        }
        for j in 0..10 {
            let y = 1.2 + j as f32 * 0.72;
            tube(
                m,
                [x - 0.16, y, z],
                [x + 0.16, y + 0.5, z],
                0.03,
                0.03,
                IRON,
                4,
            );
        }
        m.rigid([x, 8.5, z], |m| {
            m.glow(|m| ball(m, [x, 8.95, z], 0.3, 0xffd9a0, 10));
            tube(m, [x, 8.5, z], [x, 8.7, z], 0.3, 0.16, GOLD, 8);
        });
        m.rigid([x, 2.7, z], |m| basket(m, V(x - s * 0.5, z), 2.7));
    }
    m.bx([0., 7.5, z], [13.9, 1.66, 0.26], 0x15201f);
    for y in [6.64, 8.36] {
        m.bx([0., y, z + 0.03], [14.1, 0.08, 0.3], 0x7a5c30);
    }
    denver::lettering(
        m,
        [0., 7.5, z + 0.17],
        V(1., 0.),
        "LARIMER SQUARE",
        0.155,
        0xffd48c,
    );
    // Double arch above, braced and studded with bulbs.
    let g = |i: usize, r: f32| {
        let t = i as f32 / 24. * 2. - 1.;
        [t * 6.9, 8.4 + (1. - t * t) * (1.35 + r), z]
    };
    for i in 0..24 {
        tube(m, g(i, 0.), g(i + 1, 0.), 0.06, 0.06, IRON, 5);
        tube(m, g(i, 0.5), g(i + 1, 0.5), 0.08, 0.08, IRON, 5);
        tube(m, g(i, 0.), g(i + 1, 0.5), 0.03, 0.03, IRON, 4);
        m.rigid(g(i, 0.5), |m| {
            m.glow(|m| ball(m, plus(g(i, 0.5), [0., 0.12, 0.1]), 0.085, 0xffd9a0, 5))
        });
    }
    let f = Face {
        o: V(0., z),
        a: V(1., 0.),
    };
    m.rigid([0., 9.35, z], |m| {
        f.disc(m, [0., 9.35, 0.12], 0.62, GOLD);
        f.disc(m, [0., 9.35, 0.14], 0.54, IRON);
        denver::lettering(m, [0.06, 9.35, z + 0.17], V(1., 0.), "LS", 0.07, 0xffd48c);
    });
}
/// How high a string of bulbs hangs, `t` of the way across the street.
fn sag(t: f32) -> f32 {
    8.2 - 1.2 * t - 5.2 * t * (1. - t)
}
/// Strings of bulbs that zigzag from the cornices to poles on the far pavement:
/// how many, where they start and how far they reach.
pub(super) struct Wires {
    pub n: i32,
    pub z: f32,
    pub reach: f32,
}
const WIRES: Wires = Wires {
    n: 14,
    z: FRONT + 0.6,
    reach: 44.2,
};
impl Wires {
    fn at(&self, i: i32, t: f32) -> Pt {
        let x = |i: i32| (i as f32 - self.n as f32 / 2.) * 4.1;
        let (a, b) = if i % 2 == 0 {
            (x(i), x(i + 1))
        } else {
            (x(i + 1), x(i))
        };
        [a + (b - a) * t, sag(t), self.z + t * self.reach]
    }
}
pub(super) fn canopy(m: &mut Mesh, w: &Wires) {
    for i in 0..w.n {
        let n = (w.reach / 1.38) as i32 / 2 * 2;
        for j in 0..n {
            let (a, b) = (
                w.at(i, j as f32 / n as f32),
                w.at(i, (j + 1) as f32 / n as f32),
            );
            if j % 2 == 0 {
                tube(
                    m,
                    a,
                    w.at(i, (j + 2) as f32 / n as f32),
                    0.018,
                    0.018,
                    IRON,
                    3,
                );
            }
            let q = mix(a, b, 0.5);
            m.rigid(q, |m| {
                m.glow(|m| ball(m, plus(q, [0., -0.1, 0.]), 0.095, 0xffcf8a, 4))
            });
        }
        if i % 2 == 0 {
            let [x, y, z] = w.at(i, 1.);
            m.drum(V(x, z), 0., 0.5, 0.18, IRON, 8);
            tube(m, [x, 0.4, z], [x, y + 0.2, z], 0.08, 0.06, IRON, 6);
        }
    }
}

// ---- Paving and chalk ----
pub(super) fn flat(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, k: u32) {
    let (a, b) = (w / 2., d / 2.);
    m.quad(
        [V(-a, b), V(a, b), V(a, -b), V(-a, -b)].map(|v| pt(q + v, y)),
        k,
        1.,
    );
}
/// A brick street in running bond.
pub(super) fn bricks(m: &mut Mesh, from: V, to: V) {
    let k = [0x855343, 0x926050, 0x76493e, 0x9c6e59, 0x7f5349];
    for j in 0..((to.1 - from.1) / 0.4).round() as i32 {
        for i in 0..((to.0 - from.0) / 0.8).round() as i32 {
            let x = from.0 + i as f32 * 0.8 + if j % 2 == 0 { 0. } else { 0.4 };
            let q = V(x, from.1 + (j as f32 + 0.5) * 0.4);
            flat(
                m,
                q,
                0.76,
                0.365,
                0.004,
                k[(i * 7 + j * 13 + i * j % 11) as usize % 5],
            );
        }
    }
}
/// Square slabs of about `size`, in four shades of `k`.
pub(super) fn slabs(m: &mut Mesh, from: V, to: V, size: f32, k: [u32; 4]) {
    let (w, d) = (to.0 - from.0, to.1 - from.1);
    let (nx, nz) = ((w / size).round().max(1.), (d / size).round().max(1.));
    let (sx, sz) = (w / nx, d / nz);
    for j in 0..nz as usize {
        for i in 0..nx as usize {
            let q = from + V((i as f32 + 0.5) * sx, (j as f32 + 0.5) * sz);
            flat(
                m,
                q,
                sx - 0.04,
                sz - 0.04,
                0.004,
                k[(i * 5 + j * 3 + i * j) % 4],
            );
        }
    }
}
/// Brick, bronze and iron diamond let into the pavement.
pub(super) fn diamond(m: &mut Mesh, q: V) {
    for (r, y, k) in [
        (0.72, 0.012, 0x8a5345),
        (0.5, 0.019, 0xc2a676),
        (0.3, 0.026, 0x4d3a36),
    ] {
        m.quad(
            [V(-r, 0.), V(0., r), V(r, 0.), V(0., -r)].map(|v| pt(q + v, y)),
            k,
            1.,
        );
    }
}
/// Petals and leaves blown from the baskets, `n` over a field of `half` size.
pub(super) fn petals(m: &mut Mesh, n: usize, half: V) {
    for i in 0..n {
        let q = V(
            ((i * 3911 % 5501) as f32 / 2750.5 - 1.) * half.0,
            ((i * 2203 % 4207) as f32 / 2103.5 - 1.) * half.1,
        );
        let v = V(0.09, 0.).rot(i as f32);
        let k = [0xe08aa4, 0xe9dcc2, 0xa8843c, 0x6f8a4a][i % 4];
        m.rigid(pt(q, 0.), |m| m.line(q - v, q + v, 0.05, 0.1, k));
    }
}
pub(super) fn manhole(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0.006, 0.008, 0.55, 0x4a4643, 20);
        m.ring(q, 0.022, 0.42, 0.06, 0x2c2a2a, 16);
    });
}
pub(super) const FLAGS: [u32; 4] = [0x9a8a7a, 0x8d7f73, 0xa69581, 0x93857c];
fn paving(m: &mut Mesh) {
    bricks(m, V(-28., -10.), V(28., 14.));
    slabs(m, V(-28.5, -20.4), V(28.5, -10.2), 1.48, FLAGS);
    slabs(m, V(-28.5, 14.6), V(28.5, 26.3), 1.48, FLAGS);
    for z in [-10.15, 14.3] {
        m.line(V(-28.4, z), V(28.4, z), 0.012, 0.36, 0xc9bba6);
        m.line(
            V(-28.4, z + z.signum() * -0.3),
            V(28.4, z + z.signum() * -0.3),
            0.018,
            0.12,
            0x4d3a36,
        );
    }
    for s in [-1., 1.] {
        // 14th and 15th Streets, with crossings, kerbs and parked cars.
        flat(m, V(s * 33.9, 0.), 10.6, 120., 0.004, 0x4f4a44);
        flat(m, V(s * 43., 0.), 7.6, 120., 0.004, 0x8d7f73);
        m.line(V(s * 28.4, -60.), V(s * 28.4, 60.), 0.02, 0.9, 0xb5a692);
        m.line(V(s * 39.2, -60.), V(s * 39.2, 60.), 0.02, 0.3, 0xc9bba6);
        for i in 0..13 {
            let z = -9. + i as f32 * 1.9;
            m.line(V(s * 29.1, z), V(s * 30.9, z), 0.014, 0.8, PAINT);
        }
        for i in -9..=9 {
            let z = i as f32 * 5.;
            m.line(V(s * 34.6, z), V(s * 34.6, z + 2.2), 0.014, 0.14, GOLD);
        }
        for (i, z) in [-38., -29., -17., -10.5, 6., 13., 27., 35.]
            .into_iter()
            .enumerate()
        {
            let k =
                [0x23486c, 0x8e2320, 0xb9c2c8, 0x35564a, 0xd9d2c0][(i + usize::from(s > 0.)) % 5];
            street::car(m, V(s * 37.5, z), V(0., s), k, 0., false);
        }
    }
    // Brick courses let into both pavements.
    for z in [-18.9, -13.1, -12.7, 15.9, 21.7, 22.1] {
        m.line(V(-28., z), V(28., z), 0.012, 0.2, 0x8a5345);
    }
    for i in -6..=6 {
        for z in [-16., 18.8] {
            diamond(m, V(i as f32 * 4.4, z));
        }
    }
    petals(m, 260, V(27.5, 21.));
    for q in [V(4.5, 1.5), V(-22., 5.5), V(15., 2.), V(-5., -8.)] {
        manhole(m, q);
    }
}
/// Pictures from the chalk art festival, each on a primed square.
pub(super) fn chalk(m: &mut Mesh, [dusk, bloom, wheel, flag]: [V; 4]) {
    let fan = |m: &mut Mesh, q: V, r: f32, y: f32, k: u32| {
        for i in 0..28 {
            let v = |i: usize| q + V(r, 0.).rot(i as f32 * TAU / 28.);
            m.tri(pt(q, y), pt(v(i), y), pt(v(i + 1), y), k, 1.);
        }
    };
    let petal = |m: &mut Mesh, q: V, d: V, l: f32, w: f32, y: f32, k: u32| {
        let s = V(-d.1, d.0) * w;
        m.quad(
            [q, q + d * l * 0.6 + s, q + d * l, q + d * l * 0.6 - s].map(|v| pt(v, y)),
            k,
            1.,
        );
    };
    let sheet = |m: &mut Mesh, q: V, w: f32, d: f32, k: u32| {
        flat(m, q, w, d, 0.008, 0xe9e2d2);
        flat(m, q, w - 0.3, d - 0.3, 0.014, k);
    };
    // Sunset over the Front Range.
    let q = dusk;
    flat(m, q, 7.2, 5., 0.008, 0xe9e2d2);
    for (i, k) in [0x5a5e94, 0x7d68a0, 0xb06c98, 0xd97f7c, 0xe6a56c, 0xecc983]
        .into_iter()
        .enumerate()
    {
        flat(m, q + V(0., -2.04 + i as f32 * 0.616), 6.9, 0.616, 0.014, k);
    }
    fan(m, q + V(1., 0.1), 0.9, 0.02, 0xfff0a8);
    for (i, (x, w, h)) in [
        (-2.3, 1.15, 1.9),
        (0.1, 1.5, 1.5),
        (2.2, 1.25, 2.2),
        (-1., 1.3, 1.1),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.026 + i as f32 * 0.006;
        let g = |a: f32, b: f32| pt(q + V(x + a, 1.35 - b), y);
        let k = [0x6674a4, 0x515e90, 0x7284b2, 0x47537f][i];
        let (l, c) = (w * 0.3, h * 0.7);
        m.quad([g(-w, 0.), g(w, 0.), g(l, c), g(-l, c)], k, 1.);
        m.tri(g(-l, c), g(l, c), g(0., h), 0xf4f2ff, 1.);
    }
    flat(m, q + V(0., 1.85), 6.9, 1., 0.014, 0x68a07e);
    // The state flower, a blue columbine.
    let q = bloom;
    sheet(m, q, 7.2, 5., 0x3f7275);
    for i in 0..26 {
        let v = V(
            (i * 37 % 65) as f32 / 10. - 3.2,
            (i * 53 % 43) as f32 / 10. - 2.1,
        );
        fan(m, q + v, 0.09, 0.02, 0xbfe6d2);
    }
    for (c, s) in [(q, 1.), (q + V(-2.4, -1.2), 0.5), (q + V(2.4, 1.1), 0.55)] {
        for i in 0..5 {
            let d = V(0., -1.).rot(i as f32 * TAU / 5.);
            petal(m, c, d, 2.2 * s, 0.62 * s, 0.026, 0x7480cc);
            petal(m, c, d.rot(TAU / 10.), 1.45 * s, 0.5 * s, 0.032, 0xf6f4ff);
        }
        fan(m, c, 0.42 * s, 0.038, 0xffd84a);
    }
    // A mandala, and the C from the state flag.
    let q = wheel;
    sheet(m, q, 4.8, 4.6, 0x6f4d7a);
    for (i, (n, l, w, k)) in [
        (16, 2.1, 0.24, 0xe09f64),
        (12, 1.75, 0.3, 0xd46f8b),
        (8, 1.3, 0.3, 0x46c4b4),
        (8, 0.8, 0.22, 0xffe08a),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..n {
            let d = V(1., 0.).rot((j as f32 + i as f32 * 0.5) * TAU / n as f32);
            petal(m, q, d, l, w, 0.02 + i as f32 * 0.006, k);
        }
    }
    let q = flag;
    sheet(m, q, 4.8, 4.6, 0x4a6ba4);
    flat(m, q, 4.5, 1.5, 0.02, 0xf4f0e6);
    for i in 3..29 {
        let v = |i: i32| q + V(1.15, 0.).rot(i as f32 * TAU / 32.);
        m.line(v(i), v(i + 1), 0.026, 0.6, 0xc04b55);
    }
    fan(m, q, 0.82, 0.032, 0xffc933);
    // Brick joints and scuffs show through, as they do under real chalk.
    for (q, w, d) in [
        (dusk, 7.2, 5.),
        (bloom, 7.2, 5.),
        (wheel, 4.8, 4.6),
        (flag, 4.8, 4.6),
    ] {
        for j in 0..=(d / 0.4) as i32 {
            let z = ((q.1 - d / 2.) / 0.4).ceil() * 0.4 + j as f32 * 0.4;
            if z < q.1 + d / 2. {
                m.line(
                    V(q.0 - w / 2., z),
                    V(q.0 + w / 2., z),
                    0.05,
                    0.035,
                    0x6e4b42,
                );
            }
            for i in 0..(w / 0.8) as i32 {
                let x = q.0 - w / 2. + 0.2 + i as f32 * 0.8 + if j % 2 == 0 { 0. } else { 0.4 };
                if z + 0.4 < q.1 + d / 2. {
                    m.line(V(x, z), V(x, z + 0.4), 0.05, 0.03, 0x6e4b42);
                }
            }
        }
        for i in 0..30 {
            let v = V(
                (i * 37 % 89) as f32 / 89. - 0.5,
                (i * 53 % 97) as f32 / 97. - 0.5,
            );
            let c = q + V(v.0 * w * 0.98, v.1 * d * 0.98);
            m.line(c, c + V(0.22, 0.1 * (i as f32).sin()), 0.05, 0.05, 0x6e4b42);
        }
    }
    // Sticks of chalk left by the artists.
    for i in 0..24 {
        let c = [
            dusk + V(-4.1, -2.),
            bloom + V(4.1, 2.),
            wheel + V(3., 1.4),
            flag + V(2.9, -1.),
        ][i % 4];
        let v = V((i as f32 * 2.1).sin() * 0.5, (i as f32 * 3.7).cos() * 0.5);
        m.oriented(
            pt(c + v, 0.04),
            [0.26, 0.05, 0.06],
            [0xf0477c, 0xf4b32c, 0x46c4b4, 0xf4f2ff, 0x6a78e8][i % 5],
            V(1., 0.).rot(i as f32),
        );
    }
}
/// The whole north side of the square, with its front at `z`.
pub(super) fn square(m: &mut Mesh, z: f32) {
    let front = Face {
        o: V(0., z),
        a: V(1., 0.),
    };
    for (i, h) in BLOCK.iter().enumerate() {
        house(m, &front, h);
        core(m, &front, h, 12., if i == 0 { 0.44 } else { 0. });
    }
    arcade(m, &front);
    // Clipped bay trees and menu boards against the wall.
    for i in 0..22 {
        let u = -27.4 + i as f32 * 2.6;
        if u.abs() < 3.6 {
            continue;
        }
        let q = V(u, z + 0.42);
        m.rigid(pt(q, 0.), |m| {
            if i % 4 == 1 {
                m.bx(pt(q, 0.55), [0.62, 1., 0.1], 0x603e26);
                m.bx(pt(q + V(0., 0.05), 0.6), [0.5, 0.78, 0.06], IRON);
                for j in 0..4 {
                    let k = [0xf4f2ff, 0xf4b32c, 0xf0477c][(i as usize + j) % 3];
                    m.bx(
                        pt(q + V(0., 0.09), 0.84 - j as f32 * 0.15),
                        [0.34, 0.04, 0.02],
                        k,
                    );
                }
            } else {
                m.drum(q, 0., 0.42, 0.24, 0x7a4a3a, 10);
                tube(m, pt(q, 0.4), pt(q, 0.9), 0.04, 0.04, 0x603e26, 5);
                super::cheesman::shrub(m, q, 0.78, 1.22, LEAVES);
                super::cheesman::shrub(m, q, 1.28, 0.84, LEAVES);
            }
        });
    }
    for (u, y, text, size) in [
        (-22.9, 3.55, "GRANITE BUILDING", 0.068),
        (-8.9, 3.5, "GALLUP-STANBURY", 0.046),
        (22.9, 3.42, "LINCOLN HALL", 0.075),
    ] {
        denver::lettering(m, front.p(u, y, 0.37), V(1., 0.), text, size, 0xe8b468);
    }
    // The granite corner shows a second front to 15th Street.
    let side = House {
        u: 0.,
        w: 12.2,
        ..BLOCK[0]
    };
    house(
        m,
        &Face {
            o: V(-28.4, z - 6.1),
            a: V(0., 1.),
        },
        &side,
    );
}
pub(super) fn furniture(m: &mut Mesh, Cover(p, r, k): Cover) {
    match k {
        22 if p.0 == 0. && r.0 < 2. => street_clock(m, p, r),
        22 if r.1 > r.0 => trough(m, p, r),
        22 => hedge(m, p, r),
        23 if p.0 == 0. => carriage(m, p),
        23 => barrels(m, p, r),
        24 => stand(m, p, r, "FLOWERS", BLOOMS, 0xb8354a),
        25 if r.0 < 2. => umbrella(m, p, r),
        25 => conservatory(m, p, r),
        _ => {}
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    paving(m);
    chalk(
        m,
        [V(10.5, 11.), V(-10.5, 11.), V(-12.4, -7.), V(12.4, -7.)],
    );
    square(m, FRONT);
    // Across the east street the fronts face us.
    let east = Face {
        o: V(43.4, 0.),
        a: V(0., 1.),
    };
    for (i, u) in [-26.5, -17., -7.5, 2., 11.5, 21.].into_iter().enumerate() {
        let h = House {
            u,
            w: 9.4,
            ..BLOCK[[1, 5, 4, 2, 3][i % 5]]
        };
        house(m, &east, &h);
        core(m, &east, &h, 10., 0.);
    }
    for i in -5_i32..=5 {
        let x = i as f32 * 10.6;
        let h = 3.6 + ((i + 9) * 7 % 5) as f32 * 0.32;
        if i.abs() != 3 {
            roofs(m, V(x, 34.5), 10.2, 13., h, (i + 6) as usize);
        }
        // Room for the two towers on the west side.
        if !(0..=2).contains(&i) {
            roofs(m, V(-49.5, x), 12., 10.2, h, (i + 8) as usize);
        }
        // Office blocks beyond the alley.
        if i.abs() != 4 {
            let (tall, w) = (8. + ((i + 7) * 5 % 7) as f32 * 1.6, 8.6);
            m.bx([x, tall / 2., -52.], [w, tall, 9.], 0x4e5562);
            let f = Face {
                o: V(x, -47.5),
                a: V(1., 0.),
            };
            for j in 0..(tall / 1.9) as i32 {
                f.pane(
                    m,
                    [0., 1.4 + j as f32 * 1.9, 0.03],
                    w - 0.8,
                    1.15,
                    GLASS,
                    1.,
                );
            }
        }
    }
    // West of 14th Street, so that their tops reach the picture without
    // ever standing between the camera and the ground people fight on.
    clock_tower(m, V(-46.6, 4.));
    cash_register(m, V(-49.5, 20.));
    gateway(m, FRONT + 1.1);
    canopy(m, &WIRES);
    for x in [-19.6, 19.6, -26.8, 26.8] {
        lamp(m, V(x, -18.6));
        lamp(m, V(x * 0.93, 23.7));
    }
    for x in [-4.9, 4.9] {
        lamp(m, V(x, 14.9));
        models::tree(m, V(x * 2.2, 24.6), 1.05);
        models::tree(m, V(x * 4.6, 24.8), 0.95);
    }
    for z in [-14., -3., 8., 19., 30.] {
        models::tree(m, V(40.9, z), 1.3);
        models::tree(m, V(-41.2, z + 2.), 1.);
    }
    for &c in layout {
        furniture(m, c);
    }
}
/// State flags and bunting stir under the bulbs. The gas lanterns flicker.
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    flags(m, t, &WIRES);
    lanterns(m, lights, t, FRONT);
}
pub(super) fn flags(m: &mut Mesh, t: f32, w: &Wires) {
    const BLUE: u32 = 0x1c4fae;
    for i in 0..12 {
        let along = [0.03, 0.1][(i % 2) as usize];
        let [x, y, z] = w.at(i + 1, along);
        let sway = |v: f32| {
            (
                (t * 1.7 + x + v * 2.2).sin() * 0.16 * v,
                (t * 1.1 + x).sin() * 0.05 * v,
            )
        };
        let at = |u: f32, v: f32, d: f32| {
            let (a, b) = sway(v);
            [x + u + b, y - 0.08 - v, z + a + d]
        };
        m.rigid([x, y, z], |m| {
            for (j, k) in [BLUE, 0xf2eee2, BLUE].into_iter().enumerate() {
                let (a, b) = (j as f32 * 0.36, (j + 1) as f32 * 0.36);
                m.quad(
                    [
                        at(-0.85, b, 0.),
                        at(0.85, b, 0.),
                        at(0.85, a, 0.),
                        at(-0.85, a, 0.),
                    ],
                    k,
                    1.,
                );
            }
            let ring = |j: i32, r: f32, d: f32| {
                let (s, c) = (j as f32 * TAU / 16.).sin_cos();
                at(-0.12 + c * r, 0.54 - s * r, d)
            };
            for j in 0..16 {
                if (2..14).contains(&j) {
                    m.quad(
                        [
                            ring(j, 0.22, 0.03),
                            ring(j + 1, 0.22, 0.03),
                            ring(j + 1, 0.38, 0.03),
                            ring(j, 0.38, 0.03),
                        ],
                        0xc8202f,
                        1.,
                    );
                }
                m.tri(
                    at(-0.12, 0.54, 0.03),
                    ring(j, 0.2, 0.03),
                    ring(j + 1, 0.2, 0.03),
                    GOLD,
                    1.,
                );
            }
        });
    }
}
pub(super) fn lanterns(m: &mut Mesh, lights: &mut Vec<Light>, t: f32, z: f32) {
    for s in [-1., 1.] {
        let k = 0.8 + 0.14 * (t * 11. + s).sin() + 0.06 * (t * 27.).sin();
        let q = V(s * 2.95, z + 0.72);
        m.glow(|m| ball(m, pt(q, 2.3 + 0.03 * k), 0.09 * k, 0xffd070, 5));
        lights.push(light::light(q + V(0., 0.6), 2.4, 6., 0xffa040, 12. * k));
    }
}
