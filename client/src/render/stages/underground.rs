use super::*;
use crate::render::comrade::fist;
use std::f32::consts::{PI, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    scene,
    missile,
    blow,
    warn: 0xff3a2a,
    ..PLAIN
};
// Styles and poses, numbered as in the server's stage file.
const PLAN: u32 = 1;
const STAMP: u32 = 2;
const TONGUE: u32 = 3;
const SAUCER: u32 = 4;
const TRAIN: u32 = 6;
const HONEY: u32 = 7;
const GOOSE: u32 = 8;
const SNIPPY: u32 = 9;
const LICK: u8 = 1;
const DECREE: u8 = 2;
const STOMP: u8 = 3;
const RAGE: u8 = 4;

const RED: u32 = 0xc4202a;
const CREAM: u32 = 0xe6dcb8;
const OLIVE: u32 = 0x7c8450;
const STEEL: u32 = 0x9aa4ac;
const INK: u32 = 0x15171b;
const GOLD: u32 = 0xe8b440;
const PINK: u32 = 0xf08cac;
const CARD: u32 = 0xf0e4b8;
const GOO: u32 = 0x30ff90;
const GHOST: u32 = 0x8cf8e8;

/// Fade a color towards white. Used for hits, so that steady fire is no strobe.
fn pale(k: u32, u: f32) -> u32 {
    mix(k, 0xffffff, u)
}
fn mix(a: u32, b: u32, u: f32) -> u32 {
    let c = |s: u32| {
        let (a, b) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((a + (b - a) * u.clamp(0., 1.)) as u32) << s
    };
    c(16) | c(8) | c(0)
}
/// Tapered round bar. Places are forward, left and up in `p`.
fn rod(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, ra: f32, rb: f32, k: u32, n: usize) {
    let d: Pt = std::array::from_fn(|i| b[i] - a[i]);
    let len = |v: Pt| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-4);
    let d = d.map(|x| x / len(d));
    let up = if d[2].abs() > 0.9 {
        [1., 0., 0.]
    } else {
        [0., 0., 1.]
    };
    let cross = |a: Pt, b: Pt| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let v = cross(d, up);
    let v = v.map(|x| x / len(v));
    let w = cross(d, v);
    let at = |c: Pt, r: f32, i: usize| {
        let (s, t) = (TAU * i as f32 / n as f32).sin_cos();
        p.point(std::array::from_fn(|j| c[j] + r * (v[j] * t + w[j] * s)))
    };
    for i in 0..n {
        let j = i + 1;
        m.quad(
            [at(a, ra, i), at(a, ra, j), at(b, rb, j), at(b, rb, i)],
            k,
            1.,
        );
        m.tri(p.point(b), at(b, rb, i), at(b, rb, j), k, 1.);
        m.tri(p.point(a), at(a, ra, i), at(a, ra, j), k, 1.);
    }
}
fn ball(m: &mut Mesh, p: &Pose, c: Pt, r: Pt, k: u32, n: usize) {
    let rows = n / 2 + 1;
    let at = |i: usize, j: usize| {
        let ((s, up), (y, x)) = (
            (PI * i as f32 / rows as f32).sin_cos(),
            (TAU * j as f32 / n as f32).sin_cos(),
        );
        p.point([c[0] + r[0] * s * x, c[1] + r[1] * s * y, c[2] - r[2] * up])
    };
    for i in 0..rows {
        for j in 0..n {
            m.quad(
                [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)],
                k,
                1.,
            );
        }
    }
}
/// Rings around the upright axis: radius and height of each.
fn lathe(m: &mut Mesh, p: &Pose, c: Pt, rings: &[(f32, f32)], k: u32, n: usize) {
    let at = |(r, y): (f32, f32), i: usize| {
        let (s, t) = (TAU * i as f32 / n as f32).sin_cos();
        p.point([c[0] + r * t, c[1] + r * s, c[2] + y])
    };
    for w in rings.windows(2) {
        for i in 0..n {
            m.quad(
                [at(w[0], i), at(w[0], i + 1), at(w[1], i + 1), at(w[1], i)],
                k,
                1.,
            );
        }
    }
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => planner(m, puffs, p, act),
        Role::Elite(_) => bolter(m, puffs, p, act),
        Role::Target(_) => console(m, p, act),
        Role::Minion(_) => match p.id % 3 {
            0 => lizard(m, p, act),
            1 => alien(m, p, act),
            _ => gargoyle(m, p, act),
        },
        _ => return false,
    }
    true
}
/// Feet of a small walker. The fallen lie on their backs and sink a little.
fn stance(p: &Player, act: &Act) -> (Pose, f32) {
    let root = Pose::stand(p.p, p.height, p.dir);
    if p.dead > 0 {
        let u = ((RESPAWN - p.dead.min(RESPAWN)) as f32 / 14.).min(1.);
        let mut down = root.pitch(-1.5 * u * u);
        down.o[1] += 0.22 * u;
        return (down, 0.);
    }
    let step = if p.moving {
        (act.t * 11. + p.id as f32).sin()
    } else {
        0.
    };
    (root, step)
}
fn hit(act: &Act) -> impl Fn(u32) -> u32 {
    let white = act.hurt > 0.3;
    move |k| if white { 0xffffff } else { k }
}
/// Anything the night shift shoots with looks like a prop from a bad movie.
fn raygun(m: &mut Mesh, r: &Pose, at: Pt, act: &Act) {
    let [x, y, z] = [at[0] - act.kick * 0.1, at[1], at[2]];
    rod(m, r, [x - 0.1, y, z], [x + 0.4, y, z], 0.09, 0.05, STEEL, 6);
    slab(m, r, [x, y, z - 0.12], [0.09, 0.07, 0.2], INK);
    m.glow(|m| {
        ball(m, r, [x + 0.45, y, z], [0.07; 3], GOO, 5);
        slab(m, r, [x + 0.16, y, z], [0.05, 0.2, 0.2], GOO);
    });
}
/// Middle management from outer space.
fn lizard(m: &mut Mesh, p: &Player, act: &Act) {
    let (r, step) = stance(p, act);
    let c = hit(act);
    let suit = c([0x34406c, 0x5c3058, 0x4c4c58, 0x70603c][p.id as usize / 3 % 4]);
    let (skin, belly) = (c(0x618635), c(0xbbab66));
    let tie = c([0xe83038, 0xf0a020, 0xe050b0][p.id as usize / 3 % 3]);
    for s in [-1., 1.] {
        let f = step * s * 0.32;
        rod(
            m,
            &r,
            [0., 0.14 * s, 0.95],
            [f, 0.16 * s, 0.1],
            0.15,
            0.1,
            suit,
            6,
        );
        slab(m, &r, [f + 0.1, 0.16 * s, 0.06], [0.36, 0.16, 0.12], INK);
        // Sleeves and three-fingered hands on the gun.
        rod(
            m,
            &r,
            [0., 0.31 * s, 1.5],
            [0.12, 0.36 * s, 1.14],
            0.12,
            0.09,
            suit,
            6,
        );
        rod(
            m,
            &r,
            [0.12, 0.36 * s, 1.14],
            [0.42, 0.12 * s, 1.16],
            0.09,
            0.06,
            suit,
            6,
        );
        ball(m, &r, [0.44, 0.1 * s, 1.17], [0.08; 3], skin, 5);
    }
    rod(m, &r, [0., 0., 0.85], [0., 0., 1.58], 0.22, 0.31, suit, 8);
    slab(m, &r, [0.24, 0., 1.36], [0.12, 0.2, 0.42], c(0xf4f0e4));
    slab(m, &r, [0.31, 0., 1.32], [0.05, 0.1, 0.44], tie);
    for side in [-1., 1.] {
        let lapel = r.of(Pose::at(0.223, side * 0.137, 1.363).roll(-side * 0.29));
        tailor(m, &lapel, [0.; 3], [0.087, 0.144, 0.479], suit);
        for i in 0..5 {
            let f = i as f32;
            let ridge = r.of(Pose::at(
                0.195 + f * 0.089,
                side * (0.152 - 0.009 * f),
                1.913 - 0.019 * f,
            )
            .roll(side * 0.67));
            oval(
                m,
                &ridge,
                [0.; 3],
                [0.095, 0.069, 0.089],
                c(if i % 2 == 0 { 0x3e5923 } else { 0x898436 }),
            );
            rod(
                m,
                &r,
                [0.221 + f * 0.077, side * 0.102, 1.784],
                [0.237 + f * 0.077, side * 0.112, 1.711],
                0.026,
                0.002,
                c(0xe0bf8e),
                5,
            );
        }
    }
    // Head: long jaw, yellow eyes on top, a crest down the back.
    rod(m, &r, [0., 0., 1.55], [0.02, 0., 1.78], 0.13, 0.13, skin, 6);
    ball(m, &r, [0.02, 0., 1.9], [0.25, 0.22, 0.2], skin, 8);
    rod(
        m,
        &r,
        [0.12, 0., 1.88],
        [0.6, 0., 1.82],
        0.17,
        0.11,
        skin,
        7,
    );
    slab(m, &r, [0.36, 0., 1.755], [0.44, 0.2, 0.05], belly);
    for s in [-1., 1.] {
        ball(
            m,
            &r,
            [0.12, 0.15 * s, 2.03],
            [0.1, 0.09, 0.1],
            c(0xffe040),
            6,
        );
        slab(m, &r, [0.2, 0.17 * s, 2.04], [0.05, 0.03, 0.14], INK);
    }
    for i in 0..5 {
        let u = i as f32;
        slab(
            m,
            &r,
            [-0.1 - 0.07 * u, 0., 2.08 - 0.13 * u],
            [0.12, 0.04, 0.16],
            c(0xe06830),
        );
    }
    let sway = 0.25 * (act.t * 4. + p.id as f32).sin();
    rod(
        m,
        &r,
        [-0.15, 0., 0.9],
        [-0.6, sway * 0.5, 0.4],
        0.16,
        0.1,
        skin,
        6,
    );
    rod(
        m,
        &r,
        [-0.6, sway * 0.5, 0.4],
        [-1.15, sway * 1.6, 0.2],
        0.1,
        0.02,
        skin,
        6,
    );
    raygun(m, &r, [0.42, 0., 1.22], act);
}
/// Small, grey and very interested in cattle.
fn alien(m: &mut Mesh, p: &Player, act: &Act) {
    let (r, step) = stance(p, act);
    let c = hit(act);
    let skin = c([0xb4c4c0, 0xa0b8a8, 0xbcb4c8][p.id as usize / 3 % 3]);
    for s in [-1., 1.] {
        let f = step * s * 0.26;
        rod(
            m,
            &r,
            [0., 0.1 * s, 0.75],
            [f, 0.13 * s, 0.04],
            0.09,
            0.07,
            skin,
            6,
        );
        slab(m, &r, [f + 0.07, 0.13 * s, 0.04], [0.26, 0.13, 0.08], skin);
        rod(
            m,
            &r,
            [0., 0.2 * s, 1.18],
            [0.14, 0.28 * s, 0.9],
            0.06,
            0.05,
            skin,
            5,
        );
        rod(
            m,
            &r,
            [0.14, 0.28 * s, 0.9],
            [0.42, 0.08 * s, 0.98],
            0.05,
            0.04,
            skin,
            5,
        );
    }
    rod(m, &r, [0., 0., 0.7], [0., 0., 1.25], 0.17, 0.2, skin, 8);
    let rig = c([0x552a39, 0x49352f, 0x4c3855][p.id as usize / 3 % 3]);
    tailor(m, &r, [-0.151, 0., 1.052], [0.32, 0.434, 0.638], rig);
    for side in [-1., 1.] {
        let tank = r.of(Pose::at(-0.241, side * 0.141, 1.074).roll(side * 0.185));
        cast(
            m,
            &tank,
            Model::BILLET,
            [0.; 3],
            [0.171, 0.161, 0.523],
            c(0x84623d),
        );
        oval(m, &tank, [0., 0., 0.234], [0.144; 3], c(0xc0511b));
        let harness = r.of(Pose::at(0.101, side * 0.148, 1.091).roll(side * 0.22));
        tailor(m, &harness, [0.; 3], [0.112, 0.105, 0.501], rig);
    }
    // Lanyard. Even here, no badge means no entry.
    slab(m, &r, [0.2, 0., 1.12], [0.03, 0.05, 0.26], c(0xe03838));
    slab(m, &r, [0.22, 0., 0.94], [0.03, 0.18, 0.14], c(0xf8f4e8));
    let nod = 0.03 * (act.t * 5. + p.id as f32).sin();
    ball(m, &r, [0.03, 0., 1.72 + nod], [0.36, 0.4, 0.42], skin, 10);
    ball(m, &r, [0.12, 0., 1.44 + nod], [0.2, 0.19, 0.18], skin, 7);
    for s in [-1., 1.] {
        let eye = r.of(Pose::at(0.29, 0.17 * s, 1.68 + nod)
            .roll(-0.5 * s)
            .yaw(0.4 * s));
        oval(
            m,
            &eye,
            [-0.024, 0., 0.022],
            [0.231, 0.337, 0.486],
            c(0x684744),
        );
        oval(m, &eye, [-0.004, 0., 0.], [0.225, 0.301, 0.422], rig);
        ball(m, &eye, [0.; 3], [0.1, 0.13, 0.2], INK, 8);
        m.glow(|m| slab(m, &eye, [0.08, 0.04, 0.08], [0.04, 0.05, 0.06], 0xd0fff0));
    }
    raygun(m, &r, [0.42, 0., 1.04], act);
}
/// Knee-high security. They were in the airport all along.
fn gargoyle(m: &mut Mesh, p: &Player, act: &Act) {
    let (r, step) = stance(p, act);
    let hop = if p.moving { step.abs() * 0.3 } else { 0. };
    let r = r.of(Pose::at(0., 0., hop));
    let c = hit(act);
    let (stone, dark) = (c(0x79645e), c(0x46343c));
    ball(m, &r, [0., 0., 0.62], [0.36, 0.38, 0.44], stone, 8);
    ball(m, &r, [0.2, 0., 1.22], [0.31, 0.32, 0.28], stone, 8);
    ball(m, &r, [0.44, 0., 1.12], [0.17, 0.2, 0.13], stone, 6);
    for side in [-1., 1.] {
        for i in 0..4 {
            let f = i as f32;
            let scale = r.of(Pose::at(0.283, side * 0.135, 0.472 + f * 0.118).roll(side * 0.32));
            oval(
                m,
                &scale,
                [0.; 3],
                [0.148, 0.342, 0.143],
                c(if i % 2 == 0 { 0x9a7151 } else { 0x604438 }),
            );
            rod(
                m,
                &r,
                [-0.19, side * 0.179, 0.58 + f * 0.14],
                [-0.391, side * 0.305, 0.73 + f * 0.14],
                0.072,
                0.004,
                dark,
                5,
            );
        }
        let brow = r.of(Pose::at(0.426, side * 0.141, 1.329).roll(side * 0.38));
        oval(m, &brow, [0.; 3], [0.115, 0.235, 0.081], dark);
    }
    let flap = 0.4 * (act.t * 14. + p.id as f32).sin() * f32::from(u8::from(p.moving));
    for s in [-1., 1.] {
        rod(
            m,
            &r,
            [0.1, 0.16 * s, 1.4],
            [-0.06, 0.34 * s, 1.82],
            0.09,
            0.01,
            dark,
            5,
        );
        rod(
            m,
            &r,
            [0.05, 0.28 * s, 1.25],
            [-0.1, 0.6 * s, 1.36],
            0.09,
            0.01,
            stone,
            5,
        );
        rod(
            m,
            &r,
            [0., 0.26 * s, 0.4],
            [0.18, 0.3 * s, 0.05],
            0.16,
            0.12,
            stone,
            6,
        );
        slab(m, &r, [0.24, 0.3 * s, 0.05], [0.36, 0.2, 0.1], dark);
        rod(
            m,
            &r,
            [0.05, 0.34 * s, 0.86],
            [0.44, 0.1 * s, 0.86],
            0.1,
            0.07,
            stone,
            6,
        );
        // Bat wings.
        let tip = |x: f32, y: f32, z: f32| r.point([x, y * s, z + flap * y]);
        let root = tip(-0.26, 0.12, 0.95);
        let ends = [
            tip(-0.4, 0.75, 1.85),
            tip(-0.5, 1.2, 1.4),
            tip(-0.5, 1.0, 0.95),
            tip(-0.42, 0.6, 0.6),
        ];
        for w in ends.windows(2) {
            m.tri(root, w[0], w[1], dark, 1.);
        }
        m.glow(|m| slab(m, &r, [0.47, 0.13 * s, 1.27], [0.07, 0.1, 0.08], 0xff7a20));
        slab(
            m,
            &r,
            [0.58, 0.08 * s, 1.03],
            [0.05, 0.05, 0.1],
            c(0xf4f0e0),
        );
    }
    raygun(m, &r, [0.46, 0., 0.92], act);
}
/// The Slide-Rock Bolter: mostly mouth. It comes down the hill at you, hill or not.
fn bolter(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let c = hit(act);
    let mut r = Pose::stand(p.p, p.height, p.dir);
    let wave = |x: f32| (act.t * 7. + x * 0.9).sin();
    if p.dead > 0 {
        let u = ((RESPAWN - p.dead.min(RESPAWN)) as f32 / 18.).min(1.);
        r = r.roll(2.6 * u);
        r.o[1] += 1.5 * (u * PI).sin() + 1.1 * u;
    } else {
        r = r.pitch(0.04 * wave(0.)).roll(0.05 * wave(2.));
    }
    let (back, belly) = (c(0x3f4155), c(0xe4dcc0));
    // Slices from the lips to the tail: place, half width, height, bend.
    let slices = [
        (1.9, 1.3, 1.24),
        (1.3, 1.5, 1.5),
        (0.3, 1.45, 1.55),
        (-0.9, 1.1, 1.25),
        (-2.1, 0.68, 0.85),
        (-3.2, 0.32, 0.48),
    ];
    const N: usize = 14;
    let at = |s: (f32, f32, f32), i: usize| {
        let (y, z) = (TAU * i as f32 / N as f32).sin_cos();
        let bend = 0.12 * (1.9 - s.0) * wave(s.0) * f32::from(u8::from(p.dead == 0)) * 0.5;
        [s.0, s.1 * y + bend, s.2 * z + s.2 + 0.1]
    };
    for w in slices.windows(2) {
        for i in 0..N {
            let low = (4..10).contains(&i);
            let q = [at(w[0], i), at(w[0], i + 1), at(w[1], i + 1), at(w[1], i)];
            m.quad(q.map(|v| r.point(v)), if low { belly } else { back }, 1.);
        }
    }
    // Follow the swimming body so the gill slits never leave the skin.
    for side in [-1., 1.] {
        for i in 0..5 {
            let x = 0.305 + i as f32 * 0.181;
            let bend = 0.06 * (1.9 - x) * wave(x) * f32::from(u8::from(p.dead == 0));
            let gill = r.of(Pose::at(x, side * (1.416 + 0.047 * x) + bend, 1.718)
                .roll(side * 0.104)
                .pitch(-0.251));
            oval(m, &gill, [0.; 3], [0.163, 0.207, 0.976], c(0x272333));
            oval(
                m,
                &gill,
                [0.027, side * 0.065, 0.],
                [0.084, 0.121, 0.729],
                c(0x7b3436),
            );
        }
        for section in &slices[1..4] {
            let [x, y, z] = at(*section, if side > 0. { 1 } else { N - 1 });
            oval(m, &r, [x, y, z], [0.191, 0.169, 0.102], c(0x846357));
        }
    }
    // The open mouth: dark throat, red gums, far too many teeth.
    let lip = |i: usize, k: f32, x: f32| {
        let v = at(slices[0], i);
        let z = slices[0].2 + 0.1;
        r.point([v[0] + x, v[1] * k, z + (v[2] - z) * k])
    };
    for i in 0..N {
        m.quad(
            [
                lip(i, 1., 0.),
                lip(i + 1, 1., 0.),
                lip(i + 1, 0.8, 0.06),
                lip(i, 0.8, 0.06),
            ],
            c(0xe03448),
            1.,
        );
        m.quad(
            [
                lip(i, 0.8, 0.06),
                lip(i + 1, 0.8, 0.06),
                lip(i + 1, 0.3, -0.7),
                lip(i, 0.3, -0.7),
            ],
            0x7c1428,
            1.,
        );
        m.tri(
            lip(i, 0.3, -0.7),
            lip(i + 1, 0.3, -0.7),
            lip(0, 0., -0.7),
            0x2c0810,
            1.,
        );
        let mid = |k: f32, x: f32| {
            let (a, b) = (lip(i, k, x), lip(i + 1, k, x));
            std::array::from_fn(|n| (a[n] + b[n]) / 2.)
        };
        m.tri(
            lip(i, 0.94, 0.08),
            lip(i + 1, 0.94, 0.08),
            mid(0.52, 0.3),
            c(0xfffff0),
            1.,
        );
    }
    for s in [-1., 1.] {
        // Tiny eyes, goggles, side fins and the hooks it hangs from ridges by.
        ball(m, &r, [1.25, 0.95 * s, 2.72], [0.32; 3], c(0xffffff), 8);
        ball(m, &r, [1.48, 0.99 * s, 2.78], [0.14, 0.16, 0.16], INK, 6);
        slab(m, &r, [1.3, 0.92 * s, 3.04], [0.6, 0.5, 0.12], back);
        let fin = 0.3 * wave(s);
        let q = [
            [0.5, 1.35 * s, 1.2],
            [-0.4, 1.3 * s, 1.1],
            [-1.1, 2.5 * s, 0.5 + fin],
            [-0.3, 2.4 * s, 0.7 + fin],
        ];
        m.quad(q.map(|v| r.point(v)), c(0x2c5c80), 1.);
        let y = 0.06 * 5.1 * wave(-3.2);
        let k = c(0x2c5c80);
        rod(
            m,
            &r,
            [-3.1, y, 0.6],
            [-4., y + 0.9 * s, 1.5],
            0.24,
            0.16,
            k,
            6,
        );
        rod(
            m,
            &r,
            [-4., y + 0.9 * s, 1.5],
            [-3.7, y + 1.5 * s, 2.2],
            0.16,
            0.02,
            c(0xe8e0c8),
            6,
        );
    }
    let top = [[0.7, 0., 3.05], [-0.8, 0., 2.6], [-0.9, 0., 3.9]];
    m.tri(
        r.point(top[0]),
        r.point(top[1]),
        r.point(top[2]),
        c(0x2c5c80),
        1.,
    );
    // A tourist's hat. No sign of the tourist.
    let hat = r.of(Pose::at(1.75, -0.5, 2.5).roll(-0.4).pitch(0.3));
    lathe(
        m,
        &hat,
        [0.; 3],
        &[(0.62, 0.), (0.34, 0.03), (0.28, 0.32), (0.01, 0.36)],
        c(0xf0d890),
        12,
    );
    lathe(
        m,
        &hat,
        [0.; 3],
        &[(0.35, 0.04), (0.33, 0.14)],
        c(0xe03448),
        12,
    );
    if p.moving && p.dead == 0 {
        for i in 0..8 {
            let u = (act.t * 2.6 + i as f32 / 8.).fract();
            let s = if i % 2 == 0 { 1. } else { -1. };
            let q = p.p - p.dir * (0.5 + 3. * u) + V(-p.dir.1, p.dir.0) * (s * (1.2 + u));
            particle(puffs, q, 0.3 + u * 0.7, 0.3 + 0.6 * u, 0.5 * (1. - u), 0.);
        }
    }
}
/// The master switch, on its own little stage. The lever is drawn with the scene.
fn console(m: &mut Mesh, p: &Player, act: &Act) {
    let r = Pose::stand(p.p, 0., V(-0.6, 0.8));
    lathe(
        m,
        &r,
        [0.; 3],
        &[(1.5, 0.), (1.5, 0.2), (1.2, 0.26), (0., 0.26)],
        OLIVE,
        24,
    );
    slab(m, &r, [0., 0., 1.4], [0.8, 1.5, 2.4], CREAM);
    slab(m, &r, [0., 0., 2.66], [1., 1.7, 0.16], RED);
    slab(m, &r, [0.42, 0., 1.5], [0.06, 1.1, 1.7], INK);
    for s in [-1., 1.] {
        slab(m, &r, [0.5, 0.22 * s, 1.5], [0.12, 0.1, 0.9], GOLD);
        rod(
            m,
            &r,
            [0., 0.9 * s, 0.3],
            [0., 0.9 * s, 2.4],
            0.1,
            0.1,
            STEEL,
            8,
        );
    }
    let beat = 0.5 + 0.5 * (act.t * 6.).sin();
    m.glow(|m| {
        rod(
            m,
            &r,
            [0., 0., 2.7],
            [0., 0., 3.05],
            0.2,
            0.2,
            mix(0x601018, 0xff3828, beat),
            10,
        );
        // Stay inside this ring.
        m.ring(p.p, 0.07, HOLD, 0.14, GOO, 64);
        m.ring(p.p, 0.07, HOLD - 0.3, 0.05, GOO, 64);
    });
}

