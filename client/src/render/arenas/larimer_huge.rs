use super::larimer::*;
use super::*;
use std::f32::consts::TAU;
pub(super) const SCENE: Scene = Scene {
    focus: V(-7.5, -17.2),
    reach: 25.,
    signs: &[
        (0., -11.6, 5., 14., 0xffb45c),
        (-13., -12., 5.5, 14., 0xffb668),
        (13., -12., 5.5, 14., 0xffb668),
        (-24., 0., 6.5, 13., 0xffb668),
        (24., 0., 6.5, 13., 0xffb668),
        (0., 5., 6.5, 14., 0xffb668),
        (-13., 11., 6.5, 13., 0xffb668),
        (13., 11., 6.5, 13., 0xffb668),
        // The side streets and the four quarters.
        (-20., 38., 6., 13., 0xffc890),
        (20., 38., 6., 13., 0xffc890),
        (-18., -44., 6., 13., 0xffc890),
        (18., -44., 6., 13., 0xffc890),
        (-60., -31., 5., 15., 0xffa860),
        (60., -31., 5., 15., 0xffc080),
        (-60., 38., 5., 15., 0x8fd0ff),
        (60., 38., 5., 15., 0xffd0b0),
        (-58., 0., 6., 14., 0xffb668),
        (58., 0., 6., 14., 0xffb668),
        (-38., 24., 6., 13., 0xffc890),
        (38., 24., 6., 13., 0xffc890),
        (-38., -28., 6., 13., 0xffc890),
        (38., -28., 6., 13., 0xffc890),
    ],
    build,
    live,
};
/// Front of the Victorian block.
const FRONT: f32 = -17.;
const WIRES: Wires = Wires {
    n: 14,
    z: FRONT + 0.6,
    reach: 34.6,
};
const ASPHALT: u32 = 0x4f4a44;
const PAINTS: [u32; 6] = [0x23486c, 0x8e2320, 0xb9c2c8, 0x35564a, 0xd9d2c0, 0xb0702c];

