//! A single moving prop per attacker, including the whole close-range fan.
use super::*;
use arsenal::{BURST, FAN, Issue, Issue::*, SPLAT};
use comrade::slab;
use std::f32::consts::TAU;

const RED: u32 = 0xda1930;
const INK: u32 = 0x31162a;
const PAPER: u32 = 0xffedbd;
const COFFEE: u32 = 0xb04b25;
const HOT: u32 = 0xff551b;
const RIGHT: V = V(0.8, 0.6);

/// Eight-sided cups, barrels and megaphone bells. Axis is local up.
fn cone(m: &mut Mesh, p: &Pose, base: f32, top: f32, a: f32, b: f32, c: u32) {
    for j in 0..8 {
        let v = |i: i32, r: f32, h| {
            let (s, t) = (i as f32 * TAU / 8.).sin_cos();
            p.point([s * r, t * r, h])
        };
        m.quad(
            [
                v(j, a, base),
                v(j + 1, a, base),
                v(j + 1, b, top),
                v(j, b, top),
            ],
            c,
            if j % 2 == 0 { 1. } else { 0.89 },
        );
        m.tri(v(j, b, top), v(j + 1, b, top), v(j, 0., top), c, 1.);
    }
}
fn cup(m: &mut Mesh, p: &Pose) {
    cone(m, p, -0.37, 0.29, 0.2, 0.29, PAPER);
    cone(m, p, -0.19, 0.13, 0.24, 0.28, RED);
    cone(m, p, 0.29, 0.39, 0.34, 0.31, INK);
    slab(m, p, [0.18, 0., 0.41], [0.13, 0.18, 0.06], COFFEE);
    for s in [-1., 1.] {
        slab(m, p, [0., s * 0.26, 0.], [0.135, 0.04, 0.145], PAPER);
    }
}
fn board(m: &mut Mesh, p: &Pose) {
    slab(m, p, [0.; 3], [1., 0.72, 0.11], COFFEE);
    slab(m, p, [0., 0., 0.061], [0.9, 0.62, 0.024], PAPER);
    slab(m, p, [0.44, 0., 0.09], [0.18, 0.34, 0.1], INK);
    for x in [-0.26, -0.1, 0.06, 0.22] {
        slab(m, p, [x, 0.04, 0.08], [0.045, 0.34, 0.02], INK);
        slab(m, p, [x, -0.2, 0.08], [0.09, 0.09, 0.02], RED);
    }
}
fn coin(m: &mut Mesh, p: &Pose) {
    let f = p.roll(1.5707964);
    cone(m, &f, -0.08, 0.08, 0.39, 0.39, GOLD);
    cone(m, &f, 0.08, 0.094, 0.31, 0.31, COFFEE);
    slab(m, p, [0., -0.11, 0.], [0.095, 0.04, 0.45], GOLD);
    slab(m, p, [0., -0.11, -0.2], [0.31, 0.04, 0.08], GOLD);
}
fn saucer(m: &mut Mesh, p: &Pose) {
    cone(m, p, -0.14, 0., 0.25, 0.59, INK);
    cone(m, p, 0., 0.12, 0.59, 0.28, 0xbd477e);
    cone(m, p, 0.12, 0.31, 0.28, 0.14, HOT);
    for i in 0..6 {
        slab(
            m,
            &p.yaw(i as f32 * TAU / 6.),
            [0.46, 0., 0.065],
            [0.1; 3],
            PAPER,
        );
    }
}
fn stamp(m: &mut Mesh, p: &Pose) {
    slab(m, p, [0., 0., -0.23], [0.89, 0.6, 0.31], 0x736277);
    slab(m, p, [0., 0., -0.39], [0.84, 0.58, 0.08], RED);
    cone(m, p, -0.1, 0.28, 0.22, 0.14, INK);
    slab(m, p, [0., 0., 0.34], [0.51, 0.34, 0.23], 0xb79b81);
}
pub(super) fn held(m: &mut Mesh, p: &Pose, w: Issue) {
    let center = p.of(Pose::at(0.35, 0., 0.06));
    let tube = p.pitch(1.5707964);
    match w {
        Latte => cup(m, &center.grow(1.24)),
        Shirt => {
            cone(m, &tube, -0.18, 0.74, 0.15, 0.245, RED);
            cone(m, &tube, 0.7, 0.86, 0.3, 0.3, GOLD);
            cone(m, &tube, 0.86, 0.94, 0.24, 0.22, INK);
            slab(m, p, [0.94, 0., 0.], [0.17, 0.32, 0.25], RED);
            slab(m, p, [0.24, 0., 0.25], [0.4, 0.22, 0.16], PAPER);
        }
        Chant => {
            cone(m, &tube, -0.06, 0.27, 0.13, 0.15, RED);
            cone(m, &tube, 0.27, 0.86, 0.15, 0.46, PAPER);
            cone(m, &tube, 0.84, 0.93, 0.48, 0.48, RED);
            cone(m, &tube, 0.93, 0.94, 0.4, 0.4, INK);
            cone(m, &tube, 0.94, 1.04, 0.13, 0.085, PAPER);
        }
        Petition => board(m, &center.pitch(-0.37)),
        Gold => {
            // Bart carries a stolen tip jar, including the tip.
            cone(m, &center, -0.35, 0.21, 0.28, 0.35, COFFEE);
            cone(m, &center, 0.21, 0.32, 0.39, 0.37, INK);
            coin(m, &center.of(Pose::at(0., 0., 0.42)).grow(0.72));
            for side in [-1., 1.] {
                let label = center.yaw(if side < 0. { 0. } else { 3.1415927 });
                stages::slogan(m, "TIP", 0.033, PAPER, |x, z| label.point([x, -0.35, z]));
            }
        }
        Staple => {
            slab(m, &center, [0., 0., -0.1], [1.05, 0.37, 0.13], INK);
            slab(m, &center, [-0.38, 0., 0.], [0.23, 0.31, 0.26], INK);
            slab(
                m,
                &center.pitch(-0.23),
                [0., 0., 0.2],
                [1.15, 0.35, 0.23],
                RED,
            );
            slab(
                m,
                &center.pitch(-0.23),
                [0.1, 0., 0.06],
                [0.89, 0.25, 0.09],
                PAPER,
            );
        }
        Saucer => saucer(m, &center),
        Stamp => stamp(m, &center),
        Bread => {
            // A two-slot field toaster with an evidence stripe.
            slab(m, &center, [0.; 3], [0.77, 0.56, 0.51], INK);
            for s in [-1., 1.] {
                slab(m, &center, [0., 0.15 * s, 0.31], [0.49, 0.1, 0.21], GOLD);
                slab(m, &center, [0., 0.29 * s, 0.], [0.7, 0.04, 0.11], RED);
            }
            slab(m, &center, [0.4, 0., 0.], [0.09, 0.42, 0.32], HOT);
        }
    }
}
fn color(w: Issue) -> u32 {
    match w {
        Latte => COFFEE,
        Shirt => RED,
        Chant => HOT,
        Petition => PAPER,
        Gold => GOLD,
        Staple => 0xffc4af,
        Saucer => 0xef3174,
        Stamp => RED,
        Bread => GOLD,
    }
}
pub(super) fn flight(m: &mut Mesh, b: &Shot, w: Issue, sub: f32) {
    let left = (b.time as f32 - sub).max(0.);
    let d = (b.end - b.p).unit();
    let side = V(-d.1, d.0);
    if b.style == SPLAT {
        let u = 1. - left / BURST as f32;
        let p = Pose::stand(b.end, b.end_h, d);
        if w == Latte {
            m.drum(b.end, b.end_h + 0.03, 0.035, 1.12, COFFEE, 12);
        }
        m.ring(b.end, b.end_h + 0.08, 0.4 + u, 0.08, HOT, 12);
        for j in 0..7 {
            let r = p
                .yaw(j as f32 * TAU / 7.)
                .of(Pose::at(0.15 + u, 0., 1. + u * (j % 3) as f32 - u * u))
                .pitch(4. * u);
            slab(
                m,
                &r,
                [0.; 3],
                match w {
                    Latte => [0.12, 0.12, 0.33],
                    Shirt => [0.46, 0.11, 0.05],
                    Chant => [0.08, 0.08, 0.45],
                    Petition => [0.33, 0.23, 0.03],
                    Gold => [0.24, 0.24, 0.055],
                    Staple => [0.42, 0.05, 0.05],
                    Saucer => [0.19, 0.19, 0.04],
                    Stamp => [0.22, 0.23, 0.31],
                    Bread => [0.16; 3],
                },
                if j % 3 == 0 { HOT } else { color(w) },
            );
        }
        return;
    }
    let fan = b.style == FAN;
    let lob = matches!(w, Latte | Stamp) && !fan;
    if lob && w == Stamp {
        let a = d * 1.5;
        let b0 = side * 0.67;
        let corners = [a + b0, a - b0, (a + b0) * (-1.), b0 - a];
        for i in 0..4 {
            m.line(
                b.end + corners[i],
                b.end + corners[(i + 1) % 4],
                b.end_h + 0.06,
                0.11,
                HOT,
            );
        }
    } else if lob {
        m.ring(b.end, b.end_h + 0.06, 1., 0.1, HOT, 14);
    } else {
        let edge = if fan { 0.2 } else { 0. };
        m.glow(|m| {
            m.line(
                b.p,
                b.end + side * ((b.end - b.p).len() * edge),
                b.start_h + 0.08,
                0.054,
                HOT,
            );
            if fan {
                m.line(
                    b.p,
                    b.end - side * ((b.end - b.p).len() * edge),
                    b.start_h + 0.08,
                    0.054,
                    HOT,
                );
            }
        });
    }
    let u = w.progress(left);
    let q = b.p + (b.end - b.p) * u;
    let floor = b.start_h + (b.end_h - b.start_h) * u;
    let h = floor
        + match w {
            Latte => 1.2 * (1. - u) + 12. * u * (1. - u),
            Gold => 0.45,
            Stamp if !fan => 0.46 + 3.9 * ((left - 3.) / 7. * std::f32::consts::PI).sin(),
            Bread => 0.36 + 1.1 * (u * TAU * 1.5).cos().abs(),
            _ => 1.25,
        };
    if left >= 10. {
        m.ring(b.p, b.start_h + 0.07, 0.78, 0.095, HOT, 10);
        return;
    }
    m.ring(q, floor + 0.05, 0.37, 0.07, HOT, 9);
    if fan {
        for j in [-3, -2, -1, 1, 2, 3] {
            let at = q + side * ((q - b.p).len() * 0.063 * j as f32);
            slab(
                m,
                &Pose::stand(at, h, d).roll(u * 8.),
                [0.; 3],
                [0.31, 0.17, 0.17],
                color(w),
            );
        }
    }
    let face = Pose::stand(q, h, RIGHT).roll(0.86);
    match w {
        Latte => cup(m, &face.roll(-0.86).pitch(u * 4.)),
        Petition => board(m, &Pose::stand(q, h, d).yaw(left * 1.2).grow(1.3)),
        Shirt => {
            slab(m, &face, [0.; 3], [0.74, 0.16, 1.02], RED);
            slab(m, &face, [0., 0., 0.32], [1.46, 0.17, 0.39], RED);
            slab(m, &face, [0., 0., 0.5], [0.36, 0.2, 0.13], INK);
            comrade::fist(m, &face.yaw(1.5707964), 0.1, 0., 0.57, PAPER);
        }
        Chant => {
            slab(m, &face, [0.; 3], [1.62, 0.2, 1.], RED);
            stages::slogan(m, "NO", 0.115, PAPER, |x, z| face.point([x, 0.11, z]));
        }
        Gold => coin(m, &face.pitch(13. * u).roll(3.1415927)),
        Stamp => stamp(m, &Pose::stand(q, h, d)),
        Staple => {
            slab(m, &face, [0., 0., 0.25], [1.08, 0.17, 0.16], PAPER);
            for s in [-1., 1.] {
                slab(m, &face, [0.46 * s, 0., 0.], [0.16, 0.17, 0.62], HOT);
            }
        }
        Saucer => saucer(m, &Pose::stand(q, h, d).yaw(left).roll(0.24)),
        Bread => {
            let p = face.yaw(u * TAU);
            slab(m, &p, [0.; 3], [0.68, 0.24, 0.76], COFFEE);
            slab(m, &p, [0., 0., 0.28], [0.85, 0.24, 0.31], COFFEE);
            slab(m, &p, [0.; 3], [0.57, 0.26, 0.62], GOLD);
            slab(m, &p, [0.; 3], [0.5, 0.27, 0.12], INK);
        }
    }
}
#[test]
fn phone_budget() {
    for &w in arsenal::ALL {
        for style in 0..=SPLAT {
            for time in 1..=arsenal::FAN_LIFE {
                if style == SPLAT && time > BURST {
                    continue;
                }
                let mut m = Mesh::default();
                flight(
                    &mut m,
                    &Shot {
                        end: V(9., 0.),
                        time,
                        style,
                        ..Default::default()
                    },
                    w,
                    0.,
                );
                assert!((1..300).contains(&(m.0.len() / 18)), "{w:?} {style} {time}");
            }
        }
    }
}
