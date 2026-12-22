use super::airport::*;
use super::colfax::{
    Act, COP, DENIM, E, PARKA, PLUM, TWEED, W, ball, bar, barriers, cone, part, person, say,
    taco_truck,
};
use super::zoo::{bison, put, rod};
use super::*;
use crate::render::light::light;
/// Denver Airport for King of the Hill. The boulevard comes up from the south, splits
/// around the horse and ends at the terminal. West: solar farm, rail station, hotel and
/// phone lot. East: apron with a jet, garage and rental cars.
pub(super) const SCENE: Scene = Scene {
    focus: ARENA.focus,
    reach: ARENA.reach,
    signs: &[
        (0., -24., 4., 15., 0xffc880),
        (-18., -24., 4., 13., 0xffc880),
        (18., -24., 4., 13., 0xffc880),
        (0., 11., 1.6, 5., 0x60ff80),
        (-50., -27., 4., 15., 0xffc070),
        (50., -27., 4., 15., 0xffd8a0),
        (-48., 7.8, 3.6, 13., 0xffd090),
        (60., 37., 3.4, 11., 0xffc070),
        (-60., 37., 3.4, 11., 0xffa050),
    ],
    build,
    live,
};
const YELLOW: u32 = 0xc89a34;
const BURROWS: [V; 7] = [
    V(-3., 8.),
    V(5.6, 21.),
    V(-72., 35.),
    V(-66., 43.),
    V(72.5, 34.5),
    V(-22., 4.6),
    V(-4.6, 44.6),
];