// ---- Ground ----
/// A street from `a` to `b`, with kerbs and a broken centre line.
fn street(m: &mut Mesh, a: V, b: V, w: f32) {
    let d = (b - a).unit();
    let side = V(-d.1, d.0) * (w / 2.);
    m.line(a, b, 0.004, w, ASPHALT);
    for s in [-1., 1.] {
        m.line(a + side * s, b + side * s, 0.018, 0.34, 0xb5a692);
    }
    let n = ((b - a).len() / 5.) as i32;
    for i in 0..n {
        let q = a + d * (i as f32 * 5. + 4.6);
        m.line(q, q + d * 2.2, 0.011, 0.14, GOLD);
    }
}
/// Bars of a crossing centered on `q`, for people walking along `d`.
fn crossing(m: &mut Mesh, q: V, d: V, w: f32) {
    let n = (w / 1.5) as i32;
    for i in 0..n {
        let p = q + d * ((i as f32 + 0.5) * w / n as f32 - w / 2.);
        let v = V(-d.1, d.0) * 1.1;
        m.line(p - v, p + v, 0.024, 0.72, PAINT);
    }
}
fn ground(m: &mut Mesh) {
    bricks(m, V(-32., -8.), V(32., 10.));
    let old = FLAGS;
    for s in [-1., 1.] {
        let a = |x: f32, z: f32, w: f32, d: f32| {
            let c = V(s * x, z);
            (c - V(w / 2., d / 2.), c + V(w / 2., d / 2.))
        };
        // 14th and 15th, then Larimer running on past the closed block.
        street(m, V(s * 38., -78.), V(s * 38., 78.), 10.);
        street(m, V(s * 43.2, 0.), V(s * 104., 0.), 16.);
        for z in [-12.4, 12.4] {
            crossing(m, V(s * 38., z), V(1., 0.), 9.4);
        }
        crossing(m, V(s * 45., 0.), V(0., 1.), 15.);
        for z in [-8.2, 10.2] {
            m.line(V(0., z), V(s * 32.6, z), 0.018, 0.34, 0xc9bba6);
        }
        // Each quarter has its own floor.
        let (p, q) = a(60., -24.5, 33.4, 32.6);
        if s > 0. {
            slabs(m, p, q, 1.1, [0xa0705a, 0x8f5f4c, 0xac7e66, 0x7f5546]);
        } else {
            slabs(m, p, q, 0.9, [0x7d7a76, 0x8a857e, 0x6e6b69, 0x95908a]);
        }
        let (p, q) = a(60., 30.2, 33.4, 44.);
        if s > 0. {
            slabs(m, p, q, 2.1, [0xb8aea2, 0x8d8580, 0xa79c92, 0x77706e]);
        } else {
            m.quad(
                [V(p.0, q.1), q, V(q.0, p.1), p].map(|v| pt(v, 0.003)),
                0x77aa52,
                1.,
            );
            for i in 0..700 {
                let v = p + V(
                    (i * 3911 % 3301) as f32 / 100.,
                    (i * 2203 % 4391) as f32 / 100.,
                );
                let k = if i % 3 == 0 { 0xadcd62 } else { 0x629740 };
                m.line(v, v + V(0.13, 0.03), 0.009, 0.05, k);
            }
            // Flagstone walks that meet at the water, with open joints.
            for (c, w, d, k) in [
                (V(-60., 34.), 4.4, 36.4, 0x93857c),
                (V(-60., 20.), 33.4, 4.4, 0x9a8a7a),
                (V(-60., 40.), 33.4, 10., 0xa69581),
            ] {
                let y = if d > 20. { 0.012 } else { 0.019 };
                flat(m, c, w, d, y, k);
                let (nx, nz) = ((w / 1.5) as i32, (d / 1.5) as i32);
                for i in 0..=nx {
                    let x = c.0 - w / 2. + i as f32 * w / nx as f32;
                    m.line(
                        V(x, c.1 - d / 2.),
                        V(x, c.1 + d / 2.),
                        y + 0.012,
                        0.05,
                        0x5c5450,
                    );
                }
                for i in 0..=nz {
                    let z = c.1 - d / 2. + i as f32 * d / nz as f32;
                    m.line(
                        V(c.0 - w / 2., z),
                        V(c.0 + w / 2., z),
                        y + 0.012,
                        0.05,
                        0x5c5450,
                    );
                }
            }
        }
    }
    // Red granite bands tie the plaza to its tower and pool.
    for x in [46.4, 55., 65.4, 74.] {
        m.line(V(x, 9.4), V(x, 51.2), 0.013, 0.7, 0x8f5f4c);
    }
    for z in [18.4, 34.6, 46.6] {
        m.line(V(43.8, z), V(76.4, z), 0.027, 0.7, 0x8f5f4c);
    }
    // Shared pavements.
    for (x, z, w, d) in [
        (0., -12.6, 65., 8.6),
        (0., 14.6, 65., 8.6),
        (0., 24.4, 65., 11.),
        (0., 30.9, 65., 2.),
        (0., 47.2, 65., 10.),
        (0., -38.6, 65., 5.),
        (0., -52.9, 65., 4.4),
        (30.7, -26.5, 4.2, 19.),
        (-30.7, -26.5, 4.2, 19.),
    ] {
        slabs(
            m,
            V(x - w / 2., z - d / 2.),
            V(x + w / 2., z + d / 2.),
            1.5,
            old,
        );
    }
    for (z, w) in [(-45.6, 9.), (37., 10.)] {
        street(m, V(-32.8, z), V(32.8, z), w);
        for s in [-1., 1.] {
            crossing(m, V(s * 31., z), V(0., 1.), w - 0.6);
        }
    }
    for z in [-45.6] {
        for s in [-1., 1.] {
            street(m, V(s * 43.2, z), V(s * 104., z), 9.);
            crossing(m, V(s * 45., z), V(0., 1.), 8.4);
        }
    }
    for z in [-15.6, -10.2, 12., 17.4, 43.6, 50.4] {
        m.line(V(-32., z), V(32., z), 0.012, 0.2, 0x8a5345);
    }
    for i in -7..=7 {
        for z in [-14., 15.8, 49.] {
            diamond(m, V(i as f32 * 4.2, z));
        }
        if i % 3 == 0 {
            for z in [-36.2, 36.] {
                diamond(m, V(60. + i as f32 * 2.1, z));
            }
        }
    }
    petals(m, 700, V(75., 50.));
    for q in [
        V(4.5, 2.5),
        V(-22., 4.4),
        V(15., -3.6),
        V(37., -5.),
        V(-39., 9.),
        V(6., 38.),
        V(-16., 35.),
        V(20., -45.),
        V(-7., -44.),
        V(61., -4.),
        V(-54., 5.),
    ] {
        manhole(m, q);
    }
}

