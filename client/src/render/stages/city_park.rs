use super::super::comrade::fist;
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    missile: egg,
    blow,
    ..PLAIN
};
// These match the script on the server.
const HONK: u8 = 1;
const STOMP: u8 = 2;
const SOUND: u32 = 1;
const SPOT: u32 = 2;
const DIVE: u32 = 3;
const SPLAT: u32 = 4;
const HATCH: u32 = 5;

const BLACK: u32 = 0x17181d;
const WHITE: u32 = 0xf4f1e6;
const BROWN: u32 = 0x8a6a48;
const DARK_BROWN: u32 = 0x59432f;
const CREAM: u32 = 0xdccba6;
const STEEL: u32 = 0x5b6672;
const RED: u32 = 0xd01028;
const YELLOW: u32 = 0xffd23c;

/// A rounded body along a line of `[x, y, z, half width, half height]`. The line may
/// bend forward and up, but not sideways.
pub(super) fn pipe(m: &mut Mesh, p: &Pose, line: &[[f32; 5]], k: u32) {
    const N: usize = 10;
    let ring = |i: usize| -> [Pt; N] {
        let c = line[i];
        let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let (tx, tz) = (b[0] - a[0], b[2] - a[2]);
        let len = tx.hypot(tz).max(1e-4);
        let (nx, nz) = (-tz / len, tx / len);
        std::array::from_fn(|j| {
            let (s, w) = (j as f32 * TAU / N as f32).sin_cos();
            p.point([c[0] + nx * s * c[4], c[1] + w * c[3], c[2] + nz * s * c[4]])
        })
    };
    let mut last = ring(0);
    for i in 0..line.len() {
        let next = if i == 0 { last } else { ring(i) };
        for j in 0..N {
            let n = (j + 1) % N;
            if i > 0 {
                m.quad([last[j], last[n], next[n], next[j]], k, 1.);
            }
            if i == 0 || i == line.len() - 1 {
                let c = line[i];
                m.tri(p.point([c[0], c[1], c[2]]), next[j], next[n], k, 1.);
            }
        }
        last = next;
    }
}
/// A flat strip that shines between any two points.
pub(super) fn ray_of_light(m: &mut Mesh, a: Pt, b: Pt, wide: f32, k: u32) {
    let side = V(b[0] - a[0], b[2] - a[2]).unit();
    let s = pt(V(-side.1, side.0) * (wide * 0.5), 0.);
    let back = pt(V(side.1, -side.0) * (wide * 0.5), 0.);
    m.glow(|m| {
        m.quad(
            [plus(a, s), plus(b, s), plus(b, back), plus(a, back)],
            k,
            1.,
        )
    });
}
/// Seconds since an enemy fell, from 0 to 2.
pub(super) fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32
}
/// Yellow stars that circle over a dizzy head.
pub(super) fn dizzy(m: &mut Mesh, at: V, h: f32, wide: f32, t: f32) {
    m.glow(|m| {
        for i in 0..5 {
            let d = V(1., 0.).rot(t * 4. + i as f32 * TAU / 5.);
            let q = Pose::stand(at + d * wide, h, d.rot(t * 5.));
            for turn in [0., 0.785] {
                let q = q.roll(turn);
                slab(m, &q, [0., 0., 0.], [0.1, 0.42, 0.13], YELLOW);
                slab(m, &q, [0., 0., 0.], [0.1, 0.13, 0.42], YELLOW);
            }
        }
    });
}
fn mix(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}
/// How a goose holds itself. All from 0 to 1.
#[derive(Default)]
struct Mood {
    /// Wings out.
    spread: f32,
    /// Neck stretched forward.
    reach: f32,
    /// Beak open.
    open: f32,
    /// Neck dipped to the ground.
    peck: f32,
    /// Legs folded back.
    tucked: f32,
    walking: bool,
    small: bool,
}
/// A Canada goose with a camera in its head. About 4.2 units tall before scaling.
fn goose(m: &mut Mesh, q: &Pose, mood: &Mood, t: f32, hurt: bool) {
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let blink = (t * 6.).sin() > 0.;
    let step = if mood.walking { (t * 9.).sin() } else { 0. };
    let hull = &q.roll(step * 0.13);
    // Legs and webbed feet.
    for s in [-1., 1.] {
        let swing = (s * step) * 0.35 * (1. - mood.tucked);
        let hip = q.of(Pose::at(-0.05, s * 0.4, 1.15).pitch(swing + 1.5 * mood.tucked));
        slab(m, &hip, [0., 0., -0.5], [0.15, 0.15, 1.1], c(BLACK));
        slab(m, &hip, [0.2, 0., -1.08], [0.62, 0.5, 0.12], c(0x2c2d34));
    }
    // Body, pale breast, white rump and black tail.
    pipe(
        m,
        hull,
        &[
            [-1.45, 0., 1.9, 0.25, 0.14],
            [-0.95, 0., 1.68, 0.68, 0.48],
            [-0.2, 0., 1.55, 0.88, 0.7],
            [0.5, 0., 1.6, 0.82, 0.68],
            [1., 0., 1.85, 0.52, 0.5],
        ],
        c(BROWN),
    );
    pipe(
        m,
        hull,
        &[
            [0.2, 0., 1.42, 0.8, 0.62],
            [0.75, 0., 1.6, 0.74, 0.62],
            [1.2, 0., 1.88, 0.46, 0.44],
            [1.36, 0., 2.05, 0.2, 0.2],
        ],
        c(CREAM),
    );
    pipe(
        m,
        hull,
        &[[-1.62, 0., 1.94, 0.3, 0.16], [-1.05, 0., 1.72, 0.66, 0.44]],
        c(WHITE),
    );
    slab(
        m,
        &hull.of(Pose::at(-1.8, 0., 2.05).pitch(0.25)),
        [0., 0., 0.],
        [0.7, 0.75, 0.1],
        c(BLACK),
    );
    // Armor on the back, with the emblem of the committee.
    let back = hull.of(Pose::at(-0.25, 0., 0.).pitch(-FRAC_PI_2));
    slab(m, &back, [2.24, 0., 0.], [0.12, 0.95, 1.15], c(STEEL));
    slab(m, &back, [2.31, 0., 0.], [0.04, 0.78, 0.98], c(RED));
    if !hurt {
        fist(m, &back, 2.335, 0., 0.78, YELLOW);
    }
    if !mood.small {
        for s in [-1., 1.] {
            let harness = back.of(Pose::at(2.146, s * 0.573, 0.).yaw(0.683 * s));
            strap(m, &harness.grow(1.17), 0x422623, hurt);
            for i in 0..6 {
                let f = i as f32;
                let feather = hull.of(Pose::at(
                    -0.92 + f * 0.246,
                    s * (0.524 + 0.078 * f.sin()),
                    1.965 + 0.103 * f.sin(),
                )
                .pitch(0.39)
                .yaw(-0.2 * s));
                oval(
                    m,
                    &feather,
                    [0.; 3],
                    [0.781, 0.38, 0.192],
                    c(if i % 2 == 0 { 0x463631 } else { 0x684f3c }),
                );
            }
        }
    }
    // Wings: folded along the sides, or beating.
    for s in [-1., 1.] {
        if mood.spread < 0.15 {
            pipe(
                m,
                hull,
                &[
                    [0.75, s * 0.78, 1.85, 0.12, 0.25],
                    [0.1, s * 0.93, 1.78, 0.13, 0.46],
                    [-0.8, s * 0.76, 1.8, 0.12, 0.4],
                    [-1.7, s * 0.4, 1.98, 0.06, 0.14],
                ],
                c(DARK_BROWN),
            );
            slab(m, hull, [0.3, s * 1., 1.8], [0.3, 0.16, 0.84], c(RED));
            continue;
        }
        let beat = (t * 13.).sin();
        let arm = hull
            .of(Pose::at(0.35, s * 0.6, 2.))
            .roll(s * (0.2 + 0.55 * beat) * mood.spread);
        let long = mood.spread;
        slab(
            m,
            &arm,
            [-0.1, s * 0.75 * long, 0.],
            [1.35, 1.5 * long, 0.16],
            c(DARK_BROWN),
        );
        slab(
            m,
            &arm,
            [0.5, s * 0.75 * long, 0.03],
            [0.25, 1.5 * long, 0.22],
            c(STEEL),
        );
        slab(
            m,
            &arm,
            [-0.1, s * 1.2 * long, 0.02],
            [1.4, 0.32, 0.2],
            c(RED),
        );
        let hand = arm
            .of(Pose::at(0., s * 1.5 * long, 0.))
            .roll(s * (0.35 * (t * 13. - 0.9).sin() - 0.1));
        slab(
            m,
            &hand,
            [-0.05, s * 0.55 * long, 0.],
            [1.1, 1.1 * long, 0.12],
            c(BROWN),
        );
        for i in 0..4 {
            let f = i as f32;
            let tip = hand
                .of(Pose::at(0.35 - f * 0.28, s * 1. * long, 0.))
                .yaw(-s * f * 0.16);
            slab(
                m,
                &tip,
                [0., s * 0.42 * long, 0.],
                [0.2, 0.9 * long, 0.08],
                c(BLACK),
            );
        }
        // A thruster under each wing.
        pipe(
            m,
            &arm,
            &[
                [0.45, s * 0.7, -0.25, 0.15, 0.15],
                [-0.55, s * 0.7, -0.25, 0.2, 0.2],
            ],
            c(STEEL),
        );
    }
    // The long black neck.
    let at = |up: [f32; 2], ahead: [f32; 2], low: [f32; 2]| {
        let f = |i: usize| mix(mix(up[i], ahead[i], mood.reach), low[i], mood.peck);
        [f(0), f(1)]
    };
    let joints = [
        at([0.95, 1.95], [0.9, 1.95], [0.9, 1.9]),
        at([1.62, 2.4], [1.6, 2.1], [1.6, 1.8]),
        at([1.72, 3.25], [2.45, 2.2], [2., 1.2]),
        at([1.8, 4.1], [3.25, 2.35], [2.2, 0.55]),
    ];
    let thick = [0.42, 0.26, 0.2, 0.2];
    let line: [[f32; 5]; 4] = std::array::from_fn(|i| {
        let [x, z] = joints[i];
        [x, 0., z, thick[i], thick[i]]
    });
    pipe(m, hull, &line, c(BLACK));
    // The armband went where a goose has room for one.
    let [x, z] = joints[1];
    let lean = (joints[2][0] - x).atan2(joints[2][1] - z);
    let band = hull.of(Pose::at(x, 0., z).pitch(lean));
    pipe(
        m,
        &band,
        &[[0., 0., -0.1, 0.35, 0.35], [0., 0., 0.12, 0.31, 0.31]],
        c(RED),
    );
    for x in [-0.34, 0.34] {
        slab(m, &band, [x, 0., 0.], [0.05, 0.17, 0.17], c(YELLOW));
    }
    let [x, z] = joints[3];
    let size = if mood.small { 1.35 } else { 1.12 };
    let h = &hull
        .of(Pose::at(x, 0., z).pitch(0.7 * mood.peck - 0.12 * mood.open))
        .grow(size);
    pipe(
        m,
        h,
        &[
            [-0.34, 0., 0.02, 0.16, 0.16],
            [-0.12, 0., 0.1, 0.3, 0.29],
            [0.18, 0., 0.1, 0.29, 0.27],
            [0.42, 0., 0.04, 0.17, 0.17],
        ],
        c(BLACK),
    );
    // The white chin strap runs from cheek to cheek.
    for s in [-1., 1.] {
        oval(m, h, [-0.13, s * 0.29, 0.02], [0.3, 0.1, 0.5], c(WHITE));
    }
    oval(m, h, [-0.1, 0., -0.22], [0.36, 0.6, 0.12], c(WHITE));
    // Beak.
    let top = h.of(Pose::at(0.36, 0., 0.05).pitch(-0.35 * mood.open));
    let low = h.of(Pose::at(0.36, 0., -0.03).pitch(0.6 * mood.open));
    let bill = c(0x34353d);
    pipe(
        m,
        &top,
        &[[0., 0., 0.03, 0.15, 0.11], [0.5, 0., -0.02, 0.09, 0.04]],
        bill,
    );
    pipe(
        m,
        &low,
        &[[0., 0., -0.03, 0.13, 0.06], [0.44, 0., 0., 0.08, 0.03]],
        bill,
    );
    if mood.open > 0.2 {
        slab(m, &low, [0.2, 0., 0.05], [0.36, 0.12, 0.05], c(0xff6f7d));
    }
    // Camera eyes in steel rims, and an antenna that blinks.
    for s in [-1., 1.] {
        if !mood.small {
            oval(
                m,
                h,
                [0.148, s * 0.237, 0.168],
                [0.423, 0.194, 0.38],
                c(0x392821),
            );
            oval(
                m,
                &h.of(Pose::at(0.173, s * 0.25, 0.279).pitch(0.38)),
                [0.; 3],
                [0.48, 0.19, 0.124],
                c(0x354048),
            );
            for i in 0..5 {
                let u = i as f32;
                tailor(
                    m,
                    &top,
                    [0.086 * u, s * (0.116 - 0.009 * u), -0.069],
                    [0.064, 0.049, 0.104],
                    c(0xd9bc89),
                );
            }
        }
        oval(m, h, [0.13, s * 0.29, 0.17], [0.27, 0.1, 0.27], c(STEEL));
        m.glow(|m| oval(m, h, [0.15, s * 0.35, 0.17], [0.17, 0.06, 0.17], 0xff2a2a));
    }
    if mood.small {
        // A propeller beanie keeps the small ones cheerful.
        slab(m, h, [0., 0., 0.4], [0.42, 0.42, 0.12], c(RED));
        slab(m, h, [0., 0., 0.52], [0.05, 0.05, 0.2], c(STEEL));
        let blade = h.of(Pose::at(0., 0., 0.62)).yaw(t * 16.);
        slab(m, &blade, [0., 0., 0.], [0.85, 0.13, 0.04], c(YELLOW));
    } else {
        let mast = h.of(Pose::at(-0.2, 0., 0.3).pitch(-0.25));
        slab(m, &mast, [0., 0., 0.35], [0.05, 0.05, 0.75], c(STEEL));
        for (z, wide) in [(0.35, 0.44), (0.52, 0.3)] {
            slab(m, &mast, [0., 0., z], [0.04, wide, 0.04], c(STEEL));
        }
        let k = if blink { 0xff2a2a } else { 0x5a1018 };
        m.glow(|m| slab(m, &mast, [0., 0., 0.76], [0.15, 0.15, 0.15], k));
    }
}
/// What sets the three members apart.
fn office(m: &mut Mesh, q: &Pose, name: &str, mood: &Mood, hurt: bool) {
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let head = [mix(1.8, 3.25, mood.reach), mix(4.1, 2.35, mood.reach)];
    let h = &q.of(Pose::at(head[0], 0., head[1])).grow(1.12);
    match name {
        "Chairgoose" => {
            // A peaked cap with far too much gold.
            slab(m, h, [0.02, 0., 0.42], [0.44, 0.48, 0.14], c(RED));
            slab(m, h, [-0.02, 0., 0.54], [0.58, 0.64, 0.14], c(0x59643c));
            slab(m, h, [0.3, 0., 0.37], [0.2, 0.42, 0.05], c(BLACK));
            slab(m, h, [0.26, 0., 0.5], [0.08, 0.18, 0.2], c(YELLOW));
        }
        "Treasurer Gander" => {
            // An accountant's visor, and the dues in a bag.
            slab(m, h, [-0.02, 0., 0.35], [0.5, 0.54, 0.12], c(0x2fae5a));
            slab(m, h, [0.33, 0., 0.33], [0.3, 0.52, 0.05], c(0x2fae5a));
            let bag = q.of(Pose::at(1.35, 0., 1.35));
            pipe(
                m,
                &bag,
                &[
                    [0., 0., -0.4, 0.3, 0.3],
                    [0.05, 0., -0.1, 0.44, 0.4],
                    [0., 0., 0.3, 0.13, 0.13],
                    [0., 0., 0.45, 0.22, 0.22],
                ],
                c(0xc8a25a),
            );
            slab(m, &bag, [0.44, 0., -0.1], [0.05, 0.1, 0.5], c(0x1f7a3c));
            slab(m, &bag, [0.44, 0., 0.02], [0.05, 0.34, 0.09], c(0x1f7a3c));
            slab(m, &bag, [0.44, 0., -0.2], [0.05, 0.34, 0.09], c(0x1f7a3c));
        }
        _ => {
            // A pencil behind the ear and the minutes on a clipboard.
            let pen = h.of(Pose::at(-0.05, 0.36, 0.38).pitch(0.2));
            slab(m, &pen, [0., 0., 0.], [0.7, 0.09, 0.09], c(YELLOW));
            slab(m, &pen, [0.45, 0., 0.], [0.12, 0.06, 0.06], c(BLACK));
            let board = q.of(Pose::at(1.42, 0., 1.35).pitch(-0.35));
            slab(m, &board, [0., 0., 0.], [0.08, 0.8, 1.], c(0x8a5a30));
            slab(m, &board, [0.06, 0., -0.05], [0.04, 0.66, 0.8], c(WHITE));
            for i in 0..4 {
                let z = 0.2 - i as f32 * 0.16;
                slab(m, &board, [0.09, 0., z], [0.02, 0.5, 0.05], c(BLACK));
            }
            slab(m, &board, [0.07, 0., 0.45], [0.09, 0.3, 0.12], c(STEEL));
        }
    }
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    let hurt = act.hurt > 0.3;
    let t = act.t + p.id as f32 * 0.37;
    match p.role {
        Role::Boss(_) => member(m, puffs, p, hurt, t),
        Role::Minion(_) => {
            let age = fallen(p);
            let roll = (age * 5.).min(1.) * PI * 0.9;
            let q = Pose::stand(p.p, roll.min(1.) * 0.95, p.dir)
                .grow(0.4)
                .roll(roll);
            let mood = Mood {
                peck: (t * 5.).sin().max(0.).powi(2) * 0.8,
                spread: if p.dead > 0 { 0.7 } else { 0. },
                reach: if p.dead > 0 { 1. } else { 0. },
                walking: p.moving || p.dead > 0,
                small: true,
                ..Default::default()
            };
            goose(m, &q, &mood, t, hurt);
            let hull = q.roll(if mood.walking {
                (t * 9.).sin() * 0.13
            } else {
                0.
            });
            let c = |k| if hurt { 0xffffff } else { k };
            let shell = [0x744831, 0x4f3534, 0x443c30][p.id as usize % 3];
            for side in [-1., 1.] {
                let pod = hull.of(Pose::at(-0.25, side * 0.864, 1.675).roll(-side * 1.57));
                for (z, d, k) in [
                    (0., 0.696, shell),
                    (0.108, 0.515, 0x251e24),
                    (0.186, 0.315, 0xc67928),
                ] {
                    cast(m, &pod, Model::BILLET, [0., 0., z], [d, d, 0.174], c(k));
                }
                for i in 0..4 {
                    let blade = hull
                        .of(Pose::at(-0.912 + i as f32 * 0.249, side * 0.639, 2.049).pitch(0.48));
                    tailor(
                        m,
                        &blade,
                        [0.; 3],
                        [0.437, 0.319, 0.151],
                        c(if i % 2 == 0 { shell } else { 0x2e2827 }),
                    );
                }
                let aerial = hull.of(Pose::at(-0.727, side * 0.316, 2.25).pitch(-0.47));
                let len = 0.538 + 0.105 * (p.id % 3) as f32;
                slab(
                    m,
                    &aerial,
                    [0., 0., len * 0.5],
                    [0.071, 0.071, len],
                    c(0x29252c),
                );
                m.glow(|m| oval(m, &aerial, [0., 0., len], [0.157; 3], c(0xff451b)));
            }
            if p.dead > 0 {
                dizzy(m, p.p, 1.3, 0.5, t);
            }
        }
        Role::Elite(_) => mallard(m, p, hurt, t),
        Role::Target(_) => nest(m, p, hurt, t),
        _ => return false,
    }
    true
}
fn member(m: &mut Mesh, puffs: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    let age = fallen(p);
    let air = (p.height / 1.5).min(1.);
    let mut mood = Mood {
        spread: air,
        reach: air,
        tucked: air,
        walking: p.moving && p.height < 0.3,
        ..Default::default()
    };
    let (mut lift, mut nose) = (0., 0.);
    if p.dead == 0 && p.load > 0 {
        let left = p.load as f32;
        match p.slot {
            HONK if left > 20. => {
                // Draws breath: rears back with the wings half open.
                let u = ((50. - left) / 25.).min(1.);
                (mood.spread, mood.open, nose) = (0.55 * u, 0.3 * u, -0.3 * u);
            }
            HONK => {
                let u = left / 20.;
                let shake = (t * 40.).sin() * 0.04;
                (mood.spread, mood.open, mood.reach) = (0.8 * u, u.sqrt(), u.sqrt() * 0.9);
                nose = 0.15 * u + shake;
            }
            STOMP if left > 15. => {
                let u = (45. - left) / 30.;
                (mood.spread, lift) = ((u * 3.).min(1.), 6. * u * (1. - u));
                mood.open = 0.6;
            }
            STOMP => (mood.spread, mood.open) = (left / 15., left / 15.),
            _ => {}
        }
    }
    let fall = (age * 2.2).min(1.);
    let h = (p.height * (1. - fall * fall)).max(0.) + lift + fall * 2.6;
    let mut q = Pose::stand(p.p, h, p.dir).grow(1.13).pitch(nose);
    if p.height > 0.3 && p.dead == 0 {
        q = q.pitch(0.12 * (t * 2.).sin());
        for s in [-1., 1.] {
            let jet = q.point([-0.9, s * 1.3, 1.75]);
            for i in 0..4 {
                let u = i as f32 / 4.;
                particle(
                    puffs,
                    V(jet[0], jet[2]) - p.dir * (u * 1.5),
                    jet[1] - u * 0.2,
                    0.34 - 0.18 * u,
                    1. - u,
                    FIERY,
                );
            }
        }
    }
    if p.dead > 0 {
        // On its back with its feet in the air.
        q = q.roll(fall * 2.7);
        (mood.spread, mood.tucked, mood.walking) = (0.9, 0., true);
        (mood.open, mood.reach) = (0.8, fall);
        dizzy(m, p.p + p.dir * 1.5, 3.4, 1.1, t);
        for i in 0..5 {
            let u = (t * 0.7 + i as f32 * 0.2).fract();
            puff(
                puffs,
                p.p + V(0.6, 0.).rot(i as f32 * 2.),
                1.5 + u * 3.,
                0.5 + u,
                0.5 * (1. - u),
            );
        }
    }
    goose(m, &q, &mood, t, hurt);
    office(m, &q, &p.name, &mood, hurt);
}
/// A duck in a trench coat. Nobody suspects a thing.
fn mallard(m: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    let c = |k: u32| if hurt { 0xffffff } else { k };
    const COAT: u32 = 0x996739;
    const GREEN: u32 = 0x125038;
    const ORANGE: u32 = 0xff8a1e;
    let age = fallen(p);
    let step = if p.moving && p.dead == 0 {
        (t * 9.).sin()
    } else {
        0.
    };
    let base = Pose::stand(p.p, (age * 3.).min(1.) * 0.55, p.dir)
        .grow(1.08)
        .pitch(-(age * 3.).min(1.) * FRAC_PI_2);
    for s in [-1., 1.] {
        let ahead = s * step * 0.28;
        slab(
            m,
            &base,
            [ahead, s * 0.24, 0.25],
            [0.12, 0.12, 0.5],
            c(ORANGE),
        );
        slab(
            m,
            &base,
            [ahead + 0.16, s * 0.24, 0.05],
            [0.6, 0.38, 0.1],
            c(ORANGE),
        );
    }
    let q = &base.roll(step * 0.1);
    pipe(
        m,
        q,
        &[
            [0., 0., 0.38, 0.62, 0.66],
            [0., 0., 0.85, 0.58, 0.58],
            [0., 0., 1.35, 0.5, 0.48],
            [0., 0., 1.68, 0.32, 0.3],
        ],
        c(COAT),
    );
    // Tail feathers stick out of the coat.
    let tail = q.of(Pose::at(-0.75, 0., 0.75).pitch(0.7));
    slab(m, &tail, [0., 0., 0.], [0.6, 0.4, 0.1], c(WHITE));
    slab(m, &tail, [0.05, 0., 0.1], [0.35, 0.2, 0.12], c(BLACK));
    pipe(
        m,
        q,
        &[[0., 0., 0.9, 0.61, 0.61], [0., 0., 1.03, 0.6, 0.6]],
        c(0x5c4023),
    );
    slab(m, q, [0.58, 0., 0.97], [0.1, 0.2, 0.2], c(YELLOW));
    slab(m, q, [0.52, 0., 1.35], [0.1, 0.05, 0.6], c(0x8a6a38));
    for s in [-1., 1.] {
        slab(m, q, [0.38, s * 0.22, 1.55], [0.22, 0.26, 0.3], c(0xb08a50));
        slab(m, q, [0.05, s * 0.6, 1.25], [0.32, 0.24, 0.55], c(COAT));
        let flap = q.of(Pose::at(0.424, s * 0.263, 1.386).roll(s * 0.35));
        tailor(m, &flap, [0.; 3], [0.16, 0.181, 0.548], c(0x674126));
        for z in [1.146, 1.269, 1.392] {
            oval(m, q, [0.538, s * 0.131, z], [0.077; 3], c(0xcb8735));
        }
        let sleeve = q.of(Pose::at(0.05, s * 0.58, 1.12).yaw(-s * 0.35));
        slab(m, &sleeve, [0.32, 0., 0.], [0.7, 0.22, 0.24], c(COAT));
        slab(m, &sleeve, [0.7, 0., 0.], [0.14, 0.18, 0.2], c(GREEN));
        slab(m, q, [0.08, s * 0.74, 1.33], [0.24, 0.06, 0.24], c(RED));
    }
    // White collar ring, then the unmistakable green head.
    pipe(
        m,
        q,
        &[[0., 0., 1.68, 0.3, 0.3], [0.02, 0., 1.82, 0.28, 0.28]],
        c(WHITE),
    );
    pipe(
        m,
        q,
        &[
            [0.02, 0., 1.82, 0.26, 0.26],
            [0.06, 0., 2.04, 0.44, 0.46],
            [0.06, 0., 2.32, 0.47, 0.5],
            [0.02, 0., 2.58, 0.34, 0.36],
        ],
        c(GREEN),
    );
    slab(m, q, [0.76, 0., 2.08], [0.6, 0.48, 0.1], c(0xffc62e));
    slab(m, q, [0.7, 0., 1.98], [0.48, 0.4, 0.07], c(ORANGE));
    slab(m, q, [0.45, 0., 2.32], [0.18, 0.88, 0.17], c(BLACK));
    // Fedora, with a wire that leads nowhere good.
    let hat = &q.of(Pose::at(-0.06, 0., 2.6).pitch(-0.12));
    pipe(
        m,
        hat,
        &[[0., 0., -0.03, 0.5, 0.5], [0., 0., 0.04, 0.48, 0.48]],
        c(0x3a3f4a),
    );
    pipe(
        m,
        hat,
        &[[0., 0., 0.04, 0.33, 0.33], [0., 0., 0.36, 0.25, 0.28]],
        c(0x3a3f4a),
    );
    pipe(
        m,
        hat,
        &[[0., 0., 0.04, 0.35, 0.35], [0., 0., 0.14, 0.34, 0.34]],
        c(RED),
    );
    slab(m, hat, [-0.3, 0.3, 0.45], [0.04, 0.04, 0.7], c(STEEL));
    m.glow(|m| slab(m, hat, [-0.3, 0.3, 0.84], [0.12, 0.12, 0.12], 0xff2a2a));
    if p.dead == 0 {
        m.model(
            Model::MG,
            q.of(Pose::at(0.45, 0., 1.13)).grow(1.25),
            Look::of(RED),
        );
    } else {
        dizzy(m, p.p - p.dir * 2., 1.5, 0.7, t);
    }
}
/// Eggs in a nest under a turning dish.
fn nest(m: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let twigs = [0x8a6236, 0x6f4a26, 0xa37a48];
    m.drum(p.p, 0.02, 0.3, 1.35, c(0x5d4022), 20);
    for i in 0..54 {
        let layer = i / 18;
        let d = V(1., 0.).rot(i as f32 * TAU / 18. + layer as f32 * 0.17);
        let r = 1.35 + layer as f32 * 0.13;
        let tilt = ((i * 7) % 5) as f32 * 0.1 - 0.2;
        let q = Pose::stand(p.p + d * r, 0.22 + layer as f32 * 0.24, d).roll(tilt);
        slab(m, &q, [0., 0., 0.], [0.2, 1.05, 0.16], c(twigs[i % 3]));
    }
    let home = Pose::stand(p.p, 0., V(-0.6, 0.8));
    for i in 0..4 {
        let d = V(0.72, 0.).rot(i as f32 * TAU / 4. + 0.4);
        let q = home.of(Pose::at(d.0, d.1, 0.85)).roll(0.15);
        shell(m, &q, 0.44, c(WHITE), t + i as f32 * 0.5);
    }
    let mast = c(STEEL);
    slab(m, &home, [0., 0., 1.8], [0.2, 0.2, 3.2], mast);
    for z in [1.7, 2.3] {
        let bar = home.yaw(0.6);
        slab(m, &bar, [0., 0., z], [0.08, 1.5, 0.08], mast);
        for s in [-0.7, 0.7] {
            slab(m, &bar, [0., s, z], [0.08, 0.08, 0.35], mast);
        }
    }
    let dish = home.of(Pose::at(0., 0., 3.1)).yaw(t * 1.3).pitch(-0.35);
    pipe(
        m,
        &dish,
        &[
            [0.05, 0., 0., 0.18, 0.18],
            [0.2, 0., 0., 0.62, 0.62],
            [0.45, 0., 0., 0.92, 0.92],
        ],
        c(0xd9dee2),
    );
    pipe(
        m,
        &dish,
        &[[0.46, 0., 0., 0.8, 0.8], [0.47, 0., 0., 0.8, 0.8]],
        c(RED),
    );
    slab(m, &dish, [0.75, 0., 0.], [0.6, 0.07, 0.07], mast);
    m.glow(|m| {
        slab(m, &dish, [1.08, 0., 0.], [0.2, 0.2, 0.2], YELLOW);
        let k = if (t * 5.).sin() > 0. {
            0xff2a2a
        } else {
            0x5a1018
        };
        slab(m, &home, [0., 0., 3.75], [0.22, 0.22, 0.22], k);
        let wave = (t * 0.8).fract();
        m.ring(p.p, 3.3, 0.8 + wave * 1.9, 0.09 * (1. - wave), 0xff2f55, 28);
    });
    slab(m, &home, [0., 0., 3.5], [0.09, 0.09, 0.4], mast);
}
/// An egg with a camera in it, standing on its fat end.
fn shell(m: &mut Mesh, q: &Pose, r: f32, k: u32, t: f32) {
    pipe(
        m,
        q,
        &[
            [0., 0., -r, r * 0.4, r * 0.4],
            [0., 0., -r * 0.55, r * 0.86, r * 0.86],
            [0., 0., 0., r, r],
            [0., 0., r * 0.7, r * 0.72, r * 0.72],
            [0., 0., r * 1.2, r * 0.25, r * 0.25],
        ],
        k,
    );
    let k = if (t * 8.).sin() > 0. {
        0xff2a2a
    } else {
        0x8a1420
    };
    m.glow(|m| {
        pipe(
            m,
            q,
            &[
                [0., 0., r * 0.1, r * 1.03, r * 1.03],
                [0., 0., r * 0.3, r * 0.97, r * 0.97],
            ],
            k,
        )
    });
}
fn egg(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, at: V, h: f32, t: f32) {
    let q = Pose::stand(at, h + 0.4, V(1., 0.).rot(t * 3.)).pitch(t * 7.);
    let k = if b.style == HATCH { 0xffb638 } else { WHITE };
    shell(m, &q, if b.style == HATCH { 0.75 } else { 0.6 }, k, t);
    particle(puffs, at, h + 0.4, 0.7, 0.4, SPARK);
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let d = lane.unit();
    let side = V(-d.1, d.0);
    match b.style {
        SOUND => {
            // Rings of noise leave the beak.
            let loud = u >= 1.;
            for i in 0..5 {
                let w = ((if loud { u * 2.4 } else { t * 0.8 }) + i as f32 * 0.2).fract();
                let r = 2. + w * (lane.len() - 1.6);
                let wide = if loud { 0.34 * (2. - u) } else { 0.07 };
                let k = if loud { 0xfff2a8 } else { 0xffa04a };
                m.glow(|m| {
                    for j in -3..3 {
                        let a = |j: i32| b.p + d.rot(j as f32 * 0.075) * r;
                        m.line(a(j), a(j + 1), 0.3 + w * 0.9, wide, k);
                    }
                });
            }
        }
        DIVE => {
            if u < 1. {
                // Arrows run the way the goose will come.
                let n = (lane.len() / 4.) as i32;
                m.glow(|m| {
                    for i in 0..n {
                        let at = (i as f32 + (t * 1.6).fract()) * 4.;
                        let tip = b.p + d * at.min(lane.len());
                        for s in [-1., 1.] {
                            m.line(tip, tip - d * 1.1 + side * (s * 1.1), 0.12, 0.2, 0xff5a30);
                        }
                    }
                });
            } else {
                let fade = 2. - u;
                for i in 0..14 {
                    let f = i as f32;
                    let q = b.p + d * (lane.len() * f / 14.) + side * ((f * 2.4).sin() * 1.5);
                    m.glow(|m| m.line(q, q + d * 2.4, 0.4, 0.09 * fade, WHITE));
                    // Feathers settle.
                    let q = Pose::stand(q + side, 0.2 + fade * 1.4, d.rot(t * 3. + f)).roll(t * 2.);
                    slab(m, &q, [0., 0., 0.], [0.5, 0.15, 0.04], DARK_BROWN);
                    puff(
                        puffs,
                        b.p + d * (lane.len() * f / 14.),
                        0.4,
                        0.8,
                        0.4 * fade,
                    );
                }
            }
        }
        SPOT => {
            // Follows until it locks, then turns red and strikes.
            let locked = u > 0.7;
            let k = if locked { 0xff2a2a } else { 0xffe27a };
            if u < 1. {
                let eye = pt(b.p + d * 1.7, b.start_h + 4.);
                for s in [-1., 0., 1.] {
                    let edge = b.end + side * (s * b.size * 0.95);
                    let wide = if locked { 0.16 } else { 0.08 };
                    ray_of_light(m, eye, pt(edge, 0.12), wide, k);
                }
                m.glow(|m| {
                    let turn = if locked { 0.785 } else { t * 1.4 };
                    for i in 0..4 {
                        let a = V(1., 0.).rot(turn + i as f32 * FRAC_PI_2);
                        let q = b.end;
                        m.line(q + a * 0.5, q + a * (b.size - 0.2), 0.13, 0.13, k);
                    }
                    m.ring(b.end, 0.13, 0.5, 0.12, k, 20);
                    m.ring(b.end, 0.13, b.size - 0.3, 0.16, k, 36);
                });
            } else {
                let fade = 2. - u;
                m.glow(|m| {
                    m.drum(b.end, 0.1, 13., b.size * 0.42 * fade, 0xffe9b0, 18);
                    m.ring(
                        b.end,
                        0.3,
                        b.size * (1.7 - 0.7 * fade),
                        0.4 * fade,
                        0xff5a3a,
                        40,
                    );
                });
                particle(puffs, b.end, 0.8, b.size * 1.3, fade, FIERY);
            }
        }
        SPLAT => {
            // The culprit flies on without looking back.
            let way = V(0.8, 0.6);
            let q = Pose::stand(b.end + way * ((u - 0.35) * 26.), 7.5, way).grow(0.5);
            let mood = Mood {
                spread: 1.,
                reach: 1.,
                tucked: 1.,
                small: true,
                ..Default::default()
            };
            goose(m, &q, &mood, t, false);
            if u < 1. {
                let h = 7. * (1. - ((u - 0.35) / 0.65).max(0.).powi(2));
                if u > 0.35 {
                    let q = Pose::stand(b.end, h, way);
                    shell(m, &q, 0.42, WHITE, 0.);
                }
            } else {
                let r = b.size * (0.55 + 0.35 * (u - 1.));
                m.drum(b.end, 0.05, 0.05, r, WHITE, 18);
                for i in 0..7 {
                    let at = b.end + V(r + 0.25, 0.).rot(i as f32 * 0.9);
                    m.drum(at, 0.05, 0.04, 0.3 + 0.05 * (i % 3) as f32, 0xe4e4d0, 10);
                }
            }
        }
        _ => {}
    }
}
