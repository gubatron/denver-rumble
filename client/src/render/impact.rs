use super::*;

// Derive the pattern from the hit, so late spectators get the same marks.
fn noise(b: &Stain, n: u32) -> f32 {
    let mut x = b.tick.wrapping_mul(2654435761)
        ^ b.victim.wrapping_mul(2246822519)
        ^ n.wrapping_mul(3266489917);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    (x >> 8) as f32 / 16777216.
}
fn patch(m: &mut Mesh, b: &Stain, walls: &[Cover], p: V, axis: V, width: f32, n: usize) {
    let h = surface(walls, p);
    let side = V(-axis.1, axis.0).unit() * width;
    let edge = |i: usize| {
        let j = i % n;
        let angle = j as f32 * std::f32::consts::TAU / n as f32;
        p + (axis * angle.cos() + side * angle.sin()) * (0.72 + 0.42 * noise(b, j as u32 + 31))
    };
    let tint = 0.72 + 0.28 * noise(b, n as u32);
    for i in 0..n {
        for q in [p, edge(i), edge(i + 1)] {
            // Negative red marks a decal. Green carries the round tick at impact.
            m.0.extend([q.0, h + 0.048, q.1, -1., b.tick as f32, tint]);
        }
    }
}
pub(super) fn paint(m: &mut Mesh, b: &Stain, age: f32, walls: &[Cover]) {
    if b.print > 0 {
        // Split heel, sole and toe sections aligned with travel, independent of aim.
        let side = V(-b.dir.1, b.dir.0);
        let strength = 0.42 + b.print as f32 * 0.068;
        for (offset, len, width) in [
            (-0.1, 0.09, 0.115),
            (0.037, 0.115, 0.14),
            (0.127, 0.045, 0.115),
        ] {
            for (x, z) in [
                (-1., -1.),
                (1., -1.),
                (1., 1.),
                (-1., -1.),
                (1., 1.),
                (-1., 1.),
            ] {
                let q = b.p + b.dir * (offset + x * len * 0.5) + side * (z * width * 0.5);
                m.0.extend([q.0, b.height + 0.053, q.1, -strength, b.tick as f32, 0.96]);
            }
        }
        return;
    }
    let blast = b.point_blank || explosive(b.weapon);
    let axis = if b.dir.len() > 0.01 { b.dir } else { V(1., 0.) };
    let (size, count) = if blast {
        (1.15, 24)
    } else if matches!(b.weapon, 3 | SAW) || signature(b.weapon).is_some() {
        (0.94, 16)
    } else {
        (0.68, 10)
    };
    let grow = (age * 1.45).min(1.).sqrt() * size;
    let center = b.p + axis * if blast { 0.25 } else { 0.67 };
    patch(
        m,
        b,
        walls,
        center,
        axis * grow * (0.95 + noise(b, 42) * 0.52),
        grow * (0.47 + noise(b, 19) * 0.45),
        17,
    );
    for j in 0..count {
        let seed = 4 * j + 55;
        let angle = (noise(b, seed) - 0.5)
            * match b.weapon {
                3 => 1.85,
                4..=6 | ROCKET | BRAIN | AFUERA => std::f32::consts::TAU,
                KETTLEBELL | LOBSTER => 2.6,
                FACT => 0.72,
                _ => 1.12,
            };
        let d = axis.rot(angle);
        let distance = 0.52 + noise(b, seed + 1) * size * 2.3;
        if age * 14. < distance {
            continue;
        }
        let radius = 0.045 + noise(b, seed + 2) * 0.14;
        let q = center + d * distance;
        patch(
            m,
            b,
            walls,
            q,
            d * radius * (1.1 + noise(b, seed + 3)),
            radius * 0.63,
            5,
        );
    }
}