// ---- Buildings ----
/// Plain brick front for the far sides of the outer streets.
fn warehouse(m: &mut Mesh, f: &Face, u: f32, w: f32, h: f32, n: usize) {
    let wall = [0x904c39, 0xbda384, 0xad5438, 0xb49172, 0x896062, 0xc49474][n % 6];
    let trim = [0xcdb994, 0xb3a596, 0xd2bd98][n % 3];
    f.bx(m, [u, h / 2., -5.], [w - 0.1, h, 10.], wall);
    f.bx(m, [u, h + 0.04, -5.], [w - 0.7, 0.1, 9.4], 0x6b625a);
    f.bx(m, [u, h - 0.1, 0.12], [w, 0.4, 0.5], trim);
    f.bx(m, [u, 3.1, 0.06], [w, 0.24, 0.3], trim);
    let bays = (w / 2.3) as usize;
    let bay = w / bays as f32;
    for i in 0..bays {
        let x = u - w / 2. + (i as f32 + 0.5) * bay;
        m.glow(|m| {
            f.pane(
                m,
                [x, 1.5, 0.03],
                bay * 0.8,
                2.2,
                if (i + n) % 4 == 0 { 0xffc37a } else { 0xff9d4a },
                if (i + n) % 3 == 0 { 0.5 } else { 0.22 },
            )
        });
        f.bx(m, [x, 1.5, 0.05], [0.09, 2.2, 0.08], IRON);
        f.bx(m, [x + bay / 2., 1.5, 0.05], [0.3, 3., 0.2], trim);
        for j in 0..((h - 3.8) / 2.5) as usize {
            let y = 5. + j as f32 * 2.5;
            f.pane(m, [x, y, 0.03], bay * 0.5, 1.5, GLASS, 1.);
            f.bx(m, [x, y, 0.05], [0.07, 1.5, 0.06], CREAM);
            f.bx(m, [x, y - 0.8, 0.06], [bay * 0.62, 0.1, 0.2], trim);
            f.bx(m, [x, y + 0.84, 0.05], [bay * 0.62, 0.2, 0.14], trim);
        }
    }
    let q = f.p(u + w * 0.2, 0., -5.);
    m.bx([q[0], h + 0.6, q[2]], [2., 1., 1.6], 0x92a1a6);
}
/// Two-storey shops that players can walk around. `n` picks the owner.
fn shops(m: &mut Mesh, p: V, r: V, n: usize) {
    let like = [2, 3, 1, 4, 5][n % 5];
    let h = House {
        u: 0.,
        w: r.0 * 2.,
        floors: &[2.6, 2.],
        crown: Crown::Plain,
        cut: false,
        ..BLOCK[like]
    };
    let f = Face {
        o: p + V(0., r.1),
        a: V(1., 0.),
    };
    house(m, &f, &h);
    // Roof and side clear away for whoever stands behind them.
    let start = m.0.len();
    core(m, &f, &h, r.1 * 2. - 0.42, 0.44);
    // Lit windows on the side towards the camera.
    let side = Face {
        o: p - V(r.0 - 0.3, 0.),
        a: V(0., 1.),
    };
    for i in 0..(r.1 * 0.9) as i32 {
        let u = -r.1 + 1.5 + i as f32 * 2.2;
        for (y, t) in [(1.4, 1.5), (3.6, 1.)] {
            side.pane(m, [u, y, 0.03 - 0.14], 1.1, t, GLASS, 1.);
            side.bx(m, [u, y, 0.04 - 0.14], [0.07, t, 0.07], CREAM);
            side.bx(m, [u, y - t / 2. - 0.06, 0.], [1.4, 0.12, 0.3], h.trim);
            side.bx(m, [u, y + t / 2. + 0.1, 0.], [1.4, 0.2, 0.26], h.trim);
        }
    }
    side.bx(m, [0., 2.3, -0.16], [r.1 * 2. - 0.1, 4.6, 0.08], h.wall);
    wolf::cutaway(m, start);
}

