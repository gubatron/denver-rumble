use super::*;
#[path = "arsenal.rs"]
mod props;

/// The operator supplies the pose shared by the two hands.
pub(super) fn issued(m: &mut Mesh, held: &Pose, p: &Player) -> bool {
    let Some(w) = arsenal::carried(p.role, p.id) else {
        return false;
    };
    props::held(m, held, w);
    true
}

/// Draws one shot: solid parts into `m`, fire and sparks into `puffs`.
pub(super) fn shot(
    m: &mut Mesh,
    puffs: &mut Mesh,
    walls: &[Cover],
    b: &Shot,
    sub_tick: f32,
    t: f32,
) {
    if let Some(w) = arsenal::issue(b.kind) {
        return props::flight(m, b, w, sub_tick);
    }
    let k = tone(b.team);
    match b.kind {
        2 | 3 => gunfire(m, puffs, b),
        4 => {
            let left = (b.time as f32 / ((b.end - b.p).len() * 1.4 + 2.)).min(1.);
            let f = (b.end - b.p).unit();
            let q = b.end + (b.p - b.end) * left;
            let h = 1.2 + left * b.start_h + (1. - left) * b.end_h;
            m.model(
                Model::ROCKET,
                Pose::stand(q, h, f).grow(0.72),
                Look::of(0xe23a28),
            );
            let back = |far: f32, up: f32| pt(q - f * far, h + up);
            for i in 0..3 {
                let n = i as f32;
                let long = 1.9 + 0.35 * (t * 47. + n * 2.).sin();
                let wave = 0.07 * (t * 60. + n * 2.1).sin();
                streak(
                    puffs,
                    back(0.3, 0.),
                    back(long, wave),
                    0.3 - 0.06 * n,
                    1.,
                    FIERY,
                );
            }
            streak(puffs, back(0.2, 0.), back(2.8, 0.), 0.16, 0.8, SPARK);
            for i in 0..8 {
                let u = (t * 4.1 + i as f32 * 0.618).fract();
                let (far, up) = (
                    0.8 + 2.6 * u,
                    0.3 * (i as f32 * 2.4).sin() * u - 0.5 * u * u,
                );
                streak(
                    puffs,
                    back(far, up),
                    back(far + 0.3, up),
                    0.035,
                    1. - u,
                    SPARK,
                );
            }
            particle(puffs, q - f * 0.5, h, 0.55, 0.3, SPARK);
        }
        5 => {
            let r = radius(b.kind);
            let u = b.time as f32 / GRENADE as f32;
            m.ring(b.end, b.end_h + 0.09, r, 0.09, 0xff3021, 56);
            m.ring(b.end, b.end_h + 0.1, r * b.time as f32 / 70., 0.08, k, 40);
            let q = b.end + (b.p - b.end) * u;
            let h = 0.3 + b.start_h * u + b.end_h * (1. - u) + 14. * u * (1. - u);
            let spin = t * 9.;
            m.model(
                Model::GRN,
                Pose::stand(q, h, V(1., 0.).rot(spin))
                    .pitch(spin * 0.7)
                    .grow(1.4),
                Look::of(k),
            );
            particle(puffs, q, h + 0.3, 0.3, 0.6, SPARK);
        }
        6 => raid(m, puffs, b, sub_tick, k),
        FLAME => flames(puffs, b, t),
        SAW => exhaust(puffs, b, t),
        SHOCKWAVE => boom(m, puffs, walls, b, sub_tick),
        _ => explosion(m, puffs, b, sub_tick),
    }
}
/// A particle drawn out from `a` to `b`: a flying spark, or a tongue of fire.
pub(super) fn streak(puffs: &mut Mesh, a: Pt, b: Pt, wide: f32, strength: f32, kind: f32) {
    // Towards the camera, as in the shaders.
    const EYE: Pt = [-0.3936, 0.755, 0.5248];
    let d: Pt = std::array::from_fn(|i| b[i] - a[i]);
    let n = [
        d[1] * EYE[2] - d[2] * EYE[1],
        d[2] * EYE[0] - d[0] * EYE[2],
        d[0] * EYE[1] - d[1] * EYE[0],
    ];
    let len = n.iter().map(|x| x * x).sum::<f32>().sqrt();
    if len < 1e-4 || strength <= 0. {
        return;
    }
    for (x, z) in [
        (-1., -1.),
        (1., -1.),
        (1., 1.),
        (-1., -1.),
        (1., 1.),
        (-1., 1.),
    ] {
        let p: Pt =
            std::array::from_fn(|i| (a[i] + b[i]) * 0.5 + d[i] * 0.5 * x + n[i] / len * wide * z);
        puffs.0.extend([p[0], p[1], p[2], x + kind, z, -strength]);
    }
}
/// Sound you can see. It breaks against cover, so whoever hides behind some is safe.
fn boom(m: &mut Mesh, puffs: &mut Mesh, walls: &[Cover], b: &Shot, sub_tick: f32) {
    const PARTS: usize = 160;
    let r = shockwave((b.time as f32 - sub_tick).max(0.));
    let way = |j: f32| V(1., 0.).rot(j * std::f32::consts::TAU / PARTS as f32);
    for i in 0..PARTS {
        let (from, mid, to) = (way(i as f32), way(i as f32 + 0.5), way(i as f32 + 1.));
        let reach = shockwave_reach(walls, b.p, mid, r);
        for (back, wide, color) in [
            (0., 0.34, 0xff2f8a),
            (0.7, 0.16, 0xffb04a),
            (1.4, 0.08, 0xff2f8a),
        ] {
            let r = r - back;
            if r > 0.2 && r <= reach {
                let h = 0.5 - back * 0.25;
                m.glow(|m| m.line(b.p + from * r, b.p + to * r, h, wide, color));
            }
        }
        // Spray where it just broke.
        let late = r - reach;
        if late > 0. && late < 2.5 && i % 2 == 0 {
            let fade = 1. - late / 2.5;
            let at = b.p + mid * (reach - 0.15);
            particle(puffs, at, 0.4 + late * 0.5, 0.5, fade, SPARK);
        }
    }
}
/// Local y carries normalized age in its magnitude, leaving its sign
/// for the billboard corner. No extra vertex stream.
pub(super) fn smoke(m: &mut Mesh, q: V, y: f32, r: f32, strength: f32, age: f32) {
    let start = m.0.len();
    particle(m, q, y, r, strength, 64.);
    for v in m.0[start..].chunks_exact_mut(6) {
        v[4] *= 1. + age.clamp(0., 1.);
    }
}

