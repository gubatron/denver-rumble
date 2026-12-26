use super::colfax::*;
use super::*;
use crate::render::light::light;
use std::f32::consts::{PI, TAU};
/// The mall for King of the Hill, from Lawrence (z -47) past Arapahoe (-17) and
/// California (17) to Glenarm (47). Higher z is uptown. 17th Street runs along the
/// east side of the zone and 15th along the west, both walled in by downtown.
pub(super) const SCENE: Scene = Scene {
    focus: V(12.2, -15.1),
    reach: 38.,
    signs: &[
        (14., 5., 3., 13., 0xffc890),
        (32.6, 45., 3.2, 14., 0xffb060),
        (13., 31., 5., 14., 0xff8060),
        (13., -26., 3., 12., 0xffc890),
        (-24., 45., 3., 12., 0xffc890),
        (-24., -13., 3., 12., 0xffc890),
    ],
    build,
    live,
};
const PANE: u32 = 0x214255;
const PALE: u32 = 0xd8cdb8;
const BUFF: u32 = 0xbda384;
const REDDISH: u32 = 0xa85440;
const LEAD: u32 = 0x4e5a5c;
const LAWN: u32 = 0x558b44;
/// Skyline Park's sandy concrete.
const CAST: u32 = 0xb59a80;
const BRONZE: u32 = 0x5c4a3a;
const BEAR: u32 = 0x3a60b4;
/// The clock tower is drawn 7.2 wide, then made this much slimmer and lower.
const SLENDER: f32 = 5.8 / 7.2;
const SQUAT: f32 = 0.87;
/// Center of the clock tower.
const TOWER: V = V(19.4, -5.6);

// ---- Shapes ----
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
/// Flat pane on a wall, in the wall's own frame.
fn pane(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, w: f32, h: f32, k: u32, s: f32) {
    let (a, b) = (w / 2., h / 2.);
    let p = [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(u, v)| pt(on(q, f, x + u, z), y + v));
    m.quad(p, k, s);
}
/// Draws facing the usual way, then turns the result a quarter around `p`.
fn turned(m: &mut Mesh, p: V, draw: impl FnOnce(&mut Mesh)) {
    let (start, props) = (m.0.len(), m.3.len());
    draw(m);
    let turn = |x: f32, z: f32| (p.0 - (z - p.1), p.1 + (x - p.0));
    for v in m.0[start..].chunks_exact_mut(6) {
        (v[0], v[2]) = turn(v[0], v[2]);
    }
    for (_, at) in &mut m.3[props..] {
        (at[0], at[2]) = turn(at[0], at[2]);
    }
}
/// A tall thing that fades around players, down to a plinth that keeps its
/// footprint in sight.
fn fade(m: &mut Mesh, p: V, r: V, draw: impl FnOnce(&mut Mesh)) {
    m.bx(pt(p, 0.5), [r.0 * 2. - 0.1, 1., r.1 * 2. - 0.1], 0x57504e);
    m.bx(pt(p, 0.98), [r.0 * 2. - 0.7, 0.1, r.1 * 2. - 0.7], 0x7a7068);
    let start = m.0.len();
    draw(m);
    wolf::cutaway(m, start);
}
/// Swaps one color for another in what was drawn since `start`.
fn repaint(m: &mut Mesh, start: usize, from: u32, to: u32) {
    let part = |k: u32, shift: u32| ((k >> shift) & 255) as f32 / 255.;
    for v in m.0[start..].chunks_exact_mut(6) {
        if (v[3] - part(from, 16)).abs() < 0.002 && (v[4] - part(from, 8)).abs() < 0.002 {
            let surface = (v[5] / 8.).floor() * 8.;
            v[3] = part(to, 16);
            v[4] = part(to, 8);
            v[5] = part(to, 0) + surface;
        }
    }
}
/// Repeatable noise from 0 to 1.
fn chance(a: f32, b: f32) -> f32 {
    ((a * 12.99 + b * 78.23).sin() * 43758.55).fract().abs()
}

// ---- Facades ----
#[derive(Clone, Copy, PartialEq)]
enum Skin {
    /// Glass and thin mullions.
    Curtain,
    /// Bands of glass between bands of stone.
    Ribbon,
    /// Piers from the pavement to the cornice.
    Piers,
    /// Single windows with sills and lintels.
    Punched,
}
/// Covers a wall from `y.0` to `y.1`. A few windows still have the lights on.
fn skin(m: &mut Mesh, q: V, f: V, w: f32, y: (f32, f32), kind: Skin, [wall, trim]: [u32; 2]) {
    let (bay, rise) = match kind {
        Skin::Curtain => (1.25, 2.6),
        Skin::Ribbon => (2.4, 2.7),
        Skin::Piers => (1.5, 2.5),
        Skin::Punched => (1.7, 2.5),
    };
    let n = (w / bay).round().max(1.) as usize;
    let floors = ((y.1 - y.0) / rise).round().max(1.) as usize;
    let (bay, rise) = (w / n as f32, (y.1 - y.0) / floors as f32);
    let mid = (y.0 + y.1) / 2.;
    if kind != Skin::Punched {
        pane(m, q, f, [0., mid, 0.04], w, y.1 - y.0, PANE, 1.);
    }
    for j in 0..floors {
        let h = y.0 + j as f32 * rise;
        match kind {
            Skin::Curtain => {
                part(m, q, f, [0., h + 0.2, 0.07], [w, 0.42, 0.08], wall);
                part(m, q, f, [0., h + 1.3, 0.08], [w, 0.06, 0.08], trim);
            }
            Skin::Ribbon => {
                part(m, q, f, [0., h + 0.55, 0.16], [w, 1.1, 0.34], wall);
                part(m, q, f, [0., h + 1.13, 0.2], [w, 0.08, 0.42], trim);
            }
            Skin::Piers => part(m, q, f, [0., h + 0.4, 0.1], [w, 0.8, 0.18], trim),
            Skin::Punched => {}
        }
        for i in 0..n {
            let x = (i as f32 + 0.5) * bay - w / 2.;
            let lit = chance(q.0 + x, q.1 + h) < 0.16;
            let (pw, ph) = match kind {
                Skin::Punched => (bay * 0.56, rise * 0.6),
                Skin::Ribbon => (bay - 0.1, rise - 1.2),
                Skin::Piers => (bay - 0.36, rise - 0.86),
                Skin::Curtain => (bay - 0.12, rise - 0.6),
            };
            let c = h + rise - ph / 2. - 0.08;
            if kind == Skin::Punched {
                let c = h + rise * 0.52;
                pane(m, q, f, [x, c, 0.03], pw, ph, PANE, 1.);
                part(
                    m,
                    q,
                    f,
                    [x, c - ph / 2., 0.09],
                    [pw + 0.24, 0.12, 0.24],
                    trim,
                );
                part(
                    m,
                    q,
                    f,
                    [x, c + ph / 2., 0.06],
                    [pw + 0.24, 0.2, 0.16],
                    trim,
                );
                part(m, q, f, [x, c, 0.05], [0.06, ph, 0.08], trim);
                part(m, q, f, [x, c, 0.05], [pw, 0.06, 0.08], trim);
                if lit {
                    m.glow(|m| pane(m, q, f, [x, c, 0.045], pw, ph, 0xb07c44, 0.7));
                }
            } else if lit {
                m.glow(|m| pane(m, q, f, [x, c, 0.055], pw, ph, 0xb07c44, 0.55));
            }
        }
    }
    if kind != Skin::Punched {
        for i in 0..=n {
            let x = i as f32 * bay - w / 2.;
            let (a, d) = match kind {
                Skin::Curtain => (0.07, 0.2),
                Skin::Ribbon => (0.08, 0.14),
                _ => (0.36, 0.42),
            };
            let k = if kind == Skin::Piers { wall } else { trim };
            part(m, q, f, [x, mid, d / 2.], [a, y.1 - y.0, d], k);
        }
    }
}
/// Shop fronts under one cornice, along a wall `w` long.
fn shops(m: &mut Mesh, q: V, f: V, w: f32, names: &[(&str, u32, u32)]) {
    let b = w / names.len() as f32;
    for (i, &(name, cloth, glow)) in names.iter().enumerate() {
        let x = (i as f32 + 0.5) * b - w / 2.;
        let at = on(q, f, x, 0.04);
        front(
            m,
            at,
            f,
            b - 0.5,
            (i as i32 * 2 + 1) % 3,
            [0x2f3436, 0x5a3a30, 0x2c4440][i % 3],
            [0x9a6a3c, 0x8a7048, 0x84603e][i % 3],
        );
        part(m, at, f, [0., 3.42, 0.1], [b - 0.2, 0.95, 0.3], 0x26282c);
        let size = (0.095_f32).min((b - 0.8) / (6. * name.len() as f32));
        say(m, at, f, [0., 3.42, 0.28], name, size, glow);
        awning(m, at, f, 0., b - 0.5, 2.35, [cloth, 0xe6dcc6]);
        part(m, q, f, [x - b / 2., 1.95, 0.1], [0.34, 3.9, 0.3], PALE);
    }
    part(m, q, f, [w / 2., 1.95, 0.1], [0.34, 3.9, 0.3], PALE);
    part(m, q, f, [0., 4., 0.14], [w + 0.2, 0.22, 0.5], PALE);
}
/// Roof with whatever nobody was meant to see from here.
fn roofing(m: &mut Mesh, p: V, r: V, h: f32, n: usize) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(
        pt(p, h + 0.02),
        [w - 0.4, 0.1, d - 0.4],
        [0x6e6862, 0x5c5a5e, 0x7c7266][n % 3],
    );
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(s * (r.0 - 0.14), 0.), h + 0.2),
            [0.3, 0.6, d],
            PALE,
        );
        m.bx(
            pt(p + V(0., s * (r.1 - 0.14)), h + 0.2),
            [w, 0.6, 0.3],
            PALE,
        );
    }
    let mut z = 1.7;
    while z < d - 0.5 {
        m.line(
            p + V(0.3 - r.0, z - r.1),
            p + V(r.0 - 0.3, z - r.1),
            h + 0.08,
            0.07,
            0x47454a,
        );
        z += 1.9;
    }
    for i in 0..(w * d / 26.) as usize {
        let f = i as f32 + n as f32 * 3.7;
        let c = V((f * 2.4).sin() * (r.0 - 1.7), (f * 1.3).cos() * (r.1 - 1.7));
        let q = p + c;
        match (i + n) % 5 {
            0 => {
                m.bx(pt(q, h + 0.6), [2.1, 1.1, 1.6], 0x92a1a6);
                m.drum(q, h + 1.15, 0.08, 0.55, INK, 12);
                m.bx(pt(q + V(0., 1.1), h + 0.3), [0.5, 0.4, 0.9], 0x83949b);
            }
            1 => {
                m.bx(pt(q, h + 0.25), [1.5, 0.4, 2.2], 0x3c4448);
                pane_flat(m, q, 1.2, 1.9, h + 0.47, 0x254458);
            }
            2 => {
                for j in 0..3 {
                    let v = q + V(j as f32 * 0.6 - 0.6, 0.);
                    bar(m, pt(v, h), pt(v, h + 0.8), 0.1, 0.1, STEEL, 7);
                }
            }
            3 => m.line(q - V(0.9, 0.), q + V(0.9, 0.3), h + 0.09, 1.3, 0x4c4a50),
            _ => {
                m.bx(pt(q, h + 0.45), [1., 0.9, 1.], 0x83949b);
                m.line(q, q + V(2.2, 0.), h + 0.3, 0.3, 0x83949b);
            }
        }
    }
}
fn pane_flat(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, k: u32) {
    let r = V(w / 2., d / 2.);
    slab(m, q - r, q + r, y, k);
}
/// Body, cornice and roof of a downtown building.
fn block(m: &mut Mesh, p: V, r: V, h: f32, wall: u32, n: usize) {
    m.bx(pt(p, h / 2.), [r.0 * 2., h, r.1 * 2.], wall);
    for (y, a, t) in [(h - 0.5, 0.36, 0.2), (h - 0.14, 0.6, 0.3)] {
        m.bx(pt(p, y), [r.0 * 2. + a, t, r.1 * 2. + a], PALE);
    }
    roofing(m, p, r, h, n);
}

