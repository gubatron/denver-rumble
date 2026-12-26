use super::folk::{Folk, Stance, body, fallen, zombie};
use super::larimer::text;
use super::*;
use std::f32::consts::TAU;
pub(super) const SHOW: Show = Show {
    tint: |_| 0x39465c,
    helmet: |_| false,
    figure,
    missile: |m, puffs, _, at, h, t| {
        // A hotel key on a tag the size of a door.
        let spin = Pose::stand(at, h, V(1., 0.).rot(t * 6.)).pitch(t * 8.);
        slab(m, &spin, [0.; 3], [0.9, 0.55, 0.09], 0xf4efe2);
        slab(m, &spin, [0.25, 0., 0.], [0.2, 0.5, 0.11], 0x2468c8);
        m.glow(|m| slab(m, &spin, [-0.7, 0., 0.], [0.6, 0.14, 0.1], GOLD));
        particle(puffs, at, h, 0.6, 0.15, SPARK);
    },
    blow,
    warn: 0xff3021,
    ..PLAIN
};
/// These match the numbers in `server/src/game/stages/capitol.rs`.
const THROW: u8 = 1;
const SPEECH: u8 = 2;
const RIBBON: u8 = 3;
const HOMES: u8 = 4;
const HOME: u32 = 2;
const STAMP: u32 = 3;

