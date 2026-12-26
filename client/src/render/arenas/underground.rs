use super::airport::{CASES, baggage, enamel, slab, suitcase, tracks};
use super::colfax::{E, W, part, say};
use super::zoo::{Toy, disc, put, rod};
use super::*;
use crate::render::light::{light, toward};
use std::f32::consts::{PI, TAU};
/// The lair under the airport: green marble, bad lighting and a very large budget.
pub(super) const ARENA: Arena = Arena {
    area: "Under Denver International Airport",
    focus: V(-1., -7.),
    reach: 36.,
    ground: 0x0c1012,
    env,
    signs: &[
        // The seal, the map, then the tubes, the vat and the saucer.
        (0., 0., 8., 15., 0xb8ffd0),
        (0., -18., 6., 13., 0xff5040),
        (11., -15.6, 3.4, 9., 0x40ff90),
        (-11., -15.6, 3.4, 9., 0x40ff90),
        (-23., -9., 4.4, 11., 0xff40b0),
        (23., -9., 4.4, 11., 0x50e8ff),
        // Racks, carousels, desks and the platform.
        (24., 2., 3.4, 9., 0x4080ff),
        (-24., 2., 3.4, 9., 0x4080ff),
        (15.4, 12., 5., 11., 0xffb050),
        (-15.4, 12., 5., 11., 0xffb050),
        (0., 16., 5., 10., 0xffc880),
        (29., 20., 4., 10., 0xff5030),
        (-29., 20., 4., 10., 0xff5030),
        (30., -21., 5., 10., 0x40ff90),
        (-30., -21., 5., 10., 0x40ff90),
    ],
    build,
    live,
};
const CONCRETE: u32 = 0x8c948e;
const DEEP: u32 = 0x565e5a;
const STEEL: u32 = 0x91959c;
const INK: u32 = 0x14161a;
const BRASS: u32 = 0xd8a840;
const RED: u32 = 0xb01c24;
const JADE: u32 = 0x184a38;
const NIGHT: u32 = 0x162222;
const VIRUS: u32 = 0xff38b8;
const GOO: u32 = 0x2cf08c;
/// The wall behind the map, and the one on the right.
const NORTH: f32 = -26.;
const EAST: f32 = 37.;