// ---- The tower ----
/// Clock face with its hands at ten past ten. Round once the tower is slimmed.
fn clock(m: &mut Mesh, q: V, f: V, y: f32, z: f32, r: f32) {
    let at = |a: f32, r: f32, z: f32| pt(on(q, f, a.cos() * r * 0.92, z), y + a.sin() * r);
    let disc = |m: &mut Mesh, r: f32, z: f32, k: u32| {
        for i in 0..36 {
            let a = |i: i32| i as f32 * TAU / 36.;
            m.tri(at(0., 0., z), at(a(i), r, z), at(a(i + 1), r, z), k, 1.);
        }
    };
    disc(m, r * 1.2, z, PALE);
    disc(m, r * 1.08, z + 0.03, BRONZE);
    disc(m, r, z + 0.06, 0xf6f0e0);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let w = if i % 3 == 0 { 0.05 } else { 0.028 };
        let k = [(a - w, 0.72), (a + w, 0.72), (a + w, 0.95), (a - w, 0.95)];
        m.quad(k.map(|(a, s)| at(a, r * s, z + 0.09)), INK, 1.);
    }
    for (a, l, w) in [(150_f32, 0.52, 0.12), (30., 0.82, 0.08)] {
        let a = a.to_radians();
        let k = [(a + PI / 2., w), (a, l), (a - PI / 2., w), (a + PI, 0.14)];
        m.quad(k.map(|(a, s)| at(a, r * s, z + 0.12)), INK, 1.);
    }
}
/// Round-headed opening in a wall, standing on `y`.
fn arch(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, w: f32, h: f32, k: u32, trim: u32) {
    let s = y + h - w / 2.;
    pane(m, q, f, [x, (y + s) / 2., z], w, s - y, k, 1.);
    let rim = |i: i32, r: f32, z: f32| {
        let a = i as f32 * PI / 10.;
        pt(on(q, f, x + a.cos() * r, z), s + a.sin() * r)
    };
    for i in 0..10 {
        m.tri(
            pt(on(q, f, x, z), s),
            rim(i, w / 2., z),
            rim(i + 1, w / 2., z),
            k,
            1.,
        );
        m.quad(
            [
                rim(i, w / 2., z + 0.08),
                rim(i + 1, w / 2., z + 0.08),
                rim(i + 1, w * 0.62, z + 0.08),
                rim(i, w * 0.62, z + 0.08),
            ],
            trim,
            1.,
        );
    }
    for e in [-1., 1.] {
        part(
            m,
            q,
            f,
            [x + e * w * 0.56, (y + s) / 2., z + 0.02],
            [w * 0.12, s - y, 0.14],
            trim,
        );
    }
}
/// The Daniels & Fisher Tower: a Venetian campanile of pale brick, with red brick
/// low down where the department store used to lean on it.
fn campanile(m: &mut Mesh, p: V) {
    let half = 3.6;
    m.bx(pt(p, 3.6), [half * 2., 7.2, half * 2.], BUFF);
    m.bx(pt(p, 14.6), [half * 1.92, 15., half * 1.92], BUFF);
    for (y, w, h) in [
        (1.2, 2.06, 0.3),
        (4.6, 2.06, 0.26),
        (7.2, 2.1, 0.5),
        (15.2, 2., 0.3),
        (20.9, 2.02, 0.36),
        (21.5, 2.16, 0.36),
        (22., 2.34, 0.4),
    ] {
        m.bx(pt(p, y), [half * w, h, half * w], PALE);
    }
    for (i, f) in [E, W].into_iter().enumerate() {
        let q = p + out(f) * half;
        if i == 0 {
            part(m, q, f, [0., 2.9, 0.], [half * 1.98, 3.1, 0.1], REDDISH);
            part(m, q, f, [0., 5.9, 0.], [half * 1.98, 2.3, 0.1], REDDISH);
        }
        // Entrance, and the windows above it.
        arch(m, q, f, [0., 0.1, 0.14], 1.9, 3.7, 0x273846, PALE);
        m.glow(|m| pane(m, q, f, [0., 1.4, 0.16], 1.5, 2., 0xc08a4c, 0.8));
        for x in [-2.3, 2.3] {
            arch(m, q, f, [x, 1.4, 0.12], 1.2, 2.3, 0x273846, PALE);
        }
        for x in [-2.3, 0., 2.3] {
            pane(m, q, f, [x, 5.9, 0.12], 1.1, 1.5, PANE, 1.);
            part(m, q, f, [x, 5.1, 0.14], [1.4, 0.14, 0.24], PALE);
        }
        // Corner piers and tall recesses, as on St Mark's.
        let q = p + out(f) * (half * 0.96);
        for x in [-3.05, -1.05, 1.05, 3.05] {
            part(m, q, f, [x, 14.2, 0.1], [0.62, 13.6, 0.3], 0xc6b192);
        }
        for x in [-2.05, 0., 2.05] {
            for j in 0..5 {
                let y = 8.3 + j as f32 * 1.42;
                pane(m, q, f, [x, y, 0.03], 0.9, 0.95, PANE, 1.);
                part(m, q, f, [x, y - 0.55, 0.06], [1.1, 0.12, 0.16], PALE);
                if chance(x + p.0, y) < 0.2 {
                    m.glow(|m| pane(m, q, f, [x, y, 0.05], 0.9, 0.95, 0xb07c44, 0.7));
                }
            }
        }
        part(m, q, f, [0., 18.1, 0.12], [5.9, 5.3, 0.36], PALE);
        clock(m, q, f, 18.1, 0.34, 2.15);
        // Balcony on brackets.
        for j in -4..=4 {
            let x = j as f32 * 0.85;
            part(m, q, f, [x, 21.15, 0.3], [0.3, 0.8, 0.5], PALE);
            part(m, q, f, [x, 22.6, 0.55], [0.16, 0.8, 0.16], PALE);
        }
        part(m, q, f, [0., 23.05, 0.55], [half * 2.24, 0.16, 0.26], PALE);
        // Open arches of the belfry.
        let q = p + out(f) * 2.7;
        for x in [-1.65, 0., 1.65] {
            arch(m, q, f, [x, 22.5, 0.1], 1.1, 3.1, 0x2a2622, PALE);
            m.glow(|m| pane(m, q, f, [x, 23.7, 0.11], 0.8, 1.8, 0xb07c44, 0.45));
        }
        let q = p + out(f) * 1.8;
        for x in [-0.9, 0.9] {
            arch(m, q, f, [x, 27.3, 0.08], 0.8, 1.5, 0x2a2622, PALE);
        }
    }
    m.bx(pt(p, 24.4), [5.4, 4.6, 5.4], BUFF);
    m.bx(pt(p, 26.6), [5.9, 0.4, 5.9], PALE);
    m.bx(pt(p, 28.), [3.6, 2.6, 3.6], BUFF);
    m.bx(pt(p, 29.4), [4.1, 0.34, 4.1], PALE);
    let base = [V(-1.9, 1.9), V(1.9, 1.9), V(1.9, -1.9), V(-1.9, -1.9)];
    for i in 0..4 {
        let (a, b) = (p + base[i], p + base[(i + 1) % 4]);
        let (c, d) = (p + base[i] * 0.22, p + base[(i + 1) % 4] * 0.22);
        m.quad(
            [pt(a, 29.5), pt(b, 29.5), pt(d, 33.6), pt(c, 33.6)],
            LEAD,
            1.,
        );
        bar(m, pt(a, 29.5), pt(c, 33.6), 0.1, 0.07, PALE, 4);
        m.bx(pt(p + base[i] * 1.45, 27.2), [0.4, 1.2, 0.4], PALE);
    }
    m.glow(|m| m.bx(pt(p, 34.), [0.7, 0.9, 0.7], 0xffc27a));
    m.bx(pt(p, 34.55), [1.1, 0.2, 1.1], PALE);
    bar(m, pt(p, 34.6), pt(p, 35.5), 0.45, 0.04, LEAD, 8);
    bar(m, pt(p, 35.4), pt(p, 37.6), 0.05, 0.03, STEEL, 5);
}

