use super::colfax::{
    Act, CAM, DENIM, E, LAPELS, PARKA, PLUM, TWEED, W, bar, barriers, bulb, dumpster, front, part,
    person, say, taco_truck, windows,
};
use super::larimer::{BLOCK, Crown, Face, House, core, flat, hedge, house, manhole, slabs, stand};
use super::tennyson::bicycle;
use super::*;
use crate::render::light::light;
use std::f32::consts::{PI, TAU};
/// Union Station for King of the Hill. The hall stands between its plaza and its
/// tracks, with passages beside it. West: the light rail and the bridge landing.
/// East: the bus concourse and the 17th Street gardens. South: LoDo's warehouses.
pub(super) const SCENE: Scene = Scene {
    focus: V(-5.6, -17.4),
    reach: 31.,
    signs: &[
        (0., -8.6, 4., 16., 0xffa850),
        (-7.2, -9.4, 3., 11., 0xffb768),
        (7.2, -9.4, 3., 11., 0xffb768),
        (-25., -10., 3.4, 12., 0xffb060),
        (25., -10., 3.4, 12., 0xffb060),
        (60., -38., 3.4, 15., 0xffd8a0),
        (-60., -38., 3.4, 13., 0xb8d0ff),
    ],
    build,
    live,
};
const STONE: u32 = 0xe4d8c2;
const TRIM: u32 = 0xf4ead6;
const RHYOLITE: u32 = 0xb99a86;
const SLATE: u32 = 0x59616c;
const GLASS: u32 = 0x254458;
const IRON: u32 = 0x243239;
const WHITE: u32 = 0xf1f1ec;
const SILVER: u32 = 0x9ca9bb;
const NEON: u32 = 0xff4a2c;
const LAWN: u32 = 0x558b44;
const WARM: u32 = 0xffb765;
/// Rails lie on these lines.
const TRACKS: [f32; 3] = [-33., -44., -56.];
/// Canopy ribs, and where they touch down.
const RIBS: [f32; 6] = [-30., -18., -6., 6., 18., 30.];
const FEET: [f32; 2] = [-29.4, -50.];

fn rect(m: &mut Mesh, x: [f32; 2], z: [f32; 2], y: f32, k: u32) {
    let c = V((x[0] + x[1]) / 2., (z[0] + z[1]) / 2.);
    flat(m, c, (x[1] - x[0]).abs(), (z[1] - z[0]).abs(), y, k);
}
fn south(q: V) -> Face {
    Face { o: q, a: E }
}
fn west(q: V) -> Face {
    Face { o: q, a: W }
}
/// A low plinth stays when the rest of a building fades around a player.
fn fade(m: &mut Mesh, p: V, r: V, draw: impl FnOnce(&mut Mesh)) {
    m.bx(
        pt(p, 0.45),
        [r.0 * 2. - 0.06, 0.9, r.1 * 2. - 0.06],
        0x6f675f,
    );
    let start = m.0.len();
    draw(m);
    wolf::cutaway(m, start);
}

// ---- Ground ----
fn ground(m: &mut Mesh) {
    let pale = [0xb9b2a5, 0xb0a89b, 0xc2bbae, 0xa9a296];
    let gray = [0x8f8f90, 0x868789, 0x999897, 0x7f8184];
    slabs(m, V(-44., -31.), V(44., 9.8), 2., pale);
    for s in [-1., 1.] {
        let x = |a: f32, b: f32| if s < 0. { (-b, -a) } else { (a, b) };
        let mut area = |a: f32, b: f32, z: [f32; 2], size: f32, k: [u32; 4]| {
            let (l, r) = x(a, b);
            slabs(m, V(l, z[0]), V(r, z[1]), size, k);
        };
        area(
            44.,
            100.,
            [-52., 9.8],
            2.4,
            if s < 0. { gray } else { pale },
        );
        area(6.4, 42.6, [20.4, 40.4], 1.6, gray);
        area(53.4, 100., [20.4, 40.4], 1.6, gray);
        area(0., 42.6, [49.4, 58.], 1.8, gray);
        area(53.4, 100., [49.4, 58.], 1.8, gray);
        // Kerbs.
        for (a, b, z) in [
            (0., 100., 9.8),
            (6.4, 42.6, 20.4),
            (53.4, 100., 20.4),
            (6.4, 42.6, 40.4),
            (53.4, 100., 40.4),
            (0., 42.6, 49.4),
            (53.4, 100., 49.4),
        ] {
            m.line(V(s * a, z), V(s * b, z), 0.03, 0.26, 0xcfc8ba);
        }
        for a in [42.6, 53.4] {
            for z in [[20.4, 40.4], [49.4, 80.]] {
                m.line(V(s * a, z[0]), V(s * a, z[1]), 0.03, 0.26, 0xcfc8ba);
            }
        }
        // Red granite runs from the doors to the street.
        for a in [3.8, 13.5, 20., 30.6, 43.8] {
            m.line(V(s * a, -11.), V(s * a, 9.6), 0.012, 0.34, 0x956c57);
        }
        // Lane marks on Wynkoop, Wazee and the side street.
        for z in [14.8, 15.2] {
            m.line(V(s * 5., z), V(s * 100., z), 0.012, 0.09, 0xc8a24a);
        }
        for i in 0..32 {
            let a = 5. + i as f32 * 3.;
            m.line(V(s * a, 44.9), V(s * (a + 1.5), 44.9), 0.012, 0.1, PAINT);
        }
        for i in 0..18 {
            let z = 21.6 + i as f32 * 3.;
            if !(40. ..49.).contains(&z) {
                m.line(V(s * 48., z), V(s * 48., z + 1.5), 0.012, 0.1, 0xc8a24a);
            }
        }
        for i in 0..7 {
            let t = i as f32 * 1.4 + 10.9;
            for a in [2.4, 44.2, 51.8] {
                let k = 0xd8d4c6;
                m.line(V(s * a - 1.3, t), V(s * a + 1.3, t), 0.014, 0.62, k);
            }
            if i < 6 {
                let k = 0xd8d4c6;
                m.line(
                    V(s * 7.6 - 0.9, t + 30.7),
                    V(s * 7.6 + 0.9, t + 30.7),
                    0.014,
                    0.6,
                    k,
                );
            }
        }
        for (a, z) in [(13., 15.9), (47., 30.), (31., 44.), (58., 14.), (70., 45.6)] {
            manhole(m, V(s * a, z));
        }
        // Rain in the gutters.
        for (a, z, w) in [
            (12., 20., 7.),
            (26., 10.3, 9.),
            (60., 10.3, 8.),
            (22., 48.9, 9.),
        ] {
            rect(
                m,
                [s * a, s * (a + w)],
                [z - 0.24, z + 0.24],
                0.022,
                0x4c5a68,
            );
        }
    }
    for z in [-9.8, 0.8, 9.2] {
        m.line(V(-44., z), V(44., z), 0.013, 0.28, 0x956c57);
    }
    // Pedestrian 17th Street, in brick.
    slabs(
        m,
        V(-6.4, 20.4),
        V(6.4, 40.4),
        0.9,
        [0x8f5b48, 0x9a6650, 0x7f5040, 0xa06f58],
    );
    for s in [-1., 1.] {
        m.line(V(s * 3.2, 20.4), V(s * 3.2, 40.4), 0.014, 0.24, 0xc4bdb0);
    }
    // Platforms in concrete, with ballast between them.
    let deck = [0xa3a09a, 0x9b9892, 0xaaa7a0, 0x94918c];
    slabs(m, V(-44., -31.2), V(44., -31.), 0.2, deck);
    slabs(m, V(-44., -42.), V(44., -35.), 1.8, deck);
    slabs(m, V(-44., -52.), V(44., -46.), 1.8, deck);
    slabs(m, V(-110., -54.), V(110., -52.), 2., deck);
    for (i, z) in TRACKS.into_iter().enumerate() {
        let half = if i < 2 { 44. } else { 110. };
        rect(m, [-half, half], [z - 2., z + 2.], 0.004, 0x56505a);
        for j in 0..(half * 2. / 1.3) as i32 {
            let x = j as f32 * 1.3 - half + 0.6;
            m.line(V(x, z - 1.3), V(x, z + 1.3), 0.012, 0.36, 0x6a4e39);
        }
        for s in [-1., 1.] {
            m.line(
                V(-half, z + s * 0.75),
                V(half, z + s * 0.75),
                0.03,
                0.13,
                SILVER,
            );
            if i < 2 {
                m.line(
                    V(-44., z + s * 2.2),
                    V(44., z + s * 2.2),
                    0.02,
                    0.4,
                    0xb59a50,
                );
            }
        }
    }
    // Light rail: tracks set in the paving of the west side.
    rect(m, [-100., -45.], [-32.9, -29.1], 0.014, 0x6f7074);
    for z in [-31.7, -30.3] {
        m.line(V(-100., z), V(-45., z), 0.022, 0.13, SILVER);
    }
    m.line(V(-76., -28.7), V(-46., -28.7), 0.022, 0.4, 0xb59a50);
    // The bus lane and lawns of the gardens on the east side.
    rect(m, [45.5, 100.], [-33.6, -28.6], 0.014, 0x494f54);
    for i in 0..18 {
        let x = 46.4 + i as f32 * 3.;
        m.line(V(x, -31.1), V(x + 1.4, -31.1), 0.022, 0.1, PAINT);
    }
    for (x, z) in [
        ([46., 57.6], [-27.6, -21.6]),
        ([59.4, 74.8], [-27.6, -21.6]),
        ([59., 74.8], [-20.6, -11.]),
        ([50., 54.], [-20.6, -14.6]),
    ] {
        rect(
            m,
            [x[0] - 0.25, x[1] + 0.25],
            [z[0] - 0.25, z[1] + 0.25],
            0.014,
            0xd2cabb,
        );
        rect(m, x, z, 0.021, LAWN);
    }
    // Puddles of planting colour along the lawns.
    for i in 0..70 {
        let f = i as f32;
        let q = V(
            59.8 + (f * 5.37) % 14.6,
            [-27.3, -21.9, -20.3, -11.3][i % 4],
        );
        let k = [0xc05a6a, 0xd8cfe0, 0x9a5ab0, 0xd08048][i / 4 % 4];
        prop_dot(m, q, 0.16, k);
    }
}
/// Small bulbs on a sagging wire.
fn string(m: &mut Mesh, a: Pt, b: Pt, sag: f32, n: usize) {
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        let mut p: Pt = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t);
        p[1] -= sag * 4. * t * (1. - t);
        p
    };
    for i in 0..n {
        bar(m, at(i), at(i + 1), 0.02, 0.02, IRON, 3);
        m.glow(|m| bulb(m, at(i), 0.1, 0xffdca8));
    }
}
fn prop_dot(m: &mut Mesh, q: V, r: f32, k: u32) {
    m.rigid(pt(q, 0.), |m| m.drum(q, 0.03, 0.14, r, k, 5));
}