// Ground.
/// Where dry grass grows.
fn wild(q: V, layout: &[Cover]) -> bool {
    let V(x, z) = q;
    let a = x.abs();
    let place = if a > 77. || z > 52. {
        // Past the line: prairie south and west, but not on roads, rails or apron.
        !(z < -10. && a < 80.
            || z < -50.
            || (-21.2..-11.8).contains(&z)
            || (19.6..28.4).contains(&z)
            || (8.2..17.8).contains(&a)
            || x > 70. && z < 20.
            || x < 0. && (1.8..6.2).contains(&z))
    } else if a < 8.2 {
        z > -12.4 && !(19.6..28.4).contains(&z)
    } else if a < 20.4 {
        a > 17.8 && z > -11. && !(19.6..28.4).contains(&z)
    } else if z > 28.4 {
        a > 65.
    } else {
        // Between the solar rows, not on the apron.
        x < 0. && z > -11.6 && z < 19.4 && !(1.6..10.4).contains(&z)
    };
    place
        && layout
            .iter()
            .all(|c| (x - c.0.0).abs() > c.1.0 + 0.3 || (z - c.0.1).abs() > c.1.1 + 0.3)
}
/// Painted bays for parked cars, `n` of them along x from `q`.
fn bays(m: &mut Mesh, q: V, n: usize, long: f32) {
    for i in 0..=n {
        let x = q.0 + i as f32 * 5.6;
        m.line(V(x, q.1), V(x, q.1 + long), 0.03, 0.11, 0xc4beb0);
    }
}
/// Concrete panels with sealed joints and streaks of old rubber.
fn panels(m: &mut Mesh, a: V, b: V, y: f32) {
    slab(m, a, b, y, 0x9a968e);
    let mut x = a.0;
    while x < b.0 {
        m.line(V(x, a.1), V(x, b.1), y + 0.006, 0.08, 0x605c56);
        x += 5.;
    }
    let mut z = a.1;
    while z < b.1 {
        m.line(V(a.0, z), V(b.0, z), y + 0.006, 0.08, 0x605c56);
        z += 5.;
    }
    for i in 0..((b.0 - a.0) * (b.1 - a.1) / 60.) as usize {
        let f = i as f32;
        let q = V(
            a.0 + 2. + (f * 0.7549).fract() * (b.0 - a.0 - 4.),
            a.1 + 2. + (f * 0.5698).fract() * (b.1 - a.1 - 4.),
        );
        patch(
            m,
            q,
            V(1.2 + f.sin().abs(), 0.7),
            y + 0.012,
            [0x7c786f, 0x8a867c][i % 2],
        );
    }
}
fn land(m: &mut Mesh, layout: &[Cover]) {
    // Dirt and pasture first.
    for (x, z, a, b) in [
        (0., -4.8, 8.6, 7.2),
        (0., 13., 7.6, 6.4),
        (0., 40., 7.6, 11.),
        (-71., 40., 7., 12.),
        (71., 40., 7., 12.),
        (-48., 15., 27., 4.4),
        (-46., -7.4, 26., 3.6),
        (-90., 6., 12., 20.),
        (0., 66., 40., 12.),
        (-60., 64., 24., 11.),
        (62., 66., 26., 11.),
    ] {
        pasture(m, V(x, z), V(a, b));
    }
    for i in 0..60 {
        let f = i as f32;
        let q = V(
            (f * 0.7549).fract() * 190. - 95.,
            (f * 0.5698).fract() * 90. - 12.,
        );
        patch(
            m,
            q,
            V(3.4 + 2. * f.sin(), 2.2 + (f * 2.).cos()),
            -0.0015,
            [0x8c7c54, 0xb8a874][i % 2],
        );
    }
    // Kerb road and the junction road run right across.
    let run = |z: f32| [V(-115., z), V(115., z)];
    for s in [-1f32, 1.] {
        // The boulevard's halves bend away along the kerb.
        let c = curve(&[
            V(s * 13., 90.),
            V(s * 13., 60.),
            V(s * 13., 28.),
            V(s * 13., 2.),
            V(s * 13.4, -9.),
            V(s * 17., -15.),
            V(s * 27., -16.5),
        ]);
        band(m, &c, 0., 9.4, 0.012, 0x9c9070);
        band(m, &c, 0., 8., 0.018, ROAD);
        for (z0, z1) in [(-8., 19.6), (28.4, 90.)] {
            let p = [V(s * 13., z1), V(s * 13., z0)];
            for e in [-1., 1.] {
                let k = if e == s { WHITE } else { YELLOW };
                band(m, &p, e * 3.65, 0.16, 0.026, k);
                dashed(m, &p, e * 1.33, 0.026);
            }
        }
        for z in [14., 32., 56.] {
            for e in [-2.6, 0., 2.6] {
                arrow(m, V(s * 13. + e, z), V(0., -s), 0.);
            }
        }
        // Zebra crossings at the junction, and stop lines.
        for z in [19.2, 28.8] {
            for i in 0..6 {
                let x = s * 13. + i as f32 * 1.4 - 3.5;
                m.line(V(x, z - 0.9), V(x, z + 0.9), 0.034, 0.7, 0xd2d0c0);
            }
        }
    }
    highway(m, &run(-16.5), 8.);
    highway(m, &run(24.), 7.6);
    for (x, turn) in [(-4f32, 0f32), (30., 0.), (52., 1.), (-30., 0.), (-52., -1.)] {
        arrow(m, V(x, -19.2), E, turn.max(0.));
        arrow(m, V(x + 2., -13.8), E, turn.abs());
    }
    for i in 0..5 {
        let z = -19.6 + i as f32 * 1.55;
        m.line(V(-1.6, z), V(1.6, z), 0.034, 0.7, 0xd2d0c0);
    }
    // Forecourt from the hotel to the garage, and the service yard behind.
    slab(m, V(-76., -26.2), V(76., -20.3), 0.036, PAVING);
    let mut x = -75.;
    while x < 76. {
        m.line(V(x, -26.2), V(x, -20.3), 0.042, 0.05, 0x6c665e);
        x += 2.;
    }
    m.line(V(-76., -20.4), V(76., -20.4), 0.048, 0.3, 0xd0c8b8);
    m.line(V(-76., -23.4), V(76., -23.4), 0.042, 0.05, 0x6c665e);
    slab(m, V(-110., -52.), V(110., -26.2), 0.012, 0x56505a);
    panels(m, V(-110., -90.), V(110., -52.), 0.012);
    for s in [-1., 1.] {
        m.line(V(s * 30.6, -50.), V(s * 30.6, -27.), 0.02, 0.12, YELLOW);
        m.line(V(s * 34., -44.), V(s * 74., -44.), 0.02, 0.12, WHITE);
        bays(m, V(s * 45. - 8.4, -26.4), 3, -2.8);
    }
    // The apron, with a lead-in line for the jet.
    panels(m, V(20.6, -11.6), V(112., 19.4), 0.02);
    m.line(V(22., 4.), V(108., 4.), 0.044, 0.22, YELLOW);
    for (a, b) in [
        (V(30., -5.4), V(66., -5.4)),
        (V(30., 10.6), V(66., 10.6)),
        (V(30., -5.4), V(30., 10.6)),
        (V(66., -5.4), V(66., 10.6)),
    ] {
        m.line(a, b, 0.05, 0.16, 0xb03828);
    }
    for (x, z) in [(33., 7.), (60., 1.)] {
        m.ring(V(x, z), 0.05, 0.6, 0.12, YELLOW, 16);
    }
    // Rails end at the platform.
    tracks(m, -115., -31., 4.);
    slab(m, V(-66., 6.4), V(-31., 10.4), 0.04, CONCRETE);
    m.line(V(-66., 6.6), V(-31., 6.6), 0.048, 0.34, YELLOW);
    for i in 0..18 {
        let x = -65. + i as f32 * 2.;
        m.line(V(x, 6.8), V(x, 10.4), 0.046, 0.05, 0x7c766c);
    }
    // Lots on both sides of the boulevard, inside the junction road.
    for s in [-1., 1.] {
        let (a, b) = (s * 20.4, s * 65.);
        slab(
            m,
            V(f32::min(a, b), 28.6),
            V(f32::max(a, b), 54.),
            0.016,
            [0x56505a, ROAD][usize::from(s > 0.)],
        );
        for z in [28.7, 53.9] {
            m.line(V(a, z), V(b, z), 0.05, 0.3, 0xb4ada0);
        }
        for x in [a, b] {
            m.line(V(x, 28.6), V(x, 54.), 0.05, 0.3, 0xb4ada0);
        }
        for z in [30.7, 35.3, 41.6, 45.2, 49.4] {
            let q = f32::min(s * 22.4, s * 61.6);
            bays(m, V(q, z), 7, 2.7);
        }
        // Planted islands with kerbs split the rows.
        for (x, w) in [(29., 8.), (43., 9.), (57., 7.)] {
            let (a, b) = (V(s * x - w / 2., 40.6), V(s * x + w / 2., 41.8));
            slab(m, a - V(0.25, 0.25), b + V(0.25, 0.25), 0.04, 0xb4ada0);
            slab(m, a, b, 0.05, PRAIRIE);
            for i in 0..5 {
                let q = V(a.0 + (i as f32 + 0.5) * w / 5., 41.2);
                super::zoo::shrub(
                    m,
                    q,
                    0.,
                    0.7 + 0.2 * (i % 3) as f32,
                    [0x8c9880, 0xc8a452, 0xb87c9c][i % 3],
                );
            }
        }
        // Oil, patches and rubber.
        for i in 0..40 {
            let f = i as f32;
            let q = V(
                s * (22.5 + 41. * (f * 0.7549).fract()),
                30. + 22.6 * (f * 0.5698).fract(),
            );
            patch(
                m,
                q,
                V(0.8 + 1.4 * f.sin().abs(), 0.6 + 0.5 * f.cos().abs()),
                0.0225,
                [0x3c3a40, 0x746c70, 0x4a464e][i % 3],
            );
        }
        for x in [26., 40., 56.] {
            arrow(m, V(s * x, 39.4), E * s, 0.);
        }
    }
    meadow(m, V(100., 78.), 17000, &|q| wild(q, layout));
    // Flowers around the horse.
    for i in 0..110 {
        let f = i as f32;
        let q = V(0., -6.) + V(4.4 + 5.6 * (f * 0.7549).fract(), 0.).rot(f * f * 0.37);
        if wild(q, layout) {
            rod(m, pt(q, 0.), pt(q, 0.4), 0.025, 0.02, 0x6c8a3c, 3);
            super::zoo::dot(
                m,
                pt(q, 0.44),
                [0.12, 0.07, 0.12],
                [0xd86a3c, 0x9a5cb8, 0xe8d8c0, 0xc8485c][i % 4],
            );
        }
    }
    for q in BURROWS {
        burrow(m, q);
    }
}