// ---- Vehicles ----
/// The open-sided trolley that used to tour downtown.
fn trolley(m: &mut Mesh, p: V, r: V) {
    let m = &mut m.coat();
    let b = |m: &mut Mesh, x, y, z, w, h, d, k| m.bx(pt(p + V(x, z), y), [w, h, d], k);
    let (l, w) = (r.0 * 2., r.1 * 2.);
    b(m, 0., 0.42, 0., l - 0.3, 0.5, w - 0.3, IRON);
    b(m, 0., 0.95, 0., l, 0.8, w, 0x1f5348);
    b(m, 0., 1.38, 0., l + 0.04, 0.1, w + 0.04, GOLD);
    b(m, 0., 2.6, 0., l, 0.36, w, 0x7a1f2c);
    b(m, 0., 2.86, 0., l + 0.1, 0.18, w + 0.1, CREAM);
    b(m, 0., 3.05, 0., l * 0.8, 0.3, w * 0.55, 0x1f5348);
    for (a, half, out) in [(V(1., 0.), r.0, r.1), (V(0., 1.), r.1, r.0)] {
        for s in [-1., 1.] {
            let f = Face { o: p, a: a * s };
            m.glow(|m| {
                f.pane(
                    m,
                    [0., 1.92, out - 0.12],
                    half * 2. - 0.2,
                    1.,
                    0xffb868,
                    0.62,
                )
            });
            let n = (half * 1.1) as i32;
            for i in -n..=n {
                let u = i as f32 / n as f32 * (half - 0.08);
                f.bx(m, [u, 1.92, out - 0.06], [0.13, 1.02, 0.12], CREAM);
            }
            f.bx(m, [0., 0.95, out], [half * 1.7, 0.34, 0.06], 0xcdb994);
        }
    }
    for x in [-0.6, 0.6] {
        for z in [-1., 1.] {
            tube(
                m,
                pt(p + V(x * r.0, z * (r.1 - 0.3)), 0.42),
                pt(p + V(x * r.0, z * (r.1 - 0.02)), 0.42),
                0.42,
                0.42,
                DARK,
                14,
            );
        }
    }
    denver::lettering(
        m,
        pt(p + V(0., r.1 + 0.08), 0.95),
        V(1., 0.),
        "LARIMER",
        0.045,
        0xffd48c,
    );
    m.glow(|m| ball(m, pt(p - V(r.0 + 0.04, 0.), 2.6), 0.16, 0xffe0a8, 8));
}
/// Box truck pointing down the street.
fn truck(m: &mut Mesh, p: V, r: V, k: u32) {
    let m = &mut m.coat();
    let b = |m: &mut Mesh, z, y, w, h, d, k| m.bx(pt(p + V(0., z), y), [w, h, d], k);
    b(m, 0., 0.5, 2.2, 0.3, r.1 * 2. - 0.2, IRON);
    b(m, -0.9, 1.9, r.0 * 2., 2.6, r.1 * 2. - 1.8, CREAM);
    b(m, -0.9, 1.3, r.0 * 2. + 0.04, 0.5, r.1 * 2. - 1.9, k);
    b(m, r.1 - 0.95, 1.15, r.0 * 2. - 0.2, 1.2, 1.9, k);
    b(m, r.1 - 1.1, 2.1, r.0 * 2. - 0.3, 0.9, 1.5, 0x14202b);
    b(m, r.1 - 1.15, 2.6, r.0 * 2. - 0.24, 0.12, 1.5, k);
    for s in [-1., 1.] {
        for z in [-r.1 + 1.2, r.1 - 1.1] {
            let q = p + V(s * (r.0 - 0.35), z);
            tube(
                m,
                pt(q, 0.5),
                pt(q + V(s * 0.36, 0.), 0.5),
                0.5,
                0.5,
                DARK,
                14,
            );
        }
        m.glow(|m| m.bx(pt(p + V(s * 0.85, r.1), 0.95), [0.4, 0.22, 0.06], 0xfff0c0));
    }
}