// ---- Skyline Park and the small attractions ----
/// Boulder tower with colored holds, as set up here in summer.
fn climbing(m: &mut Mesh, p: V, r: V) {
    let k = r.0;
    for (i, (y, h, s)) in [
        (1.3, 2.6, 1.),
        (3.6, 2., 0.93),
        (5.4, 1.8, 0.98),
        (7.1, 1.8, 0.84),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [0x9c8268, 0xa98d70, 0x96795f, 0xb0957a][i];
        m.oriented(
            pt(p, y),
            [k * 1.9 * s, h, k * 1.9 * s],
            c,
            V(1., 0.).rot([0., 0.05, -0.06, 0.04][i]),
        );
    }
    let holds = [0xb8433a, 0x3f7a4c, 0x7a4a86, 0xe0dccc, 0xc06a34];
    for f in [E, W] {
        let q = p + out(f) * (k * 0.95);
        for i in 0..64 {
            let g = i as f32;
            let at = [(g * 1.7).sin() * k * 0.8, 0.8 + g * 0.108, 0.06];
            part(m, q, f, at, [0.26, 0.2, 0.3], holds[i % 5]);
        }
        for x in [-1.8, 0.2, 2.1] {
            let a = pt(on(q, f, x, 0.3), 7.9);
            bar(m, a, pt(on(q, f, x, 0.9), 0.1), 0.025, 0.025, 0xe0dccc, 4);
        }
    }
    m.bx(pt(p, 8.05), [4., 0.2, 4.], 0x4a4c50);
    for v in [V(-1.8, -1.8), V(1.8, -1.8), V(1.8, 1.8), V(-1.8, 1.8)] {
        m.bx(pt(p + v, 8.6), [0.12, 1.1, 0.12], 0x4a4c50);
    }
    let q = p + V(0., k * 0.5);
    part(m, q, E, [0., 9., 0.], [5.4, 1.1, 0.2], INK);
    say(m, q, E, [0., 9., 0.14], "CLIMB ON", 0.1, 0xffd9a0);
}
/// Stepped concrete fountain in the manner of the old sunken park.
fn fountain(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.4), [w, 0.8, d], CAST);
    for s in [-1., 1.] {
        m.bx(pt(p + V(s * (r.0 - 0.3), 0.), 0.6), [0.6, 1.2, d], CAST);
        m.bx(pt(p + V(0., s * (r.1 - 0.3)), 0.6), [w, 1.2, 0.6], CAST);
    }
    slab(m, p - r * 0.8, p + r * 0.8, 1., 0x428c9c);
    for (x, z, a, h) in [
        (-0.6, -0.5, 1.5, 1.8),
        (0.7, 0.9, 1.2, 1.5),
        (-1.6, 0.9, 1., 1.3),
    ] {
        m.bx(pt(p + V(x, z), h / 2.), [a, h, a], 0xc2a88c);
        pane_flat(m, p + V(x, z), a - 0.3, a - 0.3, h + 0.02, 0xb8efed);
        pane(
            m,
            p + V(x, z + a / 2.),
            E,
            [0., h / 2., 0.03],
            a * 0.6,
            h,
            0xc2f9ff,
            0.8,
        );
    }
}
/// Outdoor stage: deck, truss, cymbals and no band yet.
fn bandstand(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.55), [w, 1.1, d], 0x33343c);
    m.bx(pt(p, 1.14), [w, 0.12, d], 0x67442e);
    for i in 0..9 {
        let x = i as f32 * w / 9. - r.0 + 0.36;
        part(
            m,
            p + V(x, r.1),
            E,
            [0., 0.55, 0.],
            [0.5, 0.9, 0.06],
            0x7a2f34,
        );
    }
    m.rigid(pt(p, 1.2), |m| {
        m.oriented(pt(p + V(0.8, -0.8), 1.5), [0.9, 0.6, 0.9], 0x8a2a38, CAM);
        for v in [V(0., -0.9), V(1.7, -1.1)] {
            bar(m, pt(p + v, 1.2), pt(p + v, 2.2), 0.03, 0.03, STEEL, 4);
            m.drum(p + v, 2.2, 0.03, 0.34, 0xa88430, 12);
        }
        bar(
            m,
            pt(p + V(-1.2, 1.), 1.2),
            pt(p + V(-1.2, 1.), 2.7),
            0.03,
            0.03,
            STEEL,
            4,
        );
        ball(m, pt(p + V(-1.2, 1.), 2.75), 0.08, INK);
    });
}
/// Putting green with a hazard. The walls around it are real cover.
fn putting(m: &mut Mesh) {
    for (a, b) in [
        (V(-34., -9.6), V(-27., -4.6)),
        (V(-24., -4.), V(-17., -1.4)),
        (V(-23.4, -9.), V(-17.6, -7.)),
    ] {
        slab(m, a, b, 0.024, 0x629740);
        for (c, d) in [
            (a, V(b.0, a.1)),
            (V(b.0, a.1), b),
            (b, V(a.0, b.1)),
            (V(a.0, b.1), a),
        ] {
            m.line(c, d, 0.034, 0.2, 0xd8d2c0);
        }
        let q = b - V(1., 1.);
        m.drum(q, 0.026, 0.004, 0.16, INK, 12);
        m.rigid(pt(q, 0.), |m| {
            bar(m, pt(q, 0.), pt(q, 1.7), 0.025, 0.025, 0xe0dccc, 4);
            m.oriented(pt(q + V(0.3, 0.), 1.5), [0.56, 0.36, 0.03], 0xb8433a, E);
        });
    }
}
/// A low wall to sit on, with a name cast into the long ones.
fn seat_wall(m: &mut Mesh, p: V, r: V, name: &str) {
    m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], CAST);
    m.bx(pt(p, 1.1), [r.0 * 2. + 0.1, 0.2, r.1 * 2. + 0.1], 0xcdb79c);
    if r.0 > r.1 {
        part(
            m,
            p,
            E,
            [0., 0.54, r.1],
            [r.0 * 2. - 0.1, 0.74, 0.06],
            0x3a3430,
        );
        say(m, p, E, [0., 0.54, r.1 + 0.05], name, 0.064, 0xffe6c0);
    } else {
        for i in -2..=2 {
            let q = p + V(-r.0, i as f32 * 0.9);
            part(m, q, W, [0., 0.5, 0.02], [0.5, 0.6, 0.06], 0x927a62);
        }
    }
}
/// The street piano, painted by whoever had paint.
fn piano(m: &mut Mesh, p: V, r: V, gay: [u32; 4]) {
    m.bx(pt(p, 0.05), [r.0 * 2., 0.1, r.1 * 2.], 0x603e26);
    let q = p + V(0., -0.28);
    m.bx(pt(q, 0.65), [1.7, 1.1, 0.62], gay[0]);
    m.bx(pt(q, 1.22), [1.8, 0.1, 0.72], gay[1]);
    for i in 0..6 {
        let x = i as f32 * 0.28 - 0.7;
        part(
            m,
            q,
            E,
            [x, 0.98, 0.32],
            [0.22, 0.36, 0.04],
            gay[(i + 2) % 4],
        );
        part(
            m,
            q,
            E,
            [x, 0.34, 0.32],
            [0.22, 0.42, 0.04],
            gay[(i + 1) % 4],
        );
    }
    part(m, q, E, [0., 0.72, 0.46], [1.6, 0.12, 0.34], gay[1]);
    part(m, q, E, [0., 0.79, 0.48], [1.5, 0.04, 0.24], 0xf0ece0);
    for i in 0..10 {
        part(
            m,
            q,
            E,
            [i as f32 * 0.15 - 0.68, 0.82, 0.42],
            [0.06, 0.04, 0.13],
            INK,
        );
    }
    m.bx(pt(p + V(0., 0.5), 0.5), [0.9, 0.14, 0.34], gay[2]);
    m.bx(pt(p + V(0., 0.5), 0.24), [0.7, 0.46, 0.2], INK);
}
/// The round bench in the middle, under the oldest locust on the mall.
fn hub(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.45), [r.0 * 2., 0.9, r.1 * 2.], 0x86746e);
    m.bx(pt(p, 0.98), [r.0 * 2. + 0.1, 0.2, r.1 * 2. + 0.1], 0xbb8851);
    m.bx(pt(p, 1.12), [r.0 * 2. - 1.4, 0.16, r.1 * 2. - 1.4], LAWN);
    for f in [E, W] {
        say(
            m,
            p + out(f) * r.0,
            f,
            [0., 0.48, 0.04],
            "16TH ST MALL",
            0.058,
            0xffd9a0,
        );
    }
    models::tree(m, p, 1.75);
    for i in 0..10 {
        let v = V(1.35, 0.).rot(i as f32 * TAU / 10.);
        m.rigid(pt(p + v, 1.2), |m| {
            ball(
                m,
                pt(p + v, 1.28),
                0.16,
                [0xc85a78, 0xe8e0d0, 0x8a56a8][i % 3],
            )
        });
    }
}
/// Poster column with playbills all around.
fn column(m: &mut Mesh, p: V, n: usize) {
    let names = ["JAZZ", "OPERA", "RODEO", "COMEDY"];
    m.bx(pt(p, 0.15), [1.4, 0.3, 1.4], 0x4a4c50);
    m.bx(pt(p, 1.2), [1.16, 2., 1.16], 0x2c4440);
    m.bx(pt(p, 2.26), [1.4, 0.28, 1.4], 0x2c4440);
    for (i, f) in [E, W].into_iter().enumerate() {
        let k = [0x8a3a34, 0x3c5a72, 0xa87c3c, 0x5c4470][(n + i) % 4];
        part(m, p, f, [0., 1.25, 0.59], [0.9, 1.5, 0.05], 0xe0d8c4);
        part(m, p, f, [0., 1.05, 0.62], [0.78, 0.9, 0.04], k);
        m.drum(p, 2.4, 0.02, 0.3, 0x8d9a94, 12);
        say(m, p, f, [0., 1.78, 0.63], names[(n + i) % 4], 0.024, k);
    }
}
/// White wedding carriage waiting for a couple. It points up the mall.
fn carriage(m: &mut Mesh, p: V, body: u32) {
    turned(m, p, |m| {
        let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
        for (x, y, z, w, h, d, k) in [
            (-1.5, 0.95, 0., 2.2, 0.5, 1.3, body),
            (-2.45, 1.35, 0., 0.45, 0.7, 1.4, INK),
            (-2.05, 1.36, 0., 0.45, 0.28, 1.1, 0x8a2a38),
            (-1., 1.36, 0., 0.45, 0.28, 1.1, 0x8a2a38),
            (-0.5, 1.4, 0., 0.45, 0.6, 1.2, body),
            (-0.1, 1., 0., 0.45, 0.1, 1.1, INK),
        ] {
            m.bx(at(x, y, z), [w, h, d], k);
        }
        for z in [-0.62, 0.62] {
            for (x, w) in [(-2.2, 0.66), (-0.5, 0.52)] {
                for i in 0..12 {
                    let g = |i: i32| {
                        let (s, c) = (i as f32 * TAU / 12.).sin_cos();
                        at(x + c * w * SLIM, w + s * w, z * 1.2)
                    };
                    bar(m, g(i), g(i + 1), 0.05, 0.05, 0xe6dcc6, 4);
                    if i % 2 == 0 {
                        bar(m, at(x, w, z * 1.2), g(i), 0.03, 0.03, 0xe6dcc6, 4);
                    }
                }
            }
            bar(
                m,
                at(-0.1, 0.8, z * 0.7),
                at(2.2, 1.05, z * 0.6),
                0.04,
                0.04,
                0x603e26,
                5,
            );
            m.glow(|m| m.bx(at(-0.2, 1.6, z), [0.14, 0.24, 0.14], 0xffc27a));
        }
        m.rigid(at(1.1, 0., 0.), |m| {
            super::larimer::horse(m, p - V(0.2, 0.), 0., [0x6a4630, 0x2a2220, body, 0xe8e0d0])
        });
    });
}
/// Lapis bear, bigger than a bus, peering into the convention center.
fn bear(m: &mut Mesh, p: V) {
    let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
    for z in [-1., 1.] {
        // Legs, arms and paws on the glass.
        bar(
            m,
            at(1.1, 0.4, z),
            at(0.7, 3.6, z * 0.8),
            0.78,
            1.1,
            BEAR,
            9,
        );
        bar(
            m,
            at(-1., 7.1, z * 1.1),
            at(-2.9, 8.1, z * 1.25),
            0.62,
            0.45,
            BEAR,
            8,
        );
        ball(m, at(-3.1, 8.3, z * 1.25), 0.55, BEAR);
        ball(m, at(-1.7, 10.15, z * 0.62), 0.36, BEAR);
    }
    bar(m, at(0.7, 3.1, 0.), at(0.2, 5.4, 0.), 1.75, 1.9, BEAR, 10);
    bar(m, at(0.2, 5.4, 0.), at(-1., 7.9, 0.), 1.9, 1.15, BEAR, 10);
    ball(m, at(0.9, 3.4, 0.), 1.75, BEAR);
    bar(m, at(-0.9, 7.6, 0.), at(-1.9, 9.1, 0.), 1.15, 1.05, BEAR, 9);
    ball(m, at(-2., 9.2, 0.), 1.15, BEAR);
    bar(m, at(-2.5, 9.1, 0.), at(-3.5, 8.9, 0.), 0.68, 0.42, BEAR, 8);
    ball(m, at(-3.55, 8.95, 0.), 0.22, INK);
    ball(m, at(2.35, 3.9, 0.), 0.42, BEAR);
}
/// Mast with a goods lift, from the endless rebuilding of the mall.
fn hoist(m: &mut Mesh, p: V, r: V) {
    let k = 0xb0582c;
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let q = p + V(x * (r.0 - 0.2), z * (r.1 - 0.2));
        m.bx(pt(q, 4.), [0.2, 8., 0.2], STEEL);
    }
    for j in 0..4 {
        let y = j as f32 * 2. + 1.;
        m.bx(pt(p, y + 1.), [r.0 * 2., 0.14, r.1 * 2.], 0xbb7244);
        for f in [E, W] {
            let (q, l) = if f.0 > 0. {
                (p + V(0., r.1 - 0.1), r.0)
            } else {
                (p - V(r.0 - 0.1, 0.), r.1)
            };
            let g = |x: f32, y: f32| pt(on(q, f, x * l, 0.), y);
            bar(m, g(-1., y - 1.), g(1., y + 1.), 0.05, 0.05, STEEL, 4);
            part(
                m,
                q,
                f,
                [0., y + 0.1, -0.1],
                [l * 1.9, 1.7, 0.05],
                [0x4c6a5c, 0x5a7868][j % 2],
            );
            part(m, q, f, [0., y + 0.6, 0.06], [l * 2., 0.1, 0.06], k);
        }
    }
    m.bx(pt(p, 8.5), [2.2, 1., 2.], k);
    say(
        m,
        p + V(0., r.1),
        E,
        [0., 3.1, 0.06],
        "OPEN SOON",
        0.056,
        0xffc070,
    );
}