// ---- The station ----
/// Outline of a round arch: `j` of `n` steps from its left spring to its right.
fn arc(j: usize, n: usize, r: f32) -> (f32, f32) {
    let (s, c) = (PI - j as f32 * PI / n as f32).sin_cos();
    (c * r, s * r)
}
/// A lit window with a round head. The pane glows between dark mullions.
fn arch(m: &mut Mesh, f: &Face, u: f32, sill: f32, spring: f32, r: f32, bars: i32) {
    let tall = spring - sill;
    let rows = (tall / 0.9).ceil() as i32;
    m.glow(|m| {
        for i in 0..rows {
            let h = tall / rows as f32;
            let s = 0.34 + 0.32 * (i as f32 / rows as f32);
            f.pane(
                m,
                [u, sill + (i as f32 + 0.5) * h, 0.03],
                r * 2.,
                h,
                WARM,
                s,
            );
        }
        for j in 0..14 {
            let (a, b) = (arc(j, 14, r), arc(j + 1, 14, r));
            m.tri(
                f.p(u, spring, 0.03),
                f.p(u + a.0, spring + a.1, 0.03),
                f.p(u + b.0, spring + b.1, 0.03),
                WARM,
                0.68,
            );
        }
    });
    for i in 0..=bars {
        let x = (i as f32 / bars as f32 * 2. - 1.) * r;
        let h = spring - sill + (r * r - x * x).max(0.).sqrt();
        let w = if i % 2 == 0 { 0.11 } else { 0.06 };
        f.bx(m, [u + x, sill + h / 2., 0.07], [w, h, 0.09], IRON);
    }
    for i in 1..=rows {
        let y = sill + i as f32 * tall / rows as f32;
        let w = if i == rows { 0.18 } else { 0.07 };
        f.bx(m, [u, y, 0.08], [r * 2., w, 0.1], IRON);
    }
    // Stone ring standing out of the wall, with a keystone.
    for j in 0..14 {
        let ring = |k: f32, j| {
            let (a, b) = arc(j, 14, r * k);
            (u + a, spring + b)
        };
        for (k0, k1, d) in [(1., 1.1, 0.24), (1.1, 1.24, 0.38)] {
            let (a, b, c, e) = (ring(k0, j), ring(k0, j + 1), ring(k1, j + 1), ring(k1, j));
            m.quad(
                [
                    f.p(a.0, a.1, d),
                    f.p(b.0, b.1, d),
                    f.p(c.0, c.1, d),
                    f.p(e.0, e.1, d),
                ],
                if d > 0.3 { TRIM } else { STONE },
                1.,
            );
            m.quad(
                [
                    f.p(a.0, a.1, d),
                    f.p(b.0, b.1, d),
                    f.p(b.0, b.1, 0.),
                    f.p(a.0, a.1, 0.),
                ],
                STONE,
                0.8,
            );
            m.quad(
                [
                    f.p(e.0, e.1, d),
                    f.p(c.0, c.1, d),
                    f.p(c.0, c.1, 0.),
                    f.p(e.0, e.1, 0.),
                ],
                TRIM,
                0.9,
            );
        }
    }
    f.bx(
        m,
        [u, spring + r * 1.17, 0.3],
        [r * 0.2, r * 0.36, 0.44],
        TRIM,
    );
    f.bx(m, [u, sill - 0.12, 0.2], [r * 2.3, 0.24, 0.5], TRIM);
}
fn clock(m: &mut Mesh, f: &Face, [u, y, d]: Pt, r: f32) {
    f.disc(m, [u, y, d], r * 1.2, IRON);
    f.disc(m, [u, y, d + 0.03], r * 1.1, GOLD);
    m.glow(|m| f.disc(m, [u, y, d + 0.06], r, 0xffeccb));
    for i in 0..12 {
        let v = V(r * 0.82, 0.).rot(i as f32 * TAU / 12.);
        let w = r * if i % 3 == 0 { 0.2 } else { 0.1 };
        f.pane(m, [u + v.0, y + v.1, d + 0.09], w, w, IRON, 1.);
    }
    for (a, l) in [(2.62_f32, 0.52), (0.6, 0.76)] {
        let v = V(a.cos(), a.sin());
        let n = V(-v.1, v.0) * (r * 0.07);
        let p = |q: V| f.p(u + q.0, y + q.1, d + 0.12);
        m.quad(
            [
                p(n * -1.),
                p(v * (r * l) - n * 0.5),
                p(v * (r * l) + n * 0.5),
                p(n),
            ],
            IRON,
            1.,
        );
    }
}
/// The great hall of 1914: three tall arches a side under a deep cornice, and the
/// neon that has faced 17th Street for longer than most of its passengers.
fn hall(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 5.9), [w - 0.8, 11.8, d - 0.8], STONE);
    // Roof: a skylight along the ridge, vents and walkways, all of it low.
    m.bx(pt(p, 11.86), [w - 1.2, 0.2, d - 1.2], 0x5f6a70);
    for i in 0..13 {
        let x = p.0 - 10.8 + i as f32 * 1.8;
        m.bx([x, 11.97, p.1], [0.1, 0.06, d - 1.6], 0x47525a);
    }
    m.bx(pt(p + V(0., -1.), 12.02), [15., 0.24, 3.4], IRON);
    m.glow(|m| {
        for i in 0..10 {
            for z in [-0.8, 0.8] {
                let q = p + V(i as f32 * 1.46 - 6.57, z - 1.);
                m.bx(pt(q, 12.13), [1.28, 0.06, 1.44], 0x54483a);
            }
        }
    });
    for s in [-1., 1.] {
        m.bx(pt(p + V(s * 9.6, 2.), 12.1), [1.8, 0.5, 1.4], 0x92a1a6);
        m.bx(pt(p + V(s * 9.6, -3.2), 12.1), [1.4, 0.4, 1.4], 0x83949b);
    }
    for (f, half, tall) in [
        (south(p + V(0., r.1 - 0.4)), r.0, true),
        (west(p + V(0.4 - r.0, 0.)), r.1, false),
    ] {
        let l = half * 2.;
        // Rusticated base, string course, frieze, cornice, parapet.
        for (y, h, d, k) in [
            (0.35, 0.7, 0.5, 0xa9998a),
            (0.86, 0.2, 0.42, TRIM),
            (9.55, 0.24, 0.42, TRIM),
            (10.1, 0.86, 0.26, STONE),
            (10.66, 0.26, 0.62, TRIM),
            (10.9, 0.24, 0.86, TRIM),
            (11.5, 1., 0.3, STONE),
            (12., 0.2, 0.46, TRIM),
        ] {
            f.bx(m, [0., y, d / 2. - 0.05], [l + d - 0.4, h, d + 0.1], k);
        }
        for i in 0..(l / 0.62) as i32 {
            let u = i as f32 * 0.62 - half + 0.4;
            f.bx(m, [u, 10.5, 0.42], [0.26, 0.2, 0.4], TRIM);
        }
        let (bays, bay) = if tall { (3, 7.2) } else { (2, 5.2) };
        let radius = if tall { 2.5 } else { 1.7 };
        for i in 0..bays {
            let u = (i as f32 - (bays - 1) as f32 / 2.) * bay;
            let (sill, spring) = if tall { (3.5, 6.35) } else { (1.7, 6.9) };
            arch(m, &f, u, sill, spring, radius, if tall { 8 } else { 6 });
            if tall {
                // Doors under each arch.
                f.bx(m, [u, 1.75, 0.02], [radius * 2., 3.4, 0.12], 0x6b4a30);
                for j in -2..=2 {
                    let u = u + j as f32 * 0.98;
                    m.glow(|m| f.pane(m, [u, 1.55, 0.1], 0.72, 2.2, WARM, 0.62));
                    f.bx(m, [u, 1.55, 0.12], [0.06, 2.2, 0.06], 0x6b4a30);
                    f.bx(m, [u + 0.24, 1.3, 0.16], [0.06, 0.5, 0.08], GOLD);
                }
                m.glow(|m| f.pane(m, [u, 3.02, 0.1], radius * 1.9, 0.42, WARM, 0.8));
            }
        }
        // Paired pilasters stand between and beside the arches.
        for i in 0..=bays {
            let c = (i as f32 - bays as f32 / 2.) * bay;
            for s in [-1., 1.] {
                let u = (c + s * 0.42).clamp(0.45 - half, half - 0.45);
                f.bx(m, [u, 5.2, 0.2], [0.56, 8.5, 0.42], TRIM);
                for x in [-0.14, 0.14] {
                    f.bx(m, [u + x, 5., 0.42], [0.09, 7.2, 0.05], 0xcfc2aa);
                }
                f.bx(m, [u, 1.16, 0.26], [0.78, 0.44, 0.56], STONE);
                f.bx(m, [u, 9.2, 0.28], [0.8, 0.46, 0.6], TRIM);
                f.bx(m, [u, 8.86, 0.26], [0.7, 0.14, 0.54], GOLD_LEAF);
            }
        }
    }
    let f = south(p + V(0., r.1));
    // Raised middle of the parapet with the clock in it.
    f.bx(m, [0., 11.7, 0.05], [4.4, 1.9, 0.6], STONE);
    f.bx(m, [0., 12.72, 0.08], [4.8, 0.22, 0.8], TRIM);
    for s in [-1., 1.] {
        f.bx(m, [s * 2.4, 11.5, 0.1], [0.5, 1.4, 0.7], TRIM);
    }
    clock(m, &f, [0., 11.52, 0.38], 0.86);
    // Glass marquee over the doors.
    f.bx(m, [0., 3.36, 0.62], [22.4, 0.14, 1.5], 0x35635e);
    f.bx(m, [0., 3.36, 1.4], [22.6, 0.34, 0.12], IRON);
    m.glow(|m| {
        for i in 0..38 {
            let u = i as f32 * 0.6 - 11.1;
            f.pane(m, [u, 3.36, 1.48], 0.16, 0.16, 0xffdf9a, 1.);
        }
    });
    for i in 0..8 {
        let u = i as f32 * 3.1 - 10.85;
        bar(m, f.p(u, 3.4, 1.35), f.p(u, 5., 0.1), 0.03, 0.03, IRON, 4);
    }
    // Two lines of neon on an open steel frame.
    let z = -0.5;
    for i in 0..9 {
        let u = i as f32 * 2.3 - 9.2;
        f.bx(m, [u, 15.1, z - 0.14], [0.1, 6.4, 0.1], IRON);
        bar(
            m,
            f.p(u, 16.6, z - 0.2),
            f.p(u, 12., z - 2.2),
            0.04,
            0.04,
            IRON,
            4,
        );
    }
    for (y, l) in [(12.75, 18.8), (15.2, 18.8), (18.3, 18.8)] {
        f.bx(m, [0., y, z - 0.14], [l, 0.12, 0.12], IRON);
    }
    f.bx(m, [0., 16.75, z - 0.1], [18.4, 2.8, 0.06], 0x1b2129);
    f.bx(m, [0., 13.8, z - 0.1], [14.2, 1.9, 0.06], 0x1b2129);
    say(
        m,
        p + V(0., r.1),
        E,
        [0., 16.75, z],
        "UNION STATION",
        0.225,
        NEON,
    );
    say(
        m,
        p + V(0., r.1),
        E,
        [0., 13.8, z],
        "TRAVEL BY TRAIN",
        0.15,
        0xff8a3a,
    );
}
const GOLD_LEAF: u32 = 0xb99250;
/// A two-storey wing from 1881: rough pink stone, arches below, slate above.
fn wing(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 2.6), [w - 0.4, 5.2, d - 0.4], RHYOLITE);
    let ring = |x: f32, y: f32| {
        let (a, b) = (r.0 - x, r.1 - x);
        [V(-a, b), V(a, b), V(a, -b), V(-a, -b)].map(|v| pt(p + v, y))
    };
    let (lo, hi) = (ring(-0.1, 5.2), ring(1.3, 6.));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad([lo[i], lo[j], hi[j], hi[i]], SLATE, 1.);
    }
    m.quad(hi, 0x4c545e, 1.);
    for i in 0..9 {
        let x = i as f32 * 2. - 8.;
        m.bx(pt(p + V(x, 0.), 6.02), [0.08, 0.05, d - 2.8], 0x3f464f);
    }
    for (x, z) in [(-6., -0.6), (0.4, 0.6), (6., -0.6)] {
        m.bx(pt(p + V(x, z), 6.1), [1.6, 0.3, 1.2], 0x83949b);
    }
    for s in [-1., 1.] {
        let q = p + V(s * (r.0 - 3.), -r.1 + 1.6);
        m.bx(pt(q, 6.5), [0.9, 1.2, 0.9], 0x8a6654);
        m.bx(pt(q, 7.1), [1.1, 0.16, 1.1], STONE);
    }
    for (f, half, n) in [
        (south(p + V(0., r.1 - 0.2)), r.0, 9),
        (west(p + V(0.2 - r.0, 0.)), r.1, 4),
    ] {
        for (y, h, d, k) in [
            (0.3, 0.6, 0.3, 0x8f8078),
            (2.95, 0.2, 0.26, STONE),
            (4.98, 0.24, 0.36, STONE),
            (5.2, 0.16, 0.56, TRIM),
        ] {
            f.bx(
                m,
                [0., y, d / 2. - 0.04],
                [half * 2. + d - 0.4, h, d + 0.08],
                k,
            );
        }
        for s in [-1., 1.] {
            for j in 0..9 {
                let w = if j % 2 == 0 { 0.7 } else { 0.46 };
                let u = s * (half - 0.2 - w / 2. + 0.06);
                f.bx(m, [u, 0.6 + j as f32 * 0.5, 0.05], [w, 0.44, 0.2], STONE);
            }
        }
        let bay = (half * 2. - 1.4) / n as f32;
        for i in 0..n {
            let u = (i as f32 - (n - 1) as f32 / 2.) * bay;
            f.pane(m, [u, 4.02, 0.03], 0.96, 1.3, GLASS, 1.);
            if (i * 7 + half as i32) % 3 != 0 {
                m.glow(|m| f.pane(m, [u, 4.02, 0.04], 0.9, 1.24, 0xffc27a, 0.5));
            }
            f.bx(m, [u, 4.02, 0.06], [0.07, 1.3, 0.07], TRIM);
            f.bx(m, [u, 3.32, 0.1], [1.24, 0.12, 0.26], TRIM);
            f.bx(m, [u, 4.76, 0.08], [1.24, 0.2, 0.2], TRIM);
            // Ground floor arches, some of them doors.
            let r = 0.62;
            m.glow(|m| {
                f.pane(m, [u, 1.3, 0.04], r * 2., 1.4, WARM, 0.5);
                for j in 0..8 {
                    let (a, b) = (arc(j, 8, r), arc(j + 1, 8, r));
                    m.tri(
                        f.p(u, 2., 0.04),
                        f.p(u + a.0, 2. + a.1, 0.04),
                        f.p(u + b.0, 2. + b.1, 0.04),
                        WARM,
                        0.62,
                    );
                }
            });
            for j in 0..8 {
                let (a, b) = (arc(j, 8, r), arc(j + 1, 8, r));
                let (c, e) = (arc(j + 1, 8, r * 1.36), arc(j, 8, r * 1.36));
                let v = |q: (f32, f32)| f.p(u + q.0, 2. + q.1, 0.16);
                m.quad([v(a), v(b), v(c), v(e)], STONE, 1.);
            }
            f.bx(m, [u, 1.62, 0.08], [0.07, 1.9, 0.08], IRON);
            f.bx(m, [u, 1.98, 0.08], [r * 2., 0.08, 0.08], IRON);
        }
    }
    let f = south(p + V(0., r.1));
    let (name, k, tint) = if p.0 < 0. {
        ("TERMINAL BAR", 0x27504a, 0xffb86a)
    } else {
        ("BOOKS & COFFEE", 0x6a2f34, 0xffd9a0)
    };
    for i in 0..4 {
        let u = i as f32 * 4.6 - 6.9;
        m.quad(
            [
                f.p(u - 1.7, 2.6, 1.),
                f.p(u + 1.7, 2.6, 1.),
                f.p(u + 1.7, 3.1, 0.),
                f.p(u - 1.7, 3.1, 0.),
            ],
            k,
            1.,
        );
        f.pane(m, [u, 2.48, 1.], 3.4, 0.26, k, 0.8);
    }
    f.bx(
        m,
        [0., 3.6, 0.2],
        [name.len() as f32 * 0.6 + 0.6, 0.86, 0.12],
        IRON,
    );
    say(m, p + V(0., r.1), E, [0., 3.6, 0.3], name, 0.098, tint);
}

