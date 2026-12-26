//! What the champions' signature moves look like. See `rumble_sim::MOVES`.
use super::*;

use comrade::slab;
use models::Pose;
use std::f32::consts::{FRAC_PI_2, TAU};
const RIGHT: V = V(0.8, 0.6);
const STEEL: u32 = 0x99aebb;
const INK: u32 = 0x121123;

/// Draws one piece of a move. `by` is whoever made it, if they are still here.
pub(super) fn draw(
    m: &mut Mesh,
    puffs: &mut Mesh,
    b: &Shot,
    by: Option<&Player>,
    sub_tick: f32,
    t: f32,
) {
    if b.kind == ROCKET {
        rocket(m, puffs, b, sub_tick, t);
        return;
    }
    // Follow the interpolated fighter so the grip and the perimeter agree.
    let (q, h) = match by {
        Some(p) if b.kind == KETTLEBELL => (p.p, p.height),
        _ => position(b, sub_tick),
    };
    let d = if (b.end - b.p).len() < 0.001 {
        // When a brain has no target, let it look around for one.
        if b.kind == BRAIN {
            RIGHT.rot(FRAC_PI_2 + 0.54 * (t * 5. + b.style as f32 * 2.4).sin())
        } else {
            RIGHT
        }
    } else {
        (b.end - b.p).unit()
    };
    let r = b.size;
    let color = tone(b.team);
    let age = b.span.saturating_sub(b.time) as f32 + sub_tick;
    let phase = t * 19. + b.style as f32 * 2.4;
    m.ring(
        q,
        h + 0.07,
        r,
        (r * 0.046).clamp(0.055, 0.13),
        color,
        if r > 2. { 48 } else { 14 },
    );
    let root = Pose::stand(q, h, d).grow(r);
    match b.kind {
        BRAIN => brain(m, &root, phase),
        LOBSTER => lobster(m, &root, phase, b.style == 0),
        FACT => {
            let y = h + 1.25;
            for i in -1..=1 {
                let a = q + V(-d.1, d.0) * (i as f32 * r * 0.26);
                m.glow(|m| {
                    m.line(
                        a,
                        a - d * (r * (2.2 - i as f32 * 0.4)),
                        y - 0.16,
                        0.08,
                        color,
                    )
                });
            }
            word(m, q, y, FACTS[b.style as usize % FACTS.len()], r, color);
        }
        KETTLEBELL => bell(m, puffs, q, h, r, color, t),
        AFUERA => {
            saw(m, puffs, q, h, r, color, t);
            if age < 16. {
                word(m, q, h + 5.1, "AFUERA!", r * 0.94, color);
            }
        }
        _ => {}
    }
    if matches!(b.kind, BRAIN | LOBSTER) {
        for i in 0..3 {
            let u = (phase * 0.16 + i as f32 / 3.).fract();
            puff(
                puffs,
                q - d * (r * (0.4 + u)),
                h + 0.25 * u,
                r * (0.25 + 0.32 * u),
                0.45 * (1. - u),
            );
        }
    }
}
pub(super) fn position(b: &Shot, u: f32) -> (V, f32) {
    (
        b.p + (b.end - b.p) * u,
        b.start_h + (b.end_h - b.start_h) * u,
    )
}