// ---- Trains, buses and trucks ----
/// One light rail car, white with an orange and blue band.
fn train(m: &mut Mesh, p: V, r: V, front_east: bool) {
    let f = if front_east { E } else { E * -1. };
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.35), [w - 0.6, 0.5, d - 0.3], INK);
    let start = m.0.len();
    m.bx(pt(p, 1.75), [w, 2.5, d], 0xd9d8d2);
    m.bx(pt(p, 1.98), [w - 1.4, 1.1, d + 0.04], 0x14202b);
    m.bx(pt(p, 1.2), [w + 0.02, 0.26, d + 0.05], 0xb85a2c);
    m.bx(pt(p, 0.94), [w + 0.02, 0.18, d + 0.05], 0x2c4c78);
    m.bx(pt(p, 3.02), [w - 0.4, 0.18, d - 0.2], 0xb4b4ae);
    for s in [-1., 1.] {
        for i in -3..=3 {
            let x = i as f32 * 1.7;
            part(m, p, E, [x, 1.96, s * r.1], [0.14, 1.2, 0.12], 0xd9d8d2);
        }
        for x in [-4.2, -1., 1., 4.2] {
            part(m, p, E, [x, 1.6, s * r.1], [1., 2.1, 0.12], 0x99aebb);
            part(
                m,
                p,
                E,
                [x, 1.9, s * (r.1 + 0.05)],
                [0.8, 1.2, 0.06],
                0x14202b,
            );
        }
    }
    part(
        m,
        p,
        f,
        [r.0 - 0.02, 2.05, 0.],
        [0.12, 1.1, d - 0.4],
        0x14202b,
    );
    for z in [-0.8, 0.8] {
        m.glow(|m| part(m, p, f, [r.0 + 0.02, 0.85, z], [0.08, 0.2, 0.36], 0xffeec0));
    }
    // The gangway between its two halves, coolers and the pantograph.
    m.bx(pt(p, 1.75), [0.5, 2.56, d + 0.06], 0x33363c);
    for x in [-4., 3.8] {
        m.bx(pt(p + V(x, 0.), 3.2), [2.2, 0.3, 1.5], 0x92a1a6);
    }
    for (a, b) in [(V(-1., 0.), 3.15), (V(0.6, 0.), 4.1)] {
        m.bx(pt(p + a, b), [0.08, 0.08, 1.5], INK);
    }
    bar(
        m,
        pt(p - V(1., 0.), 3.15),
        pt(p + V(0.6, 0.), 4.1),
        0.04,
        0.04,
        INK,
        4,
    );
    let end = p + V(0., r.1);
    part(m, end, E, [-2.6, 2.74, 0.02], [2.6, 0.32, 0.08], INK);
    say(m, end, E, [-2.6, 2.74, 0.08], "DOWNTOWN", 0.03, 0xffa850);
    wolf::cutaway(m, start);
}
/// Long city bus with a bend in the middle.
fn long_bus(m: &mut Mesh, p: V, r: V) {
    let m = &mut m.coat();
    let (w, d) = (r.0 * 2., r.1 * 2.);
    for x in [-5., -1.6, 4.6] {
        for s in [-1., 1.] {
            part(
                m,
                p,
                E,
                [x, 0.46, s * (r.1 - 0.12)],
                [0.96, 0.92, 0.26],
                INK,
            );
            part(
                m,
                p,
                E,
                [x, 0.46, s * (r.1 + 0.03)],
                [0.46, 0.46, 0.06],
                STEEL,
            );
        }
    }
    m.bx(pt(p, 0.75), [w, 0.9, d - 0.06], 0xd9d8d2);
    let start = m.0.len();
    m.bx(pt(p, 1.95), [w, 1.5, d - 0.08], 0x14202b);
    m.bx(pt(p, 2.86), [w, 0.4, d - 0.06], 0xd9d8d2);
    m.bx(pt(p, 1.12), [w + 0.02, 0.2, d], 0xa8382e);
    for i in -7..=7 {
        let x = i as f32 * 0.88;
        for s in [-1., 1.] {
            part(
                m,
                p,
                E,
                [x, 1.95, s * (r.1 - 0.02)],
                [0.08, 1.5, 0.08],
                0x2b3036,
            );
        }
    }
    m.bx(pt(p + V(0.8, 0.), 1.7), [1., 2.7, d + 0.02], 0x33363c);
    for x in [-4.4, -1.4, 3.8] {
        m.bx(pt(p + V(x, 0.), 3.12), [1.8, 0.16, 1.4], 0x92a1a6);
    }
    wolf::cutaway(m, start);
}
/// Eighteen-wheeler that took a wrong turn off the interstate.
fn semi(m: &mut Mesh, p: V, r: V) {
    let d = r.1 * 2.;
    for x in [-5.6, -4.6, 1.6, 2.6, 5.4] {
        for s in [-1., 1.] {
            part(m, p, E, [x, 0.46, s * (r.1 - 0.2)], [0.9, 0.92, 0.36], INK);
        }
    }
    m.bx(pt(p, 0.8), [r.0 * 2. - 0.4, 0.3, d - 0.5], 0x33363c);
    let start = m.0.len();
    let q = p - V(1.6, 0.);
    m.bx(pt(q, 2.05), [9.8, 2.3, d], 0xd6d2c6);
    for i in -9..=9 {
        part(
            m,
            q + V(0., r.1),
            E,
            [i as f32 * 0.52, 2.05, 0.],
            [0.07, 2.2, 0.06],
            0xb8b4a8,
        );
    }
    part(
        m,
        q + V(0., r.1),
        E,
        [0., 2.1, 0.03],
        [7.2, 1.2, 0.06],
        0x3c5a48,
    );
    say(
        m,
        q + V(0., r.1),
        E,
        [0., 2.1, 0.08],
        "GREEN CHILE",
        0.1,
        0xf0e2c4,
    );
    let c = p + V(5., 0.);
    m.bx(pt(c, 1.7), [2.6, 1.9, d - 0.2], 0x3c5a48);
    m.bx(pt(c + V(0.7, 0.), 2.1), [1.3, 0.8, d - 0.14], 0x14202b);
    m.bx(pt(c - V(0.3, 0.), 2.9), [2., 0.6, d - 0.4], 0x3c5a48);
    for s in [-1., 1.] {
        bar(
            m,
            pt(c + V(-1.5, s), 1.),
            pt(c + V(-1.5, s), 3.6),
            0.09,
            0.09,
            STEEL,
            7,
        );
    }
    wolf::cutaway(m, start);
}
/// Glass shelter at a stop, with its name along the edge of the roof.
fn stop(m: &mut Mesh, p: V, r: V, name: &str) {
    m.bx(pt(p, 0.06), [r.0 * 2., 0.12, r.1 * 2.], 0x77736e);
    m.bx(pt(p + V(0., -0.3), 0.6), [r.0 * 1.7, 0.16, 0.5], 0xbb8851);
    m.bx(pt(p + V(0., -0.3), 0.3), [r.0 * 1.4, 0.5, 0.16], INK);
    for i in 0..5 {
        let x = (i as f32 / 2. - 1.) * (r.0 - 0.15);
        m.bx(pt(p + V(x, -r.1 + 0.12), 1.5), [0.1, 3., 0.1], 0x3c4450);
        if i < 4 {
            part(
                m,
                p + V(x + r.0 / 4., -r.1 + 0.12),
                E,
                [0., 1.5, 0.],
                [r.0 / 2. - 0.2, 1.9, 0.04],
                0x8fa8b0,
            );
        }
    }
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(s * (r.0 - 0.1), 0.), 1.5),
            [0.1, 2.4, r.1 * 2. - 0.1],
            0x3c4450,
        );
    }
    let start = m.0.len();
    m.bx(pt(p, 3.08), [r.0 * 2., 0.24, r.1 * 2.], 0x3c4450);
    pane_flat(m, p, r.0 * 2. - 0.3, r.1 * 2. - 0.3, 3.21, 0x6f8890);
    m.glow(|m| part(m, p, E, [0., 2.9, 0.], [r.0 * 1.6, 0.06, 0.2], 0xffd9a0));
    let q = p + V(0., r.1);
    part(m, q, E, [0., 3.1, 0.03], [r.0 * 2., 0.56, 0.1], 0x26303a);
    say(m, q, E, [0., 3.1, 0.1], name, 0.053, 0xffe0b0);
    wolf::cutaway(m, start);
}

/// Lunch on wheels, with the hatch open.
fn food_truck(m: &mut Mesh, p: V, r: V, east: bool) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let (body, cloth, name) = if east {
        (0x3f6a5c, 0x2f5a4c, "TAMALES")
    } else {
        (0x8a3a44, 0x7a2430, "PIEROGI")
    };
    for x in [-1.8, 1.7] {
        for s in [-1., 1.] {
            part(m, p, E, [x, 0.42, s * (r.1 - 0.15)], [0.8, 0.84, 0.32], INK);
        }
    }
    let start = m.0.len();
    m.bx(pt(p + V(0.5, 0.), 1.75), [w - 1., 2.5, d], body);
    m.bx(
        pt(p + V(-w / 2. + 0.6, 0.), 1.15),
        [1.2, 1.4, d - 0.1],
        body,
    );
    m.bx(
        pt(p + V(-w / 2. + 0.75, 0.), 2.05),
        [0.8, 0.9, d - 0.2],
        0x14202b,
    );
    m.bx(pt(p + V(0.5, 0.), 3.06), [w - 0.9, 0.24, d + 0.1], 0xe6dcc6);
    m.bx(pt(p + V(1.4, -0.3), 3.24), [1.1, 0.2, 0.9], 0x92a1a6);
    let q = p + V(0.5, r.1);
    m.glow(|m| pane(m, q, E, [0., 1.85, 0.03], 3., 1., 0xc08a4c, 0.9));
    for x in [-0.8, 0.5] {
        part(m, q, E, [x, 1.7, 0.05], [0.4, 0.7, 0.04], 0x4a3a34);
    }
    part(m, q, E, [0., 1.26, 0.2], [3.2, 0.1, 0.44], STEEL);
    awning(m, q, E, 0., 3.4, 2.35, [cloth, 0xe6dcc6]);
    part(m, q, E, [0., 0.86, 0.02], [3.4, 0.6, 0.06], 0x26282c);
    say(m, q, E, [0., 0.86, 0.07], name, 0.068, 0xffe0b0);
    wolf::cutaway(m, start);
}