// ---- Trains ----
/// How a rail car or bus is painted. Bands are height, depth and color.
struct Livery {
    body: u32,
    bands: &'static [(f32, f32, u32)],
    /// Rows of windows: middle and height, as shares of the body.
    rows: &'static [(f32, f32)],
    roof: u32,
}
const SLEEPER: Livery = Livery {
    body: SILVER,
    bands: &[
        (0.45, 0.34, 0x2c4a78),
        (0.52, 0.07, 0xa83a38),
        (0.38, 0.05, 0xe8e6de),
    ],
    rows: &[(0.28, 0.14), (0.72, 0.17)],
    roof: 0x8996aa,
};
const COMMUTER: Livery = Livery {
    body: 0xa0a7aa,
    bands: &[
        (0.2, 0.2, 0x27508a),
        (0.33, 0.05, 0xa83a38),
        (0.88, 0.1, 0x27508a),
    ],
    rows: &[(0.6, 0.28)],
    roof: 0x8d9497,
};
const LIGHT_RAIL: Livery = Livery {
    body: 0xd9dad6,
    bands: &[(0.2, 0.12, 0xa83a38), (0.32, 0.06, 0x2c4a78)],
    rows: &[(0.62, 0.34)],
    roof: 0x9a9fa3,
};
const BUS: Livery = Livery {
    body: 0xdedcd4,
    bands: &[(0.24, 0.16, 0x2c4a78), (0.36, 0.05, 0xa83a38)],
    rows: &[(0.62, 0.36)],
    roof: 0xb9bcbc,
};
/// Rail car or bus along x, filling its cover up to `h`.
fn coach(m: &mut Mesh, p: V, r: V, h: f32, l: &Livery, rubber: bool) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.5), [w - 0.5, 0.7, d - 0.5], 0x1c1f24);
    let axles = if rubber {
        vec![-0.36, 0.06, 0.38]
    } else {
        vec![-0.4, -0.29, 0.29, 0.4]
    };
    for x in axles {
        for s in [-1., 1.] {
            let q = p + V(x * w, s * (r.1 - 0.12));
            let a = pt(q, 0.46);
            bar(m, a, plus(a, [0., 0., 0.12 * s]), 0.46, 0.46, 0x15161a, 12);
            bar(m, a, plus(a, [0., 0., 0.15 * s]), 0.22, 0.22, SILVER, 8);
        }
    }
    // Seats and an aisle show when the shell fades.
    m.bx(pt(p, 0.84), [w - 0.3, 0.06, d - 0.3], 0x77727a);
    for i in 0..(w / 1.6) as i32 {
        let x = (i as f32 + 0.5) * 1.6 - w / 2. + 0.2;
        for s in [-1., 1.] {
            m.bx(
                pt(p + V(x, s * d * 0.28), 1.1),
                [0.6, 0.44, d * 0.3],
                0x3f5670,
            );
        }
    }
    let start = m.0.len();
    let (low, high) = (0.78, h - 0.3);
    let tall = high - low;
    m.bx(pt(p, low + tall / 2.), [w, tall, d], l.body);
    // Rounded shoulders up to the roof.
    m.bx(pt(p, h - 0.2), [w - 0.1, 0.24, d - 0.36], l.roof);
    m.bx(pt(p, h - 0.07), [w - 0.4, 0.14, d - 0.9], l.roof);
    for i in 0..(w / 3.4) as i32 {
        let x = (i as f32 + 0.5) * 3.4 - w / 2. + 0.2;
        m.bx(pt(p + V(x, 0.), h - 0.01), [1.7, 0.1, d * 0.42], 0x6f777c);
        m.bx(pt(p + V(x, 0.), h + 0.05), [1.3, 0.04, d * 0.3], 0x4c5358);
    }
    for &(y, t, k) in l.bands {
        m.bx(
            pt(p, low + y * tall),
            [w + 0.03, t * tall * 0.9, d + 0.03],
            k,
        );
    }
    let f = south(p + V(0., r.1));
    let n = (w / 1.5) as i32;
    let bay = (w - 0.8) / n as f32;
    let door = |i: i32| i == 1 || i == n - 2;
    for &(y, t) in l.rows {
        let y = low + y * tall;
        f.bx(m, [0., y, 0.], [w - 0.5, t * tall + 0.16, 0.06], 0x20262d);
        for i in 0..n {
            let u = (i as f32 + 0.5) * bay - w / 2. + 0.4;
            if door(i) {
                continue;
            }
            let lit = [0.6, 0.36, 0.7, 0.5][((i * 3 + p.0 as i32).rem_euclid(4)) as usize];
            m.glow(|m| f.pane(m, [u, y, 0.05], bay - 0.26, t * tall, 0xffd9a0, lit));
            if i % 3 == 0 {
                // Somebody reading.
                f.pane(
                    m,
                    [u - 0.14, y - t * tall * 0.24, 0.06],
                    0.4,
                    t * tall * 0.5,
                    0x2c2830,
                    1.,
                );
            }
        }
    }
    for i in [1, n - 2] {
        let u = (i as f32 + 0.5) * bay - w / 2. + 0.4;
        f.bx(
            m,
            [u, low + tall * 0.42, 0.03],
            [bay - 0.1, tall * 0.8, 0.1],
            0x59636b,
        );
        for s in [-0.25, 0.25] {
            m.glow(|m| {
                f.pane(
                    m,
                    [u + s * bay, low + tall * 0.5, 0.1],
                    bay * 0.34,
                    tall * 0.5,
                    0xffd9a0,
                    0.5,
                )
            });
        }
    }
    // The end that faces the camera: windscreen, lamps and a coupler.
    let f = west(p - V(r.0, 0.));
    f.pane(
        m,
        [0., low + tall * 0.66, 0.03],
        d - 0.7,
        tall * 0.36,
        GLASS,
        1.,
    );
    f.bx(
        m,
        [0., low + tall * 0.66, 0.05],
        [0.08, tall * 0.36, 0.05],
        0x20262d,
    );
    f.bx(
        m,
        [0., low + tall * 0.2, 0.03],
        [d - 0.2, tall * 0.22, 0.08],
        l.bands[0].2,
    );
    for s in [-1., 1.] {
        m.glow(|m| {
            f.pane(
                m,
                [s * (r.1 - 0.5), low + tall * 0.2, 0.1],
                0.34,
                0.26,
                0xfff0cc,
                1.,
            )
        });
    }
    if !rubber {
        f.bx(m, [0., 0.7, 0.1], [0.4, 0.3, 0.3], 0x1c1f24);
    }
    wolf::cutaway(m, start);
}
/// The long-distance engine at the head of the sleeping cars.
fn engine(m: &mut Mesh, p: V, r: V, h: f32) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.62), [w - 0.4, 0.9, d - 0.3], 0x23272c);
    m.bx(pt(p, 0.6), [4.6, 0.8, d - 0.1], 0x3a4046);
    for x in [-6., -4.8, -3.6, 3.6, 4.8, 6.] {
        let a = pt(p + V(x, r.1 - 0.12), 0.5);
        bar(m, a, plus(a, [0., 0., 0.14]), 0.5, 0.5, 0x15161a, 12);
        bar(m, a, plus(a, [0., 0., 0.18]), 0.2, 0.2, SILVER, 8);
    }
    let start = m.0.len();
    let nose = p.0 - r.0;
    // The cab slopes back from the nose.
    let z = [p.1 + r.1, p.1 - r.1];
    let side = [(0., 1.), (0., 2.5), (1.7, h - 0.2), (w, h - 0.2), (w, 1.)];
    let k = SILVER;
    for i in 1..3 {
        let (a, b) = (side[i], side[i + 1]);
        m.quad(
            [
                [nose + a.0, a.1, z[0]],
                [nose + b.0, b.1, z[0]],
                [nose + b.0, b.1, z[1]],
                [nose + a.0, a.1, z[1]],
            ],
            if i == 1 { 0x2c4a78 } else { 0x8996aa },
            1.,
        );
    }
    m.quad(
        [
            [nose, 1., z[0]],
            [nose, 2.5, z[0]],
            [nose, 2.5, z[1]],
            [nose, 1., z[1]],
        ],
        0x2c4a78,
        1.,
    );
    for z in z {
        let v = |i: usize| [nose + side[i].0, side[i].1, z];
        m.quad([v(0), v(1), v(2), [nose + 1.7, 1., z]], 0x2c4a78, 1.);
        m.quad([[nose + 1.7, 1., z], v(2), v(3), v(4)], k, 1.);
    }
    let f = south(p + V(0., r.1));
    f.bx(m, [1.2, 2., 0.02], [w - 3., 0.7, 0.06], 0x2c4a78);
    f.bx(m, [1.2, 2.46, 0.03], [w - 3., 0.12, 0.06], 0xa83a38);
    for i in 0..9 {
        let u = i as f32 * 1.2 - 3.6;
        f.bx(m, [u, 3.3, 0.03], [0.9, 0.9, 0.08], 0x59636b);
        for j in 0..4 {
            f.bx(
                m,
                [u, 3. + j as f32 * 0.2, 0.08],
                [0.84, 0.06, 0.05],
                0x3a4046,
            );
        }
    }
    f.pane(m, [-5.6, 3.1, 0.02], 0.9, 0.7, GLASS, 1.);
    let screen = |a: f32, t: f32| {
        let (x, y) = (nose + 1.7 * t - 0.03, 2.5 + (h - 2.7) * t + 0.03);
        [x, y, p.1 + a]
    };
    for s in [-1., 1.] {
        let q = [(0.12, 0.2), (1.3, 0.2), (1.2, 0.72), (0.12, 0.72)];
        m.quad(q.map(|(a, t)| screen(a * s, t)), GLASS, 1.);
    }
    let n = west(V(nose, p.1));
    m.glow(|m| {
        for s in [-0.9, 0.9] {
            n.pane(m, [s, 1.6, 0.03], 0.42, 0.3, 0xfff0cc, 1.);
        }
    });
    n.bx(m, [0., 0.8, 0.1], [d - 0.4, 0.5, 0.24], 0x23272c);
    for x in [-1., 2.2, 5.4] {
        m.drum(p + V(x, 0.), h - 0.2, 0.14, 0.8, 0x3a4046, 16);
        m.drum(p + V(x, 0.), h - 0.05, 0.06, 0.3, SILVER, 8);
    }
    wolf::cutaway(m, start);
}

