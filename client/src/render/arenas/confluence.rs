use super::denver::lettering;
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "Cherry Creek & South Platte",
    focus: V(-9.5, -29.),
    reach: 33.,
    ground: 0x77aa52,
    env,
    signs: &[],
    build,
    live,
};
pub(super) const RED: u32 = 0xa85440;
pub(super) const DARK_RED: u32 = 0x904c39;
pub(super) const CONCRETE: u32 = 0xcfc7b8;
pub(super) const PALE: u32 = 0xe2dccd;
pub(super) const SHADE: u32 = 0x8f897e;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const FRAME: u32 = 0x2f4a40;
pub(super) const SAND: u32 = 0xe0c48f;
pub(super) const DEEP: u32 = 0x428c9c;
pub(super) const SHALLOW: u32 = 0xb8efed;
pub(super) const FOAM: u32 = 0xf6fbfa;
pub(super) const STEEL: u32 = 0x7a4632;
pub(super) const CREAM: u32 = 0xffedc9;
pub(super) const TIMBER: u32 = 0xbb7244;
pub(super) const TOYS: [u32; 7] = [
    0xe8452c, 0xf5b81f, 0x1f7fc4, 0x3fa65a, 0xf07a22, 0x18a3a8, 0xc93d7d,
];
// Flat layers from the bottom up. All stay under the blood and the team rings.
pub(super) const PAVING: f32 = 0.004;
pub(super) const JOINT: f32 = 0.01;
pub(super) const PATH: f32 = 0.016;
pub(super) const MARK: f32 = 0.022;
pub(super) const BANK: f32 = 0.028;
pub(super) const EDGE: f32 = 0.034;
pub(super) const WET: f32 = 0.04;
pub(super) const RIPPLE: f32 = 0.046;
pub(super) const SPRAY: f32 = 0.052;

/// Early afternoon in July, with the sun over the river.
fn env() -> Env {
    Env {
        sun: light::toward(-0.72, 1.15, 0.42),
        sun_color: [6.9, 6.0, 4.6],
        sky: [0.52, 0.78, 1.15],
        ground: [0.30, 0.27, 0.19],
        backdrop: [0.03, 0.045, 0.055],
        exposure: 0.54,
        wet: 0.,
        lamps: 0.,
        haze: 0.,
        tints: [[0.96, 1.0, 1.06], [1.04, 1.0, 0.94]],
    }
}

/// x, z and width along each course. The arms are Cherry Creek and the Platte.
/// They join in a Y below the plaza and leave down the middle.
pub(super) type Course = [(f32, f32, f32)];
pub(super) const ARM: &Course = &[
    (70., -58., 9.),
    (44., -30., 8.4),
    (31.5, -17.5, 7.6),
    (20.5, -11.6, 7.),
    (11., -7.4, 6.8),
    (4.4, -2.4, 7.2),
    (0., 5., 7.6),
];
pub(super) const STEM: &Course = &[
    (0., -1.6, 4.),
    (0., 4.5, 8.6),
    (0., 14., 9.2),
    (0.6, 26., 10.),
    (-1.5, 42., 11.),
    (0., 66., 12.),
];
pub(super) const TRAIL: &Course = &[
    (70., -8., 2.6),
    (38., -4.5, 2.6),
    (27., -2.4, 2.6),
    (19., 0.6, 2.6),
    (14., 7.4, 2.6),
    (12.4, 15., 2.6),
    (13.4, 25., 2.6),
    (15., 66., 2.6),
];
/// Point, direction and width at `u` from 0 to 1. `side` mirrors it.
pub(super) fn flow(c: &Course, side: f32, u: f32) -> (V, V, f32) {
    let n = c.len() - 1;
    let f = u.clamp(0., 0.9999) * n as f32;
    let (i, t) = (f as usize, f.fract());
    let k = [c[i.saturating_sub(1)], c[i], c[i + 1], c[(i + 2).min(n)]];
    let curve = |a: [f32; 4]| {
        let (b, c, d) = (
            a[2] - a[0],
            2. * a[0] - 5. * a[1] + 4. * a[2] - a[3],
            3. * a[1] - a[0] - 3. * a[2] + a[3],
        );
        (
            a[1] + 0.5 * t * (b + t * (c + t * d)),
            0.5 * (b + t * (2. * c + 3. * t * d)),
        )
    };
    let (x, dx) = curve(k.map(|p| p.0 * side));
    let (z, dz) = curve(k.map(|p| p.1));
    (V(x, z), V(dx, dz).unit(), curve(k.map(|p| p.2)).0)
}
/// Paint along a course. Edges are a share of the half width plus a distance.
pub(super) fn strip(
    m: &mut Mesh,
    c: &Course,
    side: f32,
    a: (f32, f32),
    b: (f32, f32),
    y: f32,
    k: u32,
) {
    let n = (c.len() - 1) * 9;
    let edge = |i: usize, e: (f32, f32)| {
        let (p, d, w) = flow(c, side, i as f32 / n as f32);
        // Water never keeps to a ruler.
        let f = i as f32;
        let wave = if y == WET {
            0.3 * (f * 0.9).sin() + 0.2 * (f * 2.3 + e.0).sin()
        } else {
            0.
        };
        pt(p + V(-d.1, d.0) * (e.0 * (w * 0.5 + wave) + e.1), y)
    };
    for i in 0..n {
        m.quad(
            [edge(i, a), edge(i + 1, a), edge(i + 1, b), edge(i, b)],
            k,
            1.,
        );
    }
}
pub(super) fn whole(m: &mut Mesh, c: &Course, side: f32, grow: f32, y: f32, k: u32) {
    strip(m, c, side, (-1., -grow), (1., grow), y, k);
}
/// A streak that tapers at both ends.
pub(super) fn fleck(m: &mut Mesh, q: V, half: V, w: f32, y: f32, k: u32) {
    let v = V(-half.1, half.0).unit() * w;
    let p = [
        half * -1.,
        half * -0.4 + v,
        half * 0.45 + v,
        half,
        half * 0.45 - v,
        half * -0.4 - v,
    ];
    let p = p.map(|o| pt(q + o, y));
    m.quad([p[0], p[1], p[2], p[3]], k, 1.);
    m.quad([p[0], p[3], p[4], p[5]], k, 1.);
}
/// Draw something at another spot, `by` further along.
pub(super) fn moved(m: &mut Mesh, by: V, f: impl FnOnce(&mut Mesh)) {
    let (verts, models, rigid) = (m.0.len(), m.1.len(), m.3.len());
    f(m);
    for v in m.0[verts..].chunks_exact_mut(6) {
        v[0] += by.0;
        v[2] += by.1;
    }
    for i in &mut m.1[models..] {
        i.data[3] += by.0;
        i.data[11] += by.1;
    }
    for (_, at) in &mut m.3[rigid..] {
        *at = plus(*at, pt(by, 0.));
    }
}
/// Steady noise from 0 to 1.
pub(super) fn hash(i: usize, j: usize) -> f32 {
    ((i as f32 * 12.9898 + j as f32 * 78.233).sin() * 43758.547)
        .fract()
        .abs()
}

/// An upright face. `u` runs along it, `y` up, `d` out of it.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub o: V,
    pub along: V,
    pub out: V,
}
impl Face {
    pub(super) fn at(&self, u: f32, y: f32, d: f32) -> Pt {
        pt(self.o + self.along * u + self.out * d, y)
    }
    pub(super) fn panel(
        &self,
        m: &mut Mesh,
        (u, y): (f32, f32),
        (w, h): (f32, f32),
        d: f32,
        k: u32,
    ) {
        let (w, h) = (w / 2., h / 2.);
        m.quad(
            [
                self.at(u - w, y - h, d),
                self.at(u + w, y - h, d),
                self.at(u + w, y + h, d),
                self.at(u - w, y + h, d),
            ],
            k,
            1.,
        );
    }
    /// Sticks out by `d`.
    pub(super) fn block(
        &self,
        m: &mut Mesh,
        (u, y): (f32, f32),
        (w, h): (f32, f32),
        d: f32,
        k: u32,
    ) {
        m.oriented(self.at(u, y, d / 2.), [w, h, d], k, self.along);
    }
    /// Curved band between radius `r` and `r + w`, standing `d` proud.
    pub(super) fn band(
        &self,
        m: &mut Mesh,
        c: (f32, f32),
        (r, w): (f32, f32),
        turn: (f32, f32),
        d: f32,
        k: u32,
    ) {
        let n = ((turn.1 - turn.0) * r.sqrt() * 4.5).ceil().max(6.) as usize;
        let p = |i: usize, r: f32, d: f32| {
            let a = turn.0 + (turn.1 - turn.0) * i as f32 / n as f32;
            self.at(c.0 + r * a.cos(), c.1 + r * a.sin(), d)
        };
        for i in 0..n {
            let j = i + 1;
            m.quad(
                [p(i, r, d), p(j, r, d), p(j, r + w, d), p(i, r + w, d)],
                k,
                1.,
            );
            m.quad([p(i, r, 0.), p(j, r, 0.), p(j, r, d), p(i, r, d)], k, 0.7);
            let o = r + w;
            m.quad([p(i, o, 0.), p(j, o, 0.), p(j, o, d), p(i, o, d)], k, 1.);
        }
    }
    /// Glass under an arch with fanlight bars and a brick surround.
    /// `h` is the straight part, so zero gives a half-round window.
    pub(super) fn arched(&self, m: &mut Mesh, u: f32, sill: f32, w: f32, h: f32, trim: u32) {
        let (r, spring) = (w / 2., sill + h);
        if h > 0. {
            self.panel(m, (u, sill + h / 2.), (w, h), 0.03, GLASS);
            for s in [-1., 1.] {
                self.block(m, (u + s * (r + 0.08), sill + h / 2.), (0.16, h), 0.2, trim);
            }
            let rows = (h / 0.62).round().max(1.) as i32;
            for j in 1..=rows {
                let y = sill + h * j as f32 / rows as f32;
                self.panel(m, (u, y), (w, 0.07), 0.07, CREAM);
            }
            for x in [-0.34, 0., 0.34] {
                let bar = if x == 0. { 0.09 } else { 0.05 };
                self.panel(m, (u + x * w * 0.75, sill + h / 2.), (bar, h), 0.075, CREAM);
            }
        }
        self.fan(m, (u, spring), r, PI);
        self.band(m, (u, spring), (r, 0.2), (0., PI), 0.22, trim);
        self.block(m, (u, sill - 0.07), (w + 0.36, 0.15), 0.3, CONCRETE);
    }
    /// Glass with bars like the spokes of a wheel.
    pub(super) fn fan(&self, m: &mut Mesh, (u, y): (f32, f32), r: f32, turn: f32) {
        let n = (turn * 5.) as usize;
        let p = |a: f32, r: f32, d: f32| self.at(u + r * a.cos(), y + r * a.sin(), d);
        for i in 0..n {
            let a = |i: usize| turn * i as f32 / n as f32;
            m.tri(
                p(0., 0., 0.03),
                p(a(i), r, 0.03),
                p(a(i + 1), r, 0.03),
                GLASS,
                1.,
            );
        }
        for i in 1..(turn / PI * 5.) as usize + 1 {
            let a = i as f32 * PI / 5.;
            let g = 0.035 / r;
            m.quad(
                [
                    p(a - g * 3., r * 0.3, 0.07),
                    p(a - g, r, 0.07),
                    p(a + g, r, 0.07),
                    p(a + g * 3., r * 0.3, 0.07),
                ],
                CREAM,
                1.,
            );
        }
        self.band(m, (u, y), (r * 0.3, 0.06), (0., turn), 0.08, CREAM);
    }
    pub(super) fn round(&self, m: &mut Mesh, c: (f32, f32), r: f32) {
        self.fan(m, c, r, TAU);
        self.band(m, c, (r, 0.24), (0., TAU), 0.24, DARK_RED);
    }
    pub(super) fn sign(
        &self,
        m: &mut Mesh,
        (u, y): (f32, f32),
        d: f32,
        text: &str,
        size: f32,
        k: u32,
    ) {
        lettering(m, self.at(u, y, d), self.along, text, size, k);
    }
}
pub(super) fn south(x: f32, z: f32) -> Face {
    Face {
        o: V(x, z),
        along: V(1., 0.),
        out: V(0., 1.),
    }
}
pub(super) fn west(x: f32, z: f32) -> Face {
    Face {
        o: V(x, z),
        along: V(0., 1.),
        out: V(-1., 0.),
    }
}