// Two rings and two poles give even the smallest pieces a highlight.
fn oval(m: &mut Mesh, p: &Pose, at: Pt, [x, y, z]: Pt, k: u32, n: usize) {
    let v = |i: usize, h: f32| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        p.point(plus(at, [x * c, y * s, z * h]))
    };
    let top = p.point(plus(at, [0., 0., z]));
    let base = p.point(plus(at, [0., 0., -z]));
    for i in 0..n {
        let (a, b, c, d) = (v(i, -0.45), v(i + 1, -0.45), v(i + 1, 0.45), v(i, 0.45));
        m.tri(top, c, d, k, 1.);
        m.quad([a, b, c, d], k, 1.);
        m.tri(base, a, b, k, 1.);
    }
}
// Camera-facing ribbons keep whiskers and toes visible even end on.
fn stroke(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, w: f32, k: u32) {
    let (a, b) = (p.point(a), p.point(b));
    let v = screen(V(b[0] - a[0], b[2] - a[2]), b[1] - a[1]).unit();
    let offset = unproject(V(-v.1, v.0)) * (w * 0.5 * p.x[0].hypot(p.x[1]).hypot(p.x[2]));
    let at = |a, s| plus(a, pt(offset * s, 0.));
    m.quad([at(a, 1.), at(a, -1.), at(b, -1.), at(b, 1.)], k, 1.);
}
fn brain(m: &mut Mesh, p: &Pose, t: f32) {
    let hop = 0.33 * t.sin().abs();
    let head = p.of(Pose::at(0., 0., 0.74 + hop)).roll(0.12 * t.sin());
    oval(m, &head, [0.; 3], [0.79, 0.76, 0.56], 0xad234f, 8);
    for s in [-1., 1.] {
        for i in -1..=1 {
            let x = i as f32;
            let foot = [
                0.43 * x + 0.18 * s * (t + x).cos(),
                0.69 * s,
                0.08 + 0.22 * (s * (t + x).sin()).max(0.),
            ];
            stroke(m, p, [0.32 * x, 0.36 * s, 0.56 + hop], foot, 0.13, INK);
            stroke(m, p, foot, plus(foot, [0.23, 0., 0.]), 0.15, 0xff7397);
            let fold = head
                .of(Pose::at(x * 0.5, 0.37 * s, 0.14 - 0.13 * x.abs()))
                .yaw(s * 0.32 * (x + t * 0.05).sin());
            oval(
                m,
                &fold,
                [0.; 3],
                [0.32, 0.41 - 0.08 * x.abs(), 0.55],
                if i == 0 { 0xff98b5 } else { 0xff709c },
                5,
            );
            stroke(
                m,
                &fold,
                [-0.17, -0.12 * s, 0.47],
                [0.06, 0.1 * s, 0.55],
                0.068,
                0xc73564,
            );
        }
        let eye = [0.62, 0.34 * s, 0.3];
        oval(m, &head, eye, [0.31; 3], 0xffe14a, 6);
        oval(
            m,
            &head,
            plus(eye, [0.19, 0.045 * (t + s).sin(), 0.23]),
            [0.13; 3],
            0xd00018,
            5,
        );
        // Brows that meet in the middle, and a jaw full of teeth.
        stroke(
            m,
            &head,
            [0.74, 0.62 * s, 0.76],
            [0.98, 0.08 * s, 0.46],
            0.17,
            0x5a0820,
        );
        oval(
            m,
            &head,
            plus(eye, [0.25, -0.05, 0.36]),
            [0.05; 3],
            0xffffff,
            4,
        );
    }
    let gape = 0.16 + 0.13 * (t * 1.7).sin();
    oval(
        m,
        &head,
        [0.7, 0., -0.2],
        [0.3, 0.5, gape + 0.08],
        0x2a0010,
        7,
    );
    for i in 0..5 {
        let y = (i as f32 - 2.) * 0.2;
        let x = 1. - y * y * 0.6;
        for (edge, tip) in [(gape - 0.12, -0.02), (-0.3 - gape, 0.02)] {
            let base = -0.02 + edge;
            let point = base + if edge > tip { -0.2 } else { 0.2 };
            m.tri(
                head.point([x, y - 0.1, base]),
                head.point([x, y + 0.1, base]),
                head.point([x + 0.1, y, point]),
                0xfffbe8,
                1.,
            );
        }
    }
    // Drool.
    let drip = (t * 0.21).fract();
    stroke(
        m,
        &head,
        [0.98, 0.16, -0.3],
        [1.02, 0.16, -0.36 - 0.5 * drip],
        0.09,
        0x9dff3a,
    );
}
fn lobster(m: &mut Mesh, p: &Pose, t: f32, king: bool) {
    const RED: u32 = 0xef2519;
    let body = p.of(Pose::at(0., 0., 0.51 + 0.06 * t.sin())).pitch(-0.53);
    // Tail paddles fan out behind the shell.
    for i in -1..=1 {
        let fan = p
            .of(Pose::at(-0.74, 0.22 * i as f32, 0.21))
            .yaw(-0.6 * i as f32);
        oval(
            m,
            &fan,
            [0.; 3],
            [0.245, 0.145, 0.09],
            if i == 0 { RED } else { 0xaf1014 },
            5,
        );
    }
    oval(m, &body, [-0.37, 0., 0.], [0.34, 0.29, 0.22], 0xcc1711, 6);
    oval(m, &body, [0.05, 0., 0.06], [0.43, 0.38, 0.39], RED, 8);
    oval(m, &body, [0.34, 0., 0.01], [0.175, 0.31, 0.33], 0xffab61, 6);
    for s in [-1., 1.] {
        for i in 0..4 {
            let x = i as f32;
            let a = t + s + x * 2.;
            let knee = [x * 0.18 - 0.51, s * 0.48, 0.37];
            stroke(m, p, [knee[0], s * 0.19, 0.4], knee, 0.105, RED);
            stroke(
                m,
                p,
                knee,
                [
                    knee[0] + 0.12 * a.cos(),
                    s * 0.65,
                    0.04 + 0.18 * a.sin().max(0.),
                ],
                0.086,
                0xbf1b19,
            );
        }
        let claw = p
            .of(Pose::at(0.32, 0.61 * s, 0.72 + 0.12 * (t + s).sin()))
            .yaw(-0.36 * s)
            .pitch(-0.18);
        stroke(
            m,
            p,
            [0., 0.24 * s, 0.43],
            [0.32, 0.61 * s, 0.72],
            0.19,
            0xb31512,
        );
        oval(m, &claw, [0.; 3], [0.31, 0.287, 0.26], RED, 6);
        for side in [-1., 1.] {
            let gap = 0.15 + 0.13 * (t + s).sin();
            let tip = [0.56, side * gap, 0.075];
            let upper = [0.23, side * 0.265, 0.16];
            let lower = [0.13, side * 0.035, 0.12];
            m.tri(
                claw.point(upper),
                claw.point(lower),
                claw.point(tip),
                0xff4325,
                1.,
            );
            stroke(m, &claw, upper, tip, 0.094, RED);
        }
        let eye = [0.27, 0.183 * s, 0.48];
        stroke(m, &body, [0.22, 0.14 * s, 0.27], eye, 0.115, INK);
        oval(m, &body, eye, [0.164; 3], 0xfffbee, 6);
        oval(m, &body, plus(eye, [0.125, 0., 0.072]), [0.092; 3], INK, 5);
        let mid = [0.63, 0.34 * s, 0.44];
        stroke(m, &body, [0.32, 0.22 * s, 0.25], mid, 0.048, INK);
        stroke(
            m,
            &body,
            mid,
            [
                0.88,
                s * 0.46,
                0.36 + if s > 0. { 0.18 * t.sin() } else { 0. },
            ],
            0.043,
            INK,
        );
    }
    if king {
        let top = p.point([-0.21, 0., 1.18 + 0.06 * t.sin()]);
        let crown = Pose::stand(V(top[0], top[2]), top[1], RIGHT)
            .grow(p.z[1] * 1.35)
            .roll(0.65)
            .pitch(0.15);
        slab(m, &crown, [0.; 3], [0.62, 0.29, 0.16], GOLD);
        slab(m, &crown, [0., 0.16, 0.], [0.12, 0.06, 0.12], 0xe92739);
        for i in -1..=1 {
            let x = i as f32 * 0.215;
            let tip = [x * 1.28, 0., if i == 0 { 0.43 } else { 0.34 }];
            m.tri(
                crown.point([x - 0.115, 0., 0.05]),
                crown.point([x + 0.115, 0., 0.05]),
                crown.point(tip),
                0xffce36,
                1.,
            );
            oval(m, &crown, tip, [0.055; 3], GOLD, 4);
        }
    }
}
// Give the stadium font a solid, raised backing. Tilt its face toward the lens.
fn word(m: &mut Mesh, q: V, h: f32, text: &str, r: f32, k: u32) {
    let size = (r / (3. * text.len() as f32)).min(0.15);
    let face = Pose::stand(q, h, RIGHT).roll(0.86);
    let height = size.clamp(0.086, 0.15);
    slab(m, &face, [0., -0.06, 0.], [r * 2.08, 0.22, height * 13.], k);
    slab(m, &face, [0., 0.04, 0.], [r * 2., 0.16, height * 11.8], INK);
    print(m, face, text, size, height);
}
fn print(m: &mut Mesh, face: Pose, text: &str, size: f32, height: f32) {
    let start = m.0.len();
    denver::lettering(m, [0.; 3], V(1., 0.), text, size, 0xfff6ba);
    for v in m.0[start..].as_chunks_mut::<6>().0 {
        let at = face.point([v[0] - 0.5 * size, 0.135, v[1] * height / size]);
        v[..3].copy_from_slice(&at);
    }
}

