use super::airport::{enamel, slab};
use super::art_museum::cone;
use super::colfax::{E, W, part, say};
use super::zoo::{Toy, disc, put, rod};
use super::*;
use crate::render::light::{light, toward};
use std::f32::consts::{PI, TAU};
/// Under the gold dome: pink marble, brass, stained glass and a campsite.
pub(super) const ARENA: Arena = Arena {
    area: "200 East Colfax, Denver",
    focus: V(-1., -7.),
    reach: 36.,
    ground: 0x5a4a44,
    env,
    signs: &[
        // Daylight from the dome, then the brass lamps.
        (0., 0., 9., 18., 0xfff0c8),
        (9.5, -9.5, 5., 10., 0xffc070),
        (-9.5, -9.5, 5., 10., 0xffc070),
        (9.5, 8.5, 5., 10., 0xffc070),
        (-9.5, 8.5, 5., 10., 0xffc070),
        (0., -17., 6., 12., 0xffd890),
        (22., -20., 5., 11., 0xffb060),
        (-22., -20., 5., 11., 0xffb060),
        (30., -4., 5., 11., 0xffb060),
        (30., 12., 5., 11., 0xffb060),
        (-30., 4., 5., 11., 0xffb060),
        // A light left on in every tent.
        (25., -14., 1.6, 5., 0xff9040),
        (-25., -14., 1.6, 5., 0x60c0ff),
        (15.5, 6.5, 1.6, 5., 0x90ff70),
        (-15.5, 6.5, 1.6, 5., 0xff9040),
    ],
    build,
    live,
};
const WHITE: u32 = 0xeae2d6;
const CREAM: u32 = 0xd8c8b0;
/// Floor tiles, close enough in tone that a zombie stands out from both.
const TILES: [u32; 2] = [0xb8a896, 0xa48676];
const ROSE: u32 = 0xb8685c;
const DARK: u32 = 0x7c3c38;
const BRASS: u32 = 0xd8a840;
const GOLD: u32 = 0xf0b828;
const OAK: u32 = 0x7a4a2a;
const RED: u32 = 0xa81c28;
const INK: u32 = 0x1a1618;
const BRONZE: u32 = 0x5c6a50;
const STEEL: u32 = 0xa0a8b0;
const NORTH: f32 = -26.;
const EAST: f32 = 37.;
const TENTS: [u32; 6] = [0xe8782c, 0x2f7cc0, 0x5a9c3c, 0xc83c44, 0x8450b0, 0xe0b030];