/// A closed boat shape. `blunt` near 0 is square, 1 is a pointed kayak.
pub(super) fn hull(m: &mut Mesh, c: Pt, d: V, (l, w, h): (f32, f32, f32), blunt: f32, k: u32) {
    let n = 8;
    let side = V(-d.1, d.0);
    let p = |i: usize, j: usize| {
        let t = i as f32 / n as f32 * 2. - 1.;
        let r = (1. - t.abs().powf(2.2))
            .max(0.)
            .powf(0.25 + blunt * 0.5)
            .max(0.05);
        let (s, y) = [
            (-1., 0.25),
            (-0.55, 0.5),
            (0.55, 0.5),
            (1., 0.25),
            (0.6, -0.5),
            (-0.6, -0.5),
        ][j % 6];
        let rise = blunt * 0.35 * h * t.abs().powi(3);
        let q = d * (t * l * 0.5) + side * (s * w * 0.5 * r);
        plus(c, pt(q, y * h * (0.4 + 0.6 * r) + rise))
    };
    for i in 0..n {
        for j in 0..6 {
            let shade = if j == 1 { 1. } else { 0.86 };
            m.quad(
                [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)],
                k,
                shade,
            );
        }
    }
}
pub(super) fn kayak(m: &mut Mesh, c: Pt, d: V, l: f32, k: u32) {
    hull(m, c, d, (l, 0.72, 0.42), 1., k);
    // Cockpit rim and seat.
    m.oriented(plus(c, [0., 0.2, 0.]), [l * 0.24, 0.05, 0.42], 0x22262a, d);
}
pub(super) fn torus(m: &mut Mesh, c: Pt, r: f32, w: f32, k: u32) {
    let p = |i: usize, j: usize| {
        let a = i as f32 * TAU / 14.;
        let (s, co) = (j as f32 * TAU / 6.).sin_cos();
        plus(c, pt(V(r + w * co, 0.).rot(a), w * s))
    };
    for i in 0..14 {
        for j in 0..6 {
            let shade = if i % 7 < 2 { 1.25 } else { 1. };
            m.quad(
                [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)],
                k,
                shade,
            );
        }
    }
}
/// A weathered boulder that fills its footprint and is flat enough to stand on.
pub(super) fn boulder(m: &mut Mesh, c: V, r: V, h: f32, k: u32) {
    const N: usize = 14;
    let levels = [
        (0., 0.97),
        (0.3, 1.06),
        (0.66, 0.98),
        (0.9, 0.84),
        (1., 0.62),
    ];
    let p = |i: usize, j: usize| {
        let (y, s) = levels[i];
        let v = V(1., 0.).rot((j % N) as f32 * TAU / N as f32);
        // Between an ellipse and a box, so the corners give real cover.
        let q = (v.0.abs().powf(3.4) + v.1.abs().powf(3.4)).powf(-1. / 3.4);
        let rough = 1. + 0.09 * (hash(j % N + i * 31, (c.0 * 7. + c.1 * 3.) as usize) - 0.5);
        let q = q * s * rough;
        [c.0 + v.0 * r.0 * q, h * y, c.1 + v.1 * r.1 * q]
    };
    for j in 0..N {
        for i in 0..4 {
            let shade = 0.82 + 0.28 * hash(i * 17 + j, h as usize + 5);
            m.quad(
                [p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)],
                k,
                shade,
            );
        }
        m.tri(p(4, j), p(4, j + 1), [c.0, h, c.1], k, 1.06);
    }
}
pub(super) fn pebble(m: &mut Mesh, c: V, r: f32, h: f32, k: u32) {
    let p = |j: usize, s: f32, y: f32| pt(c + V(r * s, 0.).rot(j as f32 * TAU / 6. + c.0), y);
    for j in 0..6 {
        let shade = 0.85 + 0.2 * hash(j, c.1.abs() as usize);
        m.quad(
            [
                p(j, 1., 0.),
                p(j + 1, 1., 0.),
                p(j + 1, 0.7, h),
                p(j, 0.7, h),
            ],
            k,
            shade,
        );
        m.tri(p(j, 0.7, h), p(j + 1, 0.7, h), pt(c, h * 1.1), k, 1.05);
    }
}
/// Bluestem and yucca that thrive on the banks.
pub(super) fn tuft(m: &mut Mesh, c: V, h: f32) {
    for i in 0..7 {
        let v = V(1., 0.).rot(i as f32 * 0.9 + c.0 * 3.);
        let side = V(-v.1, v.0) * 0.07;
        let k = [0xadcd62, 0x629740, 0xc9b56a][i % 3];
        let tip = pt(
            c + v * (0.34 * h),
            h * (0.75 + 0.25 * hash(i, c.1.abs() as usize)),
        );
        m.tri(
            pt(c + v * 0.06 + side, 0.),
            pt(c + v * 0.06 - side, 0.),
            tip,
            k,
            1.,
        );
    }
}
pub(super) fn person(m: &mut Mesh, c: Pt, d: V, shirt: u32, seated: bool) {
    m.rigid(c, |m| figure(m, c, d, shirt, seated));
}
pub(super) fn figure(m: &mut Mesh, c: Pt, d: V, shirt: u32, seated: bool) {
    let skin = [0xd9a27c, 0x8a5a3c, 0xf0c4a0][(shirt % 3) as usize];
    let up = |y: f32, f: f32| plus(c, pt(d * f, y));
    let hip = if seated { 0.12 } else { 0.85 };
    if seated {
        m.oriented(up(0.12, 0.4), [0.8, 0.18, 0.32], skin, d);
    } else {
        for s in [-1., 1.] {
            let q = V(-d.1, d.0) * (0.12 * s) + d * (0.16 * s);
            m.oriented(plus(c, pt(q, 0.43)), [0.17, 0.86, 0.15], 0x35506e, d);
        }
    }
    m.oriented(up(hip + 0.33, 0.), [0.28, 0.66, 0.46], shirt, d);
    m.oriented(up(hip + 0.42, 0.12), [0.4, 0.13, 0.64], skin, d);
    m.oriented(up(hip + 0.84, 0.02), [0.26, 0.3, 0.25], skin, d);
    m.oriented(
        up(hip + 1.02, 0.03),
        [0.36, 0.1, 0.32],
        TOYS[(shirt / 7 % 7) as usize],
        d,
    );
}
pub(super) fn cyclist(m: &mut Mesh, q: V, d: V, k: u32) {
    let at = |f: f32, y: f32| pt(q + d * f, y);
    let side = V(-d.1, d.0) * 0.03;
    for f in [-0.55, 0.55] {
        for i in 0..10 {
            let p = |i: usize, r: f32, s: V| {
                let v = V(r, 0.).rot(i as f32 * TAU / 10.);
                plus(at(f + v.0, 0.36 + v.1), pt(s, 0.))
            };
            m.quad(
                [
                    p(i, 0.35, side),
                    p(i + 1, 0.35, side),
                    p(i + 1, 0.27, side),
                    p(i, 0.27, side),
                ],
                0x1d2226,
                1.,
            );
        }
    }
    m.oriented(at(0., 0.66), [0.9, 0.07, 0.07], k, d);
    m.oriented(at(0.5, 0.8), [0.07, 0.6, 0.4], k, d);
    figure(m, at(-0.12, 0.72), d, k, true);
}
/// Post and rail along a line.
pub(super) fn railing(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    let (l, d) = ((b - a).len(), (b - a).unit());
    let n = (l / 1.4).ceil() as i32;
    for h in [0.35, 0.65, 0.98] {
        m.oriented(pt((a + b) * 0.5, y + h), [l, 0.05, 0.05], k, d);
    }
    for i in 0..=n {
        m.oriented(
            pt(a + d * (l * i as f32 / n as f32), y + 0.5),
            [0.07, 1., 0.07],
            k,
            d,
        );
    }
}
pub(super) fn umbrella(m: &mut Mesh, c: V, y: f32, k: u32) {
    m.bx(pt(c, y + 1.2), [0.07, 2.4, 0.07], CREAM);
    m.drum(c, y + 0.7, 0.07, 0.5, CREAM, 12);
    let p = |i: usize| pt(c + V(1.25, 0.).rot(i as f32 * TAU / 8. + 0.4), y + 2.05);
    for i in 0..8 {
        m.tri(
            p(i),
            p(i + 1),
            pt(c, y + 2.6),
            k,
            if i % 2 == 0 { 1. } else { 0.82 },
        );
    }
}

