use super::colfax_huge::{dashes, paving, zebra};
use super::colfax_places::*;
use super::*;
use crate::render::denver::{lettering, painted};
use crate::render::light::{light, toward};
/// Late on East Colfax. Scenery is written in a wall's own frame: a point on the
/// ground, the way the wall reads from left to right, then along, up and out.
pub(super) const ARENA: Arena = Arena {
    area: "East Colfax, Denver",
    focus: V(-5.2, -20.4),
    reach: 22.,
    ground: ROAD,
    env,
    signs: &[
        (0., -14.6, 3.6, 13., 0x60b8ff),
        (-20.6, -16.8, 4.2, 12., 0xffe2b0),
        (20.6, -16.8, 3.6, 12., 0xffb060),
        (-10.4, -17., 3.4, 9., 0xffa0c8),
        (-42.8, -16.4, 3.8, 13., 0xc070ff),
        (46.8, -17.2, 3., 8., 0xa8e890),
        (56.6, -17., 3.4, 11., 0xff4a90),
        (-44.4, 16.6, 2.8, 10., 0xe6fff0),
        (-50., 15.4, 4.1, 10., 0xf0f8ff),
        (-25., 13., 3.2, 10., 0xffc860),
        (25., 13., 3.2, 10., 0xff7050),
        (0., 19., 3.4, 11., 0xffb050),
        (-12.5, 5.6, 3.9, 13., 0xffb060),
        (12.5, 5.6, 3.9, 13., 0xffb060),
    ],
    build,
    live,
};
pub(super) const E: V = V(1., 0.);
/// Walls that face west, towards the camera's other side.
pub(super) const W: V = V(0., 1.);
/// Signs turned square to the camera.
pub(super) const CAM: V = V(0.8, 0.6);
pub(super) const ROAD: u32 = 0x404851;
pub(super) const LOT: u32 = 0x56505a;
pub(super) const WALK: u32 = 0x8d8880;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const LIT: u32 = 0xffd682;
pub(super) const STEEL: u32 = 0x91959c;
pub(super) const CREAM: u32 = 0xe7d7bb;
pub(super) const INK: u32 = 0x1b1c24;
pub(super) const RUST: u32 = 0x7a4630;
pub(super) const PINK: u32 = 0xff3a8c;
pub(super) const AQUA: u32 = 0x35f0dc;
pub(super) const RED: u32 = 0xff3a2a;
pub(super) const AMBER: u32 = 0xffa030;
pub(super) const LIME: u32 = 0x6cff5a;

pub(super) const TAPE: u32 = 0xffd21c;
/// The arena is stretched sideways when it is loaded. Round things undo that.
pub(super) const SLIM: f32 = 0.82;

pub(super) fn env() -> Env {
    Env {
        sun: toward(-0.55, 1.15, 0.5),
        sun_color: [1.6, 1.5, 1.95],
        sky: [0.21, 0.21, 0.40],
        ground: [0.30, 0.19, 0.17],
        backdrop: [0.01, 0.008, 0.02],
        exposure: 1.15,
        wet: 0.95,
        lamps: 2.1,
        haze: 0.,
        tints: [[0.98, 0.98, 1.08], [1.06, 1.0, 0.93]],
    }
}
/// Small props keep their shape when the arena grows for King of the Hill. They are
/// drawn for the usual stretch, so widen them by the same amount first.
pub(super) fn prop(m: &mut Mesh, at: Pt, draw: impl FnOnce(&mut Mesh)) {
    m.rigid(at, |m| {
        let start = m.0.len();
        draw(m);
        for v in m.0[start..].chunks_exact_mut(6) {
            for (i, k) in [(0, 1.11), (1, 0.905), (2, 1.11)] {
                v[i] = at[i] + (v[i] - at[i]) * k;
            }
        }
    });
}
pub(super) fn out(f: V) -> V {
    V(-f.1, f.0)
}
pub(super) fn on(q: V, f: V, x: f32, z: f32) -> V {
    q + f * x + out(f) * z
}
/// Box at (along, up, out) from `q`.
pub(super) fn part(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, size: Pt, k: u32) {
    m.oriented(pt(on(q, f, x, z), y), size, k, f);
}
pub(super) fn say(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, text: &str, size: f32, k: u32) {
    lettering(m, pt(on(q, f, x, z), y), f, text, size, k);
}
/// Tapered round bar between two points. It makes tubes, limbs and barrels.
pub(super) fn bar(m: &mut Mesh, a: Pt, b: Pt, ra: f32, rb: f32, k: u32, n: usize) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
    let d = d.map(|v| v / l);
    let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
    let u = if flat < 0.01 {
        [1., 0., 0.]
    } else {
        [-d[2] / flat, 0., d[0] / flat]
    };
    let v = [
        d[1] * u[2] - d[2] * u[1],
        d[2] * u[0] - d[0] * u[2],
        d[0] * u[1] - d[1] * u[0],
    ];
    let rim = |c: Pt, r: f32, i: usize| {
        let (s, t) = (i as f32 * std::f32::consts::TAU / n as f32).sin_cos();
        [
            c[0] + (u[0] * t + v[0] * s) * r * SLIM,
            c[1] + (u[1] * t + v[1] * s) * r,
            c[2] + (u[2] * t + v[2] * s) * r * SLIM,
        ]
    };
    for i in 0..n {
        let (p, q) = (i, i + 1);
        m.quad(
            [rim(a, ra, p), rim(a, ra, q), rim(b, rb, q), rim(b, rb, p)],
            k,
            1.,
        );
        m.tri(b, rim(b, rb, p), rim(b, rb, q), k, 1.);
        m.tri(a, rim(a, ra, q), rim(a, ra, p), k, 1.);
    }
}
pub(super) fn ball(m: &mut Mesh, c: Pt, r: f32, k: u32) {
    let (around, down) = if r > 0.13 { (8, 5) } else { (6, 4) };
    let at = |i: usize, j: usize| {
        let (s, t) = (i as f32 * std::f32::consts::TAU / around as f32).sin_cos();
        let (y, w) = (j as f32 * std::f32::consts::PI / down as f32).sin_cos();
        [
            c[0] + t * y * r * SLIM,
            c[1] + w * r,
            c[2] + s * y * r * SLIM,
        ]
    };
    for j in 0..down {
        for i in 0..around {
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                k,
                1.,
            );
        }
    }
}
/// Glowing tube bent through points on a wall.
pub(super) fn neon(m: &mut Mesh, q: V, f: V, z: f32, points: &[(f32, f32)], k: u32) {
    m.glow(|m| {
        for w in points.windows(2) {
            let p = |(x, y): (f32, f32)| pt(on(q, f, x, z), y);
            bar(m, p(w[0]), p(w[1]), 0.05, 0.05, k, 4);
        }
    });
}
/// Light bulb as one square turned to the camera.
pub(super) fn bulb(m: &mut Mesh, c: Pt, r: f32, k: u32) {
    let a = CAM * r;
    let p = |s: f32, y: f32| [c[0] + a.0 * s - 0.05, c[1] + y * r, c[2] + a.1 * s + 0.07];
    m.quad([p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], k, 1.);
}
pub(super) fn neon_box(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, w: f32, h: f32, k: u32) {
    let (a, b) = (w / 2., h / 2.);
    let p = [
        (x - a, y - b),
        (x + a, y - b),
        (x + a, y + b),
        (x - a, y + b),
        (x - a, y - b),
    ];
    neon(m, q, f, z, &p, k);
}

// People. They are clay miniatures in dull colors, and never stand on the open road.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Act {
    Wait,
    Hip,
    Lean,
    Sit,
    Doze,
    Lie,
    Fold,
    Argue,
    Preach,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hat {
    Bare,
    Long,
    Big,
    Beanie,
    Brim,
}
#[derive(Clone, Copy)]
pub(super) struct Wear {
    top: u32,
    legs: u32,
    shoes: u32,
    skin: u32,
    hair: u32,
    hat: Hat,
    /// How far a coat hangs below the hips.
    coat: f32,
    heels: bool,
    fur: bool,
}
const fn wear(top: u32, legs: u32, skin: u32, hair: u32, hat: Hat) -> Wear {
    Wear {
        top,
        legs,
        shoes: 0x2a2427,
        skin,
        hair,
        hat,
        coat: 0.12,
        heels: false,
        fur: false,
    }
}
pub(super) const FUR: Wear = Wear {
    coat: 0.42,
    heels: true,
    fur: true,
    shoes: 0x9c2f3a,
    ..wear(0xa88768, 0x4a3a4c, 0x8a5a40, 0x3a2420, Hat::Big)
};
pub(super) const LEOPARD: Wear = Wear {
    coat: 0.3,
    heels: true,
    shoes: 0x35303a,
    ..wear(0x86705a, 0x33303a, 0xc99a7c, 0x8c3a30, Hat::Long)
};
pub(super) const PLUM: Wear = Wear {
    coat: 0.36,
    heels: true,
    shoes: 0xa89a90,
    ..wear(0x6a4a5c, 0x54464c, 0x6b4634, 0x1f1a1c, Hat::Big)
};
pub(super) const LAPELS: Wear = Wear {
    coat: 0.4,
    ..wear(0x54465e, 0x54465e, 0x7a4e38, 0x6e6248, Hat::Brim)
};
pub(super) const PARKA: Wear = Wear {
    coat: 0.25,
    ..wear(0x5d6648, 0x4a4a50, 0xb98a70, 0x8a4238, Hat::Beanie)
};
pub(super) const TWEED: Wear = Wear {
    coat: 0.45,
    ..wear(0x6d5a48, 0x3f3c40, 0xc79c80, 0x9a948c, Hat::Bare)
};
pub(super) const PUNK: Wear = wear(0x34313a, 0x7b3a3c, 0xc99c84, 0x9c4a78, Hat::Long);
pub(super) const DENIM: Wear = wear(0x54606a, 0x474c55, 0x8c5e46, 0x2a2220, Hat::Bare);
pub(super) const COP: Wear = wear(0x39404c, 0x30353f, 0xb98c74, 0x262b36, Hat::Brim);
pub(super) const ROBE: Wear = Wear {
    coat: 0.55,
    shoes: 0xb08c94,
    ..wear(0xa8747c, 0xb98a70, 0xc79c80, 0xb8b0a0, Hat::Big)
};
pub(super) fn person(m: &mut Mesh, q: V, h: f32, f: V, w: Wear, act: Act, t: f32) {
    let seat = if matches!(act, Act::Sit | Act::Doze) {
        0.55
    } else {
        0.
    };
    prop(m, pt(q, h + seat), |m| figure(m, q, h, f, w, act, t));
}
pub(super) fn figure(m: &mut Mesh, q: V, h: f32, f: V, w: Wear, act: Act, t: f32) {
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    let f = f.unit();
    // Forward, up and to the side, on a body about 1.85 high.
    let lie = act == Act::Lie;
    let p = |[x, y, z]: Pt| {
        let (x, y) = if lie { (y - 0.9, 0.2 - x) } else { (x, y) };
        pt(q + (f * x + out(f) * z) * SLIM, h + y * 1.04)
    };
    let sit = matches!(act, Act::Sit | Act::Doze);
    let (hip, lean) = match act {
        Act::Sit => (0.62, 0.02),
        Act::Doze => (0.62, 0.2),
        Act::Lean => (0.95, 0.48),
        Act::Fold => (0.95, 0.56),
        _ => (0.95, 0.03),
    };
    let chest = hip
        + match act {
            Act::Lean => 0.36,
            Act::Fold => -0.02,
            _ => 0.5,
        };
    let heel = if w.heels { 0.1 } else { 0. };
    for s in [-1., 1.] {
        let (knee, foot) = if sit {
            ([0.42, hip, s * 0.13], [0.45, 0.08, s * 0.14])
        } else {
            let step = if s > 0. { 0.1 } else { -0.05 };
            ([step + 0.03, 0.5, s * 0.12], [step, 0.09 + heel, s * 0.13])
        };
        bar(m, p([0., hip, s * 0.1]), p(knee), 0.12, 0.085, w.legs, 7);
        bar(
            m,
            p(knee),
            p(foot),
            0.085,
            0.06,
            if w.heels { w.shoes } else { w.legs },
            7,
        );
        let toe = [foot[0] + 0.2, 0.06, foot[2]];
        bar(
            m,
            p([foot[0] - 0.05, foot[1], foot[2]]),
            p(toe),
            0.075,
            0.055,
            w.shoes,
            6,
        );
        // Arms: elbow, then hand.
        let up = [lean, chest - 0.02, s * 0.24];
        let (elbow, hand) = match act {
            Act::Hip if s > 0. => ([-0.06, chest - 0.26, 0.42], [0.08, hip + 0.06, 0.22]),
            Act::Lean => (
                [lean + 0.2, chest - 0.22, s * 0.3],
                [lean + 0.42, chest - 0.2, s * 0.12],
            ),
            Act::Fold => ([lean, chest - 0.3, s * 0.26], [lean + 0.04, 0.12, s * 0.2]),
            Act::Sit => ([0.05, chest - 0.28, s * 0.3], [0.32, hip + 0.12, s * 0.16]),
            Act::Doze => ([0.2, chest - 0.27, s * 0.26], [0.36, hip + 0.1, -s * 0.05]),
            Act::Argue => {
                let k = 0.12 * (t * 9. + s).sin();
                (
                    [0.2, chest - 0.06, s * 0.4],
                    [0.44, chest + 0.2 + k, s * 0.42],
                )
            }
            Act::Preach if s > 0. => {
                let k = 0.1 * (t * 4.).sin();
                ([0.08, chest + 0.2, 0.36], [0.16 + k, chest + 0.56, 0.3 + k])
            }
            Act::Preach => ([0.14, chest - 0.2, -0.3], [0.36, chest - 0.08, -0.14]),
            _ => ([0., chest - 0.28, s * 0.3], [0.12, chest - 0.52, s * 0.25]),
        };
        bar(m, p(up), p(elbow), 0.095, 0.08, w.top, 7);
        bar(m, p(elbow), p(hand), 0.08, 0.06, w.top, 7);
        ball(m, p(hand), 0.065, w.skin);
    }
    let waist = [lean * 0.4, hip + 0.16, 0.];
    bar(m, p([0., hip - 0.05, 0.]), p(waist), 0.2, 0.17, w.top, 9);
    bar(m, p(waist), p([lean, chest, 0.]), 0.17, 0.23, w.top, 9);
    bar(
        m,
        p([lean, chest, 0.]),
        p([lean + 0.01, chest + 0.12, 0.]),
        0.23,
        0.08,
        w.top,
        9,
    );
    if !sit {
        bar(
            m,
            p([0., hip - w.coat, 0.]),
            p([0., hip + 0.1, 0.]),
            0.25,
            0.19,
            w.top,
            9,
        );
    }
    if w.fur {
        // A collar and cuffs of clay pompoms.
        for i in 0..7 {
            let a = V(0.19, 0.).rot(i as f32 * 0.9);
            ball(m, p([lean + a.0, chest + 0.08, a.1]), 0.09, 0xc9b294);
        }
    }
    let nod = if act == Act::Doze { 0.14 } else { 0.03 };
    let head = [
        lean + nod,
        chest
            + match act {
                Act::Doze => 0.22,
                Act::Fold => -0.24,
                _ => 0.29,
            },
        0.,
    ];
    bar(m, p([lean, chest, 0.]), p(head), 0.075, 0.07, w.skin, 6);
    ball(m, p(head), 0.155, w.skin);
    let top = |x: f32, y: f32| p([head[0] + x, head[1] + y, 0.]);
    match w.hat {
        Hat::Bare => ball(m, top(-0.035, 0.045), 0.155, w.hair),
        Hat::Long => {
            ball(m, top(-0.04, 0.05), 0.17, w.hair);
            bar(m, top(-0.09, 0.05), top(-0.13, -0.32), 0.15, 0.1, w.hair, 7);
        }
        Hat::Big => ball(m, top(-0.08, 0.09), 0.23, w.hair),
        Hat::Beanie => {
            bar(m, top(0., 0.03), top(-0.03, 0.17), 0.17, 0.11, w.hair, 8);
            ball(m, top(-0.04, 0.2), 0.06, CREAM);
        }
        Hat::Brim => {
            bar(m, top(0.02, 0.07), top(0.02, 0.095), 0.24, 0.24, w.hair, 10);
            bar(m, top(0., 0.09), top(0., 0.23), 0.15, 0.13, w.hair, 8);
        }
    }
    m.2 = old;
}

