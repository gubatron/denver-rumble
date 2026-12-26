use super::larimer::{fallen, spike, text};
use super::*;
use comrade::fist;
use std::f32::consts::{FRAC_PI_2, TAU};
pub(super) const SHOW: Show = Show {
    tint: |_| 0x23305c,
    helmet: |_| false,
    dress,
    figure,
    scene,
    blow,
    warn: 0xff3021,
    ..PLAIN
};
/// These match the numbers in `server/src/game/stages/mall.rs`.
const REV: u8 = 1;
const HONK: u8 = 2;
const DOORS: u8 = 3;
const EXHAUST: u32 = 1;
const FINE: u32 = 2;

const RED: u32 = 0xd8142c;
const WINE: u32 = 0x8e0c20;
const CREAM: u32 = 0xfff0c8;
const GILT: u32 = 0xffc21c;
const INK: u32 = 0x15161f;
const PANE: u32 = 0x1d3a52;
const TOOTH: u32 = 0xf6f8f2;
const STEEL: u32 = 0x9caabd;
const BLUE: u32 = 0x2f7dff;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => bus(m, puffs, p, act),
        Role::Minion(_) => scooter(m, p, act),
        Role::Target(_) => number(m, p, act.t),
        _ => return false,
    }
    true
}
/// The free shuttle, awake and hungry. Eyes on stalks of chrome, a grille full of teeth.
fn bus(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let doing = |pose: u8| p.dead == 0 && p.slot == pose && p.load > 0;
    let left = p.load as f32;
    let drive = p.moving && p.dead == 0;
    let age = fallen(p);
    let fall = (age * 1.6).min(1.);
    // It shudders while it revs, rears up to honk and bounces along the street.
    let shudder = if doing(REV) {
        V((t * 61.).sin(), (t * 47.).sin()) * 0.07
    } else {
        V(0., 0.)
    };
    let rear = if doing(HONK) {
        if left > 9. {
            0.2 * ((34. - left) / 14.).min(1.)
        } else {
            0.2 * left / 9.
        }
    } else if doing(REV) {
        -0.05
    } else {
        0.
    };
    let bounce = if drive {
        (t * 17.).sin().abs() * 0.2
    } else {
        0.03 * (t * 9.).sin()
    };
    let root = Pose::stand(p.p, p.height, p.dir);
    // Dead buses lie on their side.
    let tipped = root.of(Pose::at(0., fall * 1.4, fall * 1.3).roll(-fall * fall * FRAC_PI_2));
    let body = tipped.of(Pose::at(-2.4, 0., 0.7).pitch(-rear)).of(Pose::at(
        2.4 + shudder.0,
        shudder.1,
        bounce - 0.7,
    ));
    for x in [-2.3, 2.1] {
        for s in [-1., 1.] {
            let wheel = if x < 0. { tipped } else { body };
            let spin = if drive { t * 20. } else { 0. };
            tire(m, &wheel.of(Pose::at(x, s * 1.42, 0.62)), spin, paint(INK));
        }
    }
    let b = |m: &mut Mesh, at: Pt, size: Pt, k: u32| slab(m, &body, at, size, paint(k));
    b(m, [-0.1, 0., 1.35], [7., 2.9, 1.3], RED);
    b(m, [-0.1, 0., 0.68], [6.6, 2.6, 0.3], INK);
    b(m, [-0.1, 0., 1.75], [7.06, 2.96, 0.2], CREAM);
    b(m, [-0.2, 0., 2.6], [6.7, 2.7, 1.4], PANE);
    b(m, [-0.1, 0., 3.4], [7.1, 3., 0.34], RED);
    b(m, [-0.1, 0., 3.62], [6.8, 2.7, 0.14], CREAM);
    b(m, [-0.1, 0., 3.7], [6.5, 2.4, 0.06], WINE);
    // Posts between the windows, with riders who cannot find the exit.
    for s in [-1., 1.] {
        for i in 0..5 {
            let x = -3.2 + i as f32 * 1.4;
            b(m, [x, s * 1.38, 2.6], [0.24, 0.12, 1.4], RED);
        }
        for i in 0..4 {
            if i == 2 {
                continue;
            }
            let x = -2.5 + i as f32 * 1.4;
            let bob = (t * 5. + i as f32 * 1.9 + s).sin() * 0.1;
            b(m, [x, s * 1.36, 2.42 + bob], [0.42, 0.16, 0.46], 0xe0a883);
            b(
                m,
                [x, s * 1.37, 2.72 + bob],
                [0.52, 0.2, 0.24],
                if i == 1 { 0xff4fa8 } else { BLUE },
            );
            for y in [-0.1, 0.1] {
                b(m, [x + y, s * 1.45, 2.46 + bob], [0.08, 0.02, 0.1], INK);
            }
        }
        fist(
            m,
            &body.of(Pose::at(-2.2, s * 1.49, 0.).yaw(s * FRAC_PI_2)),
            0.02,
            1.2,
            0.95,
            paint(GILT),
        );
        // Folding doors that flap like gills.
        let flap = if doing(DOORS) {
            1.25 + 0.3 * (t * 24.).sin()
        } else if drive {
            0.55 + 0.45 * (t * 21. + s).sin()
        } else {
            0.12 + 0.08 * (t * 3.).sin()
        };
        for (hinge, turn) in [(-0.05, 1.), (1.05, -1.)] {
            let leaf = body.of(Pose::at(hinge, s * 1.48, 0.).yaw(s * turn * flap));
            slab(
                m,
                &leaf,
                [turn * 0.27, 0., 1.95],
                [0.52, 0.09, 2.3],
                paint(GILT),
            );
            slab(
                m,
                &leaf,
                [turn * 0.27, 0., 2.35],
                [0.34, 0.12, 1.1],
                paint(PANE),
            );
        }
    }
    // The price, in letters that read left to right on screen whichever way it drives.
    let flip = if screen(p.dir, 0.).0 >= 0. { 1. } else { -1. };
    text(m, "FREE*", 0.19, paint(GILT), |u, v| {
        body.point([-0.5 + u * flip, -v * flip, 3.75])
    });
    face(m, &body, act, p);
    // The rear: lamps, the small print, an exhaust pipe and the flag.
    for s in [-1., 1.] {
        m.glow(|m| slab(m, &body, [-3.63, s * 1.1, 1.45], [0.1, 0.4, 0.4], 0xff3020));
        slab(
            m,
            &body,
            [-3.7, s * 0.9, 0.7],
            [0.5, 0.26, 0.26],
            paint(STEEL),
        );
    }
    slab(m, &body, [-3.62, 0., 2.55], [0.1, 2.3, 1.], paint(INK));
    for (words, z) in [("*NOT", 2.78), ("FREE", 2.32)] {
        text(m, words, 0.052, CREAM, |u, v| body.point([-3.69, u, z + v]));
    }
    let pole = body.of(Pose::at(-3.2, -1.1, 3.6).pitch(-0.25));
    slab(m, &pole, [0., 0., 0.95], [0.09, 0.09, 1.9], paint(STEEL));
    for i in 0..4 {
        let wave = |i: i32| (t * 9. - i as f32 * 1.1).sin() * 0.12 * i as f32;
        let (x, y) = (-0.35 * i as f32, wave(i));
        let (x2, y2) = (x - 0.35, wave(i + 1));
        let q = [[x, y, 1.9], [x2, y2, 1.9], [x2, y2, 1.05], [x, y, 1.05]];
        m.quad(q.map(|q| pole.point(q)), paint(RED), 1.);
    }
    if p.dead > 0 {
        for i in 0..6 {
            let v = V(1.8, 0.).rot(i as f32 * 1.1 + age);
            let kind = if i % 2 == 0 { FIERY } else { 0. };
            let fade = (1. - age / 2.).max(0.);
            particle(puffs, p.p + v, 1. + age * 1.5, 1.2, 0.9 * fade, kind);
        }
    } else if doing(REV) || drive {
        for i in 0..6 {
            let u = (t * 2.4 + i as f32 / 6.).fract();
            let s = if i % 2 == 0 { 0.9 } else { -0.9 };
            let q = body.point([-3.9 - u * 1.8, s * (1. + u * 0.5), 0.7 + u * 0.9]);
            particle(
                puffs,
                V(q[0], q[2]),
                q[1],
                0.35 + u * 0.6,
                0.9 * (1. - u),
                0.,
            );
            if i < 2 {
                particle(puffs, V(q[0], q[2]), q[1], 0.4, 0.8 * (1. - u), FIERY);
            }
        }
    }
}
/// An eight-sided wheel turned by `spin`, with a pale hub.
fn tire(m: &mut Mesh, p: &Pose, spin: f32, k: u32) {
    let at = |i: usize, r: f32, y: f32| {
        let (s, c) = (i as f32 * TAU / 10. + spin).sin_cos();
        p.point([c * r, y, s * r])
    };
    for i in 0..10 {
        let j = i + 1;
        m.quad(
            [
                at(i, 0.62, -0.22),
                at(j, 0.62, -0.22),
                at(j, 0.62, 0.22),
                at(i, 0.62, 0.22),
            ],
            k,
            1.,
        );
        for s in [-1., 1.] {
            m.tri(
                p.point([0., s * 0.22, 0.]),
                at(i, 0.62, s * 0.22),
                at(j, 0.62, s * 0.22),
                k,
                1.,
            );
            let hub = if i % 5 < 2 { GILT } else { STEEL };
            m.tri(
                p.point([0., s * 0.25, 0.]),
                at(i, 0.36, s * 0.25),
                at(j, 0.36, s * 0.25),
                hub,
                1.,
            );
        }
    }
}
/// Bulging headlights, a jaw with teeth, and the star on its nose.
fn face(m: &mut Mesh, body: &Pose, act: &Act, p: &Player) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let doing = |pose: u8| p.dead == 0 && p.slot == pose && p.load > 0;
    let honk = doing(HONK);
    let gape = if honk {
        0.75
    } else if doing(REV) {
        0.3 + 0.12 * (t * 30.).sin()
    } else if p.moving {
        0.5 + 0.12 * (t * 14.).sin()
    } else {
        0.16 + 0.05 * (t * 2.5).sin()
    };
    // A snout in front of the windshield, and a dark throat below it.
    slab(m, body, [3.35, 0., 2.05], [1.3, 2.7, 0.62], paint(RED));
    slab(m, body, [3.4, 0., 1.35], [0.7, 2.3, 1.], INK);
    m.glow(|m| slab(m, body, [3.77, 0., 1.2], [0.05, 1.9, 0.5], 0xff5a1c));
    slab(m, body, [3.42, 0., 1.75], [1.36, 2.8, 0.14], paint(STEEL));
    let jaw = body.of(Pose::at(3.1, 0., 0.95).pitch(gape));
    slab(m, &jaw, [0.55, 0., -0.12], [1.5, 2.85, 0.34], paint(STEEL));
    slab(m, &jaw, [1.32, 0., -0.12], [0.1, 2.5, 0.2], paint(GILT));
    for s in [-1., 1.] {
        let cheek = body.of(Pose::at(3.35, s * 1.27, 1.104).yaw(s * 1.57));
        for (z, w, k) in [
            (0., 0.83, WINE),
            (0.131, 0.673, STEEL),
            (0.193, 0.462, INK),
            (0.244, 0.215, GILT),
        ] {
            oval(m, &cheek, [z, 0., 0.], [0.196, w, w], paint(k));
        }
        for i in 0..6 {
            let fin = body.of(Pose::at(4., s * (0.48 + i as f32 * 0.133), 2.09).roll(0.23 * s));
            cast(
                m,
                &fin,
                Model::BILLET,
                [0.; 3],
                [0.072, 0.068, 0.394],
                paint(0x4d3430),
            );
        }
    }
    // The tongue is a red carpet.
    oval(
        m,
        &jaw,
        [0.61, 0., 0.12],
        [1.4, 1.036, 0.21],
        paint(0xb52137),
    );
    for i in 0..7 {
        let u = i as f32;
        oval(
            m,
            &jaw,
            [0.279 + 0.121 * u, 0., 0.211],
            [0.072, 0.65 - 0.044 * u, 0.034],
            paint(0x671524),
        );
    }
    for i in 0..6 {
        let y = i as f32 * 0.48 - 1.2;
        spike(m, body, [3.95, y, 1.7], 0.21, [4., y, 1.12], TOOTH);
        if i < 5 {
            let y = y + 0.24;
            spike(m, &jaw, [1.12, y, 0.03], 0.19, [1.16, y, 0.52], TOOTH);
        }
    }
    // The red star of the transit collective.
    star(m, body, [4.03, 0., 2.08], 0.4, paint(GILT));
    // Windshield, and above it two lamps with a grudge.
    slab(m, body, [3.32, 0., 2.72], [0.5, 2.5, 0.8], paint(PANE));
    for s in [-1., 1.] {
        let bulge = if honk {
            1.18 + 0.08 * (t * 40.).sin()
        } else {
            1.
        };
        let eye = body.of(Pose::at(3.25, s * 0.78, 3.72).grow(bulge));
        oval(m, &eye, [-0.12, 0., 0.], [0.7, 1.24, 1.2], paint(WINE));
        disc(m, &eye, 0.26, 0.62, 0.8, paint(STEEL));
        m.glow(|m| {
            let k = if doing(REV) || p.moving {
                0xffa020
            } else {
                0xffe860
            };
            disc(
                m,
                &eye,
                0.3,
                0.52,
                1.,
                if p.dead > 0 { 0x6b6440 } else { k },
            );
        });
        let look = (t * 0.9).sin() * 0.1;
        let pupil = eye.of(Pose::at(0., look - s * 0.1, -0.04));
        disc(m, &pupil, 0.34, 0.2, 1., INK);
        for i in 0..10 {
            let rim = eye.roll(i as f32 * std::f32::consts::TAU / 10.);
            oval(m, &rim, [0.285, 0., 0.571], [0.082; 3], paint(GILT));
        }
        let brow = eye.of(Pose::at(0.3, 0., 0.46).roll(s * 0.42));
        slab(m, &brow, [0., 0., 0.], [0.34, 1.32, 0.26], paint(INK));
        // Mirrors stick out like ears.
        slab(
            m,
            body,
            [3.3, s * 1.72, 2.75],
            [0.12, 0.6, 0.1],
            paint(STEEL),
        );
        slab(
            m,
            body,
            [3.35, s * 2.05, 2.55],
            [0.16, 0.34, 0.75],
            paint(GILT),
        );
    }
}
/// A flat round plate `x` ahead of `p`.
fn disc(m: &mut Mesh, p: &Pose, x: f32, r: f32, shade: f32, k: u32) {
    let at = |i: usize| {
        let (s, c) = (i as f32 * TAU / 16.).sin_cos();
        p.point([x, c * r, s * r])
    };
    for i in 0..16 {
        m.tri(p.point([x, 0., 0.]), at(i), at(i + 1), k, shade);
    }
}
fn star(m: &mut Mesh, p: &Pose, at: Pt, r: f32, k: u32) {
    let rim = |i: usize| {
        let (s, c) = (i as f32 * TAU / 10.).sin_cos();
        let r = if i % 2 == 0 { r } else { r * 0.42 };
        p.point([at[0], at[1] + s * r, at[2] + c * r])
    };
    let mid = p.point([at[0] + 0.05, at[1], at[2]]);
    for i in 0..10 {
        m.tri(mid, rim(i), rim(i + 1), k, 1.);
    }
}
/// A rental scooter with a mind of its own and a comrade's flag.
fn scooter(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.41;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let go = p.moving && p.dead == 0;
    let fall = (fallen(p) * 3.).min(1.);
    let hop = if go { (t * 12.).sin().abs() * 0.14 } else { 0. };
    let pose = Pose::stand(p.p, p.height + hop, p.dir)
        .roll(fall * 1.45 + if go { (t * 6.).sin() * 0.16 } else { 0. });
    for x in [-0.62, 0.66] {
        let hub = pose.of(Pose::at(x, 0., 0.24).grow(0.4));
        tire(m, &hub, if go { t * 16. } else { 0. }, paint(INK));
    }
    let b = |m: &mut Mesh, at: Pt, size: Pt, k: u32| slab(m, &pose, at, size, paint(k));
    let enamel = [0x869419, 0xa94c16, 0x7f2431][p.id as usize % 3];
    b(m, [-0.05, 0., 0.36], [1.3, 0.42, 0.14], enamel);
    b(m, [-0.05, 0., 0.44], [1.1, 0.34, 0.03], INK);
    b(m, [-0.66, 0., 0.52], [0.34, 0.26, 0.08], enamel);
    // A battery for a face, and the stem above it.
    let stem = pose.of(Pose::at(0.6, 0., 0.4).pitch(-0.2));
    let b = |m: &mut Mesh, at: Pt, size: Pt, k: u32| slab(m, &stem, at, size, paint(k));
    b(m, [0., 0., 0.65], [0.16, 0.16, 1.3], enamel);
    b(m, [0.02, 0., 0.78], [0.32, 0.56, 0.52], enamel);
    b(m, [0., 0., 1.3], [0.12, 1.05, 0.12], INK);
    for s in [-1., 1.] {
        b(m, [0., s * 0.46, 1.3], [0.16, 0.2, 0.16], RED);
        b(m, [0.2, s * 0.14, 0.74], [0.04, 0.2, 0.17], TOOTH);
        b(m, [0.23, s * 0.11, 0.73], [0.04, 0.09, 0.1], INK);
        let brow = stem.of(Pose::at(0.21, s * 0.14, 0.89).roll(s * 0.4));
        slab(m, &brow, [0.; 3], [0.08, 0.26, 0.07], paint(INK));
    }
    m.glow(|m| slab(m, &stem, [0.1, 0., 1.16], [0.16, 0.2, 0.14], 0xffe860));
    for side in [-1., 1.] {
        oval(
            m,
            &stem,
            [0., side * 0.275, 0.812],
            [0.248, 0.117, 0.312],
            paint(STEEL),
        );
        for i in 0..4 {
            b(
                m,
                [-0.15, side * 0.144, 0.66 + 0.081 * i as f32],
                [0.056, 0.184, 0.032],
                INK,
            );
        }
    }
    // It still wants your phone.
    slab(m, &stem, [0.2, 0., 0.58], [0.04, 0.3, 0.07], INK);
    let pole = pose.of(Pose::at(-0.72, 0., 0.4).pitch(-0.2));
    slab(m, &pole, [0., 0., 0.65], [0.05, 0.05, 1.3], paint(STEEL));
    let sway = (t * 8.).sin() * 0.12;
    slab(
        m,
        &pole.of(Pose::at(0., 0., 1.1).yaw(sway)),
        [-0.3, 0., 0.],
        [0.56, 0.03, 0.36],
        paint(RED),
    );
}
/// A golden numeral from the clock, turned to the viewer.
fn number(m: &mut Mesh, p: &Player, t: f32) {
    let words = ["12", "3", "6", "9", "?"][p.id as usize % 5];
    let bob = 1.5 + 0.15 * (t * 2.6 + p.id as f32).sin();
    // Tilted back to face the camera squarely, on a dark edge.
    let (along, away) = (V(0.8, 0.6), V(0.6, -0.8));
    let layer = |m: &mut Mesh, shift: V, near: f32, k: u32| {
        text(m, words, 0.3, k, |u, v| {
            let (u, v) = (u + shift.0, v + shift.1);
            let q = p.p + along * u + away * (v * S - near * C);
            pt(q, bob + v * C + near * S)
        });
    };
    for (x, y) in [(-0.07, -0.07), (0.07, -0.07), (-0.07, 0.07), (0.07, 0.07)] {
        layer(m, V(x, y), 0., 0x5a3206);
    }
    m.glow(|m| {
        layer(m, V(0., 0.), 0.12, 0xffc21c);
        m.ring(p.p, 0.06, COLLECT * 0.85, 0.1, 0xffc21c, 36);
        for i in 0..3 {
            let a = t * 1.4 + i as f32 * TAU / 3.;
            let v = V(COLLECT * 0.85, 0.).rot(a);
            m.line(p.p + v, p.p + v * 0.45, 0.07, 0.12, 0xffe48a);
        }
    });
    m.drum(p.p, 0.03, 0.02, 0.7, 0x3b2c18, 20);
}
/// The inspector: a peaked cap, a long coat and a hole punch as tall as a door.
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    if !matches!(p.role, Role::Elite(_)) {
        return;
    }
    const COAT: u32 = 0x27407e;
    oval(
        k.m,
        &k.root.of(k.head),
        [0.02, 0., 0.14],
        [0.26, 0.27, 0.34],
        if k.hurt { 0xffffff } else { 0xf0c3a2 },
    );
    k.head([0.16, 0., 0.12], [0.08, 0.07, 0.1], 0xe59a80);
    k.head([0.16, 0., 0.03], [0.06, 0.36, 0.08], 0x5a3a22);
    for s in [-1., 1.] {
        k.head([0.155, s * 0.075, 0.2], [0.03, 0.05, 0.05], INK);
    }
    k.head([-0.02, 0., 0.33], [0.36, 0.36, 0.1], INK);
    k.head([0.2, 0., 0.3], [0.2, 0.34, 0.04], INK);
    k.head([-0.02, 0., 0.45], [0.52, 0.54, 0.16], COAT);
    k.head([0.24, 0., 0.45], [0.04, 0.16, 0.14], GILT);
    k.body([-0.2, 0., 0.32], [0.2, 0.64, 0.7], COAT);
    k.body([0.15, 0.2, 0.36], [0.16, 0.24, 0.62], COAT);
    k.body([0.15, -0.2, 0.36], [0.16, 0.24, 0.62], COAT);
    for z in [0.2, 0.36, 0.52] {
        k.body([0.24, 0.1, z], [0.03, 0.06, 0.06], GILT);
    }
    k.stand([-0.03, 0., 0.58], [0.44, 0.52, 0.66], COAT);
    // Snip, snip.
    let bite = 0.2 + 0.2 * (k.t * 9.).sin();
    let punch = Pose::at(0.45, 0.3, 1.35);
    k.block(punch, [0., 0., 0.], [0.16, 0.16, 0.7], RED);
    k.block(punch, [0.14, 0., 0.5], [0.3, 0.22, 0.3], STEEL);
    k.block(punch, [0.42, 0., 0.42], [0.62, 0.24, 0.12], STEEL);
    k.block(punch, [0.42, 0., 0.62 + bite], [0.62, 0.24, 0.12], STEEL);
    k.block(punch, [0.66, 0., 0.54 + bite], [0.1, 0.1, 0.14], GILT);
    // A roll of tickets nobody ever bought trails behind.
    for i in 0..7 {
        let y = -0.35 + 0.1 * (k.t * 7. - i as f32).sin();
        let z = 0.95 - i as f32 * 0.12;
        let c = if i % 2 == 0 { CREAM } else { 0xffa43c };
        k.stand(
            [-0.3 - i as f32 * 0.17, y, z.max(0.1)],
            [0.17, 0.2, 0.03],
            c,
        );
    }
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match (b.kind, b.style) {
        (BEAM, _) => lane(m, b, u, t),
        (_, EXHAUST) => {
            // A cloud that swells, then goes off.
            for i in 0..5 {
                let v = V(b.size * 0.45, 0.).rot(i as f32 * TAU / 5. + t * 0.5);
                let size = 0.7 + 0.8 * u.min(1.);
                if u < 1. {
                    particle(puffs, b.end + v, 0.8, size, 0.75, 0.);
                } else {
                    particle(puffs, b.end + v * u, u, size * u, (2. - u) * 1.1, FIERY);
                }
            }
            if u < 1. && (t * 9.).fract() < 0.5 {
                particle(puffs, b.end, 0.8, 0.9, u, FIERY);
            }
        }
        (_, FINE) => {
            // A rubber stamp comes down and leaves its verdict.
            if u < 1.9 {
                let h = if u < 1. {
                    7. * (1. - u.powi(3))
                } else {
                    (u - 1.) * 7.
                };
                m.drum(b.end, h + 0.15, 0.35, b.size * 0.58, 0x6b2a1c, 24);
                m.drum(b.end, h + 0.05, 0.1, b.size * 0.62, RED, 24);
                m.drum(b.end, h + 0.5, 1.2, 0.35, 0xb5713a, 14);
                m.drum(b.end, h + 1.6, 0.5, 0.6, 0xb5713a, 16);
            }
            if u >= 1. {
                m.glow(|m| {
                    text(m, "FINE", 0.16, RED, |x, y| {
                        pt(b.end + V(0.8, 0.6) * x + V(0.6, -0.8) * y, 0.12)
                    });
                });
            }
        }
        _ => {}
    }
}
/// The bus lane: arrows run the way the bus will come, then its tires leave smoke.
fn lane(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let (way, far) = (lane.unit(), lane.len());
    let side = V(-way.1, way.0);
    if u < 1. {
        m.glow(|m| {
            let n = (far / 4.) as usize;
            for i in 0..n {
                let along = (i as f32 / n as f32 + t * 0.4).fract() * far;
                let tip = b.p + way * along;
                for s in [-1., 1.] {
                    let wing = tip - way * 1.2 + side * (s * b.size * 0.7);
                    m.line(tip, wing, 0.07, 0.3, 0xff5a30);
                }
            }
        });
    } else {
        // Skid marks up to where it is by now.
        let reach = b.p + way * (far * (u - 1.));
        for s in [-1., 1.] {
            m.line(
                b.p + side * (s * 1.4),
                reach + side * (s * 1.4),
                0.06,
                0.34,
                INK,
            );
        }
        // What is left of the lane still warns.
        m.glow(|m| {
            for s in [-1., 1.] {
                m.line(
                    reach + side * (s * b.size),
                    b.end + side * (s * b.size),
                    0.09,
                    0.1,
                    0xff3021,
                );
            }
        });
    }
}
/// The clock tower at the end of the street. Its countdown means nothing to anyone.
fn scene(m: &mut Mesh, _: &mut Mesh, s: &State, t: f32) {
    let q = V(0., -26.2 * SCALE);
    const BUFF: u32 = 0xe8d3a4;
    const TRIM: u32 = 0xb98d52;
    // The camera looks down, so the clock hangs low.
    m.bx(pt(q, 0.7), [7., 1.4, 5.4], TRIM);
    m.bx(pt(q, 4.9), [5.4, 7., 4.], BUFF);
    m.bx(pt(q, 8.5), [6.2, 0.4, 4.8], TRIM);
    m.bx(pt(q, 13.), [5.4, 8.6, 4.], BUFF);
    m.bx(pt(q, 17.4), [6.2, 0.4, 4.8], TRIM);
    let roof = Pose::stand(q, 17.6, V(0.7071, 0.7071));
    spike(m, &roof, [0., 0., 0.], 3.4, [0., 0., 6.], 0x7c3f35);
    let front = q.1 + 2.06;
    for i in 0..4 {
        for x in [-1.6, 0., 1.6] {
            let y = 10. + i as f32 * 1.8;
            m.bx([x, y, front], [0.7, 1.1, 0.1], INK);
        }
    }
    let phase = s.coop.as_ref().map_or(Phase::Gather, |c| c.phase);
    let time = s.tick / HZ;
    let words = match phase {
        // The numbers are gone from the clock while the squad looks for them.
        Phase::Objective if time % 2 == 0 => "--:--".to_string(),
        Phase::Objective => "??:??".to_string(),
        Phase::Boss => "00:00".to_string(),
        Phase::Won => "NEVER".to_string(),
        _ => format!("{:02}:{:02}", 11 - time / 60 % 12, 59 - time % 60),
    };
    m.bx([0., 2.7, front], [5., 1.7, 0.2], INK);
    m.glow(|m| {
        text(m, &words, 0.155, 0xff4a2a, |u, v| {
            [u, 2.7 + v, front + 0.14]
        });
        // The hands spin whichever way they like.
        for (r, speed) in [(1.45, 1.3), (0.95, -0.4)] {
            let (s, c) = (t * speed).sin_cos();
            let at = |a: f32, w: f32| [s * a + c * w, 5.9 + c * a - s * w, front + 0.24];
            m.quad(
                [at(0., 0.12), at(0., -0.12), at(r, -0.07), at(r, 0.07)],
                INK,
                1.,
            );
        }
    });
    let dial = Pose::stand(V(q.0, front), 5.9, V(0., 1.));
    disc(m, &dial, 0.12, 1.95, 1., TRIM);
    m.glow(|m| disc(m, &dial, 0.18, 1.7, 1., 0xc9b27c));
}