/// The 1901 Denver Tramway Powerhouse, now the REI flagship.
pub(super) fn powerhouse(m: &mut Mesh) {
    let (front, back, half) = (-26.4, -56., 13.);
    let eave = 8.8;
    // A gable with its top cut off, as it looks from the river.
    let line = [(-half, eave), (-6.2, 13.1), (6.2, 13.1), (half, eave)];
    let f = south(0., front);
    let p = |i: usize, z: f32, drop: f32| [line[i].0, line[i].1 - drop, z];
    for i in 0..3 {
        let foot = |i: usize| [line[i].0, 0., front];
        m.quad(
            [foot(i), foot(i + 1), p(i + 1, front, 0.), p(i, front, 0.)],
            RED,
            1.,
        );
        m.quad(
            [
                p(i, front, 0.35),
                p(i + 1, front, 0.35),
                p(i + 1, back, 0.35),
                p(i, back, 0.35),
            ],
            0x8c9692,
            1.,
        );
        // Raking cornice over a row of corbels.
        let (a, b) = (line[i], line[i + 1]);
        for (lift, out, tall, k) in [(0.24, 0.42, 0.26, CONCRETE), (0., 0.3, 0.3, DARK_RED)] {
            let c = |q: (f32, f32), y: f32, z: f32| [q.0, q.1 + lift + y, front + z];
            m.quad(
                [
                    c(a, -tall, out),
                    c(b, -tall, out),
                    c(b, 0., out),
                    c(a, 0., out),
                ],
                k,
                1.,
            );
            m.quad(
                [c(a, 0., out), c(b, 0., out), c(b, 0., -0.5), c(a, 0., -0.5)],
                k,
                1.,
            );
            m.quad(
                [
                    c(a, -tall, 0.),
                    c(b, -tall, 0.),
                    c(b, -tall, out),
                    c(a, -tall, out),
                ],
                k,
                0.6,
            );
        }
        let n = ((b.0 - a.0) / 0.42) as i32;
        for j in 0..n {
            let t = (j as f32 + 0.5) / n as f32;
            let y = a.1 + (b.1 - a.1) * t;
            f.block(
                m,
                (a.0 + (b.0 - a.0) * t, y - 0.48),
                (0.2, 0.34),
                0.22,
                DARK_RED,
            );
        }
        // Standing seams.
        let seams = if i == 1 { 0 } else { 40 };
        for j in 0..seams {
            let z = front - 0.8 - j as f32 * 0.72;
            let q = |i: usize, z: f32| p(i, z, 0.3);
            m.quad(
                [q(i, z), q(i + 1, z), q(i + 1, z - 0.09), q(i, z - 0.09)],
                0x6d7875,
                1.,
            );
        }
    }
    let side = west(-half, (front + back) / 2.);
    m.quad(
        [
            [-half, 0., front],
            [-half, 0., back],
            [-half, eave, back],
            [-half, eave, front],
        ],
        RED,
        1.,
    );
    m.quad(
        [
            [half, 0., front],
            [half, 0., back],
            [half, eave, back],
            [half, eave, front],
        ],
        RED,
        1.,
    );

    // Three bays under corbel arches, the middle one wider and higher.
    f.panel(m, (0., 0.45), (26.1, 0.9), 0.1, CONCRETE);
    f.block(m, (0., 0.95), (26.2, 0.16), 0.22, PALE);
    for (y, h, d) in [(3.95, 0.16, 0.14), (5.62, 0.2, 0.26), (5.84, 0.14, 0.36)] {
        f.block(m, (0., y), (26., h), d, DARK_RED);
    }
    for x in [-12.55, -4.75, 4.75, 12.55] {
        f.block(m, (x, 3.8), (0.9, 7.6), 0.34, RED);
        f.block(m, (x, 7.5), (1.15, 0.32), 0.46, DARK_RED);
        f.block(m, (x, 0.5), (1.1, 1.), 0.48, CONCRETE);
    }
    for (x, half_width, rise) in [(-8.65, 3.45, 1.75), (0., 4.3, 1.45), (8.65, 3.45, 1.75)] {
        // Circle through both springs and the crown.
        let r: f32 = (half_width * half_width + rise * rise) / (2. * rise);
        let a = (half_width / r).asin();
        let c = (x, 7.5 + rise - r);
        for (w, d, k) in [(0.3, 0.34, DARK_RED), (0.62, 0.2, RED)] {
            f.band(m, c, (r, w), (FRAC_PI_2 - a, FRAC_PI_2 + a), d, k);
        }
        f.round(m, (x, if x == 0. { 7.7 } else { 7.4 }), 0.8);
        let n = if x == 0. { 4 } else { 3 };
        for j in 0..n {
            let u = x + (j as f32 - (n - 1) as f32 / 2.) * 2.1;
            if x > 0. && j == 0 {
                // Double doors at the end of the deck.
                f.arched(m, u, 0.95, 1.7, 2.7, CONCRETE);
                f.block(m, (u, 2.2), (1.5, 2.4), 0.12, 0x3f5b4c);
                f.panel(m, (u, 2.3), (1.1, 1.5), 0.14, GLASS);
                f.panel(m, (u, 2.2), (0.08, 2.4), 0.15, CREAM);
            } else {
                f.arched(m, u, 1.25, 1.42, 2.65, DARK_RED);
            }
        }
    }
    // The old company plate, and the shop's own sign above it.
    f.block(m, (0., 6.24), (7.2, 0.5), 0.2, PALE);
    f.sign(
        m,
        (0., 6.24),
        0.22,
        "DENVER TRAMWAY POWER CO. 1901",
        0.036,
        0x4a3a30,
    );
    f.block(m, (0., 11.42), (6.9, 2.6), 0.3, 0x1f3d33);
    f.block(m, (0., 11.42), (6.6, 2.3), 0.36, 0x17302a);
    f.sign(m, (0., 11.42), 0.4, "REI", 0.2, CREAM);

    // River side: pilasters, pairs of tall windows, half-round lights above.
    let bays = 8;
    let bay = (front - back) / bays as f32;
    for y in [
        (0.5, 1., 0.14),
        (5.6, 0.2, 0.26),
        (8.3, 0.26, 0.3),
        (8.62, 0.34, 0.5),
    ] {
        let k = if y.0 < 1. { CONCRETE } else { DARK_RED };
        side.block(m, (0., y.0), (front - back + 0.3, y.1), y.2, k);
    }
    for i in 0..=bays {
        let u = (i as f32 - bays as f32 / 2.) * bay;
        side.block(m, (u, 4.2), (0.62, 8.4), 0.32, RED);
        if i == bays {
            break;
        }
        for s in [-0.8, 0.8] {
            side.arched(m, u + bay / 2. + s, 1.3, 1.12, 2.8, DARK_RED);
        }
        side.arched(m, u + bay / 2., 6.35, 1.5, 0., DARK_RED);
    }
    // The coal dump extension.
    let wing = V(-17., -41.);
    m.bx(pt(wing, 4.1), [8., 8.2, 9.], RED);
    m.bx(pt(wing, 8.25), [8.5, 0.35, 9.5], CONCRETE);
    m.bx(pt(wing, 8.46), [7.6, 0.12, 8.6], 0x8c9692);
    let e = south(wing.0, wing.1 + 4.5);
    let g = west(wing.0 - 4., wing.1);
    for f in [e, g] {
        for y in [5.6, 7.9] {
            f.block(m, (0., y), (8.2, 0.24), 0.24, DARK_RED);
        }
        for u in [-2.6, 0., 2.6] {
            f.arched(m, u, 1.2, 1.4, 2.8, DARK_RED);
            f.arched(m, u, 6.2, 1.3, 0., DARK_RED);
        }
    }
    // Long boxed skylight on the ridge and the round one where the stack stood.
    for i in 0..9 {
        let z = -31.4 - i as f32 * 2.2;
        m.bx([2.6, 13.25, z], [3.4, 1., 2.1], 0x5f6f6c);
        for s in [-1., 1.] {
            let top = |x: f32, y: f32, z: f32| [2.6 + s * x, y, z];
            m.quad(
                [
                    top(1.8, 13.75, z - 1.),
                    top(1.8, 13.75, z + 1.),
                    top(0., 14.6, z + 1.),
                    top(0., 14.6, z - 1.),
                ],
                0x273846,
                1.,
            );
        }
        m.bx([2.6, 14.2, z - 1.08], [3., 0.9, 0.08], 0x5f6f6c);
    }
    m.tri(
        [0.9, 13.75, -30.3],
        [4.3, 13.75, -30.3],
        [2.6, 14.6, -30.3],
        0x5f6f6c,
        1.,
    );
    m.drum(V(-3., -36.), 12.7, 0.7, 1.7, DARK_RED, 28);
    m.drum(V(-3., -36.), 13.4, 0.1, 1.45, 0x273846, 28);
    for (x, z) in [(-3.4, -43.), (-2.6, -47.), (-3.6, -30.)] {
        m.bx([x, 13.3, z], [1.7, 1.1, 1.5], 0x92a1a6);
        m.drum(V(x, z), 13.85, 0.12, 0.5, DARK, 12);
    }
}
/// Deck along the river front with steps, tables and demo boats.
pub(super) fn deck(m: &mut Mesh) {
    m.bx([0., 0.42, -24.85], [25., 0.84, 2.5], CONCRETE);
    for i in 0..3 {
        let f = i as f32;
        m.bx(
            [9.6, 0.14 + 0.28 * f, -23.32 - 0.16 * f],
            [3.6, 0.28, 0.32],
            PALE,
        );
    }
    railing(m, V(-12.4, -23.7), V(7.6, -23.7), 0.84, DARK);
    for (i, x) in [-11., -8.4, -5.8, -3.2].into_iter().enumerate() {
        m.rigid([x, 0.84, -24.8], |m| {
            umbrella(m, V(x, -24.8), 0.84, 0x1f6b4c)
        });
        for s in [-0.8, 0.8] {
            m.bx([x + s, 1.1, -24.8], [0.4, 0.5, 0.42], FRAME);
        }
        if i % 2 == 0 {
            person(m, [x + 0.8, 1.3, -24.8], V(-1., 0.), TOYS[i], true);
        }
    }
    // Demo kayaks lean on the wall between the doors and the corner.
    for (i, x) in [1.4, 2.6, 3.7].into_iter().enumerate() {
        kayak(m, [x, 1.1, -25.2], V(0.35, 0.94), 2., TOYS[i + 1]);
    }
    m.bx([11.4, 1.25, -25.3], [1.5, 0.8, 0.7], TIMBER);
}