pub(super) fn swing(t: f32) -> V {
    RIGHT.rot(t * 10.)
}
pub(super) fn grip(r: f32) -> f32 {
    r - 3.25
}
fn bell(m: &mut Mesh, f: &mut Mesh, q: V, h: f32, r: f32, k: u32, t: f32) {
    let d = swing(t);
    let center = q + d * (r - 1.31);
    let p = Pose::stand(center, h + 1.45, d);
    oval(m, &p, [0.; 3], [1.26, 1.25, 1.24], 0x303342, 14);
    // Flat base and a thick chrome bail.
    m.drum(center, h + 0.2, 0.23, 0.86, INK, 14);
    slab(m, &p, [-1.94, 0., 0.], [0.33, 1.58, 0.36], STEEL);
    for s in [-1., 1.] {
        slab(m, &p, [-1.36, s * 0.72, 0.], [1.32, 0.34, 0.37], STEEL);
        slab(m, &p, [-1.76, s * 0.56, 0.], [0.5, 0.18, 0.43], INK);
    }
    m.drum(center, h + 2.43, 0.15, 0.72, INK, 12);
    m.ring(center, h + 2.61, 0.69, 0.11, k, 18);
    print(
        m,
        Pose::stand(center, h + 2.61, RIGHT).roll(FRAC_PI_2),
        "3H",
        0.078,
        0.103,
    );
    m.glow(|m| {
        for i in 0..32 {
            let a = i as f32;
            let point = |j: f32| q + d.rot(-j * 0.104) * (r - 1.31);
            m.line(point(a), point(a + 1.), h + 1.35, 0.64 * (1. - a / 32.), k);
        }
    });
    for i in 0..22 {
        let u = i as f32 / 22.;
        let at = q + d.rot(-u * 2.) * (r - 1. + 0.7 * (i as f32 * 5.).sin());
        puff(f, at, h + 0.25, 0.46 + u, 0.46 * (1. - u));
        particle(f, at, h + 0.45 + (u * 7.).sin().abs(), 0.19, 1. - u, SPARK);
    }
}
fn saw(m: &mut Mesh, f: &mut Mesh, q: V, h: f32, r: f32, k: u32, t: f32) {
    let d = RIGHT.rot(12. * t);
    let p = Pose::stand(q, h + 1.17, d).grow(r);
    // Motor, vents, two grab handles and a steel guide bar.
    slab(m, &p, [0.22, 0., 0.], [1.22, 0.36, 0.077], INK);
    slab(m, &p, [0.24, 0., 0.03], [1.18, 0.27, 0.08], STEEL);
    slab(m, &p, [0.36, 0., 0.08], [0.76, 0.046, 0.02], DARK);
    slab(m, &p, [-0.48, 0., 0.], [0.62, 0.54, 0.47], 0xff5412);
    slab(m, &p, [-0.49, 0., 0.24], [0.46, 0.43, 0.05], 0xff9421);
    for i in 0..5 {
        slab(
            m,
            &p,
            [-0.64 + i as f32 * 0.07, 0., 0.27],
            [0.033, 0.31, 0.026],
            INK,
        );
    }
    for s in [-1., 1.] {
        slab(m, &p, [-0.85, 0.15 * s, 0.], [0.26, 0.07, 0.09], INK);
        slab(m, &p, [-0.21, 0.31 * s, 0.08], [0.09, 0.08, 0.52], INK);
        m.glow(|m| {
            slab(m, &p, [0.30, 0.166 * s, 0.05], [1.06, 0.041, 0.041], k);
            for i in 0..10 {
                let x = 0.31 + s * ((i as f32 + (t * 16.).fract()) * 0.103 - 0.515);
                let tooth = p.of(Pose::at(x, s * 0.204, 0.04)).yaw(0.52);
                slab(m, &tooth, [0.; 3], [0.057, 0.099, 0.05], 0xfff59b);
            }
        });
    }
    m.drum(q + d * (0.83 * r), h + 1.1, 0.24, 0.16 * r, STEEL, 12);
    m.glow(|m| {
        for i in 0..6 {
            let a = FRAC_PI_2 - (i as f32 + (t * 16.).fract()) * TAU / 12.;
            let tip = p
                .of(Pose::at(0.83, 0., 0.))
                .yaw(a)
                .of(Pose::at(0.173, 0., 0.04));
            slab(m, &tip, [0.; 3], [0.084, 0.062, 0.06], 0xfff59b);
        }
    });
    slab(m, &p, [-0.96, 0., 0.], [0.09, 0.37, 0.09], INK);
    slab(m, &p, [-0.21, 0., 0.35], [0.09, 0.69, 0.09], INK);
    for i in 0..18 {
        let u = i as f32 / 18.;
        let a = d.rot(-u * 2.7);
        puff(
            f,
            q - a * (r * 0.66),
            h + 1.4 + u,
            0.56 + u,
            0.58 * (1. - u),
        );
        particle(
            f,
            q + a * (r * (0.85 + 0.24 * (i as f32 * 2.4).cos())),
            h + 1. + u,
            0.22,
            1. - u,
            SPARK,
        );
    }
}
// A lathe around the long axis. Neighbouring panels alternate steel finishes.
fn hull(m: &mut Mesh, p: &Pose, profile: &[(f32, f32)], k: u32) {
    for i in 0..16 {
        let at = |j: f32, (x, r): (f32, f32)| {
            let (s, c) = (j * TAU / 16.).sin_cos();
            p.point([x, r * c, r * s])
        };
        let a = i as f32;
        for pair in profile.windows(2) {
            m.quad(
                [
                    at(a, pair[0]),
                    at(a + 1., pair[0]),
                    at(a + 1., pair[1]),
                    at(a, pair[1]),
                ],
                k,
                if i % 3 == 0 { 0.87 } else { 1. },
            );
        }
    }
}
pub(super) fn descent(b: &Shot, sub: f32) -> f32 {
    (b.time as f32 - WRECKAGE as f32 - sub) / DESCENT as f32
}
/// Where a thrown piece is `age` seconds after it left the ground at speed `up`: how
/// high it is, and how much of its way and of its spin is behind it. It bounces once.
fn toss(age: f32, up: f32) -> (f32, f32) {
    const G: f32 = 27.;
    let first = 2. * up / G;
    let again = up * 0.36;
    let (t, v) = if age < first {
        (age, up)
    } else {
        ((age - first).min(2. * again / G), again)
    };
    let u = (age / (first * 1.5)).min(1.);
    ((v * t - G / 2. * t * t).max(0.), 1. - (1. - u) * (1. - u))
}
/// The same number for the same `n`, with no pattern from one to the next.
fn chance(n: f32) -> f32 {
    ((n * 12.9898 + 4.1).sin() * 43758.547).rem_euclid(1.)
}
fn rocket(m: &mut Mesh, f: &mut Mesh, b: &Shot, sub: f32, t: f32) {
    let (q, h, k) = (b.end, b.end_h, tone(b.team));
    let left = descent(b, sub);
    let fall = left.max(0.);
    let age = -left * DESCENT as f32 / HZ as f32;
    if age < 0.1 {
        m.ring(q, h + 0.08, b.size, 0.19, k, 64);
        m.ring(q, h + 0.09, b.size * (1. - fall).max(0.01), 0.09, k, 48);
        m.drum(q, h + 0.02, 0.018, 1. + 2.4 * (1. - fall), 0x272836, 24);
        for i in 0..8 {
            let d = RIGHT.rot(i as f32 * TAU / 8.);
            m.glow(|m| m.line(q + d * b.size, q + d * (b.size - 1.1), h + 0.1, 0.32, k));
        }
    }
    // Out of control: it tumbles in from far up the screen, faster all the way, and
    // only the ground straightens it out, nose first.
    let way = 1. - (1. - fall).powf(1.8);
    let dive = 1.2 + 8. * fall + 0.16 * (t * 31.).sin() * fall;
    let whole = Pose::stand(q - RIGHT * (15. * way), h + 3.5 + 23. * way, RIGHT)
        .pitch(dive)
        .roll(7. * fall);
    // The engines, the tank and the nose: the middle of each, how high and how far
    // the ground throws it, which way, and how often it turns over.
    let parts = [
        (-2.3, 15.5, 5.6, 2.5, 3.),
        (0.05, 9., 3.4, -0.75, 1.),
        (2.95, 13., 7.2, 0.35, 4.),
    ];
    let poses = parts.map(|(x, up, far, turn, flips)| {
        if age < 0. {
            return whole.of(Pose::at(x, 0., 0.));
        }
        let (high, done) = toss(age, up);
        // What is left burns down before it disappears.
        let size = ((1.5 - age) * 5.).clamp(0.02, 1.);
        let from = 3.5 - x * 0.93;
        let y = h + high + from.max(0.) * (1. - done) + 1.1 * done * size;
        let d = RIGHT.rot(turn);
        Pose::stand(q + d * (far * done), y, RIGHT.rot(turn * done))
            .pitch(1.2 * (1. - done) + flips * std::f32::consts::PI * done)
            .roll(2. * done * (1. - done) * flips)
            .grow(size)
    });
    let [tail, tank, nose] = &poses;
    hull(
        m,
        tail,
        &[(-1.1, 0.), (-1.1, 1.22), (1.1, 1.22), (1.1, 0.)],
        STEEL,
    );
    hull(
        m,
        tank,
        &[(-1.25, 0.), (-1.25, 1.22), (1.25, 1.22), (1.25, 0.)],
        STEEL,
    );
    hull(
        m,
        nose,
        &[
            (-1.65, 0.),
            (-1.65, 1.22),
            (-0.5, 1.22),
            (0.4, 1.05),
            (1.28, 0.56),
            (1.75, 0.),
        ],
        STEEL,
    );
    for (p, x) in [
        (tail, -0.96),
        (tail, 0.75),
        (tank, -1.2),
        (tank, 1.1),
        (nose, -0.54),
    ] {
        hull(m, p, &[(x, 1.24), (x + 0.062, 1.24)], DARK);
    }
    hull(m, tail, &[(-0.2, 1.24), (0.15, 1.24)], k);
    hull(m, nose, &[(-0.05, 1.17), (0.33, 1.12)], INK);
    let plate = tank.roll(0.86).of(Pose::at(0., 1.22, 0.));
    slab(m, &plate, [0.; 3], [2.46, 0.2, 1.1], INK);
    print(m, plate, "OOPS!", 0.078, 0.095);
    for s in [-1., 1.] {
        for (p, x, len, w) in [(tail, 0., 2.2, 1.2), (nose, -0.95, 1.32, 0.86)] {
            let flap = p.of(Pose::at(x, 1.54 * s, 0.)).yaw(0.38 * s);
            slab(m, &flap, [0.; 3], [len, w, 0.21], DARK);
            slab(m, &flap, [0.; 3], [len * 0.88, w * 0.81, 0.24], STEEL);
        }
    }
    for i in 0..7 {
        let a = i as f32 * TAU / 6.;
        let r = if i == 6 { 0. } else { 0.76 };
        let engine = tail.of(Pose::at(-1., r * a.cos(), r * a.sin()));
        hull(m, &engine, &[(0., 0.21), (-0.65, 0.36), (-0.65, 0.28)], INK);
        // They cough all the way down.
        if age < 0. && (t * 17. + i as f32 * 2.4).sin() > -0.3 {
            hull(m, &engine, &[(-0.64, 0.29), (-0.68, 0.)], 0xffdd84);
        }
    }
    if age < 0. {
        // Fire and black smoke stay behind along the way it came.
        for i in 0..44 {
            let n = i as f32;
            let back = n / 44. * 0.42;
            let old = fall + back;
            if old > 1. {
                break;
            }
            let way = 1. - (1. - old).powf(1.8);
            let drift = RIGHT.rot(n * 2.4) * (0.3 + back * 3.4);
            let a = q - RIGHT * (15. * way) + drift;
            let y = h + 4. + 23. * way + (n * 4.).sin() * 0.7;
            if i % 3 == 2 {
                puff(f, a, y, 1.1 + back * 4., 0.55 * (1. - back * 2.2));
            } else {
                particle(f, a, y, 1.5 - back * 2., 1. - back * 2., FIERY);
            }
        }
        return;
    }
    // The blast is there at once and slows down as it grows.
    let wave = 1. - (1. - (age * 3.4).min(1.)).powi(3);
    let heat = (1. - age * 1.15).max(0.);
    m.drum(q, h + 0.025, 0.018, 1.5 + 3.4 * wave, 0x1d1a1f, 24);
    if age < 0.34 {
        m.glow(|m| {
            m.ring(
                q,
                h + 0.3,
                b.size * wave,
                0.9 * (1. - age / 0.34),
                0xffe2a0,
                48,
            )
        });
    }
    for i in 0..40 {
        let n = i as f32;
        let d = RIGHT.rot(n * 2.4);
        let far = 0.12 + 0.88 * chance(n).sqrt();
        let u = (t * 1.9 + n * 0.618).fract();
        // A ball of fire, then flames all over the crater.
        particle(
            f,
            q + d * (b.size * 0.72 * wave * far),
            h + 0.6 + (1. - far) * 7. * wave + u * heat,
            (0.6 + 2.9 * heat * heat) * (0.6 + 0.6 * chance(n + 50.)),
            0.98 - 0.5 * age,
            FIERY,
        );
        // Sparks fly far beyond it.
        let up = 7. + 9. * (n * 0.414).fract();
        particle(
            f,
            q + d * (b.size * 1.25 * wave * far),
            h + (up * age - 13. * age * age).max(0.1),
            0.36,
            (1. - age).max(0.),
            SPARK,
        );
        if i % 2 == 0 {
            puff(
                f,
                q + d * (1. + 2.6 * wave * far),
                h + 1. + 8. * age * far + 2. * wave,
                1.3 + 2.3 * age,
                0.62 * (1. - age / 1.5).max(0.) * (age * 8.).min(1.),
            );
        }
    }
    // Torn plates rain down all around.
    for i in 0..16 {
        let n = i as f32;
        let (high, done) = toss(age, 9. + 9. * (n * 0.618).fract());
        let d = RIGHT.rot(n * 2.4 + 0.5);
        let size = (0.32 + 0.4 * (n * 0.414).fract()) * ((1.5 - age) * 5.).clamp(0.02, 1.);
        let p = Pose::stand(
            q + d * ((3.5 + 5.5 * (n * 0.77).fract()) * done),
            h + 0.1 + high,
            d,
        )
        .pitch(done * 13. + n)
        .roll(done * 9.);
        let c = [STEEL, DARK, INK][i % 3];
        slab(m, &p, [0.; 3], [size * 1.7, size, 0.1], c);
    }
    // Each piece trails fire, and two of them go off again.
    for (i, p) in poses.iter().enumerate() {
        let a = V(p.o[0], p.o[2]);
        for j in 0..5 {
            let u = (t * 2.7 + j as f32 * 0.21 + i as f32 * 0.4).fract();
            particle(
                f,
                a,
                p.o[1] + u * 1.9,
                1.25 * (1. - 0.6 * u),
                0.9 - 0.7 * u,
                FIERY,
            );
        }
        let since = age - [0.42, 9., 0.7][i];
        if (0. ..0.4).contains(&since) {
            for j in 0..9 {
                let d = RIGHT.rot(j as f32 * 2.4) * (0.35 + 0.65 * chance(j as f32));
                let r = 1. - (1. - since / 0.4).powi(2);
                let y = p.o[1] + 0.4 + (j % 3) as f32 * r;
                particle(
                    f,
                    a + d * (2.7 * r),
                    y,
                    1.9 * (1. - since / 0.45),
                    1. - since,
                    FIERY,
                );
            }
        }
    }
}