// ---- The train hall's canopy ----
/// How high the canopy's crown is. It dips in the middle to show off the station.
fn crown(x: f32) -> f32 {
    8.2 + 6.4 * (x.abs() / 36.).powf(1.7)
}
/// Point across the canopy, `u` from the south feet to the north ones.
fn sweep(x: f32, u: f32) -> Pt {
    let z = FEET[0] + (FEET[1] - FEET[0]) * u;
    [
        x,
        1.7 + (crown(x) - 1.7) * (PI * u).sin().max(0.).powf(0.62),
        z,
    ]
}
fn canopy(m: &mut Mesh) {
    let start = m.0.len();
    for x in RIBS {
        for i in 0..14 {
            let (a, b) = (sweep(x, i as f32 / 14.), sweep(x, (i + 1) as f32 / 14.));
            let w = |i: i32| 0.13 + 0.12 * ((i as f32 / 7. - 1.).abs());
            bar(m, a, b, w(i), w(i + 1), WHITE, 6);
        }
    }
    // Fabric on both flanks. The eye between them is widest in the middle.
    let xs: Vec<f32> = (-12..=12).map(|i| i as f32 * 3.).collect();
    for w in xs.windows(2) {
        let edge = |x: f32| 0.2 + 0.09 * (x.abs() / 36.).powi(2);
        for north in [false, true] {
            for j in 0..4 {
                let u = |x: f32, j: i32| {
                    let t = 0.11 + (edge(x) - 0.11) * j as f32 / 4.;
                    if north { 1. - t } else { t }
                };
                let p = |x: f32, j: i32| plus(sweep(x, u(x, j)), [0., 0.16, 0.]);
                m.quad(
                    [p(w[0], j), p(w[1], j), p(w[1], j + 1), p(w[0], j + 1)],
                    0xc2c8ce,
                    if (w[0] / 3.) as i32 % 2 == 0 {
                        1.
                    } else {
                        0.94
                    },
                );
            }
            let rim = |x: f32| sweep(x, if north { 1. - edge(x) } else { edge(x) });
            bar(m, rim(w[0]), rim(w[1]), 0.13, 0.13, WHITE, 5);
            let low = |x: f32| sweep(x, if north { 0.89 } else { 0.11 });
            bar(m, low(w[0]), low(w[1]), 0.1, 0.1, WHITE, 5);
        }
    }
    // Thin web of steel over the open eye.
    for w in RIBS.windows(2) {
        for (a, b) in [(w[0], w[1]), (w[1], w[0])] {
            bar(m, sweep(a, 0.36), sweep(b, 0.64), 0.05, 0.05, WHITE, 4);
        }
        bar(m, sweep(w[0], 0.5), sweep(w[1], 0.5), 0.07, 0.07, WHITE, 4);
    }
    wolf::cutaway(m, start);
}

// ---- West: the bridge landing ----
fn bridge(m: &mut Mesh, p: V, r: V) {
    let h = 4.6;
    m.bx(pt(p, h / 2. - 0.2), [r.0 * 2., h - 0.4, r.1 * 2.], 0xa8a59e);
    m.bx(
        pt(p, h - 0.2),
        [r.0 * 2. + 0.06, 0.4, r.1 * 2. + 0.06],
        0xd4d1c9,
    );
    slabs_at(m, p, V(r.0 - 0.2, r.1 - 0.2), h + 0.004);
    let f = south(p + V(0., r.1));
    for i in 0..8 {
        let u = i as f32 * 2.8 - 9.8;
        f.bx(m, [u, 2.1, 0.02], [2.2, 2.9, 0.08], 0x8d8b86);
        m.glow(|m| f.pane(m, [u, 3.3, 0.08], 1.9, 0.1, 0xcfe0ff, 0.9));
    }
    say(
        m,
        p + V(0., r.1),
        E,
        [-3.6, 2.1, 0.12],
        "MILLENNIUM BRIDGE",
        0.13,
        0xdfe8ff,
    );
    // The deck goes on over the freight tracks.
    let (a, b) = (p.0 - r.0, -112.);
    m.bx(
        [(a + b) / 2., h - 0.4, p.1],
        [a - b, 0.8, r.1 * 2.],
        0xd4d1c9,
    );
    for x in [-82., -92., -102.] {
        m.bx([x, 2., p.1], [1.2, 4., 4.], 0xa8a59e);
    }
    for z in [-1., 1.] {
        let q = V(0., p.1 + z * (r.1 - 0.15));
        for y in [0.4, 0.7, 1.] {
            m.bx([-81.5, h + y, q.1], [61., 0.05, 0.05], 0xe6e9e8);
        }
        for i in 0..31 {
            m.bx(
                [-51.6 - i as f32 * 2., h + 0.5, q.1],
                [0.08, 1., 0.08],
                0xe6e9e8,
            );
        }
        m.glow(|m| {
            m.bx(
                [-81.5, h + 0.06, q.1 - z * 0.2],
                [61., 0.05, 0.08],
                0xbcd4ff,
            )
        });
    }
}
fn slabs_at(m: &mut Mesh, p: V, r: V, y: f32) {
    let n = (r.0 * 2. / 1.9) as i32;
    for i in 0..n {
        let x = p.0 - r.0 + (i as f32 + 0.5) * r.0 * 2. / n as f32;
        let k = [0x9a7450, 0x8c6846, 0xa47e58][i as usize % 3];
        flat(m, V(x, p.1), r.0 * 2. / n as f32 - 0.06, r.1 * 2., y, k);
    }
}
/// The white mast leans over the deck and holds it up on a fan of cables.
fn mast(m: &mut Mesh, foot: V) {
    let start = m.0.len();
    let (a, b) = (pt(foot, 1.6), pt(foot + V(3.6, -5.), 27.));
    let at = |t: f32| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    for i in 0..8 {
        let w = |i: i32| 0.3 + 0.5 * (PI * (0.14 + 0.8 * i as f32 / 8.)).sin();
        let t = |i: i32| at(i as f32 / 8.);
        bar(m, t(i), t(i + 1), w(i), w(i + 1), WHITE, 12);
    }
    for i in 0..11 {
        let top = at(0.97 - i as f32 * 0.035);
        for (x, z) in [
            (-64. - i as f32 * 4., -40.15),
            (-64. - i as f32 * 4., -45.85),
            (-57.6 + i as f32 * 0.4, -45.85),
        ] {
            bar(m, top, [x, 5.6, z], 0.035, 0.035, 0xdfe6e8, 3);
        }
    }
    wolf::cutaway(m, start);
    m.glow(|m| m.bx(pt(foot + V(3.6, -5.), 27.2), [0.3, 0.3, 0.3], 0xff5040));
}
/// Broad steps between two heights, drawn as treads on a solid block.
fn steps(m: &mut Mesh, p: V, r: V, h: f32) {
    m.bx(pt(p, h / 2.), [r.0 * 2., h, r.1 * 2.], 0xb9b5ac);
    let n = (r.0 * 2. / 0.5) as i32;
    for i in 0..n {
        let x = p.0 - r.0 + (i as f32 + 0.5) * r.0 * 2. / n as f32;
        m.bx([x, h, p.1], [0.1, 0.05, r.1 * 2. - 0.3], 0x7d7a74);
    }
    m.glow(|m| {
        for x in [-r.0 - 0.02, r.0 + 0.02] {
            m.bx(
                pt(p + V(x, 0.), h - 0.16),
                [0.04, 0.08, r.1 * 2. - 0.4],
                0xbcd4ff,
            )
        }
    });
}