// Buildings.
/// Draws a building that fades around players behind it, down to a low footing.
fn fade(m: &mut Mesh, p: V, r: V, draw: impl FnOnce(&mut Mesh)) {
    part(
        m,
        p,
        E,
        [0., 0.4, 0.],
        [r.0 * 2. - 0.1, 0.8, r.1 * 2. - 0.1],
        0x6c665e,
    );
    part(
        m,
        p,
        E,
        [0., 0.8, 0.],
        [r.0 * 2. - 0.7, 0.08, r.1 * 2. - 0.7],
        0x847c72,
    );
    let start = m.0.len();
    draw(m);
    wolf::cutaway(m, start);
}
/// Hotel with a roof that dips like a saddle between two raised ends.
fn hotel(m: &mut Mesh, p: V, r: V) {
    let n = 40;
    let x = |i: usize| (i as f32 / n as f32 * 2. - 1.) * r.0;
    let top = |x: f32| 8. + 6.4 * (x / r.0).abs().powf(1.9);
    for i in 0..n {
        let (a, b) = (x(i), x(i + 1));
        let c = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
        for z in [r.1, -r.1] {
            m.quad(
                [c(a, 0., z), c(b, 0., z), c(b, top(b), z), c(a, top(a), z)],
                0xd8d6d0,
                1.,
            );
        }
        // Roof skin with a silver lip, folded over the curve.
        enamel(m, |m| {
            m.quad(
                [
                    c(a, top(a), r.1 + 0.3),
                    c(b, top(b), r.1 + 0.3),
                    c(b, top(b), -r.1),
                    c(a, top(a), -r.1),
                ],
                0xe6e6e4,
                if i % 4 == 0 { 0.88 } else { 1. },
            );
            m.quad(
                [
                    c(a, top(a) - 0.5, r.1 + 0.3),
                    c(b, top(b) - 0.5, r.1 + 0.3),
                    c(b, top(b), r.1 + 0.3),
                    c(a, top(a), r.1 + 0.3),
                ],
                0xc4c8cc,
                1.,
            );
        });
        // Ribbon windows on every floor the roof leaves room for.
        let mut y = 3.9;
        while y + 1.5 < top(a).min(top(b)) {
            m.quad(
                [
                    c(a + 0.06, y, r.1 + 0.05),
                    c(b - 0.06, y, r.1 + 0.05),
                    c(b - 0.06, y + 1.15, r.1 + 0.05),
                    c(a + 0.06, y + 1.15, r.1 + 0.05),
                ],
                GLASS,
                1.,
            );
            if (i * 7 + (y * 3.) as usize * 5) % 9 < 3 {
                m.glow(|m| {
                    part(
                        m,
                        p + V((a + b) / 2., r.1),
                        E,
                        [0., y + 0.55, 0.07],
                        [0.62, 0.8, 0.03],
                        [0xd8a868, 0xe0c090][i % 2],
                    )
                });
            }
            y += 1.75;
        }
    }
    // Raised ends.
    for s in [-1., 1.] {
        let q = p + V(s * r.0, 0.);
        part(m, q, W, [0., 7.1, 0.], [r.1 * 2., 14.2, 0.2], 0xd8d6d0);
        for i in 0..6 {
            part(
                m,
                q - V(0.12, 0.),
                W,
                [0., 3.4 + i as f32 * 1.75, 0.],
                [r.1 * 2. - 1.6, 1.1, 0.14],
                GLASS,
            );
        }
    }
    // Lobby.
    let q = p + V(0., r.1);
    part(m, q, E, [0., 1.7, 0.06], [r.0 * 2. - 2., 2.7, 0.14], GLASS);
    for i in 0..15 {
        part(
            m,
            q,
            E,
            [i as f32 * 2. - 14., 1.7, 0.14],
            [0.12, 2.8, 0.14],
            0xd8d6d0,
        );
    }
    m.glow(|m| {
        for x in [-9.5, -3.2, 3.2, 9.5] {
            part(m, q, E, [x, 1.5, 0.14], [2.6, 2., 0.04], 0xd8a058);
        }
    });
    part(m, q, E, [0., 3.2, 0.8], [13., 0.24, 1.9], 0xc4c8cc);
    part(m, q, E, [0., 4.3, 1.4], [8., 1.7, 0.2], 0x2c3040);
    say(m, q, E, [0., 4.3, 1.54], "HOTEL", 0.19, 0xffd8a0);
}
/// Three decks of parking with the last few cars on the roof.
fn garage(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    part(m, p, E, [0., 4., 0.], [w - 1.6, 7.6, d - 1.6], 0x2c2a30);
    for y in [0.14, 2.7, 5.3, 7.86] {
        part(m, p, E, [0., y, 0.], [w, 0.28, d], 0xb4aea2);
    }
    for (e, long) in [(E, w), (W, d)] {
        let q = if e.0 > 0. {
            p + V(0., r.1)
        } else {
            p - V(r.0, 0.)
        };
        for y in [0.7, 3.3, 5.9, 8.3] {
            part(m, q, e, [0., y, -0.1], [long, 0.8, 0.18], 0xc4beb0);
            part(m, q, e, [0., y - 0.2, 0.01], [long, 0.16, 0.04], 0x6c4a5c);
        }
        let n = (long / 5.) as usize;
        for i in 0..=n {
            let x = (i as f32 / n as f32 - 0.5) * (long - 0.6);
            part(m, q, e, [x, 4., -0.1], [0.6, 8., 0.5], 0xa49e94);
        }
        for i in 0..n * 2 {
            for (j, y) in [1.35, 3.95, 6.55].into_iter().enumerate() {
                let x = (i as f32 + 0.5) / (n * 2) as f32 * long - long / 2.;
                // Noses of parked cars above the parapets, and lights over them.
                if (i * 5 + j * 3) % 7 < 5 {
                    enamel(m, |m| {
                        part(
                            m,
                            q,
                            e,
                            [x, y - 0.1, -0.9],
                            [1.7, 0.5, 1.],
                            CARS[(i * 3 + j) % 7],
                        )
                    });
                    part(m, q, e, [x, y + 0.22, -1.1], [1.3, 0.3, 0.8], INK);
                }
                if i % 2 == 0 {
                    m.glow(|m| {
                        part(
                            m,
                            q,
                            e,
                            [x + 1.2, y + 0.86, -0.7],
                            [1.1, 0.07, 0.12],
                            0xe8e0c0,
                        )
                    });
                }
            }
        }
    }
    for i in 0..5 {
        let q = p + V(i as f32 * 5.6 - 11.4, [2.6, -2.4][i % 2]);
        street::car(m, q, W * [1., -1.][i % 2], CARS[(i * 2 + 1) % 7], 8., true);
    }
    for i in 0..10 {
        let x = i as f32 * 2.8 - 12.6;
        m.line(p + V(x, 0.6), p + V(x, 4.8), 8.02, 0.1, WHITE);
        m.line(p + V(x, -4.8), p + V(x, -0.6), 8.02, 0.1, WHITE);
    }
    // Stair tower and signs.
    part(
        m,
        p + V(r.0 - 2., -r.1 + 2.),
        E,
        [0., 5.4, 0.],
        [3.4, 10.8, 3.4],
        0x9c8478,
    );
    let q = p + V(0., r.1);
    part(m, q, E, [-6., 6.6, 0.2], [13., 1.5, 0.2], GREEN);
    say(m, q, E, [-6., 6.6, 0.34], "EAST GARAGE", 0.17, 0xf4f0e4);
    part(m, q, E, [9.6, 4.2, 0.2], [4.8, 1.2, 0.2], INK);
    say(m, q, E, [9.6, 4.2, 0.34], "FULL", 0.14, 0xff5038);
}
/// Passenger jet along x, nose to the west. The body is 4.6 high.
fn jet(m: &mut Mesh, p: V, r: V, solid: bool) {
    let start = m.0.len();
    let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
    let l = r.0;
    // Radius and center height from nose to tail.
    let body = |x: f32| {
        let nose = ((x + l) / 5.).clamp(0., 1.);
        let tail = ((l - x) / 10.).clamp(0., 1.);
        let k = (1. - (1. - nose).powi(2)).sqrt() * (0.16 + 0.84 * (1. - (1. - tail).powi(2)));
        (
            1.84 * k.max(0.05),
            2.75 - 0.35 * (1. - nose).powi(2) + 1.1 * (1. - tail).powi(2),
        )
    };
    enamel(m, |m| {
        const N: usize = 48;
        const A: usize = 24;
        for i in 0..N {
            for j in 0..A {
                let v = |i: usize, j: usize| {
                    let x = (i as f32 / N as f32 * 2. - 1.) * l;
                    let (rad, y) = body(x);
                    let (s, c) = (j as f32 / A as f32 * std::f32::consts::TAU).sin_cos();
                    at(x, y + rad * s, rad * c * 0.92)
                };
                let k = if i > N - 10 && (i + j / 2) % 40 > N - 9 {
                    0x5c3c84
                } else if (15..23).contains(&j) {
                    0xa8acb4
                } else {
                    0xeceae4
                };
                m.quad([v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)], k, 1.);
            }
        }
        for s in [-1., 1.] {
            // Swept wings, winglets and tailplanes, all thicker at the root.
            for (x, y, reach, a, b, sweep, k) in [
                (-1., 2., 11.4, 5.4, 1.7, 5.4, 0xc4c8cc),
                (l - 4.4, 3.9, 4.6, 2.6, 1.1, 2.4, 0xd8d8d4),
            ] {
                let tip = y + reach * 0.07;
                let q = |u: f32, v: f32, h: f32| {
                    let chord = a + (b - a) * u;
                    at(
                        x + sweep * u + (v - 0.5) * chord,
                        y + (tip - y) * u + h * (1. - 0.6 * u),
                        s * (1. + (reach - 1.) * u),
                    )
                };
                m.quad(
                    [
                        q(0., 0., 0.),
                        q(0., 0.35, 0.2),
                        q(1., 0.35, 0.2),
                        q(1., 0., 0.),
                    ],
                    k,
                    1.,
                );
                m.quad(
                    [
                        q(0., 0.35, 0.2),
                        q(0., 1., 0.),
                        q(1., 1., 0.),
                        q(1., 0.35, 0.2),
                    ],
                    k,
                    0.95,
                );
                m.quad(
                    [
                        q(0., 0.75, 0.13),
                        q(0., 0.77, 0.13),
                        q(1., 0.77, 0.12),
                        q(1., 0.75, 0.12),
                    ],
                    0x5c6068,
                    1.,
                );
                m.quad(
                    [q(0., 0., 0.), q(0., 1., 0.), q(1., 1., 0.), q(1., 0., 0.)],
                    k,
                    0.8,
                );
            }
            let w = |x: f32, y: f32| at(x, y, s * 11.4);
            m.quad(
                [w(3.5, 2.8), w(5.2, 2.8), w(6., 4.2), w(5.2, 4.2)],
                0xb8502c,
                1.,
            );
            m.quad(
                [w(3.5, 2.8), w(5.2, 2.8), w(6., 4.2), w(5.2, 4.2)]
                    .map(|v| [v[0], v[1], v[2] + s * 0.06]),
                0xb8502c,
                1.,
            );
        }
        // Fin painted with sunset stripes.
        for (i, k) in [0x5c3c84, 0x8c3c6c, 0xb8502c, 0xc87838]
            .into_iter()
            .enumerate()
        {
            let (u, v) = (i as f32 / 4., (i + 1) as f32 / 4.);
            let c = |u: f32, back: f32, z: f32| {
                at(l - 6.6 + 4.2 * u + back * (4.6 - 2.2 * u), 4.3 + 4.8 * u, z)
            };
            for z in [-0.14, 0.14] {
                m.quad([c(u, 0., z), c(u, 1., z), c(v, 1., z), c(v, 0., z)], k, 1.);
            }
            m.quad(
                [
                    c(u, 0., -0.14),
                    c(u, 0., 0.14),
                    c(v, 0., 0.14),
                    c(v, 0., -0.14),
                ],
                k,
                1.,
            );
            m.quad(
                [
                    c(1., 0., -0.14),
                    c(1., 0., 0.14),
                    c(1., 1., 0.14),
                    c(1., 1., -0.14),
                ],
                0xc87838,
                1.,
            );
        }
        // Windows, doors, flight deck.
        for i in 0..30 {
            let x = -l + 5.4 + i as f32 * 0.62;
            let (rad, y) = body(x);
            part(
                m,
                p + V(x, rad * 0.92 * 0.97),
                E,
                [0., y + 0.42, 0.],
                [0.26, 0.36, 0.06],
                0x1c2430,
            );
        }
        for x in [-l + 4.4, l - 8.6] {
            part(
                m,
                p + V(x, body(x).0 * 0.92 - 0.02),
                E,
                [0., 2.9, 0.],
                [0.8, 1.5, 0.08],
                0xc8c8c4,
            );
        }
        for i in -2..=2 {
            let z = i as f32 * 0.42;
            bar(
                m,
                at(-l + 1.1 + z.abs() * 0.7, 3.32, z - 0.17),
                at(-l + 1.1 + z.abs() * 0.7, 3.32, z + 0.17),
                0.2,
                0.2,
                0x141c26,
                6,
            );
        }
    });
    if solid {
        wolf::cutaway(m, start);
    }
    // Gear, belly and the shadow line that hold it up.
    for (x, z) in [(-l + 4., 0.), (1.8, -1.2), (1.8, 1.2)] {
        rod(m, at(x, 0.4, z), at(x, 1.6, z), 0.12, 0.14, STEEL, 8);
        for s in [-0.22, 0.22] {
            bar(
                m,
                at(x, 0.42, z + s - 0.1),
                at(x, 0.42, z + s + 0.1),
                0.42,
                0.42,
                0x16161c,
                14,
            );
        }
    }
}
/// Engine under a wing, 2.4 high with its pylon.
fn engine(m: &mut Mesh, p: V, r: V) {
    let at = |x: f32, y: f32| pt(p + V(x, 0.), y);
    let l = r.0;
    enamel(m, |m| {
        bar(m, at(-l, 1.3), at(-l + 0.5, 1.3), 0.86, 0.98, 0xc4c8cc, 20);
        bar(m, at(-l + 0.5, 1.3), at(0.4, 1.3), 0.98, 0.94, 0x5c3c84, 20);
        bar(m, at(0.4, 1.3), at(l - 0.5, 1.3), 0.94, 0.6, 0x5c3c84, 20);
        bar(m, at(l - 0.6, 1.3), at(l, 1.3), 0.45, 0.2, 0x6c665e, 14);
        bar(
            m,
            at(-l - 0.02, 1.3),
            at(-l + 0.06, 1.3),
            0.72,
            0.72,
            INK,
            20,
        );
        bar(
            m,
            at(-l - 0.1, 1.3),
            at(-l + 0.06, 1.3),
            0.08,
            0.24,
            WHITE,
            10,
        );
        part(m, p, E, [0.4, 2.25, 0.], [2.8, 0.34, 0.3], 0xc4c8cc);
    });
    part(m, p, E, [0., 0.18, 0.], [1.6, 0.36, 1.], 0x6c665e);
}
/// Row of aluminium air freight containers on dollies, 1.7 high.
fn freight(m: &mut Mesh, p: V, r: V, seed: usize) {
    let n = (r.0 / 1.1).round() as usize;
    let w = r.0 * 2. / n as f32;
    for i in 0..n {
        let q = p + V((i as f32 + 0.5) * w - r.0, 0.);
        part(
            m,
            q,
            E,
            [0., 0.22, 0.],
            [w - 0.06, 0.16, r.1 * 2.],
            0x5c6468,
        );
        for (x, z) in [(-0.6, -0.8), (0.6, -0.8), (-0.6, 0.8), (0.6, 0.8)] {
            bar(
                m,
                pt(q + V(x, z), 0.15),
                pt(q + V(x, z + 0.14), 0.15),
                0.15,
                0.15,
                INK,
                8,
            );
        }
        let k = [0xa8acb0, 0xb8b4a8, 0x9ca4a8, 0xb0a498][(i + seed) % 4];
        let d = r.1 - 0.12;
        let e = w / 2. - 0.1;
        let v = |x: f32, y: f32, z: f32| pt(q + V(x, z), y);
        enamel(m, |m| {
            // One lower corner is cut to follow the belly of a jet.
            let s = [(-e, 0.32), (e, 0.32), (e, 1.7), (-e, 1.7)];
            m.quad(s.map(|(x, y)| v(x, y, d)), k, 1.);
            m.quad(s.map(|(x, y)| v(x, y, -d)), k, 1.);
            m.quad(
                [v(-e, 1.7, -d), v(e, 1.7, -d), v(e, 1.7, d), v(-e, 1.7, d)],
                k,
                1.05,
            );
            for x in [-e, e] {
                m.quad(
                    [v(x, 0.32, -d), v(x, 0.32, d), v(x, 1.7, d), v(x, 1.7, -d)],
                    k,
                    0.92,
                );
            }
            for x in [-e, 0., e] {
                part(m, q, E, [x, 1., d], [0.08, 1.4, 0.06], 0x6c7478);
                part(m, q, E, [x, 1.7, 0.], [0.07, 0.03, d * 2.], 0x6c7478);
            }
            part(m, q, E, [0., 1.02, d], [e * 2., 0.07, 0.06], 0x6c7478);
            if (i + seed) % 3 == 0 {
                part(
                    m,
                    q,
                    E,
                    [0., 1.35, d + 0.02],
                    [e * 1.5, 0.3, 0.04],
                    CASES[(i * 3 + seed) % 7],
                );
            }
        });
    }
}
/// Belt loader and ground power, 2.4 high.
fn power_cart(m: &mut Mesh, p: V, r: V) {
    inverter(m, p, r, 2.4);
    enamel(m, |m| {
        part(
            m,
            p,
            E,
            [0., 2.02, 0.],
            [r.0 * 2. + 0.03, 0.26, r.1 * 2. + 0.03],
            0xb85c34,
        )
    });
    let q = p + V(-r.0 - 0.5, 0.4);
    for i in 0..9 {
        let a = |i: i32| pt(q + V(0.4 * (i as f32 * 0.7).sin(), i as f32 * 0.42), 0.09);
        bar(m, a(i), a(i + 1), 0.09, 0.09, INK, 6);
    }
}
/// Ticket machines and a waiting pavilion, 2.4 high.
fn tickets(m: &mut Mesh, p: V, r: V) {
    part(
        m,
        p,
        E,
        [0., 0.06, 0.],
        [r.0 * 2., 0.12, r.1 * 2.],
        CONCRETE,
    );
    for i in 0..4 {
        let q = p + V(i as f32 * 0.94 - 1.41, 0.);
        enamel(m, |m| {
            part(
                m,
                q,
                E,
                [0., 1.05, 0.],
                [0.82, 1.9, r.1 * 2. - 0.7],
                [0x2c4a7c, 0x8c3440][i / 2],
            )
        });
        m.glow(|m| part(m, q, E, [0., 1.45, r.1 - 0.33], [0.5, 0.4, 0.04], 0x90b8c8));
        part(m, q, E, [0., 0.95, r.1 - 0.33], [0.5, 0.2, 0.06], INK);
    }
    part(m, p, E, [0., 2.27, 0.], [r.0 * 2., 0.26, r.1 * 2.], WHITE);
    part(m, p, E, [0., 2.27, r.1], [r.0 * 2. - 0.2, 0.36, 0.06], INK);
    say(m, p, E, [0., 2.27, r.1 + 0.06], "TICKETS", 0.05, 0xffb050);
}
/// Counter for people who reserved a compact. 3.2 high.
fn rentals(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    part(m, p, E, [0., 0.5, 0.], [w - 0.1, 1., d - 0.1], 0x9c8478);
    let start = m.0.len();
    part(m, p, E, [0., 1.5, 0.], [w - 0.2, 2.8, d - 0.2], 0xc8bca8);
    let q = p + V(0., r.1 - 0.1);
    part(m, q, E, [0., 1.75, 0.02], [w - 1., 1.3, 0.08], GLASS);
    m.glow(|m| part(m, q, E, [0.8, 1.7, 0.06], [2.2, 1.1, 0.04], 0xe0b878));
    for i in 0..5 {
        part(
            m,
            q,
            E,
            [i as f32 * 1.1 - 2.2, 1.75, 0.08],
            [0.08, 1.3, 0.06],
            0x4a525c,
        );
    }
    part(
        m,
        p - V(r.0 - 0.1, 0.),
        W,
        [0., 1.4, 0.02],
        [1.1, 2.2, 0.08],
        0x4a3a34,
    );
    part(m, p, E, [0., 3.08, 0.], [w + 0.2, 0.24, d + 0.3], 0x4a525c);
    part(m, p, E, [0., 3.85, 0.4], [w - 0.6, 1.2, 0.18], 0x2c3040);
    say(m, p, E, [0., 3.85, 0.54], "RENTALS", 0.11, 0xffb870);
    wolf::cutaway(m, start);
}
/// Welcome wall in the median, 2.4 high.
fn welcome(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    for (i, k) in [0xc79a6c, 0xb57f54, 0xd8b284, 0xa96d49]
        .into_iter()
        .enumerate()
    {
        part(
            m,
            p,
            E,
            [0.05 * (i as f32 * 2.1).sin(), 0.27 + i as f32 * 0.54, 0.],
            [w - 0.12, 0.54, d - 0.1 * (i % 2) as f32],
            k,
        );
    }
    part(m, p, E, [0., 2.28, 0.], [w, 0.24, d], 0xc0b8a8);
    part(
        m,
        p,
        E,
        [0., 1.24, r.1 + 0.02],
        [w - 0.7, 1.7, 0.1],
        0x2c3040,
    );
    say(m, p, E, [0., 1.7, r.1 + 0.1], "WELCOME TO", 0.06, 0xffd890);
    say(m, p, E, [0., 0.88, r.1 + 0.1], "MILE HIGH", 0.078, 0xfff0e0);
}
/// Shuttle vans and cars that stand along z.
fn upright(m: &mut Mesh, p: V, n: usize) {
    street::car(
        m,
        p,
        W * if p.0 > 0. { -1. } else { 1. },
        CARS[n % 7],
        0.,
        false,
    );
}
fn tower(m: &mut Mesh, q: V) {
    for (y, h, r) in [
        (0., 3., 3.),
        (3., 13., 1.7),
        (16., 1., 2.4),
        (17., 2.4, 3.),
        (19.4, 0.5, 3.4),
    ] {
        m.drum(q, y, h, r, if y == 17. { GLASS } else { 0xd8d2c4 }, 20);
    }
    rod(m, pt(q, 19.8), pt(q, 25.), 0.16, 0.05, 0xb03828, 6);
}
fn cover(m: &mut Mesh, layout: &[Cover]) {
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        let east = p.0 > 0.;
        let (w, d) = ((r.0 * 20.).round() as u32, (r.1 * 20.).round() as u32);
        match (k, w, d) {
            (22, 60, _) => plinth(m, p, r),
            (27, 520, _) => fade(m, p, r, |m| {
                let q = p + V(0., r.1);
                concourse(m, q, 52., 5.2, 17., "DENVER AIRPORT", 9.);
                peaks(m, p, V(26., 8.8), 5.1, 9., 6, 2);
                for (x, name) in [(-13., "LEVEL 5 ARRIVALS"), (20.4, "DEPARTURES")] {
                    part(
                        m,
                        q,
                        E,
                        [x, 4., 2.4],
                        [name.len() as f32 * 0.52 + 0.6, 1., 0.16],
                        GREEN,
                    );
                    say(m, q, E, [x, 4., 2.52], name, 0.08, 0xfff4e0);
                }
            }),
            (28, ..) if east => fade(m, p, r, |m| garage(m, p, r)),
            (28, ..) => fade(m, p, r, |m| hotel(m, p, r)),
            (26, 300, _) if east => jet(m, p, r, true),
            (26, 300, _) => {
                for (s, name) in [(-1., "A LINE"), (1., "UNION STATION")] {
                    railcar(
                        m,
                        p + V(s * r.0 / 2., 0.),
                        V(r.0 / 2. - 0.12, r.1 - 0.05),
                        name,
                    );
                }
            }
            (22, 30, _) if p.1 < 0. => gargoyle(m, p, r),
            (22, 30, _) => hatch(m, p, r),
            (25, 84, _) => {
                let (name, stripe) = [
                    ("PIKES PEAK", 0x5c3c84),
                    ("MT ELBERT", 0x8c3440),
                    ("LONGS PEAK", 0x2c6c54),
                ][(i + usize::from(east)) % 3];
                shuttle(m, p, r, name, stripe);
            }
            (24, 90, _) => welcome(m, p, r),
            (23, 90, _) if east || p.0 == 0. || p.1 < -40. => freight(m, p, r, i),
            (23, 90, _) => solar(m, p, r, 1.7),
            (22, 50, _) => barriers(m, p, r.0 * 2.),
            (22, 36, _) => luggage(m, p, r, i),
            (24, 50, _) => {
                let name = match (east, p.1 > 0., p.0.abs() > 40.) {
                    (true, true, _) => "RENTAL BUS",
                    (false, true, _) => "PHONE LOT",
                    (true, _, true) => "GARAGE",
                    (false, _, true) => "HOTEL",
                    (true, ..) => "PARKING LOTS",
                    _ => "DOWNTOWN",
                };
                stop(m, p, r, name);
            }
            (22, 32, _) => boulders(m, p, r),
            (22, 8, _) => guard(m, p, r),
            (23, 20, 46) => upright(m, p, i),
            (23, 70, _) => baggage(m, p, r, i),
            (24, 40, _) if east => engine(m, p, r),
            (24, 40, _) => tickets(m, p, r),
            (24, 22, _) if east && p.1 > -20. => power_cart(m, p, r),
            (24, 22, _) => inverter(m, p, r, 2.4),
            (25, 56, _) if east => rentals(m, p, r),
            (25, 56, _) => taco_truck(m, p, r.0 * 2., r.1 * 2.),
            _ => {}
        }
    }
}
/// What stands past the line, seen across it.
fn beyond(m: &mut Mesh) {
    // Gates and tower across the northern apron, one more jet by each.
    for (x, w) in [(-46., 50.), (22., 54.)] {
        let q = V(x, -72.);
        concourse(m, q, w, 6., 8., "GATES", 8.);
        part(m, q, E, [0., 6.2, -4.], [w + 1., 0.5, 9.], 0xd8d2c4);
    }
    tower(m, V(62., -66.));
    for (x, z) in [(-30., -61.), (34., -61.)] {
        jet(m, V(x, z), V(14., 1.8), false);
        for s in [-1., 1.] {
            engine(m, V(x - 1.6, z + s * 4.6), V(1.8, 0.9));
        }
    }
    jet(m, V(98., 8.), V(15., 1.8), false);
    for s in [-1., 1.] {
        engine(m, V(96., 8. + s * 4.7), V(2., 0.9));
    }
    for i in 0..6 {
        freight(
            m,
            V(84. + (i % 2) as f32 * 11., -46. + (i / 2) as f32 * 6.),
            V(4.5, 1.2),
            i,
        );
    }
    // More solar past the farm.
    for i in 0..4 {
        for j in 0..2 {
            let z = [-7.8, -3.4, 12.6, 17.4][i];
            solar(m, V(-84. - j as f32 * 11., z), V(4.5, 1.2), 1.7);
        }
    }
    for i in 0..7 {
        let x = -36. - i as f32 * 12.;
        rod(
            m,
            pt(V(x, 1.2), 0.),
            pt(V(x, 1.2), 6.4),
            0.14,
            0.1,
            0x4a525c,
            6,
        );
        rod(
            m,
            pt(V(x, 1.2), 6.),
            pt(V(x, 3.8), 6.),
            0.06,
            0.05,
            0x4a525c,
            5,
        );
    }
    rod(
        m,
        pt(V(-112., 4.), 5.75),
        pt(V(-34., 4.), 5.75),
        0.02,
        0.02,
        INK,
        3,
    );
    // Bison own the south.
    for (x, z, a, s) in [
        (-30., 60., 0.5, 1.),
        (-25., 63., 2.8, 0.95),
        (-34., 65., 0.2, 1.05),
        (-27., 57.6, 1.4, 0.55),
        (28., 60., 3.4, 1.05),
        (34., 63.5, 2.6, 1.),
        (-84., 40., 0.4, 1.),
        (-88., 45., 5.6, 1.),
        (86., 38., 3., 1.),
        (-71.5, 41.5, 0.9, 0.95),
        (73.6, 43.6, 2.5, 0.9),
    ] {
        put(m, V(x, z), 0., a, s, |t| bison(t, 0x3c2a20, 0x6a4a30));
    }
    for s in [-1., 1.] {
        for i in 0..=30 {
            let q = V(s * (19.6 + i as f32 * 3.), 55.6);
            rod(m, pt(q, 0.), pt(q, 1.1), 0.07, 0.06, 0x6a4e39, 5);
        }
        for y in [0.45, 0.75, 1.02] {
            rod(
                m,
                pt(V(s * 19.6, 55.6), y),
                pt(V(s * 110., 55.6), y),
                0.018,
                0.018,
                STEEL,
                3,
            );
        }
    }
}
fn furniture(m: &mut Mesh) {
    gantry(
        m,
        V(-13., 29.8),
        11.,
        6.2,
        &[
            (-2.6, 4.9, &["I-70", "DENVER"]),
            (2.6, 4.9, &["E-470", "BOULDER"]),
        ],
    );
    gantry(
        m,
        V(13., 29.8),
        11.,
        6.2,
        &[
            (-2.6, 4.9, &["TERMINAL", "WEST"]),
            (2.6, 4.9, &["TERMINAL", "EAST"]),
        ],
    );
    gantry(
        m,
        V(-37.5, -20.2),
        9.,
        6.,
        &[(0., 6.6, &["HOTEL", "TRAINS"])],
    );
    gantry(
        m,
        V(41., -20.2),
        9.,
        6.,
        &[(0., 6.6, &["PARKING", "RETURNS"])],
    );
    for (x, z, f) in [
        (-9., -11.4, W),
        (9., -11.4, W),
        (-32., -11.6, W),
        (32., -11.6, W),
        (56., -11.6, W),
        (-56., -11.6, W),
        (-19., 8., E),
        (19., 8., E),
        (-8.6, 30.6, E),
        (8.6, 30.6, E),
        (-19.4, 47., E),
        (19.4, 47., E),
        (-46., 40.6, E),
        (47., 41., E),
        (-31., 19.8, W),
        (57., 19.8, W),
        (-66., 28.4, W),
        (66., 28.4, W),
    ] {
        mast(m, V(x, z), f);
    }
    for (x, z) in [
        (-7., 2.),
        (7., 7.),
        (13.2, -22.6),
        (-12.8, -21.6),
        (24., 6.4),
        (-25., 2.4),
        (26., 47.),
        (-26., 47.),
        (55., -21.6),
        (-54., -21.6),
        (3.4, 14.),
    ] {
        spill(m, V(x, z), 9);
    }
    // Trail of lost cases between the lots and the kerb.
    for i in 0..26 {
        let f = i as f32;
        let q = V(
            (f * 0.7549).fract() * 140. - 70.,
            [-22.6, -10.6, 28.9, 41.2, -27.6][i % 5],
        );
        suitcase(m, q, 0.04, E.rot(f), [0.8, 0.3, 0.55], CASES[i % 7]);
    }
    for (x, z) in [
        (26., -5.),
        (34., -4.6),
        (62., -4.4),
        (62., 9.8),
        (32., 9.6),
        (39., 9.4),
        (52., 9.6),
        (30.6, -36.),
        (-30.6, -36.),
        (29., -41.4),
        (-29., -41.4),
        (8.6, 27.),
        (-8.6, 21.),
    ] {
        cone(m, V(x, z));
    }
    // Buffer stop at the end of the line, and the station's name.
    part(m, V(-31.4, 4.), E, [0., 0.7, 0.], [0.5, 0.3, 2.6], 0xb03828);
    for z in [-1., 1.] {
        part(
            m,
            V(-31.2, 4. + z),
            E,
            [0., 0.4, 0.],
            [0.9, 0.8, 0.2],
            STEEL,
        );
    }
    for x in [-60., -36.] {
        for s in [-1.6, 1.6] {
            rod(
                m,
                pt(V(x + s, 10.2), 0.),
                pt(V(x + s, 10.2), 2.9),
                0.07,
                0.07,
                0x4a525c,
                6,
            );
        }
        part(m, V(x, 10.2), E, [0., 2.6, 0.], [5.4, 0.7, 0.12], 0x2c4a7c);
        say(m, V(x, 10.2), E, [0., 2.6, 0.1], "AIRPORT", 0.085, 0xf4f0e4);
    }
    // Windsock by the jet.
    let q = V(72.6, 12.4);
    rod(m, pt(q, 0.), pt(q, 5.), 0.08, 0.06, 0xd8d2c4, 6);
    for i in 0..5 {
        let a = |i: usize| {
            pt(
                q + V(i as f32 * 0.42, i as f32 * 0.1),
                4.9 - 0.02 * (i * i) as f32,
            )
        };
        bar(
            m,
            a(i),
            a(i + 1),
            0.34 - 0.04 * i as f32,
            0.3 - 0.04 * i as f32,
            [0xc85c2c, WHITE][i % 2],
            10,
        );
    }
}
fn crowd(m: &mut Mesh) {
    let who = [DENIM, PARKA, TWEED, COP, PLUM];
    let acts = [Act::Wait, Act::Hip, Act::Lean];
    for (i, (x, z, d)) in [
        (-11., -22.9, E),
        (-3.6, -23., V(0.3, 1.)),
        (9.6, -22.9, V(-0.6, 0.8)),
        (19., -23., V(0.4, 1.)),
        (-19.4, -22.9, V(1., 0.4)),
        (-44., -27.4, V(0.2, 1.)),
        (-55., -27., V(-0.6, 1.)),
        (44., -27.6, V(0.6, 1.)),
        (57., -27.4, V(-1., 0.3)),
        (-38., 7.6, V(0., -1.)),
        (-52., 7.8, V(0.4, -1.)),
        (-57., 9.4, V(1., 0.)),
        (-34., 8.4, V(-1., 0.2)),
        (-59.4, 36.6, V(0., -1.)),
        (-61.6, 36.8, V(0.2, -1.)),
        (58.6, 36.8, V(0.1, -1.)),
        (61., 36.7, V(-0.3, -1.)),
        (-36., 29.6, V(0.6, 1.)),
        (37., 29.7, V(-0.4, 1.)),
    ]
    .into_iter()
    .enumerate()
    {
        person(m, V(x, z), 0.04, d, who[i % 5], acts[i % 3], 0.);
        if i % 3 != 1 {
            suitcase(
                m,
                V(x + 0.8, z + 0.1),
                0.04,
                d,
                [0.36, 0.8, 0.5],
                CASES[i % 7],
            );
        }
    }
    // Marshaller with lit wands in front of the jet.
    let q = V(29.4, 1.8);
    person(m, q, 0., V(1., 0.1), COP, Act::Argue, 0.);
    m.glow(|m| {
        for s in [-0.42, 0.42] {
            bar(
                m,
                pt(q + V(0.4, s), 1.7),
                pt(q + V(0.5, s * 1.3), 2.3),
                0.05,
                0.05,
                0xff7030,
                6,
            );
        }
    });
    lizard(m, V(-20.6, -20.8), V(-0.4, 1.));
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    land(m, layout);
    cover(m, layout);
    mustang(m, HORSE, 1.2, E * -1.);
    furniture(m);
    crowd(m);
    beyond(m);
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    stare(m, lights, HORSE, 1.2, E * -1., t);
    // Beacon under the jet and strobes at its wing tips.
    let on = (t * 1.1).fract() < 0.12;
    if on {
        lights.push(light(V(47., 6.6), 1.4, 9., 0xff3020, 22.));
    }
    m.glow(|m| {
        for (z, k) in [(-7.6, 0x30ff60), (15.6, 0xff3020)] {
            let k = if (t * 0.9).fract() < 0.1 { 0xffffff } else { k };
            ball(m, pt(V(51.4, z), 2.95), 0.14, k);
        }
        ball(
            m,
            pt(V(62., -66.), 25.),
            0.3,
            if (t * 0.7).fract() < 0.5 {
                0xff3020
            } else {
                0x501410
            },
        );
        // Lights chase along the taxiway.
        for i in 0..24 {
            let q = V(-90. + i as f32 * 8., -54.);
            let lit = (t * 6. - i as f32).rem_euclid(24.) < 2.;
            if lit {
                part(m, q, E, [0., 0.2, 0.], [0.34, 0.24, 0.34], 0xffffff);
            }
        }
    });
    wildlife(
        m,
        t,
        &[(V(4., 34.), 14.)],
        &[(9., 2.6), (30., 2.1), (49.6, 3.)],
        90.,
        &BURROWS[..5],
    );
}
#[test]
fn huge_airport_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 0.05);
    println!("airport huge live {}", m.0.len() / 18);
    assert!(m.0.len() / 18 <= 2000);
    m.clear();
    let s = State {
        level: Level::Airport,
        hill: true,
        ..Default::default()
    };
    build(&mut m, &s.plan().0);
    println!("airport huge {} models {}", m.0.len() / 18, m.1.len());
    assert!(m.0.len() / 18 < 300_000);
}
