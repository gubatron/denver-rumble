use super::*;
use crate::render::comrade::{fist, print};
use std::f32::consts::{PI, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    scene,
    blow,
    warn: 0xff2a50,
    ..PLAIN
};
// Must match the numbers in the server's stage of the same name.
const SHOUT: u32 = 1;
const FRAME: u32 = 2;
const POINT: u32 = 3;
const SPIKE: u32 = 4;
const BROOM: u32 = 5;
const STAMP: u32 = 6;
const SPACE: u32 = 7;

const RED: u32 = 0xe01f2d;
const WINE: u32 = 0x5a0d1c;
const CREAM: u32 = 0xfff3dc;
const INK: u32 = 0x15161c;
const GILT: u32 = 0xe0a92f;
const GILT_DARK: u32 = 0x8f6216;
/// Brighter and bluer than the plaza, so that it stands out on gray stone.
const TITANIUM: [u32; 3] = [0xe9f3ff, 0xa9c0dc, 0x5f7ba6];

/// Ten rows of ten pixels, for `print`.
pub(super) const STAR: [u16; 10] = [
    0b0000110000,
    0b0000110000,
    0b0001111000,
    0b1111111111,
    0b0111111110,
    0b0011111100,
    0b0011111100,
    0b0111111110,
    0b0111001110,
    0b1100000011,
];
fn along(a: Pt, b: Pt, u: f32) -> Pt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}
/// A round or many-sided bar from `a` to `b` in the space of `p`, as wide as
/// `ra` and `rb` at its ends.
pub(super) fn rod(
    m: &mut Mesh,
    p: &Pose,
    (a, ra): (Pt, f32),
    (b, rb): (Pt, f32),
    k: u32,
    n: usize,
) {
    let d = V(b[0] - a[0], b[1] - a[1]);
    let up = b[2] - a[2];
    // Two directions across the bar: one level, one square to both.
    let level = if d.len() > 0.001 { d.unit() } else { V(1., 0.) };
    let side = [-level.1, level.0, 0.];
    let long = d.len().hypot(up).max(0.001);
    let (flat, rise) = (d.len() / long, up / long);
    let over = [-level.0 * rise, -level.1 * rise, flat];
    let at = |c: Pt, r: f32, i: usize| {
        let (sin, cos) = (i as f32 * TAU / n as f32).sin_cos();
        p.point(std::array::from_fn(|j| {
            c[j] + side[j] * cos * r + over[j] * sin * r
        }))
    };
    for i in 0..n {
        let edge = [
            at(a, ra, i),
            at(a, ra, i + 1),
            at(b, rb, i + 1),
            at(b, rb, i),
        ];
        m.quad(edge, k, 1.);
        for (c, r, u) in [(a, ra, 0), (b, rb, 1)] {
            if r > 0.02 {
                let (e, f) = if u == 0 {
                    (edge[0], edge[1])
                } else {
                    (edge[3], edge[2])
                };
                m.tri(p.point(c), e, f, k, 1.);
            }
        }
    }
}
/// A splinter of titanium: thickest a third of the way up, and sharp.
fn splinter(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, w: f32, k: u32) {
    let mid = along(a, b, 0.3);
    rod(m, p, (a, w * 0.45), (mid, w), k, 4);
    rod(m, p, (mid, w), (b, 0.), k, 4);
}
/// A flat patch facing forward or, with a negative `x`, backward.
fn tile(m: &mut Mesh, p: &Pose, x: f32, y: (f32, f32), z: (f32, f32), k: u32) {
    let q = [(y.0, z.0), (y.1, z.0), (y.1, z.1), (y.0, z.1)];
    m.quad(q.map(|(y, z)| p.point([x, y, z])), k, 1.);
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => sessionist(m, puffs, p, act),
        Role::Elite(_) => heads(m, puffs, p, act),
        Role::Minion(_) => canvas(m, p, act),
        Role::Target(_) => painting(m, puffs, p, act.t),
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
/// A crown of titanium shards on four sharp legs, and in the middle a mouth
/// that is nothing but megaphone.
fn sessionist(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let gone = fallen(p);
    let burst = (gone * 3.).min(1.);
    let shouting = p.load > 0 && p.dead == 0;
    let step = if p.moving && p.dead == 0 { 1. } else { 0. };
    let bob = 0.1 * (t * 3.).sin() + step * 0.12 * (t * 9.).sin().abs();
    let root = Pose::stand(p.p, p.height, p.dir).pitch(-1.3 * gone.powi(2));
    // Leaning back for breath, then forward to shout.
    let body = root
        .of(Pose::at(0., 0., 2.7 + bob - gone * 1.2))
        .pitch(if shouting {
            0.1 * (t * 34.).sin() * 0.6 - 0.08
        } else {
            0.05
        });
    // Four legs step in pairs.
    for (i, (x, y)) in [(1.25, 1.2), (-1.25, 1.2), (-1.25, -1.2), (1.25, -1.2)]
        .into_iter()
        .enumerate()
    {
        let swing = t * 9. + (i % 2) as f32 * PI;
        let (reach, lift) = (0.4 * swing.sin() * step, 0.45 * swing.cos().max(0.) * step);
        let hip = [x * 0.35, y * 0.4, 2.4 + bob - gone];
        let knee = [x * 1.1 + reach * 0.5, y * 1.15, 2.05 + lift - gone];
        let toe = [x * 1.25 + reach, y * 1.3 * (1. + burst * 0.5), lift];
        oval(m, &root, knee, [0.73; 3], paint(0x27212b));
        let hinge = root.of(Pose {
            o: knee,
            ..Pose::HOME
        }
        .yaw(y.atan2(x)));
        for (depth, w, k) in [
            (0.26, 0.58, GILT_DARK),
            (0.325, 0.41, INK),
            (0.37, 0.232, GILT),
        ] {
            cast(
                m,
                &hinge,
                Model::BILLET,
                [depth, 0., 0.],
                [0.114, w, w],
                paint(k),
            );
        }
        rod(m, &root, (hip, 0.24), (knee, 0.3), paint(TITANIUM[2]), 4);
        splinter(
            m,
            &root,
            along(knee, toe, -0.18),
            toe,
            0.34,
            paint(TITANIUM[i % 2]),
        );
    }
    // The heart of it, cut like a gem.
    rod(
        m,
        &body,
        ([0., 0., -1.1], 0.25),
        ([0., 0., 0.], 1.05),
        paint(TITANIUM[2]),
        6,
    );
    rod(
        m,
        &body,
        ([0., 0., 0.], 1.05),
        ([-0.2, 0., 1.2], 0.45),
        paint(TITANIUM[1]),
        6,
    );
    // The crown. It fans out behind the mouth and bristles when it shouts.
    let bristle = if shouting {
        0.12 * (t * 40.).sin() + 0.18
    } else {
        0.
    };
    for i in 0..11 {
        let a = (i as f32 - 5.) * 0.34;
        let long = [2.5, 1.75, 2.2][i % 3] + bristle + burst * 1.2;
        let out = 0.5 + burst * 1.4;
        let back = -0.35 - 0.12 * (i % 2) as f32;
        let (sin, cos) = a.sin_cos();
        let plate = body.of(
            Pose::at(back - 0.28, sin * (out + 0.53), 0.35 + cos * (out + 0.53))
                .roll(-a)
                .pitch(-0.32),
        );
        cast(
            m,
            &plate,
            Model::BILLET,
            [0.; 3],
            [0.54, 0.552, 0.635],
            paint(0x3e4859),
        );
        cast(
            m,
            &plate,
            Model::BILLET,
            [0., 0., 0.143],
            [0.553, 0.563, 0.087],
            paint(0xb08751),
        );
        oval(
            m,
            &plate,
            [0.27, 0., 0.],
            [0.088, 0.127, 0.127],
            paint(GILT),
        );
        splinter(
            m,
            &body,
            [back, sin * out, 0.35 + cos * out],
            [back - 0.75, sin * (out + long), 0.35 + cos * (out + long)],
            0.42,
            paint(if i % 4 == 1 { RED } else { TITANIUM[i % 3] }),
        );
    }
    // The megaphone: red horn, cream stripe and lip, a dark throat and a tongue.
    let wide = if shouting {
        1.5 + 0.1 * (t * 34.).sin()
    } else {
        1.32
    };
    let horn = body.of(Pose::at(0.35, 0., 0.15)).pitch(0.1);
    let (back, mid, lip) = ([0., 0., 0.], [1.1, 0., 0.], [2., 0., 0.]);
    rod(m, &horn, ([-0.3, 0., 0.], 0.5), (back, 0.5), paint(INK), 16);
    rod(m, &horn, (back, 0.42), (mid, 0.78), paint(RED), 18);
    rod(
        m,
        &horn,
        (mid, 0.8),
        ([1.32, 0., 0.], 0.92),
        paint(CREAM),
        18,
    );
    rod(m, &horn, ([1.32, 0., 0.], 0.9), (lip, wide), paint(RED), 18);
    rod(
        m,
        &horn,
        (lip, wide + 0.1),
        ([2.14, 0., 0.], wide + 0.1),
        paint(CREAM),
        18,
    );
    // The throat is painted on the lid of the horn, ring in ring.
    for (x, r, k) in [(2.16, wide - 0.08, WINE), (2.18, wide * 0.55, 0x2a0610)] {
        rod(
            m,
            &horn,
            ([x - 0.01, 0., 0.], r),
            ([x, 0., 0.], r),
            paint(k),
            18,
        );
    }
    if shouting {
        let glow = wide * (0.25 + 0.2 * (t * 17.).sin().abs());
        m.glow(|m| {
            rod(
                m,
                &horn,
                ([2.18, 0., 0.], glow),
                ([2.21, 0., 0.], glow),
                0xffb52e,
                14,
            )
        });
    }
    // Riveted rim, with a second set of needle teeth inside the bell.
    for i in 0..18 {
        let rim = horn.roll(i as f32 * TAU / 18.);
        oval(
            m,
            &rim,
            [2.147, 0., wide + 0.012],
            [0.117; 3],
            paint(0x885433),
        );
        if i % 3 != 0 {
            splinter(
                m,
                &rim,
                [2.19, 0., wide * 0.89],
                [2.297, 0., wide * 0.61],
                0.097,
                paint(0xdab694),
            );
        }
    }
    // Teeth above, tongue below.
    for y in [-0.6, -0.2, 0.2, 0.6] {
        let drop = (wide * wide - y * y).max(0.).sqrt();
        tailor(
            m,
            &horn,
            [2.2, y, drop - 0.26],
            [0.14, 0.34, 0.4],
            paint(CREAM),
        );
    }
    let lick = if shouting { 0.12 * (t * 30.).sin() } else { 0. };
    oval(
        m,
        &horn.pitch(0.25),
        [2.1, 0., -wide * 0.42 + lick - 0.05],
        [0.75, 0.85, 0.2],
        paint(0xb63653),
    );
    // Two furious eyes ride on top.
    for s in [-1., 1.] {
        let eye = body.of(Pose::at(1.15, s * 0.52, 1.42));
        oval(
            m,
            &eye,
            [-0.149, 0., 0.],
            [0.865, 1.043, 1.002],
            paint(0x372330),
        );
        oval(
            m,
            &eye,
            [0.056, 0., 0.],
            [0.615, 0.845, 0.832],
            paint(0xffd7a3),
        );
        let look = 0.1 * (t * 1.7).sin();
        oval(
            m,
            &eye,
            [0.317, look, -0.06],
            [0.154, 0.436, 0.47],
            paint(0x8e2616),
        );
        oval(
            m,
            &eye,
            [0.39, look, -0.06],
            [0.082, 0.132, 0.416],
            paint(INK),
        );
        oval(
            m,
            &eye,
            [0.436, look + 0.024, 0.062],
            [0.066; 3],
            paint(CREAM),
        );
        slab(
            m,
            &eye.roll(s * 0.5),
            [0.1, 0., 0.42],
            [0.6, 1.05, 0.24],
            paint(INK),
        );
    }
    // One arm points at whoever is to blame. The other wears the armband.
    let aim = if shouting {
        0.9
    } else {
        0.25 + 0.1 * (t * 2.).sin()
    };
    let (sh, el) = ([0., -1., 0.2], [0.55, -1.9, 0.1 + aim * 0.5]);
    rod(m, &body, (sh, 0.26), (el, 0.3), paint(TITANIUM[1]), 5);
    splinter(
        m,
        &body,
        el,
        [2.3, -2., 0.2 + aim],
        0.32,
        paint(TITANIUM[0]),
    );
    let (sh, el) = ([0., 1., 0.2], [0.2, 2., 0.5]);
    let hand = [0.5, 2.3, 2.1 + 0.25 * (t * 5.).sin()];
    rod(m, &body, (sh, 0.26), (el, 0.32), paint(TITANIUM[1]), 5);
    splinter(m, &body, el, hand, 0.36, paint(TITANIUM[0]));
    rod(
        m,
        &body,
        (along(sh, el, 0.35), 0.44),
        (along(sh, el, 0.85), 0.46),
        paint(RED),
        8,
    );
    // The same fist on its back, for those behind it.
    slab(m, &body, [-0.95, 0., 0.3], [0.12, 1.3, 1.4], paint(RED));
    print(m, &body, -1.02, 0.3, 1.1, &STAR, 0xffd23c);
    if p.dead > 0 {
        for i in 0..5 {
            let a = V(1.6 * (0.4 + gone), 0.).rot(i as f32 * 1.3);
            puff(puffs, p.p + a, 0.5 + gone, 0.9, 0.5 * (1. - gone));
        }
    }
}
/// Two old outlaws, or what is left of them: heads, hats and bad manners.
fn heads(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let gone = fallen(p);
    let side = V(-p.dir.1, p.dir.0);
    // They like an audience, so they half turn to the camera.
    let look = (p.dir + V(-0.6, 0.8) * 1.4).unit();
    for (n, s) in [(0, -1.), (1, 1.)] {
        // They jostle for the lead and never stop chattering.
        let a = t * 2.4 + n as f32 * PI;
        let q = p.p + side * (s * 0.85 + a.cos() * 0.2) + p.dir * (a.sin() * 0.5);
        let h = p.height + 0.35 + 0.22 * (t * 3.1 + s).sin();
        let head = Pose::stand(q, h * (1. - gone) + 0.1, look)
            .yaw(0.25 * (t * 2. + s).sin())
            .pitch(-0.5)
            .roll(s * 0.12 + gone * 5.)
            .grow(1.2 * (1. - gone * 0.6));
        let skin = paint([0xc5a26f, 0xb68089][n]);
        let shade = paint([0x784735, 0x6b2b46][n]);
        let jaw = 0.13 * (t * 13. + s).sin().abs();
        oval(m, &head, [0., 0., 0.82], [0.854, 0.842, 0.74], skin);
        slab(m, &head, [0.06, 0., 0.42 - jaw], [0.62, 0.62, 0.2], skin);
        slab(m, &head, [0.1, 0., 0.5], [0.5, 0.52, 0.12], INK);
        slab(m, &head, [0.42, 0., 0.74], [0.16, 0.18, 0.2], shade);
        for side in [-1., 1.] {
            let cheek = head.of(Pose::at(0.305, side * 0.214, 0.664).roll(side * 0.32));
            oval(m, &cheek, [0.; 3], [0.193, 0.289, 0.144], shade);
            for i in 0..3 {
                let tooth = head.of(Pose::at(0.337, side * (0.042 + 0.079 * i as f32), 0.524));
                tailor(m, &tooth, [0.; 3], [0.092, 0.072, 0.117], paint(0xedd9b2));
            }
        }
        // A wisp instead of a neck.
        let sway = 0.25 * (t * 4. + s).sin();
        rod(
            m,
            &head,
            ([-0.05, 0., 0.34], 0.27),
            ([-0.7, sway, -0.3], 0.),
            shade,
            7,
        );
        for y in [-0.19, 0.19] {
            slab(m, &head, [0.37, y, 0.88], [0.04, 0.3, 0.26], INK);
            m.glow(|m| slab(m, &head, [0.4, y, 0.88], [0.04, 0.16, 0.16], 0xffe14a));
        }
        let hair = paint([0x2b2320, 0xd8dee4][n]);
        if n == 0 {
            for y in [-1., 1.] {
                let tip = head.of(Pose::at(0.42, y * 0.2, 0.62)).roll(y * 0.35);
                slab(m, &tip, [0., 0., 0.], [0.12, 0.42, 0.12], hair);
            }
        } else {
            slab(m, &head, [0.22, 0., 0.24 - jaw], [0.42, 0.56, 0.42], hair);
            slab(m, &head, [0.4, 0., 0.61], [0.1, 0.5, 0.1], hair);
        }
        slab(m, &head, [-0.24, 0., 0.78], [0.36, 0.84, 0.5], hair);
        // Ten-gallon hats, pushed back so that the faces show.
        let felt = paint([0x7a4a22, 0x2c2834][n]);
        let hat = head.of(Pose::at(-0.22, 0., 1.14)).pitch(-0.3);
        rod(
            m,
            &hat,
            ([0., 0., 0.], 0.54),
            ([0., 0., 0.08], 0.57),
            felt,
            14,
        );
        for y in [-1., 1.] {
            slab(m, &hat, [0., y * 0.54, 0.12], [0.7, 0.13, 0.18], felt);
        }
        rod(
            m,
            &hat,
            ([0., 0., 0.08], 0.36),
            ([0., 0., 0.56], 0.28),
            felt,
            10,
        );
        rod(
            m,
            &hat,
            ([0., 0., 0.08], 0.38),
            ([0., 0., 0.2], 0.37),
            paint(RED),
            10,
        );
        for i in 0..3 {
            let u = (t * 1.1 + i as f32 / 3. + n as f32 * 0.5).fract();
            puff(
                puffs,
                q - p.dir * (0.4 + u * 1.5),
                h + 0.4,
                0.34 + u * 0.3,
                0.34 * (1. - u),
            );
        }
    }
    if p.dead == 0 {
        m.ring(p.p, 0.06, 1.05 + 0.08 * (t * 4.).sin(), 0.06, 0x7dffd0, 28);
    }
}
/// A heroic portrait on two legs. The hero in it has had enough.
fn canvas(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.7;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let gone = fallen(p);
    let run = if p.dead == 0 { (t * 13.).sin() } else { 0. };
    let root = Pose::stand(p.p, p.height, p.dir).pitch(-1.45 * (gone * 2.5).min(1.));
    for s in [-1., 1.] {
        let x = run * s * 0.36;
        rod(
            m,
            &root,
            ([0., s * 0.26, 0.7], 0.09),
            ([x, s * 0.28, 0.12], 0.08),
            paint(0x3a2a20),
            6,
        );
        slab(
            m,
            &root,
            [x + 0.08, s * 0.28, 0.08],
            [0.36, 0.2, 0.16],
            paint(INK),
        );
    }
    let frame = root
        .of(Pose::at(0., 0., 1.28 + 0.07 * run.abs()))
        .roll(run * 0.1)
        .pitch(-0.16);
    slab(
        m,
        &frame,
        [0., 0., 0.],
        [0.08, 1.05, 1.25],
        paint([0x961b21, 0x4a1e3c, 0x612e19][p.id as usize % 3]),
    );
    for s in [-1., 1.] {
        slab(
            m,
            &frame,
            [0., s * 0.58, 0.],
            [0.2, 0.17, 1.46],
            paint(GILT),
        );
        slab(
            m,
            &frame,
            [0., 0., s * 0.68],
            [0.2, 1.33, 0.17],
            paint(GILT),
        );
        slab(
            m,
            &frame,
            [0.02, s * 0.5, 0.],
            [0.2, 0.05, 1.26],
            paint(GILT_DARK),
        );
        slab(
            m,
            &frame,
            [0.02, 0., s * 0.6],
            [0.2, 1.04, 0.05],
            paint(GILT_DARK),
        );
    }
    for side in [-1., 1.] {
        for z in [-0.607, 0.607] {
            let corner = frame.of(Pose::at(0.124, side * 0.544, z).pitch(1.57));
            cast(
                m,
                &corner,
                Model::BILLET,
                [0.; 3],
                [0.194, 0.194, 0.055],
                paint(GILT_DARK),
            );
            oval(m, &corner, [0., 0., 0.023], [0.118; 3], paint(GILT));
        }
        for i in -3..=3 {
            let bead = frame.of(Pose::at(0.115, side * 0.582, 0.134 * i as f32).roll(0.44));
            tailor(m, &bead, [0.; 3], [0.063, 0.067, 0.106], paint(0xb86a31));
        }
    }
    // Rays, a cap, a scowl and a set of real teeth.
    for i in -2..=2 {
        let y = i as f32 * 0.2;
        tile(
            m,
            &frame,
            0.05,
            (y * 0.5 - 0.03, y * 0.5 + 0.04),
            (-0.55, 0.55),
            paint(0xf4c13a),
        );
    }
    slab(
        m,
        &frame,
        [0.06, 0., 0.02],
        [0.1, 0.56, 0.66],
        paint(0xf0b890),
    );
    slab(
        m,
        &frame,
        [0.08, 0., 0.42],
        [0.12, 0.66, 0.18],
        paint(0x35507a),
    );

    for s in [-1., 1.] {
        slab(
            m,
            &frame,
            [0.12, s * 0.14, 0.13],
            [0.03, 0.2, 0.2],
            paint(0xffffff),
        );
        slab(m, &frame, [0.14, s * 0.11, 0.1], [0.03, 0.09, 0.1], INK);
        let brow = frame.of(Pose::at(0.15, s * 0.15, 0.26)).roll(s * 0.45);
        slab(m, &brow, [0., 0., 0.], [0.06, 0.26, 0.08], INK);
    }
    let bite = 0.06 * (t * 11.).sin().abs();
    slab(m, &frame, [0.12, 0., -0.2], [0.06, 0.44, 0.16 + bite], INK);
    for i in 0..4 {
        let y = (i as f32 - 1.5) * 0.105;
        slab(
            m,
            &frame,
            [0.17, y, -0.14 + bite * 0.5],
            [0.05, 0.08, 0.08],
            CREAM,
        );
        slab(
            m,
            &frame,
            [0.17, y, -0.27 - bite * 0.5],
            [0.05, 0.08, 0.08],
            CREAM,
        );
    }
    // The back of a canvas.
    tile(m, &frame, -0.05, (-0.5, 0.5), (-0.6, 0.6), paint(0xcdb48a));
    slab(
        m,
        &frame,
        [-0.07, 0., 0.],
        [0.05, 0.12, 1.2],
        paint(0x8a6a44),
    );
    print(m, &frame, -0.11, 0., 0.7, &STAR, RED);
}
/// A masterpiece on an easel, waiting to be carried home.
fn painting(m: &mut Mesh, puffs: &mut Mesh, p: &Player, t: f32) {
    let face = V(-0.6, 0.8);
    let root = Pose::stand(p.p, p.height, face);
    for s in [-1., 1.] {
        rod(
            m,
            &root,
            ([0.35, s * 0.75, 0.], 0.07),
            ([-0.12, s * 0.12, 2.9], 0.06),
            0x7a4a24,
            6,
        );
    }
    rod(
        m,
        &root,
        ([-0.9, 0., 0.], 0.07),
        ([-0.12, 0., 2.8], 0.06),
        0x7a4a24,
        6,
    );
    slab(m, &root, [0.24, 0., 0.86], [0.3, 1.9, 0.12], 0x7a4a24);
    let art = root.of(Pose::at(0.22, 0., 1.75)).pitch(-0.12);
    slab(m, &art, [0., 0., 0.], [0.1, 2., 1.5], 0xf0ece0);
    for s in [-1., 1.] {
        slab(m, &art, [0.04, s * 1.02, 0.], [0.24, 0.22, 1.78], GILT);
        slab(m, &art, [0.04, 0., s * 0.78], [0.24, 2.26, 0.22], GILT);
        for z in [-1., 1.] {
            slab(
                m,
                &art,
                [0.08, s * 1.02, z * 0.78],
                [0.28, 0.32, 0.32],
                0xf6cf62,
            );
        }
    }
    let mut dab = |y: (f32, f32), z: (f32, f32), layer: i32, k: u32| {
        tile(m, &art, 0.06 + layer as f32 * 0.012, y, z, k);
    };
    match p.id % 5 {
        // Sunset over the plains, a columbine, a bison, waves, and a modern one.
        0 => {
            dab((-0.92, 0.92), (-0.68, 0.68), 0, 0xf08a3c);
            dab((-0.92, 0.92), (0.2, 0.68), 1, 0x8f4b9a);
            dab((-0.25, 0.25), (-0.15, 0.35), 2, 0xffe27a);
            dab((-0.92, 0.92), (-0.68, -0.15), 3, 0x3c5a34);
        }
        1 => {
            dab((-0.92, 0.92), (-0.68, 0.68), 0, 0xe9e2c8);
            dab((-0.04, 0.04), (-0.68, 0.1), 1, 0x3f7a3a);
            dab((-0.5, 0.5), (0., 0.3), 2, 0x6a58d6);
            dab((-0.16, 0.16), (-0.18, 0.52), 2, 0x6a58d6);
            dab((-0.2, 0.2), (0.02, 0.3), 3, 0xffffff);
            dab((-0.08, 0.08), (0.08, 0.22), 4, 0xffd23c);
        }
        2 => {
            dab((-0.92, 0.92), (-0.68, 0.68), 0, 0x8ec4e8);
            dab((-0.92, 0.92), (-0.68, -0.3), 1, 0xd8b04a);
            dab((-0.5, 0.45), (-0.3, 0.2), 2, 0x5b3a22);
            dab((0.05, 0.6), (-0.25, 0.4), 3, 0x3c2415);
            dab((-0.45, -0.32), (-0.55, -0.2), 2, 0x3c2415);
            dab((0.2, 0.33), (-0.55, -0.2), 2, 0x3c2415);
            dab((0.55, 0.68), (0.2, 0.32), 4, 0xf4ead2);
        }
        3 => {
            dab((-0.92, 0.92), (-0.68, 0.68), 0, 0xf2e6c0);
            for i in 0..4 {
                let z = 0.2 - i as f32 * 0.22;
                dab((-0.92, 0.92), (z - 0.22, z), 1, [0x1f5fa8, 0x3f8fd0][i % 2]);
            }
            dab((-0.8, -0.1), (0.1, 0.45), 2, 0xffffff);
            dab((0.45, 0.72), (0.32, 0.56), 1, RED);
        }
        _ => {
            dab((-0.92, 0.92), (-0.68, 0.68), 0, 0xf6f2e6);
            dab((-0.92, -0.2), (0., 0.68), 1, RED);
            dab((0.3, 0.92), (-0.68, -0.2), 1, 0x1f5fd0);
            dab((-0.2, 0.3), (-0.68, -0.2), 1, 0xffd23c);
            for (y, z) in [
                ((-0.24, -0.16), (-0.68, 0.68)),
                ((0.27, 0.34), (-0.68, 0.68)),
            ] {
                dab(y, z, 2, INK);
            }
            dab((-0.92, 0.92), (-0.24, -0.16), 2, INK);
        }
    }
    // Somebody nationalized it.
    slab(
        m,
        &art.roll(-0.3),
        [0.14, 0.5, -0.55],
        [0.03, 0.66, 0.3],
        RED,
    );
    fist(
        m,
        &art.roll(-0.3).of(Pose::at(0., 0.5, 0.)),
        0.17,
        -0.55,
        0.28,
        0xffd23c,
    );
    let pulse = 0.12 * (t * 4.).sin();
    m.glow(|m| {
        m.ring(p.p, 0.08, COLLECT + pulse, 0.12, 0xffd84a, 40);
        // An arrow overhead, since the pictures face one way only.
        let y = 3.5 + pulse;
        rod(
            m,
            &root,
            ([-0.12, 0., y + 0.5], 0.26),
            ([-0.12, 0., y], 0.),
            0xffd84a,
            4,
        );
    });
    for i in 0..4 {
        let u = (t * 0.5 + i as f32 * 0.25).fract();
        let a = V(1.4, 0.).rot(i as f32 * 1.9 + t * 0.6);
        particle(puffs, p.p + a, 0.3 + u * 2.6, 0.22, 0.8 * (1. - u), SPARK);
    }
}
/// The takeover left its colors on the great gilded frame.
fn scene(m: &mut Mesh, _: &mut Mesh, _: &State, t: f32) {
    for s in [-1., 1.] {
        for z in [-1., 1.] {
            let at = V(s * 4.2 * SCALE, SCALE + z * 1.05);
            let cloth = Pose::stand(at, 0., V(0., z)).pitch(0.03 * (t * 1.6 + s).sin());
            slab(m, &cloth, [0., 0., 2.7], [0.06, 1.2, 3.1], RED);
            slab(m, &cloth, [0., 0., 4.3], [0.14, 1.5, 0.14], INK);
            print(m, &cloth, 0.05, 2.9, 0.95, &STAR, 0xffd23c);
        }
    }
}
/// A red sleeve with a white glove. The finger ends at height `h`.
fn finger(m: &mut Mesh, q: V, h: f32) {
    let hand = Pose::stand(q, h, V(-0.6, 0.8));
    rod(
        m,
        &hand,
        ([0., 0., 0.], 0.16),
        ([0., 0., 0.95], 0.2),
        CREAM,
        7,
    );
    slab(m, &hand, [0., 0.08, 1.3], [0.55, 0.85, 0.75], CREAM);
    for i in 0..3 {
        slab(
            m,
            &hand,
            [0.2, 0.42 - i as f32 * 0.27 - 0.24, 1.05],
            [0.34, 0.22, 0.34],
            0xe6d8bd,
        );
    }
    rod(
        m,
        &hand,
        ([0., 0.05, 1.65], 0.44),
        ([0., 0.05, 2.7], 0.5),
        RED,
        8,
    );
}
/// `u` runs from 0 to 1 until it strikes, then to 2.
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let after = (u - 1.).max(0.);
    let y = b.end_h;
    match b.style {
        SHOUT => {
            let way = b.end - b.p;
            let (d, long) = (way.unit(), way.len());
            let side = V(-d.1, d.0);
            // Words that hurt: arcs run down the lane, then all of it blares.
            let loud = after > 0. && after < 0.75;
            let n = (long / 2.2).ceil() as usize;
            for i in 0..n {
                let far = (i as f32 * 2.2 + t * if loud { 26. } else { 5. }) % long;
                let (h, k, w) = if loud {
                    (0.9, [0xffe14a, 0xff2a50][i % 2], 0.42)
                } else if u < 1. {
                    (0.08, 0xff2a50, 0.13)
                } else {
                    continue;
                };
                let bend = |s: f32| b.p + d * (far - s * s * 0.9) + side * (s * b.size * 0.94);
                m.glow(|m| {
                    for j in 0..4 {
                        let s = j as f32 * 0.5 - 1.;
                        let (a, c) = (bend(s), bend(s + 0.5));
                        if loud {
                            m.quad(
                                [pt(a, h - w), pt(c, h - w), pt(c, h + w), pt(a, h + w)],
                                k,
                                1.,
                            );
                        } else {
                            m.line(a, c, h, w, k);
                        }
                    }
                });
            }
        }
        FRAME => {
            // An empty frame falls flat around whoever stands in it.
            let drop = (1. - u).max(0.);
            let h = y
                + 0.14
                + 9. * drop * drop.sqrt()
                + 0.5 * (after * 9.).sin().abs() * (0.4 - after).max(0.);
            let f = V(0.92, 0.39);
            let r = b.size * 0.74;
            let side = V(-f.1, f.0);
            for s in [-1., 1.] {
                for (d, long, k, up) in [
                    (0., 0.62, GILT, 0.3),
                    (0.12, 0.2, 0xf6cf62, 0.42),
                    (-0.2, 0.14, GILT_DARK, 0.36),
                ] {
                    let at = r + d;
                    m.oriented(
                        pt(b.end + f * (s * at), h),
                        [long, up, at * 2. + long],
                        k,
                        f,
                    );
                    m.oriented(
                        pt(b.end + side * (s * at), h),
                        [at * 2. + long, up, long],
                        k,
                        f,
                    );
                }
            }
            if after > 0. && after < 0.35 {
                for i in 0..6 {
                    let q = b.end + V(b.size, 0.).rot(i as f32);
                    puff(puffs, q, y + 0.3, 0.5 + after, 0.5 - after);
                }
            }
        }
        POINT => {
            let lift = if u < 1. {
                (1. - u).powi(2) * 9.
            } else {
                after * after * 11.
            };
            finger(m, b.end, y + 0.02 + lift);
            m.glow(|m| {
                let k = if after > 0. { 0xffe14a } else { RED };
                m.drum(b.end, y + 0.03, 0.03, 0.3 + after, k, 14);
            });
        }
        STAMP => {
            // The verdict: a rubber stamp the size of a van.
            let lift = if u < 1. {
                1.5 + (1. - u.powi(3)) * 7.
            } else {
                (after - 0.3).max(0.) * 9.
            };
            let lift = if u > 0.93 && u < 1. {
                lift * (1. - u) * 14.
            } else {
                lift
            };
            let tool = Pose::stand(b.end, y + lift, V(-0.6, 0.8));
            let r = b.size * 0.62;
            rod(m, &tool, ([0., 0., 0.05], r), ([0., 0., 0.4], r), RED, 20);
            rod(
                m,
                &tool,
                ([0., 0., 0.4], r * 0.96),
                ([0., 0., 0.75], r * 0.8),
                0x7a4a24,
                20,
            );
            rod(
                m,
                &tool,
                ([0., 0., 0.7], 0.4),
                ([0., 0., 1.9], 0.34),
                0x9a6232,
                10,
            );
            rod(
                m,
                &tool,
                ([0., 0., 1.8], 0.45),
                ([0., 0., 2.5], 0.62),
                0x9a6232,
                10,
            );
            if after > 0. {
                m.ring(
                    b.end,
                    y + 0.1,
                    b.size * (0.9 + after * 0.5),
                    0.3 * (1. - after),
                    0xffe14a,
                    32,
                );
            }
        }
        SPIKE | SPACE => {
            let many = if b.style == SPACE { 14 } else { 4 };
            let up = if u < 1. {
                0.12 * (u * 40.).sin().abs() + 0.1
            } else {
                (after * 9.).min(1.) * (2. - after * 1.6)
            };
            let base = Pose::stand(b.end, y, V(1., 0.));
            for i in 0..many {
                let a = i as f32 * TAU / many as f32 + 0.5;
                let r = b.size
                    * if b.style == SPACE {
                        [0.85, 0.6][i % 2]
                    } else {
                        0.45
                    };
                let (sin, cos) = a.sin_cos();
                let tall = up * [1.25, 0.85, 1.05][i % 3];
                splinter(
                    m,
                    &base,
                    [cos * r, sin * r, -0.2],
                    [cos * (r + tall * 0.3), sin * (r + tall * 0.3), tall],
                    0.3,
                    TITANIUM[i % 3],
                );
            }
        }
        BROOM => {
            // Each piece of the lane has the broom for the ticks just before it strikes.
            let wait = b.span.saturating_sub(b.after).max(1) as f32;
            let v = 1. - (1. - u) * wait / 5.;
            if u < 1. && v >= 0. {
                let q = b.p + (b.end - b.p) * v;
                m.bx(pt(q, 1.35), [b.size * 2., 0.55, 0.9], 0x2b6f9e);
                for i in 0..9 {
                    let x = (i as f32 / 4. - 1.) * b.size * 0.92;
                    let k = [0xd9a441, 0xe3b85c][i % 2];
                    m.bx(pt(q + V(x, -0.1), 0.55), [b.size * 0.2, 1.1, 0.9], k);
                }
                let stick = Pose::stand(q, 0., V(0., 1.));
                rod(
                    m,
                    &stick,
                    ([0., 0., 1.5], 0.16),
                    ([-2.6, 0., 7.], 0.14),
                    0x2b6f9e,
                    8,
                );
            } else if after > 0. {
                for i in 0..3 {
                    let q = b.p + (b.end - b.p) * (i as f32 / 3.) + V((i as f32 - 1.) * 1.1, 0.);
                    puff(puffs, q, 0.4 + after, 0.8 + after, 0.45 * (1. - after));
                }
            }
        }
        _ => {}
    }
}