#[test]
fn the_rocket_speeds_up_and_breaks_apart() {
    let (high, done) = toss(0., 12.);
    assert_eq!((high, done), (0., 0.));
    assert!(toss(0.45, 12.).0 > 2.);
    let (high, done) = toss(1.5, 12.);
    assert!(high < 0.01 && done == 1.);
    let top = |time: u32| {
        let (mut m, mut f) = (Mesh::default(), Mesh::default());
        let b = Shot {
            kind: ROCKET,
            size: 9.4,
            time,
            ..Default::default()
        };
        rocket(&mut m, &mut f, &b, 0., 0.);
        m.0.chunks_exact(6).map(|v| v[1]).fold(0., f32::max)
    };
    let at = |past: u32| top(WRECKAGE + DESCENT - past);
    assert!(at(0) > 20.);
    assert!(at(24) - at(30) > (at(0) - at(6)) * 1.5, "faster at the end");
}

#[test]
fn every_tick_is_visible_finite_and_fits_three_casts() {
    let (mut m, mut f) = (Mesh::default(), Mesh::default());
    for (kind, count, span, size) in [
        (ROCKET, 1, DESCENT + WRECKAGE, 9.4),
        (BRAIN, 10, 55, 1.55),
        (KETTLEBELL, 1, 90, 8.65),
        (FACT, 10, 20, 1.15),
        (LOBSTER, 9, 55, 1.45),
        (AFUERA, 1, 70, 3.),
    ] {
        let mut peak = 0;
        for time in 0..=span {
            for sub in [0., 0.5, 0.999] {
                m.clear();
                f.clear();
                for style in 0..count {
                    let b = Shot {
                        kind,
                        time,
                        span,
                        size,
                        style: if kind == FACT { style + time } else { style },
                        end: if time == span { V(0., 0.) } else { V(1., 0.) },
                        team: time as usize % 2,
                        ..Default::default()
                    };
                    let start = m.0.len();
                    draw(
                        &mut m,
                        &mut f,
                        &b,
                        None,
                        sub,
                        (time as f32 + sub) / HZ as f32,
                    );
                    assert!(m.0.len() > start + 18 * 28);
                }
                assert!(m.0.iter().chain(&f.0).all(|v| v.is_finite()));
                peak = peak.max((m.0.len() + f.0.len()) / 18);
            }
        }
        println!("{kind} peak {peak} triangles");
        assert!(peak * 3 <= 12000);
    }
}
#[test]
fn cuts_and_ready_colors() {
    let mut p = Player {
        dead: RESPAWN,
        hit_weapon: BRAIN,
        ..Default::default()
    };
    assert_eq!(models::cut_of(&p), Some(0));
    for id in 0..4 {
        p.id = id;
        p.hit_weapon = AFUERA;
        let cut = models::cut_of(&p);
        p.hit_weapon = SAW;
        assert_eq!(cut, models::cut_of(&p));
    }
    let mut colors = Vec::new();
    for hero in 1..=6 {
        p.hero = hero;
        p.dead = 0;
        let mut m = Mesh::default();
        heroes::ready(&mut m, &p, 1.);
        assert!(!colors.contains(&m.0[3..6].to_vec()));
        colors.push(m.0[3..6].to_vec());
    }
}