// ---- Buildings in the field ----
/// The Paramount: deco terracotta, a marquee over Glenarm and a tall blade.
fn paramount(m: &mut Mesh, p: V, r: V) {
    let (h, q) = (8., p + V(0., r.1));
    block(m, p - V(0., 0.8), r - V(0., 0.8), h, 0x896062, 1);
    m.bx(
        pt(p + V(0., r.1 - 0.8), 4.6),
        [r.0 * 2., 9.2, 1.6],
        0xe2d2b0,
    );
    m.bx(
        pt(p + V(0., r.1 - 0.8), 9.7),
        [r.0 * 1.3, 1.2, 1.6],
        0xe2d2b0,
    );
    m.bx(
        pt(p + V(0., r.1 - 0.8), 10.5),
        [r.0 * 0.7, 0.8, 1.6],
        0xe2d2b0,
    );
    for x in [-3.95, -2.45, -0.85, 0.85, 2.45, 3.95] {
        part(m, q, E, [x, 5.2, 0.08], [0.5, 9.2, 0.4], 0xf0e2c4);
        part(m, q, E, [x, 9.95, 0.08], [0.32, 0.5, 0.3], 0xb0843c);
    }
    for (x, w) in [(-1.65, 1.), (0., 1.1), (1.65, 1.)] {
        arch(m, q, E, [x, 4.6, 0.06], w, 4.1, 0x273846, 0xb0843c);
        for (j, k) in [0x9c5a3c, 0x4c7a6c, 0xa8843c].into_iter().enumerate() {
            m.glow(|m| {
                pane(
                    m,
                    q,
                    E,
                    [x, 5.3 + j as f32 * 0.95, 0.1],
                    w * 0.7,
                    0.8,
                    k,
                    0.8,
                )
            });
        }
    }
    for x in [-3.2, 3.2] {
        for y in [5.3, 7.3] {
            window(m, q, E, x, y, 0.7, 1.2, 0xb0843c);
        }
    }
    // Lobby doors, posters and the marquee.
    for i in -2..=2 {
        let x = i as f32 * 1.1;
        part(m, q, E, [x, 1.3, 0.05], [1., 2.6, 0.12], 0x8a5a2c);
        m.glow(|m| pane(m, q, E, [x, 1.4, 0.13], 0.74, 2., 0xd09a58, 0.9));
    }
    for (x, k) in [(-3.4, 0x8a3a34), (3.4, 0x3c5a72)] {
        part(m, q, E, [x, 1.6, 0.06], [0.9, 1.6, 0.12], 0xb0843c);
        part(m, q, E, [x, 1.6, 0.12], [0.72, 1.4, 0.06], k);
    }
    part(m, q, E, [0., 3.6, 0.9], [7.6, 1.1, 1.7], 0x7a2430);
    part(m, q, E, [0., 4.2, 0.9], [7.8, 0.14, 1.9], 0xb0843c);
    part(m, q, E, [0., 3.02, 0.9], [7.8, 0.12, 1.9], 0xb0843c);
    m.glow(|m| part(m, q, E, [0., 2.94, 0.9], [7.2, 0.06, 1.5], 0xffd9a0));
    say(m, q, E, [0., 3.62, 1.79], "PARAMOUNT", 0.12, 0xffe2a0);
    // Blade over the pavement.
    let b = on(q, E, -3.7, 0.9);
    part(m, b, CAM, [0., 9.2, 0.], [1.1, 7.6, 0.4], 0x7a2430);
    for (i, c) in "PARAMOUNT".chars().enumerate() {
        say(
            m,
            b,
            CAM,
            [0.06, 12.45 - i as f32 * 0.8, 0.23],
            &c.to_string(),
            0.068,
            0xffe2a0,
        );
    }
    part(m, b, CAM, [0., 13.2, 0.], [1.4, 0.5, 0.5], 0xb0843c);
}
/// Parking deck with an open top.
fn garage(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 3.9), [w - 1.2, 7.8, d - 1.2], 0x33363c);
    for j in 1..=3 {
        let y = j as f32 * 2.56;
        m.bx(pt(p, y), [w, 0.3, d], 0xa89e90);
        for f in [E, W] {
            let (q, l) = if f.0 > 0. {
                (p + V(0., r.1), r.0)
            } else {
                (p - V(r.0, 0.), r.1)
            };
            part(m, q, f, [0., y + 0.3, -0.1], [l * 2., 0.72, 0.2], 0xb8ac9c);
            let n = (l * 2. / 2.8) as i32;
            for i in 0..=n {
                let x = (i as f32 / n as f32 - 0.5) * (l * 2. - 0.5);
                part(m, q, f, [x, y - 1.3, -0.2], [0.5, 2.6, 0.5], 0xa89e90);
                if i < n && j < 3 {
                    m.glow(|m| {
                        part(
                            m,
                            q,
                            f,
                            [x + 1.2, y + 2., -0.55],
                            [0.9, 0.08, 0.1],
                            0xd8c890,
                        )
                    });
                }
            }
        }
    }
    for s in [-1., 1.] {
        m.bx(pt(p + V(s * (r.0 - 0.1), 0.), 8.1), [0.2, 0.7, d], 0xb8ac9c);
        m.bx(pt(p + V(0., s * (r.1 - 0.1)), 8.1), [w, 0.7, 0.2], 0xb8ac9c);
    }
    for i in 0..7 {
        let z = i as f32 * 2.5 - 7.5;
        m.line(p + V(-3.8, z), p + V(-1., z), 7.87, 0.1, 0xe1e2cf);
    }
    m.bx(pt(p + V(2., 5.), 9.3), [3.2, 2.8, 3.4], 0xa89e90);
    say(
        m,
        p + V(2., 6.7),
        E,
        [0., 9.7, 0.06],
        "PARK",
        0.09,
        0xffd090,
    );
}
/// Shops on the mall. `n` tells the eight of them apart.
fn arcade(m: &mut Mesh, p: V, r: V, h: f32, n: usize) {
    let (walls, kind) = [
        ([REDDISH, PALE], Skin::Punched),
        ([0xd3bd96, 0x9c7c58], Skin::Piers),
        ([0x896062, PALE], Skin::Punched),
        ([0xc9c2b4, 0x7c7468], Skin::Ribbon),
    ][n % 4];
    block(m, p, r, h, walls[0], n);
    let top = (4.2, h - 0.6);
    let row: [&[(&str, u32, u32)]; 4] = [
        &[
            ("BOOTS", 0x7a3a2c, 0xffd090),
            ("COFFEE", 0x2f5a4c, 0xffe0b0),
            ("BOOKS", 0x34506c, 0xffd090),
        ],
        &[
            ("16TH ST", 0x8a2f34, 0xffd090),
            ("CANDY", 0x9c5a78, 0xffc0d8),
        ],
        &[("PIZZA", 0x8a2f34, 0xffc080), ("GIFTS", 0x34506c, 0xffe0b0)],
        &[("SHOES", 0x5a4470, 0xffe0b0), ("TOYS", 0x2f5a4c, 0xffd090)],
    ];
    let row = row[n % 4];
    if p.0 > 0. {
        let q = p - V(r.0, 0.);
        shops(m, q, W, r.1 * 2., row);
        skin(m, q, W, r.1 * 2. - 0.4, top, kind, walls);
        let q = p + V(0., r.1);
        shops(m, q, E, r.0 * 2., &row[..2]);
        skin(m, q, E, r.0 * 2. - 0.4, top, kind, walls);
        return;
    }
    // West of the mall we see these from behind, and their fronts from above.
    let q = p + V(0., r.1);
    shops(m, q, E, r.0 * 2., &row[..2]);
    skin(m, q, E, r.0 * 2. - 0.4, top, kind, walls);
    awning(
        m,
        p + V(r.0, 0.),
        W * -1.,
        0.,
        r.1 * 2. - 0.6,
        2.35,
        [row[0].1, 0xe6dcc6],
    );
    let q = p - V(r.0, 0.);
    skin(m, q, W, r.1 * 2. - 1., (3.6, h - 0.6), Skin::Punched, walls);
    fire_escape(m, q, W, r.1 * 0.4, ((h - 3.) / 2.5) as usize);
    part(m, q, W, [-r.1 * 0.4, 1.2, 0.05], [1.1, 2.3, 0.12], 0x4a5458);
    part(m, q, W, [r.1 * 0.3, 1.4, 0.05], [2.4, 2.7, 0.1], 0x6a6a66);
}
/// Offices behind the shops, facing 17th or 15th.
fn offices(m: &mut Mesh, p: V, r: V, h: f32, left: bool) {
    let (walls, kind) = if left {
        ([0xc49474, PALE], Skin::Punched)
    } else {
        ([0xb8ac9c, 0x6a5c50], Skin::Piers)
    };
    block(m, p, r, h, walls[0], 4 + usize::from(left));
    for (f, l) in [(E, r.0), (W, r.1)] {
        let q = p + out(f) * if f.0 > 0. { r.1 } else { r.0 };
        skin(m, q, f, l * 2. - 0.4, (3.4, h - 0.6), kind, walls);
        front(m, q, f, l * 1.8, 2, 0x3c3a3c, 0x8a7048);
        part(m, q, f, [0., 3.1, 0.12], [l * 2. + 0.1, 0.3, 0.36], PALE);
    }
}