// ---- East: the bus concourse ----
fn concourse(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 2.2), [w - 1., 4., d - 1.], 0x3a3230);
    m.bx(pt(p, 4.4), [w + 1., 0.36, d + 0.9], WHITE);
    m.bx(pt(p, 4.58), [w - 0.4, 0.08, d - 0.4], 0xb8bcbc);
    for i in 0..5 {
        let q = p + V(i as f32 * 4.4 - 8.8, 0.);
        m.bx(pt(q, 4.64), [2.4, 0.1, 2.6], IRON);
        m.glow(|m| m.bx(pt(q, 4.7), [2.1, 0.04, 2.3], 0x5c4f40));
    }
    for (f, half) in [
        (south(p + V(0., r.1 - 0.5)), r.0),
        (west(p + V(0.5 - r.0, 0.)), r.1),
    ] {
        let n = (half * 2. / 1.45) as i32;
        let bay = (half * 2. - 1.) / n as f32;
        for i in 0..n {
            let u = (i as f32 + 0.5) * bay - half + 0.5;
            for (j, s) in [0.42, 0.56, 0.74].into_iter().enumerate() {
                m.glow(|m| {
                    f.pane(
                        m,
                        [u, 0.75 + j as f32 * 1.2, 0.04],
                        bay - 0.1,
                        1.14,
                        0xffca88,
                        s,
                    )
                });
            }
            f.bx(m, [u - bay / 2., 2.1, 0.22], [0.09, 4.2, 0.42], WHITE);
            if i % 3 == 1 {
                f.pane(m, [u, 1.1, 0.06], 0.44, 1.5, 0x3a3038, 1.);
                f.pane(m, [u, 2., 0.06], 0.24, 0.26, 0x3a3038, 1.);
            }
        }
        f.bx(m, [0., 0.12, 0.2], [half * 2. - 0.6, 0.24, 0.5], 0x8f8c88);
    }
    let q = p + V(0., r.1);
    part(m, q, E, [0., 3.62, 0.1], [13., 1., 0.12], 0x1f3a5c);
    say(m, q, E, [0., 3.62, 0.2], "BUS CONCOURSE", 0.142, 0xf4efe0);
}
fn terrace(m: &mut Mesh, p: V, r: V, h: f32) {
    m.bx(pt(p, h / 2. - 0.1), [r.0 * 2., h - 0.2, r.1 * 2.], 0xc6beb0);
    m.bx(
        pt(p, h - 0.14),
        [r.0 * 2. + 0.08, 0.14, r.1 * 2. + 0.08],
        TRIM,
    );
    m.bx(
        pt(p, h - 0.06),
        [r.0 * 2. - 0.5, 0.12, r.1 * 2. - 0.5],
        LAWN,
    );
    for i in 0..14 {
        let f = i as f32;
        let q = p + V((f * 1.7).sin() * (r.0 - 0.5), (f / 6.5 - 1.) * (r.1 - 0.5));
        let k = [0xc05a6a, 0xd8cfe0, 0x9a5ab0, 0xd08048][i % 4];
        m.model(
            Model::SHRUB,
            Pose::stand(q, h - 0.05, V(1., 0.).rot(f)).grow(0.6),
            Look::of(k),
        );
    }
}

// ---- LoDo ----
#[derive(Clone, Copy)]
struct Block {
    floors: &'static [f32],
    like: usize,
    arch: f32,
    wall: u32,
    awning: u32,
    crown: Crown,
    name: &'static str,
    neon: u32,
    /// Tables, a bar and string lights on the roof.
    party: bool,
}
const TALL: &[f32] = &[3.2, 2.4, 2.4];
const LOW: &[f32] = &[3.2, 2.8];
fn block(m: &mut Mesh, p: V, r: V, b: &Block) {
    let h: f32 = b.floors.iter().sum();
    let bays = (r.0 * 2. / 2.05) as usize;
    let a = House {
        u: 0.,
        w: r.0 * 2.,
        floors: b.floors,
        bays,
        arch: b.arch,
        wall: b.wall,
        awning: b.awning,
        crown: b.crown,
        cut: false,
        ..BLOCK[b.like]
    };
    let f = south(p + V(0., r.1));
    house(m, &f, &a);
    core(m, &f, &a, r.1 * 2. - 0.42, 0.44);
    let q = p - V(r.0 - 0.3, 0.);
    let f = west(q);
    let l = r.1 * 2.;
    f.bx(m, [0., h / 2., -0.1], [l - 0.1, h, 0.2], b.wall);
    front(m, q, W, l - 1.4, 3, a.shop, WARM_SHOP);
    if b.floors.len() > 2 {
        windows(m, q, W, l - 1., 1..3, a.trim);
    } else {
        windows(m, q, W, l - 1., 1..2, a.trim);
    }
    for (y, t, d) in [(3.1, 0.24, 0.26), (h - 0.3, 0.4, 0.3), (h + 0.05, 0.2, 0.6)] {
        f.bx(m, [0., y, d / 2.], [l, t, d], a.trim);
    }
    // Names stand on the roof over the south front.
    let o = p + V(0., r.1);
    let s = 0.15;
    let wide = b.name.len() as f32 * 6. * s;
    part(
        m,
        o,
        E,
        [0., h + 1.75, -0.7],
        [wide + 0.5, 1.7, 0.1],
        0x1b2129,
    );
    say(m, o, E, [0., h + 1.75, -0.6], b.name, s, b.neon);
    for x in [-0.4, 0., 0.4] {
        let u = x * wide;
        bar(
            m,
            pt(o + V(u, -0.8), h + 1.6),
            pt(o + V(u, -2.), h),
            0.04,
            0.04,
            IRON,
            4,
        );
    }
    if b.party {
        rooftop(m, p - V(0., 1.4), V(r.0 - 1.4, r.1 - 3.4), h);
    }
}
const WARM_SHOP: u32 = 0xc88a4c;
fn rooftop(m: &mut Mesh, p: V, r: V, h: f32) {
    m.bx(pt(p, h + 0.08), [r.0 * 2., 0.16, r.1 * 2.], 0x67442e);
    for i in 0..(r.0 * 4.) as i32 {
        let x = i as f32 * 0.5 - r.0 + 0.25;
        m.bx(pt(p + V(x, 0.), h + 0.17), [0.05, 0.02, r.1 * 2.], 0x4a3020);
    }
    // The bar, with bottles behind it.
    let q = p + V(r.0 * 0.45, -r.1 + 0.6);
    m.bx(pt(q, h + 0.7), [4.4, 1.1, 0.7], 0x603e26);
    m.bx(pt(q, h + 1.28), [4.6, 0.1, 0.9], 0xbb8851);
    m.glow(|m| m.bx(pt(q + V(0., 0.37), h + 0.5), [4.2, 0.1, 0.04], WARM));
    for i in 0..5 {
        let q = p + V(
            i as f32 / 2.2 * r.0 * 0.86 - r.0 * 0.78,
            r.1 * 0.3 * (1. - 2. * (i % 2) as f32),
        );
        m.drum(q, h + 0.85, 0.07, 0.5, 0xbb7244, 10);
        m.bx(pt(q, h + 0.5), [0.1, 0.7, 0.1], IRON);
        for s in [-1., 1.] {
            m.bx(pt(q + V(s * 0.85, 0.), h + 0.4), [0.4, 0.5, 0.4], 0x3a4a50);
        }
        if i % 2 == 0 {
            m.bx(pt(q, h + 1.5), [0.07, 2., 0.07], TRIM);
            let c = [0x8a3a34, 0x2f5a52, 0xb08a58][i as usize / 2];
            for j in 0..8 {
                let v = |j: i32| pt(q + V(1.2, 0.).rot(j as f32 * TAU / 8.), h + 2.2);
                m.tri(
                    v(j),
                    v(j + 1),
                    pt(q, h + 2.7),
                    c,
                    if j % 2 == 0 { 1. } else { 0.8 },
                );
            }
        }
    }
    let c = [V(-r.0, r.1), V(r.0, r.1), V(r.0, -r.1), V(-r.0, -r.1)];
    for v in c {
        m.bx(pt(p + v, h + 1.4), [0.1, 2.8, 0.1], IRON);
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)] {
        string(m, pt(p + c[a], h + 2.8), pt(p + c[b], h + 2.8), 0.5, 10);
    }
    for i in 0..3 {
        let q = p + V(
            i as f32 * 2.1 - r.0 * 0.4,
            r.1 * 0.05 + (i % 2) as f32 * 0.8,
        );
        let w = [DENIM, PLUM, TWEED][i];
        person(
            m,
            q,
            h + 0.16,
            V(0.4 - i as f32 * 0.5, 1.),
            w,
            [Act::Hip, Act::Wait, Act::Argue][i],
            0.,
        );
    }
}
/// The blocks in the field, inner to outer, west then east.
const BLOCKS: [Block; 8] = [
    Block {
        floors: TALL,
        like: 5,
        arch: 0.42,
        wall: 0x904c39,
        awning: 0x355f44,
        crown: Crown::Plain,
        name: "BREWING CO.",
        neon: 0xffb050,
        party: true,
    },
    Block {
        floors: TALL,
        like: 2,
        arch: 0.5,
        wall: 0xa85440,
        awning: 0x5b2028,
        crown: Crown::Plain,
        name: "OXFORD HOTEL",
        neon: 0xff5a48,
        party: false,
    },
    Block {
        floors: LOW,
        like: 4,
        arch: 1.,
        wall: 0xc49474,
        awning: 0x2d4a78,
        crown: Crown::Filigree,
        name: "SADDLERY",
        neon: 0xffd9a0,
        party: false,
    },
    Block {
        floors: LOW,
        like: 1,
        arch: 0.42,
        wall: 0xb49172,
        awning: 0x1f5d50,
        crown: Crown::Plain,
        name: "ROOFTOP",
        neon: 0xff6a90,
        party: true,
    },
    Block {
        floors: TALL,
        like: 5,
        arch: 0.5,
        wall: 0x975645,
        awning: 0x7d2630,
        crown: Crown::Plain,
        name: "LODO LOFTS",
        neon: 0xffc070,
        party: true,
    },
    Block {
        floors: TALL,
        like: 4,
        arch: 0.42,
        wall: 0xbda384,
        awning: 0x2d4a78,
        crown: Crown::Filigree,
        name: "DRY GOODS",
        neon: 0xffd9a0,
        party: true,
    },
    Block {
        floors: TALL,
        like: 2,
        arch: 0.42,
        wall: 0x904c39,
        awning: 0,
        crown: Crown::Plain,
        name: "ICE HOUSE",
        neon: 0xa8d8ff,
        party: false,
    },
    Block {
        floors: TALL,
        like: 1,
        arch: 0.,
        wall: 0xc49474,
        awning: 0x5b2028,
        crown: Crown::Plain,
        name: "MERCANTILE",
        neon: 0xffc070,
        party: true,
    },
];

