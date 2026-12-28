use super::comrade::{fist, print};
use super::folk::{folder, lady};
use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{FRAC_PI_2, TAU};
pub(super) const SHOW: Show = Show {
    tint: |_| 0x6b4a34,
    helmet: |_| false,
    dress,
    figure,
    scene: |m, _, _, t| manholes(m, t),
    missile: |m, puffs, _, at, h, t| {
        let spin = Pose::stand(at, h, V(1., 0.).rot(t * 5.)).pitch(t * 7.);
        boot(m, &spin, 1.1, BOOT);
        particle(puffs, at, h, 0.8, 0.15, SPARK);
    },
    blow,
    ..PLAIN
};
const RED: u32 = 0xd3202b;
const BOOT: u32 = 0xffc814;
const STEEL: u32 = 0x8f9aa8;
const SLATE: u32 = 0x46586e;
const INK: u32 = 0x15171f;
const NEON: u32 = 0x18d8f0;
const PINK: u32 = 0xff2f8e;
const CASH: u32 = 0x58b368;
const SACK: u32 = 0xc9a468;
/// How far the vacuum reaches in `server/src/game/stages/colfax.rs`.
const PULL: f32 = 17.;
/// The same places as in the script, in the drawing grid.
const MANHOLES: [V; 12] = [
    V(-17.5, -6.8),
    V(0., -9.2),
    V(17.5, -6.8),
    V(-12., 2.6),
    V(12., 2.6),
    V(-20., 11.2),
    V(1., 10.8),
    V(20., 11.2),
    V(-44., -7.),
    V(44., -7.),
    V(-49., 4.8),
    V(49., 4.8),
];
const DOLLAR: [u16; 10] = [
    0b0000110000,
    0b0011111100,
    0b0110110110,
    0b0110110000,
    0b0011111000,
    0b0000111100,
    0b0000110110,
    0b0110110110,
    0b0011111100,
    0b0000110000,
];
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => robot(m, puffs, p, act),
        Role::Minion(_) => match breed(p.role, p.id).1 {
            "Expired Meter" => meter(m, p, act),
            "Fent Folder" => folder(m, p, act, false),
            "Fent Zombie" => folder(m, p, act, true),
            _ => lady(m, p, act),
        },
        Role::Target(_) => loot(m, puffs, p, act.t),
        _ => return false,
    }
    true
}
fn shine(m: &mut Mesh, p: &Pose, at: Pt, size: Pt, k: u32) {
    m.glow(|m| slab(m, p, at, size, k));
}
/// A disc that faces along x, `r` wide and `d` deep.
fn disc(m: &mut Mesh, p: &Pose, r: f32, d: f32, k: u32) {
    for i in 0..4 {
        let side = r * 2. * (TAU / 16.).tan();
        let turned = p.roll(i as f32 * TAU / 8.);
        slab(m, &turned, [0., 0., 0.], [d, side, r * 2.], k);
    }
}
/// A glowing hoop that faces along x.
fn hoop(m: &mut Mesh, p: &Pose, r: f32, w: f32, k: u32) {
    for i in 0..12 {
        let turned = p.roll(i as f32 * TAU / 12.);
        shine(m, &turned, [0., 0., r], [w, r * 0.56, w], k);
    }
}
/// A parking boot: the clamp that the city puts on a wheel.
fn boot(m: &mut Mesh, p: &Pose, size: f32, k: u32) {
    let p = p.grow(size);
    disc(m, &p, 0.46, 0.14, k);
    disc(m, &p.of(Pose::at(0.09, 0., 0.)), 0.2, 0.06, INK);
    for s in [-1., 1.] {
        slab(m, &p, [-0.2, s * 0.34, -0.25], [0.5, 0.17, 0.2], k);
        slab(m, &p, [-0.42, s * 0.34, -0.12], [0.12, 0.17, 0.4], k);
    }
    slab(m, &p, [-0.1, 0., 0.5], [0.4, 0.18, 0.14], k);
    slab(m, &p, [0.1, 0., 0.], [0.04, 0.8, 0.12], RED);
}
/// The rounded head of a parking meter, `w` wide, standing on its neck.
fn dome(m: &mut Mesh, p: &Pose, w: f32, k: u32) {
    slab(m, p, [0., 0., w * 0.42], [w * 0.62, w, w * 0.84], k);
    let round = p.of(Pose::at(0., 0., w * 0.84));
    for i in 0..4 {
        let turned = round.roll(i as f32 * TAU / 8.);
        slab(m, &turned, [0.; 3], [w * 0.62, w * 0.414, w * 0.999], k);
    }
}
/// Everything the city stopped paying for, bolted together.
fn robot(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let gone = if p.dead > 0 {
        1. - p.dead.min(RESPAWN) as f32 / RESPAWN as f32
    } else {
        0.
    };
    let alive = p.dead == 0;
    let angry = p.hp < p.full() / 2;
    let step = if p.moving && alive {
        (t * 5.).sin()
    } else {
        0.
    };
    let shake = if p.slot == 3 {
        0.05 * (t * 40.).sin()
    } else {
        0.
    };
    let mut root = Pose::stand(p.p, p.height, p.dir);
    if !alive {
        // Out of order: it rocks once, then goes over backwards.
        let u = (gone * 2.2).min(1.);
        root = root.of(Pose::at(0., 0., 0.5 * u).pitch(-1.5 * u * u));
    }
    // Legs of stacked meter poles, on two clamped wheels.
    for s in [-1., 1.] {
        let hip = root.of(Pose::at(0., s * 0.7, 2.1).pitch(-0.32 * step * s));
        let lift = (step * s).max(0.) * 0.25;
        for x in [-0.2, 0.2] {
            slab(m, &hip, [x, 0., -0.75], [0.2, 0.2, 1.5], paint(STEEL));
        }
        slab(m, &hip, [0., 0., -0.72], [0.62, 0.34, 0.2], paint(INK));
        let foot = hip.of(Pose::at(0.1, 0., -1.5 + lift).pitch(0.32 * step * s));
        slab(m, &foot, [0.1, 0., -0.28], [1.35, 0.78, 0.4], paint(BOOT));
        slab(m, &foot, [0.1, 0., -0.52], [1.45, 0.88, 0.12], INK);
        boot(
            m,
            &foot.of(Pose::at(0., s * 0.42, -0.1).yaw(s * FRAC_PI_2)),
            1.05,
            paint(BOOT),
        );
    }
    let body = root.of(Pose::at(shake, 0., 1.95 + 0.08 * step.abs()).roll(0.05 * step));
    cabinet(m, &body, p, t, angry, white);
    neck_up(m, puffs, &body, p, t, angry, white);
    limbs(m, &body, p.slot, t, white);
    signs(m, &body, p.dir, t, alive, white);
    if angry && alive {
        for i in 0..3 {
            let u = (t * 0.7 + i as f32 / 3.).fract();
            let back = p.p - p.dir * (0.9 + u);
            particle(puffs, back, 4.6 + 2. * u, 0.5 + u, 0.7 * (1. - u), 0.);
        }
    }
}
/// The vending machine: a window full of snacks, and a mouth where they drop.
fn cabinet(m: &mut Mesh, b: &Pose, p: &Player, t: f32, angry: bool, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    slab(m, b, [-0.12, 0., 1.4], [1.3, 2.5, 2.8], paint(RED));
    slab(m, b, [-0.12, 0., 2.84], [1.42, 2.62, 0.16], paint(0xf1ead8));
    slab(m, b, [-0.12, 0., 0.02], [1.42, 2.62, 0.18], paint(INK));
    for side in [-1., 1.] {
        let brace = b.of(Pose::at(0.362, side * 1.174, 1.396).yaw(0.79 * side));
        cast(
            m,
            &brace,
            Model::BILLET,
            [0.; 3],
            [0.141, 0.201, 2.78],
            paint(0x525960),
        );
        for i in 0..9 {
            oval(
                m,
                &brace,
                [0.073, 0., i as f32 * 0.298 - 1.19],
                [0.079; 3],
                paint(0xda9854),
            );
        }
    }
    // The demand of the hour, sprayed on both sides and the back.
    for s in [-1., 1.] {
        let side = b.of(Pose::at(-0.12, 0., 0.).yaw(s * FRAC_PI_2));
        fist(m, &side, 1.262, 1.5, 1., 0xffe9c8);
    }
    fist(m, b, -0.782, 1.5, 1.5, 0xffe9c8);
    // The door carries the window. Below half health it hangs open.
    let swing = if angry {
        1.9 + 0.12 * (t * 6.).sin()
    } else {
        0.
    };
    let door = b.of(Pose::at(0.54, 1.22, 0.).yaw(swing));
    slab(m, &door, [0.05, -1.22, 1.75], [0.14, 2.4, 2.05], paint(RED));
    slab(m, &door, [0.13, -0.82, 1.8], [0.05, 1.5, 1.8], INK);
    for row in 0..4 {
        for i in 0..4 {
            let k = [0xffb020, 0x35c46a, 0xff5a8a, 0x3c9cff, 0xf0e8d0][(row * 3 + i) % 5];
            let at = [0.17, -1.35 + 0.36 * i as f32, 1.12 + 0.44 * row as f32];
            shine(m, &door, at, [0.06, 0.22, 0.28], k);
        }
        let z = 0.94 + 0.44 * row as f32;
        slab(m, &door, [0.18, -0.82, z], [0.07, 1.46, 0.05], STEEL);
    }
    // Coin slot, keypad and a price that keeps going up.
    slab(
        m,
        &door,
        [0.14, -1.98, 1.8],
        [0.06, 0.62, 1.8],
        paint(0xe9e2d0),
    );
    shine(m, &door, [0.18, -1.98, 2.4], [0.04, 0.46, 0.24], 0xff3a20);
    slab(m, &door, [0.18, -1.98, 2.05], [0.05, 0.08, 0.26], INK);
    for i in 0..6 {
        let at = [
            0.18,
            -2.1 + 0.24 * (i % 2) as f32,
            1.1 + 0.24 * (i / 2) as f32,
        ];
        slab(m, &door, at, [0.05, 0.16, 0.15], SLATE);
    }
    if angry {
        // Where the money went.
        slab(m, b, [0.5, 0., 1.75], [0.1, 2.2, 1.9], INK);
        for i in 0..12 {
            let at = [
                0.58,
                -0.8 + 0.53 * (i % 4) as f32,
                1.12 + 0.52 * (i / 4) as f32,
            ];
            slab(m, b, at, [0.2, 0.44, 0.3], paint(CASH));
            slab(m, b, at, [0.23, 0.12, 0.32], 0xf4efdc);
        }
    }
    // The mouth. It opens to breathe in, and grins the rest of the time.
    let open = if p.slot == 3 {
        0.34
    } else {
        0.05 + 0.04 * (t * 3.).sin()
    };
    slab(m, b, [0.56, 0., 0.42], [0.1, 1.9, 0.62], INK);
    if p.slot == 3 {
        shine(m, b, [0.6, 0., 0.42], [0.06, 1.6, 0.4], NEON);
    }
    for i in 0..6 {
        let y = -0.75 + 0.3 * i as f32;
        slab(
            m,
            b,
            [0.64, y, 0.5 + open / 2.],
            [0.1, 0.22, 0.24],
            paint(0xf6f1e2),
        );
        slab(
            m,
            b,
            [0.64, y, 0.36 - open / 2.],
            [0.1, 0.22, 0.2],
            paint(0xf6f1e2),
        );
    }
}
/// A parking meter for a head, a neon eye, and a siren that somebody disarmed with a flower.
fn neck_up(m: &mut Mesh, puffs: &mut Mesh, b: &Pose, p: &Player, t: f32, angry: bool, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let alive = p.dead == 0;
    slab(m, b, [-0.1, 0., 3.05], [0.36, 0.36, 0.4], paint(STEEL));
    let tilt = if p.slot == 2 { 0.16 } else { -0.16 };
    let head = b.of(Pose::at(-0.05, 0., 3.2).pitch(tilt + 0.03 * (t * 2.).sin()));
    dome(m, &head, 1.5, paint(SLATE));
    slab(m, &head, [0., 0., 0.05], [1.05, 1.62, 0.14], paint(STEEL));
    let eye = head.of(Pose::at(0.49, 0., 1.02));
    disc(m, &eye, 0.62, 0.08, INK);
    disc(m, &head.of(Pose::at(-0.49, 0., 1.02)), 0.5, 0.06, INK);
    if alive {
        let k = if angry { 0xff2a1c } else { NEON };
        hoop(m, &eye.of(Pose::at(0.08, 0., 0.)), 0.48, 0.12, k);
        let wide = if p.slot == 2 { 0.34 } else { 0.22 };
        let look = eye.of(Pose::at(0.09, 0.1 * (t * 1.3).sin(), 0.));
        m.glow(|m| disc(m, &look, wide, 0.1, if p.slot == 2 { 0xffffff } else { k }));
        if p.slot == 2 {
            let q = V(eye.o[0], eye.o[2]) + p.dir * 0.4;
            particle(puffs, q, eye.o[1], 0.9, 0.15, SPARK);
        }
    }
    // The meter counts down in lashes of oxidized brass.
    for i in 0..16 {
        let tick = eye.roll(i as f32 * std::f32::consts::TAU / 16.);
        cast(
            m,
            &tick,
            Model::BILLET,
            [0.098, 0., 0.584],
            [0.137, 0.076, 0.17],
            paint(if i % 4 == 0 { 0xd3994b } else { 0x65513c }),
        );
    }
    for s in [-1., 1.] {
        let brow = eye.of(Pose::at(0.115, s * 0.308, 0.536).roll(0.39 * s));
        cast(
            m,
            &brow,
            Model::BILLET,
            [0.; 3],
            [0.244, 0.743, 0.164],
            paint(0x402328),
        );
    }
    // Time expired, front and back.
    for x in [0.5, -0.5] {
        slab(m, &head, [x, 0., 0.24], [0.06, 1.1, 0.26], paint(RED));
        slab(m, &head, [x * 1.08, 0., 0.24], [0.03, 0.8, 0.06], 0xffffff);
    }
    // The light bar.
    let top = head.of(Pose::at(0., 0., 2.02));
    slab(m, &top, [0., 0., 0.02], [0.5, 1.3, 0.12], paint(INK));
    let flip = (t * 5.).fract() < 0.5;
    for (s, k) in [(-1., 0xff2018), (1., 0x2060ff)] {
        let lit = alive && (s > 0.) == flip;
        let at = [0., s * 0.42, 0.22];
        if lit {
            shine(m, &top, at, [0.4, 0.44, 0.3], k);
        } else {
            slab(
                m,
                &top,
                at,
                [0.4, 0.44, 0.3],
                if s > 0. { 0x1c2a5c } else { 0x5c1a1c },
            );
        }
    }
    // One daisy, planted at a sit-in.
    let stem = top.of(Pose::at(0., 0., 0.1)
        .roll(0.12 * (t * 2.2).sin())
        .pitch(0.18));
    slab(m, &stem, [0., 0., 0.45], [0.08, 0.08, 0.9], 0x3f9a3c);
    slab(m, &stem, [0., 0.16, 0.4], [0.05, 0.3, 0.12], 0x3f9a3c);
    // It faces the sky and the squad at once.
    let bloom = stem.of(Pose::at(0.05, 0., 0.98).pitch(-0.8));
    for i in 0..8 {
        let petal = bloom.roll(i as f32 * TAU / 8.);
        slab(m, &petal, [0., 0., 0.34], [0.07, 0.2, 0.4], paint(0xffffff));
    }
    disc(m, &bloom, 0.2, 0.18, 0xffb800);
}
/// A boot launcher on the right, a vacuum hose on the left.
fn limbs(m: &mut Mesh, b: &Pose, pose: u8, t: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let idle = 0.1 * (t * 2.).sin();
    let (right, left) = match pose {
        1 => (-1.2 + 0.9 * (t * 6.).sin().max(0.), 0.7),
        2 => (0.1, 0.1),
        3 => (1., 0.15 + idle * 0.4),
        _ => (0.75 + idle, 0.75 - idle),
    };
    let out = if pose == 2 { 1. } else { 0.25 };
    let arm = b.of(Pose::at(0., -1.45, 2.3).yaw(-out).pitch(right));
    disc(m, &arm.yaw(FRAC_PI_2), 0.42, 0.4, paint(STEEL));
    slab(m, &arm, [0.7, 0., 0.], [1.1, 0.26, 0.26], paint(STEEL));
    disc(
        m,
        &arm.of(Pose::at(1.25, 0., 0.).yaw(FRAC_PI_2)),
        0.28,
        0.36,
        paint(INK),
    );
    slab(m, &arm, [1.6, 0., 0.], [0.6, 0.36, 0.36], paint(STEEL));
    boot(m, &arm.of(Pose::at(2.1, 0., 0.)), 1.5, paint(BOOT));
    // Corrugated hose with a brass horn at the end.
    let hose = b.of(Pose::at(0., 1.45, 2.3).yaw(out).pitch(left));
    disc(m, &hose.yaw(FRAC_PI_2), 0.42, 0.4, paint(STEEL));
    for i in 0..7 {
        let wave = 0.07 * (t * 7. - i as f32 * 1.1).sin();
        let r = if i % 2 == 0 { 0.25 } else { 0.19 };
        let ring = hose.of(Pose::at(0.3 + 0.2 * i as f32, 0., wave));
        disc(
            m,
            &ring,
            r,
            0.2,
            paint(if i % 2 == 0 { INK } else { SLATE }),
        );
    }
    for i in 0..4 {
        let ring = hose.of(Pose::at(1.7 + 0.16 * i as f32, 0., 0.));
        disc(m, &ring, 0.26 + 0.13 * i as f32, 0.17, paint(0xe08a1e));
    }
    let lip = hose.of(Pose::at(2.28, 0., 0.));
    disc(m, &lip, 0.52, 0.04, INK);
    if pose == 3 {
        hoop(m, &lip, 0.5, 0.12, NEON);
    }
}
/// Motel signs for shoulders, and a few meters growing out of the back.
fn signs(m: &mut Mesh, b: &Pose, dir: V, t: f32, alive: bool, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let left = V(-dir.1, dir.0);
    for (s, text, k) in [(-1., "MOTEL", PINK), (1., "OPEN", NEON)] {
        let board = b.of(Pose::at(-0.2, s * 1.95, 3.3).roll(s * -0.12));
        slab(m, &board, [0., 0., -0.45], [0.16, 0.16, 0.6], paint(STEEL));
        slab(m, &board, [0., 0., 0.2], [0.24, 1.5, 0.74], paint(INK));
        // The tube buzzes and drops out now and then.
        let on = alive && (t * 1.7 + s).sin() * (t * 23.).sin() > -0.86;
        if on {
            for z in [-0.17, 0.57] {
                shine(m, &board, [0., 0., z], [0.3, 1.56, 0.07], k);
            }
            for y in [-0.76, 0.76] {
                shine(m, &board, [0., y, 0.2], [0.3, 0.07, 0.78], k);
            }
            for face in [1., -1.] {
                let at = board.point([face * 0.16, 0., 0.2]);
                m.glow(|m| lettering(m, at, left * -face, text, 0.055, 0xffe9b8));
            }
        }
    }
    // An arrow of bulbs that points at the customer.
    let arrow = b.of(Pose::at(0., -1.95, 4.15));
    for i in 0..5 {
        let hot = (t * 6.) as i32 % 5 == i;
        let k = if hot && alive { 0xffd040 } else { 0xc06a10 };
        let at = [-0.55 + 0.25 * i as f32, 0., 0.35 - 0.05 * i as f32];
        shine(m, &arrow, at, [0.17, 0.17, 0.17], k);
    }
    for (y, lean, tall) in [(-0.75, 0.3, 0.8), (0., 0., 1.15), (0.75, -0.3, 0.7)] {
        let pole = b.of(Pose::at(-0.75, y, 2.5).pitch(-0.5).roll(lean));
        slab(
            m,
            &pole,
            [0., 0., tall / 2.],
            [0.13, 0.13, tall],
            paint(STEEL),
        );
        let head = pole.of(Pose::at(0., 0., tall));
        dome(m, &head, 0.5, paint(SLATE));
        slab(m, &head, [-0.17, 0., 0.42], [0.04, 0.32, 0.2], 0xff3a20);
    }
}
/// A parking meter that has had enough of being fed.
fn meter(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.6;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let mut root = Pose::stand(p.p, p.height, p.dir);
    let run = if p.moving && p.dead == 0 {
        (t * 10.).sin()
    } else {
        0.
    };
    if p.dead > 0 {
        let u = (4. * (1. - p.dead.min(RESPAWN) as f32 / RESPAWN as f32)).min(1.);
        root = root.of(Pose::at(0., 0., 0.2 * u).pitch(-1.5 * u));
    }
    for s in [-1., 1.] {
        let leg = root.of(Pose::at(0., s * 0.15, 0.62).pitch(-0.8 * run * s));
        slab(m, &leg, [0., 0., -0.26], [0.12, 0.12, 0.5], paint(STEEL));
        slab(m, &leg, [0.09, 0., -0.54], [0.38, 0.2, 0.15], paint(BOOT));
    }
    let body = root.of(Pose::at(0., 0., 0.6 + 0.08 * run.abs())
        .pitch(0.16)
        .roll(0.1 * run));
    slab(m, &body, [0., 0., 0.35], [0.18, 0.18, 0.7], paint(STEEL));
    slab(m, &body, [0., 0., 0.02], [0.3, 0.44, 0.14], paint(STEEL));
    for s in [-1., 1.] {
        // Coin-counting gloves, raised.
        let arm = body.of(Pose::at(0., s * 0.1, 0.46)
            .yaw(s * 0.7)
            .pitch(-0.5 + 0.4 * run * s));
        slab(m, &arm, [0.26, 0., 0.], [0.5, 0.09, 0.09], paint(STEEL));
        slab(m, &arm, [0.56, 0., 0.02], [0.22, 0.24, 0.24], paint(RED));
    }
    let head = body.of(Pose::at(0., 0., 0.68));
    dome(
        m,
        &head,
        0.74,
        paint([0x73332a, 0x4c383f, 0x635536][p.id as usize / 3 % 3]),
    );
    for side in [-1., 1.] {
        let lug = head.of(Pose::at(0., side * 0.337, 0.64).roll(1.57));
        cast(
            m,
            &lug,
            Model::BILLET,
            [0.; 3],
            [0.276, 0.276, 0.108],
            paint(0x764322),
        );
        tailor(
            m,
            &lug,
            [0., 0., -side * 0.061],
            [0.144, 0.144, 0.055],
            paint(0xd3994c),
        );
        for i in 0..4 {
            slab(
                m,
                &head,
                [-0.263, side * 0.129, 0.59 + i as f32 * 0.054],
                [0.045, 0.168, 0.021],
                paint(STEEL),
            );
        }
    }
    for x in [0.24, -0.24] {
        slab(m, &head, [x, 0., 0.68], [0.03, 0.56, 0.3], INK);
    }
    // Angry eyes, and the flag that says why.
    for s in [-1., 1.] {
        shine(
            m,
            &head,
            [0.26, s * 0.14, 0.68],
            [0.03, 0.15, 0.13],
            0xffe060,
        );
        let brow = head.of(Pose::at(0.27, s * 0.15, 0.8).roll(s * 0.5));
        slab(m, &brow, [0.; 3], [0.06, 0.24, 0.06], INK);
    }
    slab(m, &head, [0., 0., 0.3], [0.5, 0.6, 0.18], paint(RED));
    slab(m, &head, [0.26, 0., 0.3], [0.02, 0.44, 0.05], 0xffffff);
    let flag = head.of(Pose::at(0., 0.4, 0.8).roll(0.2 * (t * 7.).sin()));
    slab(m, &flag, [0., 0., 0.25], [0.05, 0.05, 0.6], paint(STEEL));
    slab(m, &flag, [0., 0.17, 0.45], [0.04, 0.34, 0.24], paint(RED));
}
/// A sack with a dollar sign on both sides.
fn sack(m: &mut Mesh, p: &Pose, size: f32, k: u32) {
    let p = p.grow(size);
    for (z, w, h) in [
        (0.12, 0.9, 0.24),
        (0.42, 1.08, 0.42),
        (0.74, 0.8, 0.26),
        (0.92, 0.4, 0.16),
    ] {
        slab(m, &p, [0., 0., z], [w * 0.8, w, h], k);
    }
    slab(m, &p, [0., 0., 1.02], [0.24, 0.3, 0.08], RED);
    slab(m, &p, [0., 0., 1.14], [0.36, 0.46, 0.16], k);
    m.glow(|m| {
        for x in [0.445, -0.445] {
            print(m, &p, x, 0.42, 0.56, &DOLLAR, 0x1f8a3c);
        }
    });
}
fn loot(m: &mut Mesh, puffs: &mut Mesh, p: &Player, t: f32) {
    let up = 0.12 + 0.12 * (t * 3.).sin().abs();
    let q = Pose::stand(p.p, up, V(-0.6, 0.8).rot(0.5 * (t * 1.1).sin()));
    sack(m, &q, 1.35, SACK);
    for i in 0..5 {
        let d = V(1.05, 0.).rot(i as f32 * TAU / 5. + 0.4);
        let f = V(1., 0.).rot(i as f32 * 1.9);
        m.oriented(pt(p.p + d, 0.12), [0.56, 0.16, 0.3], CASH, f);
        m.oriented(pt(p.p + d, 0.12), [0.14, 0.18, 0.32], 0xf4efdc, f);
    }
    m.glow(|m| {
        // Seen from across the street.
        m.ring(p.p, 0.08, 1.6 + 0.12 * (t * 4.).sin(), 0.1, 0xffc020, 36);
        let hop = 2.5 + 0.2 * (t * 4.).sin();
        let mark = Pose::stand(p.p, hop, V(1., 0.)).yaw(t * 2.);
        slab(m, &mark, [0., 0., 0.35], [0.16, 0.2, 0.5], 0xffc020);
        slab(
            m,
            &mark.pitch(0.78),
            [0., 0., 0.],
            [0.34, 0.2, 0.34],
            0xffc020,
        );
    });
    effects::sparkle(puffs, p.p, 0.3, 0.9, 1.8, t);
}
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    if !matches!(p.role, Role::Elite(_)) {
        return;
    }
    const SOOT: u32 = 0x3a2f2a;
    const BEARD: u32 = 0xc9c4b8;
    // Welding goggles over a beard that has not seen the sun since the gold rush.
    oval(
        k.m,
        &k.root.of(k.head),
        [0.02, 0., 0.16],
        [0.26, 0.26, 0.32],
        if k.hurt { 0xffffff } else { 0xb98a68 },
    );
    oval(
        k.m,
        &k.root.of(k.head),
        [0.13, 0., 0.03],
        [0.16, 0.34, 0.2],
        if k.hurt { 0xffffff } else { BEARD },
    );
    oval(
        k.m,
        &k.root.of(k.head),
        [0.14, 0., -0.14],
        [0.13, 0.26, 0.2],
        if k.hurt { 0xffffff } else { BEARD },
    );
    k.head([-0.02, 0., 0.34], [0.36, 0.38, 0.13], SOOT);
    oval(
        k.m,
        &k.root.of(k.head),
        [0.14, 0., 0.3],
        [0.16, 0.36, 0.04],
        if k.hurt { 0xffffff } else { SOOT },
    );
    for s in [-1., 1.] {
        k.head([0.16, s * 0.085, 0.2], [0.06, 0.15, 0.13], 0x9a6a2a);
        k.lamp(k.head, [0.2, s * 0.085, 0.2], [0.02, 0.09, 0.08], 0x40d8c0);
    }
    k.lamp(k.head, [0.2, 0., 0.42], [0.1, 0.16, 0.15], 0xffc860);
    // A copper boiler on his back with a gauge and two chimneys.
    const COPPER: u32 = 0xc8702c;
    k.body([-0.4, 0., 0.4], [0.36, 0.56, 0.66], COPPER);
    for z in [0.16, 0.42, 0.66] {
        k.body([-0.4, 0., z], [0.4, 0.6, 0.06], 0x7c4420);
    }
    k.lamp(k.body, [-0.6, 0., 0.3], [0.03, 0.3, 0.16], 0xff7a1c);
    for s in [-1., 1.] {
        k.body([-0.42, s * 0.18, 0.94], [0.13, 0.13, 0.5], 0x5a5f68);
        k.body([-0.42, s * 0.18, 1.2], [0.18, 0.18, 0.08], 0x5a5f68);
        // Braces over the overalls.
        k.body([0.2, s * 0.13, 0.42], [0.04, 0.07, 0.46], 0xd8a040);
        // Steam, in puffs as solid as he is.
        for i in 0..3 {
            let u = (k.t * 0.8 + i as f32 / 3. + 0.2 * s).fract();
            let w = 0.12 + 0.3 * u;
            k.body(
                [-0.42 - 0.5 * u, s * 0.18, 1.3 + 0.8 * u],
                [w * (1.2 - u); 3],
                0xe8edf0,
            );
        }
    }
    // The stash hangs at his hip.
    k.stand([-0.05, -0.46, 0.8], [0.34, 0.3, 0.38], SACK);
    k.stand([-0.05, -0.46, 1.03], [0.16, 0.14, 0.1], SACK);
    k.stand([0.08, -0.46, 1.1], [0.2, 0.06, 0.16], CASH);
    // A pipe wrench as long as his arm, raised.
    let up = Pose::at(0.34, 0.46, 1.5 + 0.12 * (k.t * 6.).sin());
    k.block(up, [0., 0., 0.], [0.1, 0.1, 1.], RED);
    k.block(up, [0.02, 0., 0.6], [0.16, 0.18, 0.3], 0xb9c0c8);
    k.block(up, [0.16, 0., 0.86], [0.46, 0.18, 0.14], 0xb9c0c8);
    k.block(up, [0.2, 0., 0.58], [0.32, 0.16, 0.12], 0xb9c0c8);
}
/// Lids over the steam tunnels.
fn manholes(m: &mut Mesh, t: f32) {
    for (i, q) in MANHOLES.into_iter().enumerate() {
        let q = q * SCALE;
        m.drum(q, 0.03, 0.03, 1.05, 0x5d6066, 24);
        m.drum(q, 0.04, 0.05, 0.86, 0x33363d, 24);
        for j in -2i32..=2 {
            let x = j as f32 * 0.3;
            let l = 0.72 - 0.12 * j.abs() as f32;
            m.line(q + V(x, -l), q + V(x, l), 0.1, 0.09, 0x6f747c);
        }
        // A warm breath from below.
        let glow = 0.04 + 0.03 * (t * 2. + i as f32).sin();
        m.ring(q, 0.075, 0.94, glow, 0xff7a1c, 24);
    }
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if b.kind == BEAM {
        return beam(m, puffs, b, u, t);
    }
    match b.style {
        1 => vacuum(m, puffs, b, u, t),
        2 => bomb(m, puffs, b, u, t),
        3 => geyser(m, puffs, b, u, t),
        _ => {}
    }
}
/// A thin line of neon, then the whole tube.
fn beam(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let way = b.end - b.p;
    let (f, l) = (way.unit(), way.len());
    let lane = Pose::stand(b.p, 0., f);
    if u < 1. {
        // It warms up in the order in which it will fire.
        let w = 0.05 + 0.12 * u * u;
        shine(
            m,
            &lane,
            [l / 2., 0., 1.],
            [l, w, w],
            if u > 0.75 { PINK } else { NEON },
        );
        return;
    }
    let left = (2. - u).powi(2);
    let w = b.size * 2. * left;
    let buzz = 1. + 0.12 * (t * 50.).sin();
    shine(
        m,
        &lane,
        [l / 2., 0., 0.9],
        [l, w * 0.4 * buzz, w * 0.4],
        0xffffff,
    );
    for s in [-1., 1.] {
        shine(
            m,
            &lane,
            [l / 2., s * w * 0.42, 0.9],
            [l, w * 0.16, w * 0.3],
            NEON,
        );
    }
    m.glow(|m| m.line(b.p, b.end, 0.12, w, 0x0c7c94));
    for i in 0..6 {
        particle(
            puffs,
            b.p + f * (l * i as f32 / 6.),
            0.9,
            1.5,
            0.35 * left,
            SPARK,
        );
    }
}
/// Coins, bills and dust stream into the horn from as far as it can pull.
fn vacuum(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if u >= 1. {
        // The mouth slams shut.
        let r = b.size * (u - 1.).sqrt();
        let left = 2. - u;
        m.ring(b.end, 0.4, r, 0.5 * left, NEON, 40);
        m.ring(b.end, 0.2, r * 0.7, 0.3 * left, PINK, 40);
        particle(puffs, b.end, 1.2, 2.6, 0.25 * left, SPARK);
        return;
    }
    let pull = (u * 4.).min(1.);
    m.glow(|m| {
        for i in 0..14 {
            // Streaks along the pull, faster towards the middle.
            let v = (t * 0.9 + i as f32 * 0.382).fract();
            let r = PULL * (1. - v * v) * pull + 1.6;
            let a = i as f32 * 2.4 + v * 1.1;
            let (from, to) = (V(r, 0.).rot(a), V((r - 1.8).max(1.), 0.).rot(a + 0.12));
            m.line(b.end + from, b.end + to, 0.3 + v, 0.12 + 0.2 * v, NEON);
        }
    });
    for i in 0..26 {
        let n = i as f32;
        let v = (t * 0.7 + n * 0.618).fract();
        let r = PULL * 0.8 * (1. - v * v) * pull + 0.8;
        let q = b.end + V(r, 0.).rot(n * 1.7 + v * 1.4);
        let coin = Pose::stand(q, 0.3 + 2.2 * v * v, V(1., 0.).rot(t * 7. + n)).roll(t * 5. + n);
        if i % 4 == 0 {
            slab(m, &coin, [0.; 3], [0.62, 0.32, 0.04], CASH);
        } else {
            shine(m, &coin, [0.; 3], [0.07, 0.34, 0.34], 0xe09a10);
        }
    }
}
/// A bag flies out of the door, lands and swells until it bursts.
fn bomb(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if u >= 1. {
        // Refunds for everyone.
        for i in 0..16 {
            let n = i as f32;
            let v = u - 1.;
            let d = V((1.2 + b.size * (n * 0.618).fract()) * v.sqrt(), 0.).rot(n * 2.4);
            let h = 0.3 + (2.5 + 2. * (n * 0.37).fract()) * 4. * v * (1. - v);
            let bill = Pose::stand(b.end + d, h, V(1., 0.).rot(n + t * 4.)).roll(t * 6. + n);
            slab(m, &bill, [0.; 3], [0.6, 0.32, 0.04], CASH);
        }
        return;
    }
    let fly = (u / 0.3).min(1.);
    let at = b.p + (b.end - b.p) * fly;
    let h = 3. * (1. - fly) + 9. * fly * (1. - fly);
    let fuse = ((u - 0.3) / 0.7).max(0.);
    let throb = 1. + 0.5 * fuse * fuse + 0.1 * fuse * (t * (12. + 20. * fuse)).sin();
    let turn = V(-0.6, 0.8).rot((1. - fly) * 9.);
    let hot = fuse > 0. && (t * (5. + 9. * fuse)).fract() < 0.5;
    sack(
        m,
        &Pose::stand(at, h, turn),
        1.3 * throb,
        if hot { 0xff4030 } else { SACK },
    );
    let tip = h + 1.7 * throb;
    particle(puffs, at, tip, 0.5, 0.9, SPARK);
}
/// The lid rattles, then rides a column of steam.
fn geyser(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if u < 1. {
        let hop = 0.12 * u * (t * 40.).sin().abs();
        m.drum(b.end, 0.1 + hop, 0.07, 0.86, 0x7c828c, 20);
        for i in 0..4 {
            let v = (t * 1.3 + i as f32 / 4.).fract();
            let d = V(0.8, 0.).rot(i as f32 * 1.7);
            particle(
                puffs,
                b.end + d,
                0.2 + 1.6 * v,
                0.4 + 0.5 * v,
                u * (1. - v),
                0.,
            );
        }
        return;
    }
    let v = u - 1.;
    let left = 1. - v;
    m.drum(b.end, 0.2 + 26. * v * (1. - v), 0.08, 0.86, 0x7c828c, 20);
    for i in 0..9 {
        let h = 0.3 + 5.4 * i as f32 / 9. * (0.4 + v.sqrt());
        let d = V(0.3 * i as f32 * 0.4, 0.).rot(i as f32 * 2.2 + t * 6.);
        particle(puffs, b.end + d, h, 1.1 + 0.12 * i as f32, 1.6 * left, 0.);
    }
    m.ring(b.end, 0.25, b.size * v.sqrt(), 0.3 * left, 0xf0f6f8, 32);
}
