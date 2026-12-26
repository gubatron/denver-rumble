use super::super::models::Pose;
use super::*;
use std::f32::consts::{PI, TAU};
pub(super) const SHOW: Show = Show {
    tint: |_| 0x8a3fd0,
    figure,
    scene,
    missile: hubcap,
    blow,
    warn: 0xff2f8a,
    ..PLAIN
};
// Styles, shared with the script in `server/src/game/stages/meow_wolf.rs`.
const PORTAL: u32 = 1;
const FALSE_PORTAL: u32 = 2;
const GAZE: u32 = 3;
const GLITTER: u32 = 4;
const FADE: f32 = 10.;

const NEON: [u32; 6] = [0xff2f8a, 0xff7a1a, 0xffd21f, 0x2fe86a, 0x12c8f0, 0x9a3cff];
const CARD: u32 = 0xc9995c;
const CARD_DARK: u32 = 0x9c6f3e;
const INK: u32 = 0x1c1230;
const WHITE: u32 = 0xfdf8ee;
/// Face and shadow of each shape it takes.
const FACES: [(u32, u32); 3] = [
    (0xff4fa0, 0xc92f7c),
    (0x18c9c0, 0x0f938f),
    (0xffa41c, 0xd87a10),
];
fn neon(n: f32) -> u32 {
    NEON[n.rem_euclid(6.) as usize % 6]
}