/// Towers on the far edge. Only the two faces the camera sees get floors.
pub(super) fn tower(
    m: &mut Mesh,
    q: V,
    (w, d, h): (f32, f32, f32),
    wall: u32,
    glass: u32,
    floor: f32,
) {
    m.bx(pt(q, h / 2.), [w, h, d], wall);
    let faces = [(south(q.0, q.1 + d / 2.), w), (west(q.0 - w / 2., q.1), d)];
    for (f, w) in faces {
        for i in 1..(h / floor) as i32 {
            f.panel(
                m,
                (0., i as f32 * floor),
                (w * 0.9, floor * 0.55),
                0.05,
                glass,
            );
        }
        let n = (w / 1.3) as i32;
        for i in 0..=n {
            let u = (i as f32 / n as f32 - 0.5) * w * 0.9;
            f.panel(m, (u, h / 2.), (0.16, h * 0.97), 0.1, wall);
        }
    }
    m.bx(pt(q, h + 0.2), [w * 0.6, 0.6, d * 0.6], 0x8f979a);
}
pub(super) fn skyline(m: &mut Mesh) {
    for &(x, z, w, d, h, wall, glass) in &[
        (52., 9., 6., 6., 25., 0xe6e2d8, 0x273846),
        (60., 19., 6.5, 6., 21., 0x9fb4bd, 0x184159),
        (45.5, 22., 5., 5., 12., 0xb9a78e, 0x273846),
        (53., 28., 6., 5., 17., 0x7d5a48, 0x273846),
        (44.5, 34., 6., 5., 8.5, 0xd8cbb4, 0x254458),
        (54., 40., 7., 6., 12., 0x90a7b0, 0x184159),
    ] {
        m.rigid([x, 0., z], |m| {
            tower(m, V(x, z), (w, d, h), wall, glass, 0.95)
        });
    }
    // Fifteenth Street and the sidewalk under the towers.
    m.bx([54., 0., 34.], [26., 0.03, 54.], 0xc4bba9);
    m.bx([39.4, 0., 34.], [3.8, 0.02, 54.], 0x454853);
    for i in 0..16 {
        let z = 8.5 + i as f32 * 3.2;
        m.line(V(39.4, z), V(39.4, z + 1.5), 0.018, 0.13, GOLD);
        if i < 6 {
            m.line(
                V(37.8, 8.2 + i as f32 * 0.1),
                V(41., 8.2 + i as f32 * 0.1),
                0.018,
                0.1,
                PAINT,
            );
        }
    }
    for (z, k, s) in [(13., 0xf0a51e, 1.), (20.5, 0xd9d2c0, -1.)] {
        street::car(m, V(39.4 - s * 0.95, z), V(0., s), k, 0.02, false);
    }
    // The Cash Register: red granite and glass under a rolled top.
    let (q, w, d, h) = (V(45.5, 14.), 6., 5., 19.);
    tower(m, q, (w, d, h), 0x9c6455, 0x184159, 0.95);
    let f = south(q.0, q.1 + d / 2.);
    let roll = |i: usize, r: f32, z: f32| {
        let a = i as f32 * PI / 16.;
        [q.0 - r * a.cos(), h + r * 1.15 * a.sin(), q.1 + z]
    };
    for i in 0..16 {
        let (a, b) = (i, i + 1);
        m.quad(
            [
                roll(a, 3., -2.5),
                roll(b, 3., -2.5),
                roll(b, 3., 2.5),
                roll(a, 3., 2.5),
            ],
            0x9c6455,
            1.,
        );
        m.tri(
            f.at(0., h, 0.02),
            roll(a, 3., 2.52),
            roll(b, 3., 2.52),
            0x9c6455,
            1.,
        );
        m.tri(
            f.at(0., h, 0.05),
            roll(a, 2.4, 2.56),
            roll(b, 2.4, 2.56),
            0x184159,
            1.,
        );
    }
    // The Daniels and Fisher clock tower.
    let q = V(43., 27.5);
    m.bx(pt(q, 6.), [2.6, 12., 2.6], 0xcdb48c);
    for y in [1.8, 9.2, 12.] {
        m.bx(pt(q, y), [3.1, 0.35, 3.1], PALE);
    }
    for f in [south(q.0, q.1 + 1.3), west(q.0 - 1.3, q.1)] {
        for j in 0..6 {
            for u in [-0.65, 0., 0.65] {
                f.panel(m, (u, 2.9 + j as f32 * 1.02), (0.34, 0.62), 0.04, GLASS);
            }
        }
        f.band(m, (0., 10.6), (0.86, 0.14), (0., TAU), 0.12, 0x8a6a3c);
        f.block(m, (0., 10.6), (1.6, 1.6), 0.08, PALE);
        f.panel(m, (0.12, 10.72), (0.5, 0.1), 0.12, DARK);
        f.panel(m, (0., 10.9), (0.1, 0.7), 0.12, DARK);
    }
    m.bx(pt(q, 12.9), [1.9, 1.6, 1.9], 0xcdb48c);
    for i in 0..4 {
        let c = |i: usize| pt(q + V(1.55, 0.).rot(i as f32 * FRAC_PI_2 + PI / 4.), 13.7);
        m.tri(
            c(i),
            c(i + 1),
            pt(q, 17.2),
            0x5f7a70,
            0.9 + 0.1 * (i % 2) as f32,
        );
    }
    m.drum(q, 17., 1.6, 0.05, GOLD, 5);
}
/// More of downtown shows past the powerhouse.
pub(super) fn north_towers(m: &mut Mesh) {
    for &(x, z, h, wall, glass) in &[
        (-34., -52., 17., 0x9fb4bd, 0x184159),
        (-24., -60., 22., 0xe6e2d8, 0x273846),
        (24., -58., 13., 0xb9a78e, 0x273846),
    ] {
        m.rigid([x, 0., z], |m| {
            tower(m, V(x, z), (7., 6., h), wall, glass, 0.95)
        });
    }
}
/// Millennium Bridge: a leaning white mast with cables fanned to its deck.
pub(super) fn mast(m: &mut Mesh) {
    let deck = |x: f32| [x, 2.2, -35. - (x + 26.) * 0.2];
    m.quad(
        [
            deck(-46.),
            deck(-14.),
            plus(deck(-14.), [0., 0., -3.]),
            plus(deck(-46.), [0., 0., -3.]),
        ],
        PALE,
        1.,
    );
    m.quad(
        [
            deck(-46.),
            deck(-14.),
            plus(deck(-14.), [0., -0.6, 0.]),
            plus(deck(-46.), [0., -0.6, 0.]),
        ],
        0xf2f2ee,
        1.,
    );
    for x in [-42., -34., -18.] {
        m.bx([x, 0.9, -36.4], [0.8, 1.8, 2.2], CONCRETE);
    }
    let (foot, top) = ([-24., 0., -35.2], [-27.4, 19., -36.4]);
    let on = |t: f32| std::array::from_fn(|i| foot[i] + (top[i] - foot[i]) * t);
    for i in 0..10 {
        let ring = |t: f32, j: usize| {
            let r = 0.24 + 0.36 * (PI * (0.12 + 0.86 * t)).sin();
            plus(on(t), pt(V(r, 0.).rot(j as f32 * TAU / 10.), 0.))
        };
        let (a, b) = (i as f32 / 10., (i + 1) as f32 / 10.);
        for j in 0..10 {
            m.quad(
                [ring(a, j), ring(a, j + 1), ring(b, j + 1), ring(b, j)],
                0xf7f7f2,
                1.,
            );
        }
    }
    for i in 0..9 {
        for x in [-29. - i as f32 * 1.9, -22.4 + i as f32 * 0.9] {
            let (a, b) = (on(0.98 - i as f32 * 0.035), deck(x));
            m.quad(
                [a, plus(a, [0.07, 0., 0.]), plus(b, [0.07, 0., 0.]), b],
                0xe6e9e8,
                1.,
            );
        }
    }
    railing(m, V(-46., -31.), V(-14., -37.4), 2.2, 0xe6e9e8);
}
/// Speer Boulevard crosses the east arm on low arches.
pub(super) fn viaduct(m: &mut Mesh) {
    let d = V(0.8, 0.6);
    let c = V(33., -33.);
    m.oriented(pt(c, 2.5), [44., 0.7, 6.], 0x8f897e, d);
    m.oriented(pt(c, 2.87), [44., 0.06, 5.2], 0x454853, d);
    let f = Face {
        o: c + V(-d.1, d.0) * 3.,
        along: d,
        out: V(-d.1, d.0),
    };
    f.block(m, (0., 3.), (44., 0.8), 0.2, CONCRETE);
    for i in -5..=5 {
        let u = i as f32 * 4.;
        f.block(m, (u + 2., 1.1), (0.7, 2.2), 0.3, CONCRETE);
        f.band(m, (u, 0.6), (1.6, 0.35), (0., PI), 0.26, CONCRETE);
        f.block(m, (u, 3.5), (0.12, 0.5), 0.12, DARK);
        m.oriented(pt(c + d * u, 2.93), [1.3, 0.03, 0.12], GOLD, d);
    }
    for (u, k, s) in [(-9., 0x35564a, 1.)] {
        street::car(
            m,
            c + d * u + V(-d.1, d.0) * (1.4 * s),
            d * s,
            k,
            2.9,
            false,
        );
    }
}
/// Elitch Gardens on the east bank. The wheel itself turns in `live`.
pub(super) const HUB: V = V(43.5, -3.);
pub(super) fn elitch(m: &mut Mesh) {
    let d = V(0.8, 0.6);
    let out = V(-0.6, 0.8);
    m.oriented(pt(HUB, 0.2), [8., 0.4, 5.], CONCRETE, d);
    frame(m, HUB);
    // Midway paving with striped booths.
    m.oriented(pt(HUB + out * 5., 0.), [15., 0.02, 9.], 0xd8c3a0, d);
    for (i, u) in [-5.6, 5.4].into_iter().enumerate() {
        let q = HUB + d * u + out * 3.6;
        m.oriented(pt(q, 1.), [2.2, 2., 2.], CREAM, d);
        m.oriented(pt(q + out * 1.01, 1.2), [1.7, 1., 0.05], GLASS, d);
        let p = |j: usize| pt(q + (d * 1.6).rot(j as f32 * TAU / 12.), 2.);
        for j in 0..12 {
            let k = if j % 2 == 0 {
                CREAM
            } else {
                [0xd8372c, 0x1f7fc4][i]
            };
            m.tri(p(j), p(j + 1), pt(q, 3.2), k, 1.);
        }
        person(m, pt(q + out * 1.9, 0.), out * -1., TOYS[i + 4], false);
    }
    coaster(m, HUB + V(8., -9.) - V(0.45, 0.89) * 15., V(0.45, 0.89), 26);
    let gate = Face {
        o: V(38.6, 4.),
        along: V(0.8, 0.6),
        out,
    };
    for u in [-3.4, 3.4] {
        gate.block(m, (u, 1.6), (0.4, 3.2), 0.4, 0x1f7fc4);
    }
    gate.block(m, (0., 3.3), (7.8, 1.), 0.4, 0x7a2440);
    gate.sign(m, (0., 3.3), 0.44, "ELITCH GARDENS", 0.08, 0xffe08a);
}
pub(super) const WHEEL: f32 = 7.6;
/// Steel frame that carries the Ferris wheel.
pub(super) fn frame(m: &mut Mesh, hub: V) {
    let (d, out) = (V(0.8, 0.6), V(-0.6, 0.8));
    m.rigid(pt(hub, 0.), |m| {
        for s in [-1., 1.] {
            for side in [-1., 1.] {
                let foot = pt(hub + d * (3. * side) + out * (1.3 * s), 0.3);
                let top = pt(hub + out * (0.9 * s), WHEEL);
                let w = pt(d * 0.17, 0.);
                m.quad([foot, plus(foot, w), plus(top, w), top], 0xf4f4f0, 1.);
            }
        }
    });
}
/// A wooden trestle with a red rail that climbs and drops.
pub(super) fn coaster(m: &mut Mesh, from: V, along: V, n: i32) {
    let track = |i: i32| {
        let u = i as f32;
        let y = 4.4 + 3. * (u * 0.33).sin() + 1.4 * (u * 0.71 + 1.).cos();
        (from + along * (u * 1.2), y)
    };
    for i in 0..n {
        let ((a, ya), (b, yb)) = (track(i), track(i + 1));
        for off in [-0.5, 0.5] {
            let o = V(along.1, -along.0) * off;
            let q = |p: V, y: f32| pt(p + o, y);
            m.quad(
                [q(a, ya), q(b, yb), q(b, yb + 0.2), q(a, ya + 0.2)],
                0xd8372c,
                1.,
            );
            m.oriented(pt(a + o, ya / 2.), [0.13, ya, 0.13], CREAM, along);
            m.quad(
                [q(a, 0.2), q(a, 0.35), q(b, yb), q(b, yb - 0.15)],
                CREAM,
                0.9,
            );
        }
        m.quad(
            [
                pt(a, ya * 0.5),
                pt(b, yb * 0.5),
                pt(b, yb * 0.5 + 0.12),
                pt(a, ya * 0.5 + 0.12),
            ],
            CREAM,
            0.95,
        );
    }
}