// ---- Cover ----
fn kiosk_low(m: &mut Mesh, p: V, r: V, h: f32, k: u32) {
    m.bx(pt(p, h / 2.), [r.0 * 2., h, r.1 * 2.], k);
    m.bx(
        pt(p, h - 0.06),
        [r.0 * 2. + 0.12, 0.14, r.1 * 2. + 0.12],
        IRON,
    );
}
/// Granite seat wall with a lit foot and slats on top.
fn seat(m: &mut Mesh, p: V, r: V) {
    m.bx(
        pt(p, 0.52),
        [r.0 * 2. - 0.2, 1.04, r.1 * 2. - 0.2],
        0xa59d93,
    );
    m.glow(|m| {
        m.bx(
            pt(p, 0.08),
            [r.0 * 2. - 0.1, 0.08, r.1 * 2. - 0.1],
            0xffc880,
        )
    });
    for i in 0..4 {
        let z = (i as f32 - 1.5) * r.1 * 0.5;
        m.bx(
            pt(p + V(0., z), 1.12),
            [r.0 * 2., 0.16, r.1 * 0.42],
            0xbb8851,
        );
    }
    m.bx(pt(p, 1.), [r.0 * 2., 0.1, r.1 * 2.], IRON);
}
/// Suitcases, trunks and a brass-railed cart.
fn luggage(m: &mut Mesh, p: V, r: V, h: f32) {
    m.bx(pt(p, 0.36), [r.0 * 2., 0.2, r.1 * 2.], 0x6a4e39);
    for x in [-0.7, 0.7] {
        for s in [-1., 1.] {
            let a = pt(p + V(x * r.0, s * (r.1 - 0.1)), 0.24);
            bar(m, a, plus(a, [0., 0., 0.1 * s]), 0.24, 0.24, IRON, 10);
        }
    }
    let n = (r.0 * 2. / 0.9) as i32;
    let w = r.0 * 2. / n as f32;
    let tones = [0x7a4a34, 0x3f5a50, 0x8a6a48, 0x5a3a48, 0x44566a, 0xa08458];
    for i in 0..n {
        let x = (i as f32 + 0.5) * w - r.0;
        let split = 0.46 + 0.36 * ((i * 5 % 4) as f32 / 4.) * (h - 0.6);
        let k = |j: i32| tones[((i * 5 + j * 2 + p.0.abs() as i32) % 6) as usize];
        for (j, (a, b)) in [(0.46, split + 0.3), (split + 0.32, h)]
            .into_iter()
            .enumerate()
        {
            let q = p + V(x, 0.);
            let c = k(j as i32);
            m.bx(pt(q, (a + b) / 2.), [w - 0.06, b - a, r.1 * 2. - 0.1], c);
            for s in [-0.28, 0.28] {
                m.bx(
                    pt(q + V(s * w, 0.), (a + b) / 2.),
                    [0.07, b - a + 0.02, r.1 * 2. - 0.06],
                    0xb99250,
                );
            }
            m.bx(pt(q + V(0., r.1), (a + b) / 2.), [0.3, 0.08, 0.1], IRON);
        }
    }
}
fn machines(m: &mut Mesh, p: V, r: V, h: f32) {
    let n = (r.0 * 2. / 1.1).round() as i32;
    let w = r.0 * 2. / n as f32;
    m.bx(pt(p, h - 0.1), [r.0 * 2., 0.2, r.1 * 2.], 0x1f3a5c);
    m.bx(pt(p, 0.08), [r.0 * 2., 0.16, r.1 * 2.], IRON);
    for i in 0..n {
        let q = p + V((i as f32 + 0.5) * w - r.0, 0.);
        m.bx(pt(q, h / 2.), [w - 0.1, h - 0.3, r.1 * 2. - 0.1], 0x59636b);
        let f = south(q + V(0., r.1 - 0.05));
        m.glow(|m| {
            f.pane(m, [0., 1.55, 0.03], w * 0.6, 0.5, 0x9ec8ff, 0.8);
            f.pane(m, [0., h - 0.1, 0.07], w * 0.7, 0.12, 0xfff0d0, 0.9);
        });
        f.pane(m, [-0.1, 1.02, 0.03], w * 0.4, 0.22, 0x20262d, 1.);
        f.pane(m, [0., 0.6, 0.03], w * 0.6, 0.2, 0x20262d, 1.);
    }
}
/// Steel shoe for the canopy, on a chamfered block.
fn shoe(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.6), [r.0 * 2., 1.2, r.1 * 2.], 0xb4b1aa);
    m.bx(pt(p, 1.3), [r.0 * 1.6, 0.3, r.1 * 1.6], 0xc9c6be);
    m.bx(pt(p, 1.56), [r.0 * 1.2, 0.28, r.1 * 1.2], WHITE);
    m.glow(|m| {
        m.bx(
            pt(p, 1.2),
            [r.0 * 2. + 0.02, 0.07, r.1 * 2. + 0.02],
            0xffe6bc,
        )
    });
}
fn bumper(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.3), [r.0 * 2., 0.6, r.1 * 2.], 0x4a4a50);
    m.bx(pt(p, 1.3), [r.0 * 1.6, 0.8, r.1 * 2.], 0x9a3a34);
    for z in [-1., 0., 1.] {
        m.bx(pt(p + V(0., z), 1.3), [r.0 * 1.64, 0.82, 0.36], 0xe0ddd2);
    }
    for z in [-0.8, 0.8] {
        for s in [-1., 1.] {
            bar(
                m,
                pt(p + V(s * 0.7, z), 0.6),
                pt(p + V(0., z), 1.7),
                0.09,
                0.09,
                SILVER,
                6,
            );
        }
    }
}
fn dock(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.1), [r.0 * 2., 0.2, r.1 * 2.], 0x59636b);
    m.bx(pt(p, 1.12), [r.0 * 2., 0.16, 0.24], SILVER);
    let n = (r.0 * 2.) as i32;
    for i in 0..n {
        let q = p + V((i as f32 + 0.5) * r.0 * 2. / n as f32 - r.0, 0.);
        m.bx(pt(q, 0.6), [0.24, 1.1, 0.3], 0x8a2f34);
        m.glow(|m| m.bx(pt(q + V(0., 0.16), 0.95), [0.12, 0.08, 0.04], 0x90ff90));
    }
    for i in 0..3 {
        bicycle(
            m,
            p + V(i as f32 * r.0 * 0.66 - r.0 * 0.66, 0.34),
            [0x9c3038, 0x35566a, 0x7a7f82][i],
        );
    }
}
fn truck(m: &mut Mesh, p: V, r: V, h: f32, name: &str, body: u32) {
    let m = &mut m.coat();
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, 0.5), [w - 0.3, 0.4, d - 0.3], 0x1c1f24);
    for x in [-0.33, 0.3] {
        let a = pt(p + V(x * w, r.1 - 0.12), 0.44);
        bar(m, a, plus(a, [0., 0., 0.14]), 0.44, 0.44, 0x15161a, 12);
        bar(m, a, plus(a, [0., 0., 0.18]), 0.2, 0.2, SILVER, 8);
    }
    let cab = w * 0.27;
    let q = p - V(r.0 - cab / 2., 0.);
    m.bx(pt(q, 1.3), [cab, 1.3, d - 0.1], 0x35564a);
    m.bx(pt(q + V(0.16, 0.), 2.2), [cab - 0.3, 0.7, d - 0.24], GLASS);
    m.bx(
        pt(q + V(0.16, 0.), 2.56),
        [cab - 0.24, 0.12, d - 0.2],
        0x35564a,
    );
    m.glow(|m| {
        for s in [-0.8, 0.8] {
            m.bx(pt(q + V(-cab / 2., s), 1.1), [0.05, 0.24, 0.32], 0xfff0cc);
        }
    });
    let q = p + V(cab / 2., 0.);
    m.bx(pt(q, h / 2. + 0.36), [w - cab - 0.1, h - 0.74, d], body);
    m.bx(pt(q, h - 0.06), [w - cab - 0.2, 0.12, d - 0.1], 0xcfcabd);
    part(
        m,
        q + V(0., r.1),
        E,
        [0., 1.05, 0.],
        [w - cab - 0.1, 0.2, 0.06],
        0x8a2f34,
    );
    let s = ((w - cab - 0.6) / (name.len() as f32 * 6.)).min(0.12);
    say(m, q + V(0., r.1), E, [0., h * 0.6, 0.05], name, s, 0xffe0a8);
}
fn newsstand(m: &mut Mesh, p: V, r: V, h: f32, name: &str) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    m.bx(pt(p, h / 2. - 0.1), [w - 0.3, h - 0.2, d - 0.3], 0x27504a);
    m.bx(pt(p, h - 0.12), [w + 0.1, 0.24, d + 0.1], 0x1e3a36);
    let f = south(p + V(0., r.1 - 0.15));
    m.glow(|m| f.pane(m, [0., 1.35, 0.03], w - 0.8, 1., WARM, 0.6));
    for i in 0..(w / 0.42) as i32 - 2 {
        let u = i as f32 * 0.42 - w / 2. + 0.62;
        let k = [0x8a3a34, 0xd8cfb8, 0x35566a, 0xb08a58, 0x5a3a58][i as usize % 5];
        f.bx(m, [u, 1.05, 0.1], [0.32, 0.44, 0.08], k);
        f.bx(m, [u, 0.55, 0.16], [0.34, 0.4, 0.2], k ^ 0x101410);
    }
    f.bx(m, [0., 2.04, 0.12], [w - 0.4, 0.46, 0.1], IRON);
    let s = (w - 0.9) / (name.len() as f32 * 6.);
    say(
        m,
        p + V(0., r.1),
        E,
        [0., 2.04, 0.06],
        name,
        s.min(0.055),
        0xffd9a0,
    );
}
fn cover(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        let left = p.0 < 0.;
        let n = (p.0.abs() * 1.9 + p.1.abs() * 2.7) as usize + usize::from(left);
        let h = roof_height(k);
        let side = usize::from(!left);
        match k {
            30 => fade(m, p, r, |m| hall(m, p, r)),
            27 if p.1 < 0. => fade(m, p, r, |m| wing(m, p, r)),
            27 => fade(m, p, r, |m| block(m, p, r, &BLOCKS[2 + side])),
            28 if p.1 < 0. => fade(m, p, r, |m| block(m, p, r, &BLOCKS[6 + side])),
            28 if p.0.abs() < 30. => fade(m, p, r, |m| block(m, p, r, &BLOCKS[side])),
            28 => fade(m, p, r, |m| block(m, p, r, &BLOCKS[4 + side])),
            26 if p.0.abs() > 50. => fade(m, p, r, |m| {
                if left {
                    bridge(m, p, r)
                } else {
                    concourse(m, p, r)
                }
            }),
            26 if p.1 == -33. && p.0 < -9. => engine(m, p, r, h),
            26 if p.1 == -33. => coach(m, p, r, h, &SLEEPER, false),
            26 => coach(m, p, r, h, &COMMUTER, false),
            25 if r.0 > 5. && left => coach(m, p, r, h, &LIGHT_RAIL, false),
            25 if r.0 > 5. => coach(m, p, r, h, &BUS, true),
            25 => truck(m, p, r, h, "COLD BEER", 0x6b4a30),
            24 | 22 if r.1 == 3. => {
                if left {
                    steps(m, p, r, h)
                } else {
                    terrace(m, p, r, h)
                }
            }
            24 if (r.0, r.1) == (2., 1.3) => market(m, p, r),
            24 if p.1 == 12.2 && left => taco_truck(m, p, r.0 * 2., r.1 * 2.),
            24 if r.1 == 1.1 => truck(m, p, r, h, ["LINEN", "PRODUCE", "BAKERY"][n % 3], 0xb9b4a6),
            24 if r.1 > 0.8 => newsstand(m, p, r, h, if p.1 < 0. { "TICKETS" } else { "NEWS" }),
            24 => machines(m, p, r, h),
            23 if r.0 == 1. => {
                let k = [0x7f8488, 0x7a3a34, 0x3f5a50, 0x44566a][n % 4];
                street::car(m, p, if left { W } else { W * -1. }, k, 0., false);
            }
            23 if r.0 == 0.6 => shoe(m, p, r),
            23 if r.1 == 1.5 && p.1 == -33. => bumper(m, p, r),
            23 if r.0 == 1.2 && r.1 == 1.2 => {
                shoe(m, p, r);
                if !left {
                    // Bronze wheel on the gardens' side.
                    let c = pt(p, 3.1);
                    for i in 0..20 {
                        let v = |i: i32| {
                            let (s, c) = (i as f32 * TAU / 20.).sin_cos();
                            [c * 1.3, s * 1.3, 0.]
                        };
                        bar(m, plus(c, v(i)), plus(c, v(i + 1)), 0.13, 0.13, 0x9a7444, 6);
                    }
                }
            }
            23 if r.0 == 1.5 && r.1 == 1.5 => planter(m, p, r, h, left),
            23 if p.1 > 36. => dumpster(m, p, r.0 * 2., r.1 * 2.),
            23 => luggage(m, p, r, h),
            22 if r.1 == 2.5 => hedge(m, p, r),
            22 if p.1 == 8. || p.1 == -24.6 && left && r.0 == 3. => dock(m, p, r),
            22 if p.1 == 21.7 => patio(m, p, r, n),
            22 if p.1 == 45. => barriers(m, p, r.0 * 2.),
            22 if p.1 == -24.6 => hedge(m, p, r),
            // Every third seat is a bed of grasses instead.
            22 if n % 3 == 1 => terrace(m, p, r, h),
            22 => seat(m, p, r),
            _ => {}
        }
    }
}
/// Big square planter: a boulder on the west side, tall grass on the east.
fn planter(m: &mut Mesh, p: V, r: V, h: f32, rock: bool) {
    kiosk_low(m, p, r, h - 0.3, 0x8f8c88);
    m.bx(pt(p, h - 0.24), [r.0 * 2. - 0.3, 0.3, r.1 * 2. - 0.3], LAWN);
    for i in 0..9 {
        let q = p + V((i % 3) as f32 - 1., (i / 3) as f32 - 1.) * 0.95;
        let k = if rock { 0xc8b27a } else { 0xb86a9a };
        m.model(
            Model::SHRUB,
            Pose::stand(q, h - 0.24, V(1., 0.).rot(i as f32)).grow(0.9),
            Look::of(k),
        );
    }
}
/// Railing round a row of tables on the pavement.
fn patio(m: &mut Mesh, p: V, r: V, n: usize) {
    let k = [0x5b2028, 0x27504a, 0x2d4a78][n % 3];
    m.bx(pt(p, 0.55), [r.0 * 2., 1.1, r.1 * 2.], 0x3a2b26);
    m.bx(pt(p, 0.6), [r.0 * 2. + 0.05, 0.7, r.1 * 2. - 0.3], k);
    m.bx(
        pt(p, 1.14),
        [r.0 * 2. + 0.1, 0.12, r.1 * 2. + 0.1],
        0xbb8851,
    );
    for i in 0..(r.0 * 2.) as i32 {
        let q = p + V(i as f32 - r.0 + 0.5, 0.);
        prop_glass(m, q, 1.2, i);
    }
}
fn prop_glass(m: &mut Mesh, q: V, y: f32, i: i32) {
    m.rigid(pt(q, y), |m| {
        if i % 2 == 0 {
            m.glow(|m| m.drum(q, y, 0.16, 0.08, 0xffb060, 6));
        } else {
            m.drum(q, y, 0.03, 0.24, 0xe8e2d2, 10);
        }
    });
}
fn market(m: &mut Mesh, p: V, r: V) {
    let row = if p.1 < -3. {
        0
    } else {
        usize::from(p.1 > 3.) + 1
    };
    let i = row * 2 + usize::from(p.0.abs() > 37.);
    let fruit = [0xb83a30, 0x6f9a3a, 0xd08a38, 0x7a3a6a, 0xd0b050];
    let cream = [0xe2b878, 0xc98a4a, 0xf0dcb0, 0xa8683a, 0x8a4a2a];
    let bloom = [0xc84a72, 0xe8dcc8, 0x9a56c8, 0xd86a48, 0x6a9a50];
    let books = [0x7a1f2c, 0x23486c, 0xcdb591, 0x35564a, 0x5b3a6a];
    let (name, goods, stripe) = if p.0 < 0. {
        [
            ("PEACHES", fruit, 0xa8483a),
            ("GREENS", fruit, 0x2f6b4a),
            ("BREAD", cream, 0x7a5638),
            ("HONEY", cream, 0x44566a),
            ("CHILES", fruit, 0x8a2f34),
            ("FLOWERS", bloom, 0x6a4a72),
        ]
    } else {
        [
            ("PRINTS", books, 0x44566a),
            ("GELATO", bloom, 0xa8586a),
            ("COFFEE", cream, 0x4a3a34),
            ("TOYS", books, 0x8a2f34),
            ("PASTRY", cream, 0x35635e),
            ("CHEESE", cream, 0x5a5a78),
        ]
    }[i];
    stand(m, p, r, name, goods, stripe);
}