fn env() -> Env {
    Env {
        sun: toward(-0.5, 1.2, 0.45),
        sun_color: [1.5, 1.75, 1.8],
        sky: [0.20, 0.27, 0.27],
        ground: [0.13, 0.16, 0.15],
        backdrop: [0.002, 0.004, 0.005],
        exposure: 1.15,
        wet: 0.,
        lamps: 4.5,
        haze: 0.,
        tints: [[0.94, 1.04, 1.02], [1.05, 1.0, 0.95]],
    }
}
/// Rings stacked into a round thing: radius and height of each.
fn lathe(m: &mut Mesh, q: V, rings: &[(f32, f32)], k: &dyn Fn(usize) -> u32, n: usize) {
    let at = |(r, y): (f32, f32), i: usize| pt(q + V(r, 0.).rot(TAU * i as f32 / n as f32), y);
    for (j, w) in rings.windows(2).enumerate() {
        for i in 0..n {
            m.quad(
                [at(w[0], i), at(w[0], i + 1), at(w[1], i + 1), at(w[1], i)],
                k(j),
                1.,
            );
        }
    }
}
/// The seal is drawn upright for the viewer: right, then up.
fn seal(u: f32, v: f32) -> V {
    V(0.8, 0.6) * u + V(0.6, -0.8) * v
}
fn shape(m: &mut Mesh, y: f32, k: u32, points: &[(f32, f32)]) {
    let p = |i: usize| pt(seal(points[i].0, points[i].1), y);
    for i in 1..points.len() - 1 {
        m.tri(p(0), p(i), p(i + 1), k, 1.);
    }
}
fn oval(m: &mut Mesh, y: f32, k: u32, (u, v): (f32, f32), (a, b): (f32, f32), tilt: f32) {
    let points: Vec<_> = (0..18)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / 18.).sin_cos();
            let (x, z) = (a * c, b * s);
            let (ts, tc) = tilt.sin_cos();
            (u + x * tc - z * ts, v + x * ts + z * tc)
        })
        .collect();
    shape(m, y, k, &points);
}
/// Emblem of the people who are not down here: a goose, a horse and an eye in sunglasses.
fn emblem(m: &mut Mesh) {
    let o = V(0., 0.);
    for (r, y, k) in [
        (7.4, 0.022, BRASS),
        (7.1, 0.026, 0x0e3a2a),
        (5.7, 0.03, BRASS),
        (5.5, 0.034, 0x215646),
    ] {
        disc(m, o, y, V(r, r), k, 56);
    }
    // Stars between the rings, like any respectable seal.
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let c = V(6.4, 0.).rot(a);
        for j in 0..5 {
            let v = |x: f32, r: f32| pt(c + V(r, 0.).rot(a + (j as f32 + x) * TAU / 5.), 0.032);
            m.tri(v(0., 0.42), v(0.5, 0.17), pt(c, 0.032), BRASS, 1.);
            m.tri(v(0., 0.42), v(-0.5, 0.17), pt(c, 0.032), BRASS, 1.);
        }
    }
    // The all-seeing eye does not want to be seen.
    let (gold, white) = (0xf0c860, 0xe8e6da);
    for i in 0..13 {
        let a = PI * (i as f32 / 12.);
        let (s, c) = a.sin_cos();
        let (r0, r1) = (2.2, if i % 2 == 0 { 3.1 } else { 2.7 });
        let w = 0.05;
        shape(
            m,
            0.04,
            gold,
            &[
                (r0 * c - w * s, 1.3 + r0 * s * 0.85 + w * c),
                (r1 * c, 1.3 + r1 * s * 0.85),
                (r0 * c + w * s, 1.3 + r0 * s * 0.85 - w * c),
            ],
        );
    }
    let lid = |x: f32| 1.05 * (1. - (x / 2.).powi(2)).max(0.);
    let almond: Vec<_> = (0..=12)
        .map(|i| i as f32 / 3. - 2.)
        .map(|x| (x, 1.3 + lid(x)))
        .chain(
            (1..12)
                .rev()
                .map(|i| i as f32 / 3. - 2.)
                .map(|x| (x, 1.3 - lid(x))),
        )
        .collect();
    shape(m, 0.042, white, &almond);
    for s in [-1., 1.] {
        let lens: Vec<_> = [
            (0.1, 0.42),
            (1.55, 0.5),
            (1.6, 0.05),
            (1.2, -0.42),
            (0.6, -0.45),
            (0.18, -0.1),
        ]
        .map(|(x, y)| (x * s, 1.36 + y))
        .to_vec();
        shape(m, 0.046, INK, &lens);
        let glint = [(0.5, 0.3), (0.72, 0.3), (0.5, -0.2), (0.34, -0.1)];
        shape(
            m,
            0.05,
            0x9ce0c8,
            &glint.map(|(x, y)| (x * s + 0.1, 1.36 + y)),
        );
    }
    shape(
        m,
        0.047,
        INK,
        &[(-2.15, 1.9), (2.15, 1.9), (2.1, 1.68), (-2.1, 1.68)],
    );
    // Goose on the left, looking important.
    oval(m, 0.042, white, (-2.7, -2.0), (1.25, 0.72), -0.12);
    shape(m, 0.043, white, &[(-3.7, -1.7), (-4.4, -1.3), (-3.5, -2.3)]);
    shape(
        m,
        0.044,
        0x2c3034,
        &[(-2.05, -1.9), (-1.6, -1.7), (-1.5, -0.3), (-1.85, -0.3)],
    );
    oval(m, 0.045, 0x2c3034, (-1.6, -0.25), (0.36, 0.26), 0.);
    shape(
        m,
        0.046,
        white,
        &[(-1.8, -0.42), (-1.5, -0.42), (-1.65, -0.18)],
    );
    shape(
        m,
        0.046,
        0xe88030,
        &[(-1.3, -0.12), (-0.8, -0.3), (-1.3, -0.38)],
    );
    oval(m, 0.047, 0xa8a090, (-2.9, -1.95), (0.8, 0.36), -0.2);
    for x in [-2.9, -2.4] {
        shape(
            m,
            0.041,
            0xe88030,
            &[
                (x, -2.5),
                (x + 0.14, -2.5),
                (x + 0.3, -3.2),
                (x - 0.1, -3.2),
            ],
        );
    }
    // The blue horse on the right, red eye and all.
    let blue = 0x2c68e8;
    shape(
        m,
        0.042,
        blue,
        &[(1.9, -3.6), (4.0, -3.0), (3.5, -0.7), (2.6, -0.5)],
    );
    shape(
        m,
        0.043,
        blue,
        &[
            (3.4, -0.4),
            (2.5, -0.3),
            (0.95, -1.5),
            (1.15, -2.0),
            (1.9, -1.9),
            (3.2, -1.5),
        ],
    );
    for x in [2.75, 3.2] {
        shape(
            m,
            0.043,
            blue,
            &[(x, -0.6), (x + 0.4, -0.7), (x + 0.28, 0.2)],
        );
    }
    for i in 0..6 {
        let v = -0.5 - i as f32 * 0.48;
        shape(m, 0.045, INK, &[(3.4, v), (4.4, v - 0.25), (3.5, v - 0.6)]);
    }
    m.glow(|m| oval(m, 0.048, 0xff3020, (2.35, -0.85), (0.17, 0.14), 0.));
    oval(m, 0.047, INK, (1.25, -1.72), (0.12, 0.09), 0.);
}
fn floor(m: &mut Mesh) {
    // Polished tiles with brass between them.
    enamel(m, |m| {
        slab(m, V(-36., NORTH), V(EAST, 26.), 0.006, 0x3c3420);
        for i in -9..=9 {
            for j in -7..=6 {
                let c = V(i as f32 * 4., j as f32 * 4.);
                let (a, b) = (c - V(1.96, 1.96), c + V(1.96, 1.96));
                let a = V(a.0.max(-36.), a.1.max(NORTH));
                let b = V(b.0.min(EAST), b.1.min(26.));
                let k = if (i + j) % 2 == 0 { NIGHT } else { JADE };
                slab(m, a, b, 0.012, k);
                // Veins in the marble.
                let f = (i * 7 + j * 3) as f32;
                for n in 0..3 {
                    let g = f + n as f32 * 2.1;
                    let p = c + V(1.5 * g.sin(), 1.5 * (g * 1.7).cos());
                    let q = p * 0.4 + c * 0.6 + V(0.4 * (g * 2.3).cos(), 0.4);
                    let vein = if (i + j) % 2 == 0 { 0x20403c } else { 0x225c48 };
                    m.line(p, q, 0.016, 0.05, vein);
                }
            }
        }
        emblem(m);
        // Colored lines lead to departments nobody can find.
        for (n, k) in [0x9c2028, 0xa88028, 0x2c7c9c].into_iter().enumerate() {
            let z = 8.6 + n as f32 * 0.34;
            m.line(V(-36., z), V(EAST, z), 0.02, 0.2, k);
        }
    });
    // Hazard stripes around the vat and the landing bay.
    for x in [-23., 23.] {
        for i in 0..28 {
            let k = if i % 2 == 0 { 0xc89828 } else { INK };
            let a = i as f32 * TAU / 28.;
            let v = |j: f32| V(4.9, 0.).rot(a + j * TAU / 28.);
            let c = V(x, -12.4);
            m.line(c + v(0.), c + v(1.), 0.024, 0.55, k);
        }
    }
    // Platform edge and the secret train's track.
    for i in -30..=30 {
        let k = if i % 2 == 0 { 0xc89828 } else { INK };
        slab(
            m,
            V(i as f32 * 1.2, 25.2),
            V(i as f32 * 1.2 + 1.2, 25.9),
            0.024,
            k,
        );
    }
    tracks(m, -90., 90., 28.6);
}
/// Someone asleep on their feet: a lizard in a suit, or a small grey alien.
fn sleeper(t: &mut Toy, alien: bool) {
    t.n = 8;
    let (skin, cloth) = if alien {
        (0xa8b4b0, 0xa8b4b0)
    } else {
        (0x64a03c, 0x2c3450)
    };
    let (hip, neck, thin) = if alien {
        (0.8, 1.35, 0.6)
    } else {
        (0.92, 1.5, 1.)
    };
    for s in [-1., 1.] {
        t.limb(
            [0., hip, 0.1 * s],
            [0., 0.05, 0.12 * s],
            0.13 * thin,
            0.09 * thin,
            cloth,
        );
        t.limb(
            [0., neck - 0.06, 0.24 * s * thin],
            [0.08, hip - 0.1, 0.3 * s * thin],
            0.1 * thin,
            0.07 * thin,
            cloth,
        );
        t.ball([0.09, hip - 0.16, 0.3 * s * thin], [0.07; 3], skin);
    }
    t.limb(
        [0., hip - 0.05, 0.],
        [0., neck, 0.],
        0.2 * thin,
        0.26 * thin,
        cloth,
    );
    if alien {
        t.ball([0.02, 1.68, 0.], [0.27, 0.34, 0.27], skin);
        for s in [-1., 1.] {
            t.ball([0.22, 1.64, 0.13 * s], [0.07, 0.07, 0.11], INK);
        }
    } else {
        t.limb(
            [0.2, neck - 0.05, 0.],
            [0.22, 1.1, 0.],
            0.05,
            0.07,
            0xd02c34,
        );
        t.ball([0.02, 1.76, 0.], [0.21, 0.2, 0.19], skin);
        t.limb([0.1, 1.72, 0.], [0.46, 1.64, 0.], 0.15, 0.09, skin);
        t.limb([-0.12, 0.85, 0.], [-0.4, 0.15, 0.3], 0.1, 0.02, skin);
    }
}
/// A glass tube of green light, `h` high, with someone asleep in it.
fn tube(m: &mut Mesh, q: V, y: f32, r: f32, h: f32, alien: bool) {
    let side = |a: f32| q + V(r, 0.).rot(a);
    // Only the far half glows, so the sleeper stands out in front of it.
    let far = (-0.6f32).atan2(0.45);
    m.glow(|m| {
        for i in 0..9 {
            let a = |i: usize| far + (i as f32 / 9. - 0.5) * PI;
            let k = [0x0c6a3c, 0x10884c, 0x14a058, 0x18b464, 0x1cc06c]
                [4 - (i as i32 - 4).unsigned_abs() as usize];
            m.quad(
                [
                    pt(side(a(i)), y),
                    pt(side(a(i + 1)), y),
                    pt(side(a(i + 1)), y + h),
                    pt(side(a(i)), y + h),
                ],
                k,
                1.,
            );
        }
        m.ring(q, y + 0.03, r, 0.1, GOO, 20);
        m.ring(q, y + h - 0.02, r, 0.1, GOO, 20);
    });
    for i in 0..3 {
        let a = far + PI + (i as f32 - 1.) * 1.15;
        rod(
            m,
            pt(side(a), y),
            pt(side(a), y + h),
            0.04,
            0.04,
            0xb8ffe0,
            4,
        );
    }
    put(m, q, y + 0.12, 2.2, (h - 0.35) / 2.1, |t| sleeper(t, alien));
}
/// Three tubes in a steel rack. 3.2 high.
fn clones(m: &mut Mesh, p: V, r: V) {
    let start = m.0.len();
    m.bx(pt(p, 0.25), [r.0 * 2., 0.5, r.1 * 2.], DEEP);
    // Set back, so that the tubes stay in sight from above.
    m.bx(
        pt(p - V(0., r.1 * 0.7), 3.02),
        [r.0 * 2., 0.36, r.1 * 0.6],
        DEEP,
    );
    for i in -1..=1 {
        let q = p + V(i as f32 * r.0 * 0.66, 0.);
        tube(m, q, 0.5, 0.92, 2.34, p.0 > 0.);
    }
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(s * (r.0 - 0.12), 0.), 1.7),
            [0.24, 2.6, r.1 * 1.7],
            CONCRETE,
        );
    }
    let name = if p.0 > 0. {
        "INTERNS"
    } else {
        "MIDDLE MANAGERS"
    };
    say(m, p, E, [0., 0.26, r.1 + 0.05], name, 0.045, 0xb8ffd8);
    wolf::cutaway(m, start);
}
/// What they put in the podcasts. 2.4 high.
fn vat(m: &mut Mesh, p: V, r: V) {
    let w = r.1;
    let rings = [
        (w, 0.),
        (w, 0.3),
        (w * 0.94, 0.36),
        (w * 0.94, 2.0),
        (w, 2.06),
        (w, 2.4),
        (w * 0.88, 2.4),
        (w * 0.88, 2.2),
    ];
    enamel(m, |m| {
        lathe(
            m,
            p,
            &rings,
            &|j| if j % 2 == 0 { STEEL } else { 0x2c5648 },
            32,
        );
        for i in 0..12 {
            let v = V(w * 0.96, 0.).rot(TAU * i as f32 / 12.);
            rod(m, pt(p + v, 0.3), pt(p + v, 2.1), 0.1, 0.1, STEEL, 5);
        }
    });
    m.glow(|m| disc(m, p, 2.22, V(w * 0.88, w * 0.88), 0xa01c78, 30));
    let f = V(-0.6, 0.8);
    let q = p + f * (w * 0.96);
    part(m, q, V(0.8, 0.6), [0., 1.2, 0.1], [4., 1.3, 0.12], INK);
    let text = V(0.8, 0.6);
    say(m, q, text, [0., 1.56, 0.2], "MIND VIRUS", 0.048, VIRUS);
    say(m, q, text, [0., 0.88, 0.2], "BATCH 42", 0.04, 0xe8e0d0);
    // Feed pipes from the wall.
    for x in [-1.4, 1.4] {
        let a = p + V(x, -w * 0.6);
        rod(m, pt(a, 2.2), pt(a, 4.6), 0.3, 0.3, 0x7c3468, 10);
        rod(
            m,
            pt(a, 4.5),
            pt(V(a.0, NORTH), 4.5),
            0.3,
            0.3,
            0x7c3468,
            10,
        );
        m.drum(a, 3.2, 0.24, 0.44, STEEL, 14);
    }
}
/// Parked since 1947. 2.4 high under the dome.
fn saucer(m: &mut Mesh, p: V, r: V) {
    let w = r.1 + 0.5;
    enamel(m, |m| {
        let hull = [
            (0.7, 0.75),
            (w * 0.62, 0.9),
            (w, 1.5),
            (w, 1.66),
            (w * 0.6, 2.2),
            (w * 0.4, 2.4),
        ];
        lathe(
            m,
            p,
            &hull,
            &|j| [0x4c5864, 0x6c7884, 0x20282e, 0x8c989e, 0x6c7880][j],
            36,
        );
        let dome = [
            (w * 0.4, 2.4),
            (w * 0.34, 2.85),
            (w * 0.2, 3.1),
            (0.01, 3.2),
        ];
        lathe(m, p, &dome, &|_| 0x2c8c94, 20);
        for i in 0..3 {
            let v = V(1., 0.).rot(TAU * i as f32 / 3. + 0.9);
            rod(
                m,
                pt(p + v * 1.5, 0.95),
                pt(p + v * 2.5, 0.06),
                0.13,
                0.1,
                STEEL,
                6,
            );
            m.drum(p + v * 2.5, 0.02, 0.1, 0.36, STEEL, 10);
        }
    });
    m.glow(|m| m.ring(p, 2.42, w * 0.41, 0.09, 0x80fff0, 24));
    // A parking ticket on the hull.
    let f = V(-0.6, 0.8);
    part(
        m,
        p + f * (w * 0.82),
        V(0.8, 0.6),
        [0.7, 2.06, 0.],
        [0.34, 0.05, 0.46],
        0xf0e8c0,
    );
    // The bay's sign.
    let q = p + V(0., NORTH - p.1 + 0.4);
    part(m, q, E, [0., 6.2, 0.], [8.6, 1.3, 0.16], INK);
    say(m, q, E, [0., 6.42, 0.12], "LOST & FOUND", 0.07, 0x80fff0);
    say(m, q, E, [0., 5.78, 0.12], "SINCE 1947", 0.036, 0xe8e0d0);
}
fn perched(t: &mut Toy) {
    let k = 0xa0aaa4;
    t.ball([0., 0.5, 0.], [0.38, 0.46, 0.4], k);
    t.ball([0.22, 1.12, 0.], [0.3, 0.28, 0.28], k);
    t.ball([0.46, 1.02, 0.], [0.17, 0.12, 0.18], k);
    for s in [-1., 1.] {
        t.limb(
            [0.12, 1.3, 0.14 * s],
            [-0.05, 1.72, 0.28 * s],
            0.09,
            0.01,
            k,
        );
        t.limb([0.05, 0.75, 0.3 * s], [0.5, 0.2, 0.26 * s], 0.12, 0.09, k);
        t.limb([-0.05, 0.2, 0.32 * s], [0.45, 0.08, 0.4 * s], 0.18, 0.11, k);
        for i in 0..4 {
            let u = i as f32;
            t.limb(
                [-0.22, 0.85, 0.16 * s],
                [-0.5, 1.7 - 0.36 * u, (0.7 + 0.12 * u) * s],
                0.08,
                0.02,
                0x848e88,
            );
        }
    }
}
/// Plinth with a gargoyle. 1.7 high, and it watches the seal.
fn plinth(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.15), [r.0 * 2., 0.3, r.1 * 2.], DEEP);
    m.bx(pt(p, 0.86), [r.0 * 1.7, 1.2, r.1 * 1.7], CONCRETE);
    m.bx(pt(p, 1.57), [r.0 * 2., 0.26, r.1 * 2.], DEEP);
    part(m, p, E, [0., 0.9, r.1 * 0.87], [1.1, 0.34, 0.05], BRASS);
    let turn = (-p.1).atan2(-p.0);
    put(m, p, 1.7, turn, 1.05, perched);
}
fn rack(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 1.2), [r.0 * 2., 2.4, r.1 * 2.], 0x1c2226);
    let long = r.1 > r.0;
    // The front looks at the viewer whichever way the row runs.
    let (f, half, deep) = if long { (W, r.1, r.0) } else { (E, r.0, r.1) };
    let n = (half * 2. / 1.2).round() as i32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * half * 2. / n as f32 - half;
        part(
            m,
            p,
            f,
            [x, 1.2, deep + 0.02],
            [half * 2. / n as f32 - 0.12, 2.16, 0.06],
            0x0c1014,
        );
        for j in 0..7 {
            let y = 0.36 + j as f32 * 0.29;
            part(
                m,
                p,
                f,
                [x, y, deep + 0.05],
                [half * 2. / n as f32 - 0.3, 0.05, 0.04],
                0x3c464c,
            );
        }
    }
    part(
        m,
        p,
        f,
        [0., 2.42, 0.],
        [half * 1.9, 0.06, deep * 1.2],
        0x2c3438,
    );
}
fn crates(m: &mut Mesh, p: V, r: V) {
    let words = if p.0 > 0. {
        ["WEATHER", "GEESE"]
    } else {
        ["CHEMTRAILS", "BIRDS"]
    };
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let q = p + V(s * r.0 * 0.5, 0.);
        let w = r.0 - 0.08;
        m.bx(pt(q, 0.6), [w, 1.2, r.1 * 2. - 0.1], 0xbb8851);
        for y in [0.12, 1.1] {
            m.bx(pt(q, y), [w + 0.06, 0.16, r.1 * 2.], 0x67442e);
        }
        say(
            m,
            q,
            E,
            [0., 0.6, r.1],
            words[i],
            if i == 0 && p.0 < 0. { 0.024 } else { 0.036 },
            INK,
        );
    }
}
/// Paperwork in triplicate. 1.2 high.
fn files(m: &mut Mesh, p: V, r: V) {
    enamel(m, |m| {
        for i in 0..5 {
            let q = p + V((i as f32 - 2.) * r.0 * 0.4, 0.);
            m.bx(pt(q, 0.58), [r.0 * 0.38, 1.16, r.1 * 2.], 0x6c7a64);
            for y in [0.32, 0.84] {
                part(
                    m,
                    q,
                    E,
                    [0., y, r.1 + 0.01],
                    [r.0 * 0.32, 0.44, 0.05],
                    0x84927a,
                );
                part(
                    m,
                    q,
                    E,
                    [0., y + 0.06, r.1 + 0.05],
                    [0.3, 0.06, 0.06],
                    STEEL,
                );
            }
            for j in 0..4 + i % 3 {
                let turn = V(1., 0.).rot((i * 5 + j) as f32);
                let at = pt(q + V(0., -0.3), 1.2 + j as f32 * 0.09);
                m.oriented(at, [0.62, 0.08, 0.5], [0xe8e2d0, 0xd8ccb0][j % 2], turn);
            }
        }
        part(m, p, E, [0., 1.3, 0.5], [1.6, 0.36, 0.08], RED);
    });
    say(m, p, E, [0., 1.3, 0.57], "FORM 27-B", 0.026, 0xf0e8d0);
}
/// Desk under the map. 1.2 high.
fn desk(m: &mut Mesh, p: V, r: V) {
    enamel(m, |m| {
        m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], 0x34403c);
        m.bx(
            pt(p + V(0., 0.1), 1.06),
            [r.0 * 2.04, 0.14, r.1 * 2.],
            0x505e58,
        );
        for i in 0..6 {
            let q = p + V((i as f32 - 2.5) * 1.45, -0.5);
            m.bx(pt(q, 1.42), [1.1, 0.7, 0.3], 0xb0a890);
        }
    });
    m.glow(|m| {
        for i in 0..6 {
            let q = p + V((i as f32 - 2.5) * 1.45, -0.32);
            m.bx(
                pt(q, 1.44),
                [0.84, 0.48, 0.04],
                [0x18a058, 0x9c2030, 0xa87818][i % 3],
            );
            for j in 0..5 {
                let k = [0xff4030, GOO, 0xffb030, 0x60d0ff][(i + j) % 4];
                m.bx(
                    pt(q + V(j as f32 * 0.2 - 0.4, 0.75), 1.15),
                    [0.11, 0.06, 0.11],
                    k,
                );
            }
        }
    });
}
/// Half length and half width of the belt's middle line.
fn oval_belt(r: V) -> V {
    V(r.0 - r.1, r.1 * 0.66)
}
/// Place on the belt after going `s` of the way round, and which way it runs.
fn belt(r: V, s: f32) -> (V, V) {
    let V(a, b) = oval_belt(r);
    let (long, arc) = (a * 2., PI * b);
    let d = s.rem_euclid(1.) * (long + arc) * 2.;
    let half = |d: f32| {
        if d < long {
            (V(d - a, -b), E)
        } else {
            let v = E.rot((d - long) / b);
            (V(a + b * v.1, -b * v.0), v)
        }
    };
    if d < long + arc {
        half(d)
    } else {
        let (p, v) = half(d - long - arc);
        (p * -1., v * -1.)
    }
}
/// Baggage claim 1995. Still waiting. 1.2 high.
fn carousel(m: &mut Mesh, p: V, r: V) {
    enamel(m, |m| {
        let n = 44;
        let edge = |i: usize, k: f32| {
            let (q, v) = belt(r, i as f32 / n as f32);
            p + q + V(v.1, -v.0) * k
        };
        for i in 0..n {
            let (o, w) = (r.1 * 0.34, -r.1 * 0.34);
            m.quad(
                [
                    pt(edge(i, o), 0.),
                    pt(edge(i + 1, o), 0.),
                    pt(edge(i + 1, o), 1.1),
                    pt(edge(i, o), 1.1),
                ],
                STEEL,
                1.,
            );
            let k = if i % 2 == 0 { 0x24282c } else { 0x32383c };
            m.quad(
                [
                    pt(edge(i, o), 1.14),
                    pt(edge(i + 1, o), 1.14),
                    pt(edge(i + 1, w), 1.2),
                    pt(edge(i, w), 1.2),
                ],
                k,
                1.,
            );
            m.quad(
                [
                    pt(edge(i, o), 1.1),
                    pt(edge(i + 1, o), 1.1),
                    pt(edge(i + 1, o), 1.16),
                    pt(edge(i, o), 1.16),
                ],
                0xc89828,
                1.,
            );
        }
        m.bx(
            pt(p, 0.66),
            [r.0 * 2. - r.1 * 2., 1.32, r.1 * 0.62],
            0x3a444a,
        );
    });
    part(m, p, E, [0., 1.78, 0.], [4.8, 0.86, 0.14], INK);
    say(m, p, E, [0., 1.97, 0.1], "FLIGHT 1995", 0.036, 0xffb040);
    say(m, p, E, [0., 1.55, 0.1], "DELAYED", 0.03, 0xff5038);
}
fn pipe(m: &mut Mesh, p: V, r: V) {
    let k = 0x54706c;
    let (a, b) = (p - V(r.0, 0.), p + V(r.0, 0.));
    rod(m, pt(a, 0.6), pt(b, 0.6), 0.6, 0.6, k, 14);
    rod(m, pt(b, 0.6), pt(a, 0.6), 0.6, 0.6, k, 14);
    for i in 0..4 {
        let x = -r.0 + 0.2 + i as f32 * (r.0 * 2. - 0.4) / 3.;
        rod(
            m,
            pt(p + V(x - 0.14, 0.), 0.6),
            pt(p + V(x + 0.14, 0.), 0.6),
            0.7,
            0.7,
            0x3c5450,
            14,
        );
    }
    rod(m, pt(p, 1.1), pt(p, 1.5), 0.08, 0.08, STEEL, 6);
    m.ring(p, 1.52, 0.42, 0.12, RED, 16);
}
/// Fist in a gear on red cloth, `h` high, facing `f`.
fn banner(m: &mut Mesh, q: V, f: V, y: f32, w: f32, h: f32) {
    let along = V(f.1, -f.0);
    enamel(m, |m| {
        m.oriented(pt(q, y), [w, h, 0.08], RED, along);
        m.oriented(pt(q, y + h / 2.), [w + 0.4, 0.14, 0.2], BRASS, along);
        for s in [-1., 1.] {
            m.oriented(
                pt(q + along * (s * (w / 2. - 0.12)), y),
                [0.08, h, 0.1],
                BRASS,
                along,
            );
        }
        let at = Pose::stand(q, y + h * 0.1, f);
        let c = |a: f32, r: f32| at.point([0.07, r * a.cos(), r * a.sin()]);
        let (inner, outer) = (w * 0.31, w * 0.38);
        for i in 0..20 {
            let (a, b) = (i as f32 * TAU / 20., (i + 1) as f32 * TAU / 20.);
            let r = if i % 2 == 0 { outer * 1.14 } else { outer };
            m.quad([c(a, inner), c(b, inner), c(b, r), c(a, r)], BRASS, 1.);
        }
        comrade::fist(m, &at, 0.08, 0., w * 0.46, BRASS);
    });
}
/// Holds up the airport. 8 high.
fn column(m: &mut Mesh, p: V, r: V) {
    let start = m.0.len();
    m.bx(pt(p, 0.3), [r.0 * 2., 0.6, r.1 * 2.], DEEP);
    m.bx(pt(p, 4.4), [r.0 * 1.7, 8.8, r.1 * 1.7], CONCRETE);
    m.bx(pt(p, 8.2), [r.0 * 2.1, 0.5, r.1 * 2.1], DEEP);
    banner(m, p + V(0., r.1 * 0.94), V(0., 1.), 4.7, 1.8, 5.);
    wolf::cutaway(m, start);
}
/// Rough places of the relays on the map, west to east, in campaign order.
const RELAYS: [(f32, f32); 16] = [
    (0.05, 0.16),
    (0.22, 0.42),
    (0.36, 0.74),
    (0.44, 0.5),
    (0.47, 0.66),
    (0.525, 0.72),
    (0.58, 0.78),
    (0.6, 0.66),
    (0.58, 0.57),
    (0.54, 0.44),
    (0.63, 0.2),
    (0.67, 0.42),
    (0.76, 0.5),
    (0.72, 0.62),
    (0.8, 0.68),
    (0.95, 0.9),
];
const MAP: V = V(0., NORTH + 0.5);
fn on_map((u, v): (f32, f32)) -> Pt {
    pt(MAP + V((u - 0.5) * 15., 0.2), 3. + v * 5.)
}
fn map(m: &mut Mesh) {
    part(m, MAP, E, [0., 5.6, 0.], [16.6, 7., 0.2], 0x2c3438);
    part(m, MAP, E, [0., 5.5, 0.06], [15.8, 6., 0.2], 0x06201c);
    let dash = |m: &mut Mesh, a: (f32, f32), b: (f32, f32), r: f32, k: u32| {
        rod(m, on_map(a), on_map(b), r, r, k, 4);
    };
    m.glow(|m| {
        for i in 0..13 {
            let u = i as f32 / 12.;
            dash(m, (u, 0.), (u, 1.), 0.012, 0x0c5c44);
        }
        for i in 0..6 {
            let v = i as f32 / 5.;
            dash(m, (0., v), (1., v), 0.012, 0x0c5c44);
        }
        // The Platte, Cherry Creek, two highways and Peña Boulevard.
        for (line, k) in [
            (
                &[
                    (0.36, 0.),
                    (0.42, 0.3),
                    (0.46, 0.62),
                    (0.6, 0.85),
                    (0.68, 1.),
                ][..],
                0x2890d0,
            ),
            (&[(0.47, 0.65), (0.6, 0.36), (0.85, 0.05)][..], 0x2890d0),
            (
                &[(0., 0.6), (0.4, 0.78), (0.7, 0.8), (1., 0.72)][..],
                0x18a070,
            ),
            (
                &[(0.4, 1.), (0.43, 0.55), (0.56, 0.2), (0.7, 0.)][..],
                0x18a070,
            ),
            (&[(0.86, 0.76), (0.95, 0.9)][..], 0x18a070),
        ] {
            for w in line.windows(2) {
                dash(m, w[0], w[1], 0.04, k);
            }
        }
    });
    part(m, MAP, E, [0., 9.5, 0.05], [9., 0.9, 0.3], INK);
    say(
        m,
        MAP,
        E,
        [0., 9.5, 0.25],
        "DENVER - 16 RELAYS",
        0.066,
        0xff5038,
    );
}
const CLOCK: V = V(13.4, NORTH + 0.5);
fn clock(m: &mut Mesh) {
    let at = |r: f32, a: f32, d: f32| pt(CLOCK + V(r * a.sin(), d), 6.4 + r * a.cos());
    enamel(m, |m| {
        for (r, d, k) in [(2.1, 0.1, BRASS), (1.9, 0.14, 0xe8e2d0)] {
            for i in 0..32 {
                let a = |i: i32| i as f32 * TAU / 32.;
                m.tri(at(0., 0., d), at(r, a(i), d), at(r, a(i + 1), d), k, 1.);
            }
        }
        // The last five minutes are red.
        for i in 0..4 {
            let a = |i: i32| (i - 4) as f32 * TAU / 48.;
            m.tri(
                at(0., 0., 0.17),
                at(1.85, a(i), 0.17),
                at(1.85, a(i + 1), 0.17),
                0xd02830,
                1.,
            );
        }
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            rod(m, at(1.5, a, 0.2), at(1.76, a, 0.2), 0.05, 0.05, INK, 4);
        }
    });
    part(m, CLOCK, E, [0., 3.5, 0.05], [4.6, 0.9, 0.2], INK);
    say(m, CLOCK, E, [0., 3.7, 0.2], "DOOMSDAY", 0.042, 0xff5038);
    say(m, CLOCK, E, [0., 3.22, 0.2], "THEN LUNCH", 0.028, 0xe8e0d0);
}
fn walls(m: &mut Mesh) {
    let tall = 11.;
    for i in -12..=9 {
        let x = i as f32 * 4. - 1.;
        m.bx([x, tall / 2., NORTH - 0.3], [3.94, tall, 0.6], CONCRETE);
        // Holes the formwork left.
        for (a, y) in [(-1.2, 2.), (1.2, 2.), (-1.2, 9.), (1.2, 9.)] {
            part(
                m,
                V(x, NORTH),
                E,
                [a, y, 0.01],
                [0.16, 0.16, 0.04],
                0x262a2a,
            );
        }
    }
    for i in 0..16 {
        let z = i as f32 * 4. + NORTH + 2.;
        m.bx([EAST + 0.3, tall / 2., z], [0.6, tall, 3.94], CONCRETE);
    }
    // Pipes, thick ones, for no stated reason.
    for (y, r, k) in [(10., 0.5, 0x7c4030), (8.9, 0.3, 0x54706c)] {
        for x in [-48., 10.] {
            let end = if x < 0. { -9.4 } else { EAST };
            rod(
                m,
                pt(V(x, NORTH + 0.7), y),
                pt(V(end, NORTH + 0.7), y),
                r,
                r,
                k,
                10,
            );
        }
        rod(
            m,
            pt(V(EAST - 0.7, NORTH), y),
            pt(V(EAST - 0.7, 38.), y),
            r,
            r,
            k,
            10,
        );
        for i in 0..8 {
            let z = NORTH + 4. + i as f32 * 7.;
            m.bx(pt(V(EAST - 0.5, z), y), [1.2, r * 2.4, 0.4], DEEP);
        }
    }
    // Strip lights low on the wall.
    m.glow(|m| {
        for i in -5..=4 {
            let x = i as f32 * 7.4 + 3.6;
            if x.abs() > 9. {
                part(
                    m,
                    V(x, NORTH),
                    E,
                    [0., 0.5, 0.1],
                    [3.4, 0.12, 0.1],
                    0x30b070,
                );
            }
        }
        for i in 0..6 {
            let z = NORTH + 5. + i as f32 * 8.;
            part(m, V(EAST, z), W, [0., 0.5, 0.1], [3.4, 0.12, 0.1], 0x30b070);
        }
    });
    // More tubes along both walls. They have been hiring.
    for (i, x) in [-32.4, -29.6, 29.6, 32.4].into_iter().enumerate() {
        let q = V(x, NORTH + 1.2);
        m.drum(q, 0., 0.5, 1.1, DEEP, 20);
        tube(m, q, 0.5, 0.95, 4.2, i > 1);
        m.drum(q, 4.7, 0.6, 1.1, DEEP, 20);
        rod(m, pt(q, 5.2), pt(q, 8.8), 0.2, 0.2, 0x54706c, 8);
    }
    for i in 0..4 {
        let q = V(EAST - 1.2, -8. + i as f32 * 2.9);
        m.drum(q, 0., 0.5, 1.1, DEEP, 20);
        tube(m, q, 0.5, 0.95, 4.2, i % 2 == 0);
        m.drum(q, 4.7, 0.6, 1.1, DEEP, 20);
        rod(m, pt(q, 5.2), pt(q, 8.8), 0.2, 0.2, 0x54706c, 8);
    }
    // Round vault door in the right wall.
    let c = V(EAST - 0.1, 11.);
    let ring = |r: f32, a: f32, d: f32| pt(c - V(d, 0.) + W * (r * a.cos()), 4. + r * a.sin());
    enamel(m, |m| {
        for (r, d, k) in [
            (3.9, 0.1, 0x32383c),
            (3.4, 0.3, STEEL),
            (2.6, 0.45, 0x6c767c),
            (0.8, 0.7, BRASS),
        ] {
            for i in 0..32 {
                let a = |i: i32| i as f32 * TAU / 32.;
                m.tri(
                    ring(0., 0., d),
                    ring(r, a(i), d),
                    ring(r, a(i + 1), d),
                    k,
                    1.,
                );
            }
        }
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            rod(
                m,
                ring(0.6, a, 0.7),
                ring(2.5, a, 0.6),
                0.14,
                0.14,
                STEEL,
                6,
            );
            rod(m, ring(3., a, 0.3), ring(3., a, 0.6), 0.26, 0.26, BRASS, 8);
        }
    });
    part(m, c, W, [0., 8.4, 0.2], [8.4, 0.9, 0.2], INK);
    say(m, c, W, [0., 8.4, 0.35], "NO TUNNELS HERE", 0.07, 0xe8e0d0);
    for (x, w) in [(-14., 3.), (-9.9, 1.6)] {
        banner(m, V(x, NORTH + 0.3), V(0., 1.), 6.2, w, 6.);
    }
    banner(m, V(EAST - 0.3, -15.5), V(-1., 0.), 6., 3., 6.);
    banner(m, V(EAST - 0.3, 19.), V(-1., 0.), 6., 3., 6.);
}
/// The dark beyond the floor: more pipes than anyone could need.
fn beyond(m: &mut Mesh) {
    for (z, r, y, k) in [
        (35., 1.5, 1.6, 0x2c4844),
        (39., 2.1, 2.2, 0x4c2c28),
        (33., 0.5, 0.6, 0x54706c),
    ] {
        rod(m, pt(V(-80., z), y), pt(V(80., z), y), r, r, k, 16);
        for i in -9..=9 {
            let x = i as f32 * 8.;
            rod(
                m,
                pt(V(x - 0.3, z), y),
                pt(V(x + 0.3, z), y),
                r * 1.12,
                r * 1.12,
                DEEP,
                16,
            );
        }
    }
    for (x, r, y, k) in [(-39.5, 1.2, 1.3, 0x2c4844), (-43.5, 1.9, 2., 0x4c2c28)] {
        rod(m, pt(V(x, -50.), y), pt(V(x, 26.), y), r, r, k, 16);
        for i in -6..=3 {
            let z = i as f32 * 8.;
            rod(
                m,
                pt(V(x, z - 0.3), y),
                pt(V(x, z + 0.3), y),
                r * 1.12,
                r * 1.12,
                DEEP,
                16,
            );
        }
    }
    m.glow(|m| {
        for i in -6..=6 {
            m.bx([i as f32 * 9. + 2., 0.12, 31.2], [0.7, 0.1, 0.2], 0xc03020);
        }
        for i in -5..=4 {
            m.bx([-37., 0.12, i as f32 * 6.], [0.2, 0.1, 0.7], 0xc03020);
        }
    });
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    floor(m);
    walls(m);
    map(m);
    clock(m);
    beyond(m);
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        match (k, (r.0 * 20.).round() as u32) {
            (22, 90) => desk(m, p, r),
            (22, 60) => files(m, p, r),
            (22, 40) => crates(m, p, r),
            (22, 100) => carousel(m, p, r),
            (22, 70) => pipe(m, p, r),
            (23, 20) => plinth(m, p, r),
            (23, _) => baggage(m, p, r, i),
            (24, 64) if p.0 < 0. => vat(m, p, r),
            (24, 64) => saucer(m, p, r),
            (24, _) => rack(m, p, r),
            (25, _) => clones(m, p, r),
            (28, _) => column(m, p, r),
            _ => {}
        }
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    // Bags from 1995 keep going round.
    for s in [-1., 1.] {
        for i in 0..7 {
            let (q, f) = belt(V(5., 1.7), i as f32 / 7. + t * 0.022 * s);
            let size = [[0.9, 0.5, 0.6], [0.7, 0.7, 0.5], [1.1, 0.36, 0.7]][i % 3];
            suitcase(m, V(15.4 * s, 11.8) + q, 1.18, f, size, CASES[(i + 3) % 7]);
        }
    }
    m.glow(|m| {
        // Relays blink on the map.
        for (i, &at) in RELAYS.iter().enumerate() {
            let beat = (t * 3. - i as f32 * 0.5).sin().max(0.);
            let r = 0.16 + 0.1 * beat;
            m.bx(on_map(at), [r * 2., r * 2., 0.2], 0xff3428);
        }
        // Busy lights on the racks.
        for s in [-1., 1.] {
            for i in 0..42 {
                let on = ((i * 7919 + (t * 3.) as usize * (i % 5 + 1) * 31) % 7) < 4;
                if !on {
                    continue;
                }
                let k = [GOO, 0x50b8ff, 0xffa030, GOO, 0xff4030][i % 5];
                let (col, row) = ((i / 7) as f32, (i % 7) as f32);
                let y = 0.46 + row * 0.29;
                m.bx(
                    [26.6 * s - 1.16, y, 1.4 - 3. + col * 1.17],
                    [0.05, 0.09, 0.34],
                    k,
                );
                if i < 28 {
                    m.bx(
                        [17.5 * s - 1.85 + col * 1.25, y, -2.84],
                        [0.34, 0.09, 0.05],
                        k,
                    );
                }
            }
            // Gargoyles only pretend to be stone.
            for z in [-8.6, 5.4] {
                let p = V(10. * s, z);
                let f = (p * -1.).unit();
                if (t * 0.9 + p.0 + z).sin() > -0.8 {
                    for e in [-1., 1.] {
                        let q = p + f * 0.5 + V(-f.1, f.0) * (0.11 * e);
                        m.oriented(pt(q, 3.0), [0.06, 0.08, 0.1], 0xff6020, f);
                    }
                }
            }
        }
        // Bubbles in the vat, and around the sleepers.
        for i in 0..9 {
            let f = i as f32;
            let u = (t * 0.6 + f * 0.37).fract();
            let q = V(-23., -12.4)
                + V(2.2 * (f * 0.618).fract(), 0.).rot(f * 2.4 + (t * 0.6 + f * 0.37).floor());
            m.drum(q, 2.22, 0.3 * (u * PI).sin(), 0.16 + 0.24 * u, VIRUS, 8);
        }
        for s in [-1., 1.] {
            for i in 0..9 {
                let u = (t * 0.35 + i as f32 * 0.29).fract();
                let q = V(11. * s + (i as f32 / 3.).floor() * 2.64 - 2.64, -18.4);
                let w = V(0.5, 0.).rot(i as f32 * 2.1);
                m.bx(pt(q + w, 0.7 + u * 2.), [0.09; 3], 0xa0ffd0);
            }
        }
        // Lamps run round the saucer's rim.
        for i in 0..14 {
            let v = V(3.52, 0.).rot(i as f32 * TAU / 14.);
            let k = if (i + (t * 6.) as usize) % 4 == 0 {
                0xf0ffff
            } else {
                0x186c78
            };
            m.oriented(pt(V(23., -12.4) + v, 1.58), [0.1, 0.16, 0.4], k, v.unit());
        }
    });
    // The clock shivers just before midnight.
    let face = |r: f32, a: f32| pt(CLOCK + V(r * a.sin(), 0.26), 6.4 + r * a.cos());
    let late = -0.16 + 0.05 * ((t * 1.).floor() % 2.) + 0.01 * (t * 40.).sin();
    rod(m, face(-0.3, late), face(1.6, late), 0.07, 0.04, INK, 5);
    rod(m, face(-0.2, -0.05), face(1.05, -0.05), 0.09, 0.06, INK, 5);
    // The little train that is not there.
    let x = (t * 13.).rem_euclid(230.) - 115.;
    if x.abs() < 62. {
        for i in 0..4 {
            let q = V(x - i as f32 * 5.4, 28.6);
            m.bx(pt(q, 0.4), [4.8, 0.5, 1.8], INK);
            m.bx(
                pt(q, 1.4),
                [5., 1.6, 2.2],
                if i == 0 { RED } else { 0xd8d2c0 },
            );
            m.bx(pt(q, 2.26), [4.8, 0.14, 2.], DEEP);
            m.glow(|m| {
                for w in -1..=1 {
                    m.bx(
                        pt(q + V(w as f32 * 1.5, 1.1), 1.66),
                        [1., 0.6, 0.06],
                        0xffd890,
                    );
                }
            });
        }
        m.glow(|m| m.bx(pt(V(x + 2.52, 28.6), 1.), [0.06, 0.3, 1.4], 0xfff0c0));
        lights.push(light(V(x + 5., 28.), 2., 11., 0xffe0a0, 40.));
    }
    // The vat glows when it bubbles.
    lights.push(light(
        V(-23., -12.4),
        3.6,
        8.,
        VIRUS,
        12. + 4. * (t * 2.3).sin(),
    ));
}
#[test]
fn the_underground_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 8.);
    assert!(m.0.len() / 18 <= 4000, "live {}", m.0.len() / 18);
    m.clear();
    build(&mut m, &Level::Underground.layout());
    assert!(m.0.len() / 18 < 150_000, "still {}", m.0.len() / 18);
}