/// Platte Valley Trolley track, on a trestle over the river.
pub(super) fn rails(m: &mut Mesh, half: f32) {
    m.bx([0., 0., 29.], [half * 2., 0.03, 3.4], 0x9a8f80);
    let n = (half / 1.2) as i32;
    for i in -n..=n {
        m.bx([i as f32 * 1.2, 0.05, 29.], [0.34, 0.09, 2.3], 0x6a4e39);
    }
    for z in [28.3, 29.7] {
        m.bx([0., 0.13, z], [half * 2., 0.09, 0.09], 0x91959c);
    }
    for z in [27.2, 30.8] {
        m.bx([0., 0.25, z], [13., 0.5, 0.3], 0x67442e);
    }
}
pub(super) fn lofts(m: &mut Mesh) {
    // Riverfront lofts, low enough to keep the bank in sight.
    for (i, &(x, z, w, d, h)) in [
        (-45., 42., 13., 9., 6.),
        (-30., 43., 12., 9., 7.),
        (-15.5, 45., 9., 8., 5.4),
        (15.5, 45., 9., 8., 6.4),
        (29., 43., 12., 9., 7.4),
    ]
    .iter()
    .enumerate()
    {
        let k = [0xbda384, 0xad5438, 0xc49474][i % 3];
        let q = V(x, z);
        m.bx(pt(q, h / 2.), [w, h, d], k);
        m.bx(pt(q, h), [w + 0.4, 0.3, d + 0.4], CONCRETE);
        m.bx(pt(q, h + 0.12), [w - 0.6, 0.14, d - 0.6], 0x6f7779);
        for j in 0..3 {
            let v = V(w * (0.28 * j as f32 - 0.3), hash(i, j) * 3. - 1.5);
            m.bx(pt(q + v, h + 0.55), [1.5, 0.8, 1.2], 0x92a1a6);
        }
        m.bx(
            pt(q + V(w * 0.18, -d * 0.2), h + 0.24),
            [w * 0.4, 0.1, d * 0.4],
            0x558b44,
        );
        for (f, w) in [(south(x, z + d / 2.), w), (west(x - w / 2., z), d)] {
            let n = (w / 2.1) as i32;
            for a in 0..n {
                let u = (a as f32 - (n - 1) as f32 / 2.) * 2.1;
                for b in 0..(h / 2.3) as i32 {
                    let y = 1.4 + b as f32 * 2.3;
                    f.panel(m, (u, y), (1.4, 1.5), 0.04, GLASS);
                    f.panel(m, (u, y), (0.07, 1.5), 0.08, CREAM);
                    f.block(m, (u, y - 0.82), (1.7, 0.14), 0.3, CONCRETE);
                }
            }
        }
    }
}
pub(super) fn platte_street(m: &mut Mesh) {
    // Platte Street on the west: a brick corner bar that has never had a sign.
    m.bx([-43.5, 0., 6.], [5., 0.02, 44.], 0x454853);
    for i in -6..=6 {
        m.line(
            V(-43.5, 6. + i as f32 * 3.3),
            V(-43.5, 7.6 + i as f32 * 3.3),
            0.02,
            0.14,
            GOLD,
        );
    }
    // It ends in a turning circle at the river.
    let end = V(-43.5, -14.);
    m.drum(end, 0., 0.016, 4.6, 0x454853, 36);
    m.drum(end, 0., 0.3, 1.7, CONCRETE, 28);
    m.drum(end, 0.3, 0.05, 1.5, 0x558b44, 28);
    models::tree(m, end, 1.2);
    for (i, &(z, h, k)) in [
        (-6., 5., 0xa85440),
        (4., 4., 0x3d5a73),
        (13., 5.4, 0xc49474),
        (22.5, 4.4, 0xd9b36b),
    ]
    .iter()
    .enumerate()
    {
        let q = V(-51., z);
        m.bx(pt(q, h / 2.), [8., h, 8.8], k);
        m.bx(
            pt(q, h),
            [8.5, 0.4, 9.2],
            if i == 0 { DARK_RED } else { PALE },
        );
        m.bx(pt(q, h + 0.18), [7.5, 0.1, 8.2], 0x5d6566);
        m.bx(pt(q + V(1.5, -1.), h + 0.7), [1.8, 1., 1.6], 0x92a1a6);
        let f = south(-51., z + 4.4);
        for u in [-2.4, 0., 2.4] {
            f.arched(m, u, 1., 1.3, 1.5, PALE);
        }
        m.bx(
            [-46.6, 2.5, z],
            [1.1, 0.14, 6.],
            [0x2c5e48, 0xc8452f, 0x24405c, 0x7a2440][i],
        );
    }
    for (z, k, s) in [(1., 0x23486c, 1.)] {
        street::car(m, V(-43.5 + s * 1.2, z), V(0., s), k, 0.03, false);
    }
}
/// A milk can as tall as a house sells ice cream.
pub(super) fn ice_cream(m: &mut Mesh) {
    let q = V(-38.4, 13.5);
    m.rigid(pt(q, 0.), |m| milk_can(m, q));
    for (i, (x, z)) in [(-37., 16.8), (-38.2, 17.6), (-39.3, 18.6)]
        .into_iter()
        .enumerate()
    {
        person(m, [x, 0., z], V(0.6, -0.8), TOYS[i * 2], false);
    }
}