/// The boss is written a little larger than it stands.
const GROW: f32 = 0.8;
/// How far the boss is into its three parts.
fn part(p: &Player) -> usize {
    match p.hp * 3 / p.full().max(1) {
        _ if p.dead > 0 => 3,
        2.. => 1,
        1 => 2,
        _ => 3,
    }
}
/// A gigantic brain in a tank on an old mainframe with eight red legs. The tape
/// reels are its eyes and the card slot its mouth.
fn planner(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let now = part(p);
    let pose = if p.load > 0 && p.dead == 0 { p.slot } else { 0 };
    let u = if p.dead > 0 {
        ((RESPAWN - p.dead.min(RESPAWN)) as f32 / 36.).min(1.)
    } else {
        0.
    };
    let gone = u * u;
    // Shell colors flash less than the brain, or eight guns would bleach it.
    let k = |c: u32| pale(c, act.hurt * 0.45);
    let shake = if pose == RAGE {
        0.14
    } else {
        0.02 * now as f32
    };
    let jolt = V((t * 43.).sin(), (t * 37.).cos()) * (shake * (1. - u));
    let crouch = match pose {
        DECREE => 0.45,
        STOMP => 0.7 * (1. - (p.load as f32 / 24. - 0.4).abs()),
        _ => 0.,
    };
    let lift = 0.12 * (t * 2.2).sin() + crouch - 2.5 * gone;
    let mut r = Pose::stand(p.p + jolt, p.height + lift * GROW, p.dir).grow(GROW);
    r = r
        .roll(0.05 * (t * 1.7).sin() + 0.22 * gone)
        .pitch(match pose {
            STOMP => -0.16 * (p.load as f32 / 12.).min(1.),
            LICK => 0.12,
            _ => 0.24 * gone,
        });
    legs(m, p, &r, t, pose, gone, &k);

    // The mainframe.
    slab(m, &r, [0., 0., 2.7], [5.4, 4.8, 0.5], k(OLIVE));
    slab(m, &r, [0., 0., 3.95], [3.8, 4.6, 2.1], k(CREAM));
    slab(m, &r, [0., 0., 5.05], [3.9, 4.9, 0.24], k(RED));
    for s in [-1., 1.] {
        for end in [-1., 1.] {
            let bracket = r.of(Pose::at(1.51 * end, s * 2.31, 3.99).yaw(s * PI * 0.5));
            cast(
                m,
                &bracket,
                Model::BILLET,
                [0.; 3],
                [0.28, 0.242, 2.134],
                k(0x765345),
            );
            for i in 0..6 {
                cast(
                    m,
                    &bracket,
                    Model::BILLET,
                    [0.139, 0., i as f32 * 0.332 - 0.83],
                    [0.106; 3],
                    k(0xc79957),
                );
            }
        }
        // Side cabinets with the emblem of the department.
        slab(m, &r, [0., 2.35 * s, 3.9], [2.8, 0.4, 1.7], k(OLIVE));
        let side = r.of(Pose::at(0., 0., 0.).yaw(PI / 2. * s));
        rod(
            m,
            &side,
            [2.5, 0., 3.95],
            [2.62, 0., 3.95],
            0.66,
            0.66,
            k(RED),
            16,
        );
        fist(m, &side, 2.64, 3.95, 0.8, GOLD);
    }
    for f in [1., -1.] {
        face(m, &r, f, t, now, pose, &k);
    }
    tongue(m, &r, t, pose, p.load);
    tank(m, puffs, p, &r, act, now, gone);
    clipboards(m, &r, t, pose, gone, &k);
    if p.dead > 0 || now == 3 {
        // It runs hot at the end.
        for i in 0..10 {
            let v = (t * 0.7 + i as f32 * 0.1).fract();
            let q = p.p + V(1.8, 0.).rot(i as f32 * 2.4);
            particle(puffs, q, 4.6 + lift + v * 4., 0.5 + v, 0.4 * (1. - v), 0.);
            if i % 3 == 0 {
                particle(puffs, q, 4.8 + lift + v, 0.35, 0.9 * (1. - v), SPARK);
            }
        }
    }
}
/// Eight legs with their knees above the cabinet, set down in turns.
fn legs(m: &mut Mesh, p: &Player, r: &Pose, t: f32, pose: u8, gone: f32, k: &dyn Fn(u32) -> u32) {
    let floor = Pose::stand(p.p, p.height, p.dir).grow(GROW);
    for s in [-1f32, 1.] {
        for i in 0..4 {
            let a = [0.5, 1.15, 1.95, 2.65][i] * s;
            let phase = t * 6. + i as f32 * PI + if s > 0. { 0. } else { PI };
            let walk = f32::from(u8::from(p.moving && p.dead == 0));
            let (swing, up) = (phase.cos() * 0.55 * walk, phase.sin().max(0.) * 0.9 * walk);
            // The front pair rears up before a stomp.
            let rear = if pose == STOMP && i == 0 {
                (p.load as f32 / 10.).min(1.) * 3.4
            } else {
                0.
            };
            let far = 6. + 1.3 * gone + if i == 0 { 0.5 } else { 0. };
            let hip = r.point([a.cos() * 1.5, a.sin() * 2.2, 3.1]);
            let knee = r.point([
                a.cos() * 4.1,
                a.sin() * 4.3,
                6. + up * 0.6 + rear * 0.6 - 0.8 * gone,
            ]);
            let foot = floor.point([a.cos() * far + swing, a.sin() * far, 0.12 + up + rear]);
            let home = Pose {
                x: [1., 0., 0.],
                y: [0., 1., 0.],
                z: [0., 0., 1.],
                o: [0.; 3],
            };
            rod(m, &home, hip, knee, 0.36, 0.26, k(RED), 7);
            rod(m, &home, knee, foot, 0.26, 0.1, k(RED), 7);
            ball(m, &home, knee, [0.42; 3], k(STEEL), 7);
            // Steel shin guard and foot.
            let mid: Pt = std::array::from_fn(|n| knee[n] + (foot[n] - knee[n]) * 0.62);
            rod(m, &home, mid, foot, 0.24, 0.13, k(STEEL), 6);
            ball(m, &home, foot, [0.34, 0.16, 0.34], k(INK), 6);
        }
    }
}
/// Reels, brows, lamps and slot. `f` is 1 for the front and -1 for the back.
fn face(m: &mut Mesh, r: &Pose, f: f32, t: f32, now: usize, pose: u8, k: &dyn Fn(u32) -> u32) {
    // A sloping console, so that its stare reaches the camera.
    let turn = if f > 0. { *r } else { r.yaw(PI) };
    let side = turn.of(Pose::at(2.15, 0., 4.05).pitch(-0.62));
    slab(m, &side, [-0.2, 0., 0.], [0.5, 4.6, 2.5], k(CREAM));
    slab(m, &side, [0.04, 0., 0.], [0.06, 4.3, 2.3], k(OLIVE));
    let spin = t * [1.6, 3., 6.][now - 1] * f;
    for s in [-1., 1.] {
        let c = [0.06, 1.14 * s, 0.12];
        let disc = |m: &mut Mesh, x: f32, w: f32, c: Pt, k: u32, n: usize| {
            rod(m, &side, c, [c[0] + x, c[1], c[2]], w, w, k, n);
        };
        disc(m, 0.08, 1.06, c, INK, 22);
        disc(m, 0.16, 0.97, c, k(0xf8f8f0), 22);
        for i in 0..3 {
            let (y, z) = (spin * s + i as f32 * TAU / 3.).sin_cos();
            disc(
                m,
                0.2,
                0.25,
                [c[0], c[1] + 0.62 * y, c[2] + 0.62 * z],
                INK,
                10,
            );
        }
        // The hub is a pupil.
        m.glow(|m| {
            let red = if pose == RAGE { 0xffe040 } else { 0xff3020 };
            disc(m, 0.26, 0.3, c, red, 12);
        });
        let brow = side.of(Pose::at(0.2, 1.12 * s, 1.12).roll(0.32 * s));
        slab(m, &brow, [0., 0., 0.], [0.5, 1.9, 0.32], INK);
    }
    slab(m, &side, [0.14, 0., -1.02], [0.3, 2.5, 0.42], k(STEEL));
    slab(m, &side, [0.28, 0., -1.02], [0.06, 1.9, 0.2], INK);
    m.glow(|m| {
        for i in 0..12 {
            let on = (i * 7 + (t * 5.) as usize * (i % 4 + 1)) % 5 < 3;
            if on {
                let c = [0xff4030, 0xffc030, GOO, 0x60c8ff][i % 4];
                let y = (if i < 6 { 1.62 } else { -2.02 }) + (i % 3) as f32 * 0.2;
                let z = -1.02 + (i % 6 / 3) as f32 * 0.22 - 0.1;
                slab(m, &side, [0.1, y, z], [0.08, 0.13, 0.14], c);
            }
        }
    });
}
/// A strip of punch cards hangs out of the slot. It stiffens before it strikes.
fn tongue(m: &mut Mesh, r: &Pose, t: f32, pose: u8, load: u32) {
    if pose == LICK && load < 16 {
        return;
    }
    let stiff = if pose == LICK { 0.75 } else { 0. };
    let mut at = [2.95, 0., 3.3];
    for i in 0..5 {
        let a = 1.1 - i as f32 * 0.12 - stiff + 0.12 * (t * 5. - i as f32).sin();
        let next = [
            at[0] + 0.42 * a.cos(),
            0.07 * (t * 3. - i as f32).sin(),
            at[2] - 0.42 * a.sin(),
        ];
        let mid = Pose::at((at[0] + next[0]) / 2., next[1], (at[2] + next[2]) / 2.).pitch(a);
        card(m, &r.of(mid), 0.42, 1.15, i);
        at = next;
    }
}
fn card(m: &mut Mesh, p: &Pose, long: f32, wide: f32, n: usize) {
    slab(m, p, [0., 0., 0.], [long - 0.03, wide, 0.05], CARD);
    slab(m, p, [long * 0.42, 0., 0.02], [0.05, wide, 0.05], RED);
    for j in 0..5 {
        if (n * 3 + j * 5) % 7 < 4 {
            let y = (j as f32 - 2.) * wide * 0.17;
            slab(m, p, [-0.04, y, 0.02], [long * 0.36, 0.09, 0.05], INK);
        }
    }
}
/// Glass, green water and the biggest brain in the public sector.
fn tank(m: &mut Mesh, puffs: &mut Mesh, p: &Player, r: &Pose, act: &Act, now: usize, gone: f32) {
    const WIDE: f32 = 2.;
    let t = act.t;
    let base = r.of(Pose::at(0., 0., 5.15));
    lathe(
        m,
        &base,
        [0.; 3],
        &[(2.2, 0.), (2.2, 0.3), (1.95, 0.4), (0., 0.4)],
        STEEL,
        24,
    );
    // The far half shines, so the brain stands out against it from everywhere.
    let far = |i: f32| {
        let v = V(WIDE, 0.).rot((-0.6f32).atan2(0.45) + (i / 12. - 0.5) * PI);
        let (x, y) = (v.dot(p.dir), v.dot(V(-p.dir.1, p.dir.0)));
        [x, y]
    };
    let water = if now == 3 { 0x7c5810 } else { 0x0c7c4c };
    let bright = if now == 3 { 0xd8a020 } else { 0x1cc878 };
    let high = 3.3 * (1. - 0.7 * gone);
    m.glow(|m| {
        for i in 0..12 {
            let (a, b) = (far(i as f32), far(i as f32 + 1.));
            let c = mix(bright, water, (i as f32 - 5.5).abs() / 6.);
            let q = [
                [a[0], a[1], 0.4],
                [b[0], b[1], 0.4],
                [b[0], b[1], high],
                [a[0], a[1], high],
            ];
            m.quad(q.map(|v| base.point(v)), c, 1.);
        }
    });
    // Four posts carry an open ring, so that nothing hides the brain from above.
    for i in 0..4 {
        let (s, c) = (TAU * (i as f32 + 0.5) / 4.).sin_cos();
        if gone < 0.5 {
            rod(
                m,
                &base,
                [WIDE * c, WIDE * s, 0.3],
                [WIDE * c, WIDE * s, 3.4],
                0.08,
                0.08,
                STEEL,
                5,
            );
        }
    }
    let ring = base.of(Pose::at(0.8 * gone, 0., 3.3 - 2.4 * gone).pitch(0.4 * gone));
    lathe(
        m,
        &ring,
        [0.; 3],
        &[
            (1.84, 0.),
            (2.14, 0.),
            (2.14, 0.22),
            (1.84, 0.22),
            (1.84, 0.),
        ],
        RED,
        28,
    );
    // Clamped copper rim and ceramic insulators on the tank.
    let c = hit(act);
    for i in 0..14 {
        let point = ring.yaw(i as f32 * TAU / 14.);
        cast(
            m,
            &point,
            Model::BILLET,
            [1.989, 0., 0.104],
            [0.389, 0.147, 0.305],
            c(0xb97947),
        );
        oval(m, &point, [1.995, 0., 0.258], [0.137; 3], c(0xdec69c));
    }
    // Highlights on the near side of the glass.
    if gone < 0.1 {
        m.glow(|m| {
            for (i, w) in [(15.4, 0.05), (16.2, 0.02), (20.8, 0.03)] {
                let (a, b) = (far(i), far(i + w * 8.));
                let q = [
                    [a[0], a[1], 0.7],
                    [b[0], b[1], 0.7],
                    [b[0], b[1], 3.],
                    [a[0], a[1], 3.],
                ];
                m.quad(q.map(|v| base.point(v)), 0x58c8a0, 1.);
            }
            if now > 1 {
                // Cracks.
                let line = [
                    (15., 2.9),
                    (15.9, 2.1),
                    (15.4, 1.5),
                    (16.6, 0.8),
                    (16.2, 0.4),
                ];
                for s in 0..now - 1 {
                    for w in line.windows(2) {
                        let at = |(i, z): (f32, f32)| {
                            let q = far(i + s as f32 * 5.);
                            [q[0] * 1.02, q[1] * 1.02, z]
                        };
                        rod(m, &base, at(w[0]), at(w[1]), 0.05, 0.03, 0xffffff, 3);
                    }
                }
            }
        });
    }
    let beat = 1. + 0.03 * (t * [3., 5., 9.][now - 1]).sin();
    let pink = [PINK, 0xf07898, 0xf05068][now - 1];
    let brain = base.of(Pose::at(0.9 * gone, 0., 1.95 - 0.9 * gone).grow(beat));
    lobes(m, &brain, pale(pink, act.hurt * 0.8));
    for i in 0..8 {
        let v = (t * 0.5 + i as f32 * 0.37).fract();
        let a = far(13.5 + i as f32 * 1.4);
        if gone < 0.1 {
            m.glow(|m| {
                ball(
                    m,
                    &base,
                    [a[0] * 0.9, a[1] * 0.9, 0.5 + v * 2.8],
                    [0.08; 3],
                    0xc8ffe8,
                    5,
                )
            });
        }
    }
    // Antennas, and a star that turns to be admired from every side.
    for s in [-1., 1.] {
        rod(
            m,
            &ring,
            [-0.9, 2. * s, 0.2],
            [-1.3, 2.5 * s, 1.5],
            0.07,
            0.04,
            STEEL,
            5,
        );
        let on = (t * 2.5 + s).sin() > 0.;
        m.glow(|m| {
            ball(
                m,
                &ring,
                [-1.3, 2.5 * s, 1.6],
                [0.2; 3],
                if on { 0xff3828 } else { 0x701018 },
                7,
            )
        });
    }
    rod(
        m,
        &ring,
        [-2.1, 0., 0.],
        [-2.2, 0., 1.7],
        0.1,
        0.07,
        STEEL,
        6,
    );
    star(m, &ring.of(Pose::at(-2.2, 0., 2.4).yaw(t * 0.9)), 0.85);
    if gone > 0. {
        for i in 0..9 {
            let q = p.p + V(1. + 5. * gone, 0.).rot(i as f32 * 0.7);
            particle(
                puffs,
                q,
                0.4 + 2. * (1. - gone),
                0.9,
                0.6 * (1. - gone),
                SPARK,
            );
        }
    }
}
/// Two wrinkled halves and the stem. Darker in the folds.
fn lobes(m: &mut Mesh, p: &Pose, k: u32) {
    const N: usize = 20;
    const ROWS: usize = 12;
    for s in [-1f32, 1.] {
        let at = |i: usize, j: usize| {
            let ((w, up), (y, x)) = (
                (PI * i as f32 / ROWS as f32).sin_cos(),
                (TAU * j as f32 / N as f32).sin_cos(),
            );
            let (a, b) = (PI * i as f32 / ROWS as f32, TAU * j as f32 / N as f32);
            let fold =
                (a * 9. + 2.2 * (b * 3. + s).sin()).sin() * (b * 4. + 1.8 * (a * 5.).sin()).cos();
            let g = 1. + 0.09 * fold;
            (
                [
                    1.75 * g * w * x,
                    s * 0.8 + 0.92 * g * w * y,
                    -1.3 * g * up + 0.1,
                ],
                fold,
            )
        };
        for i in 0..ROWS {
            for j in 0..N {
                let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
                let deep = q.iter().map(|v| v.1).sum::<f32>() / 4.;
                m.quad(q.map(|v| p.point(v.0)), k, 0.82 + 0.34 * deep);
            }
        }
    }
    rod(
        m,
        p,
        [-0.7, 0., -0.8],
        [-0.4, 0., -1.6],
        0.5,
        0.3,
        mix(k, 0x802840, 0.3),
        8,
    );
}
fn star(m: &mut Mesh, p: &Pose, r: f32) {
    let rim = |i: usize| {
        let (s, c) = (i as f32 * PI / 5.).sin_cos();
        let r = if i % 2 == 0 { r } else { r * 0.42 };
        p.point([0., r * s, r * c])
    };
    m.glow(|m| {
        for f in [-1., 1.] {
            for i in 0..10 {
                let k = if i % 2 == 0 { 0xff3828 } else { 0xc01820 };
                m.tri(p.point([0.24 * f, 0., 0.]), rim(i), rim(i + 1), k, 1.);
            }
        }
    });
}
/// Four thin arms: three clipboards and the rubber stamp.
fn clipboards(m: &mut Mesh, r: &Pose, t: f32, pose: u8, gone: f32, k: &dyn Fn(u32) -> u32) {
    for (i, (s, x)) in [(1., 1.2), (-1., 1.2), (1., -1.1), (-1., -1.1)]
        .into_iter()
        .enumerate()
    {
        let n = i as f32;
        let up = if pose == DECREE || pose == RAGE {
            1.5
        } else {
            0.
        } - 2. * gone;
        let wave = 0.25 * (t * 2.6 + n * 1.7).sin();
        let elbow = [x * 1.5, 3.3 * s, 4.1 + 0.4 * up];
        let hand = [x * 2.6 + 0.3, (3.1 + wave) * s, 5. + up + wave];
        rod(m, r, [x, 2.5 * s, 4.4], elbow, 0.12, 0.1, k(STEEL), 5);
        rod(m, r, elbow, hand, 0.1, 0.07, k(STEEL), 5);
        ball(m, r, elbow, [0.18; 3], k(INK), 5);
        let h = r.of(Pose::at(hand[0], hand[1], hand[2])
            .yaw(0.5 * s)
            .pitch(-0.5 + wave));
        if i == 1 {
            stamp(m, &h.of(Pose::at(0., 0., -0.9)), 0.62);
            continue;
        }
        slab(m, &h, [0., 0., 0.55], [0.08, 1.1, 1.4], 0x9c6030);
        for f in [-1., 1.] {
            slab(m, &h, [0.06 * f, 0., 0.5], [0.04, 0.94, 1.16], 0xfcf8ec);
            for j in 0..4 {
                let wide = 0.7 - 0.12 * ((j + i) % 3) as f32;
                let red = if j == i { RED } else { 0x50545c };
                slab(
                    m,
                    &h,
                    [0.085 * f, 0., 0.86 - j as f32 * 0.22],
                    [0.02, wide, 0.07],
                    red,
                );
            }
        }
        slab(m, &h, [0., 0., 1.2], [0.18, 0.44, 0.14], STEEL);
    }
}
/// A rubber stamp standing on `p`, `r` wide on each side.
fn stamp(m: &mut Mesh, p: &Pose, r: f32) {
    lathe(
        m,
        p,
        [0.; 3],
        &[
            (0., 0.),
            (r, 0.),
            (r, r * 0.3),
            (r * 0.9, r * 0.34),
            (0., r * 0.4),
        ],
        RED,
        18,
    );
    lathe(
        m,
        p,
        [0.; 3],
        &[
            (r * 0.5, r * 0.34),
            (r * 0.2, r * 0.8),
            (r * 0.2, r * 1.3),
            (r * 0.4, r * 1.6),
            (r * 0.34, r * 2.),
            (0., r * 2.1),
        ],
        0xb87838,
        12,
    );
}