// ---- Dressing ----
const LAMPS: [(f32, f32); 24] = [
    (13.6, 1.8),
    (20.2, 2.),
    (30.4, -9.6),
    (30.6, 8.8),
    (13.4, -9.9),
    (44.2, -3.),
    (44.6, 9.),
    (37.4, -24.),
    (13.6, -24.4),
    (45.4, -26.4),
    (58.6, -21.2),
    (68.8, -11.6),
    (75., -34.4),
    (54., -38.6),
    (54., 9.),
    (74.6, 9.),
    (6.9, 21.4),
    (24.4, 21.4),
    (42., 21.4),
    (54., 21.4),
    (7., 39.6),
    (24.6, 39.4),
    (42., 50.2),
    (69., 50.2),
];
fn lamps(m: &mut Mesh) {
    for s in [-1., 1.] {
        for (x, z) in LAMPS {
            let q = V(s * x, z);
            m.model(
                Model::LAMP,
                Pose::stand(q, 0., E).grow(1.2),
                Look {
                    glow: 1.6,
                    ..Look::of(0xffffff)
                },
            );
        }
        // Lights under the canopy hang from thin wires.
        for x in [0., 12., 24.] {
            for z in [-38.6, -48.] {
                let q = V(s * x + 0.01, z);
                m.glow(|m| m.bx(pt(q, 5.2), [2.6, 0.08, 0.2], 0xffe6bc));
            }
        }
    }
}
/// Jets in the paving: a ring round the compass and a grid on either side.
fn jets() -> impl Iterator<Item = (V, f32)> {
    let ring = (0..12).map(|i| {
        (
            V(5.4, 0.).rot((i as f32 + 0.5) * TAU / 12.) * 1.,
            i as f32 * 0.52,
        )
    });
    let grid = (0..24).map(|i| {
        let s = if i < 12 { -1. } else { 1. };
        let (a, b) = ((i % 4) as f32, (i / 4 % 3) as f32);
        (V(s * (21.6 + a * 2.2), b * 2.6 - 4.), a * 0.7 + b * 1.1)
    });
    ring.chain(grid)
}
fn fountains(m: &mut Mesh) {
    denver::compass(m, V(0., 0.));
    m.ring(V(0., 0.), 0.024, 5.4, 1.1, 0x77746f, 48);
    m.ring(V(0., 0.), 0.031, 6.05, 0.14, TRIM, 48);
    m.ring(V(0., 0.), 0.031, 4.78, 0.1, TRIM, 48);
    for s in [-1., 1.] {
        let c = V(s * 24.9, -1.4);
        flat(m, c, 9.4, 8., 0.02, 0x9b958c);
        flat(m, c, 8.6, 7.2, 0.027, 0x77746f);
        for i in 0..5 {
            let x = i as f32 * 2.15 - 4.3;
            m.line(c + V(x, -3.6), c + V(x, 3.6), 0.033, 0.05, 0xb9b2a5);
        }
    }
    for (q, _) in jets() {
        m.rigid(pt(q, 0.), |m| {
            m.drum(q, 0.03, 0.012, 0.3, 0x9aa4a8, 12);
            m.glow(|m| m.ring(q, 0.05, 0.22, 0.07, 0xd8ecff, 10));
        });
    }
}
fn people(m: &mut Mesh) {
    use Act::*;
    for (x, z, h, f, w, act) in [
        // Under the marquee, hotel guests and late arrivals.
        (-3.7, -9.4, 0., V(0.3, 1.), LAPELS, Wait),
        (3.6, -9.5, 0., V(-0.4, 1.), PLUM, Hip),
        (10.9, -9.6, 0., V(-1., 0.6), TWEED, Lean),
        (-13.4, -13., 0., V(0.2, 1.), PARKA, Wait),
        // Fountain watchers.
        (-19.4, -4.6, 0., V(1., 0.2), DENIM, Hip),
        (30.4, -2.6, 0., V(-1., 0.), PLUM, Wait),
        (-24., 5.6, 0.62, V(0., -1.), TWEED, Sit),
        (26.4, 5.6, 0.62, V(0., 1.), DENIM, Sit),
        // Market.
        (-34.6, -3.6, 0., V(0.2, -1.), PLUM, Wait),
        (-40.8, 3., 0., V(0., -1.), TWEED, Hip),
        (-37.5, 8.6, 0., V(-0.6, -1.), PARKA, Wait),
        (34., 2.6, 0., V(0.3, -1.), DENIM, Wait),
        (41.4, -4., 0., V(0., -1.), LAPELS, Hip),
        // Platforms.
        (-9., -36.4, 0., V(0.2, 1.), PARKA, Wait),
        (4.6, -36.6, 0., V(1., 0.4), LAPELS, Wait),
        (21., -37., 0., V(-0.3, 1.), PLUM, Hip),
        (-8.6, -38.6, 0.62, V(0., 1.), TWEED, Doze),
        (25.6, -38.6, 0.62, V(0., 1.), DENIM, Sit),
        (-22., -47.6, 0., V(0., 1.), DENIM, Wait),
        (3.4, -47.8, 0., V(-0.8, 1.), PARKA, Hip),
        // Light rail, bridge and gardens.
        (-52.6, -28., 0., V(0., -1.), PLUM, Wait),
        (-66., -27.6, 0., V(0.4, -1.), LAPELS, Wait),
        (-60., -42., 4.6, V(0.4, 1.), DENIM, Lean),
        (-70., -44.4, 4.6, V(-1., 0.2), PARKA, Wait),
        (54., -27.6, 0., V(0., -1.), TWEED, Wait),
        (64.6, -34.6, 0., V(0.3, 1.), PARKA, Hip),
        (62.4, -16.4, 0., V(0.6, 1.), PLUM, Wait),
        // 17th Street and the pavements.
        (-4.6, 24.6, 0., V(1., 0.4), LAPELS, Hip),
        (4.8, 29.8, 0., V(-1., 0.2), PLUM, Wait),
        (-4.9, 36.6, 0., V(0.4, 1.), DENIM, Argue),
        (-4., 37.2, 0., V(-0.6, -1.), PARKA, Wait),
        (24.4, 36.8, 0., V(0., 1.), TWEED, Lean),
        (-56., 37., 0., V(0.3, 1.), PLUM, Hip),
        (62., 36.9, 0., V(0., 1.), LAPELS, Wait),
        (-21.6, 50.8, 0., V(0.3, 1.), DENIM, Wait),
        (36., 51.2, 0., V(-0.3, 1.), PARKA, Hip),
        (-49., -11.6, 0., V(1., 0.3), TWEED, Wait),
    ] {
        person(m, V(x, z), h, f, w, act, 0.);
    }
    // Bags beside whoever waits for a train.
    for (x, z, k) in [
        (-8.4, -36.2, 0x7a4a34),
        (5.2, -36.3, 0x3f5a50),
        (-4.3, -9.2, 0x44566a),
        (-21.4, -47.4, 0x5a3a48),
    ] {
        let q = V(x, z);
        m.rigid(pt(q, 0.), |m| {
            m.bx(pt(q, 0.36), [0.46, 0.62, 0.26], k);
            m.bx(pt(q, 0.8), [0.24, 0.3, 0.04], IRON);
        });
    }
}
fn dressing(m: &mut Mesh) {
    // Clock and departures on slim posts by the passages.
    for s in [-1., 1.] {
        let q = V(s * 13.5, -20.);
        for x in [-1.3, 1.3] {
            m.bx(pt(q + V(x, 0.), 2.4), [0.12, 4.8, 0.12], IRON);
        }
        m.bx(pt(q, 4.5), [3., 0.9, 0.2], 0x1f3a5c);
        say(m, q, E, [0., 4.5, 0.14], "TO TRAINS", 0.05, 0xfff0d0);
        for (a, b) in [
            ((13.6, 1.8), (20.2, 2.)),
            ((30.6, 8.8), (44.6, 9.)),
            ((30.4, -9.6), (44.2, -3.)),
        ] {
            let p = |q: (f32, f32)| pt(V(s * q.0, q.1), 4.1);
            string(m, p(a), p(b), 0.4, 14);
        }
        // Bulbs cross 17th Street between the warehouses.
        string(m, [s * 8., 5.6, 24.], [0., 5.4, 27.], 0.3, 10);
        string(m, [s * 8., 5.6, 30.], [0., 5.4, 27.], 0.3, 10);
        string(m, [s * 8., 5.6, 30.], [0., 5.4, 33.], 0.3, 10);
        for (x, z) in [(43.4, 23.), (53., 39.), (22.6, 21.2)] {
            let q = V(s * x, z);
            m.rigid(pt(q, 0.), |m| {
                bar(m, pt(q, 0.), pt(q, 0.6), 0.14, 0.13, 0x9a3a34, 8);
                bar(m, pt(q, 0.6), pt(q, 0.76), 0.15, 0.04, 0x9a3a34, 8);
            });
        }
    }
    // Wire and poles above the light rail.
    for x in [-50., -70., -90.] {
        m.bx([x, 3.6, -33.6], [0.16, 7.2, 0.16], IRON);
        m.bx([x, 6.6, -32.2], [0.08, 0.08, 2.8], IRON);
    }
    m.bx([-73., 6.4, -31.], [56., 0.03, 0.03], IRON);
    let q = V(-50.4, -26.8);
    part(m, q, CAM, [0., 1.6, 0.], [0.1, 3.2, 0.1], IRON);
    part(m, q, CAM, [0., 3.2, 0.], [3.6, 0.7, 0.12], 0x1f3a5c);
    say(m, q, CAM, [0., 3.2, 0.1], "LIGHT RAIL", 0.055, 0xfff0d0);
    let q = V(57.8, -28.);
    part(m, q, CAM, [0., 1.6, 0.], [0.1, 3.2, 0.1], IRON);
    part(m, q, CAM, [0., 3.2, 0.], [4.6, 0.7, 0.12], 0x27504a);
    say(
        m,
        q,
        CAM,
        [0., 3.2, 0.1],
        "17TH ST GARDENS",
        0.047,
        0xfff0d0,
    );
    // Wet leaves and tickets nobody kept.
    for i in 0..170 {
        let f = i as f32;
        let q = V((f * 37.7) % 150. - 75., (f * 23.3) % 100. - 50.);
        let v = V(0.13, 0.).rot(f * 1.9);
        let k = [0xc9c2ac, 0x8a6a40, 0x6f7a4a, 0x9a5a3a][i % 4];
        m.rigid(pt(q, 0.), |m| m.line(q - v, q + v, 0.046, 0.14, k));
    }
}
/// Everything past the line.
fn beyond(m: &mut Mesh) {
    // Apartment towers over the freight tracks, lit here and there.
    for i in -8_i32..=8 {
        let n = (i + 8) as usize;
        let x = i as f32 * 12.4;
        let h = 9. + (n * 5 % 6) as f32 * 1.7;
        let wall = [0x975645, 0x8d9294, 0xbda384, 0x6f7880, 0xb49172][n % 5];
        let p = V(x, -67.);
        m.bx(pt(p, h / 2.), [10.8, h, 11.], wall);
        m.bx(pt(p, h + 0.1), [11.1, 0.4, 11.3], STONE);
        m.bx(pt(p + V(2., 1.), h + 0.9), [3., 1.4, 2.4], 0x92a1a6);
        let f = south(p + V(0., 5.5));
        for j in 0..(h / 2.1) as usize {
            for k in 0..5 {
                let (u, y) = (k as f32 * 2.1 - 4.2, 1.3 + j as f32 * 2.1);
                if (j * 7 + k * 5 + n * 3) % 5 < 2 {
                    m.glow(|m| f.pane(m, [u, y, 0.05], 1.3, 1.3, 0xffc27a, 0.6));
                } else {
                    f.pane(m, [u, y, 0.05], 1.3, 1.3, GLASS, 1.);
                }
                f.bx(m, [u, y - 0.74, 0.1], [1.6, 0.12, 0.3], STONE);
            }
        }
    }
    // A coal train waits on the far track.
    for i in 0..9 {
        let p = V(i as f32 * 12.6 - 34., TRACKS[2]);
        m.bx(
            pt(p, 1.9),
            [11.6, 2.2, 2.9],
            [0x6a4038, 0x4c555c, 0x5a4a44][i % 3],
        );
        m.bx(pt(p, 3.02), [11., 0.3, 2.3], 0x22242a);
        m.bx(pt(p, 0.6), [10.4, 0.5, 2.], 0x1c1f24);
        for j in 0..8 {
            let x = j as f32 * 1.5 - 5.25;
            m.bx(pt(p + V(x, 1.47), 1.9), [0.14, 2.2, 0.12], 0x3a3438);
        }
    }
    // Blocks along Wynkoop and Wazee, and low roofs nearer the camera.
    for s in [-1., 1.] {
        for (i, z) in [-22., -3., 30.].into_iter().enumerate() {
            let h = if s < 0. { 5.6 } else { 8. + i as f32 };
            let p = V(s * 87., z);
            let wall = [0x904c39, 0xc49474, 0x975645][i];
            m.bx(pt(p, h / 2.), [15., h, 14.], wall);
            m.bx(pt(p, h + 0.1), [15.3, 0.4, 14.3], STONE);
            m.bx(pt(p, h + 0.32), [14.6, 0.1, 13.6], 0x5b5752);
            m.bx(pt(p + V(-3., 2.), h + 0.8), [2.4, 1., 1.8], 0x92a1a6);
            m.bx(pt(p + V(3., -2.), h + 0.7), [1., 1.4, 1.], wall);
            for (q, f, l) in [(p + V(0., 7.), E, 14.), (p - V(7.5, 0.), W, 13.)] {
                front(m, q, f, l, 4, 0x3a2b26, WARM_SHOP);
                let floors = ((h - 3.2) / 2.5) as usize;
                windows(m, q, f, l, 1..floors + 1, STONE);
            }
        }
        for (i, z) in [-38., 12., 18.6, 42.4, 47.6].into_iter().enumerate() {
            let k = [0x7f8488, 0x7a3a34, 0x3f5a50, 0x44566a, 0xa8a49a][i];
            if z > 0. {
                street::car(m, V(s * (82. + i as f32 * 2.), z), V(s, 0.), k, 0., false);
            }
        }
        for (x, z, t) in [
            (79., -12., 1.2),
            (79., 6.4, 1.),
            (79., 38., 1.2),
            (79., 22.6, 1.),
            (56.4, 55.6, 1.1),
        ] {
            models::tree(m, V(s * x, z), t);
        }
    }
    for i in -8_i32..=8 {
        let x = i as f32 * 11.4 + if i > 0 { 0.8 } else { -0.8 };
        if i == 0 || (40. ..58.).contains(&x.abs()) {
            continue;
        }
        let n = (i + 9) as usize;
        larimer::roofs(m, V(x, 64.), 10.8, 11.6, 3.6 + (n * 3 % 4) as f32 * 0.35, n);
    }
    for (x, z) in [
        (0., 57.),
        (-20., 55.6),
        (24., 55.6),
        (66., 55.4),
        (-68., 55.4),
    ] {
        models::tree(m, V(x, z), 1.1);
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    fountains(m);
    cover(m, layout);
    canopy(m);
    mast(m, V(-59., -37.6));
    lamps(m);
    dressing(m);
    people(m);
    beyond(m);
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    // Water stands up, falls back and starts again round the ring.
    m.glow(|m| {
        for (q, lag) in jets() {
            let h = 0.4 + 1.9 * (t * 1.3 - lag).sin().max(0.).powf(0.7);
            m.rigid(pt(q, 0.), |m| {
                for d in [CAM, V(-CAM.1, CAM.0)] {
                    let (a, b) = (d * 0.13, d * 0.05);
                    m.quad(
                        [pt(q - a, 0.05), pt(q + a, 0.05), pt(q + b, h), pt(q - b, h)],
                        0xa9c9de,
                        0.8,
                    );
                }
                for i in 0..4 {
                    let u = (t * 1.1 + i as f32 * 0.27 + lag).fract();
                    let v = V(0.06 + u * 0.42, 0.).rot(i as f32 * 1.9 + lag);
                    let y = h * (1. - u * u) + 0.05;
                    let a = CAM * 0.05;
                    m.quad(
                        [
                            pt(q + v - a, y),
                            pt(q + v + a, y),
                            pt(q + v + a, y + 0.1),
                            pt(q + v - a, y + 0.1),
                        ],
                        0xd4e6f0,
                        0.8,
                    );
                }
            });
        }
        // Mast light and the signal at the end of the platform.
        let on = (t * 0.7).fract() < 0.5;
        m.bx(
            [-55.4, 27.2, -42.6],
            [0.4, 0.4, 0.4],
            if on { 0xff4030 } else { 0x501410 },
        );
        for x in [-43., 43.] {
            m.bx(
                [x, 3.4, -35.4],
                [0.26, 0.26, 0.26],
                if on { 0xff4030 } else { 0x30c060 },
            );
        }
    });
    super::art_museum::pigeons(m, V(4., -14.), t);
    for s in [-1., 1.] {
        for (x, z) in LAMPS {
            lights.push(light(V(s * x, z), 3.9, 11., 0xffb768, 24.));
        }
        for x in [6., 22.] {
            lights.push(light(V(s * x, -38.6), 5., 13., 0xffdcae, 22.));
            lights.push(light(V(s * x, -48.), 5., 11., 0xffdcae, 18.));
        }
        lights.push(light(V(s * 25., -1.4), 1., 8., 0xb8d8ff, 9.));
        lights.push(light(V(s * 37.5, 0.), 3.2, 10., 0xffc070, 18.));
    }
    lights.push(light(V(0., 0.), 0.9, 8., 0xc8e0ff, 8.));
    lights.push(light(V(0., 28.), 4.4, 12., 0xffc070, 22.));
}
#[test]
fn huge_union_station_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 1.);
    let moving = m.0.len() / 18;
    m.clear();
    m.2 = Finish::Scenery;
    let state = State {
        level: Level::Denver,
        hill: true,
        ..State::default()
    };
    build(&mut m, &state.plan().0);
    let (still, models) = (m.0.len() / 18, m.1.len());
    println!("{moving} moving, {still} still, {models} models");
    assert!(moving <= 2000 && still < 300_000, "{moving} {still}");
}
