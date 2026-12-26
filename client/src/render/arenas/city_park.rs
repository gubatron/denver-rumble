use super::denver::lettering;
use super::*;
use std::f32::consts::{PI, TAU};

pub(super) const STUCCO: u32 = 0xecd9b4;
pub(super) const TRIM: u32 = 0xfff0d2;
pub(super) const TILE: u32 = 0xb9502f;
pub(super) const PATH: u32 = 0xd9bd8e;
pub(super) const PLANK: u32 = 0xbb8851;
pub(super) const WATER_BLUE: u32 = 0x428c9c;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const LIT: u32 = 0xffb038;
pub(super) const SLATE: u32 = 0x4c5f6b;
/// Where the pavilion and the bandstand stand, on the north shore.
pub(super) const HALL: V = V(-2., -25.6);
pub(super) const STAND: V = V(21., -28.6);
pub(super) const FOUNTAIN: V = V(0., -11.);

pub(super) const ARENA: Arena = Arena {
    area: "Ferril Lake, Denver",
    focus: V(-11.8, -32.6),
    reach: 34.,
    ground: 0x77aa52,
    env,
    signs: &[
        (-2., -22.5, 4., 15., 0xffb45c),
        (-12., -22.5, 3., 10., 0xffb45c),
        (8., -22.5, 3., 10., 0xffb45c),
        (21., -23.5, 4., 12., 0xffc070),
        (0., 6., 4.5, 12., 0xffb768),
        (-12., 9., 4., 11., 0xffb768),
        (12., 9., 4., 11., 0xffb768),
    ],
    build,
    live,
};
/// The last sun of a Sunday in July, with the lights just on.
pub(super) fn env() -> Env {
    Env {
        sun: light::toward(-0.85, 0.78, 0.5),
        sun_color: [5.4, 3.3, 2.0],
        sky: [0.52, 0.55, 0.98],
        ground: [0.27, 0.24, 0.17],
        backdrop: [0.03, 0.025, 0.04],
        exposure: 0.72,
        wet: 0.,
        lamps: 1.1,
        haze: 0.,
        tints: [[0.98, 0.97, 1.09], [1.06, 1.0, 0.93]],
    }
}
/// A point on a wall: `o` is its origin, `d` runs along it, `out` leaves it.
pub(super) fn on(o: Pt, d: V, u: f32, h: f32, out: f32) -> Pt {
    plus(o, pt(d * u + V(-d.1, d.0) * out, h))
}
pub(super) fn hash(i: i32) -> f32 {
    ((i as f32 * 12.9898).sin() * 43758.547).rem_euclid(1.)
}
/// Clay tiles: every column of the slope from eave `a..b` to ridge `d..c` bulges.
pub(super) fn tiles(m: &mut Mesh, [a, b, c, d]: [Pt; 4], n: usize, k: u32) {
    let mix = |p: Pt, q: Pt, t: f32| -> Pt { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t) };
    for i in 0..n {
        let t = |j: f32| (i as f32 + j) / n as f32;
        let (e0, e1, r0, r1) = (
            mix(a, b, t(0.)),
            mix(a, b, t(1.)),
            mix(d, c, t(0.)),
            mix(d, c, t(1.)),
        );
        let up = [0., 0.09, 0.];
        let (e, r) = (plus(mix(e0, e1, 0.5), up), plus(mix(r0, r1, 0.5), up));
        let s = 0.86 + 0.2 * hash(i as i32 + n as i32);
        m.quad([e0, e, r, r0], k, s);
        m.quad([e, e1, r1, r], k, s * 0.93);
    }
}
/// Hipped roof over a `w` by `d` box, its ridge along x. Square boxes get a point.
pub(super) fn hip(m: &mut Mesh, q: V, w: f32, d: f32, y: f32, rise: f32, k: u32) {
    let (a, b) = (w / 2., d / 2.);
    let r = (a - b).max(0.);
    let e = |x: f32, z: f32| pt(q + V(x, z), y);
    let (l, t) = (pt(q + V(-r, 0.), y + rise), pt(q + V(r, 0.), y + rise));
    let n = |s: f32| (s * 2.2) as usize;
    tiles(m, [e(-a, b), e(a, b), t, l], n(w), k);
    tiles(m, [e(a, -b), e(-a, -b), l, t], n(w), k);
    tiles(m, [e(-a, -b), e(-a, b), l, l], n(d), k);
    tiles(m, [e(a, b), e(a, -b), t, t], n(d), k);
    if r > 0. {
        m.bx(pt(q, y + rise + 0.05), [2. * r + 0.2, 0.2, 0.22], 0x97402a);
    }
}
/// Round-headed opening with a molded surround. `o` is the middle of its sill.
pub(super) fn arch(m: &mut Mesh, o: Pt, d: V, w: f32, spring: f32, fill: u32, trim: u32) {
    let r = w / 2.;
    // Lamplight behind old glass, not a spotlight.
    let shade = if fill == LIT { 0.62 } else { 1. };
    m.quad(
        [
            on(o, d, -r, 0., 0.03),
            on(o, d, r, 0., 0.03),
            on(o, d, r, spring, 0.03),
            on(o, d, -r, spring, 0.03),
        ],
        fill,
        shade,
    );
    let v = |i: i32, r: f32, out: f32| {
        let v = V(r, 0.).rot(PI * i as f32 / 12.);
        on(o, d, v.0, spring + v.1, out)
    };
    for i in 0..12 {
        m.tri(
            on(o, d, 0., spring, 0.03),
            v(i, r, 0.03),
            v(i + 1, r, 0.03),
            fill,
            shade,
        );
        let big = r + 0.17;
        m.quad(
            [
                v(i, r, 0.2),
                v(i + 1, r, 0.2),
                v(i + 1, big, 0.2),
                v(i, big, 0.2),
            ],
            trim,
            1.,
        );
        m.quad(
            [
                v(i, big, 0.),
                v(i + 1, big, 0.),
                v(i + 1, big, 0.2),
                v(i, big, 0.2),
            ],
            trim,
            0.9,
        );
        m.quad(
            [v(i, r, 0.), v(i + 1, r, 0.), v(i + 1, r, 0.2), v(i, r, 0.2)],
            trim,
            0.7,
        );
    }
    for s in [-1., 1.] {
        m.oriented(
            on(o, d, s * (r + 0.08), spring / 2., 0.1),
            [0.18, spring, 0.2],
            trim,
            d,
        );
        m.oriented(
            on(o, d, s * (r + 0.08), spring, 0.12),
            [0.3, 0.13, 0.3],
            trim,
            d,
        );
    }
    m.oriented(
        on(o, d, 0., spring / 2. + r / 2., 0.06),
        [0.07, spring + r, 0.07],
        0x5d4634,
        d,
    );
    m.oriented(on(o, d, 0., spring, 0.06), [w, 0.08, 0.07], 0x5d4634, d);
}
/// A row of small glazed tiles, the pavilion's one splash of color.
pub(super) fn majolica(m: &mut Mesh, o: Pt, d: V, w: f32) {
    let n = (w / 0.3) as i32;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 * w - w / 2.;
        m.oriented(
            on(o, d, u, 0., 0.04),
            [0.24, 0.26, 0.09],
            [0x1f7f93, 0xe9a72f, 0x2f5fa8, 0xc8452f][i as usize % 4],
            d,
        );
    }
}
pub(super) fn balustrade(m: &mut Mesh, a: V, b: V, y: f32) {
    let (d, l) = ((b - a).unit(), (b - a).len());
    let mid = (a + b) * 0.5;
    m.oriented(pt(mid, y + 0.72), [l, 0.13, 0.26], TRIM, d);
    m.oriented(pt(mid, y + 0.07), [l, 0.14, 0.26], TRIM, d);
    for i in 0..(l / 0.42) as i32 {
        m.oriented(
            pt(a + d * (0.21 + i as f32 * 0.42), y + 0.4),
            [0.12, 0.55, 0.1],
            STUCCO,
            d,
        );
    }
}
pub(super) fn pavilion(m: &mut Mesh, hall: V, terrace: bool) {
    const E: V = V(1., 0.);
    const W: V = V(0., 1.);
    let at = |x: f32, y: f32, z: f32| [hall.0 + x, y, hall.1 + z];
    if terrace {
        // Terrace and the steps down to the water.
        m.bx(at(0., 0.3, -2.2), [35., 0.6, 9.4], 0xd8c4a0);
        for i in 0..4 {
            m.bx(
                at(0., 0.07 + 0.13 * i as f32, 3.2 - 0.32 * i as f32),
                [11., 0.14, 0.9],
                TRIM,
            );
        }
        for s in [-1., 1.] {
            balustrade(m, hall + V(s * 5.9, 2.2), hall + V(s * 17.2, 2.2), 0.6);
            for x in [5.7, 11.5, 17.3] {
                m.rigid(at(s * x, 0.6, 2.2), |m| {
                    m.bx(at(s * x, 1.05, 2.2), [0.42, 1., 0.42], STUCCO);
                    m.drum(hall + V(s * x, 2.2), 1.55, 0.3, 0.3, 0xb5573a, 10);
                    for i in 0..5 {
                        let v = V(0.17, 0.).rot(i as f32 * 1.26);
                        m.oriented(
                            pt(hall + V(s * x, 2.2) + v, 2.),
                            [0.2, 0.42, 0.2],
                            [0x558b44, 0xd8436b][i % 2],
                            v.unit(),
                        );
                    }
                });
            }
        }
    } else {
        // Footings where the building stands on open ground.
        m.bx(at(0., 0.33, -3.2), [10.8, 0.66, 6.8], 0xd8c4a0);
        for s in [-1., 1.] {
            m.bx(at(s * 6.9, 0.33, -2.2), [3.6, 0.66, 3.9], 0xd8c4a0);
            m.bx(at(s * 12.6, 0.33, -3.), [8.8, 0.66, 5.8], 0xd8c4a0);
        }
    }
    for s in [-1., 1.] {
        // Low wings with their arcades.
        m.bx(at(s * 12.6, 2.5, -3.), [8.6, 3.9, 5.6], STUCCO);
        for (y, h) in [(0.8, 0.4), (4.35, 0.3)] {
            m.bx(at(s * 12.6, y, -3.), [8.8, h, 5.8], TRIM);
        }
        hip(m, hall + V(s * 12.6, -3.), 9.4, 6.4, 4.5, 1.2, TILE);
        for x in [-2.7, 0., 2.7] {
            arch(m, at(s * 12.6 + x, 0.65, -0.2), E, 1.75, 1.75, LIT, TRIM);
            majolica(m, at(s * 12.6 + x, 3.95, -0.2), E, 1.7);
        }
        // Towers: tiled bands, an open lookout and a pointed roof.
        let q = s * 6.9;
        m.bx(at(q, 5.3, -2.2), [3.3, 9.6, 3.6], STUCCO);
        m.bx(at(q, 0.9, -2.2), [3.6, 0.6, 3.9], TRIM);
        m.bx(at(q, 8.05, -2.2), [3.6, 0.25, 3.9], TRIM);
        m.bx(at(q, 10.15, -2.2), [3.8, 0.35, 4.1], TRIM);
        m.bx(at(q, 11.35, -2.2), [2.9, 2.1, 3.2], STUCCO);
        m.bx(at(q, 12.5, -2.2), [3.5, 0.28, 3.8], TRIM);
        hip(m, hall + V(q, -2.2), 4., 4.3, 12.62, 1.7, TILE);
        m.drum(hall + V(q, -2.2), 14.3, 0.95, 0.05, 0xffbc27, 6);
        m.drum(hall + V(q, -2.2), 14.45, 0.26, 0.17, 0xffbc27, 8);
        for (o, d, w) in [(at(q, 0., -0.4), E, 3.3), (at(q - 1.65, 0., -2.2), W, 3.6)] {
            majolica(m, plus(o, [0., 1.38, 0.]), d, w - 0.1);
            majolica(m, plus(o, [0., 8.4, 0.]), d, w - 0.1);
            arch(m, plus(o, [0., 1.7, 0.]), d, 1.2, 1.5, GLASS, TRIM);
            arch(m, plus(o, [0., 5., 0.]), d, 1.05, 1.5, LIT, TRIM);
            m.oriented(on(o, d, 0., 4.85, 0.3), [1.7, 0.16, 0.6], TRIM, d);
            for u in [-0.72, 0.72] {
                arch(
                    m,
                    plus(on(o, d, u, 10.45, -0.2), [0.; 3]),
                    d,
                    0.85,
                    1.05,
                    LIT,
                    TRIM,
                );
            }
        }
    }
    // Two-storey hall between them.
    m.bx(at(0., 4.35, -3.2), [10.6, 7.6, 6.6], STUCCO);
    for (y, h) in [(0.85, 0.5), (8.05, 0.35)] {
        m.bx(at(0., y, -3.2), [10.8, h, 6.85], TRIM);
    }
    hip(m, hall + V(0., -3.2), 11.4, 7.6, 8.2, 2., TILE);
    for i in -2..=2 {
        let x = i as f32 * 2.02;
        arch(m, at(x, 0.65, 0.1), E, 1.45, 1.75, LIT, TRIM);
        arch(m, at(x, 5.55, 0.1), E, 1.15, 1.15, LIT, TRIM);
        m.bx(at(x, 5.48, 0.3), [1.6, 0.13, 0.5], TRIM);
        majolica(m, at(x, 7.55, 0.1), E, 1.5);
        for e in [-0.5, 0.5] {
            m.bx(at(x + e, 8.15, 0.32), [0.18, 0.22, 0.5], 0x6a4e39);
        }
    }
    m.bx(at(0., 4.3, 0.22), [9.9, 1.75, 0.3], 0x17404a);
    for y in [3.38, 5.22] {
        m.bx(at(0., y, 0.3), [10.2, 0.14, 0.5], TRIM);
    }
    lettering(m, at(0., 4.3, 0.42), E, "CITY PARK", 0.122, 0xffd98c);
    // Flagpole on the ridge.
    m.drum(hall + V(0., -3.2), 10.2, 3.4, 0.05, 0xf4f0e4, 6);
}
pub(super) fn bandstand(m: &mut Mesh, stand: V, pier: bool) {
    let rim = |i: i32, r: f32| stand + V(r, 0.).rot(TAU * (i as f32 + 0.5) / 8.);
    for i in 0..8 {
        let (a, b) = (rim(i, 5.4), rim(i + 1, 5.4));
        m.quad([pt(a, 0.), pt(b, 0.), pt(b, 1.1), pt(a, 1.1)], 0xb7a68c, 1.);
        m.tri(pt(stand, 1.1), pt(a, 1.1), pt(b, 1.1), PLANK, 1.);
        let mid = (a + b) * 0.5;
        m.oriented(pt(mid, 1.1), [4.2, 0.18, 0.3], TRIM, (b - a).unit());
        // Column, slate roof and its fascia, then the lantern on top.
        let c = rim(i, 4.9);
        m.drum(c, 1.1, 3.7, 0.17, TRIM, 10);
        m.bx(pt(c, 1.3), [0.55, 0.4, 0.55], TRIM);
        m.bx(pt(c, 4.7), [0.55, 0.22, 0.55], TRIM);
        let (a, b) = (rim(i, 5.7), rim(i + 1, 5.7));
        let (c, d) = (rim(i, 1.3), rim(i + 1, 1.3));
        m.quad(
            [pt(a, 4.75), pt(b, 4.75), pt(b, 5.15), pt(a, 5.15)],
            TRIM,
            1.,
        );
        tiles(
            m,
            [pt(a, 5.15), pt(b, 5.15), pt(d, 7.3), pt(c, 7.3)],
            11,
            SLATE,
        );
        m.quad([pt(c, 7.3), pt(d, 7.3), pt(d, 8.), pt(c, 8.)], LIT, 1.);
        let (e, f) = (rim(i, 1.6), rim(i + 1, 1.6));
        m.tri(pt(e, 8.), pt(f, 8.), pt(stand, 9.2), SLATE, 1.);
        for j in 0..6 {
            let p = a + (b - a) * (j as f32 / 6.);
            m.glow(|m| m.bx(pt(p, 4.68), [0.15; 3], 0xffe0a0));
        }
    }
    m.drum(stand, 9.1, 0.8, 0.05, 0xffbc27, 6);
    let z = stand.1 + 5.45;
    m.bx([stand.0, 5.75, z], [9.6, 1.5, 0.2], 0x3a1f4e);
    m.bx([stand.0, 5.0, z], [9.8, 0.1, 0.3], 0xffbc27);
    lettering(
        m,
        [stand.0, 5.75, z + 0.13],
        V(1., 0.),
        "CITY PARK JAZZ",
        0.108,
        0xffce7c,
    );
    // The band went to find cover. Their instruments stayed.
    let q = stand + V(-2.2, 3.);
    m.rigid(pt(q, 1.1), |m| {
        m.bx(pt(q, 1.95), [1.9, 0.35, 1.4], 0x15161c);
        m.oriented(
            pt(q + V(0., -0.4), 2.5),
            [1.8, 0.07, 1.],
            0x15161c,
            V(1., 0.),
        );
        m.bx(pt(q + V(0., 0.75), 1.92), [1.7, 0.12, 0.3], 0xf6f2e6);
        for (x, z) in [(-0.8, 0.5), (0.8, 0.5), (0., -0.5)] {
            m.bx(pt(q + V(x, z), 1.45), [0.12, 0.7, 0.12], 0x15161c);
        }
        bird(m, q - V(0., 0.2), 2.13, V(-0.5, 0.86), false, None);
    });
    let q = stand + V(1.8, 2.8);
    m.rigid(pt(q, 1.1), |m| {
        m.drum(q, 1.2, 0.75, 0.5, 0xb9262c, 14);
        for (x, z, h, r) in [
            (-0.7, 0.4, 0.55, 0.26),
            (0.65, 0.4, 0.6, 0.3),
            (0., 0.85, 0.5, 0.24),
        ] {
            m.drum(q + V(x, z), 1.2, h, r, 0xb9262c, 10);
            m.drum(q + V(x * 1.5, z - 0.6), 2.35, 0.03, 0.36, 0xffbc27, 12);
            m.drum(q + V(x * 1.5, z - 0.6), 1.2, 1.15, 0.03, 0x99aebb, 5);
        }
    });
    if !pier {
        return;
    }
    // The pier runs out over the water.
    for j in 0..16 {
        let z = stand.1 + 5.2 + j as f32 * 0.42;
        m.line(
            V(stand.0 - 1.6, z),
            V(stand.0 + 1.6, z),
            0.046,
            0.38,
            if j % 3 == 0 { 0xe4a566 } else { PLANK },
        );
    }
}
/// The museum looks west over the lake, as it really does.
pub(super) fn museum(m: &mut Mesh, V(x, z0): V, alone: bool) {
    let d = V(0., 1.);
    let b = |m: &mut Mesh, z: f32, w: f32, h: f32, dep: f32, k: u32| {
        m.bx([x + dep / 2., h / 2., z], [dep, h, w], k);
        m.bx([x + dep / 2., h, z], [dep + 0.3, 0.35, w + 0.3], TRIM);
        m.bx(
            [x + dep / 2., 0.4, z],
            [dep + 0.24, 0.8, w + 0.24],
            0xa89a86,
        );
    };
    for s in [-1., 1.] {
        b(m, z0 + s * 14., 13., 6.2, 11., 0xbda384);
        for i in -2..=2 {
            let o = [x, 0., z0 + s * 14. + i as f32 * 2.4];
            m.oriented(on(o, d, 0., 3.2, 0.03), [1.35, 3.8, 0.12], GLASS, d);
            for u in [-0.75, 0.75] {
                m.oriented(on(o, d, u, 3.2, 0.12), [0.16, 4.1, 0.26], TRIM, d);
            }
            m.oriented(on(o, d, 0., 5.35, 0.14), [1.9, 0.25, 0.35], TRIM, d);
            m.oriented(on(o, d, 0., 3.4, 0.1), [1.35, 0.4, 0.14], 0xa0a7aa, d);
        }
        if alone {
            b(m, z0 + s * 24.5, 8., 4.4, 9., 0xc49474);
        }
    }
    b(m, z0, 15., 9.4, 13., 0xcdb591);
    // Glass atrium in front, with the T. rex that greets every school group.
    m.bx([x - 0.7, 3.4, z0], [1.6, 6.8, 11.4], GLASS);
    for i in -6..=6 {
        m.bx(
            [x - 1.52, 3.4, z0 + i as f32 * 0.95],
            [0.1, 6.9, 0.1],
            0xa0a7aa,
        );
    }
    for y in [1.4, 2.8, 4.2, 5.6, 6.9] {
        m.bx([x - 1.52, y, z0], [0.12, 0.1, 11.5], 0xa0a7aa);
    }
    m.oriented([x - 0.1, 8.1, z0], [14.6, 1.5, 0.3], 0x23302f, d);
    lettering(
        m,
        [x - 0.3, 8.1, z0],
        d,
        "NATURE & SCIENCE",
        0.142,
        0xffe6b0,
    );
    // Skull, jaw, spine, ribs, legs and tail, as strokes from tail to snout.
    let mut bone = |a: (f32, f32), b: (f32, f32), w: f32| {
        let d = V(b.0 - a.0, b.1 - a.1).unit();
        let n = V(-d.1, d.0) * (w / 2.);
        let p = |q: (f32, f32), s: f32| [x - 1.72, q.1 + n.1 * s, z0 + q.0 + n.0 * s];
        m.quad([p(a, 1.), p(b, 1.), p(b, -1.), p(a, -1.)], 0xffebcc, 1.);
    };
    let spine = [
        (5., 3.3),
        (3.6, 3.1),
        (2.2, 3.2),
        (0.9, 3.6),
        (-0.6, 4.0),
        (-1.7, 4.6),
        (-2.3, 5.4),
    ];
    for (i, s) in spine.windows(2).enumerate() {
        bone(s[0], s[1], 0.12 + 0.05 * i as f32);
    }
    for (a, b, w) in [
        ((-2.1, 5.7), (-4., 5.45), 0.75),
        ((-2.3, 5.1), (-3.8, 4.7), 0.24),
        ((-1.3, 3.9), (-1.9, 3.3), 0.13),
        ((-1.9, 3.3), (-2.3, 3.5), 0.1),
        ((0.9, 3.5), (0.1, 2.2), 0.42),
        ((0.1, 2.2), (0.9, 1.3), 0.26),
        ((0.9, 1.3), (0.6, 0.5), 0.2),
        ((0.8, 0.55), (-0.4, 0.5), 0.2),
        ((1.2, 3.4), (1.8, 2.1), 0.36),
        ((1.8, 2.1), (2.5, 1.3), 0.22),
        ((2.5, 1.3), (2.2, 0.5), 0.18),
        ((2.4, 0.55), (1.3, 0.5), 0.18),
    ] {
        bone(a, b, w);
    }
    for i in 0..6 {
        let z = -1.2 + i as f32 * 0.33;
        bone(
            (z, 4. - 0.1 * i as f32),
            (z + 0.25, 2.75 + 0.06 * i as f32),
            0.1,
        );
    }
    // Roofs: gravel, plant rooms, skylights and the planetarium's dome.
    for (z, w, h, dep) in [
        (0., 14.2, 9.6, 12.),
        (14., 12.2, 6.4, 10.),
        (-14., 12.2, 6.4, 10.),
        (24.5, 7.2, 4.6, 8.),
        (-24.5, 7.2, 4.6, 8.),
    ] {
        if !alone && f32::abs(z) > 20. {
            continue;
        }
        let z = z0 + z;
        let c = x + dep / 2. + 0.4;
        m.bx([c, h, z], [dep, 0.05, w], 0x8f8478);
        for i in 0..4 {
            m.bx(
                [c - dep * 0.22, h + 0.12, z + (i as f32 - 1.5) * w * 0.2],
                [1.6, 0.24, 1.1],
                GLASS,
            );
        }
        m.bx(
            [c + dep * 0.18, h + 0.5, z - w * 0.2],
            [2., 1., 2.4],
            0x83949b,
        );
        m.drum(V(c + dep * 0.18, z + w * 0.2), h, 0.7, 0.6, 0x9ca9bb, 12);
    }
    for i in 0..6 {
        let ring = |i: i32| {
            (
                (i as f32 * PI / 12.).cos() * 4.2,
                (i as f32 * PI / 12.).sin() * 3.4,
            )
        };
        let ((a, y), (b, h)) = (ring(i), ring(i + 1));
        for j in 0..24 {
            let v = |r: f32, j: i32| V(x + 7., z0) + V(r, 0.).rot(j as f32 * TAU / 24.);
            m.quad(
                [
                    pt(v(a, j), 9.6 + y),
                    pt(v(a, j + 1), 9.6 + y),
                    pt(v(b, j + 1), 9.6 + h),
                    pt(v(b, j), 9.6 + h),
                ],
                0x9bb7a6,
                0.9 + 0.1 * (j % 2) as f32,
            );
        }
    }
    if !alone {
        return;
    }
    for i in 0..5 {
        m.bx(
            [x - 2.2 - i as f32 * 0.5, 0.45 - 0.09 * i as f32, z0],
            [0.55, 0.16, 13.],
            TRIM,
        );
    }
}
/// Downtown and the Front Range, far too close, as on every postcard.
/// `back` moves it north and `wide` spreads it.
pub(super) fn skyline(m: &mut Mesh, back: f32, wide: f32) {
    for (row, k, top, snow) in [(0, 0x6f7fa6, 13., 0.68), (1, 0x566a8c, 9., 1.)] {
        let z = -66. - back + 5. * row as f32;
        let h = |i: i32| {
            let peak =
                (i as f32 * 1.9 + row as f32 * 2.).sin() * 0.24 + (i as f32 * 0.7).sin() * 0.2;
            top * (0.78 + peak)
        };
        for i in -12..12 {
            let p = |i: i32, t: f32| [i as f32 * 5.8 * wide, h(i) * t, z - 5. * t];
            m.quad(
                [p(i, 0.), p(i + 1, 0.), p(i + 1, snow), p(i, snow)],
                k,
                0.9 + 0.15 * hash(i),
            );
            if snow < 1. {
                m.quad(
                    [p(i, snow), p(i + 1, snow), p(i + 1, 1.), p(i, 1.)],
                    0xf3f3fa,
                    0.92 + 0.08 * hash(i),
                );
            }
        }
    }
    for (i, (x, w, h, k)) in [
        (-31., 5., 7., 0xc49474),
        (-25.5, 4.4, 10.5, GLASS),
        (-20., 5., 13., 0xd9cdb9),
        (-14., 4.6, 9., 0xa85440),
        (-8.5, 5., 16.5, 0xc9b8a4),
        (-2.6, 5.4, 15., GLASS),
        (3.2, 2.4, 11.5, 0xe2cfa4),
        (8., 5., 12.5, 0x273846),
        (14., 5., 9.5, 0xc8c4bc),
        (20., 5., 12., GLASS),
        (26., 5., 7.5, 0xb49172),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, z) = (x * wide, -47. - back - (i % 3) as f32 * 2.);
        m.bx([x, h / 2., z], [w, h, 5.], k);
        for j in 1..(h / 1.1) as i32 {
            m.bx(
                [x, j as f32 * 1.1, z + 2.5],
                [w + 0.05, 0.42, 0.1],
                if hash(j * 7 + i as i32) > 0.55 {
                    LIT
                } else {
                    GLASS
                },
            );
        }
        for j in 0..=(w / 0.9) as i32 {
            m.bx(
                [x - w / 2. + j as f32 * 0.9, h / 2., z + 2.55],
                [0.16, h, 0.14],
                if k == GLASS || k == 0x273846 {
                    0x8996aa
                } else {
                    k
                },
            );
        }
        match i {
            // The Cash Register's curved top.
            5 => {
                for j in 0..8 {
                    let t = j as f32 / 8.;
                    m.bx(
                        [x - w / 2. * t, h + 0.25 + j as f32 * 0.4, z],
                        [w * (1. - t), 0.5, 5.],
                        0xb06a55,
                    );
                }
            }
            // The Daniels & Fisher tower.
            6 => {
                hip(m, V(x, z), w, 5., h, 3., 0x4f7f72);
                m.drum(V(x, z + 2.7), h - 1.8, 0.05, 0.01, TRIM, 4);
                m.bx([x, h - 1.5, z + 2.6], [1.5, 1.5, 0.1], LIT);
            }
            _ => m.bx([x, h + 0.4, z], [w * 0.5, 0.8, 2.4], 0x83949b),
        }
    }
}
/// A Canada goose. `f` is where it is going, and `peck` bends its neck down.
pub(super) fn goose(m: &mut Mesh, q: V, y: f32, f: V, peck: bool, wings: Option<f32>) {
    m.rigid(pt(q, y), |m| bird(m, q, y, f, peck, wings));
}
pub(super) fn bird(m: &mut Mesh, q: V, y: f32, f: V, peck: bool, wings: Option<f32>) {
    let r = V(-f.1, f.0);
    let p = |a: f32, h: f32, s: f32| pt(q + f * a + r * s, y + h);
    // Two rings make a plump body: brown above, pale below, white at the tail.
    let ring = |a: f32, w: f32, i: usize| {
        let v = V(w, 0.).rot(TAU * i as f32 / 6. + PI / 6.);
        p(a, 0.42 + v.1 * 0.85, v.0)
    };
    let (nose, tail) = (p(0.48, 0.5, 0.), p(-0.62, 0.56, 0.));
    for i in 0..6 {
        let (a, b) = (ring(0.2, 0.25, i), ring(0.2, 0.25, i + 1));
        let (c, d) = (ring(-0.25, 0.25, i), ring(-0.25, 0.25, i + 1));
        let k = if i < 3 { 0x86705a } else { 0xd8cab2 };
        m.tri(nose, a, b, if i < 3 { 0x9c8770 } else { 0xe6dcc8 }, 1.);
        m.quad([a, b, d, c], k, 1.);
        m.tri(tail, c, d, if i < 3 { 0x4a3c32 } else { 0xfaf6ea }, 1.);
    }
    let (n, h) = if peck {
        ((0.52, 0.3), (0.66, 0.08))
    } else {
        ((0.42, 0.72), (0.5, 0.98))
    };
    let neck = if wings.is_some() {
        ((0.62, 0.55), (0.86, 0.58))
    } else {
        (n, h)
    };
    let slim = if peck || wings.is_some() {
        [0.46, 0.12, 0.12]
    } else {
        [0.12, 0.52, 0.12]
    };
    m.oriented(p(neck.0.0, neck.0.1, 0.), slim, 0x1c1c22, f);
    m.oriented(p(neck.1.0, neck.1.1, 0.), [0.26, 0.14, 0.14], 0x1c1c22, f);
    m.oriented(
        p(neck.1.0 - 0.03, neck.1.1 - 0.03, 0.),
        [0.09, 0.13, 0.16],
        0xfaf6ea,
        f,
    );
    if let Some(up) = wings {
        for s in [-1., 1.] {
            m.tri(
                p(0.25, 0.55, s * 0.15),
                p(-0.25, 0.55, s * 0.15),
                p(-0.15, 0.55 + up, s * 1.15),
                0x6b5845,
                1.,
            );
        }
    } else if y > -0.01 {
        for s in [-0.1, 0.1] {
            m.oriented(p(0.02, 0.1, s), [0.05, 0.24, 0.05], 0x1c1c22, f);
        }
    }
}
/// Colorado blue spruce, cheap enough for a whole park of them.
pub(super) fn spruce(m: &mut Mesh, q: V, h: f32) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., h * 0.15, h * 0.035, 0x603e26, 7);
        for t in 0..6 {
            let t = t as f32 / 6.;
            let (r, y) = (h * 0.27 * (1. - t * 0.86), h * (0.1 + 0.82 * t));
            for i in 0..11 {
                let v = |i: i32| {
                    let j = if i % 2 == 0 { 1. } else { 0.74 };
                    q + V(r * j, 0.).rot(i as f32 * TAU / 22. + t * 5.)
                };
                for n in [i * 2, i * 2 + 1] {
                    m.tri(
                        pt(v(n), y),
                        pt(v(n + 1), y),
                        pt(q, y + h * 0.27),
                        [0x3f6a5e, 0x4b7a70, 0x5b8c84][(i % 3) as usize],
                        0.85 + 0.2 * t,
                    );
                }
            }
        }
    });
}
pub(super) fn shore(q: V, size: V, a: f32) -> V {
    // A long lake with squared-off ends and a wandering bank.
    let (s, c) = a.sin_cos();
    let soft = |v: f32, p: f32| v.signum() * v.abs().powf(p);
    let wob = 1. + 0.016 * (a * 5.).sin() + 0.012 * (a * 9. + 1.).sin();
    V(
        q.0 + soft(c, 0.62) * size.0 * wob,
        q.1 + soft(s, 0.62) * size.1 * wob,
    )
}
/// The lake with its curb and shallows. Wakes are x, z and extra radius.
pub(super) fn lake(m: &mut Mesh, c: V, size: V, wakes: &[(f32, f32, f32)]) {
    // The lake, its stone curb and the wet stones inside it.
    let n = 120;
    let v = |i: usize| shore(c, size, i as f32 * TAU / n as f32);
    for i in 0..n {
        let (a, b) = (v(i), v(i + 1));
        let out = |p: V, k: f32| p + (p - c).unit() * k;
        m.tri(pt(c, 0.028), pt(a, 0.028), pt(b, 0.028), WATER_BLUE, 1.);
        m.quad(
            [
                pt(a, 0.035),
                pt(b, 0.035),
                pt(out(b, 0.7), 0.035),
                pt(out(a, 0.7), 0.035),
            ],
            0xcbbd9f,
            0.88 + 0.16 * hash(i as i32),
        );
        m.quad(
            [
                pt(out(a, -0.4), 0.034),
                pt(out(b, -0.4), 0.034),
                pt(b, 0.034),
                pt(a, 0.034),
            ],
            0x6f8f86,
            1.,
        );
    }
    // Shallows pale towards the bank, and the wakes of drifting boats.
    for i in 0..n {
        let (a, b) = (v(i), v(i + 1));
        let q = |p: V, t: f32, y: f32| pt(c + (p - c) * t, y);
        m.quad(
            [
                q(a, 0.93, 0.0305),
                q(b, 0.93, 0.0305),
                pt(b, 0.0305),
                pt(a, 0.0305),
            ],
            WATER_BLUE,
            1.6,
        );
        m.quad(
            [
                q(a, 0.87, 0.0295),
                q(b, 0.87, 0.0295),
                pt(b, 0.0295),
                pt(a, 0.0295),
            ],
            WATER_BLUE,
            1.28,
        );
    }
    for &(x, z, far) in wakes {
        for j in 0..3 {
            let r = 2.5 + 0.75 * j as f32 + far;
            for i in 0..26 {
                let e = |i: i32| V(x, z) + V(r, 0.).rot(i as f32 * TAU / 26.);
                if hash(i + j * 40 + x as i32) > 0.3 && (e(i).1 - c.1).abs() < size.1 * 0.9 {
                    m.line(e(i), e(i + 1), 0.033, 0.07, 0xb8efed);
                }
            }
        }
    }
}
pub(super) fn lilies(m: &mut Mesh, c: V, size: V, dock: fn(V) -> bool) {
    // Lily pads near the banks.
    for i in 0..70 {
        let p = shore(c, size, hash(i) * TAU);
        let p = p + (c - p).unit() * (1.2 + 1.3 * hash(i + 200));
        // Not through the dock or the pier.
        if dock(p) {
            continue;
        }
        m.rigid(pt(p, 0.03), |m| {
            m.drum(p, 0.03, 0.012, 0.16 + 0.17 * hash(i + 90), 0x629740, 7);
            if i % 5 == 0 {
                m.drum(p, 0.04, 0.12, 0.09, 0xf6a8c4, 5);
            }
        });
    }
    // Cattails at the ends of the lake, thin enough to walk through.
    for i in 0..90 {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let p = shore(
            c,
            size,
            s * (0.2 + hash(i) * 0.35) + if i % 4 < 2 { PI } else { 0. },
        ) + V(hash(i + 40) - 0.5, hash(i + 70) - 0.5);
        let h = 0.7 + 0.5 * hash(i + 9);
        m.rigid(pt(p, 0.), |m| {
            m.bx(pt(p, h / 2.), [0.045, h, 0.045], 0x558b44);
            m.bx(pt(p, h), [0.09, 0.26, 0.09], 0x6a4e39);
        });
    }
}
pub(super) fn ground(m: &mut Mesh) {
    // Mown stripes and tufts.
    for j in -8..=8 {
        m.line(
            V(j as f32 * 6., -44.),
            V(j as f32 * 6., 44.),
            0.,
            3.,
            0x81b457,
        );
    }
    for i in 0..2600 {
        let p = V(
            (i * 3911 % 8803) as f32 / 100. - 44.,
            (i * 2203 % 5507) as f32 / 100. - 9.,
        );
        m.line(
            p,
            p + V(0.13, 0.03),
            0.008,
            0.045,
            if i % 4 == 0 { 0xadcd62 } else { 0x558b44 },
        );
    }
    // Crushed granite paths, with paler edges.
    for (a, b, w) in [
        (V(-60., 1.), V(60., 1.), 2.6),
        (V(-60., 26.2), V(60., 26.2), 3.),
        (V(-31., -60.), V(-31., 60.), 2.8),
        (V(31., -60.), V(31., 60.), 2.8),
        (V(-31., 24.), V(0., 1.), 2.2),
        (V(31., 24.), V(0., 1.), 2.2),
    ] {
        m.line(a, b, 0.014, w + 0.4, 0xbda27a);
        m.line(a, b, 0.021, w, PATH);
    }
    m.drum(V(0., 1.), 0.01, 0.018, 4.2, PATH, 40);
    for (r, w) in [(3.9, 0.35), (2.5, 0.18), (1., 0.3)] {
        m.ring(V(0., 1.), 0.034, r, w, 0xb98d6c, 40);
    }
    for i in 0..16 {
        let v = V(1., 0.).rot(i as f32 * TAU / 16.);
        let (a, b) = (v * 1.1, v * if i % 2 == 0 { 3.8 } else { 2.5 });
        m.line(a + V(0., 1.), b + V(0., 1.), 0.0345, 0.1, 0xb98d6c);
    }
    lake(
        m,
        V(0., -13.2),
        V(27.3, 8.4),
        &[
            (9., -14.5, 0.),
            (14.6, -8., 0.),
            (15.8, -20., 0.),
            (-9., -14.5, 0.),
            (-14.6, -8., 0.),
            (-15.8, -20., 0.),
            (0., -11., 1.3),
        ],
    );
    // Boardwalk along the south bank.
    m.line(V(-27.9, -2.95), V(27.9, -2.95), 0.0375, 3.5, 0x4a3a2c);
    for i in -66..=66 {
        let x = i as f32 * 0.42;
        let (a, b) = (pt(V(x - 0.195, -4.7), 0.043), pt(V(x + 0.195, -1.2), 0.043));
        m.quad(
            [a, [b[0], b[1], a[2]], b, [a[0], a[1], b[2]]],
            PLANK,
            0.72 + 0.3 * hash(i),
        );
    }
    lilies(m, V(0., -13.2), V(27.3, 8.4), |p| {
        (17.8..25.4).contains(&p.0.abs()) && p.1 < -9.6
    });
    // Gravel on the paths, fallen petals and dandelions on the grass.
    for i in 0..900 {
        let (x, z) = (hash(i + 1000) * 66. - 33., hash(i + 3000) * 26. - 0.2);
        let path = z < 2.2 || z > 24.8;
        let (y, w, k) = if path {
            (0.036, 0.07, [0xb09468, 0xf0dcb4][i as usize % 2])
        } else {
            (0.012, 0.08, [0xf5d23c, 0xfbf0e4, 0xf2b6c8][i as usize % 3])
        };
        m.line(V(x, z), V(x + w, z + 0.02), y, w, k);
    }
    // Goose evidence. Every Denverite looks down on this path.
    for i in 0..110 {
        let p = V(hash(i) * 60. - 30., 0.1 + hash(i + 300) * 1.9);
        m.line(p, p + V(0.1, 0.).rot(i as f32), 0.045, 0.05, 0x4c5a35);
    }
}
/// Picnic blankets, flat enough to fight on, with a few things left on them.
pub(super) fn blankets(m: &mut Mesh) {
    for (i, &(x, z)) in [
        (3.6, 11.5),
        (-4.6, 5.),
        (12.6, 8.6),
        (-13.8, 9.4),
        (20.8, 9.),
        (-21.4, 14.4),
        (7., 17.6),
        (-9.4, 17.),
        (-20.6, 9.6),
        (21.6, 14.8),
        (-3., 16.4),
        (13.4, 15.6),
        (-14.6, 15.4),
        (-26., 19.8),
        (26.4, 19.6),
        (-12., 30.),
        (-4., 30.4),
        (5., 30.4),
        (12.6, 31.),
        (21., 30.),
        (-21., 31.),
        (29., 31.),
        (-29., 30.),
    ]
    .iter()
    .enumerate()
    {
        blanket(m, i, V(x, z), z > 23.);
    }
}
pub(super) fn blanket(m: &mut Mesh, i: usize, q: V, chairs: bool) {
    let d = V(1., 0.).rot(hash(i as i32 + 5) * 1.6 - 0.8);
    let r = V(-d.1, d.0);
    let k = [0xc8372f, 0x2d5fa0, 0xe0a030, 0x2f8172, 0x8c4a8e][i % 5];
    m.rigid(pt(q, 0.03), |m| {
        m.line(q - d * 1.2, q + d * 1.2, 0.03, 1.9, TRIM);
        for j in -2..=2 {
            let f = j as f32;
            m.line(
                q + r * (f * 0.38) - d * 1.2,
                q + r * (f * 0.38) + d * 1.2,
                0.037,
                0.19,
                k,
            );
            m.line(
                q + d * (f * 0.48) - r * 0.95,
                q + d * (f * 0.48) + r * 0.95,
                0.044,
                0.19,
                k,
            );
        }
        m.oriented(
            pt(q + d * 0.7 + r * 0.4, 0.17),
            [0.5, 0.26, 0.34],
            0xbb7244,
            d,
        );
        m.drum(q - d * 0.4, 0.04, 0.03, 0.2, 0xf6f2e6, 10);
        m.drum(q - d * 0.1 + r * 0.45, 0.04, 0.3, 0.05, 0x2f6b45, 6);
        if chairs {
            // Low lawn chairs, only beyond the line.
            for s in [-0.7, 0.7] {
                let c = q + d * s + r * -1.7;
                m.oriented(pt(c, 0.35), [0.75, 0.08, 0.7], k, d);
                m.oriented(pt(c - r * -0.36, 0.75), [0.75, 0.75, 0.08], k, d);
                for e in [-0.36, 0.36] {
                    m.oriented(pt(c + d * e, 0.3), [0.05, 0.6, 0.6], 0xa0a7aa, d);
                }
            }
        }
    });
}
pub(super) fn lawn(m: &mut Mesh) {
    // Bulb strings over the crowd, on slim poles.
    let post = |s: f32, i: usize| V(s * [5.2, 13.6, 22.4][i], [6.4, 9.8, 7.4][i]);
    let mut spans = vec![(post(-1., 0), post(1., 0))];
    for s in [-1., 1.] {
        for i in 0..3 {
            let p = post(s, i);
            m.drum(p, 0., 5., 0.07, 0x3c3a3a, 6);
            if i < 2 {
                spans.push((p, post(s, i + 1)));
            }
            let far = V(p.0 + s * 1.4, 22.);
            m.drum(far, 0., 5., 0.07, 0x3c3a3a, 6);
            spans.push((p, far));
        }
    }
    for (a, b) in spans {
        bulbs(m, a, b);
    }
    // Lamp posts along the water.
    for x in [-27., -12.9, 0., 12.9, 27.] {
        m.model(
            Model::LAMP,
            Pose::stand(V(x, -0.75), 0., V(1., 0.)),
            Look {
                glow: 1.6,
                ..Look::of(0xffffff)
            },
        );
    }
}
/// A string of bulbs that sags between two poles.
pub(super) fn bulbs(m: &mut Mesh, a: V, b: V) {
    let n = ((b - a).len() / 0.9) as i32;
    let at = |i: i32| {
        let t = i as f32 / n as f32;
        (a + (b - a) * t, 4.95 - 4.4 * t * (1. - t))
    };
    for i in 0..n {
        let ((p, h), (q, g)) = (at(i), at(i + 1));
        m.quad(
            [pt(p, h), pt(q, g), pt(q, g + 0.04), pt(p, h + 0.04)],
            0x222222,
            1.,
        );
        if i > 0 {
            m.rigid(pt(p, h), |m| {
                m.glow(|m| m.bx(pt(p, h - 0.09), [0.15, 0.18, 0.15], 0xffd890))
            });
        }
    }
}
/// Flowers planted in rings, like the Victorian beds.
pub(super) fn flowerbed(m: &mut Mesh, n: usize, q: V, r: f32) {
    m.rigid(pt(q, 0.), |m| {
        m.drum(q, 0., 0.16, r, 0xb7a68c, 28);
        m.drum(q, 0.1, 0.1, r - 0.14, 0x4a3a2c, 28);
        let bloom = [
            [0xe8486a, 0xfbf0e4, 0xf5b03c],
            [0x8a4fc0, 0xf5b03c, 0xfbf0e4],
            [0xd8352c, 0xf5b03c, 0xe8486a],
        ][n % 3];
        for (j, k) in bloom.into_iter().enumerate() {
            let e = r - 0.35 - 0.42 * j as f32;
            let count = (e.max(0.) * 15.) as i32;
            for i in 0..count {
                let v = V(e, 0.).rot(i as f32 * TAU / count as f32 + j as f32);
                let h = 0.32 + 0.12 * j as f32 + 0.1 * hash(i + j as i32 * 50);
                m.drum(q + v, 0.18, h - 0.1, 0.17, 0x558b44, 4);
                m.drum(q + v, h + 0.05, 0.13, 0.14, k, 6);
            }
        }
    });
}
pub(super) fn bike(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for x in [-0.55, 0.55] {
            for j in 0..12 {
                let v = |j: i32| V(0.36, 0.).rot(j as f32 * TAU / 12.);
                let (a, b) = (v(j), v(j + 1));
                let e = |v: V, r: f32| [q.0 + x + v.0 * r, 0.4 + v.1 * r, q.1];
                m.quad([e(a, 1.), e(b, 1.), e(b, 0.82), e(a, 0.82)], 0x1c1c22, 1.);
            }
        }
        m.bx([q.0, 0.62, q.1], [0.9, 0.08, 0.06], 0xc8372f);
        m.bx([q.0 - 0.25, 0.78, q.1], [0.07, 0.5, 0.06], 0xc8372f);
        m.bx([q.0 - 0.25, 1.05, q.1], [0.32, 0.08, 0.16], 0x1c1c22);
        m.bx([q.0 + 0.5, 0.95, q.1], [0.08, 0.14, 0.5], 0x99aebb);
    });
}
/// Scenery only: the tables that give cover are drawn elsewhere.
pub(super) fn table(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for e in [-1., 1.] {
            m.bx(pt(q + V(e, 0.), 0.5), [0.14, 1., 1.1], 0x3a4650);
            m.bx(pt(q + V(0., e * 0.66), 0.55), [3., 0.12, 0.32], 0xbb7244);
        }
        m.bx(pt(q, 1.), [3., 0.14, 0.95], PLANK);
    });
}
pub(super) fn plant(m: &mut Mesh, q: V, h: f32) {
    // Keep the paths and the road open.
    if [(1., 2.8), (26.2, 3.), (36.2, 3.4)]
        .iter()
        .any(|&(z, w)| (q.1 - z).abs() < w)
    {
        return;
    }
    spruce(m, q, h);
}
/// The rest of the park, out to the edges.
pub(super) fn surroundings(m: &mut Mesh) {
    // Big shade trees. They cost the most, so spruces do the rest.
    for &(x, z, h) in &[
        (-23., -27., 1.7),
        (9., -36., 1.8),
        (-9., -36., 1.7),
        (28.5, -34., 1.9),
        (35., -27., 1.8),
        (36., -20., 1.6),
        (-37., -20., 1.5),
        (-37., 6., 1.4),
        (-38., 17., 1.5),
        (-17., 29.4, 1.3),
        (0., 29., 1.2),
        (17., 29.6, 1.3),
    ] {
        models::tree(m, V(x, z), h);
    }
    for i in 0..46 {
        let t = i as f32;
        let (p, h) = match i % 4 {
            0 => (V(-46. + t * 2., -39.5 - 2. * hash(i)), 5.5 + 2.5 * hash(i)),
            1 => (V(-42. - 3. * hash(i), t * 1.9 - 44.), 3.4 + hash(i)),
            2 => (
                V(
                    37.4 + 1.6 * hash(i),
                    if i < 24 { -40. + t * 0.8 } else { 6. + t * 0.8 },
                ),
                4.5 + 2. * hash(i),
            ),
            _ => (V(-44. + t * 2., 40. + 2. * hash(i)), 3.4 + hash(i)),
        };
        // Keep the museum's front clear.
        if !(p.0 > 36. && p.1 > -14. && p.1 < 31.) {
            plant(m, p, h);
        }
    }
    // Park road and a few cars that found a space.
    m.line(V(-60., 36.2), V(60., 36.2), 0.028, 4.4, 0x454853);
    for i in -14..=14 {
        m.line(
            V(i as f32 * 4., 36.2),
            V(i as f32 * 4. + 1.6, 36.2),
            0.036,
            0.12,
            PAINT,
        );
    }
    for (x, z, k) in [
        (-24., 37.2, 0x2f7f86),
        (3., 37.2, 0xb8342c),
        (26., 37.2, 0xe8e2d4),
    ] {
        street::car(m, V(x, z), V(1., 0.), k, 0., false);
    }
    // Rented red bikes at the north-west corner, and benches facing the lake.
    for i in 0..7 {
        let q = V(-35.4, -14. + i as f32 * 0.9);
        bike(m, q);
    }
    // Round flowerbeds on the outer lawns, planted in rings like the Victorian ones.
    for (n, &(x, z, r)) in [
        (-37.5, -14.5, 1.7),
        (-36.6, 10.5, 2.2),
        (-41.5, -10., 1.8),
        (-36.8, -26.5, 2.),
        (-31., -31.5, 1.7),
        (36., -8.6, 1.5),
        (36., 10.4, 1.5),
        (36.4, 19., 2.),
        (29., -27.6, 1.8),
        (13.4, -31.5, 1.7),
        (-25., 30.6, 1.5),
        (25., 27.9, 1.),
    ]
    .iter()
    .enumerate()
    {
        let q = V(x, z);
        flowerbed(m, n, q, r);
    }
    // Nobody has ever obeyed this sign.
    let q = V(-37., -3.2);
    m.rigid(pt(q, 0.), |m| {
        for e in [-1.7, 1.7] {
            m.bx(pt(q + V(e, 0.), 1.1), [0.16, 2.2, 0.16], 0x6a4e39);
        }
        m.bx(pt(q, 1.75), [4.1, 1.5, 0.16], 0x17404a);
        lettering(
            m,
            pt(q + V(0., 0.1), 2.08),
            V(1., 0.),
            "DO NOT FEED",
            0.055,
            0xffe6b0,
        );
        lettering(
            m,
            pt(q + V(0., 0.1), 1.4),
            V(1., 0.),
            "THE GEESE",
            0.055,
            0xffe6b0,
        );
    });
    // Groves and picnic tables on the west lawn.
    for i in 0..22 {
        let q = V(-39.5 - 9. * hash(i + 60), -24. + 2.5 * i as f32 + hash(i));
        plant(m, q, 2.4 + 2. * hash(i + 11));
    }
    for (x, z) in [
        (-42., -5.),
        (-39., 13.6),
        (-37., 22.6),
        (-42., 20.),
        (-16., 33.),
        (33.4, 27.8),
    ] {
        let q = V(x, z);
        table(m, q);
    }
    // Robert Burns has watched this lake since 1904.
    let q = V(-24.5, -25.5);
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 0.25), [3., 0.5, 3.], 0xb7a68c);
        m.bx(pt(q, 1.4), [1.7, 1.9, 1.7], 0xc9b9a0);
        m.bx(pt(q, 2.4), [2., 0.22, 2.], 0xb7a68c);
        for (y, w, h) in [(2.95, 0.5, 0.95), (3.85, 0.72, 0.95), (4.55, 0.36, 0.4)] {
            m.bx(pt(q, y), [w, h, w * 0.75], 0x4f6a5a);
        }
        m.bx(pt(q + V(0., 0.88), 1.5), [1., 0.5, 0.06], 0xffbc27);
    });
}
pub(super) fn swan(m: &mut Mesh, p: V, f: V, trim: u32) {
    let o = pt(p, 0.);
    let b = |m: &mut Mesh, u: f32, h: f32, s: f32, size: Pt, k: u32| {
        m.oriented(on(o, f, u, h, s), size, k, f)
    };
    let white = 0xfbf8f0;
    b(m, 0., 0.32, 0., [3.3, 0.56, 1.5], white);
    b(m, 0., 0.13, 0., [3.4, 0.16, 1.7], trim);
    for s in [-1., 1.] {
        // Wings: overlapping feathers that sweep up to the tail.
        for i in 0..5 {
            let t = i as f32;
            b(
                m,
                0.8 - t * 0.48,
                0.78 + t * 0.09,
                s * (0.8 - 0.012 * t),
                [0.72, 0.62 + t * 0.12, 0.13],
                if i % 2 == 0 { white } else { 0xe6e4e2 },
            );
        }
        for u in [-0.85, 0.75] {
            b(m, u, 1.1, s * 0.62, [0.07, 1.1, 0.07], 0x99aebb);
        }
    }
    b(m, -0.45, 0.78, 0., [0.6, 0.4, 1.3], trim);
    b(m, -0.8, 1.1, 0., [0.14, 0.7, 1.3], trim);
    b(m, 0.45, 0.72, 0., [0.35, 0.3, 0.9], 0x3a4650);
    // Canopy, whose top is the cover's.
    for i in 0..6 {
        b(
            m,
            -0.95 + i as f32 * 0.36,
            1.63,
            0.,
            [0.36, 0.14, 1.7],
            if i % 2 == 0 { trim } else { white },
        );
    }
    // Neck in an S, orange bill and black mask.
    m.rigid(on(o, f, 1.42, 0.5, 0.), |m| {
        for (u, h, w, l) in [
            (1.42, 0.85, 0.46, 0.7),
            (1.6, 1.35, 0.32, 0.6),
            (1.6, 1.8, 0.28, 0.55),
            (1.44, 2.2, 0.28, 0.5),
            (1.34, 2.6, 0.28, 0.5),
            (1.46, 2.95, 0.44, 0.36),
        ] {
            b(m, u, h, 0., [w, l, 0.27], white);
        }
        b(m, 1.72, 2.95, 0., [0.12, 0.2, 0.25], 0x1c1c22);
        b(m, 1.9, 2.88, 0., [0.32, 0.13, 0.18], 0xf08a24);
    });
}
pub(super) fn truck(m: &mut Mesh, p: V, d: V, paint: u32, name: &str) {
    let m = &mut m.coat();
    // `d` runs along the serving side.
    let o = pt(p, 0.);
    let b = |m: &mut Mesh, u: f32, h: f32, s: f32, size: Pt, k: u32| {
        m.oriented(on(o, d, u, h, s), size, k, d)
    };
    b(m, 0.45, 1.72, 0., [5.3, 2.5, 2.4], paint);
    b(m, 0.45, 0.92, 0., [5.4, 0.35, 2.5], TRIM);
    b(m, 0.45, 3.08, 0., [5.5, 0.24, 2.6], TRIM);
    b(m, -2.65, 1.3, 0., [1., 1.7, 2.3], paint);
    b(m, -2.6, 2.3, 0., [0.9, 0.9, 2.2], GLASS);
    b(m, -2.55, 2.98, 0., [1.2, 0.4, 2.4], TRIM);
    b(m, 0., 0.5, 0., [6.3, 0.2, 2.1], 0x2a2c30);
    // Flat roof seams, a hatch and a painted number for the news helicopter.
    for i in 0..8 {
        b(
            m,
            -2.1 + 0.7 * i as f32,
            3.2,
            0.,
            [0.05, 0.03, 2.5],
            0xc9b9a0,
        );
    }
    for (u, r) in [(-1.4, 0.42), (-0.5, 0.3)] {
        let q = p + d * u;
        m.drum(q, 3.2, 0.025, r, 0x83949b, 16);
        m.drum(q, 3.22, 0.015, r * 0.75, 0x3a4650, 16);
    }
    b(m, 0.5, 3.2, -0.2, [0.9, 0.04, 0.9], 0x83949b);
    b(m, 0.5, 3.21, -0.2, [0.7, 0.04, 0.7], 0x3a4650);
    b(m, 1.9, 3.2, 0.2, [0.9, 0.03, 1.2], paint);
    for u in [-2.1, 1.9] {
        for s in [-1., 1.] {
            b(m, u, 0.42, s * 1.12, [0.84, 0.84, 0.3], 0x1c1c22);
            b(m, u, 0.42, s * 1.25, [0.4, 0.4, 0.1], 0xa0a7aa);
        }
    }
    b(m, 0.3, 1.85, 1.2, [3.5, 1.05, 0.1], LIT);
    for u in [-0.9, 0.1, 1.2] {
        b(m, u, 1.6, 1.24, [0.36, 0.5 + 0.2 * u.abs(), 0.08], 0x3a4650);
    }
    b(m, 0.3, 1.28, 1.35, [3.8, 0.1, 0.4], 0xa0a7aa);
    for i in 0..9 {
        let (u, k) = (
            -1.5 + i as f32 * 0.45,
            if i % 2 == 0 { 0xfbf8f0 } else { 0xd23c30 },
        );
        let e = |u: f32, h: f32, s: f32| on(o, d, u, h, s);
        m.quad(
            [
                e(u - 0.22, 2.42, 1.25),
                e(u + 0.23, 2.42, 1.25),
                e(u + 0.23, 2.12, 1.95),
                e(u - 0.22, 2.12, 1.95),
            ],
            k,
            1.,
        );
    }
    // The name stands on the roof's edge, where the camera can read it.
    b(m, 0.3, 3.5, 1.24, [5., 0.7, 0.08], 0x23262c);
    lettering(m, on(o, d, 0.3, 3.5, 1.29), d, name, 0.062, 0xffe08a);
    b(m, 2.5, 1.7, 1.24, [0.7, 1.2, 0.08], 0x20302c);
    for i in 0..4 {
        b(
            m,
            2.5,
            2.1 - i as f32 * 0.25,
            1.3,
            [0.5, 0.06, 0.02],
            0xfbf8f0,
        );
    }
}
pub(super) fn cover(m: &mut Mesh, p: V, r: V, k: u8) {
    match k {
        22 if r.1 > 2. => {
            // Fountain bowl. The rim and the water are level, so both hold a soldier.
            m.bx(pt(p, 0.55), [4.7, 1.1, 4.7], 0xc9b9a0);
            m.bx(pt(p, 0.14), [5., 0.28, 5.], 0xa89a86);
            for s in [-1., 1.] {
                m.bx(pt(p + V(0., s * 2.3), 1.05), [5., 0.3, 0.4], TRIM);
                m.bx(pt(p + V(s * 2.3, 0.), 1.05), [0.4, 0.3, 5.], TRIM);
            }
            m.bx(pt(p, 1.12), [4.3, 0.1, 4.3], WATER_BLUE);
            for i in -4..=4 {
                for (q, d) in [
                    (V(i as f32 * 0.52, 2.36), V(1., 0.)),
                    (V(-2.36, i as f32 * 0.52), V(0., 1.)),
                ] {
                    m.oriented(
                        pt(p + q, 0.6),
                        [0.3, 0.4, 0.1],
                        [0x1f7f93, 0xe9a72f][(i & 1) as usize],
                        d,
                    );
                }
            }
            m.drum(p, 1.17, 0.4, 0.5, 0xb7a68c, 12);
        }
        22 if r.1 > 0.9 => {
            // Goose island: tumbled boulders with reeds behind.
            for i in 0..6 {
                let (x, s) = (-1.85 + i as f32 * 0.74, i % 2);
                m.oriented(
                    pt(p + V(x, 0.42 - 0.84 * s as f32), 0.5),
                    [1.15, 1.2 + 0.12 * hash(i), 1.35],
                    [0x9a8f82, 0xaca194, 0x867c72][i as usize % 3],
                    V(1., 0.).rot(1.1 * (hash(i + 3) - 0.5)),
                );
            }
            for i in 0..14 {
                let q = p + V((i % 7) as f32 * 0.62 - 1.86, (i / 7) as f32 * 0.8 - 0.4);
                m.oriented(
                    pt(q, 1.1),
                    [0.8, 0.2, 0.75],
                    [0x629740, 0x558b44, 0x77aa52][i % 3],
                    V(1., 0.).rot(i as f32),
                );
            }
            for i in 0..16 {
                let q = p + V(hash(i) * 4. - 2., -0.75 - 0.2 * hash(i + 7));
                m.bx(pt(q, 1.), [0.05, 1.6 + 0.6 * hash(i + 2), 0.05], 0x558b44);
                m.bx(pt(q, 1.8 + 0.3 * hash(i + 2)), [0.1, 0.3, 0.1], 0x6a4e39);
            }
            goose(m, p + V(-0.9, 0.2), 1.2, V(0.9, 0.4).unit(), false, None);
            goose(m, p + V(0.8, 0.1), 1.2, V(-0.6, 0.8), false, None);
        }
        22 if r.1 < 0.6 => {
            // Lakeside wall of rough sandstone with a smooth cap.
            for i in 0..9 {
                for j in 0..3 {
                    let x = (i as f32 + 0.5) * 0.6 - 2.7 + if j == 1 { 0.12 } else { 0. };
                    m.bx(
                        pt(p + V(x, 0.), 0.17 + 0.34 * j as f32),
                        [0.57, 0.32, 0.9 + 0.08 * hash(i * 3 + j)],
                        [0xb98d6c, 0xcaa07c, 0xa67c60][(hash(i * 5 + j) * 2.99) as usize],
                    );
                }
            }
            m.bx(pt(p, 0.5), [5.2, 1., 0.8], 0x8d7460);
            m.bx(pt(p, 1.11), [5.4, 0.18, 1.], 0xe2d3b6);
        }
        22 => {
            // Clipped hedge with roses along its foot.
            m.bx(pt(p, 0.58), [2. * r.0, 1.16, 1.3], 0x558b44);
            let n = (r.0 * 5.) as i32;
            for i in 0..n {
                let x = (i as f32 + 0.5) / n as f32 * 2. * r.0 - r.0;
                m.bx(
                    pt(p + V(x, 0.3 - 0.6 * (i & 1) as f32), 1.02),
                    [0.52, 0.36, 0.56],
                    [0x629740, 0x558b44, 0x77aa52][i as usize % 3],
                );
                m.oriented(
                    pt(p + V(x, 0.62), 0.25 + 0.5 * hash(i)),
                    [0.17, 0.17, 0.14],
                    [0xe8486a, 0xfbf0e4, 0xf5b03c][i as usize % 3],
                    V(0.7, 0.71),
                );
            }
        }
        23 => {
            let f = if r.0 > r.1 {
                V(-p.0.signum(), 0.)
            } else {
                V(0., 1.)
            };
            let trim = [0xe86a86, 0x2f9aa4, 0xf0a93c][(p.0.abs() * 0.4 + 0.5) as usize % 3];
            swan(m, p, f, trim);
        }
        24 if r.0 > 1.5 => {
            // Sound desk under a flat black canopy.
            m.bx(pt(p, 0.75), [4.5, 1.5, 2.9], 0x2b2436);
            for i in -3..=3 {
                m.bx(
                    pt(p + V(i as f32 * 0.62, 1.47), 0.75),
                    [0.5, 1.3, 0.06],
                    if i % 2 == 0 { 0x3a1f4e } else { 0x47295f },
                );
            }
            m.oriented(
                pt(p + V(0., 0.3), 1.62),
                [3.4, 0.2, 1.5],
                0x3a4650,
                V(1., 0.),
            );
            for i in 0..26 {
                let q = p + V(-1.5 + (i % 13) as f32 * 0.25, 0.1 + (i / 13) as f32 * 0.45);
                m.bx(
                    pt(q, 1.76),
                    [0.09, 0.07, 0.13],
                    [0xfff6ba, 0x23efdf, 0xff2727, 0x99aebb][(hash(i) * 3.99) as usize],
                );
            }
            m.bx(pt(p + V(0., -1.25), 1.7), [4.3, 1., 0.12], 0x2b2436);
            for x in [-2.2, 2.2] {
                for z in [-1.4, 1.4] {
                    m.bx(pt(p + V(x, z), 1.2), [0.12, 2.4, 0.12], 0x99aebb);
                }
            }
            m.bx(pt(p, 2.3), [4.6, 0.2, 3.], 0x4d2a68);
            m.bx(pt(p + V(0., 1.52), 2.12), [4.6, 0.7, 0.08], 0x3a1f4e);
            lettering(
                m,
                pt(p + V(0., 1.58), 2.12),
                V(1., 0.),
                "JAZZ",
                0.066,
                0xffce7c,
            );
            for i in 0..6 {
                m.bx(
                    pt(p + V(-1.9 + i as f32 * 0.76, 0.), 2.405),
                    [0.1, 0.02, 2.9],
                    0xffbc27,
                );
            }
        }
        24 => {
            // Speaker stack for the back of the lawn.
            for (j, w) in [1.8, 1.7, 1.6].into_iter().enumerate() {
                let y = 0.4 + 0.8 * j as f32;
                m.bx(pt(p, y), [w, 0.78, w], 0x23232a);
                for (d, o) in [(V(1., 0.), V(0., w / 2.)), (V(0., 1.), V(-w / 2., 0.))] {
                    let c = pt(p + o, y);
                    m.oriented(on(c, d, 0., 0., 0.01), [w - 0.2, 0.6, 0.05], 0x3a3a44, d);
                    for u in [-0.4, 0.4] {
                        for (r, k, out) in [
                            (0.27, 0x99aebb, 0.05),
                            (0.22, 0xe0a030, 0.06),
                            (0.09, 0x3a3a44, 0.07),
                        ] {
                            for i in 0..12 {
                                let v = |i: i32| {
                                    let v = V(r, 0.).rot(i as f32 * TAU / 12.);
                                    on(c, d, u + v.0, v.1, out)
                                };
                                m.tri(on(c, d, u, 0., out), v(i), v(i + 1), k, 1.);
                            }
                        }
                    }
                }
            }
        }
        25 if (r.1 - 1.7).abs() < 0.01 => {
            // Boat rental hut on its own dock.
            for i in -8..=8 {
                let z = i as f32 * 0.4;
                m.line(
                    p + V(-3.4, z),
                    p + V(3.4, z),
                    0.045,
                    0.36,
                    if i % 3 == 0 { 0xe4a566 } else { PLANK },
                );
            }
            for (x, z) in [(-3.4, 3.2), (3.4, 3.2), (-3.4, -3.2), (3.4, -3.2)] {
                m.drum(p + V(x, z), 0., 0.8, 0.13, 0x6a4e39, 8);
                m.drum(p + V(x, z), 0.8, 0.08, 0.17, TRIM, 8);
            }
            for j in 0..9 {
                m.bx(
                    pt(p, 0.16 + 0.31 * j as f32),
                    [4. - 0.04 * (j % 2) as f32, 0.31, 3.2],
                    if j % 2 == 0 { 0x2f8f94 } else { 0x37a0a3 },
                );
            }
            for x in [-2., 2.] {
                for z in [-1.6, 1.6] {
                    m.bx(pt(p + V(x, z), 1.4), [0.2, 2.8, 0.2], TRIM);
                }
            }
            m.bx(pt(p, 2.98), [4.5, 0.36, 3.7], TRIM);
            m.bx(pt(p, 3.13), [4.2, 0.14, 3.4], 0xb5573a);
            for i in -6..=6 {
                m.bx(
                    pt(p + V(i as f32 * 0.33, 0.), 3.2),
                    [0.07, 0.02, 3.4],
                    0x8f4029,
                );
            }
            m.bx(pt(p + V(-0.4, 1.62), 1.5), [2.2, 0.95, 0.08], LIT);
            m.bx(pt(p + V(-0.4, 1.75), 0.98), [2.5, 0.1, 0.45], TRIM);
            m.bx(pt(p + V(1.4, 1.63), 1.1), [0.75, 1.9, 0.08], 0x1c5860);
            m.bx(pt(p + V(0., 1.8), 3.5), [4.2, 0.7, 0.1], 0x17404a);
            lettering(
                m,
                pt(p + V(0., 1.87), 3.5),
                V(1., 0.),
                "SWAN BOATS",
                0.064,
                0xffe6b0,
            );
            // Life rings and paddles on the side the camera sees.
            for (z, y) in [(-0.8, 1.7), (0.4, 1.7)] {
                for i in 0..14 {
                    let v = |i: i32, r: f32| {
                        let v = V(r, 0.).rot(i as f32 * TAU / 14.);
                        [p.0 - 2.05, y + v.1, p.1 + z + v.0]
                    };
                    m.quad(
                        [v(i, 0.42), v(i + 1, 0.42), v(i + 1, 0.24), v(i, 0.24)],
                        if i % 4 < 2 { 0xe05030 } else { 0xfbf8f0 },
                        1.,
                    );
                }
            }
            for z in [1.1, 1.35] {
                m.bx([p.0 - 2.08, 1.3, p.1 + z], [0.06, 1.8, 0.07], PLANK);
                m.bx([p.0 - 2.08, 2.05, p.1 + z], [0.06, 0.5, 0.2], PLANK);
            }
        }
        25 => {
            let (d, paint, name) = if r.0 > r.1 {
                (
                    V(1., 0.),
                    if p.0 < 0. { 0x2f8a55 } else { 0xd9762b },
                    if p.0 < 0. { "GREEN CHILE" } else { "BURRITOS" },
                )
            } else {
                (
                    V(0., 1.),
                    if p.0 < 0. { 0x4aa9c0 } else { 0xe58aa5 },
                    if p.0 < 0. { "SNOW CONES" } else { "ICE CREAM" },
                )
            };
            truck(m, p, d, paint, name);
        }
        _ => {}
    }
}
pub(super) fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m);
    skyline(m, 0., 1.);
    pavilion(m, HALL, true);
    bandstand(m, STAND, true);
    museum(m, V(40.5, 1.), true);
    surroundings(m);
    blankets(m);
    lawn(m);
    for &Cover(p, r, k) in layout {
        cover(m, p, r, k);
    }
    // The geese own the place: on the banks, the picnic and the stage.
    let mut nests: Vec<V> = vec![];
    for i in 0..76 {
        let (a, b) = (hash(i), hash(i + 500));
        let (q, y) = match i % 6 {
            0 | 1 => (V(a * 70. - 35., 24.2 + b * 9.), 0.),
            2 => (V(-35. - a * 5., b * 50. - 25.), 0.),
            3 => (V(34.6 + a * 2.6, b * 40. - 18.), 0.),
            4 => (
                V(
                    -20. + a * 3.5 + if b > 0.5 { 32. } else { 0. },
                    -23.6 - b * 1.2,
                ),
                0.,
            ),
            _ => (V(HALL.0 + (a - 0.5) * 30., HALL.1 + 1.4), 0.6),
        };
        if nests.iter().any(|&n| (n - q).len() < 1.3) {
            continue;
        }
        nests.push(q);
        goose(m, q, y, V(1., 0.).rot(i as f32 * 2.4), i % 3 == 0, None);
    }
    goose(m, STAND + V(0., 4.4), 1.1, V(0.3, 0.95), false, None);
}
/// The old electric fountain ran through these colors.
pub(super) const PRISM: [u32; 5] = [0xff5a6e, 0xffb84a, 0x59e08c, 0x4ec4ff, 0xb87cff];
pub(super) fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    jets(m, lights, FOUNTAIN, t);
    // Evening glitter, warmest below the pavilion.
    for i in 0..150 {
        let phase = t * (0.7 + hash(i)) + hash(i + 31) * 9.;
        let on = phase.fract();
        let n = i + 150 * (phase as i32 % 7);
        let p = V(hash(n + 11) * 46. - 23., -20.2 + hash(n + 77) * 14.);
        let w = 0.17 * (on * PI).sin();
        let k = if (p.0 - HALL.0).abs() < 15. && p.1 < -14. {
            0xffc36a
        } else {
            0xffe8c8
        };
        m.glow(|m| m.line(p - V(w, 0.), p + V(w, 0.), 0.039, 0.035, k));
    }
    // Families of geese paddle clear of the boats.
    for (i, &(x, z, r)) in [
        (-4.6, -7.4, 1.6),
        (19.5, -8.6, 1.5),
        (-20., -17.8, 1.4),
        (11.6, -17.6, 1.3),
    ]
    .iter()
    .enumerate()
    {
        for j in 0..3 {
            let a = t * 0.28 + i as f32 * 2. - j as f32 * 0.62;
            let v = V(r, 0.).rot(a);
            goose(
                m,
                V(x + v.0, z + v.1 * 0.6),
                -0.17,
                V(-v.1, v.0 * 0.6).unit(),
                false,
                None,
            );
        }
    }
    // A flock in a V goes over the lake and out towards the mountains.
    let lead = V(-50. + (t * 5.) % 110., -21. + 3. * (t * 0.2).sin());
    flock(m, lead, t);
    flag(m, HALL, t);
}
pub(super) fn jets(m: &mut Mesh, lights: &mut Vec<Light>, basin: V, t: f32) {
    // Jets: a tall one in the middle and a ring that leans inward.
    let step = (t * 0.35) as usize;
    let jet = |m: &mut Mesh, a: V, b: V, h: f32, k: u32| {
        let at = |i: i32| {
            let u = i as f32 / 8.;
            pt(a + (b - a) * u, 1.2 + 4. * h * u * (1. - u))
        };
        for i in 0..8 {
            let (p, q) = (at(i), at(i + 1));
            let w = 0.03 + 0.009 * i as f32;
            m.glow(|m| {
                m.quad(
                    [
                        [p[0] - w, p[1], p[2]],
                        [p[0] + w, p[1], p[2]],
                        [q[0] + w, q[1], q[2]],
                        [q[0] - w, q[1], q[2]],
                    ],
                    k,
                    0.75,
                );
            });
        }
    };
    for i in 0..20 {
        let v = V(1., 0.).rot(i as f32 * TAU / 20.);
        let h = 1.5 + 0.35 * (t * 2.2 + i as f32 * 1.05).sin();
        jet(
            m,
            basin + v * 0.45,
            basin + v * 1.95,
            h,
            PRISM[(step + i % 2) % 5],
        );
    }
    for i in 0..5 {
        let v = V(0.16, 0.).rot(i as f32 * TAU / 5.);
        jet(
            m,
            basin + v,
            basin + v * 3.,
            3.1 + 0.4 * (t * 1.7).sin(),
            0xdff4ff,
        );
    }
    lights.push(light::light(basin, 2.6, 10., PRISM[step % 5], 20.));
}
pub(super) fn flock(m: &mut Mesh, lead: V, t: f32) {
    for i in 0..7_i32 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let back = ((i + 1) / 2) as f32;
        let flap = 0.5 * (t * 9. + i as f32).sin();
        goose(
            m,
            lead + V(-1.5 * back, side * 1.2 * back),
            10.,
            V(1., 0.),
            false,
            Some(flap),
        );
    }
}
pub(super) fn flag(m: &mut Mesh, hall: V, t: f32) {
    let pole = hall + V(0., -3.2);
    let wave = |i: i32| 0.12 * i as f32 * 0.3 * (t * 5. - i as f32 * 0.9).sin();
    for i in 0..6 {
        let x = |i: i32| pole.0 + 0.05 + i as f32 * 0.33;
        for (j, k) in [0x2b4f9c, 0xfbf8f0, 0x2b4f9c].into_iter().enumerate() {
            let y = 13.4 - 0.42 * j as f32;
            m.quad(
                [
                    [x(i), y, pole.1 + wave(i)],
                    [x(i + 1), y, pole.1 + wave(i + 1)],
                    [x(i + 1), y - 0.42, pole.1 + wave(i + 1)],
                    [x(i), y - 0.42, pole.1 + wave(i)],
                ],
                if i < 3 && i > 0 && j == 1 {
                    0xd0342c
                } else {
                    k
                },
                1.,
            );
        }
    }
}
