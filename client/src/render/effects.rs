use super::*;

/// Draws one shot: solid parts into `m`, fire and sparks into `puffs`.
pub(super) fn shot(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, sub_tick: f32, t: f32) {
    let k = TEAM[b.team];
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
            for i in 0..6 {
                let u = i as f32 / 6.;
                let wave = (t * 60. + i as f32 * 2.).sin() * 0.05;
                particle(
                    puffs,
                    q - f * (0.5 + u * 1.15) + V(-f.1, f.0) * wave,
                    h,
                    0.24 - 0.1 * u,
                    1. - u,
                    FIERY,
                );
            }
            particle(puffs, q - f * 0.5, h, 0.7, 0.7, SPARK);
        }
        5 => {
            let r = radius(b.kind);
            let u = b.time as f32 / 42.;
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
        SHOCKWAVE => {
            // Sound you can see. Jump over the bright front edge.
            let r = shockwave((b.time as f32 - sub_tick).max(0.));
            for (back, wide, color) in [
                (0., 0.34, 0xff2f8a),
                (0.7, 0.16, 0xffb04a),
                (1.4, 0.08, 0xff2f8a),
            ] {
                if r > back + 0.2 {
                    m.ring(b.end, 0.5 - back * 0.25, r - back, wide, color, 96);
                }
            }
        }
        RECORD => {
            let r = radius(b.kind);
            let u = ((b.time as f32 - sub_tick) / RECORD_TICKS as f32).clamp(0., 1.);
            m.ring(b.end, b.end_h + 0.09, r, 0.1, 0xff3021, 48);
            m.ring(b.end, b.end_h + 0.1, r * u, 0.08, 0xffcf30, 40);
            let q = b.end + (b.p - b.end) * u;
            let h = 0.3 + (b.start_h + 2.) * u + b.end_h * (1. - u) + 12. * u * (1. - u);
            m.drum(q, h, 0.07, 0.75, 0x0d0d12, 28);
            m.drum(q, h + 0.07, 0.015, 0.27, 0xd01028, 18);
            m.line(q, q + V(0.7, 0.).rot(t * 20.), h + 0.09, 0.05, 0xf3ead2);
        }
        _ => explosion(m, puffs, b, sub_tick),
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
        let size = if b.kind == 3 { 0.5 } else { 0.32 };
        for i in 0..3 {
            let d = i as f32 * size * 0.55;
            particle(
                puffs,
                muzzle + f * d,
                h0,
                size * (0.8 - 0.2 * i as f32),
                fade,
                FIERY,
            );
        }
        particle(puffs, muzzle + f * 0.2, h0, size * 2.4, 0.55 * fade, SPARK);
    }
    // Chips fly back from whatever was hit.
    for i in 0..5 {
        let v = V(-1., 0.).rot(i as f32 * 0.7 - 1.4 + b.end.0);
        let d = f * v.0 + V(-f.1, f.0) * v.1;
        let far = (1.3 - fade) * (0.3 + 0.12 * i as f32);
        particle(
            puffs,
            b.end + d * far,
            h1 + far * (0.8 - 0.3 * i as f32 * 0.5),
            0.07,
            1.1 * fade,
            SPARK,
        );
    }
    particle(puffs, b.end, h1, 0.34, 0.8 * fade, SPARK);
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
            reach * 0.85,
            1.1 * (1. - u / 0.4),
            SPARK,
        );
    }
    // Embers fly on simple arcs. Debris tumbles with them.
    let seconds = u * 14. / HZ as f32;
    for i in 0..if big { 70 } else { 32 } {
        let a = i as f32 * 2.399 + b.end.1;
        let k = ((i * 7919) % 97) as f32 / 97.;
        let speed = reach * (1.1 + 1.6 * k);
        let q = b.end + V(speed * seconds, 0.).rot(a);
        let y = b.end_h + 0.5 + (6. + 9. * (1. - k)) * seconds - 16. * seconds * seconds;
        if y > b.end_h {
            particle(puffs, q, y, 0.10 + 0.06 * k, 1.3 * (1. - u * 0.8), SPARK);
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