#[test]
fn glowing_casts_light_their_path() {
    for kind in [ROCKET, FACT, KETTLEBELL, AFUERA] {
        let shot = Shot {
            kind,
            end: V(4., 0.),
            size: 8.65,
            time: WRECKAGE,
            ..Default::default()
        };
        let mut state = State {
            shots: vec![shot],
            ..Default::default()
        };
        let lamp = light::fight(&state, 0., 0.)[0];
        assert!(lamp.color.iter().all(|x| x.is_finite()));
        if kind == ROCKET {
            state.shots[0].time += 1;
            assert!(lamp.color[0] > light::fight(&state, 0., 0.)[0].color[0]);
            assert_eq!(lamp.at[0], 4.);
        } else if kind == KETTLEBELL {
            assert!(lamp.at[0] > 5.);
        } else {
            assert_eq!(light::fight(&state, 0.5, 0.)[0].at[0], 2.);
        }
    }
}
#[test]
fn casts_animate_the_fighter() {
    let figure = |kind, t| {
        let mut m = Mesh::default();
        let p = Player {
            hero: kind - MOVE,
            act: 10,
            dir: RIGHT,
            slot: 2,
            ..Default::default()
        };
        let act = models::Act {
            t,
            bell: (kind == KETTLEBELL).then_some(8.65),
            ..Default::default()
        };
        models::operator(&mut m, &p, &models::Gait::default(), act);
        assert!(
            m.1.iter()
                .flat_map(|i| &i.data)
                .chain(&m.0)
                .all(|x| x.is_finite())
        );
        m
    };
    assert_ne!(figure(FACT, 0.).0, figure(FACT, 0.03125).0);
    let stretched = figure(KETTLEBELL, 0.);
    assert!(stretched.1.iter().any(|i| i.data[0].abs() > 5.));
}