pub(super) const COLUMN: f32 = 6.;

pub(super) fn column(m: &mut Mesh, b: &Shot, age: f32, tick: u32) {
    if !(0.08..COLUMN).contains(&age) {
        return;
    }
    // A cap from the initial impulse, then a narrower stem fed by the ground.
    for i in 0..14 {
        let f = i as f32 / 14.;
        let life = age - 0.08 - 1.65 * f * f;
        if life <= 0. {
            continue;
        }
        let a = (tick % 997) as f32 + i as f32 * 2.4;
        let lift = life * (0.58 + 0.14 * a.cos());
        let spread = (life * 2.8).min(1.).sqrt();
        let q = b.end
            + V((1.3 - f) * spread, 0.).rot(a + 0.26 * life)
            + V(0.13 + 0.052 * life, 0.08) * life;
        let h = b.end_h + 0.45 + lift + 1.25 * (1. - f) * spread;
        let radius = (0.88 + 0.18 * a.sin() + 0.17 * life) * spread;
        smoke(
            m,
            q,
            h,
            radius,
            0.55 * spread * (1. - age / COLUMN).powi(2),
            life / COLUMN,
        );
    }
}

/// A roaring cone that widens and climbs as it goes.
fn flames(puffs: &mut Mesh, b: &Shot, t: f32) {
    let full = b.end - b.p;
    let f = full.unit();
    let side = V(-f.1, f.0);
    let fade = (b.time as f32 / 4.).min(1.);
    let rand = |n: f32| ((n * 12.9898).sin() * 43758.547).fract().abs();
    for i in 0..60 {
        let n = i as f32;
        // Every puff takes a new line each time it leaves the nozzle.
        let life = t * 2.6 + n / 60.;
        let u = life.fract();
        let n = n + 61. * (life.floor() % 23.);
        let far = 1.1 + (full.len() - 1.1).max(0.) * u;
        let wide = 2. * rand(n) - 1.;
        // Tongues stretch along the stream, and roll up where it slows down.
        let at = |far: f32| {
            let u = ((far - 1.1) / (full.len() - 1.1).max(0.1)).clamp(0., 1.);
            let q = b.p + f * far + side * (wide * (0.03 + 1.3 * u));
            let h = b.start_h + 1.15 + 0.4 * u * u + 0.6 * u * (rand(n + 0.5) - 0.5);
            pt(q, h)
        };
        let r = 0.1 + 0.55 * u * (0.7 + 0.6 * rand(n + 0.3));
        let long = r * (1.2 - 0.3 * u) + 0.45 * (1. - u);
        streak(
            puffs,
            at((far - long).max(1.05)),
            at(far + long),
            r,
            fade * (1.02 - 0.72 * u),
            FIERY,
        );
        // Drops of burning fuel fly ahead.
        if i % 5 == 0 {
            let q = at(far + 0.9 * u);
            let p = at(far + 0.9 * u + 0.25);
            streak(puffs, q, p, 0.03, 0.8 * fade * (1. - u), SPARK);
        }
    }
    for i in 0..5 {
        let u = (t * 0.62 + i as f32 / 5.).fract();
        let q = b.end + side * (0.55 * (i as f32 * 2.4).cos()) + V(0.64, 0.28) * (u * u);
        smoke(
            puffs,
            q,
            b.start_h + 1.25 + u,
            0.46 + u * 0.55,
            fade * 0.24 * (1. - u) * (u * 6.).min(1.),
            u,
        );
    }
    particle(
        puffs,
        b.p + f * 1.2,
        b.start_h + 1.15,
        0.4,
        0.08 * fade,
        SPARK,
    );
}
/// Blue smoke and sparks from a two-stroke that needs service.
fn exhaust(puffs: &mut Mesh, b: &Shot, t: f32) {
    let f = (b.end - b.p).unit();
    let side = V(-f.1, f.0);
    for i in 0..3 {
        let u = (t * 2.1 + i as f32 / 3.).fract();
        let q = b.p + side * (0.3 + 0.3 * u) - f * (0.2 * u);
        puff(
            puffs,
            q,
            b.start_h + 1.3 + 0.7 * u,
            0.1 + 0.2 * u,
            0.4 * (1. - u),
        );
    }
    for i in 0..4 {
        let u = (t * 5.3 + i as f32 * 0.27).fract();
        let q = b.p + f * (1.1 + (i as f32 * 0.37).fract()) + side * (0.4 * u);
        particle(puffs, q, b.start_h + 1.1 - 0.7 * u, 0.06, 1. - u, SPARK);
    }
}
/// Flames that cling to someone who was hit by a flamethrower.
pub(super) fn burning(puffs: &mut Mesh, p: &Player, t: f32) {
    let tall = p.role.figure().tall * if p.down > 0 { 0.4 } else { 0.8 };
    let wide = 0.3 * p.role.figure().bulk.max(1.);
    let left = (p.burn as f32 / 20.).min(1.);
    for i in 0..14 {
        let n = i as f32 + p.id as f32;
        let u = (t * 1.7 + n * 0.618).fract();
        let q = p.p + V(wide * (1. - 0.5 * u), 0.).rot(n * 2.4);
        let size = wide * (1.05 - 0.6 * u);
        particle(
            puffs,
            q,
            p.height + 0.2 + tall * u,
            size,
            left * (1. - u),
            FIERY,
        );
    }
}
/// Embers rise and ash falls everywhere. Each speck belongs to a place in the world, so
/// that they stay behind when the camera moves on.
pub(super) fn motes(puffs: &mut Mesh, cam: V, span: V, t: f32, leafy: bool) {
    const FIELD: f32 = 44.;
    const COUNT: usize = 170;
    let wrap = |x: f32, c: f32| c + (x - c + FIELD / 2.).rem_euclid(FIELD) - FIELD / 2.;
    for i in 0..COUNT {
        let n = i as f32;
        let pace = 0.5 + (n * 0.713).fract();
        // Half of it is dust, which only shows in the light.
        let dust = i % 2 == 0;
        let leaf = leafy && i % 6 == 1;
        let ember = !leaf && (dust || i % 3 != 0);
        let life = (t * 0.11 * pace + n * 0.618).fract();
        let sway = V((t * pace + n).sin(), (t * 0.8 * pace + n * 2.).cos()) * 0.5;
        let drift = V(t * 0.5 * pace, t * -0.3);
        let q = V((n * 17.31) % FIELD, (n * 29.77) % FIELD) + drift + sway;
        let q = V(wrap(q.0, cam.0), wrap(q.1, cam.1));
        let y = if ember { life } else { 1. - life } * 6.;
        let at = screen(q - cam, y);
        if at.0.abs() > span.0 * 0.5 || at.1.abs() > span.1 * 0.5 {
            continue;
        }
        let show = (life * 8.).min((1. - life) * 3.).min(1.);
        if dust {
            particle(puffs, q, y, 0.05 + 0.04 * pace, show * 0.9, DUST);
        } else if leaf {
            // Its strength also tells one leaf from the next.
            let own = 0.6 + 0.39 * (n * 0.618).fract();
            particle(puffs, q, y, 0.14 * show, own, LEAFY);
        } else if ember {
            let flicker = 0.6 + 0.4 * (t * 9. * pace + n * 5.).sin();
            particle(puffs, q, y, 0.055, 0.5 * show * flicker, SPARK);
        } else {
            puff(puffs, q, y, 0.05, 0.5 * show);
        }
    }
}
/// Blood that pumps from a severed limb or neck.
pub(super) fn gore(puffs: &mut Mesh, p: &Player, cut: usize, sub_tick: f32) {
    let age = (RESPAWN as f32 - p.dead as f32 + sub_tick) / HZ as f32;
    let from = p.height + [1.45, 0.85, 1.3, 0.45][cut];
    if p.hit_weapon == BRAIN && (0.0..0.58).contains(&age) {
        for i in 0..9 {
            let n = i as f32;
            let dir = V(1., 0.).rot(n * 2.4);
            let q = p.p + dir * (age * (1.5 + 0.8 * n.sin()));
            let y = from + age * (3.6 + 1.5 * n.cos() - 9. * age);
            particle(puffs, q, y, 0.13 + 0.06 * n.cos(), 1. - age, BLOODY);
        }
    }
    for i in 0..44 {
        let n = i as f32;
        let life = (age * 1.8 + n * 0.618).fract() * 0.7;
        if age > 1.5 || age < life {
            continue;
        }
        let a = (n * 7.3).sin() * if cut == 0 { 3.1 } else { 1.1 };
        let v = p.fall.rot(a) * (0.7 + 0.9 * (n * 3.7).sin().abs());
        let up = if cut == 0 { 4.2 } else { 2.4 };
        let y = from + up * life - 6.5 * life * life;
        if y > p.height + 0.04 {
            particle(
                puffs,
                p.p + v * life * 1.6,
                y,
                0.05 + 0.07 * life,
                0.95 - life,
                BLOODY,
            );
        }
    }
}
/// Gold glints that rise around a star or whoever took one.
pub(super) fn sparkle(puffs: &mut Mesh, p: V, floor: f32, wide: f32, tall: f32, t: f32) {
    for i in 0..9 {
        let n = i as f32;
        let u = (t * 0.7 + n * 0.382).fract();
        let around = V(wide * (1. - 0.4 * u), 0.).rot(n * 2.4 + t * 1.6);
        let fade = (u * std::f32::consts::PI).sin();
        particle(puffs, p + around, floor + u * tall, 0.1, 0.6 * fade, SPARK);
    }
}
/// How long a hit on a weakness and one from behind stay visible, in seconds.
const CRIT: f32 = 0.5;
const STAB: f32 = 0.3;
/// The boss felt that: two rings and a burst of sparks as tall as the boss.
pub(super) fn crit(m: &mut Mesh, puffs: &mut Mesh, p: &Player, age: f32) {
    let u = age / CRIT;
    if p.weak == 0 || !(0. ..1.).contains(&u) {
        return;
    }
    let f = p.role.figure();
    let (r, mid) = (f.bulk.max(1.2), p.height + f.hover + f.tall * 0.55);
    let out = 1. - (1. - u) * (1. - u);
    m.glow(|m| {
        let thin = 0.42 * (1. - u);
        m.ring(
            p.p,
            p.height + 0.15,
            r * (0.7 + 2.2 * out),
            thin,
            0xffe14a,
            32,
        );
        m.ring(p.p, mid, r * (0.6 + 1.5 * out), thin * 0.6, 0xff3df2, 28);
    });
    particle(puffs, p.p, mid, 0.9 * r * (1. - u), 0.4 * (1. - u), SPARK);
    for i in 0..22 {
        let n = i as f32;
        let way = V(r * 0.5 + out * (1.6 + (n * 0.618).fract() * 2.6), 0.).rot(n * 2.4);
        let rise = out * (3.2 * (n * 0.37).fract() - 0.6) - u * u * 1.4;
        particle(
            puffs,
            p.p + way,
            mid + rise,
            0.42 * (1. - u),
            1.5 * (1. - u),
            SPARK,
        );
    }
}
/// A cross cut into the back.
pub(super) fn stab(m: &mut Mesh, puffs: &mut Mesh, p: &Player, age: f32) {
    let u = age / STAB;
    if p.back == 0 || !(0. ..1.).contains(&u) {
        return;
    }
    let f = p.role.figure();
    let (at, side) = (p.p - p.dir * (0.5 * f.bulk), V(-p.dir.1, p.dir.0));
    let mid = p.height + f.hover + f.tall * 0.6;
    let long = f.bulk * (0.5 + 0.9 * u.min(0.4));
    m.glow(|m| {
        for s in [-1., 1.] {
            let cut = side.rot(s * 0.6) * long;
            m.line(at - cut, at + cut, mid, 0.15 * (1. - u), 0xff2f45);
        }
    });
    for i in 0..6 {
        let way = p.dir * (-u * 1.6) + side * ((i as f32 - 2.5) * 0.35 * (0.4 + u));
        particle(
            puffs,
            at + way,
            mid + 0.3 * u,
            0.22 * (1. - u),
            1.1 * (1. - u),
            SPARK,
        );
    }
}
/// Smoke from a chimney that never goes out.
pub(super) fn chimney(puffs: &mut Mesh, q: V, top: f32, t: f32) {
    const PUFFS: usize = 18;
    for i in 0..PUFFS {
        let n = i as f32;
        let u = (t * 0.17 + n / PUFFS as f32).fract();
        let sway = V(
            (t * 0.7 + n).sin() * 0.25 - 1.5 * u,
            (t * 0.5 + n * 2.).cos() * 0.2,
        ) * u;
        let show = (u * 9.).min(1.) * (1. - u);
        particle(
            puffs,
            q + sway,
            top + 5.5 * u,
            0.3 + 1.25 * u,
            1.9 * show,
            0.,
        );
    }
}
fn gunfire(m: &mut Mesh, puffs: &mut Mesh, b: &Shot) {
    let full = b.end - b.p;
    let f = full.unit();
    let muzzle = b.p + f * full.len().min(1.55);
    let fade = b.time as f32 / 3.;
    let (h0, h1) = (1.15 + b.start_h, 1. + b.end_h);
    let side = V(-f.1, f.0) * (0.024 * (0.4 + fade));
    // The streak runs ahead and leaves the muzzle behind as it dies.
    let tail = (1. - fade) * 0.75;
    let at = |u: f32| (muzzle + (b.end - muzzle) * u, h0 + (h1 - h0) * u);
    let ((a, ha), (z, hz)) = (at(tail), at(1.));
    m.glow(|m| {
        m.quad(
            [
                pt(a + side * 0.3, ha),
                pt(z + side, hz),
                pt(z - side, hz),
                pt(a - side * 0.3, ha),
            ],
            0xffd27a,
            1.3,
        )
    });
    if b.time >= 2 {
        // A star of burning gas: one long tongue ahead, short ones aside, never twice alike.
        let size = if b.kind == 3 { 1.5 } else { 0.95 };
        let odd = (b.end.0 * 7.3 + b.end.1 * 3.1 + b.time as f32).sin();
        let from = pt(muzzle - f * 0.12, h0);
        for (a, long, wide) in [
            (0.1 * odd, 1., 0.2),
            (0.55 + 0.2 * odd, 0.52, 0.13),
            (-0.55 + 0.2 * odd, 0.52, 0.13),
            (1.35, 0.3, 0.09),
            (-1.35, 0.3, 0.09),
        ] {
            let to = muzzle + f.rot(a) * (size * long);
            let to = pt(to, h0 + 0.12 * size * (a * 3. + odd).sin());
            streak(puffs, from, to, size * wide, 1.15 * fade, FIERY);
        }
        streak(
            puffs,
            from,
            pt(muzzle + f * size * 0.8, h0),
            size * 0.1,
            fade,
            SPARK,
        );
        particle(
            puffs,
            muzzle + f * 0.15,
            h0,
            size * 0.7,
            0.045 * fade,
            SPARK,
        );
    }
    // Chips fly back from whatever was hit.
    for i in 0..5 {
        let v = V(-1., 0.).rot(i as f32 * 0.7 - 1.4 + b.end.0);
        let d = f * v.0 + V(-f.1, f.0) * v.1;
        let far = (1.3 - fade) * (0.3 + 0.12 * i as f32);
        let rise = |far: f32| pt(b.end + d * far, h1 + far * (0.8 - 0.15 * i as f32));
        streak(puffs, rise(far * 0.55), rise(far), 0.035, 1.3 * fade, SPARK);
    }
    particle(puffs, b.end, h1, 0.24, 0.16 * fade, SPARK);
}
fn raid(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, sub_tick: f32, k: u32) {
    let r = radius(b.kind);
    let left = (b.time as f32 - sub_tick).max(0.);
    let ratio = left / RAID_TICKS as f32;
    m.ring(b.end, b.end_h + 0.09, r, 0.14, 0xff3021, 64);
    m.ring(b.end, b.end_h + 0.11, r * ratio, 0.18, k, 56);
    let h = b.end_h + raid_height(left);
    for j in -2i32..=2 {
        let q = b.end + V(0.8, 0.6) * (j as f32 * 1.85);
        m.ring(q, b.end_h + 0.13, 0.46 + ratio * 0.6, 0.105, 0xff5423, 20);
        m.model(
            Model::ROCKET,
            Pose::stand(q, h + 1., V(0.8, 0.6))
                .pitch(std::f32::consts::FRAC_PI_2)
                .grow(1.7),
            Look::of(0x66733f),
        );
        for i in 0..4 {
            let u = i as f32 / 4.;
            particle(
                puffs,
                q,
                h + 2. + u * 2.,
                0.34 - 0.2 * u,
                0.9 - u * 0.8,
                FIERY,
            );
        }
    }
}
fn explosion(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, sub_tick: f32) {
    let u = ((14. - b.time as f32 + sub_tick) / 14.).clamp(0., 1.);
    let big = b.p.0 >= RAID_RADIUS;
    let reach = b.p.0;
    let ease = 1. - (1. - u).powi(3);
    // Pressure ring, thin and fast.
    let wave = (u * 1.9).min(1.);
    if wave < 1. {
        m.ring(
            b.end,
            b.end_h + 0.22,
            reach * wave.sqrt(),
            0.3 * (1. - wave),
            0xffc070,
            64,
        );
    }
    let (n, size) = if big { (64, 2.9) } else { (26, 1.7) };
    for i in 0..n {
        let a = i as f32 * 2.399 + b.end.0;
        let f = ((i as f32 + 0.5) / n as f32).sqrt();
        let q = b.end + V(reach * 0.52 * f * ease, 0.).rot(a);
        let up = (1. - f) * size * 1.5 * ease + 0.45 + u * 1.3;
        let r = size * (0.45 + 0.55 * ease) * (1. - 0.35 * f) * (0.85 + 0.2 * (a * 3.).sin());
        // The outside burns out first.
        let heat = (1.15 - u * (1. + 0.5 * f)).clamp(0., 1.);
        particle(puffs, q, b.end_h + up, r, heat, FIERY);
    }
    if u < 0.4 {
        particle(
            puffs,
            b.end,
            b.end_h + 1.2,
            reach * 0.75,
            0.7 * (1. - u / 0.4),
            SPARK,
        );
    }
    // Burning fragments tear out of the fireball at first.
    if u < 0.55 {
        for i in 0..14 {
            let a = i as f32 * 2.399 + b.end.1;
            let k = ((i * 7919) % 97) as f32 / 97.;
            let d = V(1., 0.).rot(a);
            let far = reach * (0.35 + 0.75 * k) * ease;
            let up = (0.5 + 1.5 * k) * ease * size * 0.8;
            streak(
                puffs,
                pt(b.end + d * (far * 0.4), b.end_h + 0.5 + up * 0.4),
                pt(b.end + d * far, b.end_h + 0.5 + up),
                0.12 * size,
                1.2 * (1. - u / 0.55),
                FIERY,
            );
        }
    }
    // Dust rolls out along the ground.
    for i in 0..20 {
        let a = i as f32 * std::f32::consts::TAU / 20. + b.end.0;
        let far = reach * (0.3 + 0.75 * ease) * (0.92 + 0.1 * (a * 5.).sin());
        let r = size * (0.22 + 0.3 * ease);
        smoke(
            puffs,
            b.end + V(far, 0.).rot(a),
            b.end_h + 0.25 + 0.3 * u,
            r,
            0.5 * (1. - u) * (u * 8.).min(1.),
            u,
        );
    }
    // Embers fly on simple arcs. Debris tumbles with them.
    let seconds = u * 14. / HZ as f32;
    for i in 0..if big { 70 } else { 32 } {
        let a = i as f32 * 2.399 + b.end.1;
        let k = ((i * 7919) % 97) as f32 / 97.;
        let speed = reach * (1.1 + 1.6 * k);
        let fly = |s: f32| {
            let s = s.max(0.);
            let y = b.end_h + 0.5 + (6. + 9. * (1. - k)) * s - 16. * s * s;
            pt(b.end + V(speed * s, 0.).rot(a), y)
        };
        let head = fly(seconds);
        let (q, y) = (V(head[0], head[2]), head[1]);
        if y > b.end_h {
            let trail = fly(seconds - 0.05);
            streak(
                puffs,
                trail,
                head,
                0.05 + 0.03 * k,
                1.5 * (1. - u * 0.8),
                SPARK,
            );
            if i % 4 == 0 {
                let s = 0.1 + 0.12 * k;
                m.oriented(
                    pt(q, y),
                    [s * 1.4, s, s],
                    0x2c2622,
                    V(1., 0.).rot(a + u * 14.),
                );
            }
        }
    }
}

#[test]
fn brain_burst_starts_as_the_head_leaves() {
    let mut p = Player {
        dead: RESPAWN,
        hit_weapon: BRAIN,
        fall: V(1., 0.),
        ..Default::default()
    };
    let mut m = Mesh::default();
    gore(&mut m, &p, 0, 0.5);
    let burst = m.0.len();
    m.clear();
    p.hit_weapon = SAW;
    gore(&mut m, &p, 0, 0.5);
    assert_eq!(burst, m.0.len() + 9 * 6 * 6);
}

#[test]
fn column_thins_and_expires() {
    let mut m = Mesh::default();
    let mut peak = 0.;
    for age in [-1., 0., 0.1, 2., 5.5, 6., 7.] {
        m.clear();
        column(&mut m, &Shot::default(), age, u32::MAX);
        assert!(m.0.len() <= 14 * 36 && m.0.iter().all(|x| x.is_finite()));
        assert_eq!(m.0.is_empty(), !(0.1..COLUMN).contains(&age));
        if age == 2. {
            assert_eq!(m.0.len(), 14 * 36);
            peak = -m.0[5];
        }
        if age == 5.5 {
            assert!(-m.0[5] < peak * 0.1);
        }
    }
}
