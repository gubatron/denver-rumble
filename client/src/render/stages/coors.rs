use super::union_station::{ball, fallen, tube};
use super::*;
use crate::render::denver::lettering;
use std::f32::consts::TAU;
pub(super) const SHOW: Show = Show {
    tint: |_| 0x20222a,
    helmet: |_| false,
    dress,
    figure,
    scene,
    blow,
    ..PLAIN
};
const RED: u32 = 0xe01428;
const BONE: u32 = 0xf3ead0;
const OLD: u32 = 0xcdb98c;
const BLACK: u32 = 0x15161b;
const WHITE: u32 = 0xf6f4ee;
const TROPHY: u32 = 0xffc21f;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => equalizer(m, puffs, p, act),
        Role::Minion(_) => trophy(m, p, act),
        Role::Target(_) => scoreboard(m, p, act),
        _ => return false,
    }
    true
}
/// A triceratops that has been dead for 66 million years and is still certain it is right.
fn equalizer(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let c = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let (bone, old) = (c(BONE), c(OLD));
    let (charging, dizzy) = (
        p.sprinting && p.dead == 0,
        p.exhausted && p.load == 0 && p.dead == 0,
    );
    // It paws the ground before a charge, and rears up before a stomp.
    let wind = p.load as f32;
    let pawing = p.load > 0 && !rearing(p);
    let rear = if rearing(p) {
        (1. - (wind - 10.).abs() / 16.).clamp(0., 1.)
    } else {
        0.
    };
    let down = fallen(p, 0.8);
    // The bones fall in a heap.
    let mut root = Pose::stand(p.p, 0., p.dir);
    let squash = 1. - down * 0.86;
    root.z = root.z.map(|v| v * squash);
    root.x = root.x.map(|v| v * (1. + down * 0.25));
    root.y = root.y.map(|v| v * (1. + down * 0.6));
    let base = root;
    let gait = t * if charging { 26. } else { 9. };
    let going = p.moving || charging;
    let bob = if going {
        gait.sin().abs() * 0.12
    } else {
        0.03 * (t * 2.).sin()
    };
    // Turn about the hips.
    let hips = Pose::at(-1.5, 0., 2.35 + bob);
    let trunk = root.of(hips.pitch(-rear * 0.85 + if pawing { 0.1 } else { 0. }));
    let b = &trunk;
    // Backbone from the tail to the neck, with a spike on every other bone.
    let back = |u: f32| -> Pt {
        let x = -3.3 + u * 6.6;
        let sway = if u < 0.45 {
            (0.45 - u) * 1.6 * (t * 3.).sin()
        } else {
            0.
        };
        [x, sway, 0.45 - (u - 0.55).powi(2) * 3.4]
    };
    for i in 0..15 {
        let u = i as f32 / 14.;
        let at = back(u);
        let size = 0.17 + 0.13 * (u * 3.).min(1.);
        slab(
            m,
            b,
            at,
            [0.3, size * 1.9, size * 1.6],
            if i % 2 == 0 { bone } else { old },
        );
        let top = [at[0] - 0.12, at[1], at[2] + size + 0.32 * (u * 2.).min(1.)];
        tube(m, b, at, top, 0.11, 0.04, bone, 4);
    }
    // Ribs behind the shirt.
    for i in 0..4 {
        let x = -0.35 + i as f32 * 0.36;
        for s in [-1., 1.] {
            let wide = 0.85 + i as f32 * 0.07;
            tube(m, b, [x, 0., 0.35], [x, s * wide, 0.], 0.1, 0.1, bone, 5);
            tube(
                m,
                b,
                [x, s * wide, 0.],
                [x + 0.1, s * wide * 0.9, -0.75],
                0.1,
                0.09,
                bone,
                5,
            );
            tube(
                m,
                b,
                [x + 0.1, s * wide * 0.9, -0.75],
                [x + 0.15, 0.1 * s, -1.15],
                0.09,
                0.07,
                bone,
                5,
            );
        }
    }
    ball(m, b, [-0.75, 0., 0.15], [0.55, 0.72, 0.5], old);
    // The official's shirt, two sizes too small.
    for i in 0..7 {
        let x = 1.02 + i as f32 * 0.24;
        let r = 1.13 - (i as f32 - 2.5).powi(2) * 0.018;
        let k = if i % 2 == 0 { BLACK } else { WHITE };
        tube(m, b, [x, 0., -0.35], [x + 0.24, 0., -0.35], r, r, c(k), 14);
    }
    // Legs like pillars. The front pair paws and rears.
    for (front, s, n) in [
        (true, -1., 0.),
        (true, 1., 2.),
        (false, -1., 2.),
        (false, 1., 0.),
    ] {
        let swing = if going {
            (gait * 0.5 + n * TAU / 4.).sin() * 0.55
        } else {
            0.
        };
        let lift = if going {
            (gait * 0.5 + n * TAU / 4.).cos().max(0.) * 0.4
        } else {
            0.
        };
        let scrape = if front && s > 0. && pawing {
            (t * 14.).sin() * 0.6
        } else {
            0.
        };
        let (from, foot) = if front {
            let up = rear * 2.5;
            (
                b.point([2.1, s * 0.95, -0.35]),
                base.point([
                    0.75 + swing + scrape + rear * 0.8,
                    s * 1.15,
                    0.2 + lift + up,
                ]),
            )
        } else {
            (
                b.point([-0.7, s * 0.7, 0.05]),
                base.point([-2.1 + swing, s * 0.95, 0.2 + lift]),
            )
        };
        // Drawn in the world, because the two ends hang on different parts.
        let w = &Pose::HOME;
        let knee: Pt = std::array::from_fn(|i| {
            (from[i] + foot[i]) * 0.5 + base.x[i] * if front { -0.28 } else { 0.35 }
        });
        if front {
            // A short sleeve.
            let cuff: Pt = std::array::from_fn(|i| from[i] + (knee[i] - from[i]) * 0.6);
            tube(m, w, from, cuff, 0.42, 0.46, c(WHITE), 8);
            let end: Pt = std::array::from_fn(|i| from[i] + (knee[i] - from[i]) * 0.75);
            tube(m, w, cuff, end, 0.47, 0.47, c(BLACK), 8);
        }
        tube(m, w, from, knee, 0.24, 0.17, bone, 7);
        ball(m, w, knee, [0.26; 3], old);
        tube(m, w, knee, foot, 0.17, 0.22, bone, 7);
        ball(m, w, foot, [0.34, 0.2, 0.34], old);
        for toe in [-0.22, 0., 0.22] {
            let foot = Pose { o: foot, ..base };
            tube(
                m,
                &foot,
                [0.15, toe, 0.],
                [0.5, toe * 1.4, -0.12],
                0.11,
                0.05,
                bone,
                4,
            );
        }
    }
    // The head: low for a charge, wobbling when dizzy.
    let (nod, turn) = if dizzy {
        (0.35 + 0.15 * (t * 5.).sin(), 0.45 * (t * 3.3).sin())
    } else if charging {
        (0.5, 0.)
    } else if pawing {
        (0.4 + 0.08 * (t * 14.).sin(), 0.)
    } else {
        (0.06 * (t * 2.).sin() + rear * 0.3, 0.12 * (t * 1.3).sin())
    };
    let head = b.of(Pose::at(3.0, 0., 0.2).yaw(turn).pitch(nod).grow(1.12));
    let h = &head;
    skull(m, h, &c);
    if !dizzy && p.dead == 0 {
        m.glow(|m| {
            for s in [-1., 1.] {
                ball(m, h, [0.78, s * 0.47, 0.22], [0.15, 0.1, 0.15], 0xff2b1d);
            }
        });
    }
    if dizzy {
        // Stars and baseballs circle over it. This is the time to shoot.
        let over = h.point([0.4, 0., 0.]);
        for i in 0..6 {
            let v = V(1.9, 0.).rot(t * 4. + i as f32 * TAU / 6.);
            let spot = Pose {
                o: [
                    over[0] + v.0,
                    4.7 + 0.12 * (t * 6. + i as f32).sin(),
                    over[2] + v.1,
                ],
                ..Pose::stand(p.p, 0., V(1., 0.).rot(t * 5.))
            };
            if i % 2 == 0 {
                m.glow(|m| {
                    slab(m, &spot, [0.; 3], [0.7, 0.2, 0.2], TROPHY);
                    slab(m, &spot, [0.; 3], [0.2, 0.2, 0.7], TROPHY);
                    slab(m, &spot, [0.; 3], [0.2, 0.7, 0.2], TROPHY);
                });
            } else {
                baseball(m, &spot, 0.34);
            }
        }
    }
    if charging || pawing || down > 0. {
        for i in 0..9 {
            let u = (t * 2.6 + i as f32 * 0.37).fract();
            let side = V(-p.dir.1, p.dir.0) * ((i as f32 * 1.9).sin() * 1.3);
            let far = if charging { 4. } else { 2. };
            particle(
                puffs,
                p.p - p.dir * (u * far) + side,
                0.3 + u * 0.7,
                0.5 + u * 0.6,
                0.8 * (1. - u),
                0.,
            );
        }
    }
}
/// `load` counts down to a charge or to a stomp. Before a stomp it is `exhausted` as well.
fn rearing(p: &Player) -> bool {
    p.exhausted && p.load > 0
}
/// Three horns, a beak, and a shield with the only sign it knows.
fn skull(m: &mut Mesh, h: &Pose, c: &dyn Fn(u32) -> u32) {
    let (bone, old) = (c(BONE), c(OLD));
    ball(m, h, [0.35, 0., 0.05], [0.75, 0.6, 0.55], bone);
    tube(m, h, [0.6, 0., 0.], [1.55, 0., -0.22], 0.5, 0.3, bone, 8);
    // The beak hooks down.
    tube(m, h, [1.5, 0., -0.18], [1.95, 0., -0.55], 0.3, 0.06, old, 7);
    // Lower jaw with teeth.
    oval(m, h, [0.95, 0., -0.55], [1.39, 0.62, 0.248], old);
    for i in 0..4 {
        for s in [-1., 1.] {
            slab(
                m,
                h,
                [0.6 + i as f32 * 0.22, s * 0.25, -0.42],
                [0.1, 0.08, 0.16],
                c(WHITE),
            );
        }
    }
    for s in [-1., 1.] {
        ball(m, h, [0.72, s * 0.42, 0.2], [0.25, 0.15, 0.25], c(BLACK));
        let brow = h.of(Pose::at(0.75, 0.442 * s, 0.375).pitch(0.218));
        oval(m, &brow, [0.; 3], [0.76, 0.319, 0.198], old);
        oval(
            m,
            h,
            [0.764, s * 0.552, 0.201],
            [0.124, 0.08, 0.187],
            c(0xdc481d),
        );
        oval(
            m,
            h,
            [0.786, s * 0.589, 0.21],
            [0.047, 0.022, 0.154],
            c(BLACK),
        );
        oval(
            m,
            h,
            [1.42, s * 0.26, -0.154],
            [0.299, 0.107, 0.165],
            c(0x422d23),
        );
        let jaw = h.of(Pose::at(0.47, s * 0.443, -0.256).yaw(s * 1.2));
        strap(m, &jaw.grow(0.784), 0x4b291a, bone == 0xffffff);
        // Long brow horns, curving forward.
        tube(
            m,
            h,
            [0.55, s * 0.4, 0.42],
            [1.05, s * 0.62, 1.25],
            0.22,
            0.17,
            bone,
            7,
        );
        tube(
            m,
            h,
            [1.05, s * 0.62, 1.25],
            [2.05, s * 0.7, 1.75],
            0.17,
            0.02,
            c(WHITE),
            7,
        );
    }
    tube(
        m,
        h,
        [1.35, 0., 0.05],
        [1.65, 0., 0.65],
        0.17,
        0.02,
        c(WHITE),
        6,
    );
    // The shield, tipped back so that it shows from above.
    let shield = h.of(Pose::at(-0.15, 0., 0.75).pitch(-0.55));
    let f = &shield;
    for i in 0..17 {
        let rim = f.of(Pose::at(0., 0., 0.25).roll(i as f32 * std::f32::consts::TAU / 17.));
        oval(m, &rim, [0., 0., 1.506], [0.339, 0.319, 0.355], old);
        cast(
            m,
            &rim,
            Model::BILLET,
            [0.149, 0., 1.512],
            [0.133; 3],
            c(0xb58549),
        );
    }
    tube(m, f, [-0.12, 0., 0.25], [0.1, 0., 0.25], 1.62, 1.5, old, 18);
    tube(
        m,
        f,
        [-0.16, 0., 0.25],
        [0.15, 0., 0.25],
        1.28,
        1.28,
        bone,
        18,
    );
    for i in 0..11 {
        let (s, k) = ((i as f32 - 5.) * 0.42).sin_cos();
        let rim = |r: f32| [0., s * r, 0.25 + k * r];
        tube(m, f, rim(1.5), rim(1.95), 0.22, 0.03, bone, 5);
    }
    for x in [0.19, -0.2] {
        for z in [0.62, 0.02] {
            slab(m, f, [x, 0., z], [0.08, 1.5, 0.34], c(RED));
        }
    }
    // An official's cap, worn over one horn.
    let cap = h.of(Pose::at(0.42, 0., 0.55).pitch(-0.1));
    tube(
        m,
        &cap,
        [0., 0., 0.],
        [-0.05, 0., 0.3],
        0.44,
        0.36,
        c(BLACK),
        10,
    );
    slab(m, &cap, [0.45, 0., 0.05], [0.5, 0.66, 0.07], c(BLACK));
}
/// Second place, third place and last place, all at once.
fn trophy(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.7;
    let c = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let down = fallen(p, 0.35);
    let step = if p.moving { (t * 12.).sin() } else { 0. };
    let root = Pose::stand(p.p, p.height + step.abs() * 0.1, p.dir)
        .roll(step * 0.12)
        .pitch(-down * 1.5);
    let r = &root;
    let gold = c([TROPHY, 0xb87036, 0xd59b47][p.id as usize % 3]);
    for i in 0..10 {
        let flute = r
            .yaw(i as f32 * std::f32::consts::TAU / 10.)
            .of(Pose::at(0.478, 0., 1.51).pitch(0.121));
        tailor(m, &flute, [0.; 3], [0.072, 0.092, 0.383], c(0xb57424));
    }
    for s in [-1., 1.] {
        tube(
            m,
            r,
            [0., s * 0.18, 0.5],
            [s * step * 0.28, s * 0.2, 0.1],
            0.08,
            0.08,
            gold,
            5,
        );
        slab(
            m,
            r,
            [s * step * 0.28 + 0.08, s * 0.2, 0.07],
            [0.36, 0.2, 0.14],
            c(0xb3202a),
        );
    }
    slab(m, r, [0., 0., 0.62], [0.62, 0.72, 0.28], c(0x3a2418));
    for x in [0.32, -0.32] {
        slab(m, r, [x, 0., 0.62], [0.02, 0.5, 0.16], gold);
    }
    tube(m, r, [0., 0., 0.76], [0., 0., 0.95], 0.2, 0.1, gold, 8);
    tube(m, r, [0., 0., 0.95], [0., 0., 1.3], 0.12, 0.46, gold, 12);
    tube(m, r, [0., 0., 1.3], [0., 0., 1.72], 0.46, 0.52, gold, 12);
    tube(
        m,
        r,
        [0., 0., 1.72],
        [0., 0., 1.8],
        0.58,
        0.58,
        c(0xffe07a),
        12,
    );
    tube(
        m,
        r,
        [0., 0., 1.8],
        [0., 0., 1.81],
        0.44,
        0.44,
        c(0x7a4a10),
        12,
    );
    for s in [-1., 1.] {
        // The handles are its fists.
        let wave = 0.12 * (t * 9. + s).sin();
        tube(
            m,
            r,
            [0., s * 0.45, 1.6],
            [0.1, s * 0.86, 1.5 + wave],
            0.07,
            0.07,
            gold,
            5,
        );
        tube(
            m,
            r,
            [0.1, s * 0.86, 1.5 + wave],
            [0.3, s * 0.72, 1.15 + wave],
            0.07,
            0.09,
            gold,
            5,
        );
        ball(m, r, [0.3, s * 0.72, 1.12 + wave], [0.13; 3], gold);
        slab(m, r, [0.47, s * 0.17, 1.52], [0.06, 0.15, 0.18], 0xfffbe8);
        slab(m, r, [0.51, s * 0.15, 1.5], [0.04, 0.08, 0.1], BLACK);
        slab(m, r, [0.5, s * 0.17, 1.66], [0.06, 0.2, 0.05], c(0x7a4a10));
    }
    slab(m, r, [0.46, 0., 1.33], [0.06, 0.26, 0.07], c(0x7a4a10));
    // A rosette for taking part.
    for x in [0.36, -0.5] {
        slab(m, r, [x, 0., 1.05], [0.05, 0.3, 0.3], c(0x2f7dff));
        slab(m, r, [x * 1.05, 0., 1.05], [0.05, 0.16, 0.16], c(WHITE));
    }
}
/// Whatever happens on the field, it says the same.
fn scoreboard(m: &mut Mesh, p: &Player, act: &Act) {
    let f = V(-0.6, 0.8);
    let along = V(0.8, 0.6);
    let shell = if act.hurt > 0.3 { 0xffffff } else { 0x14503f };
    let q = p.p;
    for s in [-1.7, 1.7] {
        m.oriented(pt(q + along * s, 1.), [0.3, 2., 0.3], 0x5d666e, f);
        m.oriented(pt(q + along * s, 0.12), [0.9, 0.24, 0.9], 0x3a2f2a, f);
        m.oriented(pt(q + along * s, 4.6), [0.2, 0.7, 0.2], 0x5d666e, f);
        m.glow(|m| m.oriented(pt(q + along * s, 4.95), [0.4, 0.34, 0.8], 0xfff0c0, f));
    }
    m.oriented(pt(q, 3.), [0.5, 2.7, 4.9], shell, f);
    m.oriented(pt(q, 4.4), [0.7, 0.16, 5.1], 0xf3ead0, f);
    m.oriented(pt(q, 1.62), [0.7, 0.16, 5.1], 0xf3ead0, f);
    let blink = (act.t * 2.).fract() < 0.7;
    for (side, along) in [(f, along), (f * -1., along * -1.)] {
        let at = |x: f32, y: f32| pt(q + side * 0.3 + along * x, y);
        lettering(m, at(-1.35, 3.95), along, "HOME", 0.075, 0xfff0c8);
        lettering(m, at(1.35, 3.95), along, "AWAY", 0.075, 0xfff0c8);
        for x in [-1.4, 1.4] {
            m.oriented(at(x, 2.98), [0.04, 1.1, 1.1], 0x0a1512, side);
            lettering(
                m,
                pt(q + side * 0.36 + along * x, 2.98),
                along,
                "0",
                0.135,
                0xffc21f,
            );
        }
        m.glow(|m| {
            for y in [3.17, 2.78] {
                m.oriented(at(0., y), [0.06, 0.2, 0.95], 0xff2b3d, side);
            }
        });
        if blink {
            lettering(m, at(0., 2.04), along, "TIE GAME", 0.048, 0xff5a4a);
        }
    }
    m.glow(|m| m.ring(q, 0.09, 2.5, 0.09, 0xff2f55, 40));
}
/// The Crooked Umpire. Every call goes to whoever paid for it.
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    if !matches!(p.role, Role::Elite(_)) {
        return;
    }
    const SKIN: u32 = 0xe0a883;
    oval(
        k.m,
        &k.root.of(k.head),
        [0.02, 0., 0.14],
        [0.28, 0.3, 0.34],
        if k.hurt { 0xffffff } else { SKIN },
    );
    // Cap worn backwards under the mask, and the cage over a red face.
    k.head([-0.02, 0., 0.36], [0.4, 0.42, 0.15], BLACK);
    k.head([-0.26, 0., 0.3], [0.22, 0.32, 0.05], BLACK);
    k.head([0.17, 0., 0.14], [0.04, 0.26, 0.26], 0xd9402c);
    for y in [-0.17, -0.06, 0.06, 0.17] {
        k.head([0.25, y, 0.14], [0.05, 0.035, 0.44], 0xd9dde2);
    }
    for z in [-0.08, 0.06, 0.2, 0.34] {
        k.head([0.25, 0., z], [0.06, 0.42, 0.035], 0xd9dde2);
    }
    // A striped chest protector the size of a mattress, front and back.
    for x in [0.27, -0.27] {
        for i in 0..7 {
            let y = (i as f32 - 3.) * 0.115;
            let ink = if i % 2 == 0 { BLACK } else { WHITE };
            k.block(k.body, [x, y, 0.32], [0.16, 0.115, 0.72], ink);
        }
        // Dollar bills stick out of the pocket.
        k.block(k.body, [x * 1.35, 0.18, 0.4], [0.05, 0.2, 0.22], 0x59b84a);
        k.block(k.body, [x * 1.4, 0.18, 0.32], [0.06, 0.26, 0.14], RED);
    }
    for s in [-1., 1.] {
        k.block(k.body, [0., s * 0.42, 0.62], [0.36, 0.22, 0.16], RED);
    }
    // You are out. A huge red thumb says so.
    let jab = 0.14 * (k.t * 8.).sin();
    let fist = Pose::at(0.2, -0.62, 1.95 + jab);
    k.block(fist, [0., 0., -0.36], [0.17, 0.17, 0.5], 0x20222a);
    k.block(fist, [0., 0., 0.], [0.44, 0.44, 0.38], RED);
    for z in [-0.1, 0.03, 0.15] {
        k.block(fist, [0.22, 0.03, z], [0.08, 0.38, 0.035], 0x8c0c18);
    }
    k.block(fist, [-0.05, -0.08, 0.36], [0.17, 0.17, 0.42], RED);
}
/// White leather and red stitches.
fn baseball(m: &mut Mesh, p: &Pose, r: f32) {
    ball(m, p, [0.; 3], [r; 3], WHITE);
    for s in [-1., 1.] {
        for i in 0..8 {
            let (a, b) = (i as f32 * TAU / 8., (i + 1) as f32 * TAU / 8.);
            let at = |a: f32| {
                [
                    a.cos() * r * 0.8,
                    s * r * (0.5 + 0.16 * (a * 2.).cos()),
                    a.sin() * r * 0.8,
                ]
            };
            let out = |v: Pt| {
                let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                v.map(|x| x / l * r * 1.01)
            };
            tube(m, p, out(at(a)), out(at(b)), r * 0.07, r * 0.07, RED, 3);
        }
    }
}
/// The hole where they found it, right under the pitcher.
fn scene(m: &mut Mesh, _: &mut Mesh, s: &State, _: f32) {
    let q = V(0., -1. * SCALE);
    let awake = s
        .coop
        .as_ref()
        .is_some_and(|c| matches!(c.phase, Phase::Boss | Phase::Won));
    m.drum(q, 0.04, 0.02, 3., 0x5a3c28, 28);
    m.drum(q, 0.06, 0.02, 2.4, 0x35231a, 28);
    for i in 0..14 {
        let v = V(3.1 + 0.3 * (i as f32 * 2.7).sin(), 0.).rot(i as f32 * TAU / 14.);
        let size = 0.35 + 0.2 * (i as f32 * 1.9).sin().abs();
        m.oriented(
            pt(q + v, size * 0.3),
            [size * 1.6, size * 0.8, size * 1.2],
            0x7a5236,
            v.unit().rot(0.4),
        );
    }
    for a in [0.6, 2.2, 3.9, 5.4] {
        // Cones, because safety comes first.
        let at = q + V(4.1, 0.).rot(a);
        m.oriented(pt(at, 0.05), [0.5, 0.08, 0.5], 0xff7a1f, V(1., 0.));
        let up = Pose::stand(at, 0.05, V(1., 0.));
        tube(m, &up, [0.; 3], [0., 0., 0.45], 0.2, 0.12, 0xff7a1f, 8);
        tube(m, &up, [0., 0., 0.4], [0., 0., 0.55], 0.14, 0.09, WHITE, 8);
        tube(
            m,
            &up,
            [0., 0., 0.55],
            [0., 0., 0.8],
            0.09,
            0.03,
            0xff7a1f,
            8,
        );
    }
    if awake {
        return;
    }
    // Ribs and horns stick out until it wakes.
    let bed = Pose::stand(q, 0., V(0.8, 0.6));
    for i in 0..5 {
        let x = -1.3 + i as f32 * 0.45;
        for s in [-1., 1.] {
            tube(
                m,
                &bed,
                [x, s * 0.75, 0.],
                [x, s * 0.7, 0.55],
                0.09,
                0.08,
                BONE,
                5,
            );
            tube(
                m,
                &bed,
                [x, s * 0.7, 0.55],
                [x, s * 0.25, 0.85],
                0.08,
                0.04,
                BONE,
                5,
            );
        }
    }
    for s in [-1., 1.] {
        tube(
            m,
            &bed,
            [1.2, s * 0.45, 0.],
            [2., s * 0.6, 0.9],
            0.17,
            0.02,
            BONE,
            6,
        );
    }
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let (len, dir) = (lane.len(), lane.unit());
    let side = V(-dir.1, dir.0);
    match b.style {
        1 if u < 1. => m.glow(|m| {
            // Arrows race along the way it will run.
            let n = (len / 3.) as usize;
            for i in 0..n {
                let x = (i as f32 * 3. + t * 12.) % len;
                let tip = b.p + dir * x;
                for s in [-1., 1.] {
                    m.line(
                        tip + side * (s * 1.4) - dir * 1.3,
                        tip,
                        0.12,
                        0.34,
                        0xffcf30,
                    );
                }
            }
        }),
        2 => {
            // The shadow grows as the ball comes down.
            let grow = u.min(1.);
            let y = b.end_h;
            m.drum(b.end, y + 0.05, 0.01, 0.3 + 0.8 * grow, 0x2c1a14, 18);
            let r = b.size * 0.42;
            let h = if u < 1. {
                r + 22. * (1. - u)
            } else {
                r + 2.2 * ((u - 1.) * 3.14).sin()
            };
            let spin = Pose::stand(b.end, y + h, V(1., 0.).rot(t * 5.)).pitch(t * 7.);
            baseball(m, &spin, r);
            if u < 1. {
                for i in 1..4 {
                    particle(puffs, b.end, y + h + i as f32 * 0.8, r * 0.7, 0.3, 0.);
                }
            } else {
                for i in 0..10 {
                    let v = V(b.size * (u - 1.).sqrt(), 0.).rot(i as f32 * TAU / 10.);
                    particle(puffs, b.end + v, y + 0.4, 0.8, 0.8 * (2. - u), 0.);
                }
            }
        }
        3 => {
            // One stroke of an equals sign: painted first, then dropped out of the sky.
            let late = ((u - 0.55) / 0.45).clamp(0., 1.);
            let h = 9. * (1. - late * late);
            let sink = if u > 1. { (u - 1.).powi(2) * 0.6 } else { 0. };
            let mid = (b.p + b.end) * 0.5;
            m.oriented(
                pt(mid, 0.05),
                [len, 0.04, b.size * 1.9 * u.min(1.)],
                0x8c1420,
                dir,
            );
            if late > 0. {
                m.oriented(
                    pt(mid, h + 0.3 - sink),
                    [len, 0.6, b.size * 1.9],
                    0xb80f20,
                    dir,
                );
                for s in [-1., 1.] {
                    let edge = pt(mid + side * (s * b.size * 0.8), h + 0.62 - sink);
                    m.oriented(edge, [len - 0.4, 0.05, 0.16], WHITE, dir);
                }
            }
            if u >= 1. {
                for i in 0..14 {
                    let x = (i / 2) as f32 / 6. * len;
                    let s = if i % 2 == 0 { 1. } else { -1. };
                    let out = b.size + (u - 1.) * 1.5;
                    particle(
                        puffs,
                        b.p + dir * x + side * (s * out),
                        0.5,
                        0.9,
                        0.8 * (2. - u),
                        0.,
                    );
                }
            }
        }
        _ => {}
    }
}