pub(super) fn milk_can(m: &mut Mesh, q: V) {
    for (y, h, r, k) in [
        (0., 0.4, 2.2, CONCRETE),
        (0.4, 4.2, 1.7, 0xf2f3ee),
        (0.4, 0.3, 1.8, 0x91959c),
        (4.4, 0.24, 1.82, 0x91959c),
        (5.5, 1.1, 1.05, 0xf2f3ee),
        (6.5, 0.16, 1.4, 0x91959c),
        (6.66, 0.4, 1.2, 0xe3e6e0),
    ] {
        m.drum(q, y, h, r, k, 28);
    }
    for i in 0..24 {
        let p = |i: usize, r: f32, y: f32| pt(q + V(r, 0.).rot(i as f32 * TAU / 24.), y);
        m.quad(
            [
                p(i, 1.7, 4.64),
                p(i + 1, 1.7, 4.64),
                p(i + 1, 1.05, 5.5),
                p(i, 1.05, 5.5),
            ],
            0xf2f3ee,
            1.,
        );
    }
    for s in [-1., 1.] {
        m.bx(pt(q + V(1.75 * s, 0.), 5.1), [0.16, 1., 0.5], 0x91959c);
        m.bx(pt(q + V(1.45 * s, 0.), 5.6), [0.7, 0.16, 0.5], 0x91959c);
    }
    let f = south(q.0, q.1 + 1.72);
    f.block(m, (0., 1.75), (1.7, 1.2), 0.2, 0x7a2440);
    f.panel(m, (0., 1.9), (1.3, 0.8), 0.22, 0xffd682);
    f.block(m, (0., 3.1), (3.5, 0.95), 0.3, 0x7a2440);
    f.sign(m, (0., 3.1), 0.33, "LITTLE MAN", 0.052, CREAM);
}
/// The bike path with its dashed line.
pub(super) fn trail(m: &mut Mesh, c: &Course, side: f32) {
    whole(m, c, side, 0.12, PATH - 0.006, SHADE);
    whole(m, c, side, 0., PATH, 0xb9b1a2);
    let n = (c.len() - 1) * 9;
    for i in 0..n {
        let (p, d, _) = flow(c, side, (i as f32 + 0.5) / n as f32);
        m.line(p - d * 0.42, p + d * 0.42, MARK, 0.1, GOLD);
    }
}
pub(super) fn beach(m: &mut Mesh, c: V, r: V) {
    for i in 0..18 {
        let p = |i: usize| {
            let v = V(1. + 0.12 * (i as f32 * TAU / 6.).sin(), 0.).rot(i as f32 * TAU / 18.);
            pt(c + V(r.0 * v.0, r.1 * v.1), BANK - 0.006)
        };
        m.tri(pt(c, BANK - 0.006), p(i), p(i + 1), SAND, 1.);
    }
}
/// Two arms that join into a stem, with white water below each fall.
/// `bare` tells where no loose stones or grass belong.
pub(super) fn river(
    m: &mut Mesh,
    arms: [(&Course, f32); 2],
    stem: &Course,
    falls: &[(&Course, f32, f32)],
    stones: usize,
    bare: impl Fn(V) -> bool,
) {
    for (c, side) in arms {
        whole(m, c, side, 1.2, BANK - 0.003, 0xbfa679);
        whole(m, c, side, 0.5, EDGE, SHALLOW);
        // Concrete steps down to the water, on the plaza side only.
        for (i, k) in [PALE, 0xa39c8f, CONCRETE, 0x948d80, 0xc4bcad]
            .into_iter()
            .enumerate()
        {
            let e = 0.55 + i as f32 * 0.46;
            strip(
                m,
                c,
                side,
                (side, side * e),
                (side, side * (e + 0.46)),
                BANK + 0.003,
                k,
            );
        }
        whole(m, c, side, -0.7, WET, DEEP);
    }
    whole(m, stem, 1., 1.9, BANK, SAND);
    whole(m, stem, 1., 0.5, EDGE, SHALLOW);
    whole(m, stem, 1., -0.7, WET, DEEP);
    // Drop structures: a line of broken water below each row of rocks.
    for &(c, side, u) in falls {
        let (p, d, w) = flow(c, side, u);
        let r = V(-d.1, d.0);
        // Pale water over the lip, then rows of curling waves down the tongue.
        let tongue = |i: usize| {
            let t = i as f32 / 16. - 0.5;
            let run = 4.1 - t * t * 7. + 0.35 * (i as f32 * 1.9 + p.0).sin();
            (p + r * (t * w) - d * 0.1, p + r * (t * w) + d * run)
        };
        for i in 0..16 {
            let ((a, b), (c, e)) = (tongue(i), tongue(i + 1));
            m.quad([a, c, e, b].map(|q| pt(q, RIPPLE)), SHALLOW, 1.);
        }
        for row in 0..7 {
            let e = row as f32;
            for i in 0..9 {
                let t = (i as f32 / 8. - 0.5) * w * (0.84 - 0.06 * e);
                if hash(i + row * 9, 3) < 0.12 * e {
                    continue;
                }
                let q = p
                    + r * (t + 0.3 * hash(i, row))
                    + d * (e * 0.52 - t * t * 0.07 + 0.3 * hash(row, i));
                let l = r * (0.26 + 0.42 * hash(i, 5 + row))
                    - d * (t * 0.09 + 0.12 * (hash(row, i + 2) - 0.5));
                fleck(m, q, l, 0.04 + 0.07 * hash(i + 3, row), SPRAY, FOAM);
            }
        }
        for i in 0..13 {
            let t = (i as f32 / 12. - 0.5) * w;
            let big = 0.16 + 0.24 * hash(i, 12);
            if t.abs() > 1.2 {
                let q = p + r * t - d * (0.25 + 0.4 * hash(i, 8));
                pebble(m, q, big * 1.5, big * 0.7, 0x9b9285);
            }
        }
    }
    // Gravel bars and slack water show through the deep channel.
    for (c, side) in [arms[0], arms[1], (stem, 1.), (stem, 1.)] {
        for i in 0..stones / 2 {
            let (p, d, w) = flow(c, side, hash(i, 91));
            let q = p + V(-d.1, d.0) * ((hash(i, 92 + c.len()) - 0.5) * w * 0.7);
            fleck(
                m,
                q,
                d * (0.5 + 1.1 * hash(i, 93)),
                0.05 + 0.1 * hash(i, 94),
                RIPPLE,
                SHALLOW,
            );
        }
    }
    // Cobbles and native grasses along the water.
    for (c, side) in [arms[0], arms[1], (stem, 1.), (stem, -1.)] {
        for i in 0..stones {
            let u = 0.14 + 0.84 * hash(i, 21);
            let (p, d, w) = flow(c, side, u);
            // The plaza keeps its steps clear.
            let s = if std::ptr::eq(c, stem) { side } else { -side };
            let q = p + V(-d.1, d.0) * (s * (w * 0.5 + 0.2 + 1.3 * hash(i, 22)));
            if bare(q) {
                continue;
            }
            let r = 0.12 + 0.2 * hash(i, 23);
            pebble(m, q, r, r * 0.7, [0xa79c8b, 0x8d8a86, 0xbca58c][i % 3]);
            if i % 2 == 0 {
                tuft(
                    m,
                    p + V(-d.1, d.0) * (s * (w * 0.5 + 1.8 + 0.8 * hash(i, 24))),
                    0.5 + 0.4 * hash(i, 25),
                );
            }
        }
    }
}
pub(super) fn ground(m: &mut Mesh) {
    for i in -11..=11 {
        if i % 2 == 0 {
            m.line(
                V(i as f32 * 4., 5.),
                V(i as f32 * 4. + 10., 60.),
                0.001,
                4.,
                0x81b457,
            );
        }
    }
    // Shoemaker Plaza fills the crook of the Y in warm paving.
    let steps = 30;
    let shore = |i: usize, side: f32| flow(ARM, side, 0.32 + 0.66 * i as f32 / steps as f32).0;
    for side in [-1., 1.] {
        for i in 0..steps {
            let (a, b) = (shore(i, side), shore(i + 1, side));
            m.quad(
                [
                    pt(a, PAVING),
                    pt(b, PAVING),
                    [b.0, PAVING, -30.],
                    [a.0, PAVING, -30.],
                ],
                0xc9bba4,
                1.,
            );
        }
        for i in 0..13 {
            let x = i as f32 * 2.4 + 1.2;
            m.line(
                V(side * x, -30.),
                V(side * x, -9. - x * 0.32),
                JOINT,
                0.05,
                SHADE,
            );
        }
        for i in 0..8 {
            let z = -24. + i as f32 * 2.1;
            m.line(
                V(0., z),
                V(side * (30. - i as f32 * 0.7).min((-z - 4.) * 2.), z),
                JOINT,
                0.05,
                SHADE,
            );
        }
        let tip = shore(steps, side);
        m.quad(
            [
                pt(tip, PAVING),
                [0., PAVING, tip.1],
                [0., PAVING, -30.],
                [tip.0, PAVING, -30.],
            ],
            0xc9bba4,
            1.,
        );
        // Brick band and a sun-bleached runner lead from the doors to the water.
        for x in [6.7, 11.6] {
            m.line(V(side * x, -23.4), V(side * x, -10.5), PATH, 0.4, 0xb4765a);
        }
        trail(m, TRAIL, side);
        beach(m, V(7. * side, 5.), V(4.4 * side, 5.6));
    }
    river(
        m,
        [(ARM, 1.), (ARM, -1.)],
        STEM,
        &[
            (ARM, 1., 0.62),
            (ARM, -1., 0.62),
            (ARM, 1., 0.4),
            (ARM, -1., 0.4),
            (STEM, 1., 0.3),
            (STEM, 1., 0.52),
            (STEM, 1., 0.7),
        ],
        64,
        |q| q.0.abs() < 5. && q.1 < 24. && (q.1 < 3. || (11.5..16.7).contains(&q.1)),
    );
    for i in 0..900 {
        let p = V(hash(i, 31) * 90. - 45., hash(i, 32) * 44. + 2.);
        let k = [0xadcd62, 0x629740, 0x629740][i % 3];
        m.line(p, p + V(0.16, 0.03), 0.004, 0.05, k);
    }
}