// Buildings.
/// Window with a frame, sill and lintel, centered on (along, up).
pub(super) fn window(m: &mut Mesh, q: V, f: V, x: f32, y: f32, w: f32, h: f32, trim: u32) {
    part(m, q, f, [x, y, 0.02], [w, h, 0.08], GLASS);
    for s in [-1., 1.] {
        part(m, q, f, [x + s * w / 2., y, 0.07], [0.1, h, 0.16], trim);
    }
    part(m, q, f, [x, y, 0.08], [w, 0.07, 0.09], trim);
    part(
        m,
        q,
        f,
        [x, y + h / 2. + 0.09, 0.07],
        [w + 0.24, 0.2, 0.2],
        trim,
    );
    part(
        m,
        q,
        f,
        [x, y - h / 2. - 0.06, 0.1],
        [w + 0.24, 0.12, 0.28],
        trim,
    );
}
pub(super) fn windows(m: &mut Mesh, q: V, f: V, w: f32, floors: std::ops::Range<usize>, trim: u32) {
    let n = (w / 1.75) as usize;
    for floor in floors {
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * w - w / 2.;
            window(
                m,
                q,
                f,
                x,
                4.55 + (floor as f32 - 1.) * 2.5,
                0.92,
                1.45,
                trim,
            );
        }
    }
}
/// Shell with a flat roof, parapet, cornice and rooftop clutter. `q` is the middle
/// of its front wall.
pub(super) fn shell(m: &mut Mesh, q: V, f: V, [w, h, d]: Pt, wall: u32, trim: u32) {
    part(m, q, f, [0., h / 2., -d / 2.], [w, h, d], wall);
    part(
        m,
        q,
        f,
        [0., h + 0.02, -d / 2.],
        [w - 0.4, 0.1, d - 0.4],
        0x4b4b55,
    );
    part(
        m,
        q,
        f,
        [0., 0.2, -d / 2.],
        [w + 0.1, 0.4, d + 0.1],
        0x67615e,
    );
    for (x, z, a, b) in [
        (0., -0.1, w + 0.16, 0.28),
        (0., -d + 0.1, w + 0.16, 0.28),
        (-w / 2. + 0.08, -d / 2., 0.28, d),
        (w / 2. - 0.08, -d / 2., 0.28, d),
    ] {
        part(m, q, f, [x, h + 0.14, z], [a, 0.42, b], trim);
    }
    part(m, q, f, [0., h - 0.42, 0.06], [w + 0.1, 0.16, 0.26], trim);
    for i in 0..(w / 0.55) as usize {
        let x = i as f32 * 0.55 - w / 2. + 0.3;
        part(m, q, f, [x, h - 0.2, 0.09], [0.2, 0.24, 0.24], trim);
    }
    for i in 1..(d / 1.6) as usize {
        part(
            m,
            q,
            f,
            [0., h + 0.075, i as f32 * -1.6],
            [w - 0.6, 0.02, 0.09],
            0x33323c,
        );
    }
    for i in 0..(w * d / 22.) as usize {
        // Patches from other summers.
        let a = i as f32 * 2.4 + q.0;
        let at = [
            a.sin() * w * 0.36,
            h + 0.09 + i as f32 * 0.008,
            d * (0.38 * (a * 1.7).cos() - 0.5),
        ];
        part(
            m,
            q,
            f,
            at,
            [1.5, 0.02, 1.1],
            [0x5c5a62, 0x3c3a44, 0x68605c][i % 3],
        );
    }
    let seed = (q.0 * 1.7 + q.1 * 0.6).sin();
    let (x, z) = (w * 0.24 * seed.signum(), -d * 0.55);
    part(m, q, f, [x, h + 0.55, z], [1.7, 0.9, 1.3], 0x92a1a6);
    m.drum(on(q, f, x, z), h + 1., 0.08, 0.42, INK, 12);
    part(
        m,
        q,
        f,
        [x - 1.6, h + 0.3, z + 0.2],
        [1.6, 0.3, 0.35],
        0x83949b,
    );
    part(m, q, f, [-x, h + 0.5, z - 0.6], [0.8, 1., 0.8], RUST);
    for i in 0..3 {
        let c = pt(on(q, f, -x * 0.6 + i as f32 * 0.7, z + 1.2), h);
        bar(m, c, [c[0], h + 0.6, c[2]], 0.09, 0.09, STEEL, 6);
    }
}
/// Shop front: lit panes over a stall riser, with a door in one bay.
pub(super) fn front(m: &mut Mesh, q: V, f: V, w: f32, door: i32, frame: u32, lit: u32) {
    let n = (w / 1.5) as i32;
    let b = w / n as f32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * b - w / 2.;
        if i == door {
            part(m, q, f, [x, 1.2, 0.03], [b - 0.3, 2.4, 0.1], frame);
            part(m, q, f, [x, 1.4, 0.1], [b - 0.62, 1.7, 0.06], LIT);
            part(m, q, f, [x + b * 0.26, 1.1, 0.16], [0.06, 0.4, 0.08], STEEL);
            part(m, q, f, [x, 0.03, 0.6], [b, 0.05, 0.9], 0x4a3438);
        } else {
            part(m, q, f, [x, 0.35, 0.05], [b, 0.7, 0.16], frame);
            m.glow(|m| part(m, q, f, [x, 1.65, 0.02], [b - 0.14, 1.8, 0.06], lit));
            // Goods in the window.
            for j in 0..4 {
                let k = [0x5b2a2c, 0x2f4a3c, 0x37304c, 0x6b5a2c][((i + j) % 4) as usize];
                let tall = 0.4 + 0.22 * ((i * 3 + j * 5) % 4) as f32;
                let at = [x + (j as f32 - 1.5) * 0.28, 0.8 + tall / 2., 0.08];
                part(m, q, f, at, [0.2, tall, 0.05], k);
            }
        }
        part(m, q, f, [x - b / 2., 1.4, 0.08], [0.12, 2.8, 0.16], frame);
    }
    part(m, q, f, [w / 2., 1.4, 0.08], [0.12, 2.8, 0.16], frame);
    part(m, q, f, [0., 2.72, 0.08], [w + 0.1, 0.24, 0.2], frame);
}
pub(super) fn awning(m: &mut Mesh, q: V, f: V, x: f32, w: f32, y: f32, ks: [u32; 2]) {
    let n = (w / 0.5) as i32;
    let b = w / n as f32;
    for i in 0..n {
        let k = ks[(i % 2) as usize];
        let l = x + i as f32 * b - w / 2.;
        let p = |x: f32, y: f32, z: f32| pt(on(q, f, x, z), y);
        m.quad(
            [
                p(l, y + 0.6, 0.1),
                p(l + b, y + 0.6, 0.1),
                p(l + b, y, 1.1),
                p(l, y, 1.1),
            ],
            k,
            1.,
        );
        m.quad(
            [
                p(l, y, 1.1),
                p(l + b, y, 1.1),
                p(l + b, y - 0.24, 1.1),
                p(l, y - 0.24, 1.1),
            ],
            k,
            0.9,
        );
    }
}
pub(super) fn fire_escape(m: &mut Mesh, q: V, f: V, x: f32, floors: usize) {
    for i in 0..floors {
        let y = 3.5 + i as f32 * 2.5;
        part(m, q, f, [x, y, 0.5], [3., 0.07, 0.8], 0x3a3438);
        for h in [0.4, 0.8] {
            part(m, q, f, [x, y + h, 0.9], [3., 0.05, 0.05], 0x3a3438);
        }
        for j in 0..7 {
            part(
                m,
                q,
                f,
                [x - 1.5 + j as f32 * 0.5, y + 0.4, 0.9],
                [0.04, 0.8, 0.04],
                0x3a3438,
            );
        }
        if i > 0 {
            for s in [0., 0.4] {
                let a = pt(on(q, f, x - 1.1 + s, 0.65), y - 2.5);
                bar(
                    m,
                    a,
                    pt(on(q, f, x + 0.7 + s, 0.65), y),
                    0.03,
                    0.03,
                    0x3a3438,
                    4,
                );
            }
        }
    }
}
/// Letters down a blade sign, one under the other.
pub(super) fn blade(m: &mut Mesh, q: V, f: V, y: f32, text: &str, size: f32, back: u32, k: u32) {
    let step = size * 13.;
    let h = step * text.len() as f32 + 0.5;
    part(m, q, f, [0., y, 0.], [size * 9., h, 0.3], back);
    neon_box(m, q, f, [0., y, 0.18], size * 8.2, h - 0.2, k);
    for (i, c) in text.chars().enumerate() {
        let y = y + h / 2. - 0.25 - step * (i as f32 + 0.5);
        say(m, q, f, [0., y, 0.17], &c.to_string(), size, 0xfff0d0);
    }
}
/// The theater that everything else on the block leans against.
pub(super) fn bluebird(m: &mut Mesh) {
    let q = V(0., -18.);
    let tan = 0xbda384;
    shell(m, q, E, [12., 9.8, 14.], tan, CREAM);
    // Three bays between pilasters with terra cotta capitals.
    for x in [-5.7, -2.1, 2.1, 5.7] {
        part(m, q, E, [x, 4.6, 0.12], [0.62, 9.2, 0.3], 0xc49474);
        for (y, w) in [(8.6, 0.8), (8.85, 0.95), (0.5, 0.85)] {
            part(m, q, E, [x, y, 0.16], [w, 0.22, 0.44], CREAM);
        }
        part(m, q, E, [x, 8.2, 0.3], [0.34, 0.42, 0.1], 0x3f7d8c);
    }
    for x in [-3.9, 0., 3.9] {
        for dx in [-0.95, 0., 0.95] {
            window(m, q, E, x + dx, 6.7, 0.72, 1.7, CREAM);
        }
        part(m, q, E, [x, 8., 0.1], [2.7, 0.3, 0.12], 0x8a5a3a);
        // Diamond brickwork.
        for i in -3..=3 {
            let y = 9.0 + if i % 2 == 0 { 0.1 } else { -0.05 };
            part(
                m,
                q,
                E,
                [x + i as f32 * 0.38, y, 0.05],
                [0.2, 0.2, 0.1],
                0x8a5a3a,
            );
        }
    }
    part(m, q, E, [0., 10.35, -0.15], [4.6, 0.9, 0.5], tan);
    part(m, q, E, [0., 10.85, -0.15], [4.9, 0.18, 0.66], CREAM);
    // Water tank, skylight and a ghost sign down the long wall.
    let c = |x: f32, y: f32| pt(on(q, E, x, -6.2), y);
    for (x, z) in [(-0.8, -5.4), (0.8, -5.4), (-0.8, -7.), (0.8, -7.)] {
        part(m, q, E, [x + 2.6, 10.8, z], [0.14, 2., 0.14], RUST);
    }
    bar(m, c(2.6, 11.7), c(2.6, 14.), 1.5, 1.42, 0xbb8851, 18);
    for y in [12., 12.8, 13.6] {
        bar(m, c(2.6, y), c(2.6, y + 0.07), 1.53, 1.53, INK, 18);
    }
    bar(m, c(2.6, 14.), c(2.6, 14.9), 1.62, 0.1, 0x4a5458, 18);
    part(m, q, E, [-3., 10.1, -4.6], [2.6, 0.5, 1.7], CREAM);
    for x in [-3.8, -3., -2.2] {
        m.glow(|m| part(m, q, E, [x, 10.38, -4.6], [0.7, 0.06, 1.4], 0xb88848));
    }
    let wall = V(-6., -21.4);
    part(m, wall, W, [0., 6.6, 0.02], [5.4, 3.6, 0.06], 0x35566a);
    part(m, wall, W, [0., 6.6, 0.04], [5.1, 3.3, 0.06], 0xa89468);
    for (y, line, size) in [(7.35, "NERVE", 0.125), (5.8, "TONIC", 0.125)] {
        say(m, wall, W, [0., y, 0.1], line, size, 0x3a1410);
    }
    // Lobby doors, box office and posters.
    part(m, q, E, [0., 1.6, 0.05], [10.6, 3.2, 0.12], 0x2b2a38);
    for x in [-2.9, -1.9, 1.9, 2.9] {
        part(m, q, E, [x, 1.25, 0.13], [0.86, 2.4, 0.08], 0x7a2f34);
        m.glow(|m| part(m, q, E, [x, 1.55, 0.19], [0.5, 1.4, 0.04], LIT));
        part(m, q, E, [x + 0.3, 1.1, 0.24], [0.05, 0.5, 0.05], 0xffc569);
    }
    part(m, q, E, [0., 1.3, 0.3], [1.7, 2.6, 0.6], 0x2f6275);
    m.glow(|m| part(m, q, E, [0., 1.7, 0.62], [1.2, 1., 0.05], 0xffe0a0));
    part(m, q, E, [0., 1.12, 0.72], [1.5, 0.1, 0.3], CREAM);
    for (x, k) in [(-4.5, 0xd0683c), (4.5, 0x5a8fa0)] {
        part(m, q, E, [x, 1.65, 0.12], [1.3, 1.9, 0.08], 0xffc569);
        part(m, q, E, [x, 1.65, 0.17], [1.1, 1.7, 0.05], k);
        m.drum(on(q, E, x, 0.2), 1.5, 0.02, 0.2, INK, 8);
        part(m, q, E, [x, 1.95, 0.21], [0.5, 0.5, 0.03], INK);
        part(m, q, E, [x, 1.1, 0.21], [0.8, 0.14, 0.03], CREAM);
    }
    // Pie-shaped marquee from the 1930s, a name on each side.
    let (l, r, tip) = (V(-5.9, -17.7), V(5.9, -17.7), V(0., -13.4));
    let slab = |m: &mut Mesh, y: f32, h: f32, grow: f32, k: u32| {
        let c = V(0., -16.3);
        let v = [l, tip, r].map(|p| c + (p - c) * grow);
        m.tri(pt(v[0], y + h), pt(v[1], y + h), pt(v[2], y + h), k, 1.);
        m.tri(pt(v[0], y), pt(v[2], y), pt(v[1], y), k, 1.);
        for i in 0..2 {
            let (a, b) = (v[i], v[i + 1]);
            m.quad([pt(a, y), pt(b, y), pt(b, y + h), pt(a, y + h)], k, 1.);
        }
    };
    slab(m, 3.42, 0.3, 1.04, 0x2a4a60);
    m.glow(|m| slab(m, 3.72, 1.02, 1., 0xe8d8b0));
    slab(m, 4.74, 0.24, 1.04, 0x2a4a60);
    slab(m, 4.98, 1.55, 0.98, 0x16305a);
    slab(m, 6.53, 0.16, 1.03, 0x2a4a60);
    for i in -5..=5 {
        let x = i as f32 * 0.95;
        let z = -13.7 - x.abs() * 0.68;
        m.line(V(x, -17.7), V(x, z), 6.7, 0.07, 0x5a9ac0);
    }
    for (a, b, line) in [(l, tip, "SOLD OUT AGAIN"), (tip, r, "NO REFUNDS")] {
        let f = (b - a).unit();
        let c = (a + b) * 0.5;
        say(m, c, f, [0., 4.23, 0.09], line, 0.068, 0x18141c);
        say(m, c, f, [0., 5.74, 0.14], "BLUEBIRD", 0.138, 0x9fe4ff);
        neon_box(m, c, f, [0., 5.74, 0.12], 6.9, 1.36, PINK);
    }
    // The bird itself, on a mast over the point of the marquee.
    let q = V(0., -14.2);
    for y in [6.6, 7.2] {
        part(m, q, CAM, [0., y, 0.], [0.12, 1., 0.12], INK);
    }
    let bird = [
        (-1.5, 8.2),
        (-0.7, 8.1),
        (0., 7.5),
        (0.7, 7.6),
        (1.15, 8.2),
        (1.6, 8.35),
        (1.15, 8.55),
        (0.8, 8.8),
        (0.35, 8.55),
        (-0.5, 9.5),
        (-0.6, 8.6),
        (-1.5, 8.2),
    ];
    let c = pt(on(q, CAM, 0.1, 0.), 8.2);
    for w in bird.windows(2) {
        let p = |(x, y): (f32, f32)| pt(on(q, CAM, x, 0.), y);
        m.tri(c, p(w[0]), p(w[1]), 0x1c4f96, 1.);
    }
    neon(m, q, CAM, 0.05, &bird, 0x58b4ff);
    neon(
        m,
        q,
        CAM,
        0.07,
        &[(-0.5, 8.3), (0.1, 8.1), (0.4, 8.35)],
        0xa8ecff,
    );
    m.glow(|m| ball(m, pt(on(q, CAM, 0.85, 0.1), 8.45), 0.09, 0xfff0c0));
}
pub(super) fn dive_bar(m: &mut Mesh, q: V) {
    shell(m, q, E, [9., 4.4, 4.6], 0x904c39, 0x4a3438);
    part(m, q, E, [0., 1.7, 0.05], [8.6, 3.3, 0.12], 0x2b2630);
    // Glass block so that nobody can see who is inside.
    for i in 0..10 {
        for j in 0..5 {
            for s in [-2.7, 2.7] {
                let at = [s + (i as f32 - 4.5) * 0.25, 1.2 + j as f32 * 0.27, 0.12];
                let k = [0xc05a4a, 0xd08048, 0xa84860][(i * 3 + j * 5) % 3];
                m.glow(|m| part(m, q, E, at, [0.21, 0.23, 0.06], k));
            }
        }
    }
    part(m, q, E, [0., 1.25, 0.14], [1.2, 2.5, 0.1], 0x8a2430);
    m.glow(|m| part(m, q, E, [0., 1.8, 0.2], [0.34, 0.34, 0.04], AMBER));
    awning(m, q, E, 0., 2.6, 2.75, [0x5c1c26, 0x5c1c26]);
    part(m, q, E, [0., 5.65, -0.4], [8.7, 1.8, 0.25], 0x241a26);
    for x in [-3.6, 0., 3.6] {
        part(m, q, E, [x, 4.8, -0.8], [0.12, 1., 0.9], RUST);
    }
    say(m, q, E, [-0.9, 5.65, -0.24], "LAST CALL", 0.115, 0xff6aa8);
    neon_box(m, q, E, [0., 5.65, -0.24], 8.4, 1.55, AQUA);
    // Martini with an olive.
    neon(
        m,
        q,
        E,
        -0.2,
        &[
            (3.1, 5.1),
            (3.7, 5.1),
            (3.4, 5.1),
            (3.4, 5.6),
            (2.9, 6.2),
            (3.9, 6.2),
            (3.4, 5.6),
        ],
        AQUA,
    );
    m.glow(|m| ball(m, pt(on(q, E, 3.45, -0.15), 5.98), 0.12, LIME));
}
pub(super) fn liquor(m: &mut Mesh, q: V) {
    shell(m, q, E, [9., 4.4, 4.6], 0xb8a04c, 0x3f5a48);
    front(m, q, E, 8.4, 4, 0x2e4c3c, 0xd8c890);
    // Shelves of bottles behind bars.
    for x in 0..34 {
        for y in [0.86, 1.5, 2.1] {
            let k = [0x3c6a34, 0x7a4a1c, 0x9c3a2c, 0x44607a][(x * 7 + y as usize * 3) % 4];
            let at = [x as f32 * 0.24 - 4., y + 0.14, 0.14];
            if (at[0] - 2.5).abs() > 0.8 {
                part(m, q, E, at, [0.12, 0.36, 0.05], k);
            }
        }
        if x % 2 == 0 {
            part(
                m,
                q,
                E,
                [x as f32 * 0.24 - 4., 1.7, 0.24],
                [0.035, 1.9, 0.035],
                STEEL,
            );
        }
    }
    awning(m, q, E, 0., 8.8, 2.9, [0x2f6a44, CREAM]);
    part(m, q, E, [0., 5.7, -0.4], [8.7, 1.9, 0.25], 0x1c2a24);
    for x in [-3.6, 0., 3.6] {
        part(m, q, E, [x, 4.8, -0.8], [0.12, 1., 0.9], RUST);
    }
    // One letter gave up years ago. `live` flickers it.
    say(m, q, E, [0., 5.72, -0.23], "LIQ ORS", 0.17, 0x8cff70);
    neon_box(m, q, E, [0., 5.7, -0.24], 8.4, 1.65, RED);
}
pub(super) fn hotel_signs(m: &mut Mesh) {
    fire_escape(m, V(-22.2, -24.6), E, 2.2, 3);
    blade(m, V(-27.6, -23.6), CAM, 7.2, "HOTEL", 0.115, 0x3c1420, RED);
    blade(m, V(17.2, -23.8), CAM, 8.4, "ROOMS", 0.09, 0x17324a, AQUA);
}
pub(super) fn walk_up(m: &mut Mesh, q: V, size: Pt, wall: u32, trim: u32, floors: usize) {
    let [w, _, d] = size;
    shell(m, q, E, size, wall, trim);
    windows(m, q, E, w, 1..floors, trim);
    windows(m, on(q, E, -w / 2., -d / 2.), W, d - 1., 1..floors, trim);
}
/// Taller neighbors behind the front row, and the block behind them.
fn north(m: &mut Mesh) {
    for (x, w, h, wall, trim, floors) in [
        (-10.4, 9.6, 9.8, 0x975645, CREAM, 3),
        (10.4, 9.6, 9.6, 0x896062, 0xb9ae98, 3),
        (-24.4, 6.6, 9.4, 0xa85440, 0xb9ae98, 3),
        (24., 7., 10.2, 0xc49474, 0x5c5048, 3),
        (-38., 9., 7.4, 0x904c39, CREAM, 2),
        (40., 10., 8.4, 0xbda384, 0x5c5048, 2),
        (-57., 9., 9.6, 0xc49474, 0xb9ae98, 3),
        (56., 10., 9.8, 0x975645, CREAM, 3),
    ] {
        walk_up(m, V(x, -31.), [w, h, 6.], wall, trim, floors);
    }
    blade(m, V(-15.8, -29.6), CAM, 8., "HOTEL", 0.115, 0x3c1420, RED);
    blade(m, V(18.4, -29.6), CAM, 8.4, "ROOMS", 0.09, 0x17324a, AQUA);
    for i in -8_i32..=8 {
        let x = i as f32 * 11.4;
        let h = 6.4 + (i * i * 5 % 4) as f32 * 1.4;
        let wall = [0x975645, 0xbda384, 0x896062, 0x904c39][(i + 8) as usize % 4];
        let q = V(x, -40.);
        shell(m, q, E, [10., h, 9.], wall, 0xa89a88);
        windows(m, q, E, 10., 1..3, 0xa89a88);
    }
}
/// Park-in motel along the east side, seen from its balcony doors.
pub(super) fn motel(m: &mut Mesh, q: V, w: f32) {
    let wall = 0xb88c78;
    shell(m, q, W, [w, 5.6, 7.], wall, 0x3f8a88);
    part(m, q, W, [0., 2.85, 0.4], [w, 0.18, 0.8], 0xa89a90);
    part(m, q, W, [0., 5.6, 0.1], [w + 0.4, 0.2, 0.5], 0x3f8a88);
    for h in [0.45, 0.9] {
        part(m, q, W, [0., 2.95 + h, 0.76], [w, 0.06, 0.06], CREAM);
    }
    for i in 0..(w * 2.) as usize {
        part(
            m,
            q,
            W,
            [i as f32 * 0.5 - w / 2. + 0.2, 3.4, 0.76],
            [0.04, 0.9, 0.04],
            CREAM,
        );
    }
    let rooms = (w / 3.2) as i32;
    for i in 0..rooms {
        let x = (i as f32 - (rooms - 1) as f32 / 2.) * 3.2;
        part(m, q, W, [x - 1.5, 2.8, 0.76], [0.12, 5.6, 0.12], CREAM);
        for y in [0., 2.95] {
            let odd = (i + y as i32) % 2 == 0;
            let door = if odd { 0x3f8a88 } else { 0xb0563c };
            part(m, q, W, [x - 0.9, y + 1.1, 0.04], [0.95, 2.1, 0.12], door);
            ball(m, pt(on(q, W, x - 0.6, 0.14), y + 1.05), 0.05, 0xffc040);
            part(m, q, W, [x + 0.6, y + 1.35, 0.03], [1.5, 1.2, 0.1], CREAM);
            if (i * 5 + y as i32) % 3 != 1 {
                m.glow(|m| {
                    part(
                        m,
                        q,
                        W,
                        [x + 0.6, y + 1.35, 0.06],
                        [1.3, 1., 0.08],
                        0xd89048,
                    )
                });
                for c in [-0.5, 0.5] {
                    part(
                        m,
                        q,
                        W,
                        [x + 0.6 + c, y + 1.35, 0.12],
                        [0.34, 1., 0.05],
                        0x8a4a44,
                    );
                }
            } else {
                part(m, q, W, [x + 0.6, y + 1.35, 0.06], [1.3, 1., 0.08], GLASS);
            }
            part(m, q, W, [x + 0.6, y + 0.5, 0.2], [0.8, 0.42, 0.4], 0x83949b);
            m.glow(|m| {
                part(
                    m,
                    q,
                    W,
                    [x - 0.2, y + 1.9, 0.14],
                    [0.14, 0.2, 0.14],
                    0xffd090,
                )
            });
        }
    }
    // Ice machine and a vending machine that keeps the change.
    part(m, q, W, [0.4 - w / 2., 0.9, 0.9], [0.9, 1.8, 0.7], 0x92a1a6);
    m.glow(|m| part(m, q, W, [w / 2. - 1.9, 1., 1.2], [0.8, 1.5, 0.05], 0xc04848));
    part(
        m,
        q,
        W,
        [w / 2. - 1.9, 0.95, 0.85],
        [0.95, 1.9, 0.66],
        0x3a2430,
    );
}
/// Roadside sign with an arrow full of bulbs.
pub(super) fn motel_sign(m: &mut Mesh, q: V) {
    for x in [-2., 2.] {
        part(m, q, CAM, [x, 3.2, 0.], [0.22, 6.4, 0.22], RUST);
    }
    part(m, q, CAM, [0., 7.6, 0.], [7.2, 1.5, 0.36], 0x8a2a38);
    part(m, q, CAM, [0., 5.95, 0.], [6.4, 1.7, 0.36], 0x1f5a60);
    part(m, q, CAM, [0., 4.65, 0.], [5.2, 0.8, 0.3], 0x201c28);
    part(m, q, CAM, [0.5, 8.95, -0.02], [7.2, 0.62, 0.2], 0x5c1c26);
    let p = |x: f32, y: f32| pt(on(q, CAM, x, 0.09), y);
    m.tri(p(-3., 8.2), p(-3., 9.7), p(-4.3, 8.95), 0x5c1c26, 1.);
    say(m, q, CAM, [0., 7.62, 0.24], "VISTA", 0.12, 0xffe090);
    neon_box(m, q, CAM, [0., 7.6, 0.24], 6.9, 1.3, AMBER);
    say(m, q, CAM, [0., 5.97, 0.24], "MO EL", 0.155, 0xff5a9c);
    neon_box(m, q, CAM, [0., 5.95, 0.24], 6.1, 1.5, AQUA);
    say(m, q, CAM, [0.6, 4.65, 0.2], "VACANCY", 0.062, 0xff5040);
    say(m, q, CAM, [-1.95, 4.65, 0.2], "NO", 0.062, 0x3a1414);
}
pub(super) fn festoon(m: &mut Mesh, a: V, b: V) {
    for i in 0..14 {
        let at = |i: i32| {
            let u = i as f32 / 14.;
            pt(a + (b - a) * u, 3.95 - 2.8 * u * (1. - u))
        };
        bar(m, at(i), at(i + 1), 0.015, 0.015, INK, 3);
        let c = at(i);
        m.glow(|m| {
            ball(
                m,
                [c[0], c[1] - 0.1, c[2]],
                0.07,
                [0xffd070, 0xff7050, 0x70c0ff][i as usize % 3],
            )
        });
    }
}
pub(super) fn car_sign(m: &mut Mesh, q: V) {
    for x in [-2.8, 2.8] {
        part(m, q, E, [x, 1.6, 0.], [0.16, 3.2, 0.16], RUST);
    }
    part(m, q, E, [0., 3.5, 0.], [7.6, 1.8, 0.24], 0x243a5a);
    say(m, q, E, [0., 3.85, 0.16], "E-Z CARS", 0.12, 0xffc040);
    say(
        m,
        q,
        E,
        [0., 3., 0.16],
        "MOST OF THEM START",
        0.05,
        0xe0e0d0,
    );
}
/// Backs of the south side: a diner car, a laundry, sheds and bungalows.
/// Stainless diner. Its windows face the back street.
pub(super) fn diner(m: &mut Mesh, q: V) {
    shell(m, q, E, [15., 3., 5.4], 0x8c3a34, STEEL);
    front(m, q, E, 13.4, 4, STEEL, 0xe8a860);
    for (y, k) in [(0.3, STEEL), (2.95, 0xb03a34), (3.2, STEEL)] {
        part(m, q, E, [0., y, 0.16], [15.2, 0.2, 0.26], k);
    }
    for x in [-7., 7.] {
        bar(
            m,
            pt(on(q, E, x, -0.1), 0.),
            pt(on(q, E, x, -0.1), 3.2),
            0.5,
            0.5,
            STEEL,
            12,
        );
    }
    let q = q - V(0., 3.);
    for x in [-3.6, 3.6] {
        part(m, q, E, [x, 3.7, -0.3], [0.12, 1.2, 0.5], RUST);
    }
    part(m, q, E, [0., 4.6, 0.], [9.6, 1.6, 0.24], 0x203a4c);
    say(m, q, E, [-1.35, 4.62, 0.16], "DINER", 0.16, 0xffe0a0);
    say(m, q, E, [3.1, 4.62, 0.16], "24HR", 0.09, RED);
    neon_box(m, q, E, [0., 4.6, 0.16], 9.3, 1.4, AQUA);
}
/// Laundry with a wall of dryers.
pub(super) fn laundry(m: &mut Mesh, q: V) {
    shell(m, q, E, [15., 3.1, 5.4], 0x7f98a0, 0xc8c0b0);
    front(m, q, E, 13.4, 6, 0x4a6a78, 0xb8d8d8);
    for i in 0..9 {
        let c = |z| pt(on(q, E, i as f32 * 1.4 - 5.6, z), 1.6);
        bar(m, c(0.05), c(0.12), 0.42, 0.42, STEEL, 12);
        bar(m, c(0.1), c(0.15), 0.3, 0.3, INK, 12);
    }
    let q = q - V(0., 3.);
    part(m, q, E, [0., 4.4, 0.], [8., 1.4, 0.24], 0x2a4a6a);
    say(m, q, E, [0., 4.4, 0.16], "COIN WASH", 0.105, 0xb0f0ff);
    neon_box(m, q, E, [0., 4.4, 0.16], 7.7, 1.2, 0x5090ff);
}
pub(super) fn bungalow(m: &mut Mesh, q: V, i: usize) {
    let wall = [0x975645, 0xc49474, 0xad5438][i % 3];
    part(m, q, E, [0., 1.4, -3.], [6.8, 2.8, 6.], wall);
    let p = |x: f32, y: f32, z: f32| pt(on(q, E, x, z), y);
    for s in [-1., 1.] {
        let k = [0x4f4a52, 0x5c4a44, 0x46525a][i % 3];
        m.quad(
            [
                p(s * 3.8, 2.6, 0.5),
                p(0., 4.6, 0.5),
                p(0., 4.6, -6.5),
                p(s * 3.8, 2.6, -6.5),
            ],
            k,
            1.,
        );
    }
    m.tri(p(-3.4, 2.8, 0.), p(3.4, 2.8, 0.), p(0., 4.5, 0.), CREAM, 1.);
    window(m, q, E, -1.4, 1.5, 1.2, 1.2, CREAM);
    part(m, q, E, [1.4, 1.1, 0.05], [0.9, 2., 0.1], 0x3f5a50);
}
pub(super) fn south(m: &mut Mesh) {
    // Alley fence and power poles.
    for i in 0..24 {
        let x = i as f32 * 2.2 - 25.3;
        if (-4.5..4.5).contains(&x) {
            continue;
        }
        part(m, V(x, 24.6), E, [0., 0.7, 0.], [0.07, 1.4, 0.07], STEEL);
        for y in [0.35, 0.7, 1.05, 1.38] {
            part(m, V(x, 24.6), E, [1.1, y, 0.], [2.2, 0.025, 0.025], STEEL);
        }
    }
    let poles = [-82., -64., -46., -29., -4.8, 4.8, 28.4, 46., 64., 82.];
    for (i, &x) in poles.iter().enumerate() {
        let q = V(x, 25.4);
        part(m, q, E, [0., 3., 0.], [0.24, 6., 0.24], 0x603e26);
        part(m, q, E, [0., 5.5, 0.], [0.14, 0.14, 2.], 0x603e26);
        bar(
            m,
            [x + 0.3, 4.2, 25.5],
            [x + 0.3, 5., 25.5],
            0.2,
            0.2,
            STEEL,
            8,
        );
        if let Some(&n) = poles.get(i + 1) {
            for dz in [-0.8, 0.8] {
                for j in 0..8 {
                    let at = |j: i32| {
                        let u = j as f32 / 8.;
                        [x + (n - x) * u, 5.55 - 3. * u * (1. - u), 25.4 + dz]
                    };
                    bar(m, at(j), at(j + 1), 0.018, 0.018, INK, 3);
                }
            }
        }
    }
    diner(m, V(-14.5, 31.4));
    laundry(m, V(14.5, 31.4));
    for (x, w, wall, trim) in [
        (-42., 12., 0x9a8468, 0x6a4a3c),
        (42., 12., 0x896062, 0xa89a88),
        (-57., 13., 0x7f98a0, 0x3f5a50),
        (57., 13., 0x975645, 0x3c4464),
        (-77., 12., 0xbda384, 0x5c2c30),
        (77., 12., 0x9a8468, 0x3f5a50),
    ] {
        let q = V(x, 31.4);
        shell(m, q, E, [w, 3.1, 5.4], wall, trim);
        front(m, q, E, w - 1.6, 2, 0x4a3c34, 0xc89858);
        awning(m, q, E, 0., w - 1., 2.7, [trim, CREAM]);
    }
    // Denver bungalows on the next street.
    m.bx([0., -0.02, 45.], [210., 0.05, 12.], 0x558b44);
    m.bx([0., -0.01, 35.4], [210., 0.05, 6.4], 0x454853);
    for i in -8..=8 {
        let q = V(i as f32 * 10.5, 46.);
        bungalow(m, q, (i + 8) as usize);
        models::tree(m, q + V(5.2, -1.), 1.3 + 0.3 * (i as f32).sin());
    }
}
/// Flat ground from corner to corner, with its top at `y`.
pub(super) fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
/// The avenue from `a` to `b`: two bus lanes in the middle, and one lane each way for
/// everybody else. `red` tells how far from the middle the lane is marked.
pub(super) fn busway(m: &mut Mesh, a: f32, b: f32, red: &[f32]) {
    const WHITE: u32 = 0xd2d0c0;
    let along = |m: &mut Mesh, z: f32, w: f32, k: u32| m.line(V(a, z), V(b, z), 0.015, w, k);
    // Pale concrete, with joints.
    slab(m, V(a, -8.2), V(b, -3.), 0.006, 0x77746e);
    for i in 1..((b - a) / 2.5) as i32 {
        let x = a + i as f32 * 2.5;
        m.line(V(x, -8.2), V(x, -3.), 0.009, 0.05, 0x56534e);
    }
    along(m, -5.6, 0.12, WHITE);
    along(m, -2.9, 0.12, WHITE);
    along(m, -0.6, 0.12, WHITE);
    for z in [-8.35, -8.65] {
        along(m, z, 0.13, 0xd8a030);
    }
    // Hatching between the bus lanes and the cars, beside the stations.
    for i in 0..((b - a) / 1.8) as i32 {
        let x = a + i as f32 * 1.8;
        m.line(V(x, -0.7), V(x + 1.5, -2.8), 0.012, 0.13, WHITE);
    }
    // Where people used to park.
    along(m, 3.9, 0.12, WHITE);
    for i in 0..((b - a) / 3.) as i32 {
        let x = a + i as f32 * 3.;
        m.line(V(x, 5.8), V(x + 1.6, 4.), 0.012, 0.13, WHITE);
    }
    let flat = |m: &mut Mesh, x: f32, z: f32, text: &str, size: f32| {
        painted(
            m,
            [x, 0.02, z],
            [1., 0., 0.],
            [0., 0., 1.],
            text,
            size,
            WHITE,
        );
    };
    for (n, &x) in red.iter().enumerate() {
        for s in [-1., 1.] {
            let x = s * x;
            if !(a..b).contains(&x) {
                continue;
            }
            slab(m, V(x - 2.9, -8.1), V(x + 2.9, -5.7), 0.012, 0x93282c);
            let first = (n == 0) == (s > 0.);
            flat(m, x, -6.9, if first { "BUS" } else { "ONLY" }, 0.2);
        }
    }
}
pub(super) fn ground(m: &mut Mesh) {
    // The road is the ground itself. Everything else is laid on top.
    for (z, d) in [(-26.5, 29.), (8.3, 4.6)] {
        m.bx([0., -0.09, z], [54., 0.2, d], WALK);
        // Only the north side has more pavement past the side streets.
        for s in [-1., 1.].into_iter().filter(|_| z < 0.) {
            m.bx([s * 44.5, -0.09, z], [20., 0.2, d], WALK);
        }
        for s in [0., -1., 1.].into_iter().take(if z < 0. { 3 } else { 1 }) {
            let (a, b) = if s == 0. { (-27., 27.) } else { (34.5, 54.5) };
            let edge = if z < 0. { -12.05 } else { 6.05 };
            let (a, b) = if s < 0. { (-b, -a) } else { (a, b) };
            m.line(V(a, edge), V(b, edge), 0.022, 0.26, 0xb4ada0);
            let mut x = a + 2.;
            while x < b {
                m.line(V(x, z - d / 2.), V(x, z + d / 2.), 0.016, 0.05, 0x5e5a56);
                x += 2.;
            }
            let mut y = z - d / 2. + 2.;
            while y < z + d / 2. - 0.5 {
                m.line(V(a, y), V(b, y), 0.016, 0.05, 0x5e5a56);
                y += 2.;
            }
        }
    }
    // Parking lot and alley south of the avenue.
    m.bx([0., -0.095, 18.], [54., 0.2, 14.8], LOT);
    for i in -7..=7 {
        let x = i as f32 * 3.4;
        m.line(V(x, 12.2), V(x, 16.8), 0.014, 0.1, 0xb9b29a);
    }
    m.line(V(-23.8, 12.2), V(23.8, 12.2), 0.02, 0.1, 0xb9b29a);
    busway(m, -25., 25., &[11., 17.4]);
    for s in [-1., 1.] {
        // Zebra crossings at the side streets.
        for i in 0..11 {
            let z = -11.2 + i as f32 * 1.65;
            m.line(V(s * 26., z), V(s * 28.6, z), 0.014, 0.75, 0xd2d0c0);
        }
        m.line(V(s * 25., -11.8), V(s * 25., 5.8), 0.013, 0.3, 0xd2d0c0);
        for z in [-13.4, 7.3] {
            for i in 0..4 {
                let x = s * (28.9 + i as f32 * 1.4);
                m.line(V(x, z - 1.1), V(x, z + 1.1), 0.014, 0.65, 0xd2d0c0);
            }
        }
        for i in 0..5 {
            let z = 11. + i as f32 * 3.;
            m.line(V(s * 31., z), V(s * 31., z + 1.6), 0.013, 0.11, 0xd8a030);
        }
    }
    // Oil, patches, gum and litter.
    for i in 0..46 {
        let f = i as f32;
        let q = V((f * 17.3) % 62. - 31., (f * 9.7) % 44. - 21.);
        let h = 0.024 + 0.0003 * f;
        let v = E.rot(f * 1.9);
        match i % 4 {
            0 => m.line(q, q + v * 0.5, h, 0.36, 0xc9c2ac),
            1 => m.line(q, q + v * 0.34, h, 0.24, 0xa8584a),
            2 => m.line(q, q + v * 0.9, h, 0.5, 0x8c8a78),
            _ => {
                let c = pt(q, h + 0.03);
                bar(
                    m,
                    c,
                    pt(q + v * 0.3, h + 0.03),
                    0.07,
                    0.07,
                    [0x4c7a48, 0x8a5a2c][i / 4 % 2],
                    6,
                );
            }
        }
    }
    for q in MANHOLES {
        m.drum(q, 0.01, 0.012, 0.62, 0x4c4a4e, 28);
        m.ring(q, 0.03, 0.5, 0.05, 0x2c2a30, 20);
        m.ring(q, 0.03, 0.28, 0.05, 0x2c2a30, 16);
    }
}
/// The blocks past the side streets, and the avenue running on out of sight.
fn farther(m: &mut Mesh) {
    for s in [-1., 1.] {
        let ends = |x: (f32, f32)| ((s * x.0).min(s * x.1), (s * x.0).max(s * x.1));
        let paved = |m: &mut Mesh, x: (f32, f32), z: (f32, f32)| {
            let (a, b) = ends(x);
            paving(m, V(a, z.0), V(b, z.1));
        };
        paved(m, (54.5, 61.8), (-41., -12.));
        paved(m, (34.5, 61.8), (6., 10.6));
        paved(m, (69.4, 105.), (-41., -12.));
        paved(m, (69.4, 105.), (6., 30.));
        let (a, b) = ends((34.5, 61.8));
        slab(m, V(a, 10.6), V(b, 25.4), 0.012, LOT);
        for (a, b) in [(37.4, 59.4), (71.6, 104.)] {
            let (a, b) = ends((a, b));
            busway(m, a, b, &[42.4, 53.6, 78., 86.]);
        }
        for x in [36., 60.6, 70.4] {
            zebra(m, V(s * x, -11.2), V(s * x, 5.4), 1.1);
        }
        for z in [-13.4, 7.3] {
            zebra(m, V(s * 63.2, z), V(s * 68., z), 1.);
        }
        dashes(m, V(s * 65.6, -40.), V(s * 65.6, -15.), 0xd8a030);
        dashes(m, V(s * 65.6, 9.), V(s * 65.6, 30.), 0xd8a030);
        // Parking bays.
        for z in [11.8, 15.8, 19.9] {
            m.line(V(s * 56.2, z), V(s * 61.4, z), 0.02, 0.1, 0xb9b29a);
        }
        for i in 0..5 {
            let x = s * (45.2 + i as f32 * 2.7);
            m.line(V(x, 19.2), V(x, 23.6), 0.02, 0.1, 0xb9b29a);
        }
        // Corner shops past the last crossing.
        for (n, x) in [76., 90.].into_iter().enumerate() {
            let n = n + usize::from(s > 0.) * 2;
            let wall = [0xbda384, 0x904c39, 0xc49474, 0x896062][n];
            let trim = [0x3f5a50, CREAM, 0x3c4464, 0xa89a88][n];
            for z in [-19., 19.] {
                let q = V(s * x, z);
                walk_up(m, q, [12.4, 5. + (n % 3) as f32 * 1.7, 9.], wall, trim, 2);
                let lit = [0xc89858, 0x9a7a9a, 0x6a98a0, 0xc8a058][n];
                front(m, q, E, 11., n as i32 + 1, trim, lit);
                awning(m, q, E, 0., 11.4, 2.75, [trim, CREAM]);
            }
        }
        for (x, z) in FAR_LAMPS {
            let (q, side) = (V(s * x, z), if z < 0. { 1.4 } else { -1.4 });
            let arm = V(0., side);
            bar(m, pt(q, 0.), pt(q, 5.4), 0.09, 0.06, 0x4a4c50, 7);
            bar(m, pt(q, 5.4), pt(q + arm, 5.7), 0.05, 0.04, 0x4a4c50, 5);
            part(m, q + arm, E, [0., 5.66, 0.], [0.24, 0.12, 0.6], 0x4a4c50);
            m.glow(|m| part(m, q + arm, E, [0., 5.58, 0.], [0.34, 0.1, 0.7], 0xffc070));
        }
        for (x, z) in [
            (41.8, -2.5),
            (54.2, -2.5),
            (54.2, -0.9),
            (56.6, -5.6),
            (61., -5.4),
            (56.7, -3.),
        ] {
            prop(m, [s * x, 0., z], |m| cone(m, V(s * x, z)));
        }
        for i in 0..11 {
            let q = V(s * (36.4 + i as f32 * 2.3), 24.6);
            part(m, q, E, [0., 0.7, 0.], [0.07, 1.4, 0.07], STEEL);
            for y in [0.35, 0.7, 1.05, 1.38] {
                part(m, q, E, [0., y, 0.], [2.3, 0.025, 0.025], STEEL);
            }
        }
        // Street signs, now that there are two more corners.
        let q = V(s * 62.4, 7.2);
        bar(m, pt(q, 0.), pt(q, 4.8), 0.08, 0.07, 0x4a4c50, 8);
        part(m, q, E, [0., 4.4, 0.1], [2.3, 0.42, 0.06], 0x2c6248);
        say(m, q, E, [0., 4.4, 0.16], "E COLFAX", 0.034, 0xf0f0e0);
        trolley(m, V(s * 61., -17.4), V(0.4, 1.).unit());
        models::tree(m, V(s * 70.6, 11.), 1.2);
        models::tree(m, V(s * 70.4, -14.4), 1.1);
        for (x, z, k) in [
            (63.6, 27., 0x6a7480),
            (67.4, -28., 0x7a3a34),
            (63.8, -36., 0x8c7c4c),
        ] {
            street::car(m, V(s * x, z), W, k, 0., false);
        }
        for (x, z, k) in [
            (75., -10.5, 0x9a948a),
            (83., -10.5, 0x3f5a50),
            (78., 2.4, 0x4c4460),
        ] {
            street::car(m, V(s * x, z), E, k, 0., false);
        }
    }
}
const FAR_LAMPS: [(f32, f32); 4] = [(39.6, -12.8), (52., -12.8), (49.6, 6.7), (61., -12.8)];
/// Everything with a name that is not the Bluebird. West to east as on the real avenue.
fn places(m: &mut Mesh) {
    let front = -18.9;
    one_up(m, V(-56.6, front), 10.4, 9.);
    fillmore(m, V(-42.8, front), 17., 12.);
    ogden(m, V(-20.6, front), 12., 11.);
    voodoo(m, V(-10.4, front), 7.6, 9.);
    petes(m, V(10.4, front), 7.6, 9.);
    biscuits(m, V(20.6, front), 12., 9.);
    lost_lake(m, V(38.4, front), 8., 9.);
    liquor(m, LIQUOR);
    dive_bar(m, V(56.6, front));
    seven_eleven(m, V(-42.1, 16.6), W, 11., 7.);
    seven_pole(m, V(-60.6, 10.9));
    pumps(m, V(-50., 15.4), 4., 1.4);
    // The motel, and a lot full of cars that mostly start.
    motel(m, V(35.1, 16.6), 11.);
    motel_sign(m, V(38., 24.4));
    tires(m, V(50., 15.4), 4.);
    car_sign(m, V(54., 24.4));
    for x in [44.4, 53., 61.6] {
        for z in [11., 23.4] {
            part(m, V(x, z), E, [0., 2., 0.], [0.1, 4., 0.1], RUST);
        }
        festoon(m, V(x, 11.), V(x, 23.4));
    }
    for z in [11., 23.4] {
        festoon(m, V(44.4, z), V(53., z));
        festoon(m, V(53., z), V(61.6, z));
    }
}
const LIQUOR: V = V(46.8, -18.9);
pub(super) const MANHOLES: [V; 4] = [V(-3.6, -9.6), V(12.4, 1.2), V(-20., 0.8), V(3.6, 20.6)];
/// Where somebody had a worse night than the rest.
pub(super) fn crime_scene(m: &mut Mesh) {
    let c = V(0., -4.6);
    let corner = [V(-4.6, -3.1), V(4.6, -3.1), V(4.6, 3.), V(-4.6, 3.)].map(|v| c + v);
    for q in corner {
        bar(m, pt(q, 0.), pt(q, 1.15), 0.05, 0.05, 0xb8b0a0, 6);
        bar(m, pt(q, 0.), pt(q, 0.1), 0.26, 0.2, 0xd0683c, 10);
    }
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        for j in 0..18 {
            // The west side came loose and trails on the road.
            let at = |j: i32, dy: f32| {
                let u = j as f32 / 18.;
                let sag = if i == 3 { 2.6 } else { 0.9 } * u * (1. - u);
                let twist = 0.05 * (u * 23.).sin();
                let p = a + (b - a) * u + out((b - a).unit()) * twist;
                pt(p, 1.02 - sag + dy)
            };
            let k = if j % 3 == 2 { INK } else { TAPE };
            m.quad(
                [at(j, -0.1), at(j + 1, -0.1), at(j + 1, 0.1), at(j, 0.1)],
                k,
                1.,
            );
        }
    }
    // Chalk outline, and one for the scooter.
    let body = [
        (-0.3, 1.75),
        (0., 1.95),
        (0.3, 1.75),
        (0.22, 1.42),
        (0.95, 1.7),
        (1.3, 1.45),
        (0.5, 0.95),
        (0.42, 0.2),
        (0.95, -0.95),
        (0.62, -1.1),
        (0.05, -0.15),
        (-0.5, -1.),
        (-1.1, -0.7),
        (-0.95, -0.42),
        (-0.55, -0.55),
        (-0.4, 0.3),
        (-0.5, 1.),
        (-1.2, 0.5),
        (-1.4, 0.75),
        (-0.65, 1.42),
        (-0.22, 1.42),
        (-0.3, 1.75),
    ];
    let q = c + V(-1.2, 0.1);
    let turn = |(x, y): (f32, f32)| q + V(x, -y).rot(0.9) * 0.95;
    for w in body.windows(2) {
        m.line(turn(w[0]), turn(w[1]), 0.034, 0.1, 0xf4f2ea);
    }
    let q = c + V(2.2, 1.);
    let ride = [(-0.8, 0.), (0.7, 0.), (0.95, 1.1), (0.6, 1.1), (1.25, 1.1)];
    for w in ride.windows(2) {
        let p = |(x, y): (f32, f32)| q + V(x, -y).rot(-0.4);
        m.line(p(w[0]), p(w[1]), 0.034, 0.1, 0xf4f2ea);
    }
    for (x, y) in [(-0.8, 0.), (0.7, 0.)] {
        m.ring(q + V(x, -y).rot(-0.4), 0.036, 0.22, 0.07, 0xf4f2ea, 14);
    }
    for (i, (x, z)) in [
        (-3.6, 1.9),
        (-3.3, -1.9),
        (0.6, -1.5),
        (0.7, 1.9),
        (3.7, -1.4),
        (3.8, 2.1),
    ]
    .into_iter()
    .enumerate()
    {
        let q = c + V(x, z);
        prop(m, pt(q, 0.), |m| {
            part(m, q, CAM, [0., 0.2, 0.], [0.32, 0.4, 0.22], TAPE);
            say(
                m,
                q,
                CAM,
                [0., 0.22, 0.13],
                &(i + 1).to_string(),
                0.034,
                0x100c08,
            );
        });
    }
    // Exhibit three: a burrito, still warm.
    bar(
        m,
        pt(c + V(0.9, -1.1), 0.09),
        pt(c + V(1.4, -0.9), 0.09),
        0.09,
        0.08,
        0xc8b8a0,
        8,
    );
}

