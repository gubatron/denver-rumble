//! What the champions' signature moves look like. See `rumble_sim::MOVES`.
use super::*;

use Model::{
    BEAD, BILLET, BOSS, CHITIN, FANG, FITTING, FLESH, GYRUS, NOZZLE, OGIVE, PINCER, SHANK, SLEEVE,
    SPUR, WEIGHT,
};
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

/// Stretch in local space. model.vert uses the inverse transpose for the normals.
fn part(m: &mut Mesh, p: &Pose, model: Model, [x, y, z]: Pt, size: Pt, k: u32) {
    let mut pose = p.of(Pose::at(x, y, z));
    pose.x = pose.x.map(|v| v * size[0]);
    pose.y = pose.y.map(|v| v * size[1]);
    pose.z = pose.z.map(|v| v * size[2]);
    m.model(model, pose, Look::of(k));
}
fn slab(m: &mut Mesh, p: &Pose, at: Pt, size: Pt, k: u32) {
    part(m, p, BILLET, at, size, k);
}
fn limb(m: &mut Mesh, p: &Pose, model: Model, a: Pt, b: Pt, r: f32, k: u32) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let front = if d[0].abs() + d[1].abs() > d[2].abs() {
        [0., 0., 1.]
    } else {
        [1., 0., 0.]
    };
    let bone = p.of(Pose::bone(a, b, front));
    part(
        m,
        &bone,
        model,
        [0.; 3],
        [d[0].hypot(d[1]).hypot(d[2]), r, r],
        k,
    );
}
fn brain(m: &mut Mesh, p: &Pose, t: f32) {
    let hop = 0.33 * t.sin().abs();
    let head = p.of(Pose::at(0., 0., 0.74 + hop)).roll(0.12 * t.sin());
    let pulse = (t * 0.55).sin();
    let cortex = head.grow(1. + 0.04 * pulse);
    part(
        m,
        &cortex,
        FLESH,
        [-0.04, 0., 0.],
        [0.8, 0.65, 0.55],
        0x931632,
    );
    // The spinal cord lags behind the bounce.
    let joint = [-0.54, 0.1 * t.sin(), -0.57];
    limb(m, &head, FANG, [-0.35, 0., -0.22], joint, 0.17, 0xeb7587);
    limb(
        m,
        &head,
        FANG,
        joint,
        [-0.79, 0.21 * (t - 0.9).sin(), -0.64 - hop * 0.6],
        0.105,
        0xffab84,
    );
    for s in [-1., 1.] {
        for i in 0..4 {
            let x = i as f32 - 1.5;
            let r = 1.08 - 0.117 * x * x;
            let fold = cortex
                .of(Pose::at(x * 0.355 - 0.08, 0., 0.03))
                .yaw(s * (0.056 * x + 0.06 * pulse));
            part(
                m,
                &fold,
                if i == 1 || i == 2 {
                    Model::VEINED
                } else {
                    GYRUS
                },
                [0.; 3],
                [1.28, s * r, r * 0.91],
                if i % 2 == 0 { 0xffd6ef } else { 0xffffff },
            );
        }
        for i in -1..=1 {
            let x = i as f32;
            let foot = [
                0.43 * x + 0.18 * s * (t + x).cos(),
                0.69 * s,
                0.08 + 0.22 * (s * (t + x).sin()).max(0.),
            ];
            limb(
                m,
                p,
                SHANK,
                [0.32 * x, 0.36 * s, 0.56 + hop],
                foot,
                0.077,
                0xa42852,
            );
            limb(
                m,
                p,
                FANG,
                foot,
                plus(foot, [0.23, 0., -0.03]),
                0.074,
                0xff8897,
            );
        }
        let eye = [0.62, 0.34 * s, 0.3];
        part(m, &head, FLESH, eye, [0.31; 3], 0xffdb57);
        let iris = plus(eye, [0.226, 0.038 * (t + s).sin(), 0.173]);
        part(m, &head, BEAD, iris, [0.149; 3], 0xb60a12);
        part(
            m,
            &head,
            BEAD,
            plus(iris, [0.068, 0., 0.075]),
            [0.089; 3],
            INK,
        );
        part(
            m,
            &head,
            BEAD,
            plus(iris, [0.09, -0.044, 0.15]),
            [0.043; 3],
            0xffffff,
        );
        limb(
            m,
            &head,
            FANG,
            [0.92, 0.032 * s, 0.484],
            [0.56, 0.67 * s, 0.746],
            0.098,
            0x590d28,
        );
    }
    let gape = 0.16 + 0.13 * (t * 1.7).sin();
    part(
        m,
        &head,
        FLESH,
        [0.69, 0., -0.2],
        [0.31, 0.52, gape + 0.108],
        0x32061a,
    );
    for s in [-1., 1.] {
        let lip = -0.2 + s * (gape + 0.055);
        part(
            m,
            &head,
            BEAD,
            [0.847, 0., lip],
            [0.155, 0.49, 0.085],
            0xb72847,
        );
        for i in 0..5 {
            let y = (i as f32 - 2.) * 0.185 + 0.027 * s;
            let x = 0.983 - y * y * 0.6;
            let len = 0.125 + 0.112 * chance(i as f32 + s * 3.);
            limb(
                m,
                &head,
                FANG,
                [x, y, lip],
                [x + 0.099, y * 0.89, lip - s * len],
                0.088,
                0xffedb9,
            );
        }
        let drip = (t * 0.21 + s * 0.24).rem_euclid(1.);
        let a = [0.95, 0.26 * s, -0.25 - gape];
        let b = plus(a, [-0.075 * drip, 0., -0.115 - 0.32 * drip]);
        limb(m, &head, FANG, a, b, 0.026, 0xc5ff64);
        part(m, &head, BEAD, b, [0.046, 0.046, 0.074], 0xabff50);
    }
}
fn lobster(m: &mut Mesh, p: &Pose, t: f32, king: bool) {
    const RED: u32 = 0xff4021;
    let body = p.of(Pose::at(0., 0., 0.51 + 0.06 * t.sin())).pitch(-0.53);
    for i in -2..=2 {
        let x = i as f32;
        let fan = p
            .of(Pose::at(-0.72, 0.148 * x, 0.21))
            .yaw(-0.45 * x)
            .pitch(0.1 * t.sin());
        part(
            m,
            &fan,
            BOSS,
            [0.; 3],
            [0.254, 0.12, 0.068],
            if i % 2 == 0 { RED } else { 0xb71c19 },
        );
    }
    for i in 0..4 {
        let x = i as f32;
        let r = 0.215 + x * 0.038;
        part(
            m,
            &body,
            BOSS,
            [-0.54 + x * 0.147, 0., 0.],
            [0.156, r, r * 0.91],
            if i % 2 == 0 { 0xdc2617 } else { 0xff5125 },
        );
    }
    part(m, &body, CHITIN, [0.05, 0., 0.06], [0.43, 0.38, 0.39], RED);
    part(
        m,
        &body,
        CHITIN,
        [0.34, 0., 0.01],
        [0.175, 0.31, 0.33],
        0xff934e,
    );
    for s in [-1., 1.] {
        for i in 0..4 {
            let x = i as f32;
            let a = t + s + x * 2.;
            let knee = [x * 0.18 - 0.51, s * 0.48, 0.37];
            let heel = [
                knee[0] + 0.12 * a.cos(),
                s * 0.65,
                0.04 + 0.18 * a.sin().max(0.),
            ];
            limb(m, p, SHANK, [knee[0], s * 0.14, 0.38], knee, 0.069, RED);
            limb(m, p, SPUR, knee, heel, 0.064, 0xe92c15);
            let knob = [0.18 - x * 0.14, s * 0.19, 0.39 - 0.031 * x * x];
            part(m, &body, BOSS, knob, [0.068; 3], 0xff8232);
            limb(
                m,
                &body,
                SPUR,
                knob,
                plus(knob, [-0.14, s * 0.067, 0.13]),
                0.063,
                0xffb257,
            );
        }
        let lift = 0.72 + 0.12 * (t + s).sin();
        let claw = p
            .of(Pose::at(0.32, 0.61 * s, lift))
            .yaw(-0.36 * s)
            .pitch(-0.18);
        let elbow = [0.018, 0.49 * s, 0.51];
        limb(m, p, SHANK, [0., 0.22 * s, 0.43], elbow, 0.125, 0xa31214);
        limb(m, p, SHANK, elbow, [0.32, 0.61 * s, lift], 0.143, RED);
        part(m, &claw, CHITIN, [0.; 3], [0.31, 0.287, 0.26], RED);
        for side in [-1., 1.] {
            // Pause at full stretch and slam the serrations together.
            let open = (0.6 + 0.72 * (t + s).sin()).clamp(0., 1.);
            let jaw = claw
                .of(Pose::at(0.13, side * 0.142, 0.09))
                .yaw(side * (0.59 * open - 0.275));
            part(m, &jaw, PINCER, [0.; 3], [1., side, 1.], 0xff5023);
            for j in 0..2 {
                let x = 0.14 + j as f32 * 0.123;
                limb(
                    m,
                    &jaw,
                    SPUR,
                    [x, 0., 0.],
                    [x + 0.046, -side * 0.115, 0.],
                    0.043,
                    0xffbc70,
                );
            }
        }
        let eye = [0.27, 0.183 * s, 0.48];
        limb(m, &body, SHANK, [0.22, 0.14 * s, 0.27], eye, 0.067, INK);
        part(m, &body, FLESH, eye, [0.164; 3], 0xfff7cf);
        part(
            m,
            &body,
            BEAD,
            plus(eye, [0.121, 0., 0.084]),
            [0.093; 3],
            INK,
        );
        let mut a = [0.32, 0.22 * s, 0.25];
        for j in 1..=4 {
            let u = j as f32 * 0.25;
            let sway = (t * 0.48 - u * 2. + s).sin();
            let b = [
                0.32 + 0.688 * u,
                s * (0.22 + u * (0.39 + 0.16 * sway)),
                0.25 + 0.85 * u - 0.72 * u * u + 0.17 * u * sway,
            ];
            limb(m, &body, SHANK, a, b, 0.036 - 0.019 * u, 0xff6734);
            a = b;
        }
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
            limb(m, &crown, FITTING, [x, 0., 0.04], tip, 0.058, GOLD);
            part(m, &crown, BOSS, tip, [0.064; 3], 0xffcc31);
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
    for side in [-1., 1.] {
        limb(
            m,
            &face,
            FITTING,
            [side * r, 0., -height * 5.7],
            [side * r, 0., height * 5.7],
            0.046,
            STEEL,
        );
    }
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
    m.model(WEIGHT, p.pitch(-FRAC_PI_2), Look::of(0x697380));
    for s in [-1., 1.] {
        limb(
            m,
            &p,
            FITTING,
            [-0.68, s * 0.72, 0.],
            [-1.7, s * 0.72, 0.],
            0.19,
            STEEL,
        );
        limb(
            m,
            &p,
            FITTING,
            [-1.58, s * 0.72, 0.],
            [-1.94, s * 0.47, 0.],
            0.21,
            STEEL,
        );
        limb(
            m,
            &p,
            FITTING,
            [-1., s * 0.72, 0.],
            [-1.21, s * 0.72, 0.],
            0.245,
            0xc79350,
        );
    }
    limb(
        m,
        &p,
        FITTING,
        [-1.94, -0.56, 0.],
        [-1.94, 0.56, 0.],
        0.191,
        INK,
    );
    for i in -3..=3 {
        let y = i as f32 * 0.131;
        limb(
            m,
            &p,
            FITTING,
            [-1.94, y, 0.],
            [-1.94, y + 0.044, 0.],
            0.2,
            STEEL,
        );
    }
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
        part(
            m,
            &p,
            Model::CUTTER,
            [0.30, 0.166 * s, 0.05],
            [1.06, 0.041, 0.041],
            k,
        );
        for i in 0..10 {
            let x = 0.31 + s * ((i as f32 + (t * 16.).fract()) * 0.103 - 0.515);
            let tooth = p.of(Pose::at(x, s * 0.204, 0.04)).yaw(0.52);
            part(
                m,
                &tooth,
                Model::CUTTER,
                [0.; 3],
                [0.057, 0.099, 0.05],
                0xfff59b,
            );
        }
    }
    limb(
        m,
        &p,
        SLEEVE,
        [0.83, 0., -0.039],
        [0.83, 0., 0.066],
        0.16,
        STEEL,
    );
    limb(
        m,
        &p,
        FITTING,
        [0.83, 0., 0.06],
        [0.83, 0., 0.082],
        0.066,
        DARK,
    );
    for s in [-1., 1.] {
        limb(
            m,
            &p,
            FITTING,
            [-0.53, 0.24 * s, 0.],
            [-0.53, 0.31 * s, 0.],
            0.185,
            INK,
        );
        limb(
            m,
            &p,
            FITTING,
            [-0.53, 0.3 * s, 0.],
            [-0.53, 0.322 * s, 0.],
            0.112,
            STEEL,
        );
        for i in 0..4 {
            let x = -0.08 + i as f32 * 0.258;
            limb(
                m,
                &p,
                FITTING,
                [x, s * 0.086, 0.066],
                [x, s * 0.086, 0.083],
                0.022,
                INK,
            );
        }
    }
    for i in 0..6 {
        let a = FRAC_PI_2 - (i as f32 + (t * 16.).fract()) * TAU / 12.;
        let tip = p
            .of(Pose::at(0.83, 0., 0.))
            .yaw(a)
            .of(Pose::at(0.173, 0., 0.04));
        part(
            m,
            &tip,
            Model::CUTTER,
            [0.; 3],
            [0.084, 0.062, 0.06],
            0xfff59b,
        );
    }
    slab(m, &p, [-0.96, 0., 0.], [0.09, 0.37, 0.09], INK);
    limb(
        m,
        &p,
        FITTING,
        [-0.21, -0.35, 0.35],
        [-0.21, 0.35, 0.35],
        0.056,
        INK,
    );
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
fn band(m: &mut Mesh, p: &Pose, x: f32, len: f32, r: f32, k: u32) {
    part(m, p, SLEEVE, [x, 0., 0.], [len, r, r], k);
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
    band(m, tail, -1.1, 2.2, 1.22, 0x8c9bac);
    band(m, tank, -1.25, 2.5, 1.22, 0xe6e9ee);
    m.model(OGIVE, nose.of(Pose::at(-1.65, 0., 0.)), Look::of(0xe1e5eb));
    for (p, x) in [
        (tail, -0.96),
        (tail, 0.75),
        (tank, -1.2),
        (tank, 1.1),
        (nose, -0.54),
    ] {
        band(m, p, x, 0.072, 1.254, DARK);
    }
    band(m, tail, -0.2, 0.35, 1.24, k);
    band(m, nose, -0.05, 0.38, 1.185, INK);
    for i in 0..8 {
        let rail = tank.roll(i as f32 * TAU / 8.);
        limb(
            m,
            &rail,
            FITTING,
            [-1.13, 1.205, 0.],
            [1.1, 1.205, 0.],
            0.054,
            0x78869a,
        );
        let port = nose.roll(i as f32 * TAU / 8.);
        limb(
            m,
            &port,
            FITTING,
            [-1.04, 1.17, 0.],
            [-1.04, 1.27, 0.],
            0.236,
            0xd59344,
        );
        limb(
            m,
            &port,
            FITTING,
            [-1.04, 1.26, 0.],
            [-1.04, 1.29, 0.],
            0.181,
            0x173042,
        );
    }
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
        part(m, &engine, NOZZLE, [0.; 3], [1.; 3], 0xc0b6a4);
        // They cough all the way down.
        if age < 0. && (t * 17. + i as f32 * 2.4).sin() > -0.3 {
            m.model(Model::IGNITION, engine, Look::of(0xffdd84));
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
        m.1.iter().find(|i| i.model == OGIVE).unwrap().data[7]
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
        (LOBSTER, 8, 55, 1.45),
        (AFUERA, 1, 70, 3.),
    ] {
        let mut peak = 0;
        let mut total = 0;
        let mut upload = 0;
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
                    let start = m.1.len();
                    draw(
                        &mut m,
                        &mut f,
                        &b,
                        None,
                        sub,
                        (time as f32 + sub) / HZ as f32,
                    );
                    assert!(m.1.len() > start);
                }
                assert!(m.0.iter().chain(&f.0).all(|v| v.is_finite()));
                let dynamic = (m.0.len() + f.0.len()) / 18;
                peak = peak.max(dynamic);
                upload = upload.max(dynamic * 18 + m.1.len() * 20);
                assert!(m.1.iter().flat_map(|i| &i.data).all(|v| v.is_finite()));
                total = total.max(
                    dynamic
                        + m.1
                            .iter()
                            .map(|i| models::range(i.model).1 as usize / 3)
                            .sum::<usize>(),
                );
            }
        }
        println!(
            "{kind} peak {peak} streamed, {total} total triangles, {} upload bytes",
            upload * 4
        );
        // Three simultaneous casts share the old 12k dynamic triangle budget.
        assert!(upload * 3 <= 12000 * 18);
        assert!(total <= 24000);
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