/// Everything the players can hide behind.
pub(super) fn covers(m: &mut Mesh, layout: &[Cover]) {
    // The first parapet of a pair brings the bridge deck.
    let mut parapets = 0;
    for &Cover(p, r, k) in layout {
        let side = p.0.signum();
        let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
        let f = south(p.0, p.1 + r.1);
        match (k, (r.0 * 20.).round() as i32) {
            // Footbridge trusses in weathered steel.
            (22, 8) => {
                m.bx(at(0., 0.22, 0.), [0.8, 0.44, 8.], STEEL);
                m.bx(at(0., 0.72, 0.), [0.24, 0.7, 7.8], 0x4d3226);
                m.bx(at(0., 1.1, 0.), [0.8, 0.2, 8.], STEEL);
                for i in -4..=4 {
                    m.bx(at(0., 0.7, i as f32 * 0.96), [0.66, 0.7, 0.14], STEEL);
                }
                for s in [-1., 1.] {
                    let g = Face {
                        o: p + V(s * 0.24, 0.),
                        along: V(0., 1.),
                        out: V(s, 0.),
                    };
                    for i in 0..8 {
                        let u = i as f32 * 0.96 - 3.8;
                        let up = if i % 2 == 0 { 1. } else { -1. };
                        let q = |u: f32, v: f32| g.at(u, 0.72 + v, 0.);
                        m.quad(
                            [
                                q(u, -0.3 * up),
                                q(u + 0.14, -0.3 * up),
                                q(u + 0.94, 0.3 * up),
                                q(u + 0.8, 0.3 * up),
                            ],
                            0x9c5f45,
                            1.,
                        );
                    }
                }
                // Timber deck between the pair.
                if p.0.abs() < 20. {
                    for i in 0..26 {
                        m.bx(
                            at(side * 2.1, 0.02, i as f32 * 0.31 - 3.87),
                            [3.4, 0.055, 0.27],
                            [TIMBER, 0xe89452, 0xbb8851][i % 3],
                        );
                    }
                }
            }
            // Concrete parapets of the middle bridge.
            (22, 90) => {
                m.bx(at(0., 0.54, 0.), [9., 1.08, 0.66], CONCRETE);
                m.bx(at(0., 1.13, 0.), [9., 0.14, 0.8], PALE);
                m.bx(at(0., 0.12, 0.), [9., 0.24, 0.8], SHADE);
                for i in 0..6 {
                    let u = i as f32 * 1.46 - 3.65;
                    f.panel(m, (u, 0.62), (1.16, 0.56), -0.06, 0xa9a294);
                    f.band(m, (u, 0.36), (0.36, 0.09), (0., PI), -0.02, PALE);
                }
                parapets += 1;
                if parapets % 2 == 1 {
                    for i in 0..29 {
                        m.bx(
                            at(i as f32 * 0.31 - 4.35, 0.02, 2.1),
                            [0.27, 0.055, 3.4],
                            [TIMBER, 0xe89452, 0xbb8851][i % 3],
                        );
                    }
                }
            }
            // Terraces of Shoemaker Plaza.
            (22 | 23, 120) => {
                let h = roof_height(k);
                m.bx(
                    at(0., h / 2. - 0.06, 0.),
                    [11.8, h - 0.12, r.1 * 2. - 0.16],
                    CONCRETE,
                );
                m.bx(at(0., h - 0.1, 0.), [12., 0.2, r.1 * 2.], PALE);
                for i in 0..5 {
                    m.bx(
                        at(i as f32 * 2.2 - 4.4, h + 0.005, 0.25),
                        [1.9, 0.03, 0.9],
                        TIMBER,
                    );
                }
                if k == 22 {
                    f.block(m, (0., 0.52), (8.8, 0.86), 0.04, 0x294a4c);
                    f.sign(m, (0., 0.52), 0.06, "CONFLUENCE PARK", 0.079, CREAM);
                } else {
                    for i in -5..=5 {
                        f.panel(m, (i as f32 * 1.08, 1.4), (0.05, 0.4), -0.06, SHADE);
                    }
                }
            }
            // The point, with a bronze disc where the waters meet.
            (23, 40) => {
                boulder(m, p, r, 1.7, 0xb89f86);
                m.drum(p, 1.7, 0.03, 0.5, 0x8a6a3c, 20);
            }
            (23, 30 | 24) => {
                boulder(m, p, r, 1.7, if r.0 > 1.3 { 0xa89d90 } else { 0xb3a593 });
                for i in 0..4 {
                    let v = V(1., 0.).rot(i as f32 * 0.42 + p.0 * 1.7);
                    let b = 0.18 + 0.34 * hash(i, 40);
                    pebble(
                        m,
                        p + V(v.0 * (r.0 + 0.2), v.1 * (r.1 + 0.2)),
                        b,
                        b * 0.8,
                        0x9b9285,
                    );
                }
            }
            // Two rafts strapped to a trailer.
            (23, 46) => {
                for (x, z) in [(-0.9, -0.9), (0.9, -0.9), (-0.9, 0.9), (0.9, 0.9)] {
                    m.bx(at(x, 0.34, z), [0.7, 0.68, 0.24], 0x1d2226);
                    m.bx(at(x, 0.34, z * 1.02), [0.3, 0.3, 0.26], 0xb8c0c0);
                }
                m.bx(at(0., 0.56, 0.), [4.5, 0.18, 2.], DARK);
                m.bx(at(side * 2.2, 0.5, 0.), [0.2, 0.6, 0.2], DARK);
                let bottom = if side > 0. { 0x1f6fb5 } else { 0xd8372c };
                hull(m, at(0., 0.94, 0.), V(1., 0.), (4.6, 2.2, 0.6), 0.1, bottom);
                hull(
                    m,
                    at(0., 1.4, 0.),
                    V(1., 0.),
                    (4.6, 2.2, 0.6),
                    0.1,
                    0xf5b81f,
                );
                m.bx(at(0., 1.7, 0.), [2.9, 0.02, 1.1], 0x4a4f52);
                for x in [-0.9, 0., 0.9] {
                    m.bx(at(x, 1.69, 0.), [0.34, 0.05, 1.5], 0xf7cf5a);
                }
                for x in [-1.35, 1.35] {
                    m.bx(at(x, 1.14, 0.), [0.08, 1.16, 2.2], CREAM);
                }
            }
            // Three tiers of boats for rent.
            (24, 50) => {
                for x in [-1.7, 1.7] {
                    for z in [-0.72, 0., 0.72] {
                        m.bx(at(x, 1.12, z), [0.16, 2.24, 0.12], 0x6a4e39);
                    }
                    for y in [0.24, 1., 1.76] {
                        m.bx(at(x, y, 0.), [0.2, 0.12, 1.6], TIMBER);
                    }
                }
                for j in 0..3 {
                    for (i, z) in [-0.4, 0.4].into_iter().enumerate() {
                        let c = TOYS[(j * 2 + i + usize::from(side > 0.)) % 7];
                        let q = at(0., 0.54 + j as f32 * 0.76, z);
                        hull(m, q, V(1., 0.), (5., 0.78, 0.62), 0.7, c);
                        m.bx(plus(q, [0., 0.29, 0.]), [1.2, 0.05, 0.42], 0x22262a);
                    }
                }
                // Paddles lean on one end.
                for z in [-0.3, 0.2] {
                    m.bx(at(2.3, 1.1, z), [0.06, 2., 0.06], CREAM);
                    m.bx(at(2.3, 2., z), [0.07, 0.46, 0.24], 0xe8452c);
                }
            }
            (25, 50) => hut(m, p, r),
            // Climbing boulder with chalked holds and a crash pad.
            (25, 40) => {
                boulder(m, p, r, 3.2, 0xc09a78);
                for i in 0..16 {
                    let (u, y) = (hash(i, 50) * 2.8 - 1.4, 0.5 + hash(i, 51) * 2.);
                    let q = f.at(u, y, 0.02 - (y * 0.09).powi(2));
                    m.bx(q, [0.2, 0.15, 0.16], TOYS[i % 7]);
                }
                m.bx(at(-0.2, 0.025, 2.3), [2.4, 0.05, 1.3], 0x1f7fc4);
            }
            (26, 45) => pump_house(m, p, r),
            // Prairie bed.
            (22, 40) => {
                m.bx(at(0., 0.45, 0.), [4., 0.9, 1.5], CONCRETE);
                m.bx(at(0., 0.95, 0.), [4., 0.12, 1.5], PALE);
                m.bx(at(0., 1.02, 0.), [3.7, 0.1, 1.2], 0x558b44);
                for i in 0..3 {
                    let q = p + V(i as f32 * 1.2 - 1.2, 0.2 * (i as f32 * 2.).sin());
                    m.model(
                        Model::SHRUB,
                        Pose::stand(q, 0.98, V(1., 0.).rot(i as f32)).grow(1.),
                        Look::of([0x9a5fd0, 0xffc83a, 0xff7a4a][i % 3]),
                    );
                }
            }
            // Stepped seat wall beside the beach.
            (22, 14) => {
                m.bx(at(0., 0.5, 0.), [1.3, 1., 7.], CONCRETE);
                m.bx(at(0., 1.09, 0.), [1.4, 0.22, 7.], PALE);
                for i in 0..4 {
                    m.bx(at(0., 1.2, i as f32 * 1.7 - 2.55), [0.8, 0.03, 1.4], TIMBER);
                }
                let g = west(p.0 - 0.65, p.1);
                for i in 0..5 {
                    g.panel(m, (i as f32 * 1.4 - 2.8, 0.5), (0.05, 1.), 0.01, SHADE);
                }
            }
            (22, 30) => {
                m.bx(at(0., 0.05, 0.), [3., 0.1, 2.2], TIMBER);
                for j in 0..4 {
                    for (i, x) in [-0.76, 0.76].into_iter().enumerate() {
                        let c = [0x23282c, 0x1f7fc4, 0xf07a22, 0x23282c, 0x3fa65a][(i * 3 + j) % 5];
                        torus(
                            m,
                            at(x, 0.24 + j as f32 * 0.275, 0.1 - 0.2 * i as f32),
                            0.55,
                            0.17,
                            c,
                        );
                    }
                }
                m.bx(at(0., 0.55, 0.82), [0.6, 0.9, 0.5], 0xf5b81f);
                m.bx(at(0., 0.6, -0.8), [0.7, 1., 0.5], 0x35564a);
                for x in [-0.76, 0.76] {
                    m.drum(p + V(x, 0.), 0.1, 1.05, 0.34, 0xb0896a, 14);
                }
            }
            // Gabion: river stones in a wire cage.
            (22, 20) => {
                m.bx(at(0., 0.56, 0.), [1.8, 1.12, 3.8], 0x9a8c78);
                for i in 0..52 {
                    let (a, b, c) = (hash(i, 60), hash(i, 61), hash(i, 62));
                    let q = match i % 4 {
                        0 | 1 => at(-0.9, 0.14 + a * 0.92, b * 3.6 - 1.8),
                        2 => at(b * 1.7 - 0.85, 0.14 + a * 0.92, 1.9),
                        _ => at(a * 1.7 - 0.85, 1.1, b * 3.6 - 1.8),
                    };
                    let s = 0.38 + 0.26 * c;
                    m.oriented(
                        q,
                        [s, s * 0.7, s],
                        [0xa79c8b, 0x8d8a86, 0xc2a88c, 0x9c8674][i % 4],
                        V(1., 0.).rot(c * 3.),
                    );
                }
                for i in 0..=4 {
                    m.bx(at(0., 0.6, i as f32 - 2.), [2.05, 1.22, 0.04], 0x55595a);
                }
            }
            _ => {}
        }
    }
}
pub(super) fn hut(m: &mut Mesh, p: V, r: V) {
    let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
    for i in 0..9 {
        m.bx(
            at(0., 0.16 + i as f32 * 0.3, 0.),
            [4.7, 0.29, 3.6],
            if i % 2 == 0 { 0x2f7f86 } else { 0x287078 },
        );
    }
    m.bx(at(0., 0.1, 0.), [5., 0.2, 4.], TIMBER);
    let f = south(p.0, p.1 + 1.8);
    f.panel(m, (0., 1.55), (3.6, 1.1), 0.02, GLASS);
    f.block(m, (0., 0.98), (4., 0.12), 0.2, TIMBER);
    for u in [-1.86, 0., 1.86] {
        f.block(m, (u, 1.55), (0.12, 1.2), 0.1, CREAM);
    }
    for (i, u) in [-1.2, -0.6, 0.6, 1.2].into_iter().enumerate() {
        // Life vests hang in the window.
        f.block(m, (u, 1.6), (0.38, 0.6), 0.08, TOYS[[0, 4, 1, 0][i]]);
    }
    let g = west(p.0 - 2.35, p.1);
    g.block(m, (-0.8, 1.15), (0.95, 2.), 0.08, CREAM);
    g.panel(m, (-0.8, 1.6), (0.6, 0.8), 0.1, GLASS);
    g.block(m, (0.75, 1.6), (0.9, 0.9), 0.08, CREAM);
    g.panel(m, (0.75, 1.6), (0.7, 0.7), 0.1, GLASS);
    // Corrugated roof, flat enough to land on.
    m.bx(at(0., 3., 0.), [5., 0.3, 4.], 0xd9d2c0);
    for i in 0..16 {
        m.bx(
            at(i as f32 * 0.31 - 2.33, 3.17, 0.),
            [0.15, 0.06, 4.],
            0xc8452f,
        );
    }
    f.block(m, (0., 2.52), (4.3, 0.9), 0.2, 0xf5b81f);
    f.sign(m, (0., 2.52), 0.22, "KAYAKS", 0.074, 0x14303a);
    let _ = r;
}
pub(super) fn pump_house(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 2.2), [r.0 * 2. - 0.24, 4.4, r.1 * 2. - 0.24], RED);
    m.bx(pt(p, 0.3), [r.0 * 2., 0.6, r.1 * 2.], CONCRETE);
    for (y, h, k) in [
        (3.6, 0.18, DARK_RED),
        (4.28, 0.2, DARK_RED),
        (4.48, 0.24, CONCRETE),
    ] {
        m.bx(pt(p, y), [r.0 * 2., h, r.1 * 2.], k);
    }
    for (f, w) in [
        (south(p.0, p.1 + r.1 - 0.12), r.0),
        (west(p.0 - r.0 + 0.12, p.1), r.1),
    ] {
        for u in [-1., 1.] {
            f.block(m, (u * (w - 0.26), 2.1), (0.4, 3.), 0.12, DARK_RED);
            f.arched(m, u * w * 0.42, 1., 0.95, 1.5, DARK_RED);
        }
        for i in 0..9 {
            f.block(
                m,
                ((i as f32 / 8. - 0.5) * w * 1.75, 4.02),
                (0.16, 0.3),
                0.13,
                DARK_RED,
            );
        }
    }
}

