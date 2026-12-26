use super::super::comrade::fist;
use super::super::models::Pose;
use super::meow_wolf::{ball, pieces, tube};
use super::*;
use std::f32::consts::{PI, TAU};
pub(super) const SHOW: Show = Show {
    tint: |_| 0x2f9fc4,
    figure,
    blow,
    warn: 0xff3021,
    ..PLAIN
};
// Styles, shared with the script in `server/src/game/stages/confluence.rs`.
const WAVE: u32 = 1;
const GEYSER: u32 = 2;
const BURROW: u32 = 3;
const KAYAKS: u32 = 4;
const SLAM: u32 = 5;
const RAISE: f32 = 28.;
const DIG: f32 = 18.;

const RED: u32 = 0xe2341d;
const DEEP_RED: u32 = 0xa81f14;
const TIP: u32 = 0xffc58a;
const VEST: u32 = 0xc6f21a;
const TAPE: u32 = 0xf2f5f0;
const ORANGE: u32 = 0xff7a1a;
const GOLDEN: u32 = 0xffc320;
const WHITE: u32 = 0xfdf8ee;
const INK: u32 = 0x17141c;
const FOAM: u32 = 0xf6fbfa;
const RIVER: u32 = 0x1f93c4;
const LIGHT_RIVER: u32 = 0x62c9e6;
const GHOST: u32 = 0x9ff0dc;
const PALE: u32 = 0xe4fff6;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => czar(m, puffs, p, act),
        Role::Minion(_) => deputy(m, p, act),
        Role::Elite(_) => prospector(m, puffs, p, act),
        Role::Target(_) => safe(m, puffs, p, act),
        _ => return false,
    }
    true
}
/// What a crawdad is doing, all from 0 to 1 but the time.
#[derive(Default)]
struct Pinch {
    t: f32,
    white: bool,
    walk: bool,
    raise: f32,
    slam: f32,
    /// Conducting the river.
    call: f32,
    fall: f32,
}
/// Everything the boss and his deputies share: legs, tail, shell, vest, eyes and claws.
fn crawdad(m: &mut Mesh, root: &Pose, a: &Pinch) {
    let t = a.t;
    let paint = |k: u32| if a.white { 0xffffff } else { k };
    let up = 1. - a.fall;
    // Four walking legs on each side.
    for s in [-1., 1.] {
        for i in 0..4 {
            let x = 0.55 - i as f32 * 0.55;
            let step = t * 11. + i as f32 * 1.6 + s;
            let (go, lift) = if a.walk {
                (0.34 * step.sin(), 0.35 * step.cos().max(0.))
            } else {
                (0.04 * (t * 2. + i as f32).sin(), 0.)
            };
            let knee = [x * 1.5 + go * 0.5, s * 1.75, 1.75 * up + 0.3 + lift];
            let foot = [x * 2.1 + go, s * 2.65, 0.05 + lift];
            tube(
                m,
                root,
                [x, s * 0.6, 1.15 * up + 0.3],
                knee,
                (0.24, 0.19),
                paint(DEEP_RED),
            );
            tube(m, root, knee, foot, (0.19, 0.05), paint(RED));
        }
    }
    // The tail: overlapping plates and a wide fan that slaps the ground.
    let flap = 0.12 * (t * 2.6).sin();
    for i in 0..6 {
        let u = i as f32 / 5.;
        let at = [-1. - 2.5 * u, 0., (1.25 - 0.75 * u) * up + 0.25 + flap * u];
        let r = 0.98 - 0.4 * u;
        ball(
            m,
            root,
            at,
            [0.42, r, r * 0.72],
            paint(if i % 2 == 0 { RED } else { DEEP_RED }),
        );
    }
    let end = root.of(Pose::at(-3.7, 0., 0.45 * up + 0.2 + flap));
    for i in -2..=2 {
        let q = end.yaw(PI + i as f32 * 0.5).pitch(-0.12);
        slab(
            m,
            &q,
            [0.65, 0., 0.],
            [1.3, 0.66, 0.14],
            paint(if i % 2 == 0 { RED } else { DEEP_RED }),
        );
        slab(m, &q, [1.32, 0., 0.], [0.2, 0.66, 0.15], paint(TIP));
    }
    // The chest rears up like a centaur, inside a vest from the water bureau.
    let lean = a.raise * -0.18 + a.slam * 0.35 + a.fall * 0.9;
    let chest = root
        .of(Pose::at(-0.35, 0., 1.35 * up + 0.3))
        .pitch(0.22 + lean);
    ball(m, &chest, [0., 0., 0.], [1.15, 1.05, 0.85], paint(RED));
    ball(m, &chest, [0., 0., 0.95], [0.92, 1.08, 1.25], paint(VEST));
    for y in [-0.62, 0.62] {
        for x in [-1., 1.] {
            tube(
                m,
                &chest,
                [x * 0.86, y, 0.4],
                [x * 0.66, y * 0.95, 1.75],
                (0.13, 0.13),
                paint(TAPE),
            );
        }
    }
    // The reflective belt, and the badge on both sides.
    for i in 0..14 {
        let ring = |i: usize, z: f32| {
            let (s, c) = (i as f32 * TAU / 14.).sin_cos();
            chest.point([c * 0.97, s * 1.13, z])
        };
        for (z, h, k) in [(0.5, 0.3, ORANGE), (0.58, 0.14, TAPE)] {
            let out = if k == TAPE { 0.01 } else { 0. };
            let lift = |mut p: Pt| {
                p[1] += out;
                p
            };
            m.quad(
                [
                    ring(i, z),
                    ring(i + 1, z),
                    ring(i + 1, z + h),
                    ring(i, z + h),
                ]
                .map(lift),
                paint(k),
                1.,
            );
        }
    }
    slab(m, &chest, [-0.88, 0., 1.3], [0.12, 0.95, 0.95], paint(INK));
    fist(m, &chest, -0.96, 1.3, 0.85, 0xff3b2a);
    // Head with a long snout, and eyes on stalks.
    let head = chest.of(Pose::at(0.3, 0., 2.2)).pitch(-0.22 - lean * 0.6);
    ball(m, &head, [0.1, 0., 0.], [0.95, 0.86, 0.66], paint(RED));
    tube(
        m,
        &head,
        [0.7, 0., 0.12],
        [1.55, 0., 0.32],
        (0.34, 0.05),
        paint(DEEP_RED),
    );
    for s in [-1., 1.] {
        let eye = [0.62, s * 0.78, 0.86];
        tube(
            m,
            &head,
            [0.4, s * 0.5, 0.3],
            eye,
            (0.17, 0.15),
            paint(DEEP_RED),
        );
        ball(m, &head, eye, [0.46, 0.44, 0.46], paint(WHITE));
        ball(m, &head, [0.98, s * 0.74, 0.98], [0.16, 0.2, 0.24], INK);
        // An eyelid that has seen too many permits.
        let lid = head.of(Pose::at(0.46, s * 0.79, 1.16)).roll(s * -0.35);
        oval(m, &lid, [0., 0., 0.], [0.62, 0.84, 0.2], paint(DEEP_RED));
        // Feelers sweep back over the shell.
        let wave = 0.3 * (t * 2.3 + s).sin();
        let mid = [1.5, s * 1.3, 1.3 + wave * 0.4];
        tube(
            m,
            &head,
            [0.9, s * 0.35, 0.1],
            mid,
            (0.09, 0.06),
            paint(ORANGE),
        );
        tube(
            m,
            &head,
            mid,
            [0.3 + wave, s * 2.5, 2.2 + wave],
            (0.06, 0.02),
            paint(ORANGE),
        );
    }
    for s in [-1., 1.] {
        claw(m, &chest, s, a);
    }
}
fn claw(m: &mut Mesh, chest: &Pose, s: f32, a: &Pinch) {
    let paint = |k: u32| if a.white { 0xffffff } else { k };
    let sway = 0.12 * (a.t * 2.2 + s).sin() + a.call * 0.35 * (a.t * 7. + s * 1.6).sin();
    let mix = |rest: f32, up: f32, down: f32| {
        let r = rest + (up - rest) * a.raise.max(a.call);
        r + (down - r) * a.slam
    };
    let elbow = [
        mix(0.7, 0.2, 1.2),
        s * mix(2., 1.9, 1.5),
        mix(0.9, 2.2, 0.9),
    ];
    let wrist = [
        mix(1.6, 0.3, 2.6),
        s * mix(2.5, 2.6, 2.),
        mix(1.7, 3.5, -0.4) + sway,
    ];
    tube(
        m,
        chest,
        [0.2, s * 0.95, 1.5],
        elbow,
        (0.46, 0.38),
        paint(VEST),
    );
    let cuff = [0, 1, 2].map(|i| elbow[i] * 0.86 + [0.2, s * 0.95, 1.5][i] * 0.14);
    tube(m, chest, cuff, elbow, (0.44, 0.44), paint(TAPE));
    tube(m, chest, elbow, wrist, (0.3, 0.36), paint(RED));
    let snap = 0.24 + 0.2 * (a.t * 3. + s).sin().abs() + 0.3 * a.raise - 0.3 * a.slam;
    // Points forward at rest, straight up when raised, into the ground in a slam.
    let hand = chest
        .of(Pose::at(wrist[0], wrist[1], wrist[2]))
        .yaw(s * -0.18)
        .pitch(mix(-0.75, -1.45, 0.75));
    ball(m, &hand, [0.55, 0., 0.], [0.95, 0.78, 0.5], paint(RED));
    for (side, wide) in [(1., 0.42), (-1., 0.32)] {
        let q = hand.of(Pose::at(1.05, side * 0.42, 0.)).yaw(side * snap);
        let mid = [0.85, side * 0.22, 0.];
        let tip = [1.75, side * -0.16, 0.];
        tube(m, &q, [0., 0., 0.], mid, (wide, wide * 0.9), paint(RED));
        tube(m, &q, mid, tip, (wide * 0.9, 0.07), paint(TIP));
    }
}
/// How far something has tipped over since it fell.
fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    ((RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32 / 0.7).min(1.)
}
/// Gold points and three jewels, on a band as wide as `r`.
fn crown(m: &mut Mesh, p: &Pose, r: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let n = 16;
    let at = |i: usize, r: f32, z: f32| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        p.point([c * r, s * r, z])
    };
    for i in 0..n {
        let j = i + 1;
        m.quad(
            [
                at(i, r, 0.),
                at(j, r, 0.),
                at(j, r * 1.08, r * 0.62),
                at(i, r * 1.08, r * 0.62),
            ],
            paint(GOLDEN),
            1.,
        );
        m.quad(
            [
                at(i, r * 1.1, 0.),
                at(j, r * 1.1, 0.),
                at(j, r * 1.1, r * 0.2),
                at(i, r * 1.1, r * 0.2),
            ],
            paint(WHITE),
            1.,
        );
        m.tri(
            at(i, r, r * 0.35),
            at(j, r, r * 0.35),
            p.point([0., 0., r * 0.35]),
            paint(0xc3203c),
            1.,
        );
    }
    for i in 0..8 {
        let (s, c) = (i as f32 * TAU / 8.).sin_cos();
        let foot = |k: f32, z: f32| [c * r * k, s * r * k, r * z];
        tube(
            m,
            p,
            foot(1.04, 0.55),
            foot(1.2, 1.3),
            (r * 0.36, 0.03),
            paint(GOLDEN),
        );
        let gem = [0xff2f55, 0x23c8ff, 0x3be06a][i % 3];
        m.glow(|m| ball(m, p, foot(1.22, 1.36), [r * 0.15; 3], gem));
    }
}
fn czar(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let fall = fallen(p);
    let angry = p.hp < p.full() / 2 && p.dead == 0;
    let deep = (p.speed as f32 / DIG).clamp(0., 1.);
    let raise = if p.load > 0 {
        // Up early, then a long threat.
        ((RAISE - p.load as f32) / 9.).clamp(0., 1.)
    } else {
        0.
    };
    let pinch = Pinch {
        t: if angry { t * 1.4 } else { t },
        white: act.hurt > 0.3,
        walk: p.moving || p.speed > 0,
        raise,
        slam: (p.rapid as f32 / 5.).clamp(0., 1.),
        call: if p.sprinting && p.dead == 0 { 1. } else { 0. },
        fall,
    };
    let root = Pose::stand(p.p, p.height - deep * 5.5, p.dir)
        .yaw(deep * 4.)
        .roll(fall * 0.5);
    crawdad(m, &root, &pinch);
    // The regalia follow the head, so the same turns are made again.
    let lean = raise * -0.18 + pinch.slam * 0.35 + fall * 0.9;
    let head = root
        .of(Pose::at(-0.35, 0., 1.35 * (1. - fall) + 0.3))
        .pitch(0.22 + lean)
        .of(Pose::at(0.3, 0., 2.2))
        .pitch(-0.22 - lean * 0.6);
    let bob = 0.04 * (t * 5.).sin();
    crown(
        m,
        &head.of(Pose::at(-0.15, 0., 0.56 + bob)).pitch(-0.1),
        0.74,
        pinch.white,
    );
    let c = |k| if pinch.white { 0xffffff } else { k };
    for side in [-1., 1.] {
        let shoulder = head.of(Pose::at(-0.45, side * 0.82, -0.74).roll(side * -0.48));
        for i in 0..3 {
            let f = i as f32;
            let plate = shoulder.of(Pose::at(0., side * 0.235 * f, -0.124 * f));
            oval(
                m,
                &plate,
                [0.; 3],
                [1.27 - 0.19 * f, 0.719, 0.456],
                c([0x993018, 0x692423, 0x48171c][i]),
            );
            cast(
                m,
                &plate,
                Model::BILLET,
                [0.27, 0., 0.195],
                [0.109; 3],
                c(0xf1b452),
            );
        }
        let brow = head.of(Pose::at(0.718, side * 0.81, 1.192).roll(side * 0.321));
        oval(m, &brow, [0.; 3], [0.71, 0.95, 0.234], c(0x791e17));
        for i in 0..5 {
            let f = i as f32;
            let jaw = head.of(Pose::at(0.857, side * (0.153 + 0.102 * f), -0.28)
                .roll(0.53 * side)
                .pitch(-0.36));
            tailor(
                m,
                &jaw,
                [0.; 3],
                [0.176, 0.153, 0.671 - 0.058 * f],
                c(0xe2b981),
            );
        }
    }
    // A moustache fit for a czar.
    for s in [-1., 1.] {
        let hair = [
            [1.15, s * 0.05, -0.1],
            [1.2, s * 0.6, -0.32],
            [1.1, s * 1.1, -0.2],
            [1.05, s * 1.3, 0.16],
        ];
        for (w, r) in hair
            .windows(2)
            .zip([(0.2, 0.24), (0.24, 0.15), (0.15, 0.04)])
        {
            tube(
                m,
                &head,
                w[0],
                w[1],
                r,
                if pinch.white { 0xffffff } else { WHITE },
            );
        }
    }
    if angry {
        for i in 0..5 {
            let u = (t * 1.3 + i as f32 * 0.2).fract();
            let q = p.p + V(0.5, 0.).rot(i as f32 * 2.4);
            particle(puffs, q, 5.4 + u * 2.2, 0.5 + u * 0.5, 0.5 * (1. - u), 0.);
        }
    }
    if deep > 0. {
        spray(m, p.p, 2.8, deep, t);
    }
}
/// Water and mud thrown up around a hole.
fn spray(m: &mut Mesh, at: V, r: f32, k: f32, t: f32) {
    for i in 0..22 {
        let d = V(1., 0.).rot(i as f32 * 2.4);
        let u = (t * 2.2 + i as f32 * 0.29).fract();
        let c = [FOAM, LIGHT_RIVER, 0x8a5a36][i % 3];
        let s = 0.42 * k * (1.2 - u);
        m.oriented(
            pt(at + d * (r * (0.6 + 0.6 * u)), 0.2 + 7. * u * (1. - u) * k),
            [s; 3],
            c,
            d,
        );
    }
}
/// Small, eager and in the same vest. A hard hat is as close as they get to a crown.
fn deputy(m: &mut Mesh, p: &Player, act: &Act) {
    let fall = fallen(p);
    let t = act.t + p.id as f32 * 0.7;
    let near = 0.5 + 0.5 * (t * 4.).sin();
    let pinch = Pinch {
        t,
        white: act.hurt > 0.3,
        walk: p.dead == 0,
        raise: near * (1. - fall),
        fall,
        ..Pinch::default()
    };
    let root = Pose::stand(p.p, p.height, p.dir).roll(fall * 2.6).grow(0.4);
    crawdad(m, &root, &pinch);
    let hat = root.of(Pose::at(0.1 + 0.7 * fall, 0., 4.35 - 1.5 * fall));
    let paint = |k: u32| if pinch.white { 0xffffff } else { k };
    let helmet = [0xb15a22, 0xcd902c, 0x953022][p.id as usize % 3];
    for side in [-1., 1.] {
        let clip = hat.of(Pose::at(0., side * 0.641, 0.082).roll(-side * 1.57));
        cast(
            m,
            &clip,
            Model::BILLET,
            [0.; 3],
            [0.438, 0.446, 0.136],
            paint(0x31242b),
        );
        for i in 0..4 {
            let f = i as f32;
            let rim = hat.of(Pose::at(-0.413 + 0.263 * f, side * 0.355, 0.406).roll(-side * 0.53));
            tailor(m, &rim, [0.; 3], [0.133, 0.262, 0.16], paint(0x773d27));
        }
    }
    let lamp = hat.of(Pose::at(0.648, 0., 0.226).pitch(1.57));
    cast(
        m,
        &lamp,
        Model::BILLET,
        [0.; 3],
        [0.552, 0.551, 0.31],
        paint(0x45302d),
    );
    m.glow(|m| {
        oval(
            m,
            &lamp,
            [0., 0., 0.16],
            [0.35, 0.35, 0.098],
            paint(0xffb540),
        )
    });
    ball(m, &hat, [0., 0., 0.], [0.72, 0.68, 0.6], paint(helmet));
    slab(m, &hat, [0.15, 0., -0.05], [1.8, 1.5, 0.12], paint(helmet));
    slab(m, &hat, [0., 0., 0.42], [1.2, 0.2, 0.4], paint(WHITE));
}
/// Still looking for the safe. The river took it, and later it took him.
fn prospector(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let fall = fallen(p);
    if fall >= 1. {
        return;
    }
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    // Ghosts do not fall over. They thin out and rise.
    let root = Pose::stand(p.p, p.height + 0.15 * (t * 2.6).sin() + fall * 3., p.dir)
        .pitch(-0.2)
        .grow(1.85 * (1. - fall));
    m.glow(|m| {
        // A tail instead of legs.
        let spot = |u: f32| {
            let v = 1. - u;
            [
                -0.95 * v * v,
                0.3 * (t * 4. - u * 4.).sin() * v,
                0.05 + 0.85 * u,
            ]
        };
        for i in 0..5 {
            let (a, b) = (i as f32 / 5., (i + 1) as f32 / 5.);
            tube(
                m,
                &root,
                spot(a),
                spot(b),
                (0.04 + 0.36 * a, 0.04 + 0.36 * b),
                paint(0x4fc4ac),
            );
        }
        ball(
            m,
            &root,
            [0., 0., 1.02],
            [0.34, 0.44, 0.38],
            paint(0x4fc4ac),
        );
    });
    for y in [-0.2, 0.2] {
        slab(m, &root, [0., y, 1.06], [0.72, 0.09, 0.66], paint(0x7a4a2a));
    }
    // Face, a beard down to the belt and a hat the flood ruined.
    ball(m, &root, [0.08, 0., 1.6], [0.28, 0.28, 0.3], paint(GHOST));
    for (z, w, x) in [
        (1.44, 0.56, 0.3),
        (1.25, 0.5, 0.38),
        (1.05, 0.36, 0.42),
        (0.88, 0.2, 0.43),
    ] {
        let wag = 0.03 * (t * 5. + z * 9.).sin();
        slab(m, &root, [x, wag, z], [0.2, w, 0.22], paint(PALE));
    }
    ball(
        m,
        &root,
        [0.38, 0., 1.6],
        [0.1, 0.08, 0.09],
        paint(0x4fc4ac),
    );
    for y in [-0.13, 0.13] {
        ball(m, &root, [0.32, y, 1.7], [0.07, 0.09, 0.1], INK);
        m.glow(|m| ball(m, &root, [0.38, y, 1.7], [0.04, 0.05, 0.06], 0xfff27a));
    }
    // The brim is turned up in front, so the face shows from above.
    let hat = root.of(Pose::at(-0.08, 0., 1.86)).pitch(-0.45);
    ball(m, &hat, [-0.04, 0., 0.], [0.5, 0.56, 0.05], paint(0x9a6636));
    ball(
        m,
        &hat,
        [-0.06, 0., 0.14],
        [0.27, 0.29, 0.3],
        paint(0x744822),
    );
    tube(
        m,
        &hat,
        [-0.06, 0., 0.03],
        [-0.06, 0., 0.12],
        (0.31, 0.3),
        paint(INK),
    );
    for side in [-1., 1.] {
        let suspender = root.of(Pose::at(0.348, side * 0.21, 1.081).roll(side * 0.145));
        slab(
            m,
            &suspender,
            [0.; 3],
            [0.052, 0.093, 0.53],
            paint(0x452322),
        );
        slab(
            m,
            &suspender,
            [0.036, 0., -0.067],
            [0.026, 0.11, 0.095],
            paint(0xf0ac49),
        );
        for i in 0..3 {
            let tuft =
                root.of(Pose::at(0.27, side * (0.061 + i as f32 * 0.064), 1.352).pitch(-0.253));
            tailor(
                m,
                &tuft,
                [0.; 3],
                [0.168, 0.118, 0.475 - i as f32 * 0.042],
                paint(if i % 2 == 0 { 0x76513b } else { 0x432b26 }),
            );
        }
    }
    // The pickaxe goes up and down, the lantern swings.
    let chop = 0.5 + 0.5 * (t * 5.).sin();
    let hand = [0.42 + 0.15 * chop, -0.5, 1.5 - 0.3 * chop];
    tube(
        m,
        &root,
        [0., -0.34, 1.25],
        hand,
        (0.12, 0.09),
        paint(GHOST),
    );
    let pick = root
        .of(Pose::at(hand[0], hand[1], hand[2]))
        .pitch(-0.3 + 0.9 * chop);
    tube(
        m,
        &pick,
        [0., 0., -0.45],
        [0., 0., 0.85],
        (0.05, 0.05),
        paint(0x9a6636),
    );
    for s in [-1., 1.] {
        tube(
            m,
            &pick,
            [0., 0., 0.8],
            [s * 0.62, 0., 0.6],
            (0.1, 0.02),
            paint(0xb9c4cc),
        );
    }
    let low = [0.5, 0.55, 1.15];
    tube(m, &root, [0., 0.34, 1.25], low, (0.12, 0.09), paint(GHOST));
    let lamp = root
        .of(Pose::at(low[0], low[1], low[2]))
        .pitch(0.3 * (t * 3.).sin());
    slab(m, &lamp, [0., 0., -0.1], [0.24, 0.24, 0.05], INK);
    slab(m, &lamp, [0., 0., -0.5], [0.26, 0.26, 0.06], INK);
    m.glow(|m| slab(m, &lamp, [0., 0., -0.3], [0.2, 0.2, 0.34], 0xffb038));
    let glow = lamp.point([0., 0., -0.3]);
    particle(
        puffs,
        V(glow[0], glow[2]),
        glow[1],
        0.6,
        0.35 * (1. - fall),
        SPARK,
    );
    for i in 0..4 {
        let u = (t * 0.6 + i as f32 * 0.25).fract();
        particle(
            puffs,
            p.p - p.dir * (0.6 + u),
            0.5 + u * 0.6,
            0.6,
            0.2 * (1. - u) * (1. - fall),
            0.,
        );
    }
}
/// One of the pieces of the safe, washed up on a heap of river gravel.
fn safe(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let at = p.p;
    for i in 0..9 {
        let d = V(1., 0.).rot(i as f32 * 2.4);
        let s = 0.3 + 0.05 * (i % 4) as f32;
        m.oriented(
            pt(at + d * (0.5 + 0.09 * i as f32), 0.12),
            [s * 1.6, s, s * 1.3],
            [0x8f897e, 0xb5ac9c, 0x6f6a62][i % 3],
            d,
        );
    }
    const IRON: u32 = 0x2c4a46;
    const EDGE: u32 = 0x46716a;
    let q = Pose::stand(
        at,
        0.95 + 0.12 * (t * 2.2).sin(),
        V(-0.6, 0.8).rot(0.35 * (t * 0.9).sin()),
    )
    .pitch(-0.25);
    match p.id % 5 {
        0 => {
            // The door with its dial and wheel.
            slab(m, &q, [0., 0., 0.3], [0.22, 1.5, 1.7], IRON);
            slab(m, &q, [0.1, 0., 0.3], [0.1, 1.24, 1.44], EDGE);
            wheel(m, &q, [0.24, 0., 0.3], 0.42, t);
        }
        1 => {
            // The empty body.
            for y in [-0.75, 0.75] {
                slab(m, &q, [0., y, 0.3], [1.2, 0.16, 1.6], IRON);
            }
            for z in [-0.45, 1.05] {
                slab(m, &q, [0., 0., z], [1.2, 1.6, 0.16], EDGE);
            }
            slab(m, &q, [-0.55, 0., 0.3], [0.12, 1.5, 1.5], INK);
            slab(m, &q, [0., 0., 0.3], [1., 1.4, 0.08], GOLDEN);
        }
        2 => {
            // The city's first records, somehow dry.
            for (i, k) in [0x8e2320, 0x2c5a8a, 0x7a5a2a].into_iter().enumerate() {
                let z = -0.1 + i as f32 * 0.36;
                let b = q.of(Pose::at(0., 0., z)).yaw(i as f32 * 0.35 - 0.3);
                slab(m, &b, [0., 0., 0.], [1.05, 1.4, 0.3], k);
                slab(m, &b, [0.06, 0., 0.], [1.04, 1.32, 0.2], 0xf3ead2);
                slab(m, &b, [0., 0., 0.155], [0.5, 0.7, 0.02], GOLDEN);
            }
        }
        3 => {
            // A key as long as an arm.
            let k = q.roll(0.5);
            tube(m, &k, [0., 0., -0.6], [0., 0., 0.7], (0.12, 0.12), GOLDEN);
            for z in [-0.55, -0.25] {
                slab(m, &k, [0., 0.26, z], [0.16, 0.4, 0.16], GOLDEN);
            }
            for i in 0..8 {
                let a = |i: usize| {
                    let (s, c) = (i as f32 * TAU / 8.).sin_cos();
                    [0., s * 0.4, 1.05 + c * 0.4]
                };
                tube(m, &k, a(i), a(i + 1), (0.11, 0.11), GOLDEN);
            }
        }
        _ => wheel(m, &q, [0., 0., 0.4], 0.8, t),
    }
    // A beam of light that shows over walls.
    let pulse = 0.5 + 0.5 * (t * 3.).sin();
    m.ring(at, 0.09, COLLECT * (0.8 + 0.2 * pulse), 0.12, GOLDEN, 36);
    m.glow(|m| {
        for i in 0..3 {
            let u = (t * 0.5 + i as f32 / 3.).fract();
            let d = V(1., 0.).rot(t + i as f32 * 2.);
            m.oriented(
                pt(at, 2.7 + u * 2.),
                [0.5 * (1. - u), 0.1, 0.5 * (1. - u)],
                GOLDEN,
                d,
            );
        }
    });
    for i in 0..5 {
        particle(puffs, at, 3.6 + i as f32, 0.6, 0.3 - i as f32 * 0.05, SPARK);
    }
}
/// The handle of a safe, seen from the front.
fn wheel(m: &mut Mesh, p: &Pose, at: Pt, r: f32, t: f32) {
    let spot = |a: f32, r: f32| [at[0], at[1] + r * a.sin(), at[2] + r * a.cos()];
    for i in 0..10 {
        let a = i as f32 * TAU / 10.;
        tube(
            m,
            p,
            spot(a, r),
            spot(a + TAU / 10., r),
            (r * 0.15, r * 0.15),
            GOLDEN,
        );
    }
    for i in 0..3 {
        let a = t * 0.8 + i as f32 * TAU / 3.;
        tube(m, p, at, spot(a, r * 1.3), (r * 0.12, r * 0.12), GOLDEN);
    }
    ball(m, p, at, [r * 0.3; 3], 0xd9dfe2);
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match b.style {
        WAVE => pieces(b, |b| wave(m, puffs, b, u, t)),
        GEYSER => geyser(m, puffs, b, u, t),
        BURROW => burrow(m, b, u, t),
        KAYAKS => pieces(b, |b| kayaks(m, b, u, t)),
        SLAM if u >= 1. => {
            // Slabs of ground jump up around the claw.
            let k = ((u - 1.) * PI).sin();
            for i in 0..14 {
                let d = V(1., 0.).rot(i as f32 * TAU / 14. + b.end.0);
                let r = b.size * if i % 2 == 0 { 0.9 } else { 0.5 };
                let h = k * if i % 2 == 0 { 1. } else { 1.8 };
                m.oriented(
                    pt(b.end + d * r, h - 0.2),
                    [0.7, 0.5, 0.6],
                    [0xb79a6c, 0x7d6446][i / 2 % 2],
                    d.rot(u * 2.),
                );
                particle(puffs, b.end + d * r, 0.5 + h * 0.5, 0.9, 0.5 * (2. - u), 0.);
            }
        }
        _ => {}
    }
}
/// The edges of a lane that is drawn in pieces.
fn banks(m: &mut Mesh, b: &Shot, half: f32, u: f32) {
    let d = (b.end - b.p).unit();
    let side = V(-d.1, d.0);
    m.glow(|m| {
        for s in [-half, half] {
            m.line(b.p + side * s, b.end + side * s, 0.09, 0.13, 0xff3021);
            let s = s * u;
            m.line(b.p + side * s, b.end + side * s, 0.1, 0.09, 0xffcf30);
        }
    });
}
/// One row of the flood. The water stands up here as the row before it falls.
fn wave(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    const HALF: f32 = 3.05;
    let d = (b.end - b.p).unit();
    let go = V(-d.1, d.0);
    let len = (b.end - b.p).len();
    if u < 1. {
        banks(m, b, HALF, u);
    }
    // It swells late, breaks at the strike and is gone soon after.
    let (h, shift) = if u < 0.72 {
        (0., 0.)
    } else if u < 1. {
        let k = (u - 0.72) / 0.28;
        (3.4 * k * k, HALF * (k - 1.))
    } else {
        (3.4 * (2. - u).powf(1.4), HALF * 1.2 * (u - 1.))
    };
    let n = 6;
    if h < 0.1 {
        // Pebbles and bubbles dance before it comes.
        for i in 0..n {
            let q = b.p
                + d * (len * (i as f32 + 0.5) / n as f32)
                + go * (HALF * 0.8 * (i as f32 * 2.4).sin());
            let hop = (t * 9. + i as f32 * 1.7).sin().abs() * 0.5 * (0.4 + u);
            m.oriented(pt(q, 0.12 + hop), [0.28; 3], FOAM, d);
        }
        return;
    }
    let step = len / n as f32;
    for i in 0..n {
        let edge = |j: usize| {
            let q = b.p + d * (step * j as f32) + go * shift;
            let world = q.dot(d);
            (q, h * (0.86 + 0.14 * (world * 0.8 + t * 5.).sin()))
        };
        let ((a, ha), (c, hc)) = (edge(i), edge(i + 1));
        // From the back up to the lip, and down the hollow front.
        let shape = [
            (-2.6, 0.03),
            (-1.1, 0.62),
            (0.3, 1.),
            (1.5, 0.9),
            (0.9, 0.5),
            (1.2, 0.03),
        ];
        let tones = [RIVER, LIGHT_RIVER, FOAM, RIVER, 0x166f9c];
        for (w, k) in shape.windows(2).zip(tones) {
            let at = |q: V, h: f32, s: (f32, f32)| pt(q + go * s.0, h * s.1);
            m.quad(
                [
                    at(a, ha, w[0]),
                    at(c, hc, w[0]),
                    at(c, hc, w[1]),
                    at(a, ha, w[1]),
                ],
                k,
                1.,
            );
        }
        for j in 0..3 {
            let s = i as f32 + j as f32 / 3.;
            let q = b.p + d * (step * s) + go * (shift + 1.3 + 0.4 * (t * 8. + s * 3.).sin());
            let r = 0.42 + 0.16 * (s * 5.).sin();
            m.oriented(pt(q, h * 0.93), [r, r, r], FOAM, d.rot(s + t * 3.));
        }
        particle(puffs, a + go * 1.8, 0.6, 1.4, 0.35, 0.);
    }
}
fn geyser(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if u < 1. {
        for i in 0..7 {
            let q = b.end + V(b.size * (0.25 + 0.1 * i as f32), 0.).rot(i as f32 * 2.4);
            let grow = (t * 3. + i as f32 * 0.37).fract();
            let r = 0.36 * grow * (0.4 + u);
            m.oriented(
                pt(q, r * 0.6 + 0.04),
                [r * 1.6, r, r * 1.6],
                if i % 2 == 0 { FOAM } else { LIGHT_RIVER },
                V(1., 0.).rot(i as f32),
            );
        }
        return;
    }
    let k = ((2. - u) * 1.6).min(1.);
    let h = 4.8 * k * (0.75 + 0.25 * ((u - 1.) * 9.).min(1.));
    let p = Pose::stand(b.end, 0., V(1., 0.));
    tube(
        m,
        &p,
        [0., 0., 0.],
        [0., 0., h],
        (0.95 * k, 0.4 * k),
        LIGHT_RIVER,
    );
    tube(
        m,
        &p,
        [0., 0., 0.],
        [0., 0., h * 0.5],
        (1.25 * k, 0.75 * k),
        RIVER,
    );
    for i in 0..12 {
        let d = V(1., 0.).rot(i as f32 * 2.4 + t * 2.);
        let v = ((u - 1.) * 2. + i as f32 / 12.).fract();
        let s = 0.5 * k * (1.1 - v * 0.6);
        m.oriented(
            pt(b.end + d * (0.4 + v * 1.9), h * (1. - v * v)),
            [s; 3],
            FOAM,
            d,
        );
    }
    particle(puffs, b.end, h, 1.2, 0.3 * k, 0.);
    particle(puffs, b.end, 0.5, b.size, 0.5 * k, 0.);
}
/// Only the crown shows, going round and round under the feet of the squad.
fn burrow(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if u >= 1. {
        return spray(m, b.end, b.size * 0.8, 2. - u, t);
    }
    let r = b.size * 0.75 * (1. - u);
    let at = b.end + V(r, 0.).rot(t * 7.);
    crown(
        m,
        &Pose::stand(at, 0.15 + 0.12 * (t * 14.).sin(), V(1., 0.).rot(t * 7.)),
        0.62,
        false,
    );
    for i in 0..12 {
        // A trail of loose earth behind the crown.
        let q = b.end + V(r + 0.05 * i as f32, 0.).rot(t * 7. - 0.24 * (i + 1) as f32);
        let s = 0.75 - 0.045 * i as f32;
        m.oriented(
            pt(q, s * 0.3),
            [s, s * 0.8, s],
            [0x8a5a36, 0x6b4526][i % 2],
            V(1., 0.).rot(i as f32),
        );
    }
    spray(m, b.end, b.size * 0.5, 0.3 + 0.5 * u, t);
}
fn kayaks(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let d = (b.end - b.p).unit();
    let side = V(-d.1, d.0);
    let len = (b.end - b.p).len();
    if u < 1. {
        banks(m, b, 2.6, u);
    }
    if u < 0.55 {
        return;
    }
    // They shoot through this piece of the river around the strike.
    let run = (u - 0.55) / 1.45;
    for i in 0..3 {
        let along = len * ((run * 1.6 + i as f32 * 0.33).fract());
        let q = b.p + d * along + side * ((i as f32 - 1.) * 1.55);
        let k = [0xff7a1a, 0xffd21f, 0xe83e9c][i];
        let h = 0.45 + 0.16 * (t * 8. + i as f32 * 2.).sin();
        let p = Pose::stand(q, h, d);
        for s in [-1., 1.] {
            tube(m, &p, [0., 0., 0.], [s * 1.7, 0., 0.14], (0.42, 0.06), k);
        }
        ball(m, &p, [0., 0., 0.55], [0.24, 0.3, 0.36], 0xe2341d);
        ball(m, &p, [0., 0., 1.05], [0.2, 0.2, 0.22], 0xe0a883);
        ball(m, &p, [-0.02, 0., 1.18], [0.24, 0.24, 0.16], 0x2f7dff);
        let paddle = p
            .of(Pose::at(0.35, 0., 0.7))
            .roll(0.6 * (t * 12. + i as f32).sin());
        tube(m, &paddle, [0., -1., 0.], [0., 1., 0.], (0.05, 0.05), INK);
        for s in [-1., 1.] {
            slab(m, &paddle, [0., s * 1.1, 0.], [0.08, 0.42, 0.26], 0xffd21f);
            m.oriented(
                pt(q - d * 1.6 + side * (s * 0.4), 0.25),
                [0.6, 0.3, 0.3],
                FOAM,
                d,
            );
        }
    }
}
