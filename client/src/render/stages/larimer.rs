use super::*;
use comrade::fist;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, TAU};
pub(super) const SHOW: Show = Show {
    tint: |_| 0x23202a,
    helmet: |_| false,
    dress,
    figure,
    scene,
    missile,
    blow,
    warn: 0x37c8ff,
};
/// These match the numbers in `server/src/game/stages/larimer.rs`.
const BREATH: u8 = 1;
const SLAM: u8 = 2;
const DOORS: u8 = 3;
const FLAKE: u8 = 4;
const SOAP: u32 = 3;
const ICICLE: u32 = 4;
const SNOWFLAKE: u32 = 5;

const ENAMEL: u32 = 0xcfecff;
const SHADE: u32 = 0x9fd0f0;
const ICE: u32 = 0x5cc0f2;
const DEEP: u32 = 0x2a69b4;
const NIGHT: u32 = 0x14284a;
const COLD: u32 = 0x5fe4ff;
const SNOW: u32 = 0xfafdff;
const LIT: u32 = 0xffc44d;
const RED: u32 = 0xd01028;
const CHROME: u32 = 0x99aebb;

/// Flat capitals five pixels wide and seven tall, `px` to the pixel. `at` turns a place
/// right and up from the middle of the text into one in the world.
pub(super) fn text(m: &mut Mesh, words: &str, px: f32, k: u32, at: impl Fn(f32, f32) -> Pt) {
    let left = (words.chars().count() as f32 * 6. - 1.) * -0.5;
    for (i, c) in words.chars().enumerate() {
        let rows: [u8; 7] = match c {
            '0' => [14, 17, 19, 21, 25, 17, 14],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 30, 1, 1, 17, 14],
            '6' => [14, 16, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 1, 14],
            'A' => [14, 17, 17, 31, 17, 17, 17],
            'C' => [15, 16, 16, 16, 16, 16, 15],
            'D' => [30, 17, 17, 17, 17, 17, 30],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            'I' => [31, 4, 4, 4, 4, 4, 31],
            'L' => [16, 16, 16, 16, 16, 16, 31],
            'N' => [17, 25, 25, 21, 19, 19, 17],
            'O' => [14, 17, 17, 17, 17, 17, 14],
            'P' => [30, 17, 17, 30, 16, 16, 16],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'S' => [15, 16, 16, 14, 1, 1, 30],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'V' => [17, 17, 17, 17, 17, 10, 4],
            '*' => [21, 14, 31, 14, 21, 0, 0],
            ':' => [0, 4, 0, 0, 0, 4, 0],
            '?' => [14, 17, 1, 2, 4, 0, 4],
            '-' => [0, 0, 0, 31, 0, 0, 0],
            _ => [0; 7],
        };
        for (j, row) in rows.into_iter().enumerate() {
            let set = |n: usize| n < 5 && row >> (4 - n) & 1 == 1;
            let mut n = 0;
            while n < 5 {
                let from = n;
                while set(n) {
                    n += 1;
                }
                if n == from {
                    n += 1;
                    continue;
                }
                let x = |n: usize| (left + (i * 6 + n) as f32) * px;
                let y = (3.5 - j as f32) * px;
                let q = [
                    at(x(from), y),
                    at(x(n), y),
                    at(x(n), y - px),
                    at(x(from), y - px),
                ];
                m.quad(q, k, 1.);
            }
        }
    }
}
/// A four-sided spike from `at` to `tip`, both in the space of `p`.
pub(super) fn spike(m: &mut Mesh, p: &Pose, at: Pt, r: f32, tip: Pt, k: u32) {
    let end = p.point(tip);
    let c =
        [(r, 0.), (0., r), (-r, 0.), (0., -r)].map(|(x, y)| p.point([at[0] + x, at[1] + y, at[2]]));
    for i in 0..4 {
        // Two tones, so the edges read.
        m.tri(
            c[i],
            c[(i + 1) % 4],
            end,
            k,
            if i % 2 == 0 { 1. } else { 0.78 },
        );
    }
}
/// Seconds since it fell.
pub(super) fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        0.
    } else {
        (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32
    }
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => freezer(m, puffs, p, act),
        Role::Minion(_) => snowman(m, p, act),
        Role::Target(_) => heater(m, puffs, p, act.t),
        _ => return false,
    }
    true
}
/// A refrigerator the size of an apartment block. The freezer on top is its head.
fn freezer(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let left = p.load as f32;
    let doing = |pose: u8| p.dead == 0 && p.slot == pose && p.load > 0;
    // It rocks from foot to foot like something heavy that was never meant to walk.
    let stride = if p.moving && p.dead == 0 { 1. } else { 0. };
    let step = t * 5.5;
    let age = fallen(p);
    let fall = (age * 1.5).min(1.);
    let shake = if doing(BREATH) || doing(FLAKE) {
        (t * 55.).sin() * 0.05
    } else {
        0.
    };
    let root = Pose::stand(p.p, p.height + fall * 0.9, p.dir).pitch(-fall * fall * FRAC_PI_2);
    let body = root.of(Pose::at(shake, 0., 0.1 * (step * 2.).sin().abs() * stride)
        .roll(step.sin() * 0.09 * stride)
        .pitch(if doing(SLAM) && left < 10. { 0.16 } else { 0. }));
    // Feet: two blocks of ice.
    for s in [-1., 1.] {
        let swing = (step + s * FRAC_PI_2).sin() * stride;
        let at = [swing * 0.45, s * 0.85, 0.35 + swing.max(0.) * 0.2];
        slab(m, &root, at, [1.5, 1.05, 0.7], paint(ICE));
        slab(
            m,
            &root,
            [at[0] + 0.72, at[1], at[2] - 0.12],
            [0.25, 0.9, 0.4],
            paint(DEEP),
        );
    }
    // The fridge: a hollow box with a door in front.
    let mut b = |at, size, k| slab(m, &body, at, size, paint(k));
    b([-0.1, 0., 0.75], [2.3, 3.1, 0.25], DEEP);
    b([-1.05, 0., 2.2], [0.25, 3.1, 2.7], ENAMEL);
    for s in [-1., 1.] {
        b([-0.1, s * 1.43, 2.2], [2.1, 0.25, 2.7], ENAMEL);
    }
    b([-0.1, 0., 3.5], [2.3, 3.1, 0.2], SHADE);
    b([-0.8, 0., 2.2], [0.2, 2.6, 2.5], NIGHT);
    b([-0.1, 0., 2.1], [1.7, 2.6, 0.1], CHROME);
    // Dinner, and somebody's lamp.
    b([0.2, 0.6, 1.2], [0.9, 0.9, 0.6], RED);
    b([0.2, -0.6, 2.6], [0.6, 0.7, 0.8], 0x3f9e4a);
    m.glow(|m| slab(m, &body, [-0.66, 0., 2.9], [0.06, 2.3, 0.2], COLD));
    // Somebody lives in there: rows of little windows on the sides and the back.
    for s in [-1., 1.] {
        for (i, x) in [-0.75, -0.05, 0.6].into_iter().enumerate() {
            for (j, z) in [1.35, 2.15, 2.95].into_iter().enumerate() {
                let on = (i * 2 + j + usize::from(s > 0.)) % 3 != 0;
                slab(m, &body, [x, s * 1.57, z], [0.48, 0.06, 0.56], paint(NIGHT));
                let pane = |m: &mut Mesh| {
                    let k = if on { LIT } else { DEEP };
                    slab(m, &body, [x, s * 1.6, z], [0.34, 0.06, 0.4], k)
                };
                if on { m.glow(pane) } else { pane(m) }
            }
        }
    }
    for i in 0..9 {
        // The coil on the back.
        let z = 0.95 + i as f32 * 0.24;
        slab(m, &body, [-1.24, 0., z], [0.1, 2.5, 0.09], paint(0x3a4558));
    }
    for s in [-1.2, 1.2] {
        slab(
            m,
            &body,
            [-1.24, s, 1.91],
            [0.12, 0.12, 2.15],
            paint(0x3a4558),
        );
    }
    // The big door, with the sign frozen onto it. It swings open to throw things.
    let open = if doing(DOORS) {
        ((44. - left) / 7.).min(1.).min(left / 8.) * 1.9
    } else if p.dead > 0 {
        fall * 1.3
    } else {
        0.
    };
    let door = body.of(Pose::at(1., 1.5, 0.).yaw(open));
    slab(
        m,
        &door,
        [0.14, -1.5, 2.2],
        [0.28, 3.05, 2.6],
        paint(ENAMEL),
    );
    slab(
        m,
        &door,
        [0.36, -2.62, 2.45],
        [0.16, 0.16, 1.5],
        paint(CHROME),
    );
    slab(m, &door, [0.34, -1.35, 2.2], [0.14, 2.15, 1.8], paint(ICE));
    slab(m, &door, [0.44, -1.35, 2.2], [0.06, 1.85, 1.5], paint(RED));
    for (words, z) in [("FOR", 2.55), ("RENT", 1.86)] {
        text(m, words, 0.075, SNOW, |u, v| {
            door.point([0.48, -1.35 - u, z + v])
        });
    }
    for i in 0..4 {
        let y = -0.55 - i as f32 * 0.52;
        spike(
            m,
            &door,
            [0.4, y, 1.36],
            0.13,
            [0.4, y, 0.85 - 0.12 * (i % 2) as f32],
            SNOW,
        );
    }
    for z in [1.33, 2.92] {
        cast(
            m,
            &door,
            Model::BILLET,
            [0.243, -0.083, z],
            [0.214, 0.294, 0.403],
            paint(0x708797),
        );
        for side in [-1., 1.] {
            oval(
                m,
                &door,
                [0.344, -0.08, z + side * 0.116],
                [0.095; 3],
                paint(0xaf7540),
            );
        }
    }
    for side in [-1., 1.] {
        let seam = body.of(Pose::at(0.898, 1.493 * side, 2.213).yaw(side * 0.74));
        for z in [-0.61, 0.61] {
            strap(
                m,
                &seam.of(Pose::at(0., 0., z).grow(1.22)),
                0x422c28,
                act.hurt > 0.3,
            );
        }
    }
    // The freezer opens at the back hinge, so the gap in front is a mouth.
    let gape = if doing(BREATH) {
        0.5 * ((66. - left) / 8.).clamp(0.3, 1.)
    } else if p.dead > 0 {
        0.4
    } else {
        0.17 + 0.04 * (t * 2.).sin()
    };
    let head = body.of(Pose::at(-1.2, 0., 3.62).pitch(-gape));
    m.glow(|m| slab(m, &body, [0.1, 0., 3.62], [1.9, 2.6, 0.06], 0x1b8fd8));
    let mut b = |at, size, k| slab(m, &head, at, size, paint(k));
    b([1.15, 0., 0.95], [2.4, 3.2, 1.6], ENAMEL);
    b([1.15, 0., 0.2], [2.5, 3.3, 0.16], DEEP);
    b([2.38, -1.25, 0.95], [0.18, 0.16, 0.9], CHROME);
    // Cornice, snow, a chimney and a water tower: a proper Denver block.
    b([1.15, 0., 1.78], [2.8, 3.6, 0.2], DEEP);
    b([1.15, 0., 1.94], [2.65, 3.45, 0.2], SNOW);
    b([1.5, 0.7, 2.1], [1.3, 1.5, 0.2], SNOW);
    b([0.6, -1.15, 2.3], [0.5, 0.5, 0.9], 0x9c4a3c);
    b([0.6, -1.15, 2.78], [0.62, 0.62, 0.14], SNOW);
    for (x, y) in [(0.3, 0.45), (0.3, 1.15), (1., 0.45), (1., 1.15)] {
        b([x, y, 2.35], [0.1, 0.1, 0.7], NIGHT);
    }
    b([0.65, 0.8, 3.], [0.95, 0.95, 0.8], 0x9a6a42);
    b([0.65, 0.8, 2.85], [1., 1., 0.08], NIGHT);
    b([0.65, 0.8, 3.12], [1., 1., 0.08], NIGHT);
    spike(
        m,
        &head,
        [0.65, 0.8, 3.4],
        0.78,
        [0.65, 0.8, 4.],
        paint(DEEP),
    );
    for i in 0..6 {
        let y = -1.3 + i as f32 * 0.52;
        let long = 0.62 + 0.2 * (i % 2) as f32;
        // Teeth above and below.
        spike(m, &head, [2.25, y, 0.14], 0.2, [2.25, y, 0.14 - long], SNOW);
        if i < 5 {
            let y = y + 0.26;
            spike(m, &body, [0.98, y, 3.6], 0.17, [0.98, y, 4.05], SNOW);
        }
        // Icicles from the cornice, on both sides.
        let x = -0.05 + i as f32 * 0.46;
        for s in [-1., 1.] {
            spike(
                m,
                &head,
                [x, s * 1.72, 1.7],
                0.14,
                [x, s * 1.72, 1.62 - long],
                ICE,
            );
        }
    }
    // Marks for whoever sneaks up from behind.
    fist(m, &head, -0.08, 1., 1.25, paint(RED));
    // Eyes that have read the lease.
    let blink = if p.dead > 0 || (t * 0.7).fract() < 0.04 {
        0.12
    } else {
        1.
    };
    for s in [-1., 1.] {
        oval(
            m,
            &head,
            [2.37, s * 0.68, 1.],
            [0.08, 0.86, 0.74],
            paint(NIGHT),
        );
        m.glow(|m| {
            let k = if doing(BREATH) || doing(FLAKE) {
                0xff4a30
            } else {
                COLD
            };
            oval(
                m,
                &head,
                [2.42, s * 0.68, 0.96],
                [0.08, 0.64, 0.52 * blink],
                k,
            )
        });
        oval(
            m,
            &head,
            [2.48, s * 0.56, 0.92],
            [0.06, 0.2, 0.3 * blink],
            NIGHT,
        );
        // Folds of frost run down from the gaskets.
        for i in 0..4 {
            let y = s * (0.43 + i as f32 * 0.146);
            let h = if i == 1 { 0.52 } else { 0.276 };
            tailor(
                m,
                &head,
                [2.384, y, 0.598 - 0.314 * h],
                [0.131, 0.164, h],
                paint(ICE),
            );
        }
        let brow = head.of(Pose::at(2.48, s * 0.68, 1.42).roll(s * 0.42));
        oval(m, &brow, [0., 0., 0.], [0.2, 1.02, 0.22], paint(DEEP));
    }
    // Arms of ice with fists like boulders.
    for s in [-1., 1.] {
        let lift = if doing(SLAM) {
            if left > 10. {
                2.5 * ((34. - left) / 8.).min(1.)
            } else {
                2.5 * left / 10.
            }
        } else if doing(FLAKE) {
            2.2 + 0.25 * (t * 22. + s).sin()
        } else if doing(BREATH) {
            -0.5
        } else {
            0.25 + (step + s * FRAC_PI_2).sin() * 0.5 * stride + 0.08 * (t * 2.).sin()
        };
        let arm = body.of(Pose::at(0., s * 1.95, 3.1).roll(s * 0.22).pitch(-lift));
        slab(m, &arm, [0., 0., 0.05], [0.85, 0.75, 0.85], paint(SHADE));
        slab(m, &arm, [0., 0., -0.75], [0.55, 0.52, 1.], paint(ICE));
        let fore = arm.of(Pose::at(0., 0., -1.2).pitch(-0.55));
        slab(m, &fore, [0., 0., -0.35], [0.6, 0.58, 0.8], paint(ICE));
        slab(m, &fore, [0.05, 0., -1.05], [1.05, 1., 0.85], paint(ENAMEL));
        for y in [-0.3, 0., 0.3] {
            spike(m, &fore, [0.3, y, -1.4], 0.15, [0.5, y, -1.95], DEEP);
        }
    }
    if doing(BREATH) {
        for i in 0..10 {
            let u = (t * 2.2 + i as f32 * 0.1).fract();
            let y = ((i * 7) % 10) as f32 * 0.24 - 1.1;
            let q = body.point([1.3 + u * 2.6, y * (1. + u), 3.75 - u * 1.4]);
            m.glow(|m| flake(m, q, 0.24 * (1. - u * 0.6), t * 6. + i as f32));
        }
    }
    if p.dead > 0 {
        for i in 0..6 {
            let a = V(1.6 + age * 1.6, 0.).rot(i as f32 * FRAC_PI_3 + 0.4);
            particle(puffs, p.p + a, 0.7, 1.1, (1. - age / 2.).max(0.) * 0.6, 0.);
        }
    }
}
/// A tumbling chip of ice.
fn flake(m: &mut Mesh, at: Pt, size: f32, spin: f32) {
    m.oriented(at, [size, size * 0.5, size], 0xc8f3ff, V(1., 0.).rot(spin));
}
/// Three balls of snow, a scarf, a carrot and blue hair. It hops.
fn snowman(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.37;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let hop = if p.moving && p.dead == 0 {
        (t * 9.).sin().abs() * 0.32
    } else {
        0.
    };
    let melt = 1. - (fallen(p) * 0.8).min(0.9);
    let pose = Pose::stand(p.p, p.height, p.dir);
    let pose = Pose {
        z: [0., melt, 0.],
        ..pose
    };
    let y = p.height;
    for (z, h, r) in [
        (0., 0.22, 0.56),
        (0.16, 0.44, 0.66),
        (0.58, 0.14, 0.54),
        (0.72, 0.36, 0.46),
        (1.06, 0.12, 0.36),
    ] {
        m.drum(p.p, y + (z + hop) * melt, h * melt, r, paint(SNOW), 14);
    }
    let up = pose.of(Pose::at(0., 0., hop));
    let wool = [0x862235, 0x39203c, 0x875424][p.id as usize % 3];
    let mut b = |at, size, k| oval(m, &up, at, size, paint(k));
    b([0., 0., 1.2], [0.66, 0.66, 0.16], RED);
    b([0.34, 0.2, 0.98], [0.08, 0.17, 0.42], RED);
    b([0., 0., 1.48], [0.52, 0.52, 0.46], SNOW);
    b([-0.06, 0., 1.76], [0.56, 0.6, 0.2], wool);
    b([-0.26, 0., 1.52], [0.16, 0.6, 0.42], wool);
    b([0.1, 0.12, 1.9], [0.24, 0.24, 0.14], wool);
    b([0.27, 0.13, 1.56], [0.04, 0.1, 0.1], NIGHT);
    b([0.27, -0.13, 1.56], [0.04, 0.1, 0.1], NIGHT);
    for side in [-1., 1.] {
        let brow = up.of(Pose::at(0.265, side * 0.127, 1.626).roll(side * 0.37));
        tailor(m, &brow, [0.; 3], [0.068, 0.201, 0.041], paint(NIGHT));
        oval(m, &up, [0.281, side * 0.132, 1.572], [0.035; 3], paint(LIT));
    }
    for i in -2..=2 {
        oval(
            m,
            &up,
            [0.255, 0.056 * i as f32, 1.356 + 0.012 * (i * i) as f32],
            [0.044; 3],
            paint(NIGHT),
        );
    }
    // Stick arms, up in protest.
    for s in [-1., 1.] {
        let wave = 0.5 + 0.35 * (t * 8. + s).sin();
        let arm = up.of(Pose::at(0., s * 0.42, 0.95).roll(s * wave));
        slab(
            m,
            &arm,
            [0., s * 0.4, 0.],
            [0.08, 0.8, 0.08],
            paint(0x5b3a22),
        );
        slab(m, &arm, [0., s * 0.82, 0.06], [0.2, 0.2, 0.2], paint(RED));
    }
    let nose = up.of(Pose::at(0.26, 0., 1.44).pitch(FRAC_PI_2));
    spike(m, &nose, [0., 0., 0.], 0.09, [0., 0., 0.42], 0xff7a1a);
    fist(m, &up, 0.48, 0.86, 0.38, paint(RED));
}
/// The last patio heater on the block.
fn heater(m: &mut Mesh, puffs: &mut Mesh, p: &Player, t: f32) {
    let q = p.p;
    m.drum(q, 0.02, 0.12, 1.1, 0x3b3f48, 24);
    m.drum(q, 0.14, 0.75, 0.62, 0x8b939f, 20);
    m.drum(q, 0.4, 0.14, 0.65, RED, 20);
    m.drum(q, 0.89, 1.7, 0.12, CHROME, 12);
    m.drum(q, 2.55, 0.14, 0.95, 0x3b3f48, 20);
    // A hat of copper, small enough to leave the fire in sight from above.
    for i in 0..4 {
        let r = 0.92 - i as f32 * 0.24;
        let k = if i == 0 { 0x8f3a1e } else { 0xd0632c };
        m.drum(q, 4.1 + i as f32 * 0.14, 0.14, r, k, 20);
    }
    for i in 0..4 {
        let v = V(0.78, 0.).rot(i as f32 * FRAC_PI_2 + 0.4);
        m.bx(pt(q + v, 3.4), [0.07, 1.4, 0.07], 0x3b3f48);
    }
    let pulse = 0.5 + 0.5 * (t * 4.).sin();
    m.glow(|m| {
        m.drum(q, 2.69, 0.5, 0.74 + 0.04 * pulse, 0xff6a14, 16);
        m.drum(q, 3.19, 0.4, 0.46 + 0.05 * pulse, 0xffa92a, 14);
        for i in 0..8 {
            let v = V(0.55, 0.).rot(i as f32 * TAU / 8.);
            let tall = 0.5 + 0.25 * (t * 9. + i as f32 * 2.).sin();
            m.bx(pt(q + v, 3.1 + tall * 0.5), [0.14, tall, 0.14], 0xffd23c);
        }
        // Everyone inside this circle counts.
        m.ring(q, 0.08, HOLD, 0.14, 0xff9a2e, 56);
        let r = HOLD * (t * 0.45).fract();
        m.ring(q, 0.07, r.max(0.2), 0.07, 0xffb84a, 40);
    });
    for i in 0..7 {
        let u = (t * 1.1 + i as f32 / 7.).fract();
        let v = V(0.75, 0.).rot(i as f32 * 2.4 + t);
        particle(puffs, q + v, 2.9 + u * 1.3, 0.42, 0.95 * (1. - u), FIERY);
    }
    particle(puffs, q, 3., 2.4, 0.12 + 0.05 * pulse, SPARK);
}
/// The salesman: a tall hat, a long coat, a big beard and a case full of soap.
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    if !matches!(p.role, Role::Elite(_)) {
        return;
    }
    const COAT: u32 = 0x5a2f7a;
    const BEARD: u32 = 0x4a2c1c;
    oval(
        k.m,
        &k.root.of(k.head),
        [0.02, 0., 0.14],
        [0.26, 0.26, 0.32],
        if k.hurt { 0xffffff } else { 0xe0a883 },
    );
    oval(
        k.m,
        &k.root.of(k.head),
        [0.12, 0., -0.02],
        [0.18, 0.32, 0.22],
        if k.hurt { 0xffffff } else { BEARD },
    );
    oval(
        k.m,
        &k.root.of(k.head),
        [0.14, 0., -0.18],
        [0.12, 0.2, 0.16],
        if k.hurt { 0xffffff } else { BEARD },
    );
    k.head([0.18, 0., 0.08], [0.06, 0.3, 0.05], BEARD);
    k.head([-0.1, 0., 0.14], [0.12, 0.32, 0.3], BEARD);
    k.head([0.16, 0.07, 0.2], [0.04, 0.05, 0.05], 0x101014);
    k.head([0.16, -0.07, 0.2], [0.04, 0.05, 0.05], 0x101014);
    // Stovepipe with a red band, pushed back to show an honest face.
    k.head([-0.1, 0., 0.36], [0.5, 0.54, 0.05], 0x15131a);
    oval(
        k.m,
        &k.root.of(k.head),
        [-0.12, 0., 0.62],
        [0.34, 0.34, 0.5],
        if k.hurt { 0xffffff } else { 0x15131a },
    );
    k.head([-0.12, 0., 0.44], [0.37, 0.37, 0.1], RED);
    // The coat covers the armor, front and back.
    k.body([-0.2, 0., 0.3], [0.2, 0.62, 0.72], COAT);
    k.body([0.14, 0.22, 0.34], [0.16, 0.2, 0.62], COAT);
    k.body([0.14, -0.22, 0.34], [0.16, 0.2, 0.62], COAT);
    k.stand([-0.03, 0., 0.6], [0.42, 0.5, 0.62], COAT);
    k.body([0.18, 0., 0.36], [0.08, 0.24, 0.46], 0xe0b030);
    // The case hangs open in front of him.
    let case = Pose::at(0.62, 0., 1.02);
    k.block(case, [0., 0., 0.], [0.5, 0.96, 0.12], 0x7a4524);
    k.block(case, [0.24, 0., 0.22], [0.06, 0.96, 0.4], 0x7a4524);
    for (i, c) in [0xff8ec4, 0x8ff0b0, 0xfff2a0, 0x9fd4ff]
        .into_iter()
        .enumerate()
    {
        let y = i as f32 * 0.22 - 0.33;
        k.block(case, [-0.1, y, 0.11], [0.26, 0.17, 0.12], c);
        k.block(case, [0.13, y, 0.13], [0.16, 0.17, 0.14], c);
    }
    // His sales pitch, readable from both sides.
    let sign = k.root.of(Pose::at(-0.42, 0., 2.75));
    k.block(
        Pose::at(-0.42, 0., 1.7),
        [0.; 3],
        [0.07, 0.07, 2.],
        0x7a4524,
    );
    k.block(
        Pose::at(-0.42, 0., 2.75),
        [0.; 3],
        [0.08, 1.3, 0.62],
        0xfff0c8,
    );
    for s in [-1., 1.] {
        text(k.m, "SOAP", 0.05, RED, |u, v| {
            sign.point([0.05 * s, -u * s, v])
        });
    }
    // Bubbles.
    for i in 0..5 {
        let u = (k.t * 0.6 + i as f32 * 0.2).fract();
        let y = (i as f32 * 2.4).sin() * 0.45;
        let s = 0.06 + 0.07 * u;
        k.lamp(
            case,
            [0.1 - u * 0.3, y, 0.25 + u * 1.3],
            [s, s, s],
            0xbfeaff,
        );
    }
}
/// Whatever the last tenant left behind, or a bar of soap.
fn missile(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, at: V, h: f32, t: f32) {
    let spin = Pose::stand(at, h + 0.5, V(1., 0.).rot(t * 4.)).pitch(t * 3.1);
    if b.style == SOAP {
        slab(m, &spin, [0.; 3], [0.95, 0.6, 0.34], 0xff8ec4);
        slab(m, &spin, [0.; 3], [0.6, 0.62, 0.36], SNOW);
        for i in 0..4 {
            let v = V(0.5, 0.).rot(t * 3. + i as f32 * 1.6);
            m.glow(|m| {
                m.oriented(
                    pt(at + v, h + 0.3 * i as f32),
                    [0.16; 3],
                    0xbfeaff,
                    V(1., 0.),
                )
            });
        }
        return;
    }
    let mut b_ = |at, size, k| slab(m, &spin, at, size, k);
    match b.style {
        0 => {
            // A sofa.
            b_([0., 0., 0.], [1.1, 2.2, 0.45], RED);
            b_([-0.5, 0., 0.45], [0.35, 2.2, 0.9], 0xa80c20);
            b_([0., 1.05, 0.3], [1.1, 0.3, 0.5], 0xa80c20);
            b_([0., -1.05, 0.3], [1.1, 0.3, 0.5], 0xa80c20);
        }
        1 => {
            // A bathtub.
            b_([0., 0., -0.2], [1., 1.9, 0.2], SNOW);
            b_([0.5, 0., 0.15], [0.14, 1.9, 0.6], SNOW);
            b_([-0.5, 0., 0.15], [0.14, 1.9, 0.6], SNOW);
            b_([0., 0.95, 0.15], [1.1, 0.14, 0.6], SNOW);
            b_([0., -0.95, 0.15], [1.1, 0.14, 0.6], SNOW);
            b_([0., 0., 0.15], [0.9, 1.8, 0.1], ICE);
        }
        _ => {
            // A television that only gets one channel.
            b_([0., 0., 0.], [0.9, 1.5, 1.1], 0x6b4526);
            b_([0.44, 0.15, 0.], [0.1, 1., 0.85], COLD);
            b_([0., 0.3, 0.85], [0.06, 0.06, 0.8], CHROME);
            b_([0., -0.3, 0.85], [0.06, 0.06, 0.8], CHROME);
        }
    }
    // Still frozen at the corners.
    b_([0.3, 0.8, -0.2], [0.7, 0.7, 0.6], ICE);
    b_([-0.3, -0.8, 0.2], [0.6, 0.7, 0.6], 0xb5e8ff);
    particle(puffs, at, h + 0.4, 1.2, 0.25, 0.);
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if b.kind == BEAM {
        return frost(m, puffs, b, u, t);
    }
    let up = Pose::stand(b.end, b.end_h, V(1., 0.));
    if b.style == ICICLE {
        // It falls from the string of lights onto its own shadow.
        if u < 1. {
            let h = 9. * (1. - u * u);
            spike(m, &up, [0., 0., h + 2.4], 0.5, [0., 0., h], 0xd8f6ff);
            m.drum(b.end, 0.05, 0.01, 0.5 * u, NIGHT, 14);
        } else {
            for i in 0..7 {
                let v = V((u - 1.) * 2.4 + 0.3, 0.).rot(i as f32 * TAU / 7.);
                let h = 0.2 + 2. * (u - 1.) * (2. - u);
                m.glow(|m| flake(m, pt(b.end + v, h), 0.4 * (2. - u), t * 9. + i as f32));
            }
        }
        return;
    }
    // Cracks first, then a crown of ice bursts out and sinks again.
    let rise = if u < 1. {
        0.12 + 0.12 * u
    } else {
        ((u - 1.) * 9.).min(1.) * ((2. - u) * 2.5).min(1.)
    };
    let tall = rise * 3.;
    spike(m, &up, [0., 0., 0.], 0.75, [0.15, 0., tall], 0xd8f6ff);
    for i in 0..6 {
        let v = V(1., 0.).rot(i as f32 * FRAC_PI_3 + b.end.0);
        let k = if i % 2 == 0 { ICE } else { 0xb5e8ff };
        spike(
            m,
            &up,
            [v.0 * 0.85, v.1 * 0.85, 0.],
            0.42,
            [v.0 * 1.6, v.1 * 1.6, tall * 0.62],
            k,
        );
    }
}
/// A lane of cold. The breath blows along it, the snowflake grows branches.
fn frost(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let (way, far) = (lane.unit(), lane.len());
    let side = V(-way.1, way.0);
    if b.style == SNOWFLAKE {
        let grow = u.min(1.);
        let fade = (2. - u).min(1.);
        m.glow(|m| {
            let k = if u < 1. { 0x8fe6ff } else { SNOW };
            let w = if u < 1. { 0.22 } else { 0.9 * fade };
            m.line(b.p, b.p + way * (far * grow), 0.12, w, k);
            for i in 1..5 {
                let along = i as f32 * far / 5.;
                if along > far * grow {
                    break;
                }
                let q = b.p + way * along;
                for s in [-1., 1.] {
                    m.line(q, q + (way + side * s) * (b.size * 0.75), 0.13, w * 0.7, k);
                }
            }
        });
        if u >= 1. {
            for i in 0..8 {
                let q = b.p + way * (far * (i as f32 + 0.5) / 8.);
                let up = Pose::stand(q, 0., way);
                for s in [-0.5, 0.5] {
                    let tall = 1.7 * fade * (1.2 - (i % 2) as f32 * 0.4);
                    spike(m, &up, [0., s, 0.], 0.42, [0.3, s * 1.8, tall], 0xb5e8ff);
                }
            }
        }
        return;
    }
    if u < 1. {
        // Chevrons slide along the lane, so its direction is plain.
        m.glow(|m| {
            for i in 0..6 {
                let along = (i as f32 / 6. + t * 0.5).fract() * far;
                let tip = b.p + way * along;
                for s in [-1., 1.] {
                    m.line(tip, tip - way * 0.9 + side * s, 0.1, 0.13, 0x8fe6ff);
                }
            }
        });
        return;
    }
    let fade = 2. - u;
    m.glow(|m| {
        for i in 0..44 {
            let a = (i as f32 * 0.618).fract();
            let along = ((i as f32 * 0.379).fract() + (u - 1.) * 0.6).fract();
            let q = b.p + way * (far * along) + side * ((a - 0.5) * 2. * b.size);
            let h = 0.3 + 1.6 * (i as f32 * 0.77).fract();
            flake(m, pt(q, h), 0.5 * fade, t * 10. + i as f32);
        }
    });
    for i in 0..9 {
        let q = b.p + way * (far * (i as f32 + 0.5) / 9.);
        particle(puffs, q, 0.9, 2.1, 0.45 * fade, 0.);
    }
}
/// The street froze over: sheets of ice and drifts of snow in the drawing grid.
fn scene(m: &mut Mesh, _: &mut Mesh, _: &State, t: f32) {
    const DRIFTS: [(f32, f32, f32); 14] = [
        (-5., 2., 1.5),
        (4.5, 8.5, 1.3),
        (-13., 0.5, 1.6),
        (13.5, 1.5, 1.4),
        (-21., 6., 1.5),
        (22., 11., 1.5),
        (3., -9., 1.3),
        (-4., -17., 1.6),
        (-19.5, -8., 1.5),
        (20.5, -11., 1.4),
        (-13., 13., 1.6),
        (12., 13., 1.5),
        (29., -3., 1.6),
        (-29.5, 9., 1.5),
    ];
    for (i, (x, z, r)) in DRIFTS.into_iter().enumerate() {
        let q = V(x, z) * SCALE;
        let a = V(1., 0.).rot(i as f32 * 2.1);
        m.drum(q, 0.03, 0.02, r * 1.25, 0x9fd9f2, 18);
        m.drum(q + a * (r * 0.9), 0.03, 0.015, r * 0.8, 0x9fd9f2, 16);
        m.drum(q - a * 0.3, 0.05, 0.09, r * 0.72, SNOW, 14);
        m.drum(q - a * 0.45, 0.14, 0.08, r * 0.45, SNOW, 12);
        // One glint wanders over each sheet.
        let glint = q + a.rot(t * 0.4) * (r * 0.7);
        m.glow(|m| m.line(glint, glint + V(0.35, -0.1), 0.17, 0.04, 0xe8fbff));
    }
}