// ---- Downtown around the zone ----
/// Tall fronts along 17th Street. They face the field, so they may go up and up.
fn seventeenth(m: &mut Mesh) {
    let x = 43.95;
    // Middle z, width, height, how it is built, and its base.
    for (i, (z, w, h, kind, walls)) in [
        (-47., 10.8, 22., Skin::Curtain, [0x40525c, 0x8996aa]),
        (-35.8, 11.6, 27., Skin::Ribbon, [0x9c7c6c, 0x6a4c40]),
        (-24.6, 10.8, 18., Skin::Piers, [0xd8c8a8, 0x927a5c]),
        (-15.6, 7.2, 13., Skin::Punched, [REDDISH, PALE]),
        (-6., 12., 30., Skin::Curtain, [0x54666c, 0xa0a7aa]),
        (6., 12., 21., Skin::Piers, [0xb0a498, 0x5c5450]),
        (17., 10., 15., Skin::Ribbon, [0xc6bcac, 0x7c7468]),
        (28.4, 12.8, 25., Skin::Ribbon, [0x6a5048, 0x3c3230]),
        (43.6, 17.6, 14., Skin::Punched, [0xa05a42, 0xb87c5c]),
    ]
    .into_iter()
    .enumerate()
    {
        let q = V(x, z);
        m.bx([x + 6.02, h / 2., z], [12., h, w], walls[0]);
        skin(m, q, W, w - 0.3, (4.4, h - 0.8), kind, walls);
        part(m, q, W, [0., h - 0.2, 0.1], [w, 0.8, 0.5], walls[1]);
        roofing(m, V(x + 6.02, z), V(6., w / 2.), h, i);
        if z == 17. {
            portal(m, q, w);
            continue;
        }
        // Lobby: tall glass, a lit ceiling and a canopy over the doors.
        part(m, q, W, [0., 4.2, 0.16], [w, 0.5, 0.5], PALE);
        pane(m, q, W, [0., 2., 0.05], w - 0.6, 3.9, PANE, 1.);
        m.glow(|m| pane(m, q, W, [0., 3.4, 0.07], w - 1.2, 0.7, 0xb8874c, 0.7));
        for j in 0..=(w / 1.8) as i32 {
            let u = -w / 2. + 0.3 + j as f32 * (w - 0.6) / (w / 1.8).floor();
            part(m, q, W, [u, 2.1, 0.14], [0.26, 4.2, 0.32], walls[1]);
        }
        part(m, q, W, [0., 2.9, 0.4], [3., 0.16, 0.7], 0x3c4450);
        m.glow(|m| pane(m, q, W, [0., 1.3, 0.09], 1.8, 2.4, 0xd8a868, 0.8));
    }
    // The old red sandstone hotel at the top of the street.
    let q = V(x, 43.6);
    for j in -4..=4 {
        arch(m, q, W, [j as f32 * 1.9, 9.6, 0.1], 1.1, 3., PANE, 0xb87c5c);
    }
    for (z, name, k) in [
        (43.6, "GRAND HOTEL", 0xffd090),
        (6., "FIRST TRUST", 0xffe0b0),
        (-24.6, "EXCHANGE", 0xffe0b0),
    ] {
        part(m, V(x, z), W, [0., 4.9, 0.3], [9., 1., 0.14], 0x2b2826);
        say(m, V(x, z), W, [0., 4.9, 0.4], name, 0.1, k);
    }
}
/// The trains leave through the ground floor of this one.
fn portal(m: &mut Mesh, q: V, w: f32) {
    pane(m, q, W, [0., 2.1, 0.05], w - 1., 4.2, 0x16181c, 1.);
    for u in [-4.7, 0., 4.7] {
        part(m, q, W, [u, 2.2, 0.16], [0.6, 4.4, 0.4], 0xa89e90);
    }
    part(m, q, W, [0., 4.4, 0.2], [w, 0.7, 0.5], 0xa89e90);
    say(m, q, W, [0., 4.42, 0.5], "ALL TRAINS", 0.07, 0xffc070);
    for u in [-2.4, 2.4] {
        m.glow(|m| part(m, q, W, [u, 3.7, 0.12], [0.3, 0.3, 0.1], 0xff4030));
    }
}
/// The west wall along 15th. We mostly see its roofs.
fn fifteenth(m: &mut Mesh) {
    for (i, (a, b, wall)) in [
        (-52.4, -38., 0x975645),
        (-38., -22., 0xb8ac9c),
        (-22., -12., 0x896062),
        (-12., 0., 0xc49474),
        (0., 12., 0x9c8a78),
        (30., 41.2, REDDISH),
        (41.2, 52.4, 0xc2b294),
    ]
    .into_iter()
    .enumerate()
    {
        let (p, r) = (V(-49.95, (a + b) / 2.), V(6.05, (b - a) / 2.));
        fade(m, p, r, |m| {
            block(m, p, r, 8., wall, i + 2);
            // Awnings show over the edge on 15th.
            let k = [0x7a3a2c, 0x34506c, 0x2f5a4c][i % 3];
            awning(
                m,
                p + V(r.0 - 0.1, 0.),
                W * -1.,
                0.,
                r.1 * 2. - 2.,
                2.6,
                [k, 0xe6dcc6],
            );
            if i % 3 == 1 {
                roof_garden(m, p - V(0., r.1 * 0.3), 8.1);
            }
        });
    }
    convention_center(m);
}
fn roof_garden(m: &mut Mesh, q: V, h: f32) {
    m.bx(pt(q, h + 0.08), [7., 0.14, 6.], 0x67442e);
    for s in [-1., 1.] {
        m.bx(pt(q + V(s * 3.2, 0.), h + 0.4), [0.6, 0.7, 5.6], 0x4a3a30);
        m.bx(pt(q + V(s * 3.2, 0.), h + 0.8), [0.5, 0.3, 5.4], LAWN);
        let p = q + V(s * 1.3, s * 1.2);
        m.drum(p, h + 0.15, 0.7, 0.5, 0xbb8851, 14);
        bar(m, pt(p, h), pt(p, h + 2.3), 0.04, 0.04, 0xe0dccc, 5);
        for i in 0..8 {
            let v = |i: i32| pt(p + V(1.3, 0.).rot(i as f32 * TAU / 8.), h + 2.);
            m.tri(
                v(i),
                v(i + 1),
                pt(p, h + 2.5),
                [0x8a2f34, 0xe6dcc6][i as usize % 2],
                1.,
            );
        }
    }
}
/// Long hall whose roof falls towards 15th, so that the bear looking in stays in view.
fn convention_center(m: &mut Mesh) {
    const HIGH: f32 = 9.8;
    const LOW: f32 = 7.9;
    let (p, r) = (V(-49.95, 21.), V(6.05, 9.));
    fade(m, p, r, |m| {
        m.bx(pt(p, 3.7), [r.0 * 2. - 0.2, 7.4, r.1 * 2.], 0xb9bcbc);
        let v = |x: f32, z: f32, y: f32| pt(p + V(x * r.0, z * r.1), y);
        for i in 0..12 {
            let (a, b) = (i as f32 / 6. - 1., (i + 1) as f32 / 6. - 1.);
            m.quad(
                [
                    v(-1., a, HIGH),
                    v(-1., b, HIGH),
                    v(1., b, LOW),
                    v(1., a, LOW),
                ],
                if i % 2 == 0 { 0x8996aa } else { 0x7c8a9a },
                1.,
            );
            bar(
                m,
                v(-1., a, HIGH + 0.05),
                v(1., a, LOW + 0.05),
                0.06,
                0.06,
                0xd8dcdc,
                4,
            );
        }
        m.quad(
            [
                v(-1., 1., 7.4),
                v(1., 1., 7.4),
                v(1., 1., LOW),
                v(-1., 1., HIGH),
            ],
            PANE,
            1.,
        );
        bar(m, v(1., -1., LOW), v(1., 1., LOW), 0.14, 0.14, 0xe6e8e4, 6);
        for i in 0..3 {
            let q = p + V(-2.4, i as f32 * 5. - 5.);
            m.bx(pt(q, 9.3), [1.6, 0.9, 2.4], 0x92a1a6);
        }
    });
}
/// Blocks north of Lawrence and south of Glenarm, and the far roofs either side.
fn skyline(m: &mut Mesh) {
    for (i, (x, w, h, kind, walls)) in [
        (-38., 13., 13., Skin::Punched, [0xc49474, PALE]),
        (-22.6, 16.6, 19., Skin::Curtain, [0x54666c, 0xa0a7aa]),
        (22., 15.4, 12., Skin::Punched, [REDDISH, PALE]),
        (37., 14., 17., Skin::Piers, [0xd3c4a4, 0x8a7458]),
        (56., 22., 24., Skin::Ribbon, [0x9c7c6c, 0x6a4c40]),
        (-56., 22., 9., Skin::Punched, [0x896062, PALE]),
    ]
    .into_iter()
    .enumerate()
    {
        let q = V(x, -55.);
        m.bx([x, h / 2., -63.], [w, h, 16.], walls[0]);
        skin(m, q, E, w - 0.4, (4.3, h - 0.7), kind, walls);
        part(m, q, E, [0., h - 0.2, 0.1], [w + 0.2, 0.7, 0.5], walls[1]);
        roofing(m, V(x, -63.), V(w / 2., 8.), h, i);
        let names: [(&str, u32, u32); 4] = [
            ("BAGELS", 0x7a3a2c, 0xffd090),
            ("RECORDS", 0x34506c, 0xffe0b0),
            ("FLOWERS", 0x2f5a4c, 0xffd0e0),
            ("NOODLES", 0x8a2f34, 0xffc080),
        ];
        shops(m, q, E, w, &[names[i % 4], names[(i + 1) % 4]]);
    }
    for (i, (x, w)) in [
        (-52., 24.),
        (-32., 15.),
        (-19.6, 9.6),
        (20., 10.),
        (33., 15.),
        (53., 24.),
    ]
    .into_iter()
    .enumerate()
    {
        let (p, r) = (V(x, 63.), V(w / 2., 8.));
        fade(m, p, r, |m| {
            block(
                m,
                p,
                r,
                4.4 + (i % 3) as f32 * 0.8,
                [0x975645, 0xc2b294, 0x896062, 0xb8ac9c][i % 4],
                i + 3,
            );
            skin(
                m,
                p - V(r.0, 0.),
                W,
                15.,
                (1., 4.),
                Skin::Punched,
                [PALE, PALE],
            );
            if i % 2 == 0 {
                roof_garden(m, p, 4.5 + (i % 3) as f32 * 0.8);
            }
        });
    }
    // Second rows, only ever seen over the first.
    for i in 0..7 {
        let z = i as f32 * 15. - 45.;
        let h = 12. + chance(z, 3.) * 3.;
        for (x, up) in [(-66., 0.), (66., 14.)] {
            let p = V(x, z);
            m.bx(
                pt(p, (h + up) / 2.),
                [19.6, h + up, 14.6],
                [0x8c7a6a, 0x6e7274, 0x9a8874][i % 3],
            );
            roofing(m, p, V(9.8, 7.3), h + up, i);
        }
    }
}

// ---- Ground ----
/// Granite pavers in charcoal, light gray and Colorado red, set in big diamonds
/// like the back of a rattlesnake.
fn granite(m: &mut Mesh, z: (f32, f32)) {
    let step = 0.9;
    let (nx, n0, n1) = (
        (13.6 / step * 2.) as i32,
        (z.0 / step * 2.).ceil() as i32,
        (z.1 / step * 2.).floor() as i32,
    );
    for i in -nx..=nx {
        for j in n0..=n1 {
            if (i + j).rem_euclid(2) != 0 {
                continue;
            }
            let (x, y) = (i as f32 * step / 2., j as f32 * step / 2.);
            // Steps from the center of the nearest big diamond, 0 to 8.
            let near = |v: i32| (v + 8).rem_euclid(16) - 8;
            let (a, b) = (near(i).abs(), near(j).abs());
            let d = (a + b).min(16 - a - b) / 2;
            let k = match d {
                0 => 0x5a5354,
                1 => 0x94665a,
                2 => 0xb8a998,
                3 => 0x6c6464,
                _ => 0xa89a8c,
            };
            let r = step / 2. - 0.02;
            let s = 0.93 + 0.1 * chance(x, y);
            m.quad(
                [
                    [x - r, 0.012, y],
                    [x, 0.012, y + r],
                    [x + r, 0.012, y],
                    [x, 0.012, y - r],
                ],
                k,
                s,
            );
        }
    }
}
/// Pavement with joints and a pale kerb around it.
fn paving(m: &mut Mesh, a: V, b: V, k: u32) {
    slab(m, a, b, 0.012, k);
    let (mut x, mut z) = (a.0 + 1.6, a.1 + 1.6);
    while x < b.0 - 0.3 {
        m.line(V(x, a.1), V(x, b.1), 0.019, 0.05, 0x625c58);
        x += 1.6;
    }
    while z < b.1 - 0.3 {
        m.line(V(a.0, z), V(b.0, z), 0.019, 0.05, 0x625c58);
        z += 1.6;
    }
    for (c, d) in [
        (a, V(b.0, a.1)),
        (V(a.0, b.1), b),
        (a, V(a.0, b.1)),
        (V(b.0, a.1), b),
    ] {
        m.line(c, d, 0.026, 0.22, 0xb4ada0);
    }
}
fn dashes(m: &mut Mesh, a: V, b: V, k: u32) {
    let d = (b - a).unit();
    for i in 0..((b - a).len() / 3.) as i32 {
        let q = a + d * (i as f32 * 3. + 0.8);
        m.line(q, q + d * 1.4, 0.02, 0.1, k);
    }
}
/// Bars of a crossing, laid out from `a` to `b`.
fn zebra(m: &mut Mesh, a: V, b: V) {
    let d = (b - a).unit();
    for i in 0..=((b - a).len() / 1.1) as i32 {
        let q = a + d * (i as f32 * 1.1);
        m.line(q - out(d) * 0.9, q + out(d) * 0.9, 0.022, 0.5, 0xc9c6b8);
    }
}
const CROSS: [f32; 4] = [-47., -17., 17., 47.];
fn land(m: &mut Mesh) {
    slab(m, V(-104., -80.), V(104., 80.), 0.002, ROAD);
    slab(m, V(-14., -80.), V(14., 80.), 0.007, 0x6a605c);
    for z in [
        (-80., -51.),
        (-43., -21.),
        (-13., 13.),
        (21., 43.),
        (51., 80.),
    ] {
        granite(m, z);
        for x in [-14_f32, -7.2, -3.4, 3.4, 7.2, 14.] {
            let wide = if x.abs() > 13. { 0.3 } else { 0.2 };
            m.line(V(x, z.0), V(x, z.1), 0.026, wide, 0x8f8782);
        }
    }
    for z in CROSS {
        let half = if z.abs() > 40. { 4.2 } else { 4. };
        slab(m, V(-14.2, z - half), V(14.2, z + half), 0.015, 0x56505a);
        for s in [-1., 1.] {
            zebra(
                m,
                V(-13., z + s * (half - 1.1)),
                V(13., z + s * (half - 1.1)),
            );
            zebra(m, V(s * 12.9, z - 2.), V(s * 12.9, z + 2.));
            if z != 17. {
                dashes(m, V(s * 14.6, z), V(s * 37., z), 0xb8892c);
            }
        }
    }
    // Rails set into California, with the wires' poles drawn elsewhere.
    for z in [15.6, 18.6] {
        slab(m, V(-44.8, z - 1.1), V(44.8, z + 1.1), 0.028, 0x77716c);
        for s in [-0.6, 0.6] {
            m.line(V(-44.8, z + s), V(44.8, z + s), 0.036, 0.16, 0x33302f);
            m.line(V(-44.8, z + s), V(44.8, z + s), 0.043, 0.07, 0x9caabd);
        }
    }
    for s in [-1., 1.] {
        let rect = |a: (f32, f32), z: (f32, f32)| {
            let (l, r) = (s * a.0, s * a.1);
            (V(l.min(r), z.0), V(l.max(r), z.1))
        };
        // Pavements around each block, then what is inside it.
        for z in [(-43., -21.), (21., 43.)] {
            let (a, b) = rect((14., 37.4), z);
            paving(m, a, b, WALK);
            let (a, b) = rect((25.1, 28.3), (z.0 + 1.2, z.1 - 1.2));
            slab(m, a, b, 0.032, LOT);
        }
        let (a, b) = rect((14., 37.4), (-13., 13.));
        paving(m, a, b, 0xab9a86);
        for (x, z) in [
            ((24.2, 34.4), (1.2, 7.6)),
            ((27.6, 36.8), (8.4, 12.2)),
            ((33.8, 36.9), (-12.2, -3.)),
            ((23.8, 33.6), (-12.4, -9.4)),
            ((15., 22.6), (7.4, 12.2)),
        ] {
            let z = if s < 0. { (-z.1, -z.0) } else { z };
            let (a, b) = rect(x, z);
            slab(m, a, b, 0.034, LAWN);
            for (c, d) in [
                (a, V(b.0, a.1)),
                (V(a.0, b.1), b),
                (a, V(a.0, b.1)),
                (V(b.0, a.1), b),
            ] {
                m.line(c, d, 0.04, 0.24, 0xcdb79c);
            }
            // Flowers in the grass.
            for i in 0..14 {
                let u = V(chance(i as f32, x.0), chance(x.1, i as f32));
                let q = a + V((b.0 - a.0) * u.0, (b.1 - a.1) * u.1);
                pane_flat(
                    m,
                    q,
                    0.16,
                    0.16,
                    0.05,
                    [0xe0d8e8, 0xc85a78, 0xe0b060][i % 3],
                );
            }
        }
        dashes(m, V(s * 41., -43.), V(s * 41., 43.), 0xb8892c);
        let (a, b) = rect((43.2, 44.4), (-52.4, 52.4));
        slab(m, a, b, 0.012, WALK);
        for z in [-43., -21., -13., 13., 21., 43.] {
            zebra(m, V(s * 38.2, z), V(s * 43., z));
        }
        let (a, b) = rect((14., 100.), (-56., -51.2));
        paving(m, a, b, WALK);
        let (a, b) = rect((14., 100.), (51.2, 55.4));
        paving(m, a, b, WALK);
    }
    for (r, w, k) in [
        (4.7, 0.5, 0x4a4648),
        (5.2, 0.3, 0x9a5c4c),
        (5.6, 0.2, 0xc8b8a4),
    ] {
        m.ring(V(0., 0.), 0.034, r, w, k, 120);
    }
    // Puddles, drains and patches.
    for i in 0..70 {
        let q = V(
            chance(i as f32, 1.) * 88. - 44.,
            chance(2., i as f32) * 102. - 51.,
        );
        let street = CROSS.iter().any(|z| (q.1 - z).abs() < 3.);
        if street || q.0.abs() > 38.6 {
            let v = E.rot(i as f32);
            m.line(q, q + v * 1.6, 0.0165 + i as f32 * 0.00004, 1., 0x494f54);
        }
    }
    for q in [
        V(4., -15.),
        V(-22., 47.),
        V(41., -30.),
        V(-41., 5.),
        V(24., -46.),
        V(-41., -44.),
    ] {
        m.drum(q, 0.02, 0.012, 0.46, 0x33363c, 20);
        m.ring(q, 0.036, 0.3, 0.05, 0x5c5e62, 16);
    }
}