// Four independent arcs. Project a falling droplet from each moving limb
// and keep its landing mark in the same persistent mesh as the initial hit.
pub(super) fn scatter(m: &mut Mesh, b: &Stain, age: f32, walls: &[Cover]) {
    let resting = age >= 2.;
    let axis = if b.dir.len() > 0.01 { b.dir } else { V(1., 0.) };
    if !resting {
        let h = b.height + 0.28 + (2.9 * age - 7. * age * age).max(0.);
        m.oriented(pt(b.p, h), [0.75, 0.43, 0.52], tone(b.team), axis);
        m.oriented(pt(b.p + axis * 0.45, h), [0.35, 0.37, 0.39], DARK, axis);
    }
    for i in 0..4 {
        let seed = 200 + i * 10;
        let dir = if b.point_blank {
            axis.rot((i as f32 - 1.5) * 0.48 + noise(b, seed) * 0.24 - 0.12)
        } else {
            axis.rot(i as f32 * std::f32::consts::FRAC_PI_2 + noise(b, seed) * 0.74 - 0.37)
        };
        let speed = 3.6 + noise(b, seed + 1) * 2.8;
        let up = 3.4 + noise(b, seed + 2) * 2.;
        let origin = b.height + if i % 2 == 0 { 1.18 } else { 0.56 };
        let mut travel = (up + (up * up + 18. * origin).sqrt()) / 9.;
        // Clip the flight to the first solid surface along its arc.
        for j in 1..=32 {
            let t = travel * j as f32 / 32.;
            if origin + up * t - 9. * t * t <= surface(walls, b.p + dir * (speed * t)) {
                travel = t;
                break;
            }
        }
        let t = age.min(travel);
        let q = b.p + dir * (speed * t);
        let h = surface(walls, q).max(origin + up * t - 9. * t * t);
        if !resting {
            let start = m.0.len();
            let arm = i % 2 == 0;
            m.oriented(
                pt(q, 0.),
                [if arm { 0.55 } else { 0.68 }, 0.21, 0.23],
                if arm { tone(b.team) } else { 0x28394b },
                dir,
            );
            m.oriented(pt(q + dir * 0.27, 0.), [0.19, 0.26, 0.24], DARK, dir);
            let (sin, cos) = (t * std::f32::consts::PI * 4. / travel).sin_cos();
            for v in m.0[start..].chunks_exact_mut(6) {
                let along = (V(v[0], v[2]) - q).dot(dir);
                let shift = along * (cos - 1.) - v[1] * sin;
                v[0] += dir.0 * shift;
                v[2] += dir.1 * shift;
                v[1] = h + 0.22 + v[1] * cos + along * sin;
            }
        }
        for j in 1..=6 {
            let release = travel * j as f32 / 6.;
            if release > age {
                break;
            }
            let at = b.p + dir * (speed * release);
            let floor = surface(walls, at);
            let y = origin + up * release - 9. * release * release - 12. * (age - release).powi(2);
            let r = 0.048 + noise(b, seed + j + 2) * 0.07;
            if y > floor + 0.04 && !resting {
                m.bx(pt(at, y), [r, r * 1.7, r], 0xe42632);
            } else {
                patch(
                    m,
                    b,
                    walls,
                    at,
                    dir * r * if j == 6 { 2.3 } else { 1.4 },
                    r,
                    5,
                );
            }
        }
    }
}
#[test]
fn consistent_drops_after_respawn() {
    let mut b = Stain {
        print: 0,
        p: V(0., 0.),
        dir: V(1., 0.),
        height: 0.,
        victim: 8,
        team: 0,
        tick: 302,
        weapon: 5,
        point_blank: false,
    };
    let mut m = Mesh::default();
    scatter(&mut m, &b, 2., &[]);
    assert_eq!(m.0.len(), 4 * 6 * 5 * 3 * 6);
    let mut later = Mesh::default();
    scatter(&mut later, &b, 120., &[]);
    assert_eq!(m.0, later.0);
    b.dir = V(0., 1.);
    let mut rotated = Mesh::default();
    scatter(&mut rotated, &b, 2., &[]);
    assert_ne!(m.0, rotated.0);
}
