use super::super::comrade::fist;
use super::city_park::{dizzy, fallen, pipe};
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    scene: |m, _, s, t| monkeys(m, s, t),
    missile: banana,
    blow,
    ..PLAIN
};
// These match the script on the server.
const SWIPE: u8 = 1;
const CHARGE: u8 = 2;
const DAZED: u8 = 3;
const ROAR: u8 = 4;
const LEAP: u8 = 5;
const CLAWS: u32 = 1;
const PEANUT: u32 = 2;
const CRASH: u32 = 3;
const JUMP: f32 = 46.;

const FUR: u32 = 0x85491f;
const DARK_FUR: u32 = 0x5a2f14;
const TAN: u32 = 0xd8a566;
const BLACK: u32 = 0x17181d;
const WHITE: u32 = 0xf4f1e6;
const STEEL: u32 = 0xaab4bd;
const RED: u32 = 0xd01028;
const YELLOW: u32 = 0xffd23c;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    let hurt = act.hurt > 0.3;
    let t = act.t + p.id as f32 * 0.37;
    match p.role {
        Role::Boss(_) => bear(m, puffs, p, hurt, t),
        Role::Minion(_) if p.id % 3 == 0 => flamingo(m, p, hurt, t),
        Role::Minion(_) => penguin(m, p, hurt, t),
        Role::Elite(_) => ostrich(m, p, hurt, t),
        Role::Target(_) => key(m, p, t),
        _ => return false,
    }
    true
}
/// A floppy beret with a little stalk, sitting at `at` in `h`.
fn beret(m: &mut Mesh, h: &Pose, at: Pt, r: f32, k: u32) {
    let q = h.of(Pose::at(at[0], at[1], at[2]).roll(0.22));
    pipe(
        m,
        &q,
        &[
            [0., 0., 0., r * 0.62, r * 0.62],
            [0., 0., r * 0.2, r, r],
            [0., 0., r * 0.48, r * 0.8, r * 0.8],
            [0., 0., r * 0.58, r * 0.3, r * 0.3],
        ],
        k,
    );
    slab(m, &q, [0., 0., r * 0.72], [r * 0.14, r * 0.14, r * 0.35], k);
}
/// How the bear holds himself.
struct Stance {
    /// 0 on all fours, 1 upright.
    up: f32,
    /// Turn of each foreleg about the shoulder, forward and up.
    arms: [f32; 2],
    open: f32,
    /// Head down, or up when negative.
    nod: f32,
    step: f32,
}
fn bear(m: &mut Mesh, puffs: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    let mut b = Stance {
        up: 0.,
        arms: [0.; 2],
        open: 0.1,
        nod: 0.1,
        step: if p.moving && p.dead == 0 {
            (t * 7.).sin()
        } else {
            0.
        },
    };
    let left = p.load as f32;
    let mut sway = 0.;
    let mut stars = false;
    if p.dead == 0 && p.load > 0 {
        match p.slot {
            SWIPE => {
                // Up on his hind legs, one paw high, then down across the front.
                let u = 45. - left;
                b.up = (u / 9.).min(1.) * (left / 9.).min(1.);
                let hit = ((u - 23.) / 5.).clamp(0., 1.);
                b.arms = [2.7 - 2.9 * hit, 0.5];
                sway = 0.5 - 1. * hit;
                b.open = 0.7;
            }
            CHARGE if !p.moving => {
                // Scrapes the ground with one paw.
                b.nod = 0.55;
                b.arms = [0.5 * (t * 14.).sin(), 0.];
                puff(
                    puffs,
                    p.p + p.dir * 1.2,
                    0.3,
                    0.5 + 0.3 * (t * 14.).sin().abs(),
                    0.5,
                );
            }
            CHARGE => {
                let run = (t * 16.).sin();
                (b.step, b.nod, b.open) = (run * 1.7, 0.4, 0.8);
                for i in 0..7 {
                    let f = i as f32;
                    let q = p.p - p.dir * (1.5 + f * 0.9) + V(0.9, 0.).rot(f * 2.4);
                    puff(puffs, q, 0.4 + f * 0.1, 0.8 + f * 0.13, 0.6 - f * 0.07);
                }
            }
            DAZED => {
                b.nod = 0.45 + 0.15 * (t * 4.).sin();
                sway = 0.16 * (t * 3.).sin();
                b.open = 0.5;
                stars = true;
            }
            ROAR => {
                let u = ((84. - left) / 12.).min(1.) * (left / 10.).min(1.);
                let shake = (t * 38.).sin() * 0.05;
                (b.up, b.open, b.nod) = (u, u, -0.55 * u + shake);
                b.arms = [1.9 * u + shake, 1.9 * u - shake];
            }
            LEAP => {
                let u = 1. - left / JUMP;
                b.up = (4. * u * (1. - u)).min(1.) * 0.75;
                b.arms = [2.4 * b.up, 2.4 * b.up];
                b.open = 0.8;
            }
            _ => {}
        }
    }
    let age = fallen(p);
    let fall = (age * 1.8).min(1.);
    let mut root = Pose::stand(p.p, p.height * (1. - fall) + fall * 0.5, p.dir)
        .grow(1.05)
        .yaw(sway);
    if p.dead > 0 {
        // Sits down hard and rolls over.
        root = root.roll(fall * fall * 1.45);
        b.arms = [0.9 * fall, 0.5 * fall];
        stars = true;
    }
    let head = grizzly(m, &root, &b, hurt);
    if stars {
        dizzy(m, V(head[0], head[2]), head[1] + 1.1, 1.4, t);
    }
    if p.slot == ROAR && p.load > 12 && p.dead == 0 {
        // Rings of noise.
        for i in 0..3 {
            let u = (t * 1.5 + i as f32 / 3.).fract();
            let q = V(head[0], head[2]) + p.dir * 0.8;
            m.ring(q, head[1], 0.8 + u * 3.6, 0.22 * (1. - u), 0xffe27a, 26);
        }
    }
}
/// The bear itself, about 3.4 tall on all fours and 5.5 upright. Returns where the head is.
fn grizzly(m: &mut Mesh, root: &Pose, b: &Stance, hurt: bool) -> Pt {
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let rock = root.roll(b.step * 0.05);
    let trunk = rock.of(Pose::at(-1.35, 0., 1.75).pitch(-1.25 * b.up));
    // Hind legs stay where they are.
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let swing = b.step * if i == 0 { 0.45 } else { -0.45 };
        let hip = root.of(Pose::at(-1.3, s * 0.78, 1.65).pitch(-swing));
        pipe(
            m,
            &hip,
            &[
                [0., 0., 0.4, 0.4, 0.5],
                [0., 0., -0.2, 0.58, 0.72],
                [0.05, 0., -1., 0.42, 0.45],
                [0.1, 0., -1.5, 0.45, 0.5],
            ],
            c(DARK_FUR),
        );
        foot(m, &hip, 0.2, -1.52, &c);
    }
    // Rump, belly, the hump over the shoulders, then the neck.
    pipe(
        m,
        &trunk,
        &[
            [-0.85, 0., 0.1, 0.45, 0.45],
            [-0.5, 0., 0.1, 1., 0.95],
            [0.3, 0., 0.05, 1.22, 1.12],
            [1.3, 0., 0.15, 1.2, 1.12],
            [2.2, 0., 0.42, 1.12, 1.14],
            [2.85, 0., 0.5, 0.78, 0.82],
        ],
        c(FUR),
    );
    pipe(
        m,
        &trunk,
        &[
            [-0.3, 0., -0.3, 0.65, 0.68],
            [0.5, 0., -0.42, 0.85, 0.82],
            [1.5, 0., -0.36, 0.8, 0.8],
            [2.2, 0., -0.12, 0.5, 0.68],
        ],
        c(TAN),
    );
    pipe(
        m,
        &trunk,
        &[[-0.8, 0., 0.45, 0.24, 0.24], [-1.1, 0., 0.6, 0.2, 0.2]],
        c(DARK_FUR),
    );
    // A red sash from one shoulder to the other hip, hung with keys all the way round.
    let sash = trunk.of(Pose::at(1.35, 0., 0.12).yaw(0.42));
    pipe(
        m,
        &sash,
        &[[-0.24, 0., 0., 1.36, 1.21], [0.24, 0., 0.05, 1.36, 1.22]],
        c(RED),
    );
    for i in 0..9 {
        let (s, w) = (i as f32 * TAU / 9. + 0.35).sin_cos();
        let q = sash
            .of(Pose::at(0., w * 1.4, s * 1.25))
            .roll(i as f32 * TAU / 9. + 0.35 - FRAC_PI_2);
        small_key(m, &q, c(YELLOW));
    }
    // A saddlecloth with the fist, for whoever looks down on him.
    let back = trunk.of(Pose::at(0.15, 0., 0.).pitch(-FRAC_PI_2 + 0.03));
    slab(m, &back, [1.2, 0., 0.], [0.12, 1.45, 1.35], c(RED));
    for y in [-0.68, 0.68] {
        slab(m, &back, [1.21, y, 0.], [0.13, 0.12, 1.37], c(YELLOW));
    }
    if !hurt {
        fist(m, &back, 1.265, 0., 1.05, YELLOW);
    }
    // Forelegs hang from the shoulders and swing with the trunk.
    for (i, s) in [1., -1.].into_iter().enumerate() {
        let swing = b.step * if i == 0 { 0.45 } else { -0.45 };
        let hang = 1.25 * b.up * 0.75;
        let arm = trunk
            .of(Pose::at(2.2, s * 0.98, 0.2).pitch(hang - swing - b.arms[i]))
            .roll(s * 0.16 * b.up);
        pipe(
            m,
            &arm,
            &[
                [0., 0., 0.45, 0.35, 0.45],
                [0., 0., -0.1, 0.5, 0.62],
                [0., 0., -1., 0.4, 0.44],
                [0.05, 0., -1.75, 0.46, 0.5],
            ],
            c(DARK_FUR),
        );
        foot(m, &arm, 0.12, -1.8, &c);
        if i == 0 {
            // The cuff he broke, and what is left of the chain.
            pipe(
                m,
                &arm,
                &[[0., 0., -1.45, 0.58, 0.6], [0., 0., -1.15, 0.54, 0.56]],
                c(STEEL),
            );
            for j in 0..4 {
                let f = j as f32;
                let link = arm
                    .of(Pose::at(-0.55 - f * 0.12, 0.25, -1.35 - f * 0.1))
                    .roll(f * 1.57);
                let link = link.of(Pose::at(-f * 0.2, 0., 0.));
                slab(m, &link, [0., 0.1, 0.], [0.34, 0.08, 0.1], c(STEEL));
                slab(m, &link, [0., -0.1, 0.], [0.34, 0.08, 0.1], c(STEEL));
            }
        }
    }
    // The head stays level while the trunk rises.
    let h = &trunk
        .of(Pose::at(3.05, 0., 0.62).pitch(1.12 * b.up + b.nod))
        .grow(1.2);
    pipe(
        m,
        h,
        &[
            [-0.4, 0., 0.05, 0.5, 0.48],
            [0., 0., 0.12, 0.68, 0.62],
            [0.4, 0., 0.08, 0.58, 0.52],
            [0.62, 0., 0., 0.36, 0.34],
        ],
        c(FUR),
    );
    pipe(
        m,
        h,
        &[
            [0.5, 0., -0.05, 0.36, 0.26],
            [0.98, 0., -0.06, 0.28, 0.21],
            [1.08, 0., -0.05, 0.16, 0.12],
        ],
        c(TAN),
    );
    oval(m, h, [1.08, 0., 0.07], [0.238, 0.38, 0.231], c(BLACK));
    let jaw = h.of(Pose::at(0.45, 0., -0.24).pitch(0.75 * b.open));
    oval(m, &jaw, [0.25, 0., -0.05], [0.58, 0.44, 0.14], c(TAN));
    if b.open > 0.25 {
        oval(m, &jaw, [0.22, 0., 0.05], [0.48, 0.34, 0.08], c(0xc22a3a));
        for y in [-0.17, 0.17] {
            oval(m, &jaw, [0.46, y, 0.1], [0.09, 0.08, 0.2], c(WHITE));
            oval(m, h, [0.9, y, -0.28], [0.09, 0.08, 0.2], c(WHITE));
        }
    }
    for s in [-1., 1.] {
        // Split guard hairs around the ruff. An old ear tag still hangs from one side.
        for i in 0..8 {
            let u = i as f32 / 7.;
            let tuft = h.of(Pose::at(
                -0.267 + 0.542 * u,
                s * (0.556 + 0.058 * (u * 5.).sin()),
                0.426 - u * 0.6,
            )
            .roll(0.306 * s)
            .pitch(0.573));
            tailor(
                m,
                &tuft,
                [0.; 3],
                [0.411, 0.324, 0.63],
                c(if i % 3 == 0 { DARK_FUR } else { FUR }),
            );
        }
        oval(
            m,
            h,
            [0.472, 0.324 * s, 0.265],
            [0.324, 0.284, 0.223],
            c(DARK_FUR),
        );
        oval(
            m,
            h,
            [1.175, 0.081 * s, 0.092],
            [0.058, 0.074, 0.061],
            c(0x352a28),
        );
        if s > 0. {
            cast(
                m,
                h,
                Model::BILLET,
                [0.021, 0.753, 0.517],
                [0.062, 0.138, 0.254],
                c(0xedb651),
            );
            oval(m, h, [0.052, 0.752, 0.591], [0.061; 3], c(BLACK));
        }
        // Round ears, small eyes, angry brows.
        let ear = h.of(Pose::at(-0.12, s * 0.56, 0.62));
        pipe(
            m,
            &ear,
            &[[-0.1, 0., 0., 0.27, 0.27], [0.12, 0., 0., 0.25, 0.25]],
            c(DARK_FUR),
        );
        oval(m, &ear, [0.13, 0., 0.], [0.03, 0.26, 0.26], c(TAN));
        oval(m, h, [0.53, s * 0.28, 0.3], [0.12, 0.2, 0.17], c(WHITE));
        oval(m, h, [0.59, s * 0.26, 0.29], [0.05, 0.1, 0.12], c(BLACK));
        let brow = h.of(Pose::at(0.56, s * 0.29, 0.45).roll(s * 0.4));
        oval(m, &brow, [0., 0., 0.], [0.18, 0.36, 0.11], c(DARK_FUR));
    }
    beret(m, h, [-0.02, 0.05, 0.66], 0.52, c(RED));
    h.point([0., 0., 0.5])
}
/// A paw with claws.
fn foot(m: &mut Mesh, q: &Pose, x: f32, z: f32, c: &impl Fn(u32) -> u32) {
    slab(m, q, [x, 0., z], [1.05, 0.86, 0.3], c(DARK_FUR));
    for y in [-0.3, 0., 0.3] {
        slab(m, q, [x + 0.62, y, z - 0.05], [0.28, 0.12, 0.14], c(WHITE));
    }
}
/// Hangs below its place, flat against whatever is behind it.
fn small_key(m: &mut Mesh, q: &Pose, k: u32) {
    slab(m, q, [0., 0., 0.02], [0.3, 0.3, 0.08], k);
    slab(m, q, [-0.36, 0., 0.02], [0.5, 0.1, 0.08], k);
    slab(m, q, [-0.52, 0.1, 0.02], [0.1, 0.16, 0.08], k);
    slab(m, q, [-0.36, 0.09, 0.02], [0.08, 0.14, 0.08], k);
}
/// How far over a fallen bird is, and its pose. They all land on their backs.
fn bird(p: &Player, t: f32, waddle: f32) -> (Pose, f32) {
    let fall = (fallen(p) * 3.).min(1.);
    let step = if p.moving && p.dead == 0 {
        (t * 10.).sin()
    } else {
        0.
    };
    let q = Pose::stand(p.p, fall * 0.4, p.dir)
        .pitch(-fall * FRAC_PI_2)
        .roll(step * waddle);
    (q, step)
}
fn penguin(m: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let (q, step) = bird(p, t, 0.2);
    let q = &q.grow(1.05);
    let scarf = [0x812132, 0xbe451e, 0xa66c19][p.id as usize / 3 % 3];
    for s in [-1., 1.] {
        let x = 0.1 + s * step * 0.12;
        slab(m, q, [x, s * 0.17, 0.05], [0.36, 0.22, 0.1], c(0xff9a28));
    }
    pipe(
        m,
        q,
        &[
            [0., 0., 0.08, 0.28, 0.28],
            [0., 0., 0.4, 0.42, 0.4],
            [0., 0., 0.85, 0.34, 0.33],
            [0.02, 0., 1.1, 0.27, 0.27],
            [0.02, 0., 1.35, 0.25, 0.25],
            [0.02, 0., 1.46, 0.13, 0.13],
        ],
        c(0x20242e),
    );
    pipe(
        m,
        q,
        &[
            [0.12, 0., 0.12, 0.2, 0.22],
            [0.13, 0., 0.42, 0.33, 0.32],
            [0.12, 0., 0.82, 0.25, 0.25],
            [0.1, 0., 0.98, 0.12, 0.2],
        ],
        c(WHITE),
    );
    // A red scarf, for solidarity.
    pipe(
        m,
        q,
        &[[0.02, 0., 0.97, 0.33, 0.33], [0.02, 0., 1.1, 0.31, 0.31]],
        c(scarf),
    );
    slab(m, q, [-0.33, 0.1, 0.8], [0.07, 0.17, 0.42], c(scarf));
    for s in [-1., 1.] {
        let flap = 0.35 + 0.35 * (t * 11.).sin().abs();
        let wing = q.of(Pose::at(0., s * 0.34, 0.92)).roll(s * flap);
        slab(
            m,
            &wing,
            [0., s * 0.04, -0.28],
            [0.26, 0.08, 0.56],
            c(0x20242e),
        );
        plumage(
            m,
            &wing.of(Pose::at(0., s * 0.071, -0.301).grow(0.65)),
            [0x181622, 0x413546],
            hurt,
        );
        oval(
            m,
            q,
            [0.152, s * 0.174, 1.192],
            [0.17, 0.118, 0.19],
            c(0xe6c197),
        );
        oval(m, q, [0.24, s * 0.11, 1.28], [0.06, 0.11, 0.11], c(WHITE));
        oval(m, q, [0.28, s * 0.1, 1.27], [0.03, 0.05, 0.07], c(BLACK));
    }
    slab(m, q, [0.36, 0., 1.18], [0.26, 0.14, 0.09], c(0xff9a28));
    beret(m, q, [0., 0.02, 1.4], 0.3, c(scarf));
    if p.dead > 0 {
        dizzy(m, p.p - p.dir * 1.2, 1., 0.45, t);
    }
}
fn flamingo(m: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    const PINK: u32 = 0xc54757;
    const DEEP: u32 = 0x882236;
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let (q, step) = bird(p, t, 0.08);
    for s in [-1., 1.] {
        let leg = q.of(Pose::at(0., s * 0.12, 0.95).pitch(s * step * 0.5));
        slab(m, &leg, [0., 0., -0.45], [0.07, 0.07, 0.9], c(DEEP));
        slab(m, &leg, [0.1, 0., -0.9], [0.3, 0.2, 0.07], c(DEEP));
    }
    pipe(
        m,
        &q,
        &[
            [-0.62, 0., 1.05, 0.08, 0.08],
            [-0.3, 0., 1.1, 0.3, 0.25],
            [0.1, 0., 1.12, 0.33, 0.29],
            [0.38, 0., 1.2, 0.17, 0.17],
        ],
        c(PINK),
    );
    for s in [-1., 1.] {
        plumage(
            m,
            &q.of(Pose::at(-0.21, s * 0.361, 1.135).pitch(0.91).grow(0.93)),
            [0x64192b, 0xdb6655],
            hurt,
        );
        oval(m, &q, [-0.15, s * 0.32, 1.16], [0.7, 0.09, 0.32], c(DEEP));
    }
    let nip = (t * 6.).sin().max(0.) * 0.25;
    let head = [0.66 + nip, 1.98 - nip * 0.6];
    pipe(
        m,
        &q,
        &[
            [0.32, 0., 1.2, 0.12, 0.12],
            [0.62, 0., 1.35, 0.09, 0.09],
            [0.5, 0., 1.68, 0.08, 0.08],
            [head[0] - 0.08, 0., head[1], 0.09, 0.09],
        ],
        c(PINK),
    );
    let h = &q.of(Pose::at(head[0], 0., head[1]));
    pipe(
        m,
        h,
        &[
            [-0.16, 0., 0., 0.12, 0.12],
            [0., 0., 0.02, 0.17, 0.16],
            [0.16, 0., 0., 0.1, 0.1],
        ],
        c(PINK),
    );
    slab(m, h, [0.24, 0., -0.05], [0.2, 0.12, 0.13], c(WHITE));
    slab(m, h, [0.34, 0., -0.14], [0.12, 0.11, 0.16], c(BLACK));
    for s in [-1., 1.] {
        slab(m, h, [0.06, s * 0.16, 0.05], [0.08, 0.04, 0.08], c(BLACK));
    }
    beret(m, h, [-0.03, 0., 0.13], 0.26, c(RED));
    if p.dead > 0 {
        dizzy(m, p.p - p.dir * 1.8, 1., 0.45, t);
    }
}
/// The union's fastest organizer: all legs, a hard hat and a sign.
fn ostrich(m: &mut Mesh, p: &Player, hurt: bool, t: f32) {
    const SKIN: u32 = 0xf0a890;
    let c = |k: u32| if hurt { 0xffffff } else { k };
    let (q, step) = bird(p, t, 0.06);
    let q = &q.grow(1.02);
    for s in [-1., 1.] {
        let hip = q.of(Pose::at(-0.05, s * 0.28, 1.65).pitch(s * step * 0.6));
        pipe(
            m,
            &hip,
            &[
                [0., 0., 0.2, 0.2, 0.25],
                [0.05, 0., -0.3, 0.2, 0.22],
                [-0.08, 0., -0.75, 0.1, 0.1],
                [0.05, 0., -1.55, 0.08, 0.08],
            ],
            c(SKIN),
        );
        slab(m, &hip, [0.2, 0., -1.58], [0.55, 0.24, 0.12], c(0xb86a58));
    }
    pipe(
        m,
        q,
        &[
            [-0.95, 0., 1.95, 0.25, 0.25],
            [-0.6, 0., 1.85, 0.62, 0.52],
            [0., 0., 1.8, 0.75, 0.62],
            [0.5, 0., 1.88, 0.58, 0.5],
            [0.78, 0., 2., 0.26, 0.26],
        ],
        c(0x24222a),
    );
    // Plumes.
    for i in 0..5 {
        let a = (i as f32 - 2.) * 0.42;
        let tail = q
            .of(Pose::at(-0.9, a * 0.35, 2.05))
            .yaw(-a)
            .pitch(0.45 + 0.08 * (t * 8. + i as f32).sin());
        oval(m, &tail, [-0.3, 0., 0.05], [0.75, 0.27, 0.16], c(WHITE));
    }
    for s in [-1., 1.] {
        let flap = 0.3 + 0.3 * (t * 9.).sin();
        let wing = q.of(Pose::at(0.05, s * 0.6, 2.05)).roll(s * (flap - 0.5));
        plumage(
            m,
            &wing.of(Pose::at(-0.04, s * 0.624, 0.).roll(s * 1.16).grow(1.74)),
            [0xcdad8a, 0x453334],
            hurt,
        );
        oval(m, &wing, [0., s * 0.3, 0.], [0.95, 0.66, 0.16], c(0x24222a));
        slab(m, &wing, [-0.1, s * 0.72, 0.], [0.95, 0.34, 0.12], c(WHITE));
        slab(m, &wing, [0.05, s * 0.4, 0.02], [1., 0.16, 0.2], c(RED));
    }
    let bob = (t * 10.).sin() * 0.06;
    pipe(
        m,
        q,
        &[
            [0.68, 0., 1.95, 0.2, 0.2],
            [0.98, 0., 2.3, 0.13, 0.13],
            [0.95 + bob, 0., 2.85, 0.1, 0.1],
            [1.02 + bob, 0., 3.3, 0.11, 0.11],
        ],
        c(SKIN),
    );
    slab(m, q, [0.93, 0., 2.25], [0.34, 0.34, 0.14], c(RED));
    let h = &q.of(Pose::at(1.08 + bob, 0., 3.38)).grow(1.25);
    pipe(
        m,
        h,
        &[
            [-0.2, 0., 0., 0.15, 0.15],
            [0.02, 0., 0.03, 0.22, 0.2],
            [0.22, 0., 0., 0.13, 0.12],
        ],
        c(SKIN),
    );
    slab(m, h, [0.36, 0., -0.02], [0.34, 0.22, 0.07], c(0xffb038));
    slab(m, h, [0.33, 0., -0.09], [0.26, 0.18, 0.05], c(0xe08820));
    for s in [-1., 1.] {
        oval(m, h, [0.08, s * 0.19, 0.08], [0.17, 0.1, 0.17], c(WHITE));
        oval(m, h, [0.12, s * 0.24, 0.08], [0.08, 0.03, 0.09], c(BLACK));
    }
    pipe(
        m,
        h,
        &[[-0.01, 0., 0.15, 0.36, 0.38], [-0.01, 0., 0.2, 0.35, 0.37]],
        c(YELLOW),
    );
    pipe(
        m,
        h,
        &[
            [-0.02, 0., 0.2, 0.26, 0.28],
            [-0.02, 0., 0.36, 0.2, 0.22],
            [-0.02, 0., 0.42, 0.07, 0.07],
        ],
        c(YELLOW),
    );
    // The picket sign is strapped to the back, so both hands are free. It has no hands.
    let pole = q.of(Pose::at(-0.35, 0., 2.2).pitch(-0.12 + bob));
    slab(m, &pole, [0., 0., 0.8], [0.09, 0.09, 1.8], c(0x9a7444));
    slab(m, &pole, [0., 0., 1.75], [0.09, 1.35, 1.], c(WHITE));
    if !hurt {
        fist(m, &pole.of(Pose::at(0.05, 0., 0.)), 0.005, 1.75, 0.9, RED);
        fist(m, &pole.of(Pose::at(-0.05, 0., 0.)), -0.005, 1.75, 0.9, RED);
    }
    if p.dead > 0 {
        dizzy(m, p.p - p.dir * 3., 1.3, 0.7, t);
    }
}
/// A golden key as tall as a player. It turns, bobs and shines.
fn key(m: &mut Mesh, p: &Player, t: f32) {
    const GILT: u32 = 0xffc21f;
    let q = Pose::stand(p.p, 0.45 + 0.12 * (t * 2.5).sin(), V(1., 0.).rot(t * 1.5)).grow(1.15);
    // The bow, as a ring of short bars.
    for i in 0..10 {
        let a = i as f32 * TAU / 10.;
        let bar = q.of(Pose::at(0., 0., 1.55).roll(a));
        slab(m, &bar, [0., 0.42, 0.], [0.3, 0.24, 0.36], GILT);
    }
    slab(m, &q, [0., 0., 0.6], [0.28, 0.26, 1.2], GILT);
    slab(m, &q, [0., 0., 1.06], [0.4, 0.44, 0.14], GILT);
    slab(m, &q, [0., 0.24, 0.12], [0.26, 0.42, 0.2], GILT);
    slab(m, &q, [0., 0.2, 0.42], [0.26, 0.34, 0.17], GILT);
    // The paw tag says whose cage it is.
    slab(m, &q, [0., 0.52, 1.], [0.08, 0.34, 0.42], RED);
    m.glow(|m| {
        let wave = (t * 0.7).fract();
        m.ring(p.p, 0.08, COLLECT, 0.1, 0xffe27a, 36);
        m.ring(p.p, 0.09, COLLECT * wave, 0.09 * (1. - wave), 0xffb038, 30);
        // A thin beam that can be seen over the roofs.
        m.drum(p.p, 3.2, 7., 0.05, 0xffe27a, 6);
    });
}
/// Two monkeys on the goat rocks, out of bananas soon.
fn monkeys(m: &mut Mesh, s: &State, t: f32) {
    let playing = s
        .coop
        .as_ref()
        .is_some_and(|c| matches!(c.phase, Phase::Wave | Phase::Objective));
    if !playing {
        return;
    }
    for side in [-1., 1.] {
        let at = V(18.5 * side, -20.4) * SCALE;
        let busy = s
            .shots
            .iter()
            .any(|b| b.kind == LOB && (b.p - at).len() < 1. && b.time > 36);
        let hop = (t * 5. + side).sin().abs() * 0.25;
        let q = &Pose::stand(at, roof_height(24) + 0.6 + hop, V(-0.3 * side, 1.).unit()).grow(1.3);
        const COAT: u32 = 0x6b4a34;
        pipe(
            m,
            q,
            &[
                [0., 0., 0., 0.3, 0.3],
                [0., 0., 0.4, 0.34, 0.3],
                [0., 0., 0.75, 0.2, 0.2],
            ],
            COAT,
        );
        pipe(
            m,
            q,
            &[
                [0.02, 0., 0.75, 0.24, 0.22],
                [0.02, 0., 0.98, 0.31, 0.29],
                [0.02, 0., 1.2, 0.2, 0.2],
            ],
            COAT,
        );
        slab(m, q, [0.28, 0., 0.92], [0.12, 0.38, 0.32], TAN);
        for y in [-1., 1.] {
            slab(m, q, [0.03, y * 0.34, 1.], [0.1, 0.2, 0.22], TAN);
            slab(m, q, [0.35, y * 0.1, 0.99], [0.03, 0.08, 0.09], BLACK);
            slab(m, q, [0.16, y * 0.2, 0.05], [0.45, 0.15, 0.15], COAT);
            let throw = if busy {
                2.8
            } else {
                1. + 0.4 * (t * 6. + y).sin()
            };
            let arm = q.of(Pose::at(0., y * 0.33, 0.66).pitch(-throw));
            slab(m, &arm, [0., 0., -0.3], [0.13, 0.13, 0.66], COAT);
        }
        beret(m, q, [0., 0., 1.16], 0.28, RED);
    }
}
fn banana(m: &mut Mesh, puffs: &mut Mesh, _: &Shot, at: V, h: f32, t: f32) {
    let q = Pose::stand(at, h + 0.3, V(1., 0.).rot(t * 2.)).pitch(t * 9.);
    pipe(
        m,
        &q,
        &[
            [-0.62, 0., 0.32, 0.05, 0.05],
            [-0.45, 0., 0.12, 0.16, 0.16],
            [0., 0., -0.05, 0.2, 0.2],
            [0.45, 0., 0.12, 0.16, 0.16],
            [0.66, 0., 0.36, 0.06, 0.06],
        ],
        0xffe135,
    );
    slab(m, &q, [0.68, 0., 0.42], [0.1, 0.1, 0.14], DARK_FUR);
    particle(puffs, at, h + 0.3, 0.4, 0.3, SPARK);
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let d = (b.end - b.p).unit();
    match b.style {
        CLAWS => {
            if u < 1. {
                // Ghosts of the claws show which part is about to be scratched.
                m.glow(|m| {
                    for i in -1..=1 {
                        let side = V(-d.1, d.0) * (i as f32 * 1.1);
                        let half = d * (1.8 * u);
                        m.line(
                            b.end + side - half,
                            b.end + side + half,
                            0.12,
                            0.12,
                            0xff7a3a,
                        );
                    }
                });
            } else {
                let fade = 2. - u;
                m.glow(|m| {
                    for i in 0..4 {
                        // Four curved scratches across the circle.
                        let r = 2. + i as f32 * 0.95;
                        for j in 0..8 {
                            let a = |j: i32| b.p + d.rot(0.85 - j as f32 * 0.21) * r * 1.25;
                            let wide = 0.36 * fade * (1. - (j as f32 - 3.5).abs() / 5.);
                            m.line(a(j), a(j + 1), 0.5 + 0.15 * i as f32, wide, 0xfff2c8);
                        }
                    }
                });
                for i in 0..6 {
                    let q = b.end + V(b.size * 0.7, 0.).rot(i as f32);
                    puff(puffs, q, 0.4, 1., 0.5 * fade);
                }
            }
        }
        PEANUT => {
            // Free peanuts for everybody.
            let h = 13. * (1. - u.min(1.).powi(2));
            let q = Pose::stand(b.end, h + 0.75, V(1., 0.).rot(b.end.0 + t * 2.))
                .pitch(if u < 1. { t * 5. } else { 0.25 })
                .grow(if u < 1. { 1.25 } else { 1.25 * (2. - u).sqrt() });
            pipe(
                m,
                &q,
                &[
                    [-0.95, 0., 0., 0.2, 0.2],
                    [-0.7, 0., 0., 0.5, 0.5],
                    [-0.35, 0., 0., 0.55, 0.55],
                    [0., 0., 0., 0.36, 0.36],
                    [0.4, 0., 0., 0.52, 0.52],
                    [0.75, 0., 0., 0.46, 0.46],
                    [0.98, 0., 0., 0.18, 0.18],
                ],
                0xd9a55a,
            );
            for (x, r) in [(-0.62, 0.54), (-0.3, 0.55), (0.3, 0.51), (0.62, 0.52)] {
                let edge = [[x - 0.05, 0., 0., r, r], [x + 0.05, 0., 0., r, r]];
                pipe(m, &q, &edge, 0xa9702c);
            }
            if u >= 1. {
                let fade = 2. - u;
                m.ring(
                    b.end,
                    0.2,
                    b.size * (1.4 - 0.5 * fade),
                    0.3 * fade,
                    0xffcf70,
                    32,
                );
                puff(puffs, b.end, 0.6, b.size, 0.7 * fade);
            }
        }
        CRASH => {
            if u < 1. {
                // A big paw print marks the landing.
                let k = 0xff5a30;
                m.glow(|m| {
                    let q = b.end;
                    m.ring(q - d * 0.5, 0.12, 1.25 * u, 0.3, k, 20);
                    for i in -1..=2 {
                        let toe = q + d.rot((i as f32 - 0.5) * 0.5) * 2.5;
                        m.ring(toe, 0.12, 0.45 * u, 0.22, k, 12);
                    }
                });
            } else {
                let fade = 2. - u;
                for i in 0..14 {
                    let a = V(1., 0.).rot(i as f32 * TAU / 14.);
                    let q = b.end + a * (b.size * (1.3 - 0.5 * fade));
                    puff(puffs, q, 0.6, 1.5, 0.8 * fade);
                    // Paving stones jump.
                    let stone =
                        Pose::stand(q, 4. * fade * (1. - fade) * 1.5 + 0.1, a).pitch(t * 6.);
                    slab(m, &stone, [0., 0., 0.], [0.5, 0.4, 0.3], 0xcbb48a);
                }
            }
        }
        _ => {}
    }
}
