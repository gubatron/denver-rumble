// People of the street: zombies at the Capitol, and Colfax after midnight.
use super::*;
use std::f32::consts::PI;

const INK: u32 = 0x17151c;
/// Colors of one person.
#[derive(Clone, Copy)]
pub(super) struct Folk {
    pub skin: u32,
    pub hair: u32,
    pub top: u32,
    pub legs: u32,
    pub shoes: u32,
}
/// How a body is held: bend at the waist, tilt of the head, then turn and tip of each arm,
/// left first. An arm tipped by 1.5 hangs down.
#[derive(Clone, Copy)]
pub(super) struct Stance {
    pub bend: f32,
    pub nod: f32,
    pub arms: [(f32, f32); 2],
    /// -1 to 1: where the legs are in their stride.
    pub step: f32,
}
/// How far along a fallen enemy is, from 0 to 1.
pub(super) fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    1. - p.dead.min(RESPAWN) as f32 / RESPAWN as f32
}
pub(super) struct Joints {
    pub torso: Pose,
    pub head: Pose,
    pub hands: [Pose; 2],
}
/// A body 1.9 high. Clothes and props go on the joints it returns.
pub(super) fn body(m: &mut Mesh, root: &Pose, f: Folk, s: Stance, white: bool) -> Joints {
    dressed(m, root, f, s, white, false)
}
fn dressed(m: &mut Mesh, root: &Pose, f: Folk, s: Stance, white: bool, crowd: bool) -> Joints {
    let cheap = |m: &mut Mesh, p: &Pose, at, size, k| cast(m, p, Model::WALKER, at, size, k);
    let tailor: fn(&mut Mesh, &Pose, Pt, Pt, u32) = if crowd { cheap } else { tailor };
    let oval: fn(&mut Mesh, &Pose, Pt, Pt, u32) = if crowd { cheap } else { oval };
    let paint = |k: u32| if white { 0xffffff } else { k };
    for side in [-1., 1.] {
        let hip = root.of(Pose::at(0., side * 0.13, 0.92).pitch(-0.6 * s.step * side));
        tailor(m, &hip, [0., 0., -0.2], [0.24, 0.25, 0.50], paint(f.legs));
        let knee = hip.of(Pose::at(0., 0., -0.42).pitch(0.25 + 0.3 * (s.step * side).max(0.)));
        tailor(m, &knee, [0., 0., -0.18], [0.20, 0.21, 0.46], paint(f.legs));
        let shoe = [0.07, 0., -0.42];
        oval(m, &knee, shoe, [0.34, 0.18, 0.13], paint(f.shoes));
    }
    let torso = root.of(Pose::at(0., 0., 0.9).pitch(s.bend));
    tailor(m, &torso, [0., 0., 0.03], [0.27, 0.42, 0.2], paint(f.legs));
    tailor(m, &torso, [0., 0., 0.24], [0.32, 0.53, 0.36], paint(f.top));
    tailor(m, &torso, [0., 0., 0.5], [0.35, 0.63, 0.36], paint(f.top));
    tailor(m, &torso, [0., 0., 0.67], [0.15, 0.17, 0.12], paint(f.skin));
    let head = torso.of(Pose::at(0.03, 0., 0.7).pitch(s.nod));
    oval(
        m,
        &head,
        [0.02, 0., 0.18],
        [0.31, 0.29, 0.34],
        paint(f.skin),
    );
    oval(
        m,
        &head,
        [0.19, 0., 0.15],
        [0.07, 0.07, 0.09],
        paint(f.skin),
    );
    let hands = [1., -1.].map(|side: f32| {
        let (turn, tip) = s.arms[usize::from(side < 0.)];
        let up = torso.of(Pose::at(0., side * 0.33, 0.58).yaw(turn * side).pitch(tip));
        tailor(
            m,
            &up.of(Pose::at(0.17, 0., 0.).pitch(-1.57)),
            [0.; 3],
            [0.19, 0.20, 0.44],
            paint(f.top),
        );
        let low = up.of(Pose::at(0.36, 0., 0.).pitch(-0.22));
        tailor(
            m,
            &low.of(Pose::at(0.15, 0., 0.).pitch(-1.57)),
            [0.; 3],
            [0.16, 0.16, 0.38],
            paint(f.top),
        );
        oval(m, &low, [0.38, 0., 0.], [0.16, 0.12, 0.08], paint(f.skin));
        low.of(Pose::at(0.4, 0., 0.))
    });
    Joints { torso, head, hands }
}
/// Where someone stands, or how they go down.
fn ground(p: &Player, sway: f32) -> Pose {
    let root = Pose::stand(p.p, p.height, p.dir).roll(sway);
    let gone = fallen(p);
    if gone > 0. {
        return root.of(Pose::at(0., 0., 0.14 * gone).pitch(-(gone * 4.).min(1.5)));
    }
    root
}
fn stride(p: &Player, t: f32, rate: f32) -> f32 {
    if p.moving && p.dead == 0 {
        (t * rate).sin()
    } else {
        0.
    }
}
/// Undead, unhoused and unimpressed. `kind` is the place in the stage's `breeds`:
/// tent, blanket, shopping cart, or cardboard sign.
pub(super) fn zombie(m: &mut Mesh, p: &Player, act: &Act, kind: usize) {
    let id = p.id as usize;
    let t = act.t + p.id as f32 * 0.83;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let step = stride(p, t, 6.5);
    let root = ground(p, 0.13 * (t * 3.2).sin());
    let f = Folk {
        skin: [0x86a86c, 0x9ab07e, 0x7c9a84][id % 3],
        hair: [0x3a3128, 0x6e675c, 0x54402c][id / 3 % 3],
        top: [0x5c6644, 0x6a5240, 0x4a5058, 0x7a5a34][id / 2 % 4],
        legs: [0x474a44, 0x3c4654, 0x5a4c3c][id / 5 % 3],
        shoes: 0x2c2622,
    };
    let reach = 0.12 * (t * 4.).sin();
    let pushing = kind == 2;
    let arms = if pushing {
        [(-0.1, 0.42), (-0.1, 0.42)]
    } else {
        [(0.05, -0.5 + reach), (-0.12, -0.28 - reach)]
    };
    let s = Stance {
        bend: 0.24,
        nod: -0.1 + 0.12 * (t * 2.3).sin(),
        arms,
        step,
    };
    use comrade::slab;
    let j = dressed(m, &root, f, s, white, true);
    // Torn hem and a hole at the ribs.
    for i in 0..4 {
        let y = -0.17 + 0.115 * i as f32;
        let long = 0.12 + 0.07 * (i as f32 * 2.1 + id as f32).sin();
        slab(
            m,
            &j.torso,
            [0.13, y, 0.06],
            [0.05, 0.1, long],
            paint(f.top),
        );
    }
    slab(
        m,
        &j.torso,
        [0.158, 0.1, 0.42],
        [0.02, 0.14, 0.12],
        paint(f.skin),
    );
    // Eyes that have seen the budget.
    m.glow(|m| {
        for y in [-0.075, 0.075] {
            slab(m, &j.head, [0.18, y, 0.23], [0.03, 0.075, 0.06], 0xf4ff6a);
        }
    });
    let jaw = 0.03 + 0.04 * (t * 5.).sin().max(0.);
    slab(m, &j.head, [0.175, 0., 0.06], [0.03, 0.17, 0.05 + jaw], INK);
    slab(
        m,
        &j.head,
        [0.18, 0.03, 0.075],
        [0.04, 0.05, 0.03],
        0xe8e2c0,
    );
    // Beard and a hat.
    if id % 2 == 0 {
        slab(
            m,
            &j.head,
            [0.12, 0., -0.03],
            [0.18, 0.27, 0.12],
            paint(f.hair),
        );
    }
    let hat = [0x8c3434, 0x2e5c74, 0xb08a34, 0x3c3c40][id % 4];
    slab(
        m,
        &j.head,
        [-0.01, 0., 0.36],
        [0.35, 0.34, 0.13],
        paint(hat),
    );
    slab(
        m,
        &j.head,
        [-0.03, 0., 0.45],
        [0.25, 0.24, 0.08],
        paint(hat),
    );
    slab(
        m,
        &j.head,
        [-0.14, 0., 0.14],
        [0.1, 0.32, 0.32],
        paint(f.hair),
    );
    match kind {
        // He never left his tent. It just came along.
        0 => {
            let k = [0xe0782c, 0x3478b4, 0x54963c][id % 3];
            let tent = j.torso.of(Pose::at(-0.12, 0., 0.05).pitch(-0.12));
            for side in [-1., 1.] {
                let wall = tent.of(Pose::at(0., side * 0.31, 0.32).roll(side * 0.42));
                slab(m, &wall, [-0.08, 0., 0.05], [0.72, 0.05, 1.02], paint(k));
                slab(m, &wall, [0.28, 0., 0.05], [0.04, 0.08, 1.04], 0xece4d0);
            }
            slab(m, &tent, [-0.42, 0., 0.3], [0.05, 0.62, 0.7], paint(k));
            slab(m, &tent, [-0.08, 0., 0.86], [0.78, 0.09, 0.07], 0xece4d0);
        }
        1 => {
            // A checked blanket, dragging behind.
            for i in 0..5 {
                let z = 0.62 - 0.26 * i as f32;
                let back = -0.2 - 0.09 * i as f32 - 0.05 * (t * 3. - i as f32).sin();
                let k = [0xa83a34, 0xd8c8a4][i % 2];
                slab(m, &j.torso, [back, 0., z], [0.07, 0.74, 0.27], paint(k));
            }
            for y in [-0.3, 0.3] {
                slab(
                    m,
                    &j.torso,
                    [0., y, 0.6],
                    [0.46, 0.18, 0.12],
                    paint(0xa83a34),
                );
            }
        }
        2 => cart(m, &root.of(Pose::at(1.05, 0., 0.)), id, white),
        _ => {
            // Everybody has a sign.
            let sign = j.hands[1].of(Pose::at(0.05, 0., 0.).pitch(-0.3));
            slab(
                m,
                &sign,
                [0.02, 0., 0.32],
                [0.05, 0.62, 0.42],
                paint(0xb98a52),
            );
            for (z, w) in [(0.42, 0.44), (0.32, 0.5), (0.22, 0.32)] {
                slab(m, &sign, [0.05, 0., z], [0.02, w, 0.045], INK);
            }
        }
    }
}
/// A shopping cart with everything in it, `1.2` long, centered on `p`.
pub(super) fn cart(m: &mut Mesh, p: &Pose, id: usize, white: bool) {
    use comrade::slab;
    let paint = |k: u32| if white { 0xffffff } else { k };
    const WIRE: u32 = 0xa8b0b8;
    slab(m, p, [0., 0., 0.42], [0.95, 0.56, 0.05], paint(WIRE));
    for y in [-0.29, 0.29] {
        for z in [0.58, 0.74, 0.9] {
            slab(m, p, [0., y, z], [1., 0.03, 0.035], paint(WIRE));
        }
        for x in [-0.45, -0.15, 0.15, 0.45] {
            slab(m, p, [x, y, 0.66], [0.03, 0.03, 0.5], paint(WIRE));
        }
        for x in [-0.38, 0.38] {
            slab(m, p, [x, y, 0.09], [0.18, 0.06, 0.18], INK);
            slab(m, p, [x, y, 0.27], [0.04, 0.04, 0.3], paint(WIRE));
        }
    }
    for z in [0.58, 0.74, 0.9] {
        slab(m, p, [0.48, 0., z], [0.03, 0.56, 0.035], paint(WIRE));
    }
    slab(m, p, [-0.62, 0., 1.02], [0.07, 0.62, 0.07], paint(0xc8342c));
    let bags = [0x2a2c32, 0x3c74a8, 0xd8d2c0, 0x8a5a34, 0x50803c];
    for i in 0..5 {
        let v = i as f32;
        let at = [
            -0.3 + 0.16 * v,
            0.13 * (v * 2.4).sin(),
            0.72 + 0.17 * (v * 1.7).sin().abs(),
        ];
        let q = p.of(Pose::at(at[0], at[1], at[2]).yaw(v).roll(0.3 * v.sin()));
        slab(
            m,
            &q,
            [0.; 3],
            [0.36, 0.34, 0.36],
            paint(bags[(i + id) % 5]),
        );
    }
}
/// Folded in half and still walking. Colfax calls it yoga.
pub(super) fn folder(m: &mut Mesh, p: &Player, act: &Act, upright: bool) {
    let id = p.id as usize;
    let t = act.t + p.id as f32 * 0.77;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let f = Folk {
        skin: [0xb8b09c, 0xa8a890, 0xc0a890][id % 3],
        hair: [0x3c3026, 0x8a7a54, 0x6a4030][id / 3 % 3],
        top: [0x4c5470, 0x6c6c70, 0x3f6048, 0x7c4440][id / 2 % 4],
        legs: [0x54585c, 0x3a4048][id % 2],
        shoes: [0xd8d4c8, 0x9c3c3c][id % 2],
    };
    let droop = 0.08 * (t * 1.4).sin();
    let s = if upright {
        Stance {
            bend: 0.42 + droop,
            nod: 0.55,
            arms: [(0.05, 0.9 + droop), (0.05, 0.15 - droop)],
            step: stride(p, t, 5.),
        }
    } else {
        Stance {
            bend: 1.5 + droop,
            nod: 0.5,
            // Knuckles just off the pavement.
            arms: [(0., 0.1 + droop), (0., -0.12 - droop)],
            step: stride(p, t, 4.) * 0.7,
        }
    };
    let j = body(m, &ground(p, 0.07 * (t * 1.9).sin()), f, s, white);
    // Hood up, eyes shut to a line.
    slab(
        m,
        &j.head,
        [-0.05, 0., 0.24],
        [0.33, 0.37, 0.4],
        paint(f.top),
    );
    slab(
        m,
        &j.torso,
        [-0.17, 0., 0.56],
        [0.14, 0.36, 0.26],
        paint(f.top),
    );
    for y in [-0.075, 0.075] {
        slab(m, &j.head, [0.18, y, 0.2], [0.02, 0.09, 0.025], INK);
        slab(m, &j.head, [0.178, y, 0.165], [0.02, 0.1, 0.03], 0x8a6a80);
    }
    slab(m, &j.head, [0.18, 0., 0.05], [0.02, 0.1, 0.05], INK);
    slab(
        m,
        &j.head,
        [0.1, 0.12, 0.34],
        [0.14, 0.12, 0.08],
        paint(f.hair),
    );
    // One shoelace has been undone since spring, and the backpack is open.
    slab(
        m,
        &j.torso,
        [-0.26, 0., 0.32],
        [0.2, 0.36, 0.44],
        paint(0x8a6a30),
    );
    slab(
        m,
        &j.torso,
        [-0.37, 0., 0.24],
        [0.06, 0.26, 0.2],
        paint(0x6a4c22),
    );
    // Stars go round his head. He is fine.
    if p.dead == 0 {
        m.glow(|m| {
            for i in 0..3 {
                let v = V(0.34, 0.).rot(t * 2.2 + i as f32 * 2. * PI / 3.);
                let at = [j.head.o[0] + v.0, j.head.o[1] + 0.5, j.head.o[2] + v.1];
                m.bx(at, [0.07; 3], [0x9cff6a, 0xff8ae0, 0x6ae0ff][i]);
            }
        });
    }
}
/// A working woman in a big coat and bigger boots, with a brick in her handbag.
pub(super) fn lady(m: &mut Mesh, p: &Player, act: &Act) {
    let id = p.id as usize;
    let t = act.t + p.id as f32 * 0.71;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let coat = [0xd8a04c, 0xe83c8c, 0xb02838, 0x7c48b8, 0xeee6da][id % 5];
    let hair = [0xf0d070, 0xc8402c, 0x2a1c1c, 0xff7ac0, 0x6a3c24][id / 2 % 5];
    let f = Folk {
        skin: [0xd8a07c, 0x8a5a40, 0xf0c4a0, 0x6b4634][id % 4],
        hair,
        top: coat,
        legs: [0x2c2632, 0x3c2434][id % 2],
        shoes: [0xb01c2c, 0x18161c, 0xe8e0e8][id % 3],
    };
    let step = stride(p, t, 9.);
    let swing = (t * 7.).sin();
    let s = Stance {
        bend: 0.05,
        nod: 0.,
        // Left hand on the hip, right one winding up.
        arms: [(0.75, 1.15), (0.35, -0.55 + 0.6 * swing)],
        step,
    };
    let root = ground(p, 0.07 * step).of(Pose::at(0., 0., 0.09));
    let j = body(m, &root, f, s, white);
    // Coat to the knees with a fur collar and cuffs.
    slab(
        m,
        &j.torso,
        [-0.02, 0., -0.12],
        [0.4, 0.56, 0.42],
        paint(coat),
    );
    slab(m, &j.torso, [-0.02, 0., 0.13], [0.35, 0.5, 0.1], INK);
    slab(m, &j.torso, [0.16, 0., 0.13], [0.04, 0.12, 0.12], 0xf0c040);
    let fur = if id % 5 == 4 { 0xb8a898 } else { 0xf6ead8 };
    slab(m, &j.torso, [0., 0., 0.66], [0.42, 0.58, 0.15], paint(fur));
    slab(
        m,
        &j.torso,
        [-0.02, 0., -0.34],
        [0.44, 0.6, 0.09],
        paint(fur),
    );
    for h in &j.hands {
        slab(m, h, [-0.12, 0., 0.], [0.13, 0.2, 0.2], paint(fur));
    }
    if id.is_multiple_of(5) {
        // Leopard, allegedly.
        for i in 0..10 {
            let (a, b) = ((i % 5) as f32, (i / 5) as f32);
            let z = -0.25 + 0.17 * a;
            let y = 0.1 * (a * 2.3 + b * 2.).sin();
            for x in [0.185, -0.225] {
                slab(
                    m,
                    &j.torso,
                    [x, y + 0.13 - 0.26 * b, z],
                    [0.02, 0.07, 0.06],
                    INK,
                );
            }
        }
    }
    // Hair with its own weather, lashes, lipstick and hoops.
    slab(
        m,
        &j.head,
        [-0.08, 0., 0.32],
        [0.42, 0.46, 0.28],
        paint(hair),
    );
    slab(
        m,
        &j.head,
        [-0.14, 0., 0.1],
        [0.26, 0.52, 0.42],
        paint(hair),
    );
    slab(
        m,
        &j.head,
        [-0.17, 0., -0.13],
        [0.18, 0.42, 0.2],
        paint(hair),
    );
    for y in [-0.075, 0.075] {
        slab(m, &j.head, [0.18, y, 0.235], [0.03, 0.1, 0.035], 0x4a8ad8);
        slab(m, &j.head, [0.18, y, 0.2], [0.035, 0.075, 0.045], INK);
        slab(
            m,
            &j.head,
            [0.05, y * 2.5, 0.02],
            [0.03, 0.05, 0.12],
            0xffc830,
        );
    }
    slab(m, &j.head, [0.18, 0., 0.075], [0.03, 0.12, 0.05], 0xe01838);
    // The handbag hangs from the hand that swings it.
    let bag = j.hands[1].of(Pose::at(0.06, 0., 0.).pitch(0.7 * swing));
    slab(m, &bag, [0.1, 0., -0.12], [0.03, 0.2, 0.26], 0xf0c040);
    slab(m, &bag, [0.1, 0., -0.36], [0.17, 0.4, 0.3], paint(0xc81c50));
    slab(m, &bag, [0.19, 0., -0.32], [0.03, 0.09, 0.07], 0xf0c040);
}