fn env() -> Env {
    Env {
        sun: toward(-0.5, 1.25, 0.45),
        sun_color: [2.5, 2.2, 1.75],
        sky: [0.34, 0.31, 0.30],
        ground: [0.22, 0.17, 0.14],
        backdrop: [0.010, 0.007, 0.006],
        exposure: 1.05,
        wet: 0.,
        lamps: 2.6,
        haze: 0.,
        tints: [[1.02, 1.0, 0.97], [1.05, 1.0, 0.93]],
    }
}
/// A star with `n` points lying on the floor.
fn star(m: &mut Mesh, n: usize, y: f32, (r, inner): (f32, f32), turn: f32, k: [u32; 2]) {
    let o = V(0., 0.);
    for i in 0..n {
        let a = |x: f32| turn + (i as f32 + x) * TAU / n as f32;
        let tip = pt(V(r, 0.).rot(a(0.)), y);
        for (s, k) in [(-0.5, k[0]), (0.5, k[1])] {
            m.tri(tip, pt(V(inner, 0.).rot(a(s)), y), pt(o, y), k, 1.);
        }
    }
}
fn floor(m: &mut Mesh) {
    enamel(m, |m| {
        slab(m, V(-36., NORTH), V(EAST, 26.), 0.006, 0x8a7448);
        for i in -9..=9 {
            for j in -7..=6 {
                let c = V(i as f32 * 4., j as f32 * 4.);
                let (a, b) = (c - V(1.95, 1.95), c + V(1.95, 1.95));
                let a = V(a.0.max(-36.), a.1.max(NORTH));
                let b = V(b.0.min(EAST), b.1.min(26.));
                let light = (i + j) % 2 == 0;
                slab(m, a, b, 0.012, if light { TILES[0] } else { TILES[1] });
                // Rose onyx comes from one quarry, and this building used all of it.
                let f = (i * 7 + j * 3) as f32;
                for n in 0..3 {
                    let g = f + n as f32 * 2.1;
                    let p = c + V(1.5 * g.sin(), 1.5 * (g * 1.7).cos());
                    let q = p * 0.4 + c * 0.6 + V(0.4 * (g * 2.3).cos(), 0.4);
                    let vein = if light { 0xa89480 } else { 0xb89888 };
                    m.line(p, q, 0.016, 0.06, vein);
                }
            }
        }
        // The compass under the dome.
        let o = V(0., 0.);
        for (r, y, k) in [
            (8., 0.02, BRASS),
            (7.7, 0.024, DARK),
            (6.4, 0.028, BRASS),
            (6.2, 0.032, TILES[0]),
        ] {
            disc(m, o, y, V(r, r), k, 56);
        }
        star(m, 8, 0.036, (5.8, 1.9), PI / 8., [0xa88c5c, 0x90744a]);
        star(m, 4, 0.04, (6.1, 1.5), 0., [0x3c5474, 0x2c405c]);
        disc(m, o, 0.044, V(1.3, 1.3), GOLD, 28);
        disc(m, o, 0.048, V(1., 1.), RED, 28);
        for i in 0..24 {
            let v = V(7.05, 0.).rot(i as f32 * TAU / 24.);
            disc(m, v, 0.03, V(0.2, 0.2), GOLD, 8);
        }
        // A red carpet from the stairs.
        slab(m, V(-2., -16.4), V(2., -8.2), 0.02, BRASS);
        slab(m, V(-1.8, -16.4), V(1.8, -8.3), 0.024, RED);
    });
    // What the campers left: cardboard, wrappers and cups.
    for i in 0..46 {
        let f = i as f32;
        let q = V(26. * (f * 2.17).sin(), 19. * (f * 1.31).cos());
        if q.len() < 9. {
            continue;
        }
        let turn = V(1., 0.).rot(f);
        let k = [0xb98a52, 0xe8e2d4, 0x3c74a8, 0xc8342c][i % 4];
        let w = 0.25 + 0.55 * (f * 0.77).sin().abs();
        m.oriented(pt(q, 0.04), [w, 0.04, w * 0.7], k, turn);
    }
}
/// The mile-high step is the thirteenth. 4.6 high at the landing.
fn stairs(m: &mut Mesh, p: V, r: V) {
    let n = 11;
    let deep = r.1 * 2. / n as f32;
    for i in 0..n {
        let h = 4.6 * (i + 1) as f32 / n as f32;
        let z = r.1 - deep * (i as f32 + 0.5);
        let q = p + V(0., z);
        m.bx(pt(q, h / 2.), [r.0 * 2. - 1.6, h, deep], WHITE);
        m.bx(pt(q + V(0., 0.02), h + 0.01), [4., 0.05, deep + 0.05], RED);
        for s in [-1., 1.] {
            m.bx(
                pt(q + V(s * 2.1, deep * 0.4), h + 0.04),
                [0.12, 0.08, 0.1],
                BRASS,
            );
        }
    }
    for s in [-1., 1.] {
        let x = s * (r.0 - 0.4);
        // Side walls that climb with the steps, and a brass rail.
        for i in 0..4 {
            let h = 1.6 + i as f32 * 1.15;
            let z = r.1 - (i as f32 + 0.5) * r.1 / 2.;
            m.bx(pt(p + V(x, z), h / 2.), [0.8, h, r.1 / 2.], ROSE);
            m.bx(pt(p + V(x, z), h), [0.96, 0.16, r.1 / 2. + 0.1], WHITE);
        }
        let end = p + V(x, r.1 - 0.4);
        rod(m, pt(end, 1.7), pt(end, 3.), 0.1, 0.1, BRASS, 8);
        m.glow(|m| m.drum(end, 3., 0.7, 0.36, 0xffe0a0, 14));
        m.drum(end, 3.7, 0.16, 0.24, BRASS, 12);
    }
    let q = p + V(0., r.1);
    say(
        m,
        q,
        E,
        [0., 0.23, 0.04],
        "ONE MILE ABOVE SEA LEVEL",
        0.036,
        0x8a5a20,
    );
}
/// White marble with a gilded capital, up to the drum of the dome. 8 high.
fn column(m: &mut Mesh, p: V, r: V) {
    let start = m.0.len();
    m.bx(pt(p, 0.35), [r.0 * 2., 0.7, r.1 * 2.], ROSE);
    m.drum(p, 0.7, 0.25, r.0 * 0.98, WHITE, 24);
    m.drum(p, 0.95, 6., r.0 * 0.78, WHITE, 24);
    for i in 0..12 {
        let v = V(r.0 * 0.78, 0.).rot(i as f32 * TAU / 12.);
        rod(m, pt(p + v, 1.), pt(p + v, 6.9), 0.09, 0.08, CREAM, 5);
    }
    m.drum(p, 6.9, 0.35, r.0 * 0.92, GOLD, 24);
    cone(m, p, (7.2, 0.5), (r.0 * 0.8, r.0), GOLD, 20);
    m.bx(pt(p, 7.85), [r.0 * 2.1, 0.3, r.1 * 2.1], WHITE);
    wolf::cutaway(m, start);
}
/// A ridge tent with its door open to the viewer. 1.7 high.
fn tent(m: &mut Mesh, p: V, r: V, i: usize) {
    let k = TENTS[i % TENTS.len()];
    let dark = [0x9c4c18, 0x1c5284, 0x386824, 0x84242c, 0x563074, 0x94721c][i % 6];
    let (w, d, h) = (r.0 * 0.94, r.1 * 0.94, 1.68);
    let at = |x: f32, z: f32, y: f32| pt(p + V(x, z), y);
    enamel(m, |m| {
        for s in [-1., 1.] {
            // Fly sheet in two tones, sagging a little half way up.
            let (low, mid, top) = ((w, 0.06), (w * 0.46, 0.84), (0., h));
            for (a, b, k) in [(low, mid, dark), (mid, top, k)] {
                m.quad(
                    [
                        at(a.0 * s, -d, a.1),
                        at(a.0 * s, d, a.1),
                        at(b.0 * s, d, b.1),
                        at(b.0 * s, -d, b.1),
                    ],
                    k,
                    1.,
                );
            }
            // Back wall and front, with the flaps tied back.
            m.tri(
                at(0., -d, h),
                at(w * 0.46, -d, 0.84),
                at(-w * 0.46, -d, 0.84),
                dark,
                1.,
            );
            m.tri(
                at(0., d, h),
                at(w * 0.46 * s, d, 0.84),
                at(w * 0.3 * s, d, 0.06),
                k,
                1.,
            );
            m.tri(
                at(w * 0.46 * s, d, 0.84),
                at(w * s, d, 0.06),
                at(w * 0.3 * s, d, 0.06),
                k,
                1.,
            );
            rod(
                m,
                at(0., d * s, 0.),
                at(0., d * s, h + 0.08),
                0.05,
                0.05,
                STEEL,
                5,
            );
        }
        m.quad(
            [
                at(-w, -d, 0.06),
                at(w, -d, 0.06),
                at(w * 0.46, -d, 0.84),
                at(-w * 0.46, -d, 0.84),
            ],
            dark,
            1.,
        );
        rod(m, at(0., -d, h), at(0., d, h), 0.06, 0.06, CREAM, 5);
    });
    let glow = [0xe08a38, 0x4a98c8, 0x6cb058][i % 3];
    m.glow(|m| {
        let z = d - 0.12;
        m.tri(
            at(-w * 0.3, z, 0.06),
            at(w * 0.3, z, 0.06),
            at(0., z, h - 0.1),
            glow,
            1.,
        );
    });
    // Boots and a mat outside, because this is a decent neighborhood.
    m.bx(at(0., d + 0.02, 0.05), [1.1, 0.06, 0.3], 0x6a5a48);
}
/// Someone in bronze, one hand raised, with a pigeon that got in. 2.4 to the plinth's top.
fn statue(m: &mut Mesh, p: V, r: V, i: usize) {
    m.bx(pt(p, 0.2), [r.0 * 2., 0.4, r.1 * 2.], DARK);
    m.bx(pt(p, 1.3), [r.0 * 1.6, 1.9, r.1 * 1.6], ROSE);
    m.bx(pt(p, 2.3), [r.0 * 1.9, 0.2, r.1 * 1.9], WHITE);
    part(m, p, E, [0., 1.3, r.1 * 0.82], [1., 0.4, 0.05], BRASS);
    let turn = 2.2;
    put(m, p, 2.4, turn, 1.15, |t: &mut Toy| {
        t.n = 8;
        for s in [-1., 1.] {
            t.limb(
                [0., 0.9, 0.12 * s],
                [0.02, 0.05, 0.15 * s],
                0.15,
                0.12,
                BRONZE,
            );
        }
        t.limb([0., 0.75, 0.], [0., 1.5, 0.], 0.3, 0.27, BRONZE);
        t.ball([0.02, 1.8, 0.], [0.2, 0.23, 0.19], BRONZE);
        let hand = if i % 2 == 0 {
            [0.3, 2.1, 0.5]
        } else {
            [0.6, 1.5, 0.3]
        };
        t.limb([0., 1.42, 0.28], hand, 0.11, 0.08, BRONZE);
        t.limb([0., 1.42, -0.28], [0.12, 0.85, -0.34], 0.11, 0.08, BRONZE);
        // Traffic cone. Denver has standards.
        t.limb([0.02, 1.95, 0.], [0.02, 2.5, 0.], 0.24, 0.05, 0xf0641e);
        t.limb([0.02, 2.12, 0.], [0.02, 2.24, 0.], 0.19, 0.15, 0xffffff);
        t.ball([0.05, 1.6, -0.3], [0.17, 0.11, 0.1], 0x8c94a4);
    });
}
/// A row of desks from the chamber. 1.2 high.
fn desks(m: &mut Mesh, p: V, r: V) {
    for i in -1..=1 {
        let q = p + V(i as f32 * r.0 * 0.67, 0.);
        let w = r.0 * 0.63;
        m.bx(pt(q, 0.55), [w, 1.1, r.1 * 1.8], OAK);
        m.bx(pt(q, 1.13), [w + 0.1, 0.12, r.1 * 2.], 0x9c6838);
        part(
            m,
            q,
            E,
            [0., 0.6, r.1 * 0.92],
            [w * 0.7, 0.6, 0.05],
            0x5c3418,
        );
        m.oriented(
            pt(q + V(-0.3, 0.1), 1.22),
            [0.5, 0.06, 0.36],
            0xf4f0e4,
            V(1., 0.).rot(i as f32 * 0.5 + 0.2),
        );
        m.glow(|m| m.bx(pt(q + V(0.5, -0.2), 1.42), [0.34, 0.14, 0.2], 0x50d880));
        rod(
            m,
            pt(q + V(0.5, -0.2), 1.18),
            pt(q + V(0.5, -0.2), 1.38),
            0.03,
            0.03,
            BRASS,
            5,
        );
    }
}
fn bench(m: &mut Mesh, p: V, r: V, i: usize) {
    m.bx(pt(p, 0.5), [r.0 * 2., 0.16, r.1 * 2.], 0x9c6838);
    m.bx(pt(p - V(0., r.1 * 0.8), 0.9), [r.0 * 2., 0.65, 0.14], OAK);
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(s * r.0 * 0.85, 0.), 0.24),
            [0.2, 0.48, r.1 * 1.8],
            OAK,
        );
    }
    // Taken.
    let k = TENTS[(i + 2) % TENTS.len()];
    enamel(m, |m| {
        let (a, b) = (p - V(r.0 * 0.75, 0.), p + V(r.0 * 0.5, 0.));
        rod(m, pt(a, 0.82), pt(b, 0.84), 0.2, 0.34, k, 12);
        m.drum(p + V(r.0 * 0.68, 0.), 0.62, 0.36, 0.22, 0x86a86c, 12);
        m.drum(p + V(r.0 * 0.68, 0.), 0.9, 0.14, 0.24, 0x8c3434, 12);
    });
}
/// Visitors must sign in. Nobody has. 1.2 high.
fn reception(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.52), [r.0 * 2., 1.04, r.1 * 2.], ROSE);
    m.bx(pt(p, 1.12), [r.0 * 2.04, 0.16, r.1 * 2.06], WHITE);
    part(m, p, E, [0., 0.6, r.1 + 0.02], [r.0 * 1.7, 0.6, 0.06], INK);
    say(
        m,
        p,
        E,
        [0., 0.6, r.1 + 0.08],
        "TAKE A NUMBER",
        0.05,
        0xffd890,
    );
    for i in 0..5 {
        let q = p + V(i as f32 * 1.2 - 2.4, -0.2);
        m.bx(pt(q, 1.32), [0.7, 0.24, 0.5], [0xf4f0e4, 0xd8ccb0][i % 2]);
    }
}
/// Shopping carts, nested and full. 1.2 high.
fn carts(m: &mut Mesh, p: V, r: V) {
    for i in 0..4 {
        let q = p + V((i as f32 - 1.5) * r.0 * 0.5, 0.15 * (i as f32 * 2.).sin());
        for z in [-0.55, 0.55] {
            for y in [0.5, 0.75, 1.] {
                let c = q + V(0., z);
                rod(
                    m,
                    pt(c - V(0.55, 0.), y),
                    pt(c + V(0.55, 0.), y),
                    0.03,
                    0.03,
                    STEEL,
                    4,
                );
            }
            for x in [-0.5, 0.5] {
                rod(
                    m,
                    pt(q + V(x, z), 0.1),
                    pt(q + V(x, z), 1.05),
                    0.03,
                    0.03,
                    STEEL,
                    4,
                );
                m.bx(pt(q + V(x, z), 0.1), [0.2, 0.2, 0.08], INK);
            }
        }
        m.bx(pt(q, 0.45), [1.1, 0.06, 1.1], STEEL);
        for j in 0..3 {
            let v = V(0.22, 0.).rot(j as f32 * 2.1 + i as f32);
            let k = [0x2a2c32, 0x3c74a8, 0xd8d2c0, 0x8a5a34, 0x50803c][(i + j) % 5];
            let at = pt(q + v, 0.75 + 0.15 * j as f32);
            m.oriented(at, [0.6, 0.45, 0.55], k, V(1., 0.).rot(j as f32));
        }
        m.bx(pt(q + V(-0.62, 0.), 1.08), [0.1, 0.1, 1.2], 0xc8342c);
    }
}
/// A tall window of stained glass, `x` along a wall.
fn window(m: &mut Mesh, q: V, f: V, x: f32, i: usize) {
    part(m, q, f, [x, 5.4, 0.05], [3.6, 6.8, 0.3], WHITE);
    m.glow(|m| {
        for a in 0..3 {
            for b in 0..6 {
                let k = [0x3870c0, 0xd89c38, 0xa83040, 0x388858, 0xd8c890, 0x6850a0];
                let k = k[(a * 2 + b * 3 + i) % 6];
                let at = [x + (a as f32 - 1.) * 1., 2.8 + b as f32 * 1.02, 0.24];
                part(m, q, f, at, [0.88, 0.9, 0.05], k);
            }
        }
    });
    part(m, q, f, [x, 9., 0.12], [4.2, 0.5, 0.5], GOLD);
    part(m, q, f, [x, 1.95, 0.16], [4.2, 0.3, 0.6], WHITE);
}
fn walls(m: &mut Mesh) {
    let tall = 11.;
    // The north wall, then the east one. The camera looks from the other side.
    let sides = [(V(0., NORTH), E, -36., EAST), (V(EAST, 0.), W, NORTH, 26.)];
    for (n, (q, f, from, to)) in sides.into_iter().enumerate() {
        let (mid, long) = ((from + to) / 2., to - from);
        part(m, q, f, [mid, tall / 2., -0.3], [long, tall, 0.6], CREAM);
        part(m, q, f, [mid, 0.8, 0.05], [long, 1.6, 0.3], ROSE);
        part(m, q, f, [mid, 1.65, 0.1], [long, 0.14, 0.4], BRASS);
        part(m, q, f, [mid, 10.2, 0.2], [long, 0.7, 0.8], WHITE);
        part(m, q, f, [mid, 10.75, 0.25], [long, 0.3, 1.], GOLD);
        let count = (long / 6.4) as i32;
        for i in 0..=count {
            let x = from + 2. + i as f32 * (long - 4.) / count as f32;
            // Pilasters with gilded tops.
            part(m, q, f, [x, 5.2, 0.15], [1., 9.4, 0.5], ROSE);
            part(m, q, f, [x, 9.5, 0.2], [1.3, 0.6, 0.7], GOLD);
            let next = x + (long - 4.) / count as f32 / 2.;
            let behind_stairs = n == 0 && next.abs() < 8.;
            if i < count && !behind_stairs {
                window(m, q, f, next, i as usize + n);
            }
        }
    }
    // Over the landing: the seal of the city and what the mayor promised.
    let q = V(0., NORTH);
    part(m, q, E, [0., 7.6, 0.3], [11.6, 3.4, 0.2], 0x1c3560);
    part(m, q, E, [0., 9.4, 0.35], [12., 0.2, 0.3], GOLD);
    part(m, q, E, [0., 5.8, 0.35], [12., 0.2, 0.3], GOLD);
    say(m, q, E, [0., 8.3, 0.45], "HOMELESSNESS", 0.115, 0xf4f0e4);
    say(m, q, E, [0., 6.9, 0.45], "SOLVED IN 100 DAYS", 0.085, GOLD);
    // Paper over the promise.
    let note = V(5.2, NORTH);
    part(m, note, E, [0., 6.1, 0.5], [2.4, 1.1, 0.08], 0xffe94a);
    say(m, note, E, [0., 6.1, 0.56], "OR SO", 0.055, INK);
    // Portraits of people who also meant well.
    let q = V(EAST, 0.);
    for z in [-14., 1., 16.] {
        part(m, q, W, [z, 3.2, 0.55], [1.7, 2.1, 0.12], GOLD);
        part(m, q, W, [z, 3.2, 0.63], [1.4, 1.8, 0.06], 0x3a2c24);
        part(m, q, W, [z, 3.6, 0.68], [0.5, 0.6, 0.05], 0xd8a884);
        part(m, q, W, [z, 2.75, 0.68], [0.9, 0.7, 0.05], INK);
    }
}
/// A brass ring of lamps high over the star, hung where it hides nobody.
fn chandelier(m: &mut Mesh) {
    let q = V(0., NORTH + 3.2);
    for i in 0..10 {
        let v = V(1.9, 0.).rot(i as f32 * TAU / 10.);
        let w = V(1.9, 0.).rot((i + 1) as f32 * TAU / 10.);
        rod(m, pt(q + v, 10.4), pt(q + w, 10.4), 0.08, 0.08, BRASS, 6);
        m.glow(|m| m.bx(pt(q + v, 10.75), [0.22, 0.5, 0.22], 0xffe8b0));
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    floor(m);
    walls(m);
    chandelier(m);
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        match (k, (r.0 * 20.).round() as u32) {
            (26, _) => stairs(m, p, r),
            (28, _) => column(m, p, r),
            (23, _) => tent(m, p, r, i),
            (24, _) => statue(m, p, r, i),
            (22, 60) => desks(m, p, r),
            (22, 70) => reception(m, p, r),
            (22, 50) => carts(m, p, r),
            (22, _) => bench(m, p, r, i),
            _ => {}
        }
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    // A fire in a barrel, on the marble, on each side of the stairs.
    for s in [-1., 1.] {
        let q = V(12.2 * s, -21.6);
        m.drum(q, 0., 1.1, 0.5, 0x4a4440, 14);
        m.drum(q, 0.35, 0.08, 0.54, 0x2c2826, 14);
        m.glow(|m| {
            for i in 0..6 {
                let u = (t * 1.6 + i as f32 / 6. + s * 0.2).fract();
                let v = V(0.24 * (1. - u), 0.).rot(i as f32 * 2.4 + t);
                let k = [0xffe070, 0xffa030, 0xff5018][(u * 3.) as usize % 3];
                m.bx(pt(q + v, 1.1 + 1.1 * u), [0.34 * (1. - u * 0.8); 3], k);
            }
        });
        let flicker = 14. + 4. * (t * 11. + s).sin() + 2. * (t * 23.).sin();
        lights.push(light(q, 2.2, 8., 0xff8030, flicker));
    }
    // Dust in the light from the dome.
    m.glow(|m| {
        for i in 0..26 {
            let f = i as f32;
            let u = (t * 0.05 + f * 0.137).fract();
            let q = V(6.5 * (f * 0.37).fract().sqrt(), 0.).rot(f * 2.4 + t * 0.1);
            m.bx(pt(q, 0.4 + 7. * (1. - u)), [0.05; 3], 0xfff0c0);
        }
    });
}
#[test]
fn the_capitol_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 8.);
    assert!(m.0.len() / 18 <= 2000, "live {}", m.0.len() / 18);
    m.clear();
    build(&mut m, &Level::Capitol.layout());
    assert!(m.0.len() / 18 < 150_000, "still {}", m.0.len() / 18);
}
