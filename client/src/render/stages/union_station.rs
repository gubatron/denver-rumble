use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    scene,
    blow,
    ..PLAIN
};
const RED: u32 = 0xd01028;
const BRASS: u32 = 0xe8a92c;
const IRON: u32 = 0x20262e;
const GHOST: u32 = 0x8ff0dc;

/// A round bar from `a` to `b` in the space of `p`, `ra` and `rb` thick at its ends.
pub(super) fn tube(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, ra: f32, rb: f32, k: u32, n: usize) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = |v: Pt| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-5);
    let cross = |a: Pt, b: Pt| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let l = len(d);
    let pole = if d[2].abs() > 0.8 * l {
        [1., 0., 0.]
    } else {
        [0., 0., 1.]
    };
    let u = cross(d, pole);
    let u = u.map(|v| v / len(u));
    let v = cross(d, u).map(|v| v / l);
    let rim = |at: Pt, r: f32, i: usize| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        p.point(std::array::from_fn(|j| at[j] + (u[j] * c + v[j] * s) * r))
    };
    let (ca, cb) = (p.point(a), p.point(b));
    for i in 0..n {
        let (a0, a1) = (rim(a, ra, i), rim(a, ra, i + 1));
        let (b0, b1) = (rim(b, rb, i), rim(b, rb, i + 1));
        m.quad([a0, a1, b1, b0], k, 1.);
        m.tri(ca, a0, a1, k, 1.);
        m.tri(cb, b0, b1, k, 1.);
    }
}
/// A ball with its own radius along each axis of `p`.
pub(super) fn ball(m: &mut Mesh, p: &Pose, at: Pt, r: Pt, k: u32) {
    oval(m, p, at, r.map(|x| 2. * x), k);
}
/// A five-pointed star on an upright surface at `x`.
fn star(m: &mut Mesh, p: &Pose, at: Pt, size: f32, k: u32) {
    let tip = |i: usize| {
        let (s, c) = (i as f32 * PI / 5.).sin_cos();
        let r = if i % 2 == 0 { size } else { size * 0.42 };
        p.point([at[0], at[1] + s * r, at[2] + c * r])
    };
    for i in 0..10 {
        m.tri(p.point(at), tip(i), tip(i + 1), k, 1.);
    }
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => conductor(m, puffs, p, act),
        Role::Elite(_) => lady(m, puffs, p, act),
        Role::Minion(_) => luggage(m, p, act),
        // The scene draws the board, because it knows how late the trains are.
        Role::Target(_) => {}
        _ => return false,
    }
    true
}
/// How far someone has fallen over, from 0 to 1.
pub(super) fn fallen(p: &Player, seconds: f32) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
    (age / seconds).min(1.).powi(2)
}
/// Half a steam engine, half a conductor who has never been on time.
fn conductor(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let c = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let steaming = p.load > 0;
    let down = fallen(p, 0.9);
    let shake = if steaming { (t * 60.).sin() * 0.06 } else { 0. };
    let mut root = Pose::stand(p.p, 0.04 + shake, p.dir);
    root.o[1] += down * 0.9;
    let root = root.roll(down * 1.35);
    let r = &root;
    // Boiler, brass bands and a red star on its nose.
    tube(
        m,
        r,
        [-0.9, 0., 1.62],
        [2.6, 0., 1.62],
        0.98,
        0.98,
        c(IRON),
        18,
    );
    for x in [-0.2, 0.75, 1.7] {
        tube(
            m,
            r,
            [x, 0., 1.62],
            [x + 0.12, 0., 1.62],
            1.02,
            1.02,
            c(BRASS),
            18,
        );
    }
    tube(
        m,
        r,
        [2.6, 0., 1.62],
        [2.78, 0., 1.62],
        1.06,
        0.98,
        c(BRASS),
        18,
    );
    tube(
        m,
        r,
        [2.7, 0., 1.62],
        [2.84, 0., 1.62],
        0.86,
        0.82,
        c(0x12161b),
        18,
    );
    m.glow(|m| star(m, r, [2.87, 0., 1.6], 0.74, 0xff2b3d));
    // A ring of hammered rivets around the fire door.
    for i in 0..16 {
        let (y, z) = (i as f32 * TAU / 16.).sin_cos();
        oval(
            m,
            r,
            [2.79, 0.927 * y, 1.62 + 0.927 * z],
            [0.085; 3],
            c(0xf1c583),
        );
    }
    for side in [-1., 1.] {
        tube(
            m,
            r,
            [-0.68, 0.86 * side, 2.28],
            [2.26, 0.86 * side, 2.28],
            0.067,
            0.067,
            c(0xb17043),
            8,
        );
        for x in [-0.2, 0.75, 1.7] {
            cast(
                m,
                r,
                Model::BILLET,
                [x, side * 0.86, 2.28],
                [0.13, 0.205, 0.205],
                c(0x90734e),
            );
        }
    }
    // Headlight.
    slab(m, r, [2.35, 0., 2.85], [0.5, 0.6, 0.56], c(RED));
    m.glow(|m| {
        tube(
            m,
            r,
            [2.6, 0., 2.85],
            [2.72, 0., 2.85],
            0.25,
            0.25,
            0xfff0a0,
            12,
        )
    });
    particle(puffs, p.p + p.dir * 2.9, 2.85, 0.6, 0.18, SPARK);
    // Funnel and steam dome.
    tube(
        m,
        r,
        [1.6, 0., 2.45],
        [1.6, 0., 3.35],
        0.27,
        0.34,
        c(IRON),
        12,
    );
    tube(
        m,
        r,
        [1.6, 0., 3.35],
        [1.6, 0., 3.75],
        0.36,
        0.6,
        c(RED),
        12,
    );
    ball(m, r, [0.55, 0., 2.6], [0.38, 0.38, 0.44], c(BRASS));
    // The cowcatcher.
    slab(m, r, [2.75, 0., 0.86], [0.4, 2.3, 0.3], c(RED));
    for i in -3..=3 {
        let y = i as f32;
        let nose = 4.1 - y.abs() * 0.38;
        let k = if i % 2 == 0 { RED } else { 0xf4ead2 };
        tube(
            m,
            r,
            [2.85, y * 0.34, 0.95],
            [nose, y * 0.34, 0.12],
            0.13,
            0.11,
            c(k),
            5,
        );
    }
    // Frame, wheels and rods. They turn only while he rolls.
    slab(m, r, [-0.2, 0., 0.72], [6.2, 1.5, 0.3], c(0x351a1e));
    let spin = if p.moving { t * 5. } else { 0. };
    for s in [-1., 1.] {
        for (x, size) in [(-0.45, 0.72), (1.05, 0.72), (2.35, 0.45), (-2.5, 0.52)] {
            let hub = [x, s * 1.02, size];
            let out = |y: f32| [x, s * y, size];
            tube(m, r, out(0.88), out(1.08), size, size, c(RED), 14);
            tube(
                m,
                r,
                out(1.08),
                out(1.12),
                size * 0.72,
                size * 0.72,
                c(IRON),
                12,
            );
            let wheel = Pose {
                o: r.point(hub),
                ..*r
            }
            .pitch(spin / size);
            for a in [0., FRAC_PI_2] {
                let spoke = wheel.pitch(a);
                slab(
                    m,
                    &spoke,
                    [0., s * 0.12, 0.],
                    [size * 1.5, 0.05, 0.12],
                    c(RED),
                );
            }
            tube(m, r, out(1.1), out(1.22), 0.13, 0.13, c(BRASS), 8);
        }
        let crank = Pose::at(0.3, s * 1.22, 0.72 + 0.3 * (spin / 0.72).sin());
        slab(
            m,
            &r.of(crank),
            [0.3 * (spin / 0.72).cos(), 0., 0.],
            [1.9, 0.09, 0.15],
            c(0xd9dde2),
        );
    }
    // A tender full of coal, with a star for whoever is behind him.
    slab(m, r, [-2.55, 0., 1.55], [1.5, 2., 1.4], c(RED));
    slab(m, r, [-2.55, 0., 2.28], [1.6, 2.1, 0.14], c(BRASS));
    for (x, y, z) in [
        (-2.9, 0.4, 2.45),
        (-2.5, -0.35, 2.55),
        (-2.15, 0.45, 2.42),
        (-2.95, -0.5, 2.4),
    ] {
        slab(
            m,
            &r.of(Pose::at(x, y, z).yaw(x * 3.)),
            [0.; 3],
            [0.6, 0.6, 0.4],
            c(0x15161b),
        );
    }
    m.glow(|m| star(m, r, [-3.32, 0., 1.55], 0.56, 0xffcf30));

    // The man grows out of the cab.
    let lean = if steaming {
        -0.22
    } else {
        0.06 + 0.04 * (t * 4.).sin()
    };
    let body = r.of(Pose::at(-1.15, 0., 2.1).pitch(lean));
    let b = &body;
    const COAT: u32 = 0x20345a;
    tailor(m, b, [0., 0., 0.35], [1.43, 2.08, 1.36], c(COAT));
    tailor(m, b, [0., 0., 1.31], [1.58, 2.63, 1.44], c(COAT));
    slab(m, b, [0., 0., 0.38], [1.32, 1.82, 0.2], c(0x15161b));
    for x in [0.69, -0.69] {
        slab(m, b, [x, 0., 1.2], [0.04, 0.5, 1.3], c(RED));
        for (y, z) in [
            (0.38, 0.8),
            (0.38, 1.25),
            (0.38, 1.7),
            (-0.38, 0.8),
            (-0.38, 1.25),
            (-0.38, 1.7),
        ] {
            slab(m, b, [x * 1.03, y, z], [0.07, 0.17, 0.17], c(BRASS));
        }
    }
    for s in [-1., 1.] {
        let shoulder = b.of(Pose::at(0., s * 0.99, 1.61).roll(-s * 0.31));
        oval(m, &shoulder, [0.; 3], [1.29, 0.93, 0.87], c(COAT));
        oval(
            m,
            &shoulder,
            [0., 0., 0.23],
            [1.28, 0.94, 0.46],
            c(0x9a632f),
        );
        oval(
            m,
            &shoulder,
            [0., 0., 0.29],
            [1.12, 0.87, 0.46],
            c(0x394967),
        );
        strap(
            m,
            &b.of(Pose::at(0.633, s * 0.606, 1.19)
                .roll(-s * 0.34)
                .yaw(0.35 * s)
                .grow(1.45)),
            0x4b2819,
            act.hurt > 0.3,
        );
    }
    let nod = if steaming {
        (t * 40.).sin() * 0.05
    } else {
        0.05 * (t * 3.).sin()
    };
    let head = b.of(Pose::at(0.08, 0., 1.95).pitch(nod));
    let h = &head;
    let skin = if steaming { 0xc34a38 } else { 0xbf7957 };
    oval(m, h, [0., 0., 0.45], [1.17, 1.24, 1.2], c(skin));
    ball(m, h, [0.58, 0., 0.42], [0.2, 0.2, 0.18], c(0xe2604c));
    oval(m, h, [0.32, 0., 0.094], [0.68, 0.83, 0.44], c(0x915641));
    for s in [-1., 1.] {
        oval(m, h, [0.427, s * 0.31, 0.363], [0.36, 0.425, 0.34], c(skin));
        oval(
            m,
            h,
            [0.468, s * 0.259, 0.59],
            [0.228, 0.399, 0.277],
            c(0x451e1a),
        );
        // A pressure gauge where the right eye used to be.
        if s > 0. {
            tube(
                m,
                h,
                [0.5, 0.25, 0.59],
                [0.635, 0.25, 0.59],
                0.192,
                0.17,
                c(BRASS),
                12,
            );
            tube(
                m,
                h,
                [0.635, 0.25, 0.59],
                [0.65, 0.25, 0.59],
                0.139,
                0.139,
                c(0xffe9bc),
                12,
            );
            tube(
                m,
                h,
                [0.66, 0.25, 0.59],
                [0.66, 0.25 + 0.1 * (t * 7.).sin(), 0.66],
                0.028,
                0.01,
                c(RED),
                5,
            );
        }
    }
    // A moustache like a second cowcatcher.
    for s in [-1., 1.] {
        tube(
            m,
            h,
            [0.58, 0.05 * s, 0.24],
            [0.62, s * 0.62, 0.12],
            0.19,
            0.15,
            c(0xf6f1e4),
            8,
        );
        tube(
            m,
            h,
            [0.62, 0.6 * s, 0.12],
            [0.6, s * 0.95, 0.42],
            0.15,
            0.03,
            c(0xf6f1e4),
            8,
        );
        oval(m, h, [0.565, s * 0.26, 0.6], [0.04, 0.3, 0.2], c(0xfffbe8));
        slab(
            m,
            h,
            [0.593, s * 0.22, 0.58],
            [0.04, 0.12, 0.14],
            c(0x15161b),
        );
        let brow = Pose::at(0.52, s * 0.27, 0.76).roll(s * 0.35);
        oval(m, &h.of(brow), [0.; 3], [0.1, 0.42, 0.11], c(0xf6f1e4));
        oval(m, h, [-0.05, s * 0.56, 0.4], [0.5, 0.12, 0.5], c(0xf6f1e4));
    }
    oval(m, h, [-0.5, 0., 0.35], [0.12, 1., 0.6], c(0xf6f1e4));
    // Cap, then a chimney where other people keep ideas.
    tube(m, h, [0., 0., 0.88], [0., 0., 1.1], 0.7, 0.7, c(RED), 14);
    tube(m, h, [0., 0., 1.1], [0., 0., 1.32], 0.72, 0.86, c(COAT), 14);
    slab(m, h, [0.66, 0., 0.9], [0.5, 1., 0.09], c(0x15161b));
    for x in [0.74, -0.74] {
        star(m, h, [x, 0., 1.12], 0.24, c(0xffcf30));
    }
    tube(m, h, [0., 0., 1.3], [0., 0., 1.95], 0.34, 0.38, c(IRON), 12);
    tube(m, h, [0., 0., 1.95], [0., 0., 2.25], 0.4, 0.62, c(RED), 12);

    // One hand holds the watch, the other the ticket punch.
    let lift = if steaming { 0.5 } else { 0.12 * (t * 3.).sin() };
    let wrist = [1.35, 1.35, 1.35 + lift];
    tube(
        m,
        b,
        [0., 1.05, 1.6],
        [0.45, 1.5, 0.95],
        0.34,
        0.27,
        c(COAT),
        8,
    );
    tube(m, b, [0.45, 1.5, 0.95], wrist, 0.27, 0.22, c(COAT), 8);
    grasp(
        m,
        &b.of(Pose {
            o: wrist,
            ..Pose::HOME
        })
        .grow(0.59),
        1.,
        c(0xd8b78f),
    );
    let watch = b.of(Pose::at(1.45, 1.45, 2.1 + lift));
    let w = &watch;
    tube(
        m,
        w,
        [-0.12, 0., 0.],
        [0.12, 0., 0.],
        0.72,
        0.72,
        c(BRASS),
        18,
    );
    tube(
        m,
        w,
        [-0.15, 0., 0.],
        [0.15, 0., 0.],
        0.58,
        0.58,
        c(0xfff7e0),
        18,
    );
    tube(m, w, [0., 0., 0.7], [0., 0., 0.95], 0.12, 0.12, c(BRASS), 6);
    for x in [0.18, -0.18] {
        for (a, long) in [
            (t * if p.sprinting { 9. } else { 3. }, 0.48),
            (t * 0.4, 0.32),
        ] {
            let (s, k) = a.sin_cos();
            tube(
                m,
                w,
                [x, 0., 0.],
                [x, s * long, k * long],
                0.05,
                0.05,
                c(RED),
                4,
            );
        }
    }
    for i in 0..12 {
        let tick = w.roll(TAU * i as f32 / 12.);
        slab(m, &tick, [0.16, 0., 0.49], [0.026, 0.035, 0.113], c(IRON));
    }
    let snap = 0.12 + 0.12 * (t * 7.).sin().abs();
    let grip = [0.55, -1.5, 2.55 + 0.15 * (t * 3.).cos()];
    tube(
        m,
        b,
        [0., -1.05, 1.6],
        [0.15, -1.65, 1.7],
        0.34,
        0.27,
        c(COAT),
        8,
    );
    tube(m, b, [0.15, -1.65, 1.7], grip, 0.27, 0.22, c(COAT), 8);
    grasp(
        m,
        &b.of(Pose {
            o: grip,
            ..Pose::HOME
        })
        .grow(0.59),
        -1.,
        c(0xd8b78f),
    );
    let tool = b.of(Pose::at(grip[0], grip[1], grip[2] + 0.3));
    for s in [-1., 1.] {
        let jaw = tool.pitch(-0.5 + s * snap);
        slab(
            m,
            &jaw,
            [0.55, 0., s * 0.12],
            [1.3, 0.22, 0.16],
            c(0xd9dde2),
        );
        slab(m, &jaw, [1.15, 0., s * 0.12], [0.3, 0.34, 0.24], c(RED));
    }

    // Smoke from both chimneys. It turns to fire at rush hour.
    if p.dead == 0 {
        let hot = if p.sprinting { FIERY } else { 0. };
        for (from, size) in [
            (r.point([1.6, 0., 3.8]), 0.55),
            (h.point([0., 0., 2.3]), 0.5),
        ] {
            for i in 0..6 {
                let u = (t * 0.8 + i as f32 / 6.).fract();
                let at = V(from[0], from[2]) - p.dir * (u * 1.6);
                let kind = if u < 0.4 { hot } else { 0. };
                particle(
                    puffs,
                    at,
                    from[1] + u * 2.2,
                    size * (0.5 + u),
                    0.8 * (1. - u),
                    kind,
                );
            }
        }
    }
    if steaming || p.dead > 0 {
        for i in 0..10 {
            let u = (t * 2.2 + i as f32 * 0.37).fract();
            let out = V(1.2 + u * 1.8, 0.).rot(i as f32 * TAU / 10.);
            particle(puffs, p.p + out, 0.6 + u, 0.5 + u * 0.5, 0.8 * (1. - u), 0.);
        }
    }
}
/// She has been waiting for room service since 1898.
fn lady(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let c = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let down = fallen(p, 1.6);
    let float = p.height - 0.45 + 0.14 * (t * 2.2).sin() + down * 3.;
    let root = Pose::stand(p.p, float, p.dir.rot(down * 9.)).grow(1. - down * 0.8);
    let r = &root;
    const GOWN: u32 = 0x905475;
    const SHADE: u32 = 0x49253c;
    // The gown is in ribbons at the hem, and there are no feet under it.
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let (s, k) = a.sin_cos();
        let sway = 0.12 * (t * 4. + i as f32 * 1.7).sin();
        let out = 0.95 + sway;
        let end = [k * out - 0.25, s * out, -0.1 + sway];
        let shade = if i % 2 == 0 { GOWN } else { SHADE };
        tube(
            m,
            r,
            [k * 0.55, s * 0.55, 0.75],
            end,
            0.24,
            0.05,
            c(shade),
            4,
        );
    }
    tube(m, r, [0., 0., 0.55], [0., 0., 1.55], 0.78, 0.3, c(GOWN), 12);
    tube(
        m,
        r,
        [0., 0., 1.5],
        [0.03, 0., 2.05],
        0.28,
        0.42,
        c(GOWN),
        10,
    );
    tube(
        m,
        r,
        [0., 0., 1.48],
        [0., 0., 1.62],
        0.33,
        0.33,
        c(0x5f2443),
        10,
    );
    // Arms stretched out for whoever is next.
    for s in [-1., 1.] {
        let reach = 0.16 * (t * 3. + s).sin();
        ball(m, r, [0., s * 0.45, 1.98], [0.24, 0.24, 0.24], c(GOWN));
        tube(
            m,
            r,
            [0.02, s * 0.48, 1.95],
            [0.55, s * 0.5, 1.75 + reach],
            0.14,
            0.12,
            c(GOWN),
            6,
        );
        let hand = [1.1, s * 0.36, 1.95 + reach];
        tube(
            m,
            r,
            [0.55, s * 0.5, 1.75 + reach],
            hand,
            0.15,
            0.08,
            c(GOWN),
            6,
        );
        for f in [-0.09, 0., 0.09] {
            let tip = [1.38, hand[1] + f * 1.6, hand[2] + 0.02];
            tube(
                m,
                r,
                [1.08, hand[1] + f, hand[2]],
                tip,
                0.045,
                0.03,
                c(0xe6fff8),
                4,
            );
        }
    }
    // A pale face, a big hat and hollow eyes.
    tube(
        m,
        r,
        [0.03, 0., 2.05],
        [0.03, 0., 2.25],
        0.12,
        0.12,
        c(0xe6fff8),
        6,
    );
    ball(m, r, [0.06, 0., 2.48], [0.27, 0.26, 0.32], c(0xe6fff8));
    ball(m, r, [-0.06, 0., 2.6], [0.34, 0.38, 0.3], c(0x38243b));
    for s in [-1., 1.] {
        ball(m, r, [0.29, s * 0.11, 2.52], [0.06, 0.075, 0.09], 0x0c1420);
    }
    ball(m, r, [0.3, 0., 2.33], [0.05, 0.07, 0.1], 0x0c1420);
    tube(
        m,
        r,
        [-0.05, 0., 2.76],
        [-0.05, 0., 2.82],
        0.72,
        0.68,
        c(0x5f2443),
        14,
    );
    tube(
        m,
        r,
        [-0.05, 0., 2.8],
        [-0.05, 0., 3.05],
        0.34,
        0.3,
        c(0x5b2c88),
        10,
    );
    tube(
        m,
        r,
        [-0.1, 0.3, 2.9],
        [-0.75, 0.5, 3.35],
        0.12,
        0.03,
        c(0xe6fff8),
        5,
    );
    for side in [-1., 1.] {
        let collar = r.of(Pose::at(0.136, side * 0.265, 2.007).roll(side * 0.517));
        oval(m, &collar, [0.; 3], [0.476, 0.325, 0.191], c(0x462035));
        for i in 0..4 {
            let f = i as f32;
            let braid =
                r.of(Pose::at(0.095 - 0.101 * f, side * (0.258 + 0.019 * f), 2.359).pitch(0.205));
            tailor(
                m,
                &braid,
                [0.; 3],
                [0.145, 0.156, 0.682 - 0.053 * f],
                c(if i % 2 == 0 { 0x412533 } else { 0x683746 }),
            );
            oval(
                m,
                r,
                [0.372, side * (0.08 + 0.06 * f), 1.867 + 0.039 * f],
                [0.069; 3],
                c(0xe1b569),
            );
        }
    }
    // The key to her room.
    let swing = 0.2 * (t * 3.).sin();
    for x in [0.62, -0.62] {
        let plate = r.of(Pose::at(x, 0., 1.05).pitch(-0.3 * x.signum() + swing * 0.3));
        slab(m, &plate, [0.; 3], [0.07, 0.86, 0.46], c(BRASS));
        let f = if x > 0. { p.dir } else { p.dir * (-1.) };
        let at = plate.point([0.13 * x.signum(), 0., 0.]);
        lettering(m, at, V(f.1, -f.0), "320", 0.043, 0x5a0f1c);
    }
    for i in 0..8 {
        let u = (t * 0.7 + i as f32 * 0.29).fract();
        let q = p.p + V(0.4 + u * 0.7, 0.).rot(i as f32 * 2.4) - p.dir * (u * 0.8);
        particle(puffs, q, float + 0.5 - u * 0.5, 0.5, 0.5 * (1. - u), 0.);
    }
    m.glow(|m| m.ring(p.p, 0.09, 1.1 + 0.08 * (t * 3.).sin(), 0.07, GHOST, 28));
}
/// It was only meant to wait for ten minutes.
fn luggage(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32;
    let c = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let down = fallen(p, 0.35);
    let hop = if p.moving {
        (t * 13.).sin().abs() * 0.16
    } else {
        0.
    };
    let root = Pose::stand(p.p, p.height + hop, p.dir).pitch(-down * 1.5);
    let r = &root;
    let shell = c([0x9f4320, 0x443248, 0x75203b, 0x89562b][p.id as usize % 4]);
    let leather = c(0x4a2a1a);
    for s in [-1., 1.] {
        let step = if p.moving {
            (t * 13. + s * FRAC_PI_2).sin() * 0.28
        } else {
            0.
        };
        tube(
            m,
            r,
            [0., s * 0.3, 0.45],
            [step, s * 0.32, 0.1],
            0.09,
            0.08,
            leather,
            5,
        );
        slab(
            m,
            r,
            [step + 0.1, s * 0.32, 0.07],
            [0.36, 0.2, 0.14],
            c(0x15161b),
        );
    }
    slab(m, r, [0., 0., 0.64], [0.62, 1.25, 0.5], shell);
    // The lid snaps.
    let gape = 0.3 + 0.25 * (t * 9.).sin().abs();
    let lid = r.of(Pose::at(-0.31, 0., 0.92).pitch(-gape));
    slab(m, &lid, [0.31, 0., 0.2], [0.62, 1.25, 0.36], shell);
    slab(m, r, [0.02, 0., 0.9], [0.5, 1.1, 0.03], c(0x7a1420));
    for i in -3..=3 {
        let y = i as f32 * 0.17;
        slab(m, r, [0.27, y, 0.96], [0.08, 0.1, 0.16], 0xfffbe8);
        slab(
            m,
            &lid,
            [0.57, y + 0.05, -0.05],
            [0.08, 0.1, 0.16],
            0xfffbe8,
        );
    }
    for s in [-1., 1.] {
        slab(m, r, [0., s * 0.4, 0.64], [0.66, 0.12, 0.54], leather);
        slab(m, &lid, [0.31, s * 0.4, 0.2], [0.66, 0.12, 0.4], leather);
        ball(m, &lid, [0.5, s * 0.26, 0.44], [0.14, 0.15, 0.15], 0xfffbe8);
        ball(
            m,
            &lid,
            [0.61, s * 0.25, 0.46],
            [0.06, 0.07, 0.07],
            0x15161b,
        );
    }
    tube(
        m,
        &lid,
        [0.1, -0.2, 0.5],
        [0.1, 0.2, 0.5],
        0.05,
        0.05,
        leather,
        5,
    );
    for side in [-1., 1.] {
        for x in [-0.326, 0.326] {
            slab(
                m,
                r,
                [x, side * 0.4, 0.694],
                [0.055, 0.185, 0.152],
                c(0xd69e53),
            );
            slab(
                m,
                r,
                [1.079 * x, side * 0.4, 0.694],
                [0.024, 0.1, 0.076],
                leather,
            );
            for z in [0.478, 0.841] {
                oval(m, r, [x, side * 0.554, z], [0.093; 3], c(0xcf9452));
            }
        }
        let edge = lid.of(Pose::at(0.552, side * 0.562, 0.32).roll(side * 0.413));
        oval(m, &edge, [0.; 3], [0.227, 0.217, 0.15], c(0xb77c38));
    }
    // Stickers from better days.
    slab(m, r, [0.32, 0.05, 0.6], [0.02, 0.26, 0.2], c(0xf4ead2));
    star(m, r, [-0.33, 0., 0.64], 0.2, c(0xd01028));
}