// ---- What stands in the middle of each quarter ----
fn basin(m: &mut Mesh, p: V, r: V, k: u32) {
    m.bx(pt(p, 0.5), [r.0 * 2., 1., r.1 * 2.], k);
    for s in [-1., 1.] {
        m.bx(
            pt(p + V(0., s * (r.1 - 0.25)), 1.08),
            [r.0 * 2., 0.24, 0.5],
            SAND,
        );
        m.bx(
            pt(p + V(s * (r.0 - 0.25), 0.), 1.08),
            [0.5, 0.24, r.1 * 2. - 1.],
            SAND,
        );
    }
    flat(m, p, r.0 * 2. - 1., r.1 * 2. - 1., 1.06, 0x428c9c);
}
/// Writer Square: a three-tier Victorian fountain.
fn tiers(m: &mut Mesh, p: V, r: V) {
    basin(m, p, r, 0x9a6a58);
    m.rigid(pt(p, 1.), |m| {
        for (y, w, h) in [(1.1, 0.5, 0.8), (2.1, 0.32, 0.8), (3., 0.2, 0.7)] {
            tube(m, pt(p, y), pt(p, y + h), w, w * 0.6, 0x487171, 12);
            tube(
                m,
                pt(p, y + h - 0.3),
                pt(p, y + h),
                w * 1.2,
                w * 3.4,
                0x487171,
                18,
            );
            m.drum(p, y + h, 0.03, w * 3.1, 0xb8efed, 18);
        }
        ball(m, pt(p, 3.95), 0.2, GOLD, 8);
    });
}
/// Market Street: a bronze horse for the teams that hauled to the stalls.
fn monument(m: &mut Mesh, p: V, r: V) {
    m.bx(pt(p, 0.2), [r.0 * 2., 0.4, r.1 * 2.], 0x8f8580);
    m.bx(pt(p, 0.7), [r.0 * 2. - 0.5, 0.6, r.1 * 2. - 0.5], 0xa79a92);
    m.bx(pt(p, 1.1), [r.0 * 2. - 0.2, 0.2, r.1 * 2. - 0.2], 0xc4b6a6);
    for s in [-1., 1.] {
        for i in -3..=3 {
            let q = p + V(i as f32 * 0.75, s * 2.2);
            super::cheesman::shrub(m, q, 1.15, 1.1, LEAVES);
            models::bloom(
                m,
                q + V(0.1, 0.1),
                1.58,
                0.15,
                [0xe8486e, 0xf0a030, 0xf6e7c0][(i + 3) as usize % 3],
            );
        }
    }
    let bronze = 0x4a4642;
    m.rigid(pt(p, 1.2), |m| {
        m.bx(pt(p, 1.45), [3.4, 0.5, 1.4], 0x8f8580);
        horse(m, p - V(1.75, 0.), 1.7, [bronze, IRON, 0x5c5450, bronze]);
    });
}
/// Skyline Park: water stepping down stacked concrete blocks.
fn blocks(m: &mut Mesh, p: V, r: V) {
    basin(m, p, r, 0xb08a70);
    for (x, z, w, h, d) in [
        (-1.2, -1.2, 1.6, 2.3, 1.4),
        (0.3, -1.4, 1.3, 3., 1.2),
        (1.5, -0.7, 1.1, 1.9, 1.5),
        (-0.5, 0.1, 1.2, 1.7, 1.1),
        (0.8, 0.7, 1.3, 1.5, 1.1),
        (-1.6, 0.9, 1., 1.45, 1.),
    ] {
        m.bx(pt(p + V(x, z), h / 2.), [w, h, d], 0xb9957a);
        flat(m, p + V(x, z), w - 0.3, d - 0.2, h + 0.01, 0xb8efed);
        let f = Face {
            o: p + V(x, z),
            a: V(1., 0.),
        };
        f.pane(
            m,
            [0., (h + 1.06) / 2., d / 2. + 0.02],
            w - 0.4,
            h - 1.06,
            0xc2f9ff,
            1.,
        );
    }
}
/// Plaza under the Cash Register: red steel arcs over a dark pool.
fn steel(m: &mut Mesh, p: V, r: V) {
    basin(m, p, r, 0x77706e);
    m.rigid(pt(p, 1.), |m| {
        for (a, w, h) in [(0.4_f32, 1.8, 3.1), (1.6, 1.4, 2.5), (2.7, 1.7, 1.9)] {
            let d = V(1., 0.).rot(a);
            let g = |i: usize| {
                let (s, c) = (i as f32 * TAU / 24.).sin_cos();
                pt(p + d * (c * w), 1. + s * h)
            };
            for i in 0..12 {
                tube(m, g(i), g(i + 1), 0.17, 0.17, 0xc0321f, 6);
            }
        }
    });
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    chalk(m, [V(38., 0.), V(-38., 0.), V(-13.4, -4.9), V(13.4, -4.9)]);
    square(m, FRONT);
    gateway(m, FRONT + 1.1);
    canopy(m, &WIRES);
    let start = m.0.len();
    for (i, u) in [-22.9, -14., -7.1, 0., 7.1, 14., 22.9]
        .into_iter()
        .enumerate()
    {
        let w = [11., 6.8, 7., 7.2, 7., 6.8, 11.][i];
        roofs(m, V(u, -32.5), w, 7., 4.6, i + 1);
    }
    wolf::cutaway(m, start);
    let mut row = 0;
    for &c @ Cover(p, r, k) in layout {
        let n = (p.0.abs() * 1.9 + p.1.abs() * 2.7 + if p.0 > 0. { 2. } else { 0. }) as usize;
        let paint = PAINTS[n % PAINTS.len()];
        match k {
            30 | 26 if r.0 > 14. => {}
            30 => {
                let start = m.0.len();
                if p.0 < 0. {
                    clock_tower(m, p);
                    // The old department store at its foot.
                    let h = House {
                        u: 0.,
                        w: r.0 * 2.,
                        floors: &[3.4, 2.6],
                        crown: Crown::Plain,
                        arch: 1.,
                        cut: false,
                        ..BLOCK[4]
                    };
                    let f = Face {
                        o: p + V(0., r.1),
                        a: V(1., 0.),
                    };
                    house(m, &f, &h);
                    core(m, &f, &h, r.1 * 2. - 0.42, 0.);
                } else {
                    cash_register(m, p);
                }
                wolf::cutaway(m, start);
            }
            26 => {
                shops(m, p, r, row);
                row += 1;
            }
            25 if r.0 > 4. => trolley(m, p, r),
            25 if r.0 < 1.4 => truck(m, p, r, paint),
            23 if r.0 == 1. => street::car(
                m,
                p,
                V(0., if p.0 > 0. { -1. } else { 1. }),
                paint,
                0.,
                false,
            ),
            22 if r.0 == 3. && r.1 == 3. => match (p.0 > 0., p.1 > 0.) {
                (true, false) => tiers(m, p, r),
                (false, false) => monument(m, p, r),
                (false, true) => blocks(m, p, r),
                (true, true) => steel(m, p, r),
            },
            // Every quarter sells something else.
            24 if p.0.abs() > 15. => {
                let produce = [0xc8322a, 0x6f9a3a, 0xf0a030, 0x7a3a6a, 0xe8c84a];
                let (name, goods, stripe) = match (p.0 > 0., p.1 > 0.) {
                    (false, false) => ("MARKET", produce, 0x2f6b4a),
                    (true, false) => (
                        "BAKERY",
                        [0xc98a4a, 0xe2b878, 0xa8683a, 0xf0dcb0, 0x8a4a2a],
                        0x2d4a78,
                    ),
                    (false, true) => ("CIDER", produce, 0xb98a35),
                    (true, true) => (
                        "BOOKS",
                        [0x7a1f2c, 0x23486c, 0xcdb591, 0x35564a, 0x5b3a6a],
                        0x4a3450,
                    ),
                };
                stand(m, p, r, name, goods, stripe);
            }
            22 if r.1 > 3. => hedge(m, p, r),
            _ => furniture(m, c),
        }
    }
    // Rows that close the view on every side.
    let north = Face {
        o: V(0., -55.2),
        a: V(1., 0.),
    };
    let east = Face {
        o: V(80.5, 0.),
        a: V(0., 1.),
    };
    for i in -9_i32..=9 {
        let (x, n) = (i as f32 * 10.6, (i + 20) as usize);
        let tall = 8.6 + (n * 7 % 5) as f32 * 1.3;
        if i.abs() != 4 && i.abs() != 3 {
            warehouse(m, &north, x, 10.4, tall, n);
        }
        if (2..=6).contains(&i.abs()) {
            warehouse(m, &east, x - 3. * x.signum(), 10.4, tall, n + 1);
            roofs(
                m,
                V(-86., x - 3. * x.signum()),
                11.,
                10.2,
                3.6 + (n % 4) as f32 * 0.3,
                n,
            );
        }
        if i.abs() != 4 && i.abs() != 3 {
            roofs(m, V(x, 60.5), 10.2, 13., 3.6 + (n * 3 % 4) as f32 * 0.3, n);
        }
    }
    for s in [-1., 1.] {
        for x in [4.9, 20.6, 29.6] {
            lamp(m, V(s * x, -15.8));
        }
        for (x, z) in [
            (4.9, 11.6),
            (13., 11.4),
            (31., 17.),
            (30.6, 31.),
            (6.2, 31.),
            (17., 43.),
            (30.6, 43.4),
            (14., -40.),
            (30.6, -40.),
            (31., -20.),
            (44.6, -10.),
            (59., -12.2),
            (74., -12.),
            (55., -36.6),
            (66.4, -36.),
            (44.8, -30.),
            (44.6, 10.),
            (57., 21.4),
            (67.4, 21.4),
            (55., 36.),
            (65.6, 45.6),
            (45., 33.),
            (74.6, 37.),
        ] {
            lamp(m, V(s * x, z));
        }
        for (x, z, t) in [
            (5., 52.6, 1.),
            (16., 53., 1.2),
            (27., 52.6, 1.),
            (78., -30., 1.2),
            (78., -14., 1.),
            (78., 14., 1.1),
            (78., 26., 1.3),
            (78., 38., 1.),
        ] {
            models::tree(m, V(s * x, z), t);
        }
        for (i, z) in [-64., -56., 57., 66.].into_iter().enumerate() {
            street::car(m, V(s * 41.6, z), V(0., s), PAINTS[i], 0., false);
        }
        for (i, x) in [81., 90.].into_iter().enumerate() {
            street::car(m, V(s * x, 5.2), V(-s, 0.), PAINTS[i + 3], 0., false);
        }
    }
    // Skyline Park is the green quarter.
    for (x, z, t) in [
        (-47., 46.5, 1.2),
        (-56., 46.6, 0.9),
        (-73.6, 47.6, 1.2),
        (-46.2, 23.6, 1.),
    ] {
        models::tree(m, V(x, z), t);
    }
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    flags(m, t, &WIRES);
    lanterns(m, lights, t, FRONT);
    // Drops that rise and fall over the fountains.
    for (p, h) in [(V(60.6, -32.), 1.), (V(-60., 41.), 0.7), (V(60., 41.), 1.2)] {
        m.rigid(pt(p, 1.1), |m| {
            for i in 0..18 {
                let u = (t * 0.8 + i as f32 * 0.37).fract();
                let v = V(0.5 + u * 1.5, 0.).rot(i as f32 * TAU / 6.);
                ball(
                    m,
                    pt(p + v, 1.1 + 5.6 * h * u * (1. - u)),
                    0.07,
                    0xc2f9ff,
                    4,
                );
            }
        });
    }
}
