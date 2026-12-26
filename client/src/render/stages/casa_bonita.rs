use super::*;
use crate::render::comrade::fist;
pub(super) const SHOW: Show = Show {
    tint: |role| match role {
        Role::Elite(_) => 0x231f2b,
        _ => 0x604636,
    },
    helmet: |_| false,
    dress,
    figure,
    missile,
    blow,
    warn: 0xff3021,
    ..PLAIN
};
// The same numbers as in the script: `Player::slot` and `Shot::style`.
const HOP: u8 = 0;
const SQUIRT: u8 = 1;
const SHARE: u8 = 2;
const CLIFF: u8 = 3;
const DIVE: u8 = 4;
const SPLAT: u8 = 5;
const HONEY: u32 = 1;
const FLOP: u32 = 2;
const DYNAMITE: u32 = 3;

const CRUST: u32 = 0xa8692e;
const DOUGH: u32 = 0xe3a956;
const PUFF: u32 = 0xf6d38c;
const SYRUP: u32 = 0xe26a06;
const RED: u32 = 0xc8141f;
const STAR: u32 = 0xffce36;
const TAU: f32 = std::f32::consts::TAU;

/// The same pose, stretched along its own axes.
fn stretched(p: Pose, by: Pt) -> Pose {
    Pose {
        x: p.x.map(|v| v * by[0]),
        y: p.y.map(|v| v * by[1]),
        z: p.z.map(|v| v * by[2]),
        ..p
    }
}
/// A round lump at `at`, `r` in each direction.
fn ball(m: &mut Mesh, p: &Pose, at: Pt, r: Pt, k: u32) {
    oval(m, p, at, r.map(|x| 2. * x), k);
}
/// A tube of dough from `a` to `b`.
fn limb(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, r: f32, k: u32) {
    for n in 0..6 {
        let u = n as f32 / 5.;
        let at = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u);
        ball(m, p, at, [r; 3], k);
    }
}
/// A point on a puffed-up pillow. `u` and `v` run from -1 to 1 across it.
fn puffed(size: Pt, u: f32, v: f32) -> Pt {
    let (a, b) = (1. - u * u, 1. - v * v);
    [
        size[0] * (a * b).max(0.).powf(0.42),
        // The seams pull in, which leaves four pointed corners.
        size[1] * u * (1. - 0.17 * b),
        size[2] * v * (1. - 0.17 * a),
    ]
}
/// Fried dough: dark at the seams, golden on the bulge, with a few blisters.
fn pillow(m: &mut Mesh, p: &Pose, size: Pt, n: usize, paint: &dyn Fn(u32) -> u32) {
    let at = |i: usize| -1. + 2. * i as f32 / n as f32;
    for side in [-1., 1.] {
        for i in 0..n {
            for j in 0..n {
                let corner = |i, j| {
                    let mut q = puffed(size, at(i), at(j));
                    q[0] *= side;
                    p.point(q)
                };
                let rim = i.min(j).min(n - 1 - i).min(n - 1 - j);
                let blister = (i * 7 + j * 13 + i * j * 3) % 11 == 0;
                let k = match rim {
                    0 => CRUST,
                    1 => DOUGH,
                    _ if blister => 0xd09a4c,
                    _ => PUFF,
                };
                let shade = 0.93 + 0.07 * ((i * 5 + j * 3) % 4) as f32 / 3.;
                m.quad(
                    [
                        corner(i, j),
                        corner(i + 1, j),
                        corner(i + 1, j + 1),
                        corner(i, j + 1),
                    ],
                    paint(k),
                    shade,
                );
            }
        }
    }
}
/// A five-pointed star that faces along x.
fn star(m: &mut Mesh, p: &Pose, r: f32) {
    let rim: [Pt; 10] = std::array::from_fn(|i| {
        let a = i as f32 * TAU / 10.;
        let r = if i % 2 == 0 { r } else { r * 0.42 };
        p.point([0., a.sin() * r, a.cos() * r])
    });
    m.glow(|m| {
        for i in 0..10 {
            m.tri(p.point([0.06, 0., 0.]), rim[i], rim[(i + 1) % 10], STAR, 1.);
        }
    });
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Target(_) => table(m, p, act.t),
        Role::Boss(_) => sopapilla(m, puffs, p, act),
        _ => return false,
    }
    true
}
/// The boss: a pillow of fried dough with a grudge.
fn sopapilla(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let white = act.hurt > 0.7;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let dead = p.dead > 0;
    let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
    let angry = p.hp < p.full() / 2 && !dead;
    let done = p.fuel.saturating_sub(p.load) as f32;
    let left = p.load as f32;
    let pose = if dead { SPLAT } else { p.slot };
    // How far he has tipped onto his belly, and how flat he is.
    let mut tip = 0.;
    let squash;
    let arms;
    let mut step = 0.;
    match pose {
        HOP => {
            let u = done / 24.;
            // Crouch, stretch in the air, wobble on landing.
            squash = if u < 1. {
                -0.14 * (u * TAU / 2.).sin()
            } else {
                0.22 * (1. - (left / 10.)).max(0.) * (left * 1.3).cos()
            };
            step = (u * TAU).sin();
            arms = [0.9, 0.9];
        }
        SQUIRT => {
            let u = (done / 18.).min(1.);
            squash = if done < 18. {
                0.16 * u
            } else {
                -0.12 * (1. - (done - 18.) / 12.).max(0.)
            };
            arms = [0.4, 1.7 * u];
        }
        SHARE => {
            let throw = if done < 48. { 30. - done } else { 0. };
            arms = [2.5 - 0.05 * throw.abs(); 2];
            squash = 0.1 * (done * 0.35).sin();
        }
        CLIFF => {
            arms = [2.9; 2];
            step = if done < 30. { 1. } else { 0. };
            squash = if done > 44. {
                0.02 * (done - 44.)
            } else {
                -0.05
            };
        }
        DIVE => {
            squash = 0.03 * (t * 20.).sin();
            tip = ((done - 6.) / 14.).clamp(0., 1.);
            arms = [1.6 + 0.3 * (t * 22.).sin(), 1.6 - 0.3 * (t * 22.).sin()];
        }
        _ => {
            if dead {
                tip = (age / 0.5).min(1.);
                squash = 0.55 * (age / 1.5).min(1.);
            } else {
                // Flat as a tortilla at first, then he puffs up and rolls to his feet.
                squash = 0.5 * (left / 60.).min(1.) + 0.04 * (t * 11.).sin();
                tip = (left / 12.).min(1.);
            }
            arms = [1.55 + 0.1 * (t * 9.).sin(); 2];
        }
    }
    let big = if angry { 1.1 } else { 1. };
    let flat = tip * tip * (3. - 2. * tip);
    // Standing he tips back a little, so his face shows from above.
    let high = 2.55 + (1.15 - 2.55) * flat - squash * 0.9 * (1. - flat);
    let turn = -0.16 + 1.68 * flat;
    let root = Pose::stand(p.p, p.height, p.dir).grow(big);
    let core = root.of(Pose::at(0., 0., high).pitch(turn));
    let wide = 1. + squash * 0.45;
    let body = if flat > 0.5 {
        stretched(core, [1. - squash, wide, wide])
    } else {
        stretched(core, [wide, wide, 1. - squash])
    };
    const SIZE: Pt = [1.12, 2.05, 1.85];
    pillow(m, &body, SIZE, 10, &paint);

    let skin = |u: f32, v: f32, out: f32| {
        let mut q = puffed(SIZE, u, v);
        q[0] += out;
        q
    };
    // Eyes, brows and a mouth that never stops talking.
    let dizzy = pose == SPLAT;
    for s in [-1., 1.] {
        let eye = body.of(Pose {
            o: skin(s * 0.26, 0.24, 0.),
            ..Pose::HOME
        });
        oval(
            m,
            &eye,
            [-0.065, 0., 0.],
            [0.39, 0.82, 0.92],
            paint(0x74371b),
        );
        oval(
            m,
            &body,
            skin(s * 0.42, -0.012, 0.),
            [0.38, 0.63, 0.42],
            paint(0xcb792f),
        );
        ball(m, &eye, [0., 0., 0.], [0.17, 0.33, 0.36], paint(0xfffbea));
        if dizzy {
            for a in [0.785, -0.785] {
                slab(m, &eye.roll(a), [0.17, 0., 0.], [0.06, 0.5, 0.11], 0x1c1014);
            }
        } else {
            oval(
                m,
                &eye,
                [0.16, -s * 0.07, -0.05],
                [0.07, 0.2, 0.24],
                0x1c1014,
            );
            oval(
                m,
                &eye,
                [0.2, -s * 0.02, 0.03],
                [0.04, 0.07, 0.07],
                0xffffff,
            );
        }
        let frown = eye.roll(s * 0.42);
        oval(
            m,
            &frown,
            [0.17, 0., 0.33],
            [0.2, 0.78, 0.19],
            paint(0x54270c),
        );
    }
    oval(
        m,
        &body,
        skin(0., 0.027, 0.113),
        [0.48, 0.365, 0.42],
        paint(0xd88b35),
    );
    // Puckered crimping along the fried edges.
    for s in [-1., 1.] {
        for i in -7..=7 {
            let v = i as f32 * 0.12;
            let mark = body.of(Pose {
                o: skin(s * 0.934, v, 0.),
                ..Pose::HOME
            }
            .roll(0.38 * s));
            oval(
                m,
                &mark,
                [0.; 3],
                [0.14, 0.16, 0.268],
                paint(if i % 3 == 0 { 0x9d4518 } else { 0xd08836 }),
            );
        }
    }
    let shout = match pose {
        SQUIRT | SHARE | DIVE => 0.42,
        _ => 0.24 + 0.1 * (t * 8.).sin().abs(),
    };
    let mouth = body.of(Pose {
        o: skin(0., -0.27, 0.),
        ..Pose::HOME
    });
    ball(
        m,
        &mouth,
        [0., 0., 0.],
        [0.13, 0.62, shout],
        paint(0x5a0d12),
    );
    // A second row of burnt sugar teeth behind the first.
    for i in -3..=3 {
        let u = i as f32;
        let z = shout * (0.66 - 0.022 * u * u);
        tailor(
            m,
            &mouth,
            [0.119, u * 0.126, z],
            [0.123, 0.151, 0.19 + 0.084 * (i % 2) as f32],
            paint(0xf7ce85),
        );
        oval(
            m,
            &mouth,
            [0.11, u * 0.144, -z],
            [0.095, 0.122, 0.14],
            paint(0xb26826),
        );
    }
    ball(
        m,
        &mouth,
        [0.05, 0., -shout * 0.5],
        [0.13, 0.34, shout * 0.35],
        paint(0xe8485a),
    );

    // Honey runs down both sides from under the beret.
    for (n, (u, end, r)) in [
        (-0.62, 0.05, 0.17),
        (-0.4, 0.5, 0.15),
        (0.02, 0.38, 0.17),
        (0.42, 0.56, 0.15),
        (0.64, -0.22, 0.18),
    ]
    .into_iter()
    .enumerate()
    {
        for side in [1., -1.] {
            let end = if side > 0. { end } else { end - 0.3 };
            let sag = 0.05 * (t * 1.7 + n as f32 * 2.).sin();
            // A ridge of syrup that follows the bulge.
            let row = |v: f32| {
                [(-r, -0.02), (-r * 0.55, 0.13), (r * 0.55, 0.13), (r, -0.02)].map(|(y, out)| {
                    let mut q = skin(u + y / SIZE[1], v, out);
                    q[0] *= side;
                    body.point(q)
                })
            };
            let v = end + sag;
            const PARTS: usize = 8;
            for n in 0..PARTS {
                let at = |n: usize| row(v + (0.95 - v) * n as f32 / PARTS as f32);
                let (a, b) = (at(n), at(n + 1));
                for i in 0..3 {
                    m.quad([a[i], a[i + 1], b[i + 1], b[i]], paint(SYRUP), 1.);
                }
            }
            let mut q = skin(u, v, 0.);
            q[0] *= side;
            ball(m, &body, q, [0.14, r * 1.35, 0.24], paint(0xff9a1e));
        }
    }
    // A raised fist in icing on the back.
    let back = body.of(Pose::at(-1.13, 0., -0.35));
    fist(m, &back, -0.03, 0., 1.5, paint(RED));

    // The beret, worn over one corner like an artist.
    let hat = body.of(Pose::at(0., -0.12, 1.62).roll(-0.16).pitch(0.1));
    ball(m, &hat, [0., 0., 0.02], [0.62, 0.98, 0.17], paint(0x7d0b14));
    ball(m, &hat, [-0.05, -0.2, 0.25], [0.88, 1.28, 0.33], paint(RED));
    slab(m, &hat, [0., -0.2, 0.62], [0.1, 0.1, 0.2], paint(0x7d0b14));
    for (x, a) in [(0.84, 0.), (-0.92, TAU / 2.)] {
        star(m, &hat.of(Pose::at(x, 0.1, 0.2).yaw(a).pitch(-0.35)), 0.33);
    }

    for i in 0..24 {
        let brim = hat.of(Pose::at(-0.05, -0.2, 0.246).yaw(i as f32 * TAU / 24.));
        let (y, x) = (i as f32 * TAU / 24.).sin_cos();
        let edge = 1. / ((x / 0.88).powi(2) + (y / 1.28).powi(2)).sqrt();
        oval(
            m,
            &brim,
            [edge, 0., 0.013],
            [0.047, 0.147, 0.049],
            paint(0xf1bb78),
        );
    }
    // Arms: a fist for the cause and a bottle of honey.
    for (n, s) in [(0, 1.), (1, -1.)] {
        let shoulder = [0.15, s * 1.7, 0.1];
        let (sin, cos) = arms[n].sin_cos();
        let forward = if n == 1 && pose == SQUIRT { 0.9 } else { 0.25 };
        let hand = [
            shoulder[0] + forward,
            shoulder[1] + s * 1.05 * sin.abs().max(0.35),
            shoulder[2] - 1.05 * cos,
        ];
        limb(m, &body, shoulder, hand, 0.25, paint(DOUGH));
        grasp(
            m,
            &body
                .of(Pose {
                    o: hand,
                    ..Pose::HOME
                })
                .grow(0.77),
            s,
            paint(PUFF),
        );
        if n == 1 {
            let nose = if pose == SQUIRT { 1.35 } else { 0. };
            let jar = body.of(Pose {
                o: hand,
                ..Pose::HOME
            });
            let jar = jar.pitch(nose);
            ball(m, &jar, [0.1, 0., 0.3], [0.32, 0.32, 0.46], paint(0xff9a1e));
            slab(
                m,
                &jar,
                [0.1, 0., 0.78],
                [0.42, 0.42, 0.14],
                paint(0xffe14a),
            );
            slab(m, &jar, [0.1, 0., 0.98], [0.16, 0.16, 0.3], paint(0xffe14a));
            strap(
                m,
                &jar.of(Pose::at(0.42, 0., 0.31).grow(0.62)),
                0x612e16,
                white,
            );
        }
    }
    // Stubby legs. They kick in the air and stick out behind him when he is flat.
    for s in [-1., 1.] {
        let swing = s * step * 0.5;
        let (hip, foot) = if flat > 0.5 {
            let kick = 0.25 * (t * 14. + s).sin() * f32::from(!dead);
            ([-0.1, s * 0.75, -1.4], [-0.2 + kick, s * 0.95, -2.3])
        } else {
            (
                [0., s * 0.75, -1.35],
                [0.1 + swing, s * 0.85, -2.2 + swing.abs() * 0.4],
            )
        };
        limb(m, &body, hip, foot, 0.27, paint(DOUGH));
        slab(
            m,
            &body,
            [foot[0] + 0.14, foot[1], foot[2] - 0.13],
            [0.78, 0.5, 0.36],
            paint(0x241a1e),
        );
    }
    if angry {
        // Steam, straight from the fryer.
        for n in 0..6 {
            let u = (t * 0.9 + n as f32 / 6.).fract();
            let side = if n % 2 == 0 { 1.5 } else { -1.5 };
            let q = p.p + V(-p.dir.1, p.dir.0) * side;
            let h = p.height + 3.8 + u * 1.8;
            puff(puffs, q, h, 0.3 + 0.5 * u, 0.55 * (1. - u));
        }
    }
    if dizzy && !dead {
        for n in 0..4 {
            let q = p.p + p.dir * 1.6 + V(1.3, 0.).rot(t * 4. + n as f32 * TAU / 4.);
            let at = Pose::stand(q, p.height + 2.6, V(-0.6, 0.8)).pitch(-0.6);
            star(m, &at, 0.26);
        }
    }
}
/// A little table with a flag that waits to be raised for more food.
fn table(m: &mut Mesh, p: &Player, t: f32) {
    let q = p.p;
    m.drum(q, 0.03, 0.08, 0.6, 0x3a2a26, 16);
    m.drum(q, 0.1, 0.9, 0.12, 0x3a2a26, 8);
    m.drum(q, 0.95, 0.1, 1.05, 0x1f9a96, 24);
    m.drum(q, 1.05, 0.02, 0.86, 0xfff0dc, 24);
    // A basket of sopapillas, still harmless.
    let f = V(-0.6, 0.8);
    let basket = q + V(0.5, 0.25);
    m.drum(basket, 1.06, 0.2, 0.36, RED, 12);
    for n in 0..3 {
        let at = basket + V(0.16, 0.).rot(n as f32 * 2.1);
        let pose = Pose::stand(at, 1.36, f.rot(n as f32)).pitch(-0.9);
        pillow(m, &pose, [0.1, 0.24, 0.24], 3, &|k| k);
    }
    // The flag slides up the pole and down again, to show what to do.
    let pole = q + V(-0.35, -0.2);
    m.drum(pole, 1.05, 2.35, 0.05, 0xf4e3bd, 8);
    let up = 2.05 + 0.75 * (0.5 - 0.5 * (t * 2.2).cos());
    let along = V(0.8, 0.6);
    const STRIPS: usize = 7;
    let at = |i: usize, h: f32| {
        let x = i as f32 / STRIPS as f32;
        let wave = 0.13 * x * (t * 7. - x * 6.).sin();
        let q = pole + along * (0.05 + x * 1.25) + V(-along.1, along.0) * wave;
        pt(q, up + h - 0.12 * x)
    };
    for i in 0..STRIPS {
        for (low, high, k) in [
            (0., 0.14, 0xffffff),
            (0.14, 0.58, 0xff2f8a),
            (0.58, 0.72, 0xffffff),
        ] {
            m.quad(
                [at(i, low), at(i + 1, low), at(i + 1, high), at(i, high)],
                k,
                1.,
            );
        }
    }
    m.glow(|m| {
        m.drum(pole, 3.4, 0.12, 0.1, STAR, 8);
        let pulse = 0.12 * (t * 4.).sin();
        m.ring(q, 0.07, COLLECT + pulse, 0.12, STAR, 40);
        m.ring(q, 0.07, COLLECT - 0.28 + pulse, 0.05, 0xfff0dc, 40);
    });
}
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    if matches!(p.role, Role::Elite(_)) {
        bart(k);
    } else {
        gorilla(k);
    }
}
/// The cave bandit: a black duster, a wide hat and somebody else's gold.
fn bart(k: &mut Kit) {
    const BLACK: u32 = 0x1b1820;
    const COAT: u32 = 0x37303f;
    oval(
        k.m,
        &k.root.of(k.head),
        [0.02, 0., 0.16],
        [0.26, 0.27, 0.32],
        if k.hurt { 0xffffff } else { 0xd9a47e },
    );
    k.head([0.06, 0., 0.06], [0.26, 0.31, 0.2], RED);
    oval(
        k.m,
        &k.root.of(k.head),
        [0.13, 0., -0.08],
        [0.12, 0.22, 0.14],
        if k.hurt { 0xffffff } else { RED },
    );
    oval(
        k.m,
        &k.root.of(k.head),
        [0.13, 0., 0.22],
        [0.08, 0.3, 0.09],
        if k.hurt { 0xffffff } else { BLACK },
    );
    for s in [-1., 1.] {
        k.head([0.18, s * 0.075, 0.22], [0.02, 0.07, 0.05], 0xffffff);
    }
    // The hat is most of him from above.
    k.head([-0.1, 0., 0.37], [0.74, 1.12, 0.06], BLACK);
    for s in [-1., 1.] {
        k.head([-0.1, s * 0.54, 0.42], [0.66, 0.08, 0.14], BLACK);
    }
    k.head([-0.1, 0., 0.42], [0.42, 0.42, 0.09], STAR);
    k.head([-0.1, 0., 0.54], [0.38, 0.38, 0.2], BLACK);
    k.head([-0.1, 0., 0.65], [0.38, 0.16, 0.06], COAT);
    // The duster flaps around his boots.
    k.body([-0.03, 0., 0.34], [0.42, 0.6, 0.56], COAT);
    k.stand([-0.05, 0., 0.68], [0.46, 0.6, 0.34], COAT);
    let flap = 0.05 * (k.t * 7.).sin();
    k.stand([-0.16 - flap, 0., 0.4], [0.3, 0.72, 0.36], COAT);
    k.body([0.19, 0., 0.05], [0.06, 0.5, 0.09], 0x7a4a22);
    k.body([0.23, 0., 0.05], [0.04, 0.12, 0.12], STAR);
    // The loot, with coins on top.
    k.body([-0.42, 0.04, 0.42], [0.44, 0.56, 0.56], 0xc9a066);
    k.body([-0.42, 0.04, 0.73], [0.26, 0.3, 0.1], 0x9b7440);
    let sack = Pose { ..k.body };
    for (x, y, z) in [
        (-0.38, 0.06, 0.82),
        (-0.48, -0.05, 0.8),
        (-0.42, 0.16, 0.79),
    ] {
        k.lamp(sack, [x, y, z], [0.12, 0.12, 0.07], STAR);
    }
    k.lamp(sack, [-0.65, 0.04, 0.44], [0.02, 0.2, 0.28], STAR);
}
/// Off-duty floor show: a gorilla suit with a bow tie, a zipper and a tray.
fn gorilla(k: &mut Kit) {
    const FUR: u32 = 0x604636;
    const DARK: u32 = 0x33231b;
    const FACE: u32 = 0xb59a86;
    oval(
        k.m,
        &k.root.of(k.head),
        [-0.02, 0., 0.2],
        [0.42, 0.44, 0.42],
        if k.hurt { 0xffffff } else { FUR },
    );
    k.head([-0.03, 0., 0.44], [0.3, 0.26, 0.12], DARK);
    k.head([0.2, 0., 0.13], [0.12, 0.34, 0.28], FACE);
    k.head([0.27, 0., 0.05], [0.1, 0.26, 0.14], FACE);
    k.head([0.33, 0., 0.03], [0.02, 0.2, 0.03], DARK);
    k.head([0.24, 0., 0.29], [0.1, 0.38, 0.08], DARK);
    for s in [-1., 1.] {
        k.head([0.265, s * 0.085, 0.21], [0.02, 0.09, 0.09], 0xffffff);
        k.head([0.28, s * 0.075, 0.2], [0.02, 0.04, 0.05], 0x101014);
        k.head([0., s * 0.25, 0.2], [0.12, 0.08, 0.16], FACE);
        k.body([0., s * 0.36, 0.52], [0.36, 0.26, 0.32], FUR);
    }
    k.body([-0.02, 0., 0.42], [0.5, 0.66, 0.5], FUR);
    k.body([-0.29, 0., 0.4], [0.02, 0.05, 0.56], 0xd7dee2);
    // Apron and bow tie, because there are standards.
    k.body([0.25, 0., 0.32], [0.05, 0.46, 0.44], 0xfff4e0);
    k.stand([0.22, 0., 0.68], [0.06, 0.46, 0.4], 0xfff4e0);
    for s in [-1., 1.] {
        k.body([0.29, s * 0.1, 0.6], [0.06, 0.15, 0.15], RED);
        k.stand([-0.02, s * 0.17, 0.42], [0.26, 0.26, 0.4], FUR);
    }
    k.body([0.3, 0., 0.6], [0.07, 0.07, 0.08], STAR);
    // The plate special, held out in front.
    let tray = Pose::at(0.62, 0.05, 1.18);
    k.block(tray, [0., 0., 0.], [0.46, 0.72, 0.05], 0xd7dee2);
    k.block(tray, [0., 0.16, 0.07], [0.22, 0.24, 0.1], PUFF);
    k.block(tray, [0.02, -0.17, 0.06], [0.24, 0.24, 0.08], RED);
    k.block(tray, [0.02, -0.17, 0.13], [0.16, 0.16, 0.06], 0x6fae3c);
}
fn missile(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, at: V, h: f32, t: f32) {
    let f = V(1., 0.).rot(t * 7. + b.end.0);
    if b.style == DYNAMITE {
        let pose = Pose::stand(at, h, f).pitch(t * 9.);
        for (y, z) in [(-0.13, 0.), (0.13, 0.), (0., 0.2)] {
            slab(m, &pose, [0., y, z], [0.8, 0.22, 0.22], RED);
        }
        slab(m, &pose, [0., 0., 0.07], [0.16, 0.54, 0.46], 0x2a2030);
        particle(puffs, at, h + 0.3, 0.45, 1., SPARK);
        return;
    }
    // Dessert, served hot.
    let pose = Pose::stand(at, h, f).pitch(t * 8.);
    pillow(m, &pose, [0.36, 0.72, 0.72], 5, &|k| k);
    ball(m, &pose, [0.3, 0.1, 0.1], [0.12, 0.3, 0.26], SYRUP);
    puff(puffs, at, h + 0.4, 0.5, 0.35);
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match b.style {
        HONEY => honey(m, b, u, t),
        FLOP => flop(m, puffs, b, u),
        _ => {}
    }
}
/// A glob in the air, then a puddle that dries out from the edge.
fn honey(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let seed = b.end.0 * 3.1 + b.end.1;
    if u < 1. {
        for n in 0..5 {
            let w = (u - n as f32 * 0.045).max(0.);
            let at = b.p + (b.end - b.p) * w;
            let h = (b.start_h + 2.8) * (1. - w) + b.end_h * w + 16. * w * (1. - w);
            let r = 0.5 - n as f32 * 0.08;
            let pose = Pose::stand(at, h, V(1., 0.));
            ball(m, &pose, [0.; 3], [r, r, r * 1.15], SYRUP);
        }
        return;
    }
    let dry = ((2. - u) / 0.12).min(1.);
    let spread = ((u - 1.) / 0.04).min(1.);
    let r = b.size * (0.3 + 0.7 * spread) * (0.25 + 0.75 * dry);
    const N: usize = 28;
    let rim = |i: usize, k: f32| {
        let a = (i % N) as f32 * TAU / N as f32;
        let wave = 1. + 0.09 * (a * 3. + seed).sin() + 0.06 * (a * 5. - seed).sin();
        b.end + V(r * k * wave, 0.).rot(a)
    };
    let y = b.end_h + 0.14;
    for i in 0..N {
        for (inner, outer, k, up) in [
            (0.9, 1., 0xffb238, 0.),
            (0.55, 0.9, 0xe07c0a, 0.01),
            (0., 0.55, 0xf39a1c, 0.01),
        ] {
            let q = [
                rim(i, inner),
                rim(i + 1, inner),
                rim(i + 1, outer),
                rim(i, outer),
            ];
            m.quad(q.map(|q| pt(q, y + up)), k, 1.);
        }
    }
    let pose = Pose::stand(b.end, y, V(1., 0.));
    for n in 0..5 {
        let grow = (t * 0.8 + n as f32 * 0.37).fract();
        let at = V(r * 0.6, 0.).rot(n as f32 * 2.4 + seed);
        let s = 0.24 * grow * dry;
        ball(m, &pose, [at.0, at.1, 0.], [s, s, s * 0.8], 0xffc860);
    }
}
/// His shadow grows as he falls. Then crumbs fly.
fn flop(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32) {
    let y = b.end_h + 0.06;
    if u < 1. {
        m.drum(b.end, y, 0.01, b.size * (0.25 + 0.6 * u * u), 0x20101c, 36);
        // Chevrons point at the middle of the circle.
        m.glow(|m| {
            for n in 0..4 {
                let d = V(1., 0.).rot(n as f32 * TAU / 4. + 0.4);
                let side = V(-d.1, d.0);
                let far = b.size * (1.25 - 0.35 * (u * 5.).fract());
                let tip = b.end + d * (far - 0.7);
                for s in [-1., 1.] {
                    m.line(
                        b.end + d * far + side * (s * 0.7),
                        tip,
                        y + 0.05,
                        0.2,
                        0xff3021,
                    );
                }
            }
        });
        return;
    }
    let u = u - 1.;
    m.ring(
        b.end,
        y + 0.1,
        b.size * (0.5 + 0.6 * u),
        0.5 * (1. - u) + 0.05,
        SYRUP,
        48,
    );
    for n in 0..14 {
        let d = V(1., 0.).rot(n as f32 * 2.4);
        let at = b.end + d * (1.6 + b.size * u * (0.7 + 0.3 * (n % 3) as f32));
        let h = b.end_h + 0.2 + 9. * u * (1. - u) * (0.5 + 0.25 * (n % 4) as f32);
        let k = if n % 3 == 0 { SYRUP } else { PUFF };
        m.oriented(pt(at, h), [0.34, 0.2, 0.3], k, d.rot(u * 9.));
        puff(puffs, at, b.end_h + 0.5, 0.9 + u, 0.5 * (1. - u));
    }
}