const GOLD: u32 = 0xffc21c;
const NAVY: u32 = 0x1c2c58;
const RED: u32 = 0xd8142c;
const INK: u32 = 0x15161f;
const TOOTH: u32 = 0xffffff;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => mayor(m, puffs, p, act),
        Role::Elite(_) => secretary(m, p, act),
        Role::Minion(_) => zombie(m, p, act, breed(p.role, p.id).0),
        Role::Target(_) => petition(m, p, act.t),
        _ => return false,
    }
    true
}
/// Tall and slim, in a navy suit without a tie, with a smile that was elected on its own.
fn mayor(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let gone = fallen(p);
    let alive = p.dead == 0;
    let step = if p.moving && alive {
        (t * 7.).sin()
    } else {
        0.
    };
    let mut root = Pose::stand(p.p, p.height, p.dir);
    if !alive {
        // Recalled: a stage hook takes him away backwards, still smiling.
        let pull = (gone * 1.6 - 0.35).max(0.);
        root = root.of(Pose::at(-14. * pull * pull, 0., 0.).pitch(-0.5 * (gone * 3.).min(1.)));
    }
    let root = root.grow(2.3);
    let wave = 0.3 * (t * 6.).sin();
    let arms = match if alive { p.slot } else { HOMES } {
        THROW => [(0.3, 0.4), (0., -0.9 + 1.2 * (t * 7.).sin())],
        SPEECH => [(0.5, -0.3 + wave), (0.05, 0.2)],
        RIBBON => [(-0.25, 0.1), (-0.25, 0.1)],
        HOMES => [(0.5, -1.2 + wave * 0.4), (0.5, -1.2 - wave * 0.4)],
        // One thumb up for the camera.
        _ => [(0.1, 1.2 + 0.5 * step), (0.3, 0.15)],
    };
    let f = Folk {
        skin: 0xe8b894,
        hair: 0x4c3626,
        top: NAVY,
        legs: NAVY,
        shoes: 0x5c3820,
    };
    let s = Stance {
        bend: 0.04,
        // Chin up, so the cameras above get his good side.
        nod: -0.42 + 0.04 * (t * 5.).sin(),
        arms,
        step,
    };
    let j = body(m, &root, f, s, white);
    // White shirt, open at the neck, between the lapels. A flag pin of the city.
    slab(
        m,
        &j.torso,
        [0.15, 0., 0.43],
        [0.05, 0.17, 0.46],
        paint(0xf8f8fa),
    );
    slab(
        m,
        &j.torso,
        [0.17, 0., 0.62],
        [0.05, 0.09, 0.09],
        paint(f.skin),
    );
    for y in [-1., 1.] {
        let lapel = j.torso.of(Pose::at(0.17, y * 0.12, 0.46).roll(y * 0.2));
        slab(m, &lapel, [0.; 3], [0.05, 0.09, 0.36], paint(0x28407c));
        slab(
            m,
            &j.torso,
            [0.07, y * 0.1, 0.69],
            [0.18, 0.1, 0.09],
            paint(0xf8f8fa),
        );
        slab(
            m,
            &j.torso,
            [0., y * 0.13, -0.02],
            [0.33, 0.24, 0.2],
            paint(NAVY),
        );
    }
    slab(
        m,
        &j.torso,
        [0.205, 0.16, 0.54],
        [0.02, 0.09, 0.03],
        0x2f6cff,
    );
    slab(m, &j.torso, [0.205, 0.16, 0.51], [0.02, 0.09, 0.03], RED);
    slab(
        m,
        &j.torso,
        [0.215, 0.16, 0.525],
        [0.02, 0.035, 0.035],
        GOLD,
    );
    face(m, &j.head.grow(1.32), t, alive, white);
    match p.slot {
        SPEECH if alive => {
            let mic = j.hands[1].of(Pose::at(0.05, 0., 0.05).pitch(-0.9));
            slab(m, &mic, [0.1, 0., 0.], [0.3, 0.07, 0.07], INK);
            slab(m, &mic, [0.29, 0., 0.], [0.13, 0.13, 0.13], 0x8c929c);
            // Hot air, and plenty of it.
            for i in 0..4 {
                let u = (t * 1.1 + i as f32 / 4.).fract();
                let at = p.p + p.dir * (0.8 + 2.2 * u);
                particle(puffs, at, 3.8 + 0.6 * u, 0.4 + u, 0.5 * (1. - u), 0.);
            }
        }
        RIBBON if alive => scissors(m, &j.torso.of(Pose::at(0.75, 0., 0.42)), 1.3, t, white),
        _ => {}
    }
    if !alive {
        // The hook around his waist, with a very long handle.
        let hook = root.of(Pose::at(0., 0., 1.15));
        slab(m, &hook, [0.24, 0., 0.], [0.09, 0.7, 0.09], 0xb87838);
        for y in [-0.32, 0.32] {
            slab(m, &hook, [0., y, 0.], [0.5, 0.09, 0.09], 0xb87838);
        }
        slab(m, &hook, [-3.2, 0.32, 0.], [6., 0.09, 0.09], 0xb87838);
    }
}
/// A long friendly face: side parting, heavy brows, blue eyes and all of the teeth.
fn face(m: &mut Mesh, h: &Pose, t: f32, alive: bool, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let (skin, hair, grey) = (0xe8b894, 0x4c3626, 0x82705e);
    slab(m, h, [0.03, 0., 0.02], [0.27, 0.23, 0.14], paint(skin));
    slab(m, h, [0.15, 0., -0.02], [0.08, 0.13, 0.08], paint(skin));
    // Short on the sides where it is going grey, swept up and over on top.
    for y in [-0.155, 0.155] {
        slab(m, h, [-0.05, y, 0.24], [0.22, 0.035, 0.22], paint(grey));
        slab(m, h, [0.01, y * 1.1, 0.16], [0.07, 0.05, 0.11], paint(skin));
    }
    slab(m, h, [-0.14, 0., 0.2], [0.08, 0.3, 0.32], paint(hair));
    slab(m, h, [-0.03, 0., 0.355], [0.3, 0.3, 0.06], paint(hair));
    let quiff = h.of(Pose::at(0.11, -0.03, 0.375).pitch(-0.35).roll(-0.14));
    slab(m, &quiff, [0.; 3], [0.13, 0.26, 0.075], paint(hair));
    for y in [-1., 1.] {
        slab(
            m,
            h,
            [0.18, y * 0.075, 0.235],
            [0.02, 0.085, 0.05],
            0xffffff,
        );
        let look = 0.012 * (t * 1.7).sin();
        slab(
            m,
            h,
            [0.19, y * 0.072 + look, 0.235],
            [0.02, 0.042, 0.048],
            0x3a78c8,
        );
        let brow = h.of(Pose::at(0.19, y * 0.078, 0.292).roll(y * 0.1));
        slab(m, &brow, [0.; 3], [0.035, 0.11, 0.028], paint(hair));
        // Laughter lines.
        let line = h.of(Pose::at(0.182, y * 0.115, 0.1).roll(y * 0.35));
        slab(m, &line, [0.; 3], [0.015, 0.014, 0.1], paint(0xb8805c));
    }
    slab(
        m,
        h,
        [0.215, 0., 0.155],
        [0.07, 0.055, 0.11],
        paint(0xe0a884),
    );
    // The smile never stops, not even for the hook.
    let open = if alive {
        0.02 * (t * 9.).sin().max(0.)
    } else {
        0.03
    };
    slab(m, h, [0.183, 0., 0.05], [0.02, 0.2, 0.09 + open], 0xa86850);
    m.glow(|m| slab(m, h, [0.195, 0., 0.062], [0.02, 0.17, 0.05], TOOTH));
    for y in [-0.105, 0.105] {
        slab(m, h, [0.183, y, 0.085], [0.02, 0.035, 0.05], 0xa86850);
    }
    if alive && (t * 0.6).fract() < 0.12 {
        let star = h.of(Pose::at(0.24, 0.06, 0.07));
        m.glow(|m| {
            slab(m, &star, [0.; 3], [0.02, 0.22, 0.025], TOOTH);
            slab(m, &star, [0.; 3], [0.02, 0.025, 0.22], TOOTH);
        });
    }
}
/// Ceremonial scissors, `size` long, opening along x.
fn scissors(m: &mut Mesh, p: &Pose, size: f32, t: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let p = p.grow(size);
    let open = 0.12 + 0.34 * (t * 7.).sin().abs();
    for s in [-1., 1.] {
        let blade = p.of(Pose::at(0., 0., 0.).yaw(s * open));
        slab(
            m,
            &blade,
            [0.62, 0., 0.02 * s],
            [1.2, 0.17, 0.05],
            paint(0xdfe6ee),
        );
        slab(
            m,
            &blade,
            [-0.3, 0., 0.02 * s],
            [0.4, 0.11, 0.08],
            paint(GOLD),
        );
        for (x, y, a, b) in [
            (-0.5, 0., 0.1, 0.34),
            (-0.82, 0., 0.1, 0.34),
            (-0.66, 0.16, 0.36, 0.1),
            (-0.66, -0.16, 0.36, 0.1),
        ] {
            slab(m, &blade, [x, y - s * 0.12, 0.], [a, b, 0.1], paint(GOLD));
        }
    }
    slab(m, &p, [0.; 3], [0.14, 0.14, 0.14], paint(0xb88a10));
}
/// Long dark hair, a bright blazer covered in passwords, and the stamp that decides.
fn secretary(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let gone = fallen(p);
    let step = if p.moving && gone == 0. {
        (t * 8.5).sin()
    } else {
        0.
    };
    let mut root = Pose::stand(p.p, p.height, p.dir);
    if gone > 0. {
        root = root.of(Pose::at(0., 0., 0.15 * gone).pitch(-(gone * 4.).min(1.5)));
    }
    let root = root.grow(1.36);
    let slam = (t * 5.).sin();
    let blazer = 0x2456c8;
    let f = Folk {
        skin: 0xecc0a0,
        hair: 0x3a2218,
        top: blazer,
        legs: 0x20242e,
        shoes: 0x15161f,
    };
    let s = Stance {
        bend: 0.08,
        nod: -0.4,
        arms: [(0.35, 0.35), (0.1, -0.7 + 0.8 * slam)],
        step,
    };
    let j = body(m, &root, f, s, white);
    slab(
        m,
        &j.torso,
        [0.15, 0., 0.48],
        [0.05, 0.14, 0.36],
        paint(0xf6f2ea),
    );
    slab(
        m,
        &j.torso,
        [0., 0., 0.04],
        [0.33, 0.48, 0.2],
        paint(blazer),
    );
    for y in [-1., 1.] {
        let lapel = j.torso.of(Pose::at(0.17, y * 0.11, 0.47).roll(y * 0.2));
        slab(m, &lapel, [0.; 3], [0.05, 0.08, 0.34], paint(0x1a429c));
    }
    // The passwords are on sticky notes, front and back, where they are safe.
    for (i, (y, z)) in [
        (-0.2, 0.3),
        (0.2, 0.36),
        (0.19, 0.12),
        (-0.18, 0.08),
        (0.02, 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        for x in [0.2, -0.2] {
            let note = j
                .torso
                .of(Pose::at(x, y, z).roll(0.3 * (i as f32 * 2.).sin()));
            let k = [0xffe94a, 0xff8ad0, 0x9cf06a][i % 3];
            slab(m, &note, [0.; 3], [0.02, 0.13, 0.13], paint(k));
            for line in [-0.025, 0.025] {
                slab(m, &note, [0., 0., line], [0.03, 0.09, 0.016], INK);
            }
        }
    }
    // Face, then hair parted in the middle and down over the shoulders.
    let h = j.head.grow(1.22);
    slab(m, &h, [0.05, 0., 0.02], [0.23, 0.2, 0.1], paint(f.skin));
    for y in [-1., 1.] {
        slab(m, &h, [0.18, y * 0.075, 0.22], [0.02, 0.08, 0.05], 0xffffff);
        slab(
            m,
            &h,
            [0.19, y * 0.075, 0.22],
            [0.02, 0.042, 0.05],
            0x4a3020,
        );
        let brow = h.of(Pose::at(0.188, y * 0.08, 0.275).roll(y * 0.22));
        slab(m, &brow, [0.; 3], [0.03, 0.1, 0.022], paint(f.hair));
        slab(
            m,
            &h,
            [0.02, y * 0.175, 0.12],
            [0.25, 0.09, 0.44],
            paint(f.hair),
        );
        slab(
            m,
            &h,
            [0.02, y * 0.19, -0.16],
            [0.2, 0.12, 0.26],
            paint(0x52301f),
        );
        let part = h.of(Pose::at(0.1, y * 0.09, 0.36).roll(y * -0.3));
        slab(m, &part, [0.; 3], [0.2, 0.19, 0.07], paint(f.hair));
    }
    slab(m, &h, [-0.1, 0., 0.13], [0.18, 0.36, 0.56], paint(f.hair));
    slab(
        m,
        &h,
        [-0.12, 0., -0.2],
        [0.14, 0.38, 0.22],
        paint(0x52301f),
    );
    slab(m, &h, [0.185, 0., 0.055], [0.02, 0.13, 0.045], 0xc02c44);
    slab(m, &h, [0.195, 0., 0.065], [0.02, 0.1, 0.018], TOOTH);
    // The list in one hand, the stamp in the other.
    let list = j.hands[0].of(Pose::at(0.1, 0., 0.1).pitch(-0.5));
    slab(m, &list, [0., 0., 0.1], [0.04, 0.4, 0.52], paint(0x8a5a34));
    slab(m, &list, [0.03, 0., 0.09], [0.03, 0.34, 0.44], 0xf8f6ee);
    for i in 0..4 {
        let z = 0.23 - 0.1 * i as f32;
        slab(m, &list, [0.05, 0., z], [0.01, 0.26, 0.03], INK);
        slab(m, &list, [0.055, 0., z], [0.01, 0.3, 0.02], RED);
    }
    let stamp = j.hands[1].of(Pose::at(0.1, 0., 0.));
    slab(
        m,
        &stamp,
        [0.05, 0., 0.],
        [0.7, 0.11, 0.11],
        paint(0xb5713a),
    );
    slab(m, &stamp, [0.5, 0., 0.], [0.3, 0.62, 0.42], paint(0x6b2a1c));
    slab(m, &stamp, [0.68, 0., 0.], [0.08, 0.66, 0.46], paint(RED));
}
/// A clipboard on a post. Every signature counts.
fn petition(m: &mut Mesh, p: &Player, t: f32) {
    let bob = 0.1 * (t * 2.4 + p.id as f32).sin();
    m.drum(p.p, 0.03, 0.08, 0.6, 0x5a4a30, 20);
    // Turned to the camera and leaning back.
    let stand = Pose::stand(p.p, 1.35 + bob, V(-0.6, 0.8)).pitch(-0.45);
    slab(m, &stand, [0., 0., 0.35], [0.1, 1.5, 1.8], 0x9a6434);
    slab(m, &stand, [0.07, 0., 0.28], [0.05, 1.3, 1.5], 0xfbf8ee);
    slab(m, &stand, [0.09, 0., 1.17], [0.12, 0.6, 0.2], 0xb8bec8);
    for i in 0..4 {
        let z = 0.38 - 0.24 * i as f32;
        slab(m, &stand, [0.1, 0.1, z], [0.02, 0.8, 0.05], 0x3c5ca8);
        slab(m, &stand, [0.1, -0.48, z], [0.02, 0.11, 0.11], RED);
    }
    text(m, "RECALL", 0.032, RED, |u, v| {
        stand.point([0.11, -u, 0.8 + v])
    });
    let pen = stand.of(Pose::at(0.25, -0.5, 0.2 + 0.1 * (t * 5.).sin()).roll(-0.6));
    slab(m, &pen, [0., 0., 0.3], [0.09, 0.09, 0.7], 0x2456c8);
    m.glow(|m| {
        m.ring(p.p, 0.06, COLLECT * 0.85, 0.1, GOLD, 36);
        for i in 0..3 {
            let v = V(COLLECT * 0.85, 0.).rot(t * 1.4 + i as f32 * TAU / 3.);
            m.line(p.p + v, p.p + v * 0.45, 0.07, 0.12, 0xffe48a);
        }
    });
}
/// Words on the floor that read upright for the viewer.
fn verdict(m: &mut Mesh, at: V, words: &str, px: f32, k: u32) {
    m.glow(|m| {
        text(m, words, px, k, |x, y| {
            pt(at + V(0.8, 0.6) * x + V(0.6, -0.8) * y, 0.12)
        });
    });
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match (b.kind, b.style) {
        (BEAM, _) => ribbon(m, b, u, t),
        (_, HOME) => home(m, puffs, b, u),
        (_, STAMP) => {
            if u < 1.9 {
                let h = if u < 1. {
                    7. * (1. - u.powi(3))
                } else {
                    (u - 1.) * 7.
                };
                m.drum(b.end, h + 0.05, 0.12, b.size * 0.62, RED, 24);
                m.drum(b.end, h + 0.15, 0.4, b.size * 0.58, 0x6b2a1c, 24);
                m.drum(b.end, h + 0.5, 1.2, 0.35, 0xb5713a, 14);
                m.drum(b.end, h + 1.6, 0.5, 0.6, 0xb5713a, 16);
            }
            if u >= 1. {
                verdict(m, b.end, "VOID", 0.17, RED);
            }
        }
        _ => {}
    }
}
/// Red satin along the lane. The scissors come down it when it strikes.
fn ribbon(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let (way, far) = (lane.unit(), lane.len());
    let side = V(-way.1, way.0);
    let cut = if u < 1. { 0. } else { (u - 1.) * far };
    let n = 16;
    for i in 0..n {
        let (a, z) = (far * i as f32 / n as f32, far * (i + 1) as f32 / n as f32);
        if z < cut {
            continue;
        }
        let sag = |x: f32| 0.55 + 0.12 * (x * 0.9 + t * 4.).sin();
        let p = |x: f32, s: f32| pt(b.p + way * x + side * (s * 0.45), sag(x) + 0.12 * s);
        let k = if i % 2 == 0 { RED } else { 0xf03048 };
        m.quad([p(a, -1.), p(z, -1.), p(z, 1.), p(a, 1.)], k, 1.);
    }
    if u < 1. {
        // A bow at the far end.
        let bow = Pose::stand(b.end, 0.75, way * -1.);
        for s in [-1., 1.] {
            let loop_ = bow.of(Pose::at(0., s * 0.5, 0.1).roll(s * 0.5));
            slab(m, &loop_, [0.; 3], [0.18, 0.8, 0.5], RED);
        }
        slab(m, &bow, [0.05, 0., 0.], [0.24, 0.28, 0.32], 0xa80c20);
    } else if cut < far {
        let at = Pose::stand(b.p + way * cut, 0.75, way);
        scissors(m, &at, 1.7, t * 3., false);
    }
}
/// A tiny home, delivered from above.
fn home(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32) {
    let h = if u < 1. { 16. * (1. - u * u) } else { 0. };
    let sink = (u - 1.).max(0.);
    let size = b.size * 0.42 * (1. - 0.75 * sink);
    let p = Pose::stand(b.end, h, V(-0.6, 0.8)).grow(size);
    slab(m, &p, [0., 0., 0.6], [1.6, 1.7, 1.2], 0x58b0c0);
    slab(m, &p, [0.82, 0.3, 0.45], [0.06, 0.5, 0.9], 0xe8542c);
    m.glow(|m| slab(m, &p, [0.82, -0.42, 0.7], [0.06, 0.45, 0.4], 0xffe090));
    for s in [-1., 1.] {
        let roof = p.of(Pose::at(0., s * 0.5, 1.5).roll(s * -0.65));
        slab(m, &roof, [0.; 3], [1.9, 1.35, 0.12], 0x7a3c30);
    }
    slab(m, &p, [-0.4, 0.45, 1.85], [0.24, 0.24, 0.6], 0x9a5a44);
    if u >= 1. {
        for i in 0..8 {
            let v = V(b.size * (0.4 + 0.7 * sink), 0.).rot(i as f32 * TAU / 8.);
            particle(puffs, b.end + v, 0.5, 0.8 + sink, 0.9 * (1. - sink), 0.);
        }
    }
}
#[test]
fn a_full_horde_stays_cheap_to_draw() {
    let act = Act::default();
    let of = |role, id| {
        let p = Player {
            role,
            id,
            hp: 9,
            max: 9,
            ..Default::default()
        };
        let mut m = Mesh::default();
        assert!(figure(&mut m, &mut Mesh::default(), &p, &act));
        m.0.len() / 18
            + m.1
                .iter()
                .map(|i| models::range(i.model).1 as usize / 3)
                .sum::<usize>()
    };
    let horde: usize = (0..45).map(|id| of(Role::Minion(Level::Capitol), id)).sum();
    assert!(horde < 45 * 700, "{horde} triangles");
    assert!(of(Role::Boss(Level::Capitol), 1) < 12000);
}