fn less(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Pt, b: Pt) -> Pt {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
/// `a` with the length `r`.
fn long(a: Pt, r: f32) -> Pt {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-4);
    a.map(|v| v * r / n)
}
/// A tapering limb with six sides from `a` to `b`, in the space of `p`.
pub(super) fn tube(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, wide: (f32, f32), k: u32) {
    let way = less(b, a);
    // Any direction across the limb will do.
    let up = if way[2].abs() > way[0].abs() + way[1].abs() {
        [1., 0., 0.]
    } else {
        [0., 0., 1.]
    };
    let u = long(cross(way, up), 1.);
    let v = long(cross(way, u), 1.);
    let at = |o: Pt, r: f32, i: usize| {
        let (s, c) = (i as f32 * TAU / 6.).sin_cos();
        p.point([0, 1, 2].map(|n| o[n] + (u[n] * c + v[n] * s) * r))
    };
    for i in 0..6 {
        let (a0, a1) = (at(a, wide.0, i), at(a, wide.0, i + 1));
        let (b0, b1) = (at(b, wide.1, i), at(b, wide.1, i + 1));
        m.quad([a0, a1, b1, b0], k, 1.);
        m.tri(p.point(b), b0, b1, k, 1.);
    }
}
/// A rough ball around `at`, in the space of `p`.
pub(super) fn ball(m: &mut Mesh, p: &Pose, at: Pt, r: Pt, k: u32) {
    oval(m, p, at, r.map(|x| 2. * x), k);
}
/// A round plate that faces forward, `x` ahead of `p`.
fn disc(m: &mut Mesh, p: &Pose, x: f32, (y, z): (f32, f32), (w, h): (f32, f32), k: u32) {
    let n = 20;
    let at = |i: usize| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        p.point([x, y + s * w, z + c * h])
    };
    for i in 0..n {
        m.tri(p.point([x, y, z]), at(i), at(i + 1), k, 1.);
    }
}
/// The outline of each shape at angle `a` from the top: a sun, a shield and a television.
fn edge(form: usize, a: f32) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    let power = [2., 2.4, 6.][form];
    let k = (s.abs().powf(power) + c.abs().powf(power)).powf(-1. / power);
    let (y, z) = (s * k, c * k);
    match form {
        0 => (y * 1.95, z * 1.95),
        1 => (y * (1.75 + 0.45 * z), z * if z < 0. { 2.3 } else { 1.75 }),
        _ => (y * 2.05, z * 1.6),
    }
}
/// How the mask looks right now.
struct Mood {
    form: usize,
    t: f32,
    white: bool,
    /// How open the eye in front and the one behind are, 0 to 1.
    eyes: [f32; 2],
    /// Sides of the outline. Small ones need fewer.
    n: usize,
}
/// A thick painted mask with a face on both sides, centered on `p`.
fn mask(m: &mut Mesh, p: &Pose, mood: &Mood) {
    let Mood { form, t, n, .. } = *mood;
    let paint = |k: u32| if mood.white { 0xffffff } else { k };
    let (face, shade) = FACES[form];
    let rim = |i: usize, x: f32, k: f32| {
        let (y, z) = edge(form, i as f32 * TAU / n as f32);
        p.point([x, y * k, z * k])
    };
    for i in 0..n {
        let j = i + 1;
        m.quad(
            [
                rim(i, -0.45, 1.),
                rim(j, -0.45, 1.),
                rim(j, 0.45, 1.),
                rim(i, 0.45, 1.),
            ],
            paint(INK),
            1.,
        );
        for s in [1., -1.] {
            // Folded card: every other wedge is in shadow.
            let k = paint(if i % 2 == 0 { face } else { shade });
            let (a, b, c) = (0.45 * s, 0.95 * s, 1.2 * s);
            m.quad(
                [
                    rim(i, a, 1.),
                    rim(j, a, 1.),
                    rim(j, b, 0.76),
                    rim(i, b, 0.76),
                ],
                k,
                1.,
            );
            m.quad(
                [
                    rim(i, b, 0.76),
                    rim(j, b, 0.76),
                    rim(j, c, 0.4),
                    rim(i, c, 0.4),
                ],
                paint(face),
                1.,
            );
            m.tri(
                rim(i, c, 0.4),
                rim(j, c, 0.4),
                p.point([c, 0., 0.]),
                paint(face),
                1.,
            );
        }
        // Neon runs around the edge.
        let k = neon(i as f32 * 6. / n as f32 * 2. - t * 5.);
        m.glow(|m| {
            for x in [0.5, -0.5] {
                m.quad(
                    [
                        rim(i, x, 0.96),
                        rim(j, x, 0.96),
                        rim(j, x * 0.7, 1.09),
                        rim(i, x * 0.7, 1.09),
                    ],
                    paint(k),
                    1.,
                );
            }
        });
    }
    let back = p.yaw(PI);
    for (side, q) in [*p, back].iter().enumerate() {
        eye(m, q, mood, side);
        mouth(m, q, mood, side);
    }
}
fn eye(m: &mut Mesh, q: &Pose, mood: &Mood, side: usize) {
    let t = mood.t;
    let open = mood.eyes[side] > 0.1;
    let paint = |k: u32| if mood.white { 0xffffff } else { k };
    let z = 0.42;
    let (_, shade) = FACES[mood.form];
    // A socket, then a ball that bulges far enough to be seen from the side.
    disc(m, q, 1.24, (0., z), (1.24, 1.08), paint(INK));
    let ball = q.of(Pose::at(1.05, 0., z));
    cap(
        m,
        &ball,
        1.04,
        (0., 1.6),
        paint(if open { WHITE } else { shade }),
    );
    if open {
        let look = ball
            .yaw((t * 0.9).sin() * 0.16)
            .pitch(-0.4 + 0.08 * (t * 1.7).sin());
        m.glow(|m| {
            cap(m, &look, 1.06, (0., 0.66), paint(neon(t * 1.5)));
            cap(m, &look, 1.08, (0., 0.5), paint(neon(t * 1.5 + 2.)));
        });
        cap(m, &look, 1.1, (0., 0.27), INK);
        let shine = look.yaw(-0.3).pitch(-0.32);
        m.glow(|m| cap(m, &shine, 1.12, (0., 0.12), WHITE));
    } else {
        // Fast asleep, for now.
        for i in -4..4 {
            let at = |i: i32| {
                let (y, x) = (i as f32 * 0.36).sin_cos();
                [x * 1.07, y * 1.07, -0.08 - 0.12 * x]
            };
            tube(m, &ball, at(i), at(i + 1), (0.07, 0.07), paint(INK));
        }
    }
    // Lashes cut from a cereal box.
    for i in -2..=2 {
        let y = i as f32 * 0.42;
        let (top, up) = if open {
            (z + 0.92 - y * y * 0.32, 0.44)
        } else {
            (z - 0.24, -0.3)
        };
        let x = if open { 1.3 } else { 2.05 - y * y * 0.5 };
        tube(
            m,
            q,
            [x, y, top],
            [x + 0.35, y * 1.35, top + up],
            (0.1, 0.03),
            paint(INK),
        );
    }
}
/// Part of a ball around the way `p` faces, between two angles from its front.
fn cap(m: &mut Mesh, p: &Pose, r: f32, (from, to): (f32, f32), k: u32) {
    let rows = ((to - from) * 4.).ceil().max(1.) as usize;
    let at = |i: usize, j: usize| {
        let (s, c) = (from + (to - from) * i as f32 / rows as f32).sin_cos();
        let (y, z) = (j as f32 * TAU / 14.).sin_cos();
        p.point([r * c, r * s * y, r * s * z])
    };
    for i in 0..rows {
        for j in 0..14 {
            m.quad(
                [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)],
                k,
                1.,
            );
        }
    }
}
fn mouth(m: &mut Mesh, q: &Pose, mood: &Mood, side: usize) {
    let paint = |k: u32| if mood.white { 0xffffff } else { k };
    // It grins in front and sulks behind.
    let curve = if side == 0 { 0.34 } else { -0.3 };
    let base = -1.02;
    let at = |y: f32, up: f32| q.point([1.27 - 0.27 * y.abs(), y, base + curve * y * y + up]);
    for i in 0..6 {
        let (a, b) = ((i as f32 - 3.) * 0.3, (i as f32 - 2.) * 0.3);
        m.quad(
            [at(a, 0.24), at(b, 0.24), at(b, -0.24), at(a, -0.24)],
            paint(INK),
            1.,
        );
        let c = (a + b) * 0.5;
        let tooth =
            |y: f32, up: f32| q.point([1.34 - 0.27 * y.abs(), y, base + curve * y * y + up]);
        m.tri(
            tooth(a, 0.22),
            tooth(b, 0.22),
            tooth(c, -0.08),
            paint(WHITE),
            1.,
        );
    }
}
/// What sticks out around the outline. It changes with the shape, the eye never does.
fn crest(m: &mut Mesh, p: &Pose, mood: &Mood) {
    let t = mood.t;
    let paint = |k: u32| if mood.white { 0xffffff } else { k };
    match mood.form {
        0 => {
            for i in 0..11 {
                let a = (i as f32 - 5.) * 0.42;
                let (y, z) = edge(0, a);
                let k = 1.42 + 0.07 * (t * 4. + i as f32 * 2.).sin();
                let ray = if i % 2 == 0 { CARD } else { 0xffd21f };
                tube(
                    m,
                    p,
                    [0., y, z],
                    [0., y * k, z * k],
                    (0.34, 0.04),
                    paint(ray),
                );
            }
        }
        1 => {
            for s in [-1., 1.] {
                let sway = 0.1 * (t * 3.).sin();
                let joints = [
                    [0., s * 1.3, 1.5],
                    [0., s * 2.1, 2.1],
                    [0., s * 2.3, 2.9 + sway],
                    [0., s * 1.9, 3.5 + sway],
                ];
                for (i, w) in joints.windows(2).enumerate() {
                    let r = 0.36 - i as f32 * 0.11;
                    let k = if i == 1 { 0xffd21f } else { CARD };
                    tube(m, p, w[0], w[1], (r, r - 0.1), paint(k));
                }
            }
            tube(
                m,
                p,
                [0., 0., 1.7],
                [0., 0., 2.8],
                (0.4, 0.05),
                paint(0xff4fa0),
            );
        }
        _ => {
            for s in [-1., 1.] {
                let tip = [0., s * 1.7, 3.1 + 0.1 * (t * 6. + s).sin()];
                tube(
                    m,
                    p,
                    [0., s * 0.3, 1.6],
                    tip,
                    (0.09, 0.07),
                    paint(CARD_DARK),
                );
                m.glow(|m| slab(m, p, tip, [0.36, 0.36, 0.36], paint(neon(t * 6. + s))));
                for z in [-0.6, 0.3] {
                    slab(m, p, [0., s * 2.2, z], [0.5, 0.35, 0.6], paint(CARD));
                }
            }
        }
    }
}
/// Points along an arm of cardboard tubes, `u` from 0 to 1.
fn arm(
    m: &mut Mesh,
    p: &Pose,
    path: impl Fn(f32) -> Pt,
    wide: f32,
    joints: usize,
    mood: &Mood,
    tone: usize,
) {
    let paint = |k: u32| if mood.white { 0xffffff } else { k };
    for j in 0..joints {
        let (a, b) = (j as f32 / joints as f32, (j + 1) as f32 / joints as f32);
        let r = |u: f32| wide * (1. - 0.68 * u);
        let k = if j % 2 == 0 { CARD } else { CARD_DARK };
        tube(m, p, path(a), path(b), (r(a), r(b) * 1.15), paint(k));
        // Glitter tape holds the joints together.
        let c = path(b);
        let w = r(b) * 2.7;
        let tape = neon(tone as f32 + j as f32 * 0.5 + (mood.t * 2.).floor());
        m.glow(|m| slab(m, p, c, [w, w, 0.13], paint(tape)));
    }
}
fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => boss(m, p, act),
        Role::Minion(_) => copy(m, p, act),
        Role::Elite(_) => camera(m, puffs, p, act),
        Role::Target(_) => machine(m, p, act),
        _ => return false,
    }
    true
}
/// Seconds since it fell, and how far it has tipped over.
fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    ((RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32 / 0.8).min(1.)
}
fn boss(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let gone = (p.load as f32 / FADE).clamp(0., 1.);
    let fall = fallen(p);
    let size = (1. - gone) * (1. - 0.15 * fall);
    if size < 0.05 {
        return;
    }
    let angry = p.hp < p.full() / 2;
    let blink = if (t * 0.37).fract() < 0.05 { 0. } else { 1. };
    let awake = if p.dead > 0 { 0. } else { blink };
    // Each place it goes gives it another shape.
    let form = ((p.p.0 * 0.31 + p.p.1 * 0.17).abs() as usize + usize::from(p.p.0 > 1.)) % 3;
    let mood = Mood {
        form,
        t,
        white: act.hurt > 0.3,
        eyes: [awake, if angry { awake } else { 0. }],
        n: 28,
    };
    let root = Pose::stand(p.p, p.height, p.dir)
        .yaw(gone * gone * 9.)
        .grow(size);
    let bob = 0.14 * (t * 2.1).sin();
    let middle = 3.75 + bob - 2.5 * fall;
    // Tilted back a little, so the people above it can admire it.
    let head = root
        .of(Pose::at(0., 0., middle))
        .pitch(-0.16 - 1.2 * fall)
        .roll(0.07 * (t * 1.4).sin());
    mask(m, &head, &mood);
    crest(m, &head, &mood);
    // The eyelids have been stitched to both faces of the mask.
    for face in [head, head.yaw(PI)] {
        let c = |k| if mood.white { 0xffffff } else { k };
        for i in 0..14 {
            let seam = face.of(Pose::at(1.216, 0., 0.42).roll(i as f32 * TAU / 14.));
            oval(
                m,
                &seam,
                [0., 0., 1.122],
                [0.301, 0.428, 0.253],
                c(if i % 2 == 0 { 0x54254e } else { 0x79355e }),
            );
            cast(
                m,
                &seam,
                Model::BILLET,
                [0.144, 0., 1.114],
                [0.067, 0.055, 0.271],
                c(0xf2bd78),
            );
        }
    }
    for i in 0..7 {
        let a = i as f32 * TAU / 7. + 0.3;
        let d = V(1., 0.).rot(a);
        let path = |u: f32| {
            let wave = (t * 3. - u * 5. + i as f32 * 1.7).sin() * 0.3 * u;
            let r = 0.55 + 2.7 * u.powf(1.3);
            let q = d * r + V(-d.1, d.0) * wave;
            // Down to the ground, and the tip curls up again.
            let up = (middle - 1.6) * (1. - u).powf(1.5) + 0.16 + 5. * (u - 0.8).max(0.).powf(1.5);
            [q.0, q.1, up]
        };
        arm(m, &root, path, 0.4, 7, &mood, i);
        for j in 0..3 {
            let at = path(0.35 + j as f32 * 0.21);
            let sucker = root.of(Pose {
                o: at,
                ..Pose::HOME
            });
            oval(
                m,
                &sucker,
                [0., 0., 0.163],
                [0.31, 0.31, 0.19],
                if mood.white { 0xffffff } else { 0x963769 },
            );
            oval(
                m,
                &sucker,
                [0., 0., 0.24],
                [0.153, 0.153, 0.069],
                if mood.white { 0xffffff } else { INK },
            );
        }
    }
    // Two arms wave about, and one of them is still painting.
    for s in [-1., 1.] {
        let path = |u: f32| {
            let wave = (t * 2.6 + s - u * 2.).sin() * 0.35 * u;
            [
                0.5 * u,
                s * (1.7 + 2.1 * u - 0.7 * u * u),
                middle - 0.7 - 1.1 * (u * PI).sin() + 2.4 * u * u + wave,
            ]
        };
        arm(m, &root, path, 0.34, 6, &mood, 3);
        let tip = path(1.);
        if s > 0. {
            let end = [tip[0] + 0.3, tip[1] + 0.35, tip[2] + 1.];
            tube(
                m,
                &root,
                [tip[0] - 0.1, tip[1] - 0.2, tip[2] - 0.6],
                end,
                (0.11, 0.11),
                0xf3ead2,
            );
            let top = [end[0] + 0.12, end[1] + 0.15, end[2] + 0.5];
            m.glow(|m| tube(m, &root, end, top, (0.24, 0.06), neon(t * 2.)));
        } else {
            m.glow(|m| slab(m, &root, tip, [0.4, 0.4, 0.4], neon(t * 3.)));
        }
    }
    // Loose glitter.
    m.glow(|m| {
        for i in 0..26 {
            let a = i as f32 * 2.4 + t * 0.7;
            let u = (t * 0.35 + i as f32 * 0.137).fract();
            let q = p.p + V(1.3 + 2.1 * ((i * 37 % 19) as f32 / 19.), 0.).rot(a);
            let s = 0.13 * size;
            m.oriented(
                pt(q, 6. * (1. - u) * size),
                [s, s, 0.03],
                neon(i as f32),
                V(1., 0.).rot(t * 7. + a),
            );
        }
    });
}
/// A photocopy of the boss that ran low on toner.
fn copy(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32;
    let fall = fallen(p);
    let mood = Mood {
        form: p.id as usize % 3,
        t,
        white: act.hurt > 0.3,
        eyes: if p.dead > 0 { [0., 0.] } else { [1., 0.] },
        n: 14,
    };
    let root = Pose::stand(p.p, p.height * (1. - fall), p.dir).grow(0.4);
    let head = root
        .of(Pose::at(0., 0., 3.1 + 0.25 * (t * 3.).sin() - 2.2 * fall))
        .pitch(-0.14 - 1.2 * fall)
        .roll(0.16 * (t * 5.).sin());
    mask(m, &head, &mood);
    let c = |k| if mood.white { 0xffffff } else { k };
    let brass = [0xbc6635, 0x864152, 0xdb9242][p.id as usize / 3 % 3];
    for i in 0..mood.n {
        let a = i as f32 * TAU / mood.n as f32;
        let (y, z) = edge(mood.form, a);
        let rim = head.of(Pose::at(0., y * 0.956, z * 0.956).roll(-a));
        tailor(m, &rim, [0.; 3], [0.748, 0.224, 0.32], c(brass));
        oval(m, &rim, [0., 0., 0.124], [0.253, 0.156, 0.18], c(0x411c2b));
    }
    for i in 0..4 {
        let d = V(1., 0.).rot(i as f32 * TAU / 4. + 0.8);
        let path = |u: f32| {
            let q = d * (0.5 + 1.3 * u + 0.3 * (t * 6. + i as f32 - u * 4.).sin() * u);
            [q.0, q.1, (2.1 * (1. - u)) * (1. - fall) - 0.7 * u]
        };
        arm(m, &root, path, 0.34, 3, &mood, i);
    }
}
/// A giant instant camera on spider legs. It has met you before and has the pictures.
fn camera(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let fall = fallen(p);
    let k = |c: u32| if act.hurt > 0.3 { 0xffffff } else { c };
    let up = 2.25 * (1. - fall) + 0.5;
    let root = Pose::stand(p.p, p.height * (1. - fall), p.dir);
    for i in 0..6 {
        let d = V(1., 0.).rot((i as f32 + 0.5) * TAU / 6.);
        let step = t * 11. + i as f32 * PI;
        let (go, lift) = if p.dead > 0 {
            (0., 0.)
        } else {
            (0.3 * step.sin(), 0.45 * step.cos().max(0.))
        };
        let knee = [d.0 * 1.45 + go * 0.5, d.1 * 1.45, up + 0.35 + lift];
        let foot = [
            d.0 * 2. + go,
            d.1 * 2.,
            lift - p.height * (1. - fall) + 0.05,
        ];
        tube(
            m,
            &root,
            [d.0 * 0.5, d.1 * 0.5, up - 0.4],
            knee,
            (0.16, 0.13),
            k(INK),
        );
        oval(m, &root, knee, [0.389; 3], k(0x964823));
        tailor(m, &root, foot, [0.198, 0.194, 0.176], k(0x4c3032));
        tube(m, &root, knee, foot, (0.13, 0.05), k(0xac2552));
    }
    let q = root
        .of(Pose::at(0., 0., up + 0.55))
        .pitch(-0.3 + 0.1 * (t * 5.5).sin() + fall * 0.9)
        .roll(0.1 * (t * 3.3).sin());
    // Cream plastic with the rainbow stripe everybody remembers.
    slab(m, &q, [-0.1, 0., 0.], [1.3, 2.3, 1.5], k(0xc29b75));
    slab(m, &q, [0.35, 0., -0.75], [1.8, 2.3, 0.6], k(0xc29b75));
    slab(m, &q, [0.35, 0., -0.38], [1.84, 2.34, 0.12], k(INK));
    for i in 0..5 {
        let y = -0.36 + i as f32 * 0.18;
        for (x, z, deep, high) in [
            (0.56, 0., 0.04, 1.5),
            (-0.1, 0.76, 1.3, 0.04),
            (-0.76, 0., 0.04, 1.5),
        ] {
            slab(m, &q, [x, y, z], [deep, 0.18, high], k(NEON[i]));
        }
    }
    for side in [-1., 1.] {
        for i in 0..4 {
            slab(
                m,
                &q,
                [-0.756, side * 0.79, 0.39 - i as f32 * 0.173],
                [0.059, 0.493, 0.084],
                k(0x3c2230),
            );
        }
        let dial = q.of(Pose::at(-0.14, side * 1.14, 0.07).roll(-side * 1.57));
        cast(
            m,
            &dial,
            Model::BILLET,
            [0.; 3],
            [0.729, 0.729, 0.186],
            k(0x4c2933),
        );
        cast(
            m,
            &dial,
            Model::BILLET,
            [0., 0., 0.117],
            [0.512, 0.512, 0.145],
            k(0xc47b33),
        );
    }
    // The lens is an eye, of course.
    tube(
        m,
        &q,
        [0.5, 0., 0.05],
        [1.05, 0., 0.05],
        (0.78, 0.7),
        k(INK),
    );
    let lens = q.of(Pose::at(0.72, 0., 0.05));
    cap(m, &lens, 0.62, (0., 1.4), k(WHITE));
    let look = lens.yaw(0.2 * (t * 2.).sin());
    m.glow(|m| cap(m, &look, 0.64, (0., 0.7), k(0x12c8f0)));
    cap(m, &look, 0.66, (0., 0.34), INK);
    // The flash goes off now and then, and a picture sticks out like a tongue.
    let flash = (t * 0.8).fract() < 0.12 && p.dead == 0;
    slab(m, &q, [0.1, -0.75, 0.95], [0.7, 0.62, 0.5], k(INK));
    m.glow(|m| {
        slab(
            m,
            &q,
            [0.47, -0.75, 0.95],
            [0.06, 0.5, 0.38],
            if flash { WHITE } else { 0x8fb6c8 },
        )
    });
    slab(m, &q, [0.1, 0.75, 0.84], [0.5, 0.42, 0.22], k(0xff3a2a));
    if flash {
        let at = q.point([0.7, -0.75, 0.95]);
        particle(puffs, V(at[0], at[2]), at[1], 1.8, 1., SPARK);
    }
    let out = (t * 0.9).fract();
    snapshot(
        m,
        &q.of(Pose::at(1.1 + out * 0.6, 0., -0.75)).pitch(-PI * 0.5),
        1.1,
        act.t as usize,
    );
    // Everyone it caught so far goes round and round.
    for i in 0..8 {
        let a = i as f32 * TAU / 8. + t * 1.8;
        let h = 1.7 + 0.8 * (i % 3) as f32 + 0.2 * (t * 3. + i as f32).sin();
        let at = p.p + V(2.3, 0.).rot(a);
        let turn = V(1., 0.).rot(a + 0.6 * (t * 2. + i as f32).sin());
        snapshot(
            m,
            &Pose::stand(at, h * (1. - fall) + 0.1, turn).pitch(-0.3),
            0.8,
            i,
        );
    }
}
/// A picture with a wide white border, the same on both sides.
fn snapshot(m: &mut Mesh, p: &Pose, size: f32, n: usize) {
    let q = p.grow(size);
    slab(m, &q, [0., 0., 0.], [0.05, 0.84, 1.], WHITE);
    slab(m, &q, [0., 0., 0.1], [0.08, 0.66, 0.62], NEON[n % 6]);
    slab(m, &q, [0., 0., -0.08], [0.1, 0.34, 0.26], INK);
    slab(m, &q, [0., 0., 0.14], [0.1, 0.2, 0.2], INK);
}
/// It keeps the memories of everyone who ever visited, in a jar.
fn machine(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let q = Pose::stand(p.p, 0., V(-0.6, 0.8));
    m.drum(p.p, 0.03, 0.35, 1.75, INK, 28);
    m.drum(p.p, 0.38, 0.12, 1.6, 0xffd21f, 28);
    slab(m, &q, [0., 0., 1.2], [1.7, 2., 1.5], 0x12a7a0);
    slab(m, &q, [0., 0., 2.], [1.9, 2.2, 0.16], 0xff4fa0);
    // Reels, a screen and a row of buttons, on both sides.
    for q in [q, q.yaw(PI)] {
        for s in [-1., 1.] {
            disc(m, &q, 0.9, (s * 0.52, 1.5), (0.4, 0.4), WHITE);
            for i in 0..3 {
                let a = t * 5. * s + i as f32 * TAU / 3.;
                disc(
                    m,
                    &q,
                    0.93,
                    (s * 0.52 + 0.2 * a.sin(), 1.5 + 0.2 * a.cos()),
                    (0.11, 0.11),
                    INK,
                );
            }
        }
        m.glow(|m| {
            for i in 0..5 {
                let on = (t * 4. + i as f32 * 1.3).sin() > 0.;
                let k = if on { neon(i as f32) } else { 0x20203a };
                slab(
                    m,
                    &q,
                    [0.9, i as f32 * 0.34 - 0.68, 0.78],
                    [0.1, 0.22, 0.22],
                    k,
                );
            }
        });
    }
    // A brass horn that lets the memories out.
    let horn = [
        [0., 1., 1.4],
        [0., 1.7, 1.6],
        [0., 2., 2.4],
        [0.1, 2.2, 3.1],
    ];
    for (i, w) in horn.windows(2).enumerate() {
        let r = [0.14, 0.18, 0.24][i];
        tube(
            m,
            &q,
            w[0],
            w[1],
            (r, if i == 2 { 0.7 } else { r }),
            0xe8a92c,
        );
    }
    // The jar is a cage of thin ribs, so what floats inside stays easy to see.
    m.drum(p.p, 2.08, 0.14, 1., 0xe8a92c, 24);
    m.drum(p.p, 4., 0.2, 0.55, 0xe8a92c, 24);
    for i in 0..8 {
        let d = V(1., 0.).rot(i as f32 * TAU / 8.);
        let rib = |r: f32, h: f32| [d.0 * r, d.1 * r, h];
        tube(
            m,
            &q,
            rib(0.92, 2.2),
            rib(1.05, 3.1),
            (0.045, 0.045),
            0xbfeff2,
        );
        tube(
            m,
            &q,
            rib(1.05, 3.1),
            rib(0.5, 4.05),
            (0.045, 0.045),
            0xbfeff2,
        );
    }
    m.glow(|m| {
        for i in 0..9 {
            let a = i as f32 * 2.4 + t * 1.6;
            let r = 0.25 + 0.4 * ((i * 5 % 7) as f32 / 7.);
            let h = 3.05 + 0.6 * (t * 1.3 + i as f32 * 1.9).sin();
            m.oriented(
                pt(p.p + V(r, 0.).rot(a), h),
                [0.34; 3],
                neon(i as f32),
                V(1., 0.).rot(a * 2.),
            );
        }
    });
}
/// Shows how empty the machine is on the ring to stand in.
fn scene(m: &mut Mesh, puffs: &mut Mesh, s: &State, t: f32) {
    let done = s.coop.as_ref().map_or(0, |c| c.goal) as usize;
    for p in s
        .players
        .iter()
        .filter(|p| p.role.is_target() && p.dead == 0)
    {
        let n = 50;
        let at = |i: usize, r: f32| p.p + V(r, 0.).rot(i as f32 * TAU / n as f32);
        m.glow(|m| {
            for i in 0..n {
                if i * 100 < done * n {
                    m.line(
                        at(i, HOLD),
                        at(i + 1, HOLD),
                        0.1,
                        0.42,
                        neon(i as f32 * 0.24),
                    );
                } else if i % 2 == 0 {
                    m.line(at(i, HOLD), at(i + 1, HOLD), 0.1, 0.16, WHITE);
                }
            }
        });
        // Memories drift out of the horn while somebody holds the place.
        for i in 0..done / 12 {
            let u = (t * 0.4 + i as f32 * 0.21).fract();
            let q = p.p + V(-1.8 - u * 2., -1.2).rot(i as f32 * 0.2);
            particle(puffs, q, 3.2 + u * 4., 0.35, 0.7 * (1. - u), SPARK);
        }
    }
}
/// Straight off the interstate.
fn hubcap(m: &mut Mesh, _: &mut Mesh, _: &Shot, at: V, h: f32, t: f32) {
    let p = Pose::stand(at, h, V(1., 0.).rot(t * 3.)).pitch(t * 8.);
    disc(m, &p, 0.05, (0., 0.), (0.85, 0.85), 0x3a3f48);
    disc(m, &p, 0.09, (0., 0.), (0.66, 0.66), 0xdfe6ee);
    disc(m, &p, -0.05, (0., 0.), (0.85, 0.85), 0xaab4c0);
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        disc(
            m,
            &p,
            0.12,
            (0.42 * a.sin(), 0.42 * a.cos()),
            (0.12, 0.12),
            0x3a3f48,
        );
    }
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match b.style {
        PORTAL | FALSE_PORTAL => portal(m, puffs, b, u, t),
        GAZE => pieces(b, |b| gaze(m, puffs, b, u)),
        GLITTER => {
            let k = (2. - u).min(1.);
            m.glow(|m| {
                for i in 0..26 {
                    let r = b.size * ((i * 7 % 26) as f32 / 26.).sqrt();
                    let q = b.end + V(r, 0.).rot(i as f32 * 2.4);
                    // It rains down, then bounces.
                    let h = if u < 1. {
                        9. * (1. - u) * (0.6 + 0.4 * (i % 5) as f32 / 5.)
                    } else {
                        1.6 * ((u - 1.) * PI).sin()
                    };
                    let s = 0.22 * k;
                    m.oriented(
                        pt(q, h + 0.1),
                        [s, 0.05, s],
                        neon(i as f32),
                        V(1., 0.).rot(t * 6. + r),
                    );
                }
            });
        }
        _ => {}
    }
}
/// Draw a long lane in stretches of about eleven units, so detail does not thin out.
pub(super) fn pieces(b: &Shot, mut draw: impl FnMut(&Shot)) {
    let way = b.end - b.p;
    let n = (way.len() / 11.).ceil().max(1.) as u32;
    let at = |k: u32| b.p + way * (k as f32 / n as f32);
    for k in 0..n {
        draw(&Shot {
            p: at(k),
            end: at(k + 1),
            ..*b
        });
    }
}
/// Rings that turn faster the closer the arrival. The false ones are paler.
fn portal(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let real = b.style == PORTAL;
    let k = if u < 1. { (u * 4.).min(1.) } else { 2. - u };
    for i in 0..6 {
        let r = b.size * (1. - i as f32 * 0.15) * k;
        let c = if real || i % 2 == 0 {
            neon(i as f32 - t * 8.)
        } else {
            WHITE
        };
        m.ring(b.end, 0.07 + i as f32 * 0.004, r.max(0.05), 0.3 * k, c, 30);
    }
    m.glow(|m| {
        // Sparks climb the edge of a real one like a curtain.
        for i in 0..if real { 22 } else { 8 } {
            let a = i as f32 * TAU / if real { 22. } else { 8. } + t * 2.;
            let q = b.end + V(b.size * k, 0.).rot(a);
            let h = (0.5 + 2.2 * (t * 3. + i as f32 * 0.7).sin().abs()) * k * u.min(1.);
            m.oriented(
                pt(q, h * 0.5),
                [0.07, h, 0.2],
                neon(i as f32 * 0.5 + t * 4.),
                V(1., 0.).rot(a),
            );
        }
    });
    if real {
        particle(puffs, b.end, 1., b.size * 0.6, 0.12 * k, SPARK);
    }
}
/// The piece of a lane between two points: a thin line of sight, then the burn.
fn gaze(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32) {
    const HALF: f32 = 1.25;
    let d = (b.end - b.p).unit();
    let side = V(-d.1, d.0);
    m.glow(|m| {
        if u < 1. {
            for s in [-HALF, HALF] {
                m.line(b.p + side * s, b.end + side * s, 0.1, 0.12, 0xff2f8a);
                let s = s * (1. - u);
                m.line(b.p + side * s, b.end + side * s, 0.1, 0.08, 0xffd21f);
            }
            m.line(b.p, b.end, 0.12, 0.05 + 0.25 * u * u, WHITE);
        } else {
            let k = (2. - u).powf(0.6);
            for (i, wide) in [1., 0.8, 0.6, 0.42].into_iter().enumerate() {
                let c = if i == 3 { WHITE } else { neon(i as f32 * 2.) };
                m.line(b.p, b.end, 0.3 + i as f32 * 0.22, 2. * HALF * wide * k, c);
            }
        }
    });
    if u >= 1. {
        let far = (b.end - b.p).len();
        for i in 0..5 {
            let q = b.p + d * (far * (i as f32 + 0.5) / 5.);
            particle(puffs, q, 0.9, 1.2, 0.06 * (2. - u), SPARK);
        }
    }
}