// ---- Dressing ----
/// The mall's own lamp: a tall post and a crown of globes.
fn globes(m: &mut Mesh, q: V, banner: Option<u32>) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., 0.4, 0.2, 0x2f3a38, 10);
        bar(m, pt(q, 0.4), pt(q, 4.3), 0.08, 0.06, 0x2f3a38, 7);
        for i in 0..4 {
            let v = V(0.44, 0.).rot(i as f32 * PI / 2. + 0.4);
            bar(m, pt(q, 3.8), pt(q + v, 4.), 0.035, 0.035, 0x2f3a38, 4);
            m.glow(|m| ball(m, pt(q + v, 4.18), 0.19, 0xffd9a0));
        }
        m.glow(|m| ball(m, pt(q, 4.5), 0.22, 0xffd9a0));
        if let Some(k) = banner {
            m.oriented(pt(q + CAM * 0.42, 2.9), [0.66, 1.2, 0.03], k, CAM);
            m.oriented(pt(q + CAM * 0.42, 2.75), [0.4, 0.4, 0.05], 0xe6dcc6, CAM);
            bar(
                m,
                pt(q, 3.52),
                pt(q + CAM * 0.8, 3.52),
                0.02,
                0.02,
                0x2f3a38,
                4,
            );
        }
    });
}
/// Lamps on the mall, then along the streets and in the park. Repeats turned.
const LAMPS: [(f32, f32); 13] = [
    (2.6, 12.),
    (-2.6, 25.4),
    (2.6, 33.2),
    (-2.6, 41.4),
    (7.7, -41.6),
    (7.7, -21.8),
    (13.2, 12.),
    (7.7, 25.),
    (23.6, 6.8),
    (33.8, -11.4),
    (36.9, 22.),
    (36.9, -42.4),
    (29.4, 11.6),
];
fn dressing(m: &mut Mesh) {
    for s in [-1., 1.] {
        for (i, (x, z)) in LAMPS.into_iter().enumerate() {
            let k = [0x7a3a2c, 0x34506c, 0x2f5a4c][i % 3];
            globes(m, V(x, z) * s, (i < 8).then_some(k));
        }
        // Poles, arms and wires over the trains.
        for x in [16., 30., 43.6] {
            let q = V(s * x, 20.6);
            bar(m, pt(q, 0.), pt(q, 6.), 0.12, 0.09, 0x3c4450, 7);
            bar(
                m,
                pt(q, 5.7),
                pt(q - V(0., 5.6), 5.7),
                0.05,
                0.04,
                0x3c4450,
                5,
            );
        }
        // Signals at the crossings.
        for z in CROSS {
            let q = V(s * 14.3, z - 4.4);
            m.rigid(pt(q, 0.), |m| {
                bar(m, pt(q, 0.), pt(q, 3.4), 0.08, 0.06, 0x33363c, 6);
                m.oriented(pt(q + V(0., 0.16), 3.), [0.34, 0.95, 0.26], INK, CAM);
                for (j, k) in [0xc03028, 0x4a3a1c, 0x1c3a28].into_iter().enumerate() {
                    let c = pt(on(q + V(0., 0.16), CAM, 0., 0.16), 3.3 - j as f32 * 0.3);
                    m.glow(|m| bulb(m, c, 0.1, k));
                }
            });
        }
        for (x, z) in [
            (14.8, -20.4),
            (36.8, -12.4),
            (14.8, 42.),
            (30., 51.8),
            (14.6, 21.6),
        ] {
            let q = V(s * x, z);
            m.rigid(pt(q, 0.), |m| {
                bar(m, pt(q, 0.), pt(q, 0.6), 0.14, 0.12, 0x9c3a30, 8);
                ball(m, pt(q, 0.64), 0.14, 0x9c3a30);
            });
        }
        for (x, z) in [
            (13.4, -36.),
            (13.4, 24.8),
            (7.8, -8.),
            (24.4, -12.4),
            (37., 28.),
        ] {
            let q = V(x, z) * s;
            m.rigid(pt(q, 0.), |m| {
                bar(m, pt(q, 0.), pt(q, 0.9), 0.24, 0.28, 0x2f3a38, 9);
                bar(m, pt(q, 0.88), pt(q, 1.), 0.32, 0.2, 0x4a5458, 9);
            });
        }
        // Lights strung over the passages between shops.
        for (x, z) in [(14.5, -31.2), (14.5, 29.4)] {
            for i in 0..3 {
                let x = x + i as f32 * 3.4;
                festoon(m, V(x, z) * s, V(x + 3.4, z + 0.4) * s);
            }
        }
        for (x, z) in [(9., 16.8), (9., 14.), (16.8, 20.), (12.2, 20.2)] {
            let q = V(x, z) * s;
            prop(m, pt(q, 0.), |m| cone(m, q));
        }
        for (x, z) in [
            (17., -53.),
            (30., -53.),
            (-17., 53.4),
            (-31., 53.4),
            (20., 53.4),
            (42., 53.4),
        ] {
            models::tree(m, V(s * x, z), 1.25);
        }
    }
    for z in [15.6, 18.6] {
        for x in 0..12 {
            let a = x as f32 * 7.4 - 44.4;
            bar(m, [a, 5.6, z], [a + 7.4, 5.6, z], 0.018, 0.018, INK, 3);
        }
    }
    // Trees and buses go on up and down the mall past the line.
    for (x, z) in [
        (-1.2, -56.),
        (1.2, -63.),
        (-1.2, -70.),
        (1.2, 56.),
        (-1.2, 63.),
    ] {
        models::tree(m, V(x, z), 1.3);
        m.bx([x, 0.37, z], [2., 0.74, 2.], 0x968373);
    }
    m.rigid([5.3, 0., -60.], |m| mall::shuttle(m, V(5.3, -60.)));
}
/// Shoppers, riders and pigeons. They have no cover.
fn crowd(m: &mut Mesh) {
    use Act::*;
    for (x, z, h, f, w, act) in [
        (10.2, -30.2, 0., V(1., -0.1), TWEED, Wait),
        (12.8, -31.6, 0., V(-0.8, 0.6), PLUM, Hip),
        (-10.2, 32., 0., V(0.4, 1.), DENIM, Wait),
        (13.1, -34.4, 0., V(-0.6, 1.), PARKA, Wait),
        (9.4, 22.6, 0.1, V(0., 1.), TWEED, Sit),
        (11.8, 22.6, 0.1, V(0., 1.), DENIM, Sit),
        (-9.6, -22.9, 0.1, V(0., 1.), PARKA, Sit),
        (7.8, 30.4, 0., V(1., 0.4), LAPELS, Wait),
        (-7.8, -31., 0., V(-1., 0.4), LAPELS, Wait),
        (17., -0.8, 0., V(-0.2, 1.), PLUM, Wait),
        (18., -0.6, 0., V(-1., 0.3), TWEED, Hip),
        (22.2, 1., 0., V(-0.4, 1.), DENIM, Wait),
        (28.8, 5., 0., V(1., 0.6), PARKA, Hip),
        (-20.6, -5.4, 0., V(-1., 0.2), DENIM, Wait),
        (-29., -7.6, 0., V(1., 0.4), TWEED, Wait),
        (-20.8, 11.4, 0., V(0., -1.), PARKA, Hip),
        (-28.6, 10.4, 0., V(0., -1.), PLUM, Wait),
        (-31.2, 10.6, 0., V(0.2, -1.), DENIM, Hip),
        (30.6, 44.9, 0., V(1., 0.1), PLUM, Wait),
        (31.9, 45., 0., V(1., 0.), LAPELS, Wait),
        (33.2, 44.9, 0., V(1., 0.2), TWEED, Hip),
        (35.4, 44.4, 0., V(-1., 0.3), COP, Wait),
        (-38.6, 19.8, 0., V(-0.8, -0.5), DENIM, Wait),
        (-37.6, 20.2, 0., V(-0.8, -0.4), PARKA, Hip),
        (37.6, -19.4, 0., V(1., 0.4), COP, Hip),
        (-34.4, 25.2, 0., V(0.2, 1.), TWEED, Wait),
        (30.4, -24.2, 0., V(0.2, -1.), DENIM, Wait),
        (32.4, -24.1, 0., V(-0.2, -1.), PLUM, Wait),
        (-15.2, 43.6, 0., V(0.3, 1.), PARKA, Wait),
        (15., -44., 0., V(-0.3, 1.), DENIM, Wait),
    ] {
        person(m, V(x, z), h, f, w, act, 0.);
    }
    // Pigeons.
    for i in 0..26 {
        let c = [V(8.6, 4.), V(-8.8, -2.), V(21., 2.6), V(-16., 12.)][i % 4];
        let q = c + V(
            chance(i as f32, 5.) * 4. - 2.,
            chance(7., i as f32) * 3. - 1.5,
        );
        let f = E.rot(i as f32 * 2.1);
        m.rigid(pt(q, 0.), |m| {
            ball(m, pt(q, 0.16), 0.12, 0x6c707c);
            ball(m, pt(q + f * 0.13, 0.29), 0.07, 0x4c5a5c);
            m.oriented(pt(q - f * 0.16, 0.16), [0.16, 0.04, 0.12], 0x4c4e58, f);
        });
    }
}
/// Everything solid, by kind and footprint.
fn solids(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        let (w, d) = (r.0 * 2., r.1 * 2.);
        let near = |a: f32, b: f32| (a - b).abs() < 0.05;
        let is = |a: f32, b: f32| near(w, a) && near(d, b);
        let east = p.0 > 0.;
        let up = p.1 < 0.;
        let n = (p.0.abs() * 0.7 + p.1.abs() * 0.4) as usize + usize::from(east);
        match k {
            20 => {
                let start = m.0.len();
                mall::shuttle(m, p);
                for v in [-2.2, 2.2] {
                    say(
                        m,
                        p - V(1.33, 0.),
                        W,
                        [v, 2.75, 0.],
                        "FREE",
                        0.034,
                        0xffe0b0,
                    );
                }
                wolf::cutaway(m, start);
            }
            22 if is(4.8, 4.8) => hub(m, p, r),
            22 if is(1.6, 4.) => super::larimer::hedge(m, p, r),
            22 if is(2., 1.4) => piano(
                m,
                p,
                r,
                if east {
                    [0x5c3c78, 0x2f6a68, 0xb8563c, 0xc89a48]
                } else {
                    [0x8a2f34, 0x34506c, 0x3f7a4c, 0xe0d0b0]
                },
            ),
            22 if is(6.4, 5.) => {
                if east {
                    fountain(m, p, r)
                } else {
                    bandstand(m, p, r)
                }
            }
            22 if is(5., 1.2) || is(1.2, 5.) => {
                let name = match (east, p.1.abs() < 7.) {
                    (true, true) => "SKYLINE PARK",
                    (true, false) => "KEEP CALM",
                    (false, true) => "MINI GOLF",
                    (false, false) => "HOLE NO. 9",
                };
                seat_wall(m, p, r, name)
            }
            22 if is(6., 1.) => {
                m.bx(pt(p, 0.08), [w, 0.16, d], 0x7a2430);
                for i in 0..5 {
                    let q = p + V(i as f32 * 1.4 - 2.8, 0.);
                    m.bx(pt(q, 0.6), [0.16, 1.2, 0.16], 0xb0843c);
                    if i < 4 {
                        m.bx(pt(q + V(0.7, 0.), 0.95), [1.3, 0.14, 0.14], 0x7a2430);
                        m.bx(pt(q + V(0.7, 0.), 0.5), [1.3, 0.14, 0.14], 0x7a2430);
                    }
                }
            }
            22 if near(w, 4.) => barriers(m, p, w),
            22 if near(w, 3.) => {
                m.bx(pt(p, 0.5), [w, 0.16, d * 0.8], 0xbb8851);
                m.bx(pt(p - V(0., 0.42), 0.9), [w, 0.6, 0.16], 0xbb8851);
                for s in [-1.3, 0., 1.3] {
                    m.bx(pt(p + V(s, 0.), 0.4), [0.16, 0.8, d], 0x2f3a38);
                }
            }
            22 => news_boxes(m, p, w),
            23 if is(2., 4.6) => {
                let k = [0x6a7480, 0x7a3a34, 0xb8b4a8, 0x3f5a50, 0x35466a, 0x4a4448][n % 6];
                street::car(m, p, if east { W } else { W * -1. }, k, 0., false);
            }
            23 if is(1.6, 2.4) => turned(m, p, |m| dumpster(m, p, 2.4, 1.6)),
            23 => carriage(m, p, if east { 0xe6e0d2 } else { 0x5a2430 }),
            24 if near(w, 3.6) => super::larimer::stand(
                m,
                p,
                r,
                if up { "PEACHES" } else { "FLOWERS" },
                if up {
                    [0xe08a4c, 0xd86a3c, 0xe8a868, 0xb84430, 0x7a9a4c]
                } else {
                    [0xc85a78, 0xe8e0d0, 0x8a56a8, 0xd87a5c, 0xb03a48]
                },
                if up { 0x3f7a4c } else { 0x8a3a5c },
            ),
            24 if near(w, 1.4) => column(m, p, n),
            24 => van(m, p, w, d),
            25 if is(3.4, 3.4) => {
                let start = m.0.len();
                super::larimer::umbrella(m, p, r);
                // Gold canopies would pass for a team.
                repaint(m, start, 0xb98a35, 0x35566a);
            }
            25 if is(6., 1.6) => stop(
                m,
                p,
                r,
                if east {
                    "16TH & CALIFORNIA"
                } else {
                    "16TH & ARAPAHOE"
                },
            ),
            25 if is(1.8, 1.8) => {
                if east {
                    m.bx(pt(p, 1.6), [w, 3.2, d], CAST);
                    m.bx(pt(p + V(-0.3, 0.3), 1.3), [w, 2.6, d], 0xc2a88c);
                    pane(
                        m,
                        p + V(-0.3, 1.24),
                        E,
                        [0., 1.7, 0.],
                        1.1,
                        1.8,
                        0xc2f9ff,
                        0.9,
                    );
                } else {
                    for y in [0.8, 1.86, 2.8] {
                        m.bx(pt(p, y), [w, 0.98, d], 0x24262c);
                        for f in [E, W] {
                            part(m, p, f, [0., y, 0.92], [w - 0.3, 0.7, 0.06], 0x3c3e46);
                        }
                    }
                    m.bx(pt(p, 0.2), [w, 0.4, d], 0x24262c);
                }
            }
            25 if near(w, 5.6) => food_truck(m, p, r, east),
            25 if near(p.1.abs(), 15.6) => {
                if east {
                    train(m, p, r, true)
                } else {
                    long_bus(m, p, r)
                }
            }
            25 => {
                if east {
                    semi(m, p, r)
                } else {
                    train(m, p, r, false)
                }
            }
            28 if is(5.8, 5.8) => fade(m, p, r, |m| {
                if east {
                    let start = m.0.len();
                    campanile(m, p);
                    // Lower than life, so that it hides less and the lens can hold it.
                    for v in m.0[start..].chunks_exact_mut(6) {
                        v[0] = p.0 + (v[0] - p.0) * SLENDER;
                        v[1] *= SQUAT;
                        v[2] = p.1 + (v[2] - p.1) * SLENDER;
                    }
                } else {
                    climbing(m, p, r)
                }
            }),
            28 if is(4., 3.6) => {
                // The base stays in sight when the rest fades.
                m.bx(pt(p, 0.1), [w, 0.2, d], 0x77736e);
                if east {
                    m.bx(pt(p, 0.55), [w - 0.1, 0.9, d - 0.1], 0x5a5450);
                } else {
                    m.bx(pt(p, 0.35), [w - 0.3, 0.4, d - 0.3], 0x8f8782);
                    for z in [-1., 1.] {
                        let q = p + V(1., z);
                        bar(m, pt(q, 0.4), pt(q, 1.5), 1., 0.8, BEAR, 9);
                    }
                }
                let start = m.0.len();
                if east {
                    hoist(m, p, r)
                } else {
                    bear(m, p)
                }
                wolf::cutaway(m, start);
            }
            28 if is(8.4, 18.8) => fade(m, p, r, |m| {
                if east {
                    paramount(m, p, r)
                } else {
                    garage(m, p, r)
                }
            }),
            28 if is(8.4, 11.6) => fade(m, p, r, |m| offices(m, p, r, 8., !east)),
            27 | 28 if near(w, 10.8) => {
                let n = match (east, d) {
                    (true, d) if d > 9. => 0,
                    (true, d) if d < 7.5 => 3,
                    (true, _) if up => 1,
                    (true, _) => 2,
                    (false, d) if d > 9. => 2,
                    (false, d) if d < 7.5 => 1,
                    (false, _) if up => 0,
                    _ => 3,
                };
                fade(m, p, r, |m| arcade(m, p, r, roof_height(k), n));
            }
            _ => {}
        }
    }
}
/// Big red letters on a steel frame over the pavilions' court.
fn pavilions(m: &mut Mesh) {
    let start = m.0.len();
    let q = V(14.7, 31.3);
    for y in [6.4, 9.6] {
        part(m, q, W, [0., y, -0.3], [12., 0.16, 0.16], 0x8996aa);
    }
    for i in 0..7 {
        part(
            m,
            q,
            W,
            [i as f32 * 1.9 - 5.7, 7.9, -0.34],
            [0.12, 3.4, 0.12],
            0x8996aa,
        );
    }
    say(m, q, W, [0., 8., 0.], "DENVER", 0.3, 0xff6048);
    say(m, q, W, [0., 5.6, 0.1], "PAVILIONS", 0.1, 0xffe0b0);
    wolf::cutaway(m, start);
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    land(m);
    solids(m, layout);
    putting(m);
    pavilions(m);
    seventeenth(m);
    fifteenth(m);
    skyline(m);
    dressing(m);
    crowd(m);
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    // Jets in the park fountain.
    let c = V(30.2, -6.4);
    for (i, (x, z, h)) in [(-0.6, -0.5, 1.8), (0.7, 0.9, 1.5), (-1.6, 0.9, 1.3)]
        .into_iter()
        .enumerate()
    {
        let q = c + V(x, z);
        let up = 0.9 + 0.25 * (t * 2.3 + i as f32 * 2.).sin();
        bar(m, pt(q, h), pt(q, h + up), 0.06, 0.03, 0xc2f9ff, 5);
        for j in 0..7 {
            let a = (t * 1.3 + j as f32 / 7.).fract();
            let v = V(0.6 * a, 0.).rot(j as f32 * 2.4 + i as f32);
            m.bx(
                pt(q + v, h + up + 0.5 * a - 1.4 * a * a),
                [0.07, 0.07, 0.07],
                0xc2f9ff,
            );
        }
    }
    // Bulbs running around the Paramount's marquee. They fade with it.
    let start = m.0.len();
    let q = V(32.6, 42.);
    m.glow(|m| {
        for i in 0..22 {
            let x = i as f32 * 0.36 - 3.78;
            let on_now = (i + (t * 6.) as usize) % 3 != 0;
            let k = if on_now { 0xffd9a0 } else { 0x5a3c20 };
            for y in [3.05, 4.18] {
                bulb(m, pt(on(q, E, x, 1.9), y), 0.09, k);
            }
        }
    });
    wolf::cutaway(m, start);
    // Flags on the tower and the old hotel.
    for (p, h, a, b) in [
        (TOWER, 37.4 * SQUAT, 0x34506c, 0xe6dcc6),
        (V(48., 43.6), 17.4, 0x8a2f34, 0xe6dcc6),
    ] {
        for i in 0..6 {
            let g = |i: i32| {
                let u = i as f32 / 6.;
                p + V(u * 1.7, 0.25 * u * (t * 5. - u * 6.).sin())
            };
            let (c, d) = (g(i), g(i + 1));
            for (y, k) in [(0., a), (-0.35, b), (-0.7, a)] {
                let y = h + y;
                m.quad(
                    [pt(c, y - 0.35), pt(d, y - 0.35), pt(d, y), pt(c, y)],
                    k,
                    1.,
                );
            }
        }
    }
    for s in [-1., 1.] {
        for (x, z) in LAMPS {
            lights.push(light(V(x, z) * s, 4.4, 8., 0xffc27a, 11.));
        }
    }
    lights.push(light(V(32.6, 44.6), 2.6, 9., 0xffc27a, 20.));
}