/// Wildflowers and grass scattered over an ellipse.
pub(super) fn patch(m: &mut Mesh, c: V, r: V, n: usize) {
    for i in 0..n {
        let v = V(1., 0.).rot(i as f32 * 2.4) * (i as f32 / n as f32).sqrt();
        let q = c + V(v.0 * r.0, v.1 * r.1);
        if i % 2 == 0 {
            tuft(m, q, 0.34 + 0.3 * hash(i, 71));
        }
        let q = q + V(0.3, 0.2);
        let h = 0.2 + 0.2 * hash(i, 72);
        let k = [0xffc83a, 0x9a5fd0, 0xff7a4a, 0xf4f0ff][(i + r.0 as usize) % 4];
        m.rigid(pt(q, 0.), |m| {
            for a in 0..5 {
                let p = |a: i32| pt(q + V(0.12, 0.).rot(a as f32 * TAU / 5.), h);
                m.tri(p(a), p(a + 1), pt(q, h + 0.06), k, 1.);
            }
        });
    }
}
pub(super) fn dressing(m: &mut Mesh) {
    // Wildflower meadows keep the lawns from going bare.
    for side in [-1., 1.] {
        for (c, r, n) in [
            (V(31., 8.5), V(2.4, 4.), 34),
            (V(20.5, 13.6), V(3., 1.4), 22),
            (V(29., 20.5), V(3.4, 1.6), 26),
            (V(17., 4.6), V(1.6, 1.6), 12),
            (V(29., -10.5), V(1.8, 1.2), 12),
        ] {
            let c = V(c.0 * side, c.1);
            patch(m, c, r, n);
        }
        // Crusher-fine spurs from the trail to the hut and the trailer lot.
        for (a, b) in [
            (V(22.4, 0.8), V(22.4, 13.6)),
            (V(22.4, 13.4), V(13.6, 13.4)),
            (V(22.4, 5.2), V(33., 5.2)),
        ] {
            m.line(V(a.0 * side, a.1), V(b.0 * side, b.1), JOINT, 1.3, 0xd3bb8c);
        }
        m.bx([24.6 * side, 0., 16.4], [7., 0.02, 4.4], 0xb7a68a);
        // Picnic blankets on the grass.
        for (x, z, k) in [
            (30.4, 14.6, 0xc8452f),
            (20., 16.4, 0x24405c),
            (31.2, 0.6, 0x2f7f86),
        ] {
            let d = V(0.94, 0.34);
            m.oriented([x * side, 0.03, z], [2., 0.03, 1.6], k, d);
            m.oriented([x * side, 0.036, z], [2., 0.03, 0.3], CREAM, d);
        }
    }
    // Cottonwoods, thickest on the outer banks.
    for (i, &(x, z)) in [
        (-37., -8.),
        (-37.5, 8.),
        (-39., 27.),
        (-26., 33.8),
        (9.5, 35.),
        (27., 33.8),
        (36., 26.),
        (35.8, 18.5),
        (35.9, 10.),
        (-16.5, -26.8),
        (-20., -30.),
        (-26., -27.),
        (-31., -29.),
        (16.8, -26.4),
        (26., -26.),
        (37.5, -13.),
    ]
    .iter()
    .enumerate()
    {
        models::tree(m, V(x, z), 1.15 + 0.55 * hash(i, 70));
    }
    // Low cottonwood shade inside the line, too thin a trunk to stop anyone.
    for (i, &(x, z)) in [
        (15.4, -24.6),
        (-14.6, -24.4),
        (30.5, 24.6),
        (-30.6, 24.8),
        (22.5, 25.4),
        (-21., 25.2),
    ]
    .iter()
    .enumerate()
    {
        for j in 0..2 {
            m.model(
                Model::SHRUB,
                Pose::stand(
                    V(x + j as f32 * 1.1, z + 0.4 * (j as f32).sin()),
                    0.,
                    V(1., 0.).rot(j as f32),
                )
                .grow(1.1),
                Look::of(TOYS[(i + j) % 7]),
            );
        }
    }
    // The bronze marker, bike racks and people on the banks.
    for side in [-1., 1.] {
        for i in 0..4 {
            let q = V(side * (14.6 + i as f32 * 0.8), -14.);
            for (x, y, w, h) in [
                (0., 0.8, 0.5, 0.06),
                (-0.25, 0.4, 0.06, 0.8),
                (0.25, 0.4, 0.06, 0.8),
            ] {
                m.oriented(
                    plus(pt(q, y), pt(V(0., x), 0.)),
                    [w, h, 0.06],
                    0x1f6b4c,
                    V(0., 1.),
                );
            }
        }
        // Towels on the sand.
        for (i, (x, z)) in [(7.6, 6.4), (9.3, 8.6), (6.9, 10.2)]
            .into_iter()
            .enumerate()
        {
            let d = V(0.9, 0.3 + i as f32 * 0.2).unit();
            m.oriented(
                [side * x, 0.035, z],
                [1.5, 0.03, 0.75],
                TOYS[(i * 2 + usize::from(side > 0.)) % 7],
                d,
            );
            m.oriented([side * x, 0.04, z], [1.5, 0.03, 0.2], CREAM, d);
        }
        railing(m, V(side * 33.4, -24.2), V(side * 24., -24.2), 0., STEEL);
    }
    for (i, &(x, z)) in [
        (-15., -25.),
        (19.5, -25.2),
        (22., -24.8),
        (-24., 26.),
        (7.8, 26.6),
        (-8.6, 25.8),
        (28., 26.4),
    ]
    .iter()
    .enumerate()
    {
        person(m, [x, 0., z], V(1., 0.).rot(i as f32 * 1.3), TOYS[i], false);
    }
    // Parked by the shop with boats on the roof, as every car here is.
    for (q, k, boat) in [
        (V(-21., -25.4), 0x35564a, 0xf5b81f),
        (V(27.5, -28.2), 0x23486c, 0xe8452c),
    ] {
        street::car(m, q, V(1., 0.), k, 0., false);
        for x in [-0.7, 0.5] {
            m.bx(pt(q + V(x, 0.), 1.74), [0.08, 0.08, 1.5], DARK);
        }
        for (z, k) in [(-0.4, boat), (0.4, 0x18a3a8)] {
            kayak(m, pt(q + V(-0.1, z), 1.98), V(1., 0.), 3.8, k);
        }
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    covers(m, layout);
    powerhouse(m);
    deck(m);
    skyline(m);
    north_towers(m);
    mast(m);
    viaduct(m);
    elitch(m);
    rails(m, 70.);
    lofts(m);
    platte_street(m);
    ice_cream(m);
    dressing(m);
}

fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    // Foam slides down all three courses and glints of sun wink on the water.
    let covered = |q: V| {
        let a = q.0.abs();
        let decks = (11.4..16.8).contains(&q.1) || (26.6..31.4).contains(&q.1);
        a < 7. && decks || (17.5..22.9).contains(&a) && (-15.9..-7.1).contains(&q.1)
    };
    for (c, side, n, speed) in [
        (ARM, 1., 38, 0.028),
        (ARM, -1., 38, 0.028),
        (STEM, 1., 50, 0.034),
    ] {
        drift(m, c, side, n, speed * t, t, covered);
    }
    floaters(m, STEM, 0.69, t);
    for (i, side) in [(0, -1.), (1, 1.)] {
        let u = 0.87 + 0.13 * (t * 0.03 + i as f32 * 0.4).fract();
        let (p, d, _) = flow(TRAIL, side, u);
        let q = p + V(-d.1, d.0) * 0.6;
        m.rigid(pt(q, 0.), |m| cyclist(m, q, d, TOYS[i + 3]));
    }
    wheel(m, HUB, t);
    trolley(m, 29., 75., t);
}
/// Foam that slides along a course and glints of sun, `run` courses from the start.
pub(super) fn drift(
    m: &mut Mesh,
    c: &Course,
    side: f32,
    n: usize,
    run: f32,
    t: f32,
    covered: impl Fn(V) -> bool,
) {
    for i in 0..n {
        let u = (hash(i, 80) + run * (0.8 + 0.4 * hash(i, 81))).fract();
        let (p, d, w) = flow(c, side, u);
        let r = V(-d.1, d.0);
        let q = p + r * ((hash(i, 82) - 0.5) * w * 0.74 + 0.15 * (t * 1.4 + i as f32).sin());
        // Water runs under the bridge decks, not over them.
        if covered(q) {
            continue;
        }
        fleck(
            m,
            q,
            d * (0.18 + 0.3 * hash(i, 83)),
            0.03 + 0.03 * hash(i, 84),
            SPRAY,
            FOAM,
        );
        if i % 3 == 0 {
            let wink = (t * 2.3 + i as f32 * 1.7).sin().max(0.).powi(3);
            m.glow(|m| {
                fleck(
                    m,
                    q + r * 0.4,
                    r * (0.34 * wink + 0.01),
                    0.05 * wink,
                    SPRAY,
                    0xfffbe6,
                )
            });
        }
    }
}
/// Tubers and paddlers, from `start` to the end of a course.
pub(super) fn floaters(m: &mut Mesh, c: &Course, start: f32, t: f32) {
    for i in 0..4 {
        let u = start + (1. - start) * (i as f32 * 0.25 + t * 0.012).fract();
        let (p, d, _) = flow(c, 1., u);
        let q = p + V(-d.1, d.0) * (1.8 * (i as f32 * 2.4 + t * 0.2).sin());
        let bob = 0.03 * (t * 2. + i as f32).sin();
        m.rigid(pt(q, 0.), |m| {
            if i % 2 == 0 {
                m.drum(q, 0.06 + bob, 0.24, 0.72, TOYS[i], 10);
                figure(
                    m,
                    pt(q, 0.3 + bob),
                    d.rot(t * 0.3 + i as f32),
                    TOYS[i + 3],
                    true,
                );
            } else {
                kayak(
                    m,
                    pt(q, 0.24 + bob),
                    d.rot(0.2 * (t + i as f32).sin()),
                    3.,
                    TOYS[i],
                );
                figure(m, pt(q, 0.36 + bob), d, TOYS[i + 2], true);
                let sweep = V(-d.1, d.0).rot(0.5 * (t * 2.4).sin());
                m.oriented(pt(q + d * 0.35, 0.92), [2., 0.05, 0.05], CREAM, sweep);
            }
        });
    }
}
pub(super) fn wheel(m: &mut Mesh, hub: V, t: f32) {
    let (d, out) = (V(0.8, 0.6), V(-0.6, 0.8));
    let rim = |a: f32, r: f32, s: f32| pt(hub + d * (r * a.cos()) + out * s, WHEEL + r * a.sin());
    m.rigid(pt(hub, 0.), |m| {
        for i in 0..16 {
            let a = i as f32 * TAU / 16. + t * 0.12;
            let b = a + TAU / 16.;
            for s in [-0.6, 0.6] {
                m.quad(
                    [
                        rim(a, 5.9, s),
                        rim(b, 5.9, s),
                        rim(b, 6.15, s),
                        rim(a, 6.15, s),
                    ],
                    0xf4f4f0,
                    1.,
                );
                m.quad(
                    [
                        rim(a, 0.2, s),
                        rim(a + 0.2, 0.2, s),
                        rim(a + 0.012, 5.9, s),
                        rim(a, 5.9, s),
                    ],
                    0xf4f4f0,
                    1.,
                );
            }
            let seat = plus(rim(a, 6.02, 0.), [0., -0.62, 0.]);
            m.oriented(seat, [1., 0.62, 0.95], TOYS[i % 7], d);
            m.oriented(plus(seat, [0., 0.72, 0.]), [1.15, 0.1, 1.1], CREAM, d);
        }
    });
}
/// An open-sided trolley runs the river line.
pub(super) fn trolley(m: &mut Mesh, line: f32, half: f32, t: f32) {
    let m = &mut m.coat();
    let x = (t * 2.2).rem_euclid(half * 2.) - half;
    let c = |dx: f32, y: f32, z: f32| [x + dx, y, line + z];
    m.bx(c(0., 0.62, 0.), [7.6, 0.5, 2.], 0x8e2320);
    m.bx(c(0., 0.95, 0.), [7.8, 0.16, 2.2], 0xe8b84a);
    m.bx(c(0., 2.72, 0.), [8.2, 0.2, 2.4], CREAM);
    m.bx(c(0., 2.95, 0.), [6., 0.26, 1.3], 0x8e2320);
    for i in -4..=4 {
        let dx = i as f32 * 0.92;
        for z in [-0.98, 0.98] {
            m.bx(c(dx, 1.8, z), [0.1, 1.7, 0.1], 0xe8b84a);
        }
        if i % 2 == 0 {
            m.bx(c(dx, 1.25, 0.), [0.2, 0.6, 1.8], TIMBER);
        }
    }
    for dx in [-2.2, 2.2] {
        m.bx(c(dx, 0.3, 0.), [1.6, 0.36, 1.7], 0x1d2226);
    }
}
