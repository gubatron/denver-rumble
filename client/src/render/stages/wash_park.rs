use super::art_museum::{STAR, rod};
use super::*;
use crate::render::comrade::print;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    blow,
    warn: 0xff2a50,
    ..PLAIN
};
// Must match the numbers in the server's stage of the same name.
const CITE: u32 = 1;
const MOW: u32 = 2;
const WATER: u32 = 3;
const STOMP: u32 = 4;
const BOIL: u32 = 5;

const RED: u32 = 0xe01f2d;
const INK: u32 = 0x15161c;
const PAPER: u32 = 0xfff6da;
const YELLOW: u32 = 0xffd23c;
const SKIN: u32 = 0xf3b48c;
const JET: u32 = 0x8fe8ff;
/// Towards the camera, for things that people should read.
const FRONT: V = V(-0.6, 0.8);

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => gnome(m, puffs, p, act),
        Role::Elite(_) => canoe(m, puffs, p, act),
        Role::Minion(_) => flamingo(m, p, act),
        Role::Target(_) => violation(m, p, act),
        _ => return false,
    }
    true
}
/// From 0 to 1 while an enemy falls.
fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    (1. - p.dead.min(RESPAWN) as f32 / RESPAWN as f32).clamp(0., 1.)
}
/// A garden gnome the size of a truck. The name says which one.
fn gnome(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let (treasurer, secretary) = (p.name == "Treasurer", p.name == "Secretary");
    let (hat, coat, beard) = if treasurer {
        (0xc79027, 0x502758, 0xe7d6b4)
    } else if secretary {
        (0x1d5287, 0xbeb49c, 0xaa4922)
    } else {
        (RED, 0x162c58, 0xe1d1bd)
    };
    let gone = fallen(p);
    let busy = p.load > 0 && p.dead == 0;
    // Pottery cannot bend its knees, so it rocks from foot to foot.
    let walk = p.moving && p.dead == 0 && !treasurer;
    let rock = if walk {
        0.13 * (t * 8.).sin()
    } else {
        0.02 * (t * 2.).sin()
    };
    let hop = if walk {
        0.22 * (t * 8.).cos().abs()
    } else {
        0.
    };
    let shake = if busy && treasurer {
        0.05 * (t * 50.).sin()
    } else {
        0.
    };
    let ground = Pose::stand(p.p, p.height, p.dir).pitch(-1.5 * (gone * 2.2).min(1.).powi(2));
    let seat = if treasurer { 0.75 } else { 0. };
    let root = ground
        .of(Pose::at(0., 0., hop + seat + shake))
        .roll(rock)
        .pitch(-0.1);
    if treasurer {
        mower(m, puffs, &ground, p, t, &paint);
    } else {
        for s in [-1., 1.] {
            rod(
                m,
                &root,
                ([0., s * 0.5, 0.2], 0.4),
                ([0., s * 0.5, 0.75], 0.45),
                paint(0x3b2a1e),
                10,
            );
            slab(
                m,
                &root,
                [0.3, s * 0.5, 0.2],
                [1.15, 0.66, 0.4],
                paint(0x2a1c14),
            );
        }
    }
    // Coat, belt and buckle.
    rod(
        m,
        &root,
        ([0., 0., 0.5], 1.22),
        ([0., 0., 1.1], 1.28),
        paint(coat),
        16,
    );
    rod(
        m,
        &root,
        ([0., 0., 1.1], 1.28),
        ([0., 0., 2.35], 0.8),
        paint(coat),
        16,
    );
    rod(
        m,
        &root,
        ([0., 0., 1.02], 1.33),
        ([0., 0., 1.26], 1.3),
        paint(INK),
        16,
    );
    slab(m, &root, [1.3, 0., 1.14], [0.12, 0.5, 0.4], paint(YELLOW));
    // Head, nose, cheeks and a very disappointed look.
    rod(
        m,
        &root,
        ([0.05, 0., 2.2], 0.76),
        ([0.05, 0., 2.95], 0.78),
        paint(SKIN),
        14,
    );
    let nose = root.of(Pose::at(0.86, 0., 2.55));
    rod(
        m,
        &nose,
        ([-0.1, 0., 0.], 0.26),
        ([0.12, 0., 0.], 0.3),
        paint(0xf08a72),
        10,
    );
    rod(
        m,
        &nose,
        ([0.12, 0., 0.], 0.3),
        ([0.3, 0., 0.], 0.12),
        paint(0xf08a72),
        10,
    );
    for s in [-1., 1.] {
        oval(
            m,
            &root,
            [0.622, s * 0.481, 2.52],
            [0.475, 0.45, 0.413],
            paint(0xcd7960),
        );
        oval(
            m,
            &root,
            [0.665, s * 0.339, 2.814],
            [0.25, 0.52, 0.471],
            paint(0x48222a),
        );
        oval(
            m,
            &root,
            [0.7, s * 0.33, 2.82],
            [0.22, 0.36, 0.34],
            paint(0xffeac5),
        );
        oval(
            m,
            &root,
            [0.8, s * 0.27, 2.8],
            [0.08, 0.17, 0.22],
            paint(INK),
        );
        // Crazed porcelain around the eyes, repaired with gold.
        for i in 0..3 {
            let split = root.of(Pose::at(
                0.75,
                s * (0.508 + i as f32 * 0.044),
                2.724 - i as f32 * 0.073,
            )
            .roll(s * if i == 1 { -0.21 } else { 0.87 }));
            cast(
                m,
                &split,
                Model::BILLET,
                [0.; 3],
                [0.036, 0.03, 0.126],
                paint(0xeeb35d),
            );
        }
        let brow = root.of(Pose::at(0.82, s * 0.36, 3.05)).roll(s * 0.42);
        oval(m, &brow, [0., 0., 0.], [0.16, 0.5, 0.15], paint(beard));
        // A mustache that droops over the beard.
        let hair = root.of(Pose::at(0.86, s * 0.32, 2.3)).roll(-s * 0.35);
        oval(m, &hair, [0., 0., 0.], [0.26, 0.72, 0.24], paint(beard));
    }
    // The beard is a wedge that hangs to the belt.
    let sway = 0.08 * (t * 3.).sin();
    rod(
        m,
        &root,
        ([0.32, 0., 2.42], 0.78),
        ([0.62, sway, 1.75], 0.72),
        paint(beard),
        10,
    );
    rod(
        m,
        &root,
        ([0.62, sway, 1.75], 0.72),
        ([1.12, sway * 2., 0.72], 0.06),
        paint(beard),
        10,
    );
    // The hat is half the gnome.
    let tip = [-0.8 + sway, sway * 2., 4.85];
    rod(
        m,
        &root,
        ([-0.14, 0., 3.02], 0.88),
        ([-0.18, 0., 3.2], 0.88),
        paint(hat),
        16,
    );
    rod(
        m,
        &root,
        ([-0.18, 0., 3.2], 0.82),
        ([-0.3, 0., 4.], 0.5),
        paint(hat),
        16,
    );
    rod(m, &root, ([-0.3, 0., 4.], 0.5), (tip, 0.04), paint(hat), 16);
    for i in -4..=4 {
        let u = i as f32 / 4.;
        let lock = root.of(
            Pose::at(1.038 - u * u * 0.36, 0.51 * u + sway, 1.63 + 0.235 * u * u)
                .roll(-0.427 * u)
                .pitch(-0.26),
        );
        tailor(
            m,
            &lock,
            [0.; 3],
            [0.56, 0.354, 1.48 - 0.55 * u * u],
            paint(if i % 2 == 0 {
                beard
            } else if secretary {
                0xdc7640
            } else {
                0xb2a490
            }),
        );
    }
    for s in [-1., 1.] {
        strap(
            m,
            &root.of(Pose::at(0.687, s * 0.787, 1.64)
                .yaw(s * 0.86)
                .pitch(-0.32)
                .grow(1.24)),
            0x48261d,
            act.hurt > 0.3,
        );
        oval(
            m,
            &root,
            [0., s * 0.94, 2.02],
            [0.89, 0.79, 0.73],
            paint(coat),
        );
    }
    rod(
        m,
        &root,
        ([-0.18, 0., 3.19], 0.891),
        ([-0.196, 0., 3.347], 0.784),
        paint(0x41271e),
        16,
    );
    for i in 0..16 {
        let at = root.of(Pose::at(-0.185, 0., 3.24).yaw(i as f32 * std::f32::consts::TAU / 16.));
        oval(
            m,
            &at,
            [0.865, 0., 0.],
            [0.069, 0.098, 0.081],
            paint(0xedb858),
        );
    }
    let badge = root.of(Pose::at(0., 0., 3.45)).pitch(-0.42);
    let ink = if hat == RED { YELLOW } else { RED };
    print(m, &badge, 0.72, 0.16, 0.7, &STAR, ink);
    let badge = root.of(Pose::at(0., 0., 3.45)).pitch(0.42);
    print(m, &badge, -0.98, 0.1, 0.7, &STAR, ink);

    // Arms, with the armband that makes it official.
    let raise = if busy { 1. } else { 0. };
    let left = if treasurer {
        [1.15, 0.5, 1.65]
    } else {
        [1.25, 0.95, 1.75]
    };
    let right = if treasurer {
        [1.15, -0.5, 1.65]
    } else {
        [0.9, -1.45, 1.6 + raise * (0.9 + 0.35 * (t * 16.).sin())]
    };
    for (s, hand) in [(1., left), (-1., right)] {
        let from = [0., s * 0.75, 2.05];
        let elbow = [0.35, s * 1.35, 1.6 + if s < 0. { raise * 0.4 } else { 0. }];
        rod(m, &root, (from, 0.34), (elbow, 0.33), paint(coat), 9);
        rod(m, &root, (elbow, 0.33), (hand, 0.27), paint(coat), 9);
        grasp(
            m,
            &root
                .of(Pose {
                    o: hand,
                    ..Pose::HOME
                })
                .grow(0.52),
            s,
            paint(0xe0c69e),
        );
        if s > 0. {
            let at = |u: f32| std::array::from_fn(|i| from[i] + (elbow[i] - from[i]) * u);
            rod(m, &root, (at(0.45), 0.41), (at(0.95), 0.41), paint(RED), 9);
        }
    }
    if secretary {
        // The sprinkler sits on the hat, where everyone can admire it.
        let spin = t * if busy { 9. } else { 1.2 };
        let head = root.of(Pose::at(tip[0], tip[1], tip[2])).yaw(spin);
        rod(
            m,
            &head,
            ([0., 0., -0.25], 0.16),
            ([0., 0., 0.25], 0.14),
            paint(0x8a949c),
            8,
        );
        slab(m, &head, [0., 0., 0.28], [2.6, 0.2, 0.2], paint(YELLOW));
        for s in [-1., 1.] {
            slab(
                m,
                &head,
                [s * 1.3, 0., 0.34],
                [0.26, 0.36, 0.36],
                paint(RED),
            );
            if busy {
                for i in 0..4 {
                    let u = (t * 3. + i as f32 / 4.).fract();
                    let q = head.point([s * (1.4 + u * 2.6), 0., 0.4 + u * 1.1 - u * u * 3.6]);
                    m.glow(|m| m.oriented(q, [0.16; 3], JET, p.dir));
                }
            }
        }
        // And a watering can for the delicate cases.
        let can = root.of(Pose::at(left[0] + 0.2, left[1], left[2] - 0.4));
        rod(
            m,
            &can,
            ([0., 0., -0.4], 0.36),
            ([0., 0., 0.2], 0.3),
            paint(0x35b86a),
            10,
        );
        rod(
            m,
            &can,
            ([0.2, 0., -0.2], 0.09),
            ([0.95, 0., 0.3], 0.07),
            paint(0x35b86a),
            6,
        );
        rod(
            m,
            &can,
            ([0.9, 0., 0.27], 0.08),
            ([1.02, 0., 0.36], 0.2),
            paint(YELLOW),
            8,
        );
    } else if !treasurer {
        // Clipboard and pen.
        let board = root
            .of(Pose::at(left[0] + 0.25, left[1] - 0.35, left[2] + 0.3))
            .pitch(-0.35);
        slab(m, &board, [0., 0., 0.], [0.1, 1.15, 1.5], paint(0x9a6232));
        for x in [-0.06, 0.06] {
            slab(m, &board, [x, 0., -0.06], [0.03, 0.98, 1.26], paint(PAPER));
            for i in 0..4 {
                slab(
                    m,
                    &board,
                    [x * 1.4, 0.05, 0.3 - i as f32 * 0.24],
                    [0.02, 0.7, 0.07],
                    INK,
                );
            }
        }
        slab(
            m,
            &board,
            [0., 0., 0.74],
            [0.2, 0.46, 0.18],
            paint(0x8a949c),
        );
        let pen = root.of(Pose::at(right[0], right[1], right[2]));
        rod(
            m,
            &pen,
            ([0.1, 0., -0.2], 0.03),
            ([0.24, 0., 0.05], 0.13),
            paint(INK),
            7,
        );
        rod(
            m,
            &pen,
            ([0.24, 0., 0.05], 0.13),
            ([-0.3, 0., 1.3], 0.13),
            paint(YELLOW),
            7,
        );
        rod(
            m,
            &pen,
            ([-0.3, 0., 1.3], 0.14),
            ([-0.38, 0., 1.5], 0.14),
            paint(0xff6f8a),
            7,
        );
    }
    if p.dead > 0 {
        // Pottery breaks.
        for i in 0..10 {
            let a = V(1. + gone * 4., 0.).rot(i as f32 * 2.4);
            let h = 0.2 + 5. * gone * (0.8 - gone).max(0.) + (i % 3) as f32 * 0.1;
            let k = [hat, coat, beard, SKIN][i % 4];
            m.oriented(
                pt(p.p + a, h),
                [0.5, 0.12, 0.4],
                k,
                V(1., 0.).rot(i as f32 + gone * 6.),
            );
        }
        for i in 0..4 {
            let a = V(1.2, 0.).rot(i as f32 * 1.6);
            puff(puffs, p.p + a, 0.6 + gone, 1., 0.5 * (1. - gone));
        }
    }
}
/// The Treasurer's ride: red deck, fat tires and a blade that shows too much.
fn mower(
    m: &mut Mesh,
    puffs: &mut Mesh,
    at: &Pose,
    p: &Player,
    t: f32,
    paint: &dyn Fn(u32) -> u32,
) {
    let driving = p.moving && p.dead == 0;
    let hot = p.load > 0 && p.dead == 0;
    slab(m, at, [0.1, 0., 0.62], [3., 1.5, 0.35], paint(RED));
    slab(m, at, [1.35, 0., 1.02], [1.2, 1.25, 0.6], paint(RED));
    slab(m, at, [1.97, 0., 1.], [0.08, 1., 0.4], paint(INK));
    for s in [-1., 1.] {
        m.glow(|m| slab(m, at, [2., s * 0.42, 1.08], [0.08, 0.24, 0.2], 0xfff1a0));
        for (x, r, w) in [(-1., 0.72, 0.5), (1.45, 0.45, 0.36)] {
            let hub = [x, s * 0.95, r];
            let rim = |y: f32| [x, s * (0.95 + y), r];
            rod(m, at, (hub, r), (rim(w), r), paint(0x22242a), 14);
            rod(
                m,
                at,
                (rim(w), r * 0.5),
                (rim(w + 0.04), r * 0.5),
                paint(YELLOW),
                10,
            );
            // A spoke, so that the wheel is seen to turn.
            let roll =
                at.of(Pose::at(x, s * (0.97 + w), r))
                    .pitch(if driving { t * 20. } else { 0.5 });
            slab(
                m,
                &roll,
                [0., s * 0.04, 0.],
                [r * 1.5, 0.05, 0.14],
                paint(0x22242a),
            );
        }
        // Blades stick out on both sides.
        let blade = at
            .of(Pose::at(0.3, s * 1.15, 0.22))
            .yaw(t * if driving || hot { 26. } else { 3. } * s);
        rod(
            m,
            &blade,
            ([0., 0., -0.08], 0.85),
            ([0., 0., 0.06], 0.8),
            paint(YELLOW),
            14,
        );
        slab(m, &blade, [0., 0., 0.12], [2.1, 0.2, 0.06], paint(0xdfe8ee));
        slab(m, &blade, [0., 0., 0.12], [0.2, 2.1, 0.06], paint(0xdfe8ee));
    }
    rod(
        m,
        at,
        ([0.9, 0., 1.2], 0.07),
        ([1.2, 0., 2.2], 0.07),
        paint(INK),
        6,
    );
    rod(
        m,
        at,
        ([1.17, 0., 2.15], 0.5),
        ([1.2, 0., 2.24], 0.5),
        paint(INK),
        12,
    );
    // An exhaust pipe, and the money bag behind the seat.
    rod(
        m,
        at,
        ([1.5, -0.5, 1.2], 0.09),
        ([1.4, -0.5, 1.95], 0.11),
        paint(0x8a949c),
        7,
    );
    rod(
        m,
        at,
        ([-1.45, 0., 0.7], 0.55),
        ([-1.5, 0., 1.4], 0.62),
        paint(0xc9a86a),
        10,
    );
    rod(
        m,
        at,
        ([-1.5, 0., 1.4], 0.62),
        ([-1.5, 0., 1.85], 0.18),
        paint(0xc9a86a),
        10,
    );
    rod(
        m,
        at,
        ([-1.5, 0., 1.8], 0.14),
        ([-1.5, 0., 2.1], 0.34),
        paint(0xc9a86a),
        8,
    );
    if hot || driving {
        let pipe = p.p + p.dir * 1.4 + V(-p.dir.1, p.dir.0) * -0.5;
        for i in 0..3 {
            let u = (t * 2.2 + i as f32 / 3.).fract();
            puff(
                puffs,
                pipe - p.dir * u,
                2.1 + u * 1.5,
                0.25 + u * 0.5,
                0.6 * (1. - u),
            );
        }
    }
    if driving {
        // Clippings and unpaid fines.
        for i in 0..12 {
            let u = (t * 2.6 + i as f32 * 0.37).fract();
            let s = if i % 2 == 0 { 1. } else { -1. };
            let q = at.point([-1.2 - u * 3., s * (1. + u * 1.4), 0.3 + 3.2 * u * (1. - u)]);
            let k = if i % 3 == 0 { PAPER } else { 0x4f9a35 };
            let size = if i % 3 == 0 {
                [0.36, 0.04, 0.24]
            } else {
                [0.14, 0.08, 0.14]
            };
            m.oriented(q, size, k, V(1., 0.).rot(i as f32 + t * 7.));
        }
    }
}
/// A pale paddler who still circles his lake, wherever the lake is tonight.
fn canoe(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let gone = fallen(p);
    let sink = gone * 1.6;
    let boat = Pose::stand(p.p, p.height - sink + 0.07 * (t * 2.6).sin(), p.dir)
        .roll(0.07 * (t * 2.).sin())
        .pitch(-0.05);
    // Nine ribs from stern to bow, joined into a hull.
    let rib = |i: usize| {
        let u = i as f32 / 4. - 1.;
        let wide = 0.78 * (1. - u * u).max(0.).powf(0.6) + 0.03;
        let rim = 0.72 + 0.62 * u.abs().powi(4);
        let x = u * 2.35;
        [
            [x, wide, rim],
            [x * 0.97, wide * 0.72, 0.2 + 0.2 * u * u],
            [x * 0.94, 0., 0.04 + 0.26 * u * u],
            [x * 0.97, -wide * 0.72, 0.2 + 0.2 * u * u],
            [x, -wide, rim],
        ]
    };
    for i in 0..8 {
        let (a, b) = (rib(i), rib(i + 1));
        for j in 0..4 {
            let k = if j == 0 || j == 3 { 0x9fe9e4 } else { 0x4fa6b0 };
            m.quad(
                [a[j], a[j + 1], b[j + 1], b[j]].map(|q| boat.point(q)),
                paint(k),
                1.,
            );
        }
        for j in [0, 4] {
            rod(m, &boat, (a[j], 0.075), (b[j], 0.075), paint(0xf2fffb), 5);
        }
    }
    for x in [-1.1, 1.1] {
        slab(m, &boat, [x, 0., 0.62], [0.26, 1.2, 0.08], paint(0xdff7f2));
    }
    // The old-fashioned striped bathing suit.
    let lean = 0.14 * (t * 3.2).sin();
    let man = boat
        .of(Pose::at(-0.25, 0., 0.45))
        .roll(lean)
        .pitch(-0.08)
        .grow(1.3);
    for i in 0..5 {
        let z = 0.15 + i as f32 * 0.19;
        let k = [0x542033, 0xe3c99d][i % 2];
        tailor(m, &man, [0., 0., z], [0.46, 0.74, 0.19], paint(k));
    }
    let skin = paint(0xa6b696);
    oval(m, &man, [0.04, 0., 1.36], [0.44, 0.46, 0.5], skin);
    slab(
        m,
        &man,
        [-0.06, 0., 1.64],
        [0.52, 0.54, 0.16],
        paint(0x493037),
    );
    slab(
        m,
        &man,
        [-0.2, 0., 1.46],
        [0.2, 0.54, 0.34],
        paint(0x493037),
    );
    m.glow(|m| {
        for y in [-0.12, 0.12] {
            slab(m, &man, [0.27, y, 1.4], [0.03, 0.11, 0.13], 0xffffff);
        }
    });
    slab(m, &man, [0.27, 0., 1.2], [0.03, 0.12, 0.05], 0x2a5f6a);
    for side in [-1., 1.] {
        oval(
            m,
            &man,
            [0.221, side * 0.109, 1.4],
            [0.119, 0.186, 0.181],
            paint(0x361927),
        );
        let whisker = man.of(Pose::at(0.272, side * 0.109, 1.261).roll(-side * 0.37));
        oval(m, &whisker, [0.; 3], [0.082, 0.296, 0.091], paint(0x362224));
        for i in 0..3 {
            let lock = man.of(Pose::at(0.131 - 0.076 * i as f32, side * 0.223, 1.369).pitch(0.31));
            tailor(m, &lock, [0.; 3], [0.109, 0.106, 0.409], paint(0x483733));
        }
    }
    oval(m, &man, [0.259, 0., 1.343], [0.123, 0.09, 0.141], skin);
    // Paddle on one side, then the other.
    let beat = (t * 3.2).sin();
    let grip = [0.45, beat * 0.2, 1.05];
    let blade = [
        0.75 + 0.5 * (t * 6.4).cos(),
        beat * 1.45,
        0.1 + (1. - beat.abs()) * 0.8,
    ];
    let top = std::array::from_fn(|i| grip[i] - (blade[i] - grip[i]) * 0.5);
    rod(m, &man, (top, 0.06), (blade, 0.06), paint(0xf0d9a0), 6);
    let end = std::array::from_fn(|i| blade[i] + (blade[i] - grip[i]) * 0.32);
    rod(m, &man, (blade, 0.12), (end, 0.2), paint(0xf0d9a0), 5);
    for s in [-1., 1.] {
        let hand = if s * beat > 0. { grip } else { top };
        rod(m, &man, ([0., s * 0.38, 0.92], 0.12), (hand, 0.09), skin, 6);
    }
    // A lantern in the bow lights his way.
    rod(
        m,
        &boat,
        ([2., 0., 1.1], 0.04),
        ([2.15, 0., 1.75], 0.04),
        paint(0x2a5f6a),
        5,
    );
    m.glow(|m| slab(m, &boat, [2.2, 0., 1.55], [0.24, 0.24, 0.3], 0xffe9a0));
    // Water where there is none.
    if p.dead == 0 {
        for i in 0..3 {
            let u = (t * 0.7 + i as f32 / 3.).fract();
            m.ring(
                p.p,
                0.05,
                1.1 + u * 1.9,
                0.1 * (1. - u) + 0.02,
                0x7fe6ee,
                30,
            );
        }
    }
    for i in 0..6 {
        let u = (t * 0.6 + i as f32 / 6.).fract();
        let s = if i % 2 == 0 { 1. } else { -1. };
        let side = V(-p.dir.1, p.dir.0) * (s * (0.6 + u));
        puff(
            puffs,
            p.p - p.dir * (u * 3. - 1.) + side,
            0.3 + u * 0.4,
            0.5 + u * 0.5,
            0.3 * (1. - u),
        );
    }
}
/// Pink, plastic and full of class anger.
fn flamingo(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.6;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    const PINK: u32 = 0xd34b60;
    let gone = fallen(p);
    let stride = if p.dead == 0 && p.moving {
        (t * 14.).sin()
    } else {
        0.
    };
    let root = Pose::stand(p.p, p.height, p.dir).roll(1.5 * (gone * 2.5).min(1.));
    for s in [-1., 1.] {
        let x = stride * s * 0.42;
        rod(
            m,
            &root,
            ([0., s * 0.14, 1.], 0.045),
            ([x, s * 0.16, 0.03], 0.045),
            paint(0xf4c13a),
            5,
        );
        slab(
            m,
            &root,
            [x + 0.12, s * 0.16, 0.04],
            [0.34, 0.16, 0.06],
            paint(0xf4c13a),
        );
    }
    let body = root
        .of(Pose::at(0., 0., 1.12 + 0.07 * stride.abs()))
        .pitch(0.05);
    rod(
        m,
        &body,
        ([-0.75, 0., 0.14], 0.05),
        ([-0.2, 0., 0.02], 0.36),
        paint(PINK),
        9,
    );
    rod(
        m,
        &body,
        ([-0.2, 0., 0.02], 0.36),
        ([0.28, 0., 0.], 0.34),
        paint(PINK),
        9,
    );
    rod(
        m,
        &body,
        ([0.28, 0., 0.], 0.34),
        ([0.5, 0., 0.12], 0.13),
        paint(PINK),
        9,
    );
    for s in [-1., 1.] {
        let wing = body
            .of(Pose::at(-0.12, s * 0.34, 0.1))
            .roll(s * (0.2 + 0.25 * (t * 14.).sin()));
        plumage(
            m,
            &wing.of(Pose::at(-0.047, s * 0.098, 0.).pitch(0.68)),
            [0x75203c, 0xed8562],
            act.hurt > 0.3,
        );
        oval(
            m,
            &wing,
            [0., s * 0.05, 0.],
            [0.7, 0.1, 0.4],
            paint(0xf03c8c),
        );
    }
    // The neck makes an S, and the peck comes from the top of it.
    let peck = 0.14 * (t * 9.).sin();
    let neck = [
        [0.42, 0., 0.1],
        [0.66, 0., 0.38],
        [0.46, 0., 0.72],
        [0.6 + peck, 0., 1.],
    ];
    for i in 0..3 {
        rod(
            m,
            &body,
            (neck[i], 0.115),
            (neck[i + 1], 0.115),
            paint(PINK),
            7,
        );
    }
    let head = body.of(Pose::at(0.68 + peck, 0., 1.03)).pitch(0.25);
    slab(m, &head, [0., 0., 0.], [0.36, 0.28, 0.28], paint(PINK));
    slab(
        m,
        &head,
        [0.27, 0., -0.05],
        [0.24, 0.17, 0.16],
        paint(PAPER),
    );
    slab(m, &head, [0.42, 0., -0.13], [0.14, 0.15, 0.24], paint(INK));
    for s in [-1., 1.] {
        slab(
            m,
            &head,
            [0.05, s * 0.145, 0.05],
            [0.1, 0.02, 0.1],
            paint(0xffffff),
        );
        slab(m, &head, [0.07, s * 0.16, 0.05], [0.05, 0.02, 0.05], INK);
        slab(
            m,
            &head.pitch(0.5),
            [0.0, s * 0.15, 0.14],
            [0.2, 0.05, 0.05],
            INK,
        );
    }
    // A beret, for the cause.
    rod(
        m,
        &head,
        ([-0.04, 0., 0.13], 0.2),
        ([-0.06, 0.05, 0.25], 0.27),
        paint(RED),
        9,
    );
    m.glow(|m| slab(m, &head, [0.16, 0.04, 0.22], [0.04, 0.1, 0.1], YELLOW));
}
/// A yard sign against everything that parks are for.
fn violation(m: &mut Mesh, p: &Player, act: &Act) {
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let rattle = 0.05 * (act.t * 40.).sin() * act.hurt;
    let root = Pose::stand(p.p, p.height, FRONT).roll(rattle);
    for s in [-1., 1.] {
        rod(
            m,
            &root,
            ([0., s * 0.85, 0.], 0.1),
            ([0., s * 0.85, 1.4], 0.1),
            paint(0xf4f0e2),
            6,
        );
    }
    let board = root.of(Pose::at(0., 0., 2.2));
    slab(m, &board, [0., 0., 0.], [0.2, 2.7, 1.9], paint(RED));
    slab(m, &board, [0., 0., 0.], [0.26, 2.42, 1.62], paint(PAPER));
    slab(m, &board, [0., 0., 1.02], [0.36, 2.9, 0.18], paint(RED));
    if act.hurt <= 0.3 {
        let what = ["FUN", "BALL", "DOGS", "KITES", "NAPS"][p.id as usize % 5];
        for s in [-1., 1.] {
            let read = V(FRONT.1, -FRONT.0) * s;
            let at = p.p + FRONT * (0.15 * s);
            lettering(m, pt(at, 2.62), read, "NO", 0.1, RED);
            lettering(m, pt(at, 1.86), read, what, 0.075, INK);
        }
    }
    // The bylaws in full, on a chain of extra plates.
    slab(m, &root, [0., 0., 1.02], [0.14, 1.5, 0.3], paint(YELLOW));
    for x in [-0.08, 0.08] {
        slab(m, &root, [x, 0., 1.02], [0.02, 1.2, 0.07], INK);
    }
    m.ring(
        p.p,
        0.08,
        1.75 + 0.1 * (act.t * 5.).sin(),
        0.1,
        0xff2a50,
        36,
    );
}
/// `u` runs from 0 to 1 until it strikes, then to 2.
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let after = (u - 1.).max(0.);
    let y = b.end_h;
    match b.style {
        CITE => {
            // A ticket as large as a door flutters down and slaps the ground.
            let left = (1. - u).max(0.);
            let turn = b.end.0 * 3. + left * 5.;
            let h = y + 0.12 + 8. * left.powf(1.3);
            let f = FRONT.rot(0.3 * (turn).sin());
            let side = V(-f.1, f.0);
            let at = b.end + side * (left * 1.6 * (t * 5. + b.end.0).sin());
            let wide = b.size * 0.85;
            m.oriented(pt(at, h), [wide * 1.35, 0.07, wide], PAPER, f);
            m.oriented(
                pt(at - f * (wide * 0.52), h + 0.04),
                [wide * 0.28, 0.07, wide],
                RED,
                f,
            );
            for i in 0..3 {
                let q = at + f * (wide * (0.22 * i as f32 - 0.18));
                m.oriented(pt(q, h + 0.045), [0.14, 0.03, wide * 0.75], INK, f);
            }
            if after > 0. {
                m.ring(
                    b.end,
                    y + 0.12,
                    b.size * (0.9 + after * 0.4),
                    0.2 * (1. - after),
                    0xffe14a,
                    28,
                );
            }
        }
        MOW => {
            let way = b.end - b.p;
            let (d, long) = (way.unit(), way.len());
            let side = V(-d.1, d.0);
            if u < 1. {
                // Arrows run ahead of the mower.
                m.glow(|m| {
                    for i in 0..2 {
                        let far = (i as f32 * long * 0.5 + t * 7.) % long;
                        let tip = b.p + d * (far + 0.5);
                        for s in [-1., 1.] {
                            m.line(
                                tip,
                                tip - d * 0.9 + side * (s * 0.9),
                                y + 0.07,
                                0.2,
                                0xff2a50,
                            );
                        }
                    }
                });
            } else {
                // A fresh stripe in the lawn, and dust.
                let fade = 1. - after;
                m.line(b.p, b.end, y + 0.05, b.size * 1.7 * fade, 0xa9dc6a);
                for s in [-1., 1.] {
                    puff(
                        puffs,
                        b.p + side * (s * b.size * 0.7),
                        0.4 + after,
                        0.7 + after,
                        0.5 * fade,
                    );
                }
            }
        }
        WATER => {
            let way = b.end - b.p;
            let (d, long) = (way.unit(), way.len());
            let side = V(-d.1, d.0);
            // First drops along the lane, then the jet itself, knee high.
            let n = 10;
            for i in 0..n {
                let far = ((i as f32 + t * 6.) / n as f32).fract() * long;
                let q = b.p + d * far;
                if u < 1. {
                    m.glow(|m| m.oriented(pt(q, y + 0.12), [0.34, 0.05, 0.12], JET, d));
                } else {
                    let fade = 1. - after;
                    let h = y + 0.3 + 0.2 * (far * 1.7 + t * 9.).sin();
                    m.glow(|m| {
                        m.oriented(pt(q, h), [long / n as f32, 0.34 * fade, 0.6 * fade], JET, d);
                        let q = q + side * (if i % 2 == 0 { 0.55 } else { -0.55 });
                        m.oriented(pt(q, h + 0.25), [0.2, 0.2, 0.2], 0xffffff, d);
                    });
                    if i % 3 == 0 {
                        puff(puffs, q, h + 0.2, 0.7, 0.35 * fade);
                    }
                }
            }
        }
        STOMP => {
            if u < 1. {
                // The shadow of something large.
                m.drum(
                    b.end,
                    y + 0.02,
                    0.02,
                    b.size * (0.35 + 0.4 * u),
                    0x23301d,
                    24,
                );
            } else {
                for i in 0..10 {
                    let a = i as f32 * TAU / 10.;
                    let q = b.end + V(b.size * (0.5 + after * 0.8), 0.).rot(a);
                    let h = y + 3. * after * (1. - after) + 0.1;
                    m.oriented(
                        pt(q, h),
                        [0.5, 0.3, 0.4],
                        [0x5b4028, 0x4f9a35][i % 2],
                        V(1., 0.).rot(a + after * 4.),
                    );
                    puff(puffs, q, y + 0.4 + after, 0.9, 0.5 * (1. - after));
                }
            }
        }
        BOIL => {
            // The lake finds its way up through the grass, and it is not happy.
            let size = b.size * (0.35 + 0.65 * u.min(1.)) * (1. - after * 0.6);
            m.drum(b.end, y + 0.02, 0.05, size, 0x3fa9b8, 26);
            for i in 0..9 {
                let v = (t * 1.6 + i as f32 * 0.29).fract();
                let q = b.end
                    + V(size * (0.2 + 0.68 * (i as f32 * 0.618).fract()), 0.).rot(i as f32 * 2.4);
                let r = 0.12 + 0.3 * v * u.min(1.);
                let h = y
                    + 0.05
                    + if after > 0. {
                        3.4 * (v * PI).sin()
                    } else {
                        0.2 * v
                    };
                m.glow(|m| m.oriented(pt(q, h), [r, r, r], 0xbff6ff, FRONT));
                if i % 2 == 0 {
                    puff(
                        puffs,
                        q,
                        y + 0.4 + v * 2.,
                        0.4 + v * 0.7,
                        0.45 * (1. - v) * u.min(1.),
                    );
                }
            }
        }
        _ => {}
    }
}
