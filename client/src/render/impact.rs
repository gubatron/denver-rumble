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
    let blast = b.weapon >= 4;
    let axis = if b.dir.len() > 0.01 { b.dir } else { V(1., 0.) };
    let size = if blast {
        1.15
    } else if b.weapon == 3 {
        0.94
    } else {
        0.68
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
    let count = if blast {
        24
    } else if b.weapon == 3 {
        16
    } else {
        10
    };
    for j in 0..count {
        let seed = 4 * j + 55;
        let angle = (noise(b, seed) - 0.5)
            * match b.weapon {
                3 => 1.85,
                4..=6 => 6.28,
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