/// The same loop as `track` in `server/src/game/stages/union_station.rs`.
fn track(mut s: f32) -> (V, V) {
    const HALF: V = V(13., 12.);
    const BEND: f32 = 4.;
    let (long, high) = (2. * (HALF.0 - BEND), 2. * (HALF.1 - BEND));
    let (mut p, mut d) = (V(0., 0.5 - HALF.1), V(1., 0.));
    for leg in [long / 2., high, long, high, long / 2.] {
        if s <= leg {
            return (p + d * s, d);
        }
        s -= leg;
        p = p + d * leg;
        let hub = p + V(-d.1, d.0) * BEND;
        let turn = (s / BEND).min(FRAC_PI_2);
        p = hub + (p - hub).rot(turn);
        d = d.rot(turn);
        if turn < FRAC_PI_2 {
            break;
        }
        s -= BEND * FRAC_PI_2;
    }
    (p, d)
}
fn scene(m: &mut Mesh, _: &mut Mesh, s: &State, t: f32) {
    // His private railway, around the whole square.
    const ROUND: f32 = 2. * (18. + 16.) + 4. * 4. * FRAC_PI_2;
    let n = 112;
    let at = |i: usize| {
        let (p, d) = track((i % n) as f32 * ROUND / n as f32);
        (p * SCALE, V(-d.1, d.0))
    };
    for i in 0..n {
        let ((a, side), (b, next)) = (at(i), at(i + 1));
        m.oriented(pt(a, 0.05), [2.5, 0.06, 0.4], 0x5a4030, side);
        for k in [-0.8, 0.8] {
            m.line(a + side * k, b + next * k, 0.13, 0.14, 0xb9c4cc);
        }
    }
    let Some(c) = &s.coop else { return };
    if let Some(p) = s.players.iter().find(|p| p.role.is_target() && p.dead == 0) {
        board(m, p.p, c.goal, t);
    }
}
/// The departures board. Every train is late until the squad fixes it.
fn board(m: &mut Mesh, q: V, goal: u32, t: f32) {
    let f = V(-0.6, 0.8);
    let along = V(0.8, 0.6);
    for s in [-3.2, 3.2] {
        m.oriented(pt(q + along * s, 2.5), [0.3, 5., 0.3], 0x35635e, f);
        m.oriented(pt(q + along * s, 0.15), [0.8, 0.3, 0.8], BRASS, f);
    }
    m.oriented(pt(q, 3.35), [0.42, 3.5, 6.9], 0x10151c, f);
    m.oriented(pt(q, 5.15), [0.6, 0.18, 7.2], BRASS, f);
    m.oriented(pt(q, 1.6), [0.6, 0.18, 7.2], BRASS, f);
    let done = (goal * 3 / 100) as usize;
    for (side, along) in [(f, along), (f * -1., along * -1.)] {
        let at = |x: f32, y: f32| pt(q + side * 0.24 + along * x, y);
        lettering(m, at(0., 4.6), along, "DEPARTURES", 0.08, 0xffb038);
        for (i, name) in ["UTOPIA", "BREAD", "GLORY"].into_iter().enumerate() {
            let y = 3.72 - i as f32 * 0.8;
            // Left and right columns, by the middle of each word.
            let left = -3.1 + name.len() as f32 * 0.2;
            lettering(m, at(left, y), along, name, 0.066, 0xfff0c8);
            let (word, k) = if i < done {
                ("ON TIME", 0x4dff7a)
            } else if i == done && goal > 0 && (t * 3.).fract() < 0.5 {
                ("ON TIME", 0xffb038)
            } else {
                ("LATE", 0xff3a30)
            };
            lettering(
                m,
                at(3.2 - word.len() as f32 * 0.2, y),
                along,
                word,
                0.066,
                k,
            );
        }
    }
    m.glow(|m| {
        m.ring(q, 0.1, HOLD, 0.12, 0x4dff7a, 64);
        m.ring(q, 0.1, HOLD * goal as f32 / 100., 0.066, 0xffcf30, 48);
    });
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match b.style {
        1 => train(m, puffs, b, u, t),
        2 => ticket(m, b, u),
        3 => {
            // Steam rushes out to the edge.
            for i in 0..32 {
                let a = i as f32 * 2.4;
                let (far, k) = if u < 1. {
                    (1.5 + (t * 3. + i as f32 * 0.31).fract() * 1.5 * u, 0.3)
                } else {
                    (
                        b.size * (u - 1.).sqrt() * (0.55 + 0.45 * (i as f32 * 0.37).fract()),
                        1.1 * (2. - u),
                    )
                };
                particle(
                    puffs,
                    b.end + V(far, 0.).rot(a),
                    0.8,
                    0.8 + (u - 1.).max(0.),
                    k,
                    0.,
                );
            }
        }
        _ => {
            // Frost creeps in, then icicles shoot up.
            for i in 0..18 {
                let far = b.size * (0.25 + 0.7 * (i as f32 * 0.618).fract());
                let q = b.end + V(far, 0.).rot(i as f32 * 2.4);
                let tall = if u < 1. { 0.06 } else { 1.5 * (2. - u) }
                    * (0.6 + 0.4 * (i as f32).sin().abs());
                let up = Pose::stand(q, b.end_h, V(1., 0.));
                m.glow(|m| {
                    tube(
                        m,
                        &up,
                        [0.; 3],
                        [0.1, 0., tall + 0.05],
                        0.2,
                        0.02,
                        0x8fdcff,
                        5,
                    )
                });
            }
        }
    }
}
/// First the rails, the horn and the headlight. Then the train that never arrived.
fn train(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let (len, dir) = (lane.len(), lane.unit());
    let side = V(-dir.1, dir.0);
    let fade = u.min(1.);
    m.glow(|m| {
        for k in [-0.9, 0.9] {
            m.line(b.p + side * k, b.end + side * k, 0.16, 0.12, GHOST);
        }
    });
    let n = (len / 2.2) as usize;
    for i in 0..n {
        let x = (i as f32 + 0.5) * len / n as f32;
        // Sleepers appear from the far end, the way the train will come.
        if x < len * fade * 1.4 {
            m.line(
                b.p + dir * x - side * 1.4,
                b.p + dir * x + side * 1.4,
                0.13,
                0.4,
                0x3f7f7a,
            );
        }
        // Arrows run the same way.
        if i % 3 == 0 && u < 1. {
            let run = b.p + dir * ((x + t * 14.) % len);
            for s in [-1., 1.] {
                m.glow(|m| {
                    m.line(
                        run + side * (s * 1.1) - dir * 0.9,
                        run,
                        0.19,
                        0.26,
                        0xffcf30,
                    )
                });
            }
        }
    }
    const LONG: f32 = 24.;
    let front = if u < 1. {
        fade * 3.5
    } else {
        3.5 + (len + LONG) * (u - 1.)
    };
    // The headlight grows while it waits.
    let lamp = b.p + dir * front;
    if (0. ..len).contains(&front) {
        particle(puffs, lamp, 2., 1.2 + fade * 1.6, 0.6 + 0.5 * fade, SPARK);
    }
    for car in 0..4 {
        let x = front - 3. - car as f32 * 6.;
        if x < 0.5 || x > len {
            continue;
        }
        let pose = Pose::stand(b.p + dir * x, 0.1, dir);
        let c = &pose;
        const DEEP: u32 = 0x1d4a55;
        const PALE: u32 = 0xc9fff0;
        if car == 0 {
            tube(m, c, [-1.2, 0., 1.7], [2.6, 0., 1.7], 1.15, 1.15, PALE, 14);
            m.glow(|m| {
                tube(m, c, [2.62, 0., 1.7], [2.75, 0., 1.7], 0.95, 0.9, GHOST, 14);
                tube(
                    m,
                    c,
                    [2.75, 0., 2.],
                    [2.85, 0., 2.],
                    0.42,
                    0.42,
                    0xffffe0,
                    10,
                );
            });
            // A hollow grin under the lamp.
            slab(m, c, [2.8, 0., 1.2], [0.08, 1., 0.22], DEEP);
            tube(m, c, [1.7, 0., 2.7], [1.7, 0., 4.], 0.35, 0.65, DEEP, 10);
            slab(m, c, [-2., 0., 2.], [1.6, 2.6, 3.2], PALE);
            m.glow(|m| slab(m, c, [-2., 0., 3.7], [2., 3., 0.2], 0x58c9b4));
            for i in -2..=2 {
                let y = i as f32 * 0.45;
                tube(
                    m,
                    c,
                    [2.5, y, 0.9],
                    [3.7 - y.abs() * 0.6, y, 0.1],
                    0.13,
                    0.1,
                    GHOST,
                    4,
                );
            }
        } else {
            slab(m, c, [0., 0., 2.], [5.4, 2.6, 2.6], PALE);
            m.glow(|m| slab(m, c, [0., 0., 3.4], [5.6, 2.9, 0.25], 0x58c9b4));
            for i in -2..=2 {
                let w = i as f32;
                slab(m, c, [w, 0., 2.3], [0.7, 2.66, 0.9], DEEP);
                // Passengers who are still waiting.
                m.glow(|m| slab(m, c, [w, 0., 2.15], [0.34, 2.72, 0.5], 0xd8fff2));
            }
        }
        slab(m, c, [0., 0., 0.5], [5., 2., 0.5], DEEP);
        for s in [-1., 1.] {
            particle(puffs, b.p + dir * (x - 1.) + side * s, 0.8, 1.3, 0.5, 0.);
        }
    }
}
/// A ticket the size of a carpet, and the punch that is coming down on it.
fn ticket(m: &mut Mesh, b: &Shot, u: f32) {
    let q = b.end;
    let f = V(0.8, 0.6);
    let y = b.end_h + 0.06;
    let r = b.size;
    m.oriented(pt(q, y), [r * 1.75, 0.03, r * 0.95], 0xf7e2a4, f);
    let side = V(-f.1, f.0);
    for s in [-1., 1.] {
        let edge = side * (s * r * 0.38);
        m.line(
            q + edge - f * (r * 0.8),
            q + edge + f * (r * 0.8),
            y + 0.03,
            0.1,
            RED,
        );
        for i in -2..=2 {
            let stub = q + f * (s * r * 0.62) + side * (i as f32 * r * 0.15);
            m.oriented(pt(stub, y + 0.02), [0.22, 0.02, 0.14], RED, f);
        }
    }
    if u >= 1. {
        m.drum(q, y + 0.02, 0.03, 0.95, 0x15161b, 20);
    }
    let h = if u < 1. {
        9. * (1. - u * u * u)
    } else {
        7. * (u - 1.).powi(2)
    } + b.end_h;
    m.drum(q, h, 1.6, 0.92, 0xb9c4cc, 20);
    m.drum(q, h + 1.6, 0.5, 1.5, RED, 20);
    m.drum(q, h + 2.1, 0.9, 0.5, 0x20262e, 12);
}