// Cover. Each piece fills its footprint and reaches its roof height.
pub(super) fn cruiser(m: &mut Mesh, p: V) {
    let f = if p.0 < 0. { E } else { V(-1., 0.) };
    street::car(m, p, f, 0xd8dcde, 0., false);
    part(m, p, f, [-0.15, 1.6, 0.], [0.44, 0.08, 1.3], INK);
    for s in [-1., 1.] {
        part(m, p, f, [0., 0.76, s * 0.93], [2.5, 0.13, 0.05], 0x2c4c8c);
        part(m, p, f, [2.32, 0.5, s * 0.42], [0.12, 0.62, 0.1], INK);
    }
    part(m, p, f, [2.36, 0.62, 0.], [0.1, 0.12, 1.2], INK);
}
pub(super) fn dumpster(m: &mut Mesh, p: V, w: f32, d: f32) {
    let k = if p.1 < 0. { 0x3d5c48 } else { 0x44546c };
    part(m, p, E, [0., 0.72, 0.], [w, 1.24, d], k);
    for i in 0..6 {
        let x = (i as f32 - 2.5) * w / 6.2;
        part(m, p, E, [x, 0.72, d / 2.], [0.09, 1.1, 0.1], 0x2e3c38);
    }
    part(m, p, E, [0., 1.33, 0.], [w + 0.08, 0.1, d + 0.08], 0x2e3c38);
    part(
        m,
        p,
        E,
        [-w * 0.25, 1.66, -d * 0.1],
        [w * 0.46, 0.08, d * 0.8],
        INK,
    );
    for x in [-0.9, 0.9] {
        part(m, p, E, [x, 0.08, 0.], [0.2, 0.16, d * 0.8], INK);
    }
    // Overflow.
    for i in 0..9 {
        let f = i as f32;
        let q = p + V((f * 1.7).sin() * w * 0.36, (f * 2.9).sin() * d * 0.3);
        ball(m, pt(q, 1.42), 0.28, [0x23232c, 0x35323c, 0x8c8a84][i % 3]);
    }
    part(m, p, E, [0.5, 1.5, 0.1], [0.8, 0.36, 0.6], 0xa07a50);
    for (x, z, r, k) in [
        (-0.75, 0.3, 0.3, 0x3c3a46),
        (-0.3, 0.34, 0.36, 0x4c4a58),
        (0.05, 0.24, 0.24, 0x3c3a46),
    ] {
        ball(m, pt(p + V(x, d / 2. + z), r * 0.8), r, k);
    }
}
pub(super) fn sofa(m: &mut Mesh, p: V, w: f32, d: f32) {
    let (k, dark) = if p.0 < 0. {
        (0x7c6a3c, 0x5c4e2c)
    } else {
        (0x7a4a4c, 0x5a3438)
    };
    part(m, p, E, [0., 0.26, 0.], [w, 0.4, d], dark);
    part(m, p, E, [0., 0.76, -d * 0.36], [w, 0.88, d * 0.28], k);
    for s in [-1., 1.] {
        part(m, p, E, [s * (w / 2. - 0.16), 0.5, 0.], [0.32, 0.84, d], k);
        part(m, p, E, [s * 0.52, 0.56, 0.14], [0.98, 0.24, d * 0.62], k);
    }
    // Stuffing, a stain and an offer nobody took.
    ball(m, pt(p + V(0.7, 0.3), 0.7), 0.12, CREAM);
    if p.0 > 0. {
        part(m, p, E, [-0.4, 0.92, 0.02], [1.1, 0.5, 0.05], 0xc8b890);
        say(m, p, E, [-0.4, 0.92, 0.06], "FREE", 0.036, 0x18141c);
        // A cat has accepted.
        bar(
            m,
            pt(p + V(0.4, 0.15), 0.8),
            pt(p + V(0.8, 0.1), 0.8),
            0.14,
            0.15,
            0x3a3436,
            8,
        );
        ball(m, pt(p + V(0.32, 0.2), 0.88), 0.12, 0x3a3436);
    }
}
pub(super) fn news_boxes(m: &mut Mesh, p: V, w: f32) {
    for i in 0..5 {
        let x = (i as f32 - 2.) * w / 5.;
        let k = [0x8a2a38, 0x2f5a7a, 0xa8843c, 0x3f6a4c, 0x6a6470][i as usize];
        part(m, p, E, [x, 0.74, 0.], [w / 5. - 0.05, 0.92, 0.9], k);
        part(m, p, E, [x, 0.15, 0.], [0.14, 0.3, 0.5], INK);
        part(m, p, E, [x, 0.88, 0.46], [0.4, 0.4, 0.05], 0xb8b4a4);
        part(m, p, E, [x, 0.6, 0.47], [0.3, 0.06, 0.06], STEEL);
    }
}
pub(super) fn van(m: &mut Mesh, p: V, w: f32, d: f32) {
    let m = &mut m.coat();
    let left = p.0 <= 0.;
    let medics = p.0 == 0.;
    let f = if left { V(-1., 0.) } else { E };
    let (body, band) = if medics {
        (0xd0ccc0, 0xc8642c)
    } else if left {
        (0xb8b2a4, 0x8a2a38)
    } else {
        (0x5f7a86, 0xc88a3c)
    };
    part(m, p, f, [-0.7, 1.36, 0.], [w - 1.4, 2.06, d], body);
    part(
        m,
        p,
        f,
        [w / 2. - 0.72, 0.86, 0.],
        [1.44, 1.06, d * 0.94],
        body,
    );
    part(
        m,
        p,
        f,
        [w / 2. - 1., 1.72, 0.],
        [0.86, 0.74, d * 0.88],
        GLASS,
    );
    part(
        m,
        p,
        f,
        [w / 2. - 1.05, 2.13, 0.],
        [0.94, 0.12, d * 0.9],
        body,
    );
    part(m, p, f, [-0.7, 0.72, 0.], [w - 1.36, 0.2, d + 0.04], band);
    part(m, p, f, [w / 2. - 0.06, 0.5, 0.], [0.16, 0.24, d], INK);
    for x in [-w / 2. + 0.95, w / 2. - 0.95] {
        for s in [-1., 1.] {
            let c = |z: f32| pt(on(p, f, x, s * z), 0.42);
            bar(m, c(d / 2. - 0.3), c(d / 2. + 0.02), 0.42, 0.42, INK, 14);
            bar(m, c(d / 2.), c(d / 2. + 0.05), 0.2, 0.2, STEEL, 10);
        }
    }
    for s in [-1., 1.] {
        m.glow(|m| {
            part(
                m,
                p,
                f,
                [w / 2., 0.92, s * 0.72],
                [0.06, 0.2, 0.3],
                0xffe8b0,
            );
            part(
                m,
                p,
                f,
                [-w / 2., 0.8, s * 0.86],
                [0.06, 0.3, 0.16],
                0xb02418,
            );
        });
    }
    let text = if medics {
        "PARAMEDICS"
    } else if left {
        "FLOWERS BY WIRETAP"
    } else {
        "ACE MOVERS"
    };
    let size = if medics {
        0.055
    } else if left {
        0.032
    } else {
        0.058
    };
    let at = if left { 0.7 } else { -0.7 };
    say(
        m,
        p,
        E,
        [at, 1.55, d / 2. + 0.05],
        text,
        size,
        if left { 0x7a2c34 } else { 0xe8c070 },
    );
    if left && !medics {
        // Nothing suspicious about the dish.
        bar(
            m,
            pt(p, 2.3),
            pt(p + V(-0.2, 0.1), 2.62),
            0.06,
            0.36,
            STEEL,
            12,
        );
    }
}
pub(super) fn barriers(m: &mut Mesh, p: V, w: f32) {
    for s in [-1., 0., 1.] {
        let q = p + V(s * w / 3., 0.);
        part(m, q, E, [0., 0.16, 0.], [w / 3. - 0.06, 0.32, 1.], 0x9a948a);
        part(
            m,
            q,
            E,
            [0., 0.45, 0.],
            [w / 3. - 0.06, 0.34, 0.66],
            0x9a948a,
        );
        part(
            m,
            q,
            E,
            [0., 0.86, 0.],
            [w / 3. - 0.06, 0.68, 0.4],
            0xa8a298,
        );
        for j in -2..=2 {
            let k = if j % 2 == 0 { 0xc8642c } else { 0xd8d2c4 };
            part(m, q, E, [j as f32 * 0.31, 0.92, 0.21], [0.3, 0.26, 0.04], k);
        }
    }
    for x in [-w / 2. + 0.25, w / 2. - 0.25] {
        m.glow(|m| ball(m, pt(p + V(x, 0.), 1.26), 0.11, AMBER));
    }
}
pub(super) fn pipes(m: &mut Mesh, p: V, w: f32, d: f32) {
    // Water main that has been going in since spring.
    for (z, y) in [(-1., 0.5), (0., 0.5), (1., 0.5), (-0.5, 1.2), (0.5, 1.2)] {
        let z = z * d / 3.;
        let c = |x: f32| pt(p + V(x, z), y);
        bar(m, c(-w / 2.), c(w / 2.), 0.5, 0.5, 0x9c968c, 16);
        for s in [-1., 1.] {
            bar(
                m,
                c(s * (w / 2. - 0.3)),
                c(s * (w / 2. + 0.01)),
                0.56,
                0.56,
                0xaaa498,
                16,
            );
            bar(
                m,
                c(s * w / 2.),
                c(s * (w / 2. + 0.02)),
                0.38,
                0.38,
                INK,
                16,
            );
        }
    }
    for x in [-1., 1.] {
        part(m, p, E, [x, 0.06, 0.], [0.16, 0.12, d], 0x6a4e39);
        part(m, p, E, [x, 1.68, 0.], [0.1, 0.04, d * 0.6], 0xc88a3c);
    }
}
pub(super) fn cone(m: &mut Mesh, q: V) {
    part(m, q, E, [0., 0.03, 0.], [0.4, 0.05, 0.4], 0xc8642c);
    bar(m, pt(q, 0.05), pt(q, 0.72), 0.17, 0.04, 0xd0683c, 10);
    bar(m, pt(q, 0.36), pt(q, 0.5), 0.118, 0.09, 0xe0dccc, 10);
}
pub(super) fn shelter(m: &mut Mesh, p: V, w: f32, d: f32) {
    let k = 0x3c4450;
    for x in [-w / 2. + 0.08, 0., w / 2. - 0.08] {
        for z in [-d / 2. + 0.08, d / 2. - 0.08] {
            part(m, p, E, [x, 1.15, z], [0.1, 2.3, 0.1], k);
        }
    }
    part(m, p, E, [0., 2.3, 0.], [w, 0.2, d], k);
    part(m, p, E, [0., 0.05, 0.], [w, 0.08, d], 0x77736e);
    for s in [-1., 1.] {
        part(
            m,
            p,
            E,
            [s * w / 4., 1.25, -d / 2. + 0.08],
            [w / 2. - 0.2, 1.7, 0.05],
            0x5a7a84,
        );
        part(
            m,
            p,
            E,
            [s * w / 4., 1.25, -d / 2. + 0.12],
            [0.8, 0.05, 0.03],
            0xb0a48c,
        );
    }
    // Advertising panel at one end.
    part(m, p, E, [w / 2. - 0.09, 1.2, 0.], [0.16, 1.9, d - 0.2], k);
    m.glow(|m| {
        part(
            m,
            p,
            E,
            [w / 2. - 0.19, 1.25, 0.],
            [0.05, 1.6, d - 0.44],
            0x7898a8,
        )
    });
    part(m, p, E, [-0.4, 0.5, -0.24], [2.4, 0.1, 0.5], 0xbb7244);
    for x in [-1.4, 0.6] {
        part(m, p, E, [x, 0.25, -0.24], [0.1, 0.5, 0.4], k);
    }
    m.glow(|m| part(m, p, E, [0., 2.17, 0.], [w - 0.5, 0.05, 0.14], 0xffe0b0));
    part(
        m,
        p,
        E,
        [-w / 2. - 0.02, 2.65, d / 2.],
        [0.7, 0.62, 0.07],
        0x9c2c34,
    );
    say(
        m,
        p,
        E,
        [-w / 2. - 0.02, 2.65, d / 2. + 0.06],
        "15",
        0.05,
        0xfff0e0,
    );
}
pub(super) fn bench(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.55, 0.05], [w, 0.12, d * 0.8], 0xbb8851);
    part(
        m,
        p,
        E,
        [0., 0.86, -d / 2. + 0.12],
        [w, 0.68, 0.2],
        0xa89a7c,
    );
    let ad = if p.0 < 0. {
        "INJURED? CALL ED"
    } else {
        "THIS BENCH 4 RENT"
    };
    say(m, p, E, [0., 0.94, -d / 2. + 0.25], ad, 0.026, 0x8a2a38);
    for x in [-w / 2. + 0.12, w / 2. - 0.12] {
        part(m, p, E, [x, 0.4, 0.], [0.2, 0.8, d], 0x77736e);
    }
}
pub(super) fn trolley(m: &mut Mesh, q: V, f: V) {
    let m = &mut m.coat();
    prop(m, pt(q, 0.), |m| cart(m, q, f));
}
pub(super) fn cart(m: &mut Mesh, q: V, f: V) {
    let p = |x: f32, y: f32, z: f32| pt(on(q, f, x, z), y);
    for i in 0..=5 {
        let x = i as f32 * 0.17 - 0.45;
        for z in [-0.28, 0.28] {
            bar(m, p(x, 0.45, z), p(x, 0.95, z), 0.014, 0.014, STEEL, 3);
        }
    }
    for y in [0.45, 0.62, 0.8, 0.95] {
        for z in [-0.28, 0.28] {
            bar(m, p(-0.47, y, z), p(0.44, y, z), 0.018, 0.018, STEEL, 4);
        }
        for x in [-0.47, 0.44] {
            bar(m, p(x, y, -0.28), p(x, y, 0.28), 0.018, 0.018, STEEL, 4);
        }
    }
    part(m, q, f, [0., 0.44, 0.], [0.9, 0.03, 0.54], STEEL);
    bar(
        m,
        p(-0.62, 1.05, -0.28),
        p(-0.62, 1.05, 0.28),
        0.035,
        0.035,
        0x9c2c34,
        6,
    );
    for (x, z) in [(-0.38, -0.24), (-0.38, 0.24), (0.38, -0.24), (0.38, 0.24)] {
        ball(m, p(x, 0.09, z), 0.09, INK);
        bar(m, p(x, 0.12, z), p(x, 0.45, z), 0.02, 0.02, STEEL, 4);
    }
    // Worldly goods.
    for (x, y, r, k) in [
        (-0.2, 0.8, 0.27, 0x4c5a68),
        (0.18, 0.78, 0.25, 0x6a5a48),
        (0., 1.02, 0.2, 0x8a7a54),
    ] {
        ball(m, p(x, y, 0.), r, k);
    }
}
pub(super) fn trolleys(m: &mut Mesh, p: V, w: f32, d: f32) {
    // Three carts nose to tail against a pallet stack that sets the height.
    for i in 0..6 {
        part(
            m,
            p,
            E,
            [-w / 2. + 0.65, 0.1 + i as f32 * 0.2, 0.],
            [1.3, 0.09, d],
            0xbb7244,
        );
        for x in [-0.55, 0., 0.55] {
            part(
                m,
                p,
                E,
                [-w / 2. + 0.65 + x, 0.19 + i as f32 * 0.2, 0.],
                [0.12, 0.1, d],
                0x6a4e39,
            );
        }
    }
    for i in 0..3 {
        trolley(m, p + V(0.3 + i as f32 * 0.42, 0.), E);
    }
}
pub(super) fn phone(m: &mut Mesh, p: V, w: f32) {
    let k = 0x365a78;
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let at = |v: f32| v * (w / 2. - 0.06);
        part(m, p, E, [at(x), 1.1, at(z)], [0.12, 2.2, 0.12], k);
    }
    part(m, p, E, [0., 2.25, 0.], [w, 0.3, w], k);
    m.glow(|m| {
        part(m, p, E, [0., 2.27, w / 2.], [w - 0.3, 0.2, 0.05], 0xd8e0d0);
        part(m, p, W, [0., 2.27, w / 2.], [w - 0.3, 0.2, 0.05], 0xd8e0d0);
        part(m, p, E, [0., 2.08, 0.], [w - 0.4, 0.04, w - 0.4], 0xe0f0f0);
    });
    part(m, p, E, [0., 0.05, 0.], [w, 0.08, w], 0x77736e);
    part(
        m,
        p,
        E,
        [0., 1.05, -w / 2. + 0.06],
        [w - 0.2, 1.9, 0.04],
        0x5a7a84,
    );
    part(
        m,
        p,
        E,
        [w / 2. - 0.06, 1.05, 0.],
        [0.04, 1.9, w - 0.2],
        0x5a7a84,
    );
    part(m, p, E, [0., 1.35, -w / 2. + 0.22], [0.42, 0.66, 0.24], INK);
    // The handset has been hanging for a decade.
    let a = pt(p + V(0.25, -w / 2. + 0.36), 1.2);
    bar(m, a, [a[0], 0.6, a[2]], 0.018, 0.018, STEEL, 4);
    bar(
        m,
        [a[0], 0.42, a[2]],
        [a[0], 0.64, a[2]],
        0.05,
        0.05,
        INK,
        6,
    );
    part(m, p, E, [0., 0.45, w / 2. - 0.05], [w - 0.2, 0.7, 0.04], k);
}
pub(super) fn hut(m: &mut Mesh, p: V, w: f32, d: f32) {
    let left = p.0 < 0.;
    let (wall, trim, name, k) = if left {
        (0x8c7a3c, 0x3f5a48, "CHECKS CASHED", 0xffd040)
    } else {
        (0x6a4a54, 0xb08a4c, "BAIL BONDS", 0xff5a4a)
    };
    part(m, p, E, [0., 1.4, 0.], [w, 2.8, d], wall);
    part(m, p, E, [0., 2.96, 0.], [w, 0.48, d], trim);
    part(
        m,
        p,
        E,
        [0., 0.18, 0.],
        [w + 0.04, 0.36, d + 0.04],
        0x55504e,
    );
    part(m, p, E, [0.5, 3.15, -0.8], [1., 0.09, 1.], 0x83949b);
    // Teller window with bars on the south, door on the west.
    let q = p + V(0., d / 2.);
    m.glow(|m| part(m, q, E, [-0.5, 1.5, 0.02], [1.7, 1.1, 0.06], 0xe0b060));
    for i in 0..7 {
        part(
            m,
            q,
            E,
            [-1.25 + i as f32 * 0.25, 1.5, 0.09],
            [0.04, 1.1, 0.04],
            INK,
        );
    }
    part(m, q, E, [-0.5, 0.88, 0.16], [1.9, 0.1, 0.32], trim);
    part(m, q, E, [1.1, 1.1, 0.04], [0.8, 2., 0.08], 0x4a3438);
    let size = if left { 0.038 } else { 0.05 };
    part(m, q, E, [0., 2.52, 0.1], [w - 0.1, 0.62, 0.14], INK);
    say(m, q, E, [0., 2.52, 0.2], name, size, k);
    let q = p - V(w / 2., 0.);
    window(m, q, W, 1., 1.5, 1.2, 1.1, trim);
    part(m, q, W, [-1.2, 1.1, 0.04], [0.9, 2.1, 0.1], 0x4a3438);
    m.glow(|m| part(m, q, W, [-1.2, 1.5, 0.1], [0.5, 0.6, 0.04], 0xe0b060));
    if left {
        // Dollar sign, also barred.
        neon(
            m,
            q,
            W,
            0.16,
            &[
                (0.35, 2.45),
                (-0.05, 2.6),
                (-0.4, 2.42),
                (0.35, 2.05),
                (0., 1.88),
                (-0.4, 2.02),
            ],
            LIME,
        );
    }
}
/// The long white bus of the center lanes, and the same one right behind it.
pub(super) fn long_bus(m: &mut Mesh, p: V, w: f32, d: f32) {
    let m = &mut m.coat();
    const WHITE: u32 = 0xdad8ce;
    const BLUE: u32 = 0x27408f;
    const DARK: u32 = 0x14202b;
    let f = V(-1., 0.);
    // The joint is a little behind the middle.
    let joint = -1.;
    part(m, p, f, [0., 0.4, 0.], [w - 0.1, 0.34, d - 0.06], INK);
    for x in [3.5, 0.2, -3.7] {
        for s in [-1., 1.] {
            let c = |z: f32| pt(on(p, f, x, s * z), 0.46);
            bar(
                m,
                c(d / 2. - 0.4),
                c(d / 2. + 0.02),
                0.46,
                0.46,
                0x16161c,
                16,
            );
            bar(m, c(d / 2.), c(d / 2. + 0.04), 0.24, 0.24, STEEL, 12);
        }
    }
    part(
        m,
        p,
        f,
        [w / 2. - 0.08, 0.48, 0.],
        [0.24, 0.4, d + 0.02],
        INK,
    );
    let start = m.0.len();
    let halves = [(joint + 0.35, w / 2.), (-w / 2., joint - 0.35)];
    for (a, b) in halves {
        let (x, l) = ((a + b) / 2., b - a);
        part(m, p, f, [x, 0.98, 0.], [l, 0.86, d], WHITE);
        part(m, p, f, [x, 0.86, 0.], [l - 0.1, 0.1, d + 0.03], 0xb02a30);
        part(m, p, f, [x, 1.38, 0.], [l, 0.12, d + 0.02], BLUE);
        part(m, p, f, [x, 1.98, 0.], [l - 0.04, 1.1, d - 0.03], DARK);
        part(m, p, f, [x, 2.72, 0.], [l, 0.44, d], WHITE);
        part(m, p, f, [x, 2.96, 0.], [l - 0.2, 0.1, d - 0.4], WHITE);
        // Posts between the windows, and doors on the side of the platform.
        let n = (l / 1.05) as i32;
        for i in 0..=n {
            let x = a + 0.06 + i as f32 * (l - 0.12) / n as f32;
            part(m, p, f, [x, 1.98, 0.], [0.1, 1.12, d + 0.02], BLUE);
        }
        // Empty seats under cold light.
        for i in 0..n {
            let x = a + 0.06 + (i as f32 + 0.5) * (l - 0.12) / n as f32;
            for s in [-1., 1.] {
                m.glow(|m| part(m, p, f, [x, 2.32, s * d / 2.], [0.7, 0.12, 0.03], 0xb8c8c0));
            }
        }
    }
    // Bellows.
    for i in 0..5 {
        let x = joint - 0.32 + i as f32 * 0.16;
        let wide = d - if i % 2 == 0 { 0.1 } else { 0.24 };
        part(
            m,
            p,
            f,
            [x, 1.66, 0.],
            [0.15, 2.3, wide],
            [0x2c2c34, 0x44444c][i % 2],
        );
    }
    // Air conditioning on the roof.
    for (x, l) in [(3.2, 2.6), (0.6, 1.2), (-3.4, 2.8)] {
        part(m, p, f, [x, 3.12, 0.], [l, 0.3, 1.6], WHITE);
        for j in -2..=2 {
            part(
                m,
                p,
                f,
                [x + j as f32 * 0.18, 3.28, 0.],
                [0.07, 0.04, 1.2],
                0x6a6e74,
            );
        }
    }
    // The front: a wide windshield, the sign, the operator's name and a bike rack.
    let nose = p - V(w / 2., 0.);
    part(m, nose, W, [0., 1.92, 0.02], [d - 0.24, 1.2, 0.06], DARK);
    part(m, nose, W, [0., 1.92, 0.05], [0.05, 1.2, 0.04], INK);
    part(m, nose, W, [0., 2.7, 0.04], [d - 0.3, 0.4, 0.08], INK);
    let name = if p.0 < 0. {
        "15L UNION STATION"
    } else {
        "INSTRUCTION BUS"
    };
    let size = if p.0 < 0. { 0.0225 } else { 0.0255 };
    say(m, nose, W, [0., 2.7, 0.1], name, size, 0xff8a28);
    part(m, p, E, [-2.6, 2.7, d / 2.], [4., 0.36, 0.06], INK);
    say(m, p, E, [-2.6, 2.7, d / 2. + 0.05], name, 0.034, 0xff8a28);
    let down = [0., -1., 0.];
    let badge = pt(on(nose, W, 0., 0.06), 1.12);
    painted(m, badge, [0., 0., 1.], down, "RTD", 0.034, 0xc0242c);
    let side = pt(on(p, E, 2.9, d / 2. + 0.03), 1.1);
    painted(m, side, [1., 0., 0.], down, "RTD", 0.05, 0xc0242c);
    for y in [0.62, 0.92] {
        part(m, nose, W, [0., y, 0.3], [1.5, 0.04, 0.04], STEEL);
    }
    for x in [-0.7, 0., 0.7] {
        part(m, nose, W, [x, 0.76, 0.3], [0.04, 0.36, 0.04], STEEL);
    }
    for s in [-1., 1.] {
        part(
            m,
            nose,
            W,
            [s * (d / 2. + 0.12), 2.1, 0.1],
            [0.14, 0.5, 0.2],
            INK,
        );
        m.glow(|m| {
            part(
                m,
                nose,
                W,
                [s * 0.98, 0.86, 0.04],
                [0.4, 0.2, 0.06],
                0xffe8b0,
            );
            part(m, nose, W, [s * 0.98, 0.7, 0.04], [0.34, 0.06, 0.06], AMBER);
            part(
                m,
                p + V(w / 2., 0.),
                W,
                [s * 1.05, 1.1, 0.],
                [0.2, 0.4, 0.06],
                0xb02418,
            );
        });
    }
    wolf::cutaway(m, start);
}
/// A station of the center bus lanes: a platform under a white arch, open at last.
pub(super) fn station(m: &mut Mesh, p: V, w: f32, d: f32) {
    const WHITE: u32 = 0xe2e2e0;
    const SEAT: u32 = 0xc8481c;
    part(m, p, E, [0., 0.58, 0.], [w, 1.16, d], 0x8f8b84);
    part(m, p, E, [0., 1.17, 0.], [w - 0.1, 0.03, d - 0.1], 0xaaa598);
    // Rust-red studs along the edge where the bus stops.
    part(
        m,
        p,
        E,
        [0., 1.19, -d / 2. + 0.26],
        [w - 0.2, 0.03, 0.4],
        0x7a3a24,
    );
    part(
        m,
        p,
        E,
        [0., 0.3, d / 2. + 0.01],
        [w - 0.3, 0.16, 0.03],
        0x3c3c40,
    );
    let start = m.0.len();
    let back = d / 2. - 0.12;
    // A screen of glass fins that stops neither wind nor rain.
    for i in 0..11 {
        let x = -1.9 + i as f32 * 0.5;
        part(m, p, E, [x, 2.05, back], [0.05, 1.3, 0.16], WHITE);
        if i < 10 {
            part(m, p, E, [x + 0.25, 1.62, back], [0.4, 0.42, 0.03], 0x5a7a84);
        }
    }
    part(m, p, E, [0.6, 2.72, back], [5.1, 0.06, 0.1], WHITE);
    // Two orange seats for the whole neighborhood.
    for x in [-0.4, 0.5] {
        part(m, p, E, [x, 1.4, back - 0.42], [0.7, 0.4, 0.5], SEAT);
        part(m, p, E, [x, 1.72, back - 0.2], [0.7, 0.3, 0.08], SEAT);
    }
    // Canopy, with a colored picture in its glass.
    let high = 3.55;
    part(m, p, E, [0.8, high, -0.1], [5.6, 0.14, d + 0.5], WHITE);
    for i in 0..14 {
        let k = [0x2c7a8c, 0xc8782c, 0x3f6a9c, 0x8c3a5c, 0x5c8c4c][(i * 3 + i / 4) % 5];
        let x = -1.7 + i as f32 * 0.385;
        part(m, p, E, [x, high + 0.1, -0.1], [0.34, 0.06, d + 0.3], k);
    }
    for x in [-1.6, 3.2] {
        part(m, p, E, [x, 2.35, back], [0.12, 2.4, 0.12], WHITE);
    }
    // The arch, and the rods that carry the canopy.
    let arch = |u: f32| {
        let x = 4.9 * u;
        pt(
            p + V(x, back + 0.1 - 0.5 * (1. - u * u)),
            0.9 + 4.9 * (1. - u * u),
        )
    };
    let n = 18;
    for i in 0..n {
        let u = |i: i32| i as f32 / n as f32 * 2. - 1.;
        bar(m, arch(u(i)), arch(u(i + 1)), 0.21, 0.21, WHITE, 10);
    }
    for i in 0..7 {
        let x = -1.6 + i as f32 * 0.75;
        let foot = pt(p + V(x, -d / 2.), high + 0.1);
        bar(m, arch(x * 0.55 / 4.9), foot, 0.025, 0.025, WHITE, 5);
    }
    // Name on a gray blade, read from top to bottom.
    let name = match p.0 {
        x if x < -30. => "BROADWAY",
        x if x < 0. => "JOSEPHINE",
        x if x < 30. => "DOWNING",
        _ => "COLORADO",
    };
    let q = p + V(-4.1, back - 0.1);
    part(m, q, E, [0., 2.75, 0.], [0.9, 3., 0.1], 0x8f959c);
    part(m, q, E, [0.55, 2.75, 0.], [0.1, 3.1, 0.12], WHITE);
    let (right, down) = ([0., -1., 0.], [-1., 0., 0.]);
    painted(
        m,
        pt(q + V(0.22, 0.07), 2.75),
        right,
        down,
        "COLFAX &",
        0.05,
        0x20288c,
    );
    painted(
        m,
        pt(q + V(-0.2, 0.07), 2.75),
        right,
        down,
        name,
        0.05,
        0x20288c,
    );
    // Emergency post, and the only thing here that is always on time.
    let q = p + V(-2.7, back - 0.2);
    part(m, q, E, [0., 1.95, 0.], [0.24, 1.5, 0.24], 0x2c2c32);
    m.glow(|m| part(m, q, E, [0., 2.78, 0.], [0.26, 0.16, 0.26], 0x3060ff));
    part(m, p, E, [1.2, 3.2, back + 0.2], [3.2, 0.4, 0.08], INK);
    let wait = if p.0 < 0. { "15L 47 MIN" } else { "DELAYED" };
    say(m, p, E, [1.2, 3.2, back + 0.26], wait, 0.046, AMBER);
    wolf::cutaway(m, start);
}
/// A car in the only lane left, engine running.
fn stuck(m: &mut Mesh, p: V) {
    let f = if p.1 < -3. { V(-1., 0.) } else { E };
    let n = (p.0 * 0.7 + p.1).abs() as usize + usize::from(p.0 < 0.) * 3;
    let k = [0x6a7480, 0x7a3a34, 0x9a948a, 0x23486c, 0x35564a, 0xb9c2c8][n % 6];
    street::car(m, p, f, k, 0., false);
    m.glow(|m| {
        for s in [-1., 1.] {
            part(
                m,
                p,
                f,
                [2.22, 0.72, s * 0.62],
                [0.08, 0.16, 0.34],
                0xffe8b0,
            );
            part(
                m,
                p,
                f,
                [-2.22, 0.78, s * 0.66],
                [0.08, 0.16, 0.34],
                0xff2018,
            );
        }
    });
}
pub(super) fn bus(m: &mut Mesh, p: V, w: f32, d: f32) {
    let m = &mut m.coat();
    // Behind the venues. The band travels in it, or says so.
    let f = V(-1., 0.);
    part(m, p, f, [0., 0.42, 0.], [w, 0.36, d], INK);
    for x in [-3.4, 3.6] {
        for s in [-1., 1.] {
            let c = |z: f32| pt(on(p, f, x, s * z), 0.48);
            bar(
                m,
                c(d / 2. - 0.4),
                c(d / 2. + 0.02),
                0.48,
                0.48,
                0x16161c,
                16,
            );
            bar(m, c(d / 2.), c(d / 2. + 0.05), 0.26, 0.26, STEEL, 12);
        }
    }
    let (white, band, name) = (0x4a3a54, 0xb08a4c, "ON TOUR");
    part(m, p, f, [0., 1.02, 0.], [w, 0.86, d], white);
    part(m, p, f, [0., 0.86, 0.], [w + 0.03, 0.2, d + 0.03], band);
    part(m, p, f, [0., 1.46, 0.], [w - 0.2, 0.04, d - 0.24], 0x5c5a62);
    for i in 0..9 {
        for s in [-0.7, 0.7] {
            let x = i as f32 * 1.1 - 4.8;
            part(m, p, f, [x, 1.52, s], [0.5, 0.12, 0.9], 0x34507a);
            part(m, p, f, [x - 0.26, 1.66, s], [0.1, 0.4, 0.9], 0x2c4468);
        }
    }
    // The glass and roof fade around a player on the far side.
    let start = m.0.len();
    part(m, p, f, [0., 1.98, 0.], [w - 0.06, 1.1, d - 0.08], GLASS);
    part(m, p, f, [0., 2.72, 0.], [w, 0.42, d], white);
    for i in 0..8 {
        let x = i as f32 * 1.42 - 4.97;
        for s in [-1., 1.] {
            part(
                m,
                p,
                f,
                [x, 1.98, s * (d / 2. - 0.03)],
                [0.12, 1.12, 0.09],
                white,
            );
            if i == 7 {
                continue;
            }
            let k = [0xe8c890, 0xd8b880][i % 2];
            m.glow(|m| {
                part(
                    m,
                    p,
                    f,
                    [x + 0.7, 2.05, s * (d / 2. - 0.03)],
                    [1.1, 0.8, 0.03],
                    k,
                )
            });
        }
        // Heads that gave up looking out.
        if i % 3 != 1 && i < 7 {
            let c = on(p, E, x + 0.6, d / 2. + 0.01);
            part(m, c, E, [0., 1.72, 0.], [0.5, 0.3, 0.04], 0x3a3440);
            part(m, c, E, [0.02, 1.98, 0.], [0.24, 0.28, 0.04], 0x3a3440);
        }
    }
    for x in [-2.6, 2.4] {
        part(m, p, f, [x, 3.02, 0.], [2.6, 0.32, 1.7], 0xb0b2b0);
        m.drum(on(p, f, x, 0.), 3.14, 0.05, 0.5, INK, 14);
    }
    part(m, p, f, [w / 2., 1.95, 0.], [0.07, 1.2, d - 0.4], GLASS);
    part(m, p, f, [w / 2., 2.72, 0.], [0.1, 0.4, 1.9], INK);
    say(
        m,
        p - V(w / 2. + 0.08, 0.),
        W,
        [0., 2.72, 0.],
        name,
        0.032,
        AMBER,
    );
    part(m, p, E, [-2.6, 2.72, d / 2.], [4., 0.38, 0.08], INK);
    say(m, p, E, [-2.6, 2.72, d / 2. + 0.07], name, 0.038, AMBER);
    say(
        m,
        p,
        E,
        [2.6, 1.17, d / 2. + 0.05],
        "NOT THE BAND",
        0.03,
        0x344a78,
    );
    for s in [-1., 1.] {
        m.glow(|m| {
            part(
                m,
                p,
                f,
                [w / 2. + 0.02, 0.92, s * 0.95],
                [0.06, 0.24, 0.36],
                0xffe8b0,
            );
            part(
                m,
                p,
                f,
                [-w / 2., 1.2, s * 1.05],
                [0.06, 0.4, 0.2],
                0xb02418,
            );
        });
    }
    wolf::cutaway(m, start);
}
pub(super) fn taco_truck(m: &mut Mesh, p: V, w: f32, d: f32) {
    let k = 0xc08a3c;
    part(m, p, E, [0.45, 0.85, 0.], [w - 0.9, 0.9, d], k);
    part(m, p, E, [-w / 2. + 0.5, 0.9, 0.], [1., 1., d * 0.94], k);
    part(m, p, E, [0.45, 1.33, -0.6], [w - 1.3, 0.12, 0.8], STEEL);
    part(m, p, E, [0.45, 1.33, 0.5], [w - 1.3, 0.04, 1.], 0x4a4048);

    part(m, p, E, [0., 0.5, 0.], [w, 0.2, d + 0.04], 0x8a2a38);

    for x in [-1.8, 1.8] {
        for s in [-1., 1.] {
            let c = |z: f32| pt(p + V(x, s * z), 0.42);
            bar(m, c(d / 2. - 0.3), c(d / 2. + 0.03), 0.42, 0.42, INK, 14);
            bar(m, c(d / 2.), c(d / 2. + 0.06), 0.2, 0.2, STEEL, 10);
        }
    }
    // The top fades around a player on the far side, as on the bus.
    let start = m.0.len();
    part(m, p, E, [0.45, 2.1, 0.], [w - 0.9, 1.7, d], k);
    part(m, p, E, [-w / 2. + 0.5, 1.55, 0.], [1., 0.4, d * 0.94], k);
    part(
        m,
        p,
        E,
        [-w / 2. + 0.62, 2., 0.],
        [0.72, 0.6, d * 0.86],
        GLASS,
    );
    part(m, p, E, [0.45, 3.04, 0.], [w - 0.9, 0.32, d], 0x8a2a38);
    let q = p + V(0.6, d / 2.);
    m.glow(|m| part(m, q, E, [0., 1.75, 0.01], [2.9, 1., 0.05], 0xf0c070));
    // The cook, hot plates and sauces.
    part(m, q, E, [0.4, 1.55, 0.05], [0.5, 0.6, 0.04], 0x8c8478);
    part(m, q, E, [0.4, 1.98, 0.05], [0.26, 0.3, 0.04], 0x7a5038);
    part(m, q, E, [0., 1.2, 0.2], [3.1, 0.1, 0.4], STEEL);
    for (i, k) in [0xa83428, 0x3f7a3c, 0xc89a30].into_iter().enumerate() {
        part(
            m,
            q,
            E,
            [-1.2 + i as f32 * 0.17, 1.38, 0.22],
            [0.1, 0.26, 0.1],
            k,
        );
    }
    awning(m, q, E, 0., 3.2, 2.35, [0x9c3a30, CREAM]);
    part(m, q, E, [0., 0.85, 0.03], [2.4, 0.5, 0.06], INK);
    say(m, q, E, [0., 0.85, 0.09], "2 AM TACOS", 0.036, 0xffd070);
    let q = p + V(0.4, -0.4);
    part(m, q, E, [0., 3.75, 0.], [3.6, 1., 0.16], INK);
    say(m, q, E, [0., 3.75, 0.13], "TACOS", 0.1, 0xffb040);
    neon_box(m, q, E, [0., 3.75, 0.12], 3.4, 0.9, RED);
    wolf::cutaway(m, start);
}
pub(super) fn queue_barrier(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.3, 0.], [w, 0.6, d], 0x4a4048);
    part(m, p, E, [0., 0.86, 0.], [w, 0.66, d * 0.5], 0x2a4a60);
    part(m, p, E, [0., 1.15, 0.], [w, 0.1, d * 0.7], 0xb8a888);
    // Handbills, three layers deep.
    for i in 0..7 {
        let k = [0xc05a3c, 0xc8b048, 0x5a8a8c, 0xa85a80, 0xc8c0a8][i * 3 % 5];
        let x = (i as f32 - 3.) * w / 7.4;
        part(m, p, E, [x, 0.84, d * 0.25 + 0.02], [0.5, 0.5, 0.03], k);
        part(m, p, E, [x, 0.92, d * 0.25 + 0.045], [0.32, 0.1, 0.02], INK);
    }
}
pub(super) fn covers(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        let (w, d) = (r.0 * 2., r.1 * 2.);
        match k {
            22 if p.0 == 0. => queue_barrier(m, p, w, d),
            22 if w > 10. => station(m, p, w, d),
            22 if w > 4. => barriers(m, p, w),
            22 if w < 2.8 => sofa(m, p, w, d),
            22 if d < 1.1 => news_boxes(m, p, w),
            22 if d < 1.25 => bench(m, p, w, d),
            22 => trolleys(m, p, w, d),
            23 if w > 4.5 => cruiser(m, p),
            23 if w > 4. => stuck(m, p),
            23 if w > 3. && d > 2.5 => pipes(m, p, w, d),
            23 if w > 2.2 && w < 3. => dumpster(m, p, w, d),
            24 if w > 5. => van(m, p, w, d),
            24 if w > 3. => shelter(m, p, w, d),
            24 if p.1 != 30. => phone(m, p, w),
            25 if w > 8. && d < 3. && p.1 < -20. => bus(m, p, w, d),
            25 if w > 8. && d < 3. => long_bus(m, p, w, d),
            25 if w > 5.2 && w < 6. => taco_truck(m, p, w, d),
            25 if w < 4. => hut(m, p, w, d),
            _ => {}
        }
    }
}
pub(super) fn furniture(m: &mut Mesh, huge: bool) {
    // Sodium street lamps on long arms.
    for (x, z, s) in [
        (-12.5, 6.7, -1.),
        (12.5, 6.7, -1.),
        (-26.6, -12.8, 1.),
        (26.6, -12.8, 1.),
        (-7., -12.8, 1.),
        (7., -12.8, 1.),
    ] {
        bar(m, [x, 0., z], [x, 5.4, z], 0.09, 0.06, 0x4a4c50, 8);
        bar(
            m,
            [x, 5.4, z],
            [x, 5.7, z + s * 1.6],
            0.05,
            0.04,
            0x4a4c50,
            6,
        );
        part(
            m,
            V(x, z + s * 1.7),
            E,
            [0., 5.66, 0.],
            [0.24, 0.12, 0.6],
            0x4a4c50,
        );
        m.glow(|m| {
            part(
                m,
                V(x, z + s * 1.7),
                E,
                [0., 5.58, 0.],
                [0.34, 0.1, 0.7],
                0xffc070,
            )
        });
    }
    // The parking meters are gone. These came instead.
    for (x, z) in [
        (-18., -12.6),
        (-11., -12.6),
        (11., -12.6),
        (18., -12.6),
        (-7., 6.5),
        (7., 6.5),
    ] {
        let q = V(x, z);
        prop(m, pt(q, 0.), |m| {
            bar(m, pt(q, 0.), pt(q, 2.3), 0.04, 0.04, STEEL, 6);
            part(m, q, CAM, [0., 2., 0.05], [0.9, 1.1, 0.05], 0xd8d4c8);
            for (y, text) in [(2.3, "NO"), (2., "PARKING"), (1.7, "EVER")] {
                let at = pt(q + V(-0.6, 0.8) * 0.09, y);
                painted(m, at, [0.8, 0., 0.6], [0., -1., 0.], text, 0.019, 0xa81c20);
            }
        });
    }
    // Corner signs and signals on mast arms.
    for s in [-1., 1.] {
        for (z, d) in [(-12.9, 1.), (6.9, -1.)] {
            let q = V(s * 27.6, z);
            bar(m, pt(q, 0.), pt(q, 5.6), 0.1, 0.08, 0x4a4c50, 8);
            bar(
                m,
                pt(q, 5.4),
                pt(q + V(0., d * 6.), 5.7),
                0.07,
                0.05,
                0x4a4c50,
                6,
            );
            for t in [3.2, 5.8] {
                part(
                    m,
                    q + V(0., d * t),
                    E,
                    [0., 5.2, 0.],
                    [0.24, 0.95, 0.3],
                    0x8c7428,
                );
            }
        }
        let q = V(s * 27.6, 6.9);
        part(m, q, E, [0., 4.4, 0.1], [2.3, 0.42, 0.06], 0x2c6248);
        say(m, q, E, [0., 4.4, 0.16], "E COLFAX", 0.034, 0xf0f0e0);
    }
    for (x, z) in [
        (10.9, -2.4),
        (10.9, -1.),
        (23.6, -2.4),
        (23.6, -1.),
        (-10.9, -2.4),
        (-10.9, -1.),
        (-23.6, -2.4),
        (-23.6, -1.),
    ] {
        prop(m, [x, 0., z], |m| cone(m, V(x, z)));
    }
    trolley(m, V(-7.2, -20.2), V(0.6, 1.).unit());
    trolley(m, V(22.9, 9.6), V(1., 0.3).unit());
    trolley(m, V(-23.4, 9.4), V(0.2, 1.).unit());
    trolley(m, V(6.4, 23.4), E);

    // Hydrants.
    for x in [-24.6, 8.6] {
        let q = V(x, -13.);
        prop(m, pt(q, 0.), |m| {
            bar(m, pt(q, 0.), pt(q, 0.6), 0.14, 0.13, 0xa88430, 8);
            ball(m, pt(q, 0.64), 0.15, 0xa88430);
            bar(
                m,
                pt(q - V(0.2, 0.), 0.42),
                pt(q + V(0.2, 0.), 0.42),
                0.07,
                0.07,
                0xa88430,
                6,
            );
        });
    }
    if huge {
        return;
    }
    trolley(m, V(-35.4, 9.), V(1., 1.).unit());
    // Side streets beyond the playfield keep parked cars.
    for (x, z, k) in [
        (29.2, 28., 0x6a7480),
        (-33., 27.5, 0x8c7c4c),
        (-29.2, -27.5, 0x7a3a34),
        (33., -28., 0x4c4460),
        (29.2, -34., 0x9a948a),
        (-33., 35.6, 0x3f5a50),
        (22., 36.2, 0x7a3a34),
        (-6., 36.2, 0x6a7480),
        (5., 34.4, 0x8c7c4c),
        (47., 27.4, 0x3f5a50),
        (-44., 27.4, 0x8c7c4c),
        (-24., 34.4, 0x4c4460),
    ] {
        let f = if z > 34. { E } else { V(0., 1.) };
        street::car(m, V(x, z), f, k, 0., false);
    }
    for (x, z, s) in [
        (-35.6, 26.4, 1.2),
        (-52., 27., 1.1),
        (-35.4, -31., 1.4),
        (34.8, -33., 1.3),
        (0., 27.6, 1.1),
        (-24., 26.8, 0.9),
        (24.6, 26.6, 1.),
    ] {
        models::tree(m, V(x, z), s);
    }
}
pub(super) fn crowd(m: &mut Mesh, huge: bool) {
    use Act::*;
    let to = |x: f32, z: f32| V(x, z);
    for (x, z, h, f, w, act) in [
        // Waiting under the lights of the bar, dressed for a better one.
        (-24.9, -18.5, 0., to(0.2, 1.), FUR, Hip),
        (-24., -18.3, 0., to(-0.5, 1.), LEOPARD, Wait),
        (-18.4, -18.6, 0., to(-0.3, 1.), LAPELS, Wait),
        // The corner by the motel, and a chat through a car window.
        (35.4, 9.6, 0., to(-1., 0.5), PLUM, Hip),
        (36., 8.8, 0., to(-1., -0.2), LEOPARD, Wait),
        (-17.5, 15.95, 0., to(0.1, -1.), PLUM, Lean),
        // Business is good on both sides of the street.
        (-3.2, -16.6, 0., to(-0.3, 1.), LEOPARD, Hip),
        (2.6, -16.5, 0., to(0.4, 1.), FUR, Hip),
        (6.6, -17.2, 0., to(0.2, 1.), PLUM, Wait),
        (-7.1, -17.3, 0., to(0.6, 1.), FUR, Wait),
        (15.6, -17.6, 0., to(-0.4, 1.), LEOPARD, Hip),
        (-15.7, -17.6, 0., to(0.4, 1.), PLUM, Hip),
        (17.2, 10.4, 0., to(-0.2, -1.), FUR, Hip),
        (-14.3, 11.6, 0., to(0.4, -1.), LEOPARD, Hip),
        (22.6, 13.2, 0., to(-0.8, -1.), PLUM, Hip),
        (-22.4, 13.4, 0., to(0.6, -1.), FUR, Wait),
        // Folded in half and perfectly still.
        (-1.4, -16.9, 0., to(0.7, 1.), DENIM, Fold),
        (8.3, -16.7, 0., to(-1., 0.4), PARKA, Fold),
        (-16.9, -18.2, 0., to(1., 0.6), PUNK, Fold),
        (17.1, -18.4, 0., to(-1., 0.8), DENIM, Fold),
        (-10.4, 9.9, 0., to(1., 0.2), PARKA, Fold),
        (9.8, 10.2, 0., to(-0.4, 1.), PUNK, Fold),
        (23.6, 6.6, 0., to(-1., 0.3), PARKA, Fold),
        (-23.8, 6.4, 0., to(0.8, 0.7), DENIM, Fold),
        (-3.4, 19.2, 0., to(0.6, -1.), PARKA, Fold),
        // Sold out, but optimistic.
        (-5.2, -17.2, 0., to(1., 0.3), PUNK, Wait),
        (-4.3, -17.1, 0., to(1., 0.2), DENIM, Hip),
        (
            4.,
            -17.1,
            0.,
            to(-0.2, 1.),
            Wear {
                top: 0x2b2a33,
                legs: 0x2b2a33,
                ..TWEED
            },
            Wait,
        ),
        // Asleep on the 15 bench, the sofa, and under an advertisement.
        (20.4, 8.1, 0.62, to(1., 0.), PARKA, Lie),
        (-12.9, 7.8, 0., to(0., 1.), TWEED, Doze),
        (12.2, 7.8, 0., to(0., 1.), PARKA, Doze),
        (-10.5, -15.35, 0.1, to(0., 1.), DENIM, Doze),
        (10.9, -15.35, 0.1, to(-0.2, 1.), LAPELS, Sit),
        // Law and order.
        (-8.6, -5.95, 0., to(0.6, 1.), COP, Hip),
        (
            8.7,
            -5.95,
            0.,
            to(-0.6, 1.),
            Wear {
                hair: 0x5a4a38,
                ..TWEED
            },
            Wait,
        ),
        // Tacos after midnight.
        (0.3, 18.4, 0., to(0.1, -1.), PUNK, Wait),
        (1.4, 18.6, 0., to(-0.1, -1.), FUR, Hip),
        // Check cashing.
        (-25.6, 19.4, 0., to(0., -1.), PARKA, Wait),
        // In line for doughnuts and pancakes.
        (-10., -17.2, 0., to(-0.1, -1.), PUNK, Wait),
        (-10.8, -16.8, 0., to(0.3, -1.), DENIM, Hip),
        (12.6, -17., 0., to(0.1, -1.), LAPELS, Wait),
        (24.4, -17.4, 0., to(0.1, -1.), TWEED, Wait),
        // Early for the Fillmore, late for the arcade.
        (-41.6, -16., 0., to(0.2, -1.), PUNK, Wait),
        (-43.8, -15.8, 0., to(1., 0.2), LEOPARD, Hip),
        (-46.8, -16.6, 0., to(0.6, 1.), DENIM, Wait),
        (-56.2, -17.4, 0., to(-0.2, 1.), PUNK, Hip),
        (-52.4, -17.2, 0., to(0.5, 1.), PLUM, Hip),
        (-60.4, -15.8, 0., to(1., 0.5), PARKA, Fold),
        // Lost Lake has a band on. Next door has everything else.
        (39.6, -17., 0., to(-0.4, 1.), LAPELS, Wait),
        (40.6, -16.6, 0., to(-1., 0.2), FUR, Hip),
        (50.6, -17.4, 0., to(0.2, 1.), DENIM, Fold),
        (57.6, -17.2, 0., to(0.1, 1.), LEOPARD, Hip),
        // Slurpees after midnight.
        (-43.8, 19.8, 0., to(-1., 0.2), DENIM, Wait),
        (-44.6, 12.6, 0., to(-1., 0.6), PARKA, Fold),
        (-54.6, 9.8, 0., to(0.4, -1.), FUR, Hip),
        (-54., 7.9, 0.62, to(1., 0.), TWEED, Lie),
        (45., 7.8, 0., to(0., 1.), PARKA, Doze),
        (-57., -15.35, 0.1, to(0., 1.), TWEED, Doze),
        (57.6, -15.35, 0.1, to(0., 1.), DENIM, Sit),
        // Motel balcony.
        (34.7, 13., 2.95, to(-1., 0.1), ROBE, Hip),
        (34.7, 19.4, 2.95, to(-1., 0.3), DENIM, Wait),
        // A salesman and his only customer.
        (54.2, 16.4, 0., to(1., 0.6), LAPELS, Hip),
        (55.1, 17.2, 0., to(-1., -0.4), TWEED, Wait),
        (-35.8, -16.8, 0., to(1., 0.4), PLUM, Wait),
        (36.2, -17.3, 0., to(-0.4, 1.), PUNK, Wait),
    ] {
        if huge && f32::abs(x) > 28. {
            continue;
        }
        person(m, V(x, z), h, f, w, act, 0.);
    }
    // The preacher's milk crate and sign, beside the sofa.
    prop(m, [-7.9, 0., -15.2], |m| {
        part(
            m,
            V(-7.9, -15.2),
            E,
            [0., 0.2, 0.],
            [0.5, 0.4, 0.5],
            0x3f5f86,
        );
    });
    let q = V(-7.2, -15.9);
    prop(m, pt(q, 0.), |m| {
        part(m, q, E, [0., 0.8, 0.], [0.06, 1.6, 0.06], 0x6a4e39);
        part(m, q, CAM, [0., 1.7, 0.03], [1.5, 0.9, 0.06], 0xc8c0a8);
        say(m, q, CAM, [0., 1.92, 0.08], "REPENT", 0.03, 0x7a1c1c);
        say(m, q, CAM, [0., 1.5, 0.08], "OR TIP", 0.03, 0x18141c);
    });
}
pub(super) fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    farther(m);
    crime_scene(m);
    covers(m, layout);
    bluebird(m);
    places(m);
    north(m);
    south(m);
    furniture(m, false);
    crowd(m, false);
}
pub(super) fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    street(m, lights, t, V(38., 24.4), V(47., 24.2));
    flicker(m, LIQUOR, t);
    let front = -18.9;
    let spots = [
        (V(10.4, front), 7.6),
        (V(-56.6, front), 10.4),
        (V(38.4, front), 8.),
    ];
    live_signs(m, lights, t, spots);
    for s in [-1., 1.] {
        for (x, z) in FAR_LAMPS {
            let z = if z < 0. { z + 1.6 } else { z - 1.6 };
            lights.push(light(V(s * x, z), 5.2, 14., 0xffa050, 40.));
        }
    }
    lights.push(light(V(36., 22.), 4., 12., 0xff6090, 18.));
    lights.push(light(V(53., 17.), 3.8, 13., 0xffc070, 20.));
}
fn buzz(t: f32, n: f32) -> bool {
    (t * 23. + n).sin() * (t * 7.3 + n * 2.).sin() * (t * 1.1 + n).sin() > 0.22
}
/// The letter that the liquor store cannot keep lit.
pub(super) fn flicker(m: &mut Mesh, q: V, t: f32) {
    let k = if buzz(t, 0.) { 0x8cff70 } else { 0x1c3018 };
    say(m, q, E, [0., 5.72, -0.23], "   U   ", 0.17, k);
}
/// Everything that moves on the middle blocks, the `motel` sign and the air `dancer`.
pub(super) fn street(m: &mut Mesh, lights: &mut Vec<Light>, t: f32, motel: V, dancer: V) {
    // Cruisers: two quick reds, two quick blues.
    for (i, x) in [-8., 8.].into_iter().enumerate() {
        let f = if x < 0. { E } else { V(-1., 0.) };
        let q = V(x, -4.6);
        let u = (t * 1.6 + i as f32 * 0.37).fract();
        let on_now = (u * 8.) as i32 % 2 == 0;
        for (s, k) in [(-1., 0xff1c20), (1., 0x2850ff)] {
            let turn = (u < 0.5) == (s < 0.) && on_now;
            m.glow(|m| {
                let k = if turn {
                    k
                } else if s < 0. {
                    0x501014
                } else {
                    0x101c50
                };
                part(m, q, f, [-0.15, 1.7, s * 0.4], [0.3, 0.14, 0.62], k);
            });
            if turn {
                let at = on(q, f, -0.15, s * 0.6);
                lights.push(light(
                    at,
                    2.6,
                    15.,
                    if s < 0. { 0xff2430 } else { 0x3060ff },
                    26.,
                ));
            }
        }
    }
    // Sodium lamps along the north kerb, then light from shops.
    for (x, z, h, reach, k, power) in [
        (-7., -11.2, 5.2, 14., 0xffa050, 40.),
        (7., -11.2, 5.2, 14., 0xffa050, 40.),
        (-26.6, -11.2, 5.2, 14., 0xffa050, 40.),
        (26.6, -11.2, 5.2, 14., 0xffa050, 40.),
        (-14., 25., 4., 12., 0x60e0e0, 26.),
        (14., 25., 4., 12., 0x70b0ff, 26.),
    ] {
        lights.push(light(V(x, z), h, reach, k, power));
    }
    // Tubes on their last legs.
    let q = motel;
    say(
        m,
        q,
        CAM,
        [0., 5.97, 0.24],
        "  T  ",
        0.155,
        if buzz(t, 4.) { 0xff5a9c } else { 0x3a1828 },
    );
    m.glow(|m| {
        // Bulbs chase around the Bluebird's marquee and along the motel's arrow.
        let (l, r, tip) = (V(-6.1, -17.7), V(6.1, -17.7), V(0., -13.2));
        for i in 0..36 {
            let u = i as f32 / 18.;
            let p = if u < 1. {
                l + (tip - l) * u
            } else {
                tip + (r - tip) * (u - 1.)
            };
            let lit = (i as f32 - t * 7.).rem_euclid(3.) < 1.4;
            let k = if lit { 0xffe0a0 } else { 0x6a4418 };
            bulb(m, pt(p, 3.57), 0.1, k);
        }
        for i in 0..16 {
            let (x, y) = match i {
                0..=10 => (3.8 - 0.64 * i as f32, 8.95),
                11 | 12 => (-3.15, 8.95 + (i as f32 - 11.5) * 1.),
                13 | 14 => (-3.5, 8.95 + (i as f32 - 13.5) * 0.6),
                _ => (-3.9, 8.95),
            };
            let lit = (i as f32 - t * 9.).rem_euclid(4.) < 2.;
            let k = if lit { AMBER } else { 0x5c2c10 };
            bulb(m, pt(on(q, CAM, x, 0.1), y), 0.12, k);
        }
        // Signals change for nobody.
        for s in [-1., 1.] {
            for (z, d) in [(-12.9, 1.), (6.9, -1.)] {
                let c = (t * 0.12 + 0.25 * (s + d)).fract();
                let (y, k) = if c < 0.5 {
                    (5.5, RED)
                } else if c < 0.93 {
                    (4.9, 0x40ff90)
                } else {
                    (5.2, AMBER)
                };
                for z in [z + d * 3.2, z + d * 5.8] {
                    bulb(m, [s * 27.6 - 0.13, y, z + 0.1], 0.11, k);
                }
            }
        }
    });
    // Steam in fine specks, so it never looks solid.
    for (n, q) in MANHOLES.into_iter().enumerate() {
        for i in 0..24 {
            let seed = i as f32 * 2.399 + n as f32;
            let u = (t * 0.32 + i as f32 / 24.).fract();
            let r = 0.12 + u * 0.75;
            let p = q
                + V(r * (0.3 + 0.7 * (seed * 5.1).sin().abs()), 0.).rot(seed + u)
                + V(u * 0.8, 0.);
            let s = 0.075 * (1. - u) + 0.02;
            let (a, b) = (CAM * s, 0.1 + u * 2.6);
            m.quad(
                [
                    pt(p - a, b - s),
                    pt(p + a, b - s),
                    pt(p + a, b + s),
                    pt(p - a, b + s),
                ],
                0xb8b4c4,
                1.,
            );
        }
    }
    // Air dancer at the car lot.
    let at = |i: usize| {
        let u = i as f32 / 7.;
        let bend = (t * 3.1 + u * 3.).sin() * u * 0.9;
        pt(
            dancer + V(bend, (t * 2.3 + u * 2.).cos() * u * 0.6),
            0.2 + u * 3.6,
        )
    };
    for i in 0..7 {
        bar(
            m,
            at(i),
            at(i + 1),
            0.3 - i as f32 * 0.02,
            0.28 - i as f32 * 0.02,
            0xc0502c,
            5,
        );
    }
    for s in [-1., 1.] {
        let a = at(5);
        let hand = [
            a[0] + s * 0.9,
            a[1] + 0.5 * (t * 7. + s).sin(),
            a[2] + 0.4 * s,
        ];
        bar(m, a, hand, 0.12, 0.06, 0xc0502c, 5);
    }
    person(
        m,
        V(-7.9, -15.2),
        0.4,
        V(-1., 0.1),
        Wear {
            hat: Hat::Big,
            hair: 0xa8a298,
            ..TWEED
        },
        Act::Preach,
        t,
    );
    person(m, V(11.45, -13.2), 0., V(-0.6, 0.8), DENIM, Act::Argue, t);
}