fn scene(m: &mut Mesh, puffs: &mut Mesh, s: &State, t: f32) {
    let done = s.coop.as_ref().map_or(0, |c| c.goal) as f32 / 100.;
    if let Some(p) = s.players.iter().find(|p| p.role.is_target() && p.dead == 0) {
        // The lever comes down as the virus goes.
        let r = Pose::stand(p.p, 0., V(-0.6, 0.8));
        let arm = r.of(Pose::at(0.5, 0., 1.2).pitch(-1.25 + 2.2 * done));
        for y in [-0.22, 0.22] {
            slab(m, &arm, [0.5, y, 0.], [1.1, 0.08, 0.12], GOLD);
        }
        rod(
            m,
            &arm,
            [1.05, -0.4, 0.],
            [1.05, 0.4, 0.],
            0.13,
            0.13,
            RED,
            8,
        );
        // A big progress bar for the whole squad, turned to the camera.
        let bar = Pose::stand(p.p, 4.5, V(-0.6, 0.8));
        slab(m, &bar, [0., 0., 0.], [0.2, 6.2, 0.8], INK);
        m.glow(|m| {
            // Its left is the viewer's right.
            let full = 5.9 * done;
            slab(
                m,
                &bar,
                [0.08, 2.95 - full / 2., 0.],
                [0.12, full.max(0.02), 0.56],
                GOO,
            );
            slab(
                m,
                &bar,
                [0.06, -full / 2., 0.],
                [0.1, 5.9 - full, 0.56],
                0x8c1450,
            );
        });
    }
    // The saucer flies over the circles in the order they go off.
    let place = |b: &Shot| (b.end, b.time as f32 - b.after as f32);
    let beam = s.shots.iter().filter(|b| b.style == SAUCER).map(place);
    let next = beam
        .clone()
        .filter(|b| b.1 > 0.)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let last = beam
        .filter(|b| b.1 <= 0.)
        .max_by(|a, b| a.1.total_cmp(&b.1));
    let at = match (last, next) {
        (Some(a), Some(b)) => Some(a.0 + (b.0 - a.0) * (-a.1 / (b.1 - a.1).max(0.1))),
        (a, b) => b.or(a).map(|b| b.0),
    };
    if let Some(at) = at {
        let high = 8.5 + 0.2 * (t * 3.).sin();
        let r = Pose::stand(at, high, V(1., 0.).rot(t * 1.4));
        lathe(
            m,
            &r,
            [0.; 3],
            &[
                (0.5, -0.4),
                (1.5, -0.25),
                (2.7, 0.1),
                (2.7, 0.24),
                (1.3, 0.62),
                (1.1, 0.64),
            ],
            0xb8c4cc,
            24,
        );
        m.glow(|m| {
            lathe(
                m,
                &r,
                [0.; 3],
                &[(1.1, 0.62), (0.85, 1.1), (0.4, 1.4), (0., 1.45)],
                0x40d8d0,
                14,
            );
            for i in 0..10 {
                let (y, x) = (i as f32 * TAU / 10.).sin_cos();
                let c = if i % 2 == 0 { 0xff50c0 } else { GOO };
                ball(m, &r, [2.7 * x, 2.7 * y, 0.17], [0.16; 3], c, 5);
            }
            // Thin rays, so that whoever is inside stays in sight.
            for i in 0..14 {
                let (y, x) = (i as f32 * TAU / 14. + t).sin_cos();
                rod(
                    m,
                    &r,
                    [0.5 * x, 0.5 * y, -0.4],
                    [2.4 * x, 2.4 * y, 0.1 - high],
                    0.03,
                    0.05,
                    GOO,
                    3,
                );
            }
        });
        for i in 0..6 {
            let u = (t * 1.5 + i as f32 / 6.).fract();
            m.ring(at, u * (high - 0.6), 0.5 + 1.9 * (1. - u), 0.07, GOO, 24);
        }
        particle(puffs, at, 0.6, 2.2, 0.5, SPARK);
    }
}
fn missile(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, at: V, h: f32, t: f32) {
    if b.style == GOOSE {
        // Wings back, beak first.
        let way = (b.end - b.p).unit();
        let r = Pose::stand(at, h, way).pitch(0.3).grow(2.);
        ball(m, &r, [0., 0., 0.], [0.5, 0.26, 0.26], 0xa89c88, 8);
        ball(m, &r, [-0.3, 0., 0.02], [0.3, 0.2, 0.2], 0xf0ece0, 6);
        rod(
            m,
            &r,
            [0.35, 0., 0.05],
            [0.95, 0., 0.16],
            0.12,
            0.09,
            0x4c545c,
            6,
        );
        ball(m, &r, [1.02, 0., 0.18], [0.16, 0.13, 0.13], 0x4c545c, 6);
        slab(m, &r, [1.04, 0., 0.1], [0.12, 0.24, 0.09], 0xf8f8f0);
        rod(
            m,
            &r,
            [1.12, 0., 0.16],
            [1.38, 0., 0.1],
            0.07,
            0.03,
            0xf08830,
            5,
        );
        let flap = (t * 16.).sin() * 0.45;
        for s in [-1., 1.] {
            let q = [
                [0.25, 0.15 * s, 0.1],
                [-0.3, 0.15 * s, 0.1],
                [-0.5, 1.3 * s, 0.2 + flap],
                [0., 1.2 * s, 0.25 + flap],
            ];
            m.quad(q.map(|v| r.point(v)), 0x84786c, 1.);
        }
        return;
    }
    // One of DJ Marx's records.
    m.drum(at, h, 0.09, 1., INK, 28);
    m.drum(at, h + 0.09, 0.02, 0.36, 0xd01028, 18);
    m.line(at, at + V(0.92, 0.).rot(t * 20.), h + 0.12, 0.06, 0xf3ead2);
    particle(puffs, at, h, 0.8, 0.4, SPARK);
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let way = (b.end - b.p).unit();
    let long = (b.end - b.p).len();
    let side = V(-way.1, way.0);
    let y = b.end_h + 0.08;
    let fade = (2. - u).clamp(0., 1.);
    match b.style {
        PLAN => {
            // Red tape on the ground, then the statistics shoot up.
            let n = (long / 2.6) as usize;
            for i in 0..n {
                let q = b.p + way * ((i as f32 + 0.5) * 2.6);
                if u < 1. {
                    let dash = 0.25 + 0.55 * u;
                    m.glow(|m| {
                        m.line(
                            q - side * (b.size * dash),
                            q + side * (b.size * dash),
                            y,
                            0.16,
                            0xb01c28,
                        );
                    });
                    continue;
                }
                let tall = [1.2, 2.4, 1.7, 3., 2.][(i * 3 + b.p.0.abs() as usize) % 5];
                let h = tall * fade * ((u - 1.) * 8.).min(1.);
                let k = if i % 2 == 0 { 0xb01c18 } else { 0xa86010 };
                m.glow(|m| m.oriented(pt(q, h / 2.), [1.5, h, b.size * 1.5], k, way));
            }
        }
        STAMP => {
            // It hangs overhead until the last moment.
            let drop = if u < 1. {
                13. * (1. - u * u * u)
            } else {
                (u - 1.5).max(0.) * 16.
            };
            stamp(
                m,
                &Pose::stand(b.end, b.end_h + drop, V(0.8, 0.6)),
                b.size * 0.8,
            );
            if u >= 1. {
                m.glow(|m| {
                    for a in [0.8, -0.8] {
                        let v = V(b.size * 0.8, 0.).rot(a + 0.64);
                        m.line(b.end - v, b.end + v, y, 0.5, 0xe02030);
                    }
                    m.ring(b.end, y, b.size, 0.3, 0xe02030, 36);
                });
                for i in 0..8 {
                    let q = b.end + V(b.size * (0.6 + u * 0.4), 0.).rot(i as f32 * 0.8);
                    particle(puffs, q, 0.4, 0.8, 0.6 * fade, 0.);
                }
            }
        }
        TONGUE => {
            if u < 1. {
                for i in 0..5 {
                    let q = b.p + way * (2. + (long - 2.) * ((i as f32 / 5. + u) % 1.));
                    m.glow(|m| {
                        for s in [-1., 1.] {
                            m.line(q, q - way * 0.9 + side * s, y, 0.16, 0xffa030);
                        }
                    });
                }
                return;
            }
            // Out in a flash, then slowly back into the slot.
            let out = if u < 1.2 {
                (u - 1.) * 5.
            } else {
                (2. - u) / 0.8
            };
            let n = (long / 0.9) as usize;
            for i in 0..n {
                let v = i as f32 / n as f32;
                if v > out {
                    break;
                }
                let q = b.p + way * (v * long);
                let h = 0.25
                    + 2.6 * (1. - v * 4.).max(0.)
                    + 0.25 * (i as f32 * 0.9 + t * 20.).sin().abs();
                card(m, &Pose::stand(q, h, way), 0.9, b.size * 1.7, i);
            }
        }
        SAUCER => {
            if u >= 1. {
                m.glow(|m| {
                    m.ring(b.end, y, b.size * (0.5 + 0.5 * fade), 0.14 * fade, GOO, 30);
                    m.ring(b.end, y, b.size * 0.5 * fade, 0.1 * fade, 0xd0ffe8, 20);
                });
            }
        }
        HONEY => {
            let k = 0xf0a020;
            if u < 1. {
                let h = 11. * (1. - u * u);
                ball(
                    m,
                    &Pose::stand(b.end, h, V(1., 0.)),
                    [0., 0., 0.8],
                    [0.7, 0.7, 0.9],
                    k,
                    10,
                );
                rod(
                    m,
                    &Pose::stand(b.end, h, V(1., 0.)),
                    [0., 0., 1.4],
                    [0., 0., 2.8],
                    0.4,
                    0.05,
                    k,
                    8,
                );
            } else {
                for i in 0..7 {
                    let q = b.end
                        + V(b.size * 0.55, 0.).rot(i as f32 * TAU / 6.)
                            * f32::from(u8::from(i > 0));
                    m.drum(
                        q,
                        y - 0.05,
                        0.1 + 0.05 * fade,
                        b.size * 0.42 * (0.4 + 0.6 * fade),
                        k,
                        14,
                    );
                }
            }
        }
        TRAIN => {
            if u < 1. {
                m.glow(|m| {
                    for s in [-0.8, 0.8] {
                        m.line(b.p + side * s, b.end + side * s, y, 0.14, 0xb0c0d0);
                    }
                });
            }
            // It is halfway across when the blow lands.
            let run = (u - 0.72) / 0.9;
            for i in 0..5 {
                let v = run * (long + 30.) - i as f32 * 6.4;
                if v < 0. || v > long {
                    continue;
                }
                let q = b.p + way * v;
                let r = Pose::stand(q, 0., way);
                slab(m, &r, [0., 0., 0.4], [5.8, 2.6, 0.6], INK);
                slab(
                    m,
                    &r,
                    [0., 0., 1.4],
                    [6., 3., 1.5],
                    if i == 0 { GOLD } else { 0xd8dce0 },
                );
                slab(m, &r, [0., 0., 0.95], [6.06, 3.06, 0.3], 0x2c58b0);
                slab(m, &r, [0., 0., 2.2], [5.6, 2.6, 0.16], 0x6c747c);
                m.glow(|m| {
                    slab(m, &r, [0., 0., 1.62], [5., 3.08, 0.5], 0xffe0a0);
                    if i == 0 {
                        slab(m, &r, [3., 0., 1.6], [0.1, 2.3, 0.5], 0xfff8d8);
                    }
                });
                particle(puffs, q - way * 3., 0.5, 1.4, 0.4, 0.);
            }
        }
        SNIPPY => {
            for i in 0..(long / 3.) as usize {
                // Hoof prints appear ahead of the horse.
                let v = i as f32 * 3. / long;
                if v < u * 1.3 {
                    let s = if i % 2 == 0 { 0.4 } else { -0.4 };
                    m.ring(
                        b.p + way * (v * long) + side * s,
                        y,
                        0.3,
                        0.1 * fade.max(0.3),
                        GHOST,
                        10,
                    );
                }
            }
            let v = (u - 0.6) / 0.9;
            if (0. ..1.).contains(&v) {
                snippy(m, puffs, b.p + way * (v * long), way, t);
            }
        }
        _ => {}
    }
}
/// A horse's bones, still galloping since 1967.
fn snippy(m: &mut Mesh, puffs: &mut Mesh, q: V, way: V, t: f32) {
    let gallop = (t * 16.).sin();
    let r = Pose::stand(q, 0.35 + 0.3 * gallop.abs(), way)
        .pitch(0.1 * gallop)
        .grow(1.35);
    m.glow(|m| {
        let mut bone = |a: Pt, b: Pt, w: f32| {
            rod(m, &r, a, b, w, w * 0.8, GHOST, 5);
        };
        let spine = [
            [-1.1, 0., 1.75],
            [-0.5, 0., 1.8],
            [0.2, 0., 1.7],
            [0.8, 0., 1.85],
            [1.3, 0., 2.5],
            [1.6, 0., 2.9],
        ];
        for w in spine.windows(2) {
            bone(w[0], w[1], 0.11);
        }
        for i in 0..6 {
            let x = -0.45 + i as f32 * 0.22;
            for s in [-1., 1.] {
                bone([x, 0., 1.75], [x + 0.05, 0.38 * s, 1.35], 0.05);
                bone([x + 0.05, 0.38 * s, 1.35], [x + 0.1, 0.08 * s, 0.95], 0.045);
            }
        }
        for (x, f) in [(0.8, 1.), (-1.05, -1.)] {
            for s in [-1., 1.] {
                let a = gallop * f + 0.3 * s;
                let knee = [x + 0.45 * a + 0.1, 0.22 * s, 1.05];
                bone([x, 0.2 * s, 1.7], knee, 0.09);
                bone(knee, [knee[0] + 0.5 * a - 0.15, 0.22 * s, 0.35], 0.07);
                bone(
                    [knee[0] + 0.5 * a - 0.15, 0.22 * s, 0.35],
                    [knee[0] + 0.6 * a, 0.22 * s, 0.1],
                    0.1,
                );
            }
        }
        // Skull, jaw and tail.
        bone([1.5, 0., 2.95], [2.35, 0., 2.55], 0.2);
        bone([1.6, 0., 2.6], [2.2, 0., 2.32], 0.09);
        bone([-1.1, 0., 1.75], [-1.7, 0.2 * gallop, 1.9], 0.07);
        bone([-1.7, 0.2 * gallop, 1.9], [-2.2, 0.4 * gallop, 1.4], 0.05);
        for s in [-1., 1.] {
            bone([1.5, 0.12 * s, 3.05], [1.4, 0.18 * s, 3.4], 0.06);
        }
    });
    for s in [-1., 1.] {
        ball(m, &r, [1.78, 0.17 * s, 2.86], [0.1; 3], INK, 6);
    }
    for i in 0..9 {
        let f = i as f32;
        let q = q - way * (f * 0.55 - 1.4);
        particle(
            puffs,
            q,
            3.4 - f * 0.18 + 0.2 * (t * 9. + f).sin(),
            0.5,
            0.4 - f * 0.04,
            0.,
        );
    }
}
