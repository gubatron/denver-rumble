use super::*;
use crate::render::denver::{lettering, sign};
use std::f32::consts::{PI, TAU};
pub(super) const ARENA: Arena = Arena {
    area: "Golden Triangle, Denver",
    focus: V(7.8, -32.8),
    reach: 37.,
    ground: 0x8f8d8a,
    env,
    signs: &[],
    build,
    live,
};
pub(super) const TITANIUM: u32 = 0xa0a7aa;
pub(super) const STEEL: u32 = 0x94a0b1;
pub(super) const SEAM: u32 = 0x6a737c;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const NIGHT: u32 = 0x273846;
pub(super) const SNOW: u32 = 0xe8e9ea;
pub(super) const GRANITE: u32 = 0x77757a;
pub(super) const PALE: u32 = 0xb9b5ae;
pub(super) const TILE: u32 = 0x868d92;
pub(super) const COPPER: u32 = 0xb06a3c;
pub(super) const LIMESTONE: u32 = 0xd6c6a4;
pub(super) const CRATE: u32 = 0xe4a566;
pub(super) const BATTEN: u32 = 0xbb7244;
pub(super) const GILT: u32 = 0xc9952f;
pub(super) const BLUE: u32 = 0x2b6f9e;

/// A bright winter morning after the first dusting. The low sun rakes the
/// titanium from the left, so every facet takes a different tone.
fn env() -> Env {
    Env {
        sun: light::toward(-0.95, 0.80, 0.42),
        sun_color: [6.0, 5.2, 4.2],
        sky: [0.56, 0.70, 0.96],
        ground: [0.40, 0.39, 0.41],
        backdrop: [0.03, 0.04, 0.055],
        exposure: 0.54,
        wet: 0.22,
        lamps: 0.,
        haze: 0.,
        tints: [[0.94, 0.99, 1.09], [1.05, 1.0, 0.95]],
    }
}

pub(super) fn mul(a: Pt, k: f32) -> Pt {
    a.map(|v| v * k)
}
pub(super) fn sub(a: Pt, b: Pt) -> Pt {
    plus(a, mul(b, -1.))
}
pub(super) fn dot(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: Pt, b: Pt) -> Pt {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn norm(a: Pt) -> Pt {
    mul(a, 1. / dot(a, a).sqrt().max(1e-5))
}
pub(super) fn mix(a: Pt, b: Pt, t: f32) -> Pt {
    plus(mul(a, 1. - t), mul(b, t))
}
/// Repeatable noise in 0..1.
pub(super) fn chance(a: f32, b: f32) -> f32 {
    ((a * 12.9898 + b * 78.233).sin() * 43758.547).rem_euclid(1.)
}
/// Thin rod between two points.
pub(super) fn stick(m: &mut Mesh, a: Pt, b: Pt, w: f32, k: u32) {
    let d = norm(sub(b, a));
    let u = norm(cross(
        d,
        if d[1].abs() > 0.9 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        },
    ));
    let v = cross(d, u);
    let at = |i: usize| {
        let (s, c) = (i as f32 * TAU / 4.).sin_cos();
        plus(mul(u, c * w * 0.7), mul(v, s * w * 0.7))
    };
    for i in 0..4 {
        let (p, q) = (at(i), at(i + 1));
        m.quad([plus(a, p), plus(a, q), plus(b, q), plus(b, p)], k, 1.);
    }
}
/// Upright cone or tapered drum.
pub(super) fn cone(m: &mut Mesh, p: V, (y, h): (f32, f32), (r, top): (f32, f32), k: u32, n: usize) {
    for i in 0..n {
        let v = |j: usize, r: f32| p + V(r, 0.).rot(j as f32 * TAU / n as f32);
        m.quad(
            [
                pt(v(i, r), y),
                pt(v(i + 1, r), y),
                pt(v(i + 1, top), y + h),
                pt(v(i, top), y + h),
            ],
            k,
            1.,
        );
        m.tri(
            pt(p, y + h),
            pt(v(i, top), y + h),
            pt(v(i + 1, top), y + h),
            k,
            1.,
        );
    }
}
/// A painter's easel with a picture on it.
pub(super) fn easel(m: &mut Mesh, p: V, n: usize) {
    let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
    for x in [-0.5, 0.5] {
        stick(m, at(x, 0., 0.25), at(x * 0.2, 2.3, -0.2), 0.08, BATTEN);
    }
    stick(m, at(0., 0., -0.8), at(0., 2.2, -0.2), 0.08, BATTEN);
    m.bx(at(0., 0.75, 0.16), [1.2, 0.08, 0.16], BATTEN);
    let [sky, sun, land] = [
        [0x7fa9c4, 0xf0ece0, 0x4d5f86],
        [0xeb9a4a, 0xc0392b, 0x33406b],
        [0xe5e0d5, 0x1f6f8f, 0xe2a72f],
    ][n % 3];
    m.bx(at(0., 1.35, 0.08), [1.3, 1.05, 0.08], 0xf0ece0);
    m.bx(at(0., 1.35, 0.13), [1.14, 0.9, 0.03], sky);
    m.bx(at(0.24, 1.55, 0.155), [0.3, 0.3, 0.03], sun);
    m.tri(
        at(-0.57, 0.9, 0.18),
        at(0.57, 0.9, 0.18),
        at(-0.2, 1.5, 0.18),
        land,
        1.,
    );
}
/// Rounded body part of a sculpture.
pub(super) fn blob(m: &mut Mesh, c: Pt, r: Pt, k: u32) {
    let at = |i: usize, j: usize| {
        let (s, t) = (i as f32 * TAU / 14., j as f32 * PI / 8. - PI / 2.);
        [
            c[0] + r[0] * t.cos() * s.cos(),
            c[1] + r[1] * t.sin(),
            c[2] + r[2] * t.cos() * s.sin(),
        ]
    };
    for i in 0..14 {
        for j in 0..8 {
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                k,
                1.,
            );
        }
    }
}
/// Ornament that keeps its shape when the arena grows.
pub(super) fn bead(m: &mut Mesh, c: Pt, r: Pt, k: u32) {
    m.rigid(c, |m| blob(m, c, r, k));
}
/// How one wall is covered: panel width and height, colors of panel and seam,
/// lean of the courses, and how much snow lies on it.
#[derive(Clone, Copy)]
pub(super) struct Skin {
    size: V,
    panel: u32,
    seam: u32,
    lean: f32,
    snow: f32,
}
pub(super) const CLAD: Skin = Skin {
    size: V(1.25, 0.85),
    panel: TITANIUM,
    seam: SEAM,
    lean: 0.,
    snow: 0.,
};
/// Covers a flat convex polygon with staggered panels. `inside` is any point
/// behind it. Panels sit a little unevenly, so each reflects its own bit of sky.
pub(super) fn clad(m: &mut Mesh, poly: &[Pt], inside: Pt, s: Skin) {
    let mut n = norm(cross(sub(poly[1], poly[0]), sub(poly[2], poly[0])));
    if dot(n, sub(poly[0], inside)) < 0. {
        n = mul(n, -1.);
    }
    // Every facet keeps a tone of its own, so the folds read from afar.
    let tone = if s.panel == TITANIUM {
        // Walls mirror the dark paving, so they start out brighter than roofs.
        1.95 - 0.38 * n[1].max(0.)
    } else {
        0.94
    };
    for i in 1..poly.len() - 1 {
        m.tri(poly[0], poly[i], poly[i + 1], s.seam, 1.);
    }
    let flat = norm(cross(
        if n[1].abs() > 0.95 {
            [0., 0., -1.]
        } else {
            [0., 1., 0.]
        },
        n,
    ));
    let up = cross(n, flat);
    let (sin, cos) = s.lean.sin_cos();
    let u = plus(mul(flat, cos), mul(up, sin));
    let v = cross(n, u);
    let spot: Vec<V> = poly
        .iter()
        .map(|&p| V(dot(sub(p, poly[0]), u), dot(sub(p, poly[0]), v)))
        .collect();
    let middle = spot.iter().fold(V(0., 0.), |a, &b| a + b) * (1. / spot.len() as f32);
    let span = |f: fn(f32, f32) -> f32, g: fn(&V) -> f32| spot.iter().map(g).reduce(f).unwrap();
    let (x0, x1) = (span(f32::min, |p| p.0), span(f32::max, |p| p.0));
    let (y0, y1) = (span(f32::min, |p| p.1), span(f32::max, |p| p.1));
    let (w, h) = (s.size.0, s.size.1);
    for j in 0..((y1 - y0) / h).ceil() as i32 {
        for i in -1..((x1 - x0) / w).ceil() as i32 {
            let (a, b) = (
                x0 + (i as f32 + j as f32 * 0.37 % 1.) * w,
                y0 + j as f32 * h,
            );
            let g = 0.02;
            let mut cell = vec![
                V(a + g, b + g),
                V(a + w - g, b + g),
                V(a + w - g, b + h - g),
                V(a + g, b + h - g),
            ];
            for e in 0..spot.len() {
                let (p, q) = (spot[e], spot[(e + 1) % spot.len()]);
                let d = (q - p).unit();
                let mut side = V(-d.1, d.0);
                if side.0 * (middle.0 - p.0) + side.1 * (middle.1 - p.1) < 0. {
                    side = side * -1.;
                }
                let depth = |c: V| side.0 * (c.0 - p.0) + side.1 * (c.1 - p.1) - 0.03;
                let mut kept = vec![];
                for c in 0..cell.len() {
                    let (c, d) = (cell[c], cell[(c + 1) % cell.len()]);
                    let (f, g) = (depth(c), depth(d));
                    if f >= 0. {
                        kept.push(c);
                    }
                    if f * g < 0. {
                        kept.push(c + (d - c) * (f / (f - g)));
                    }
                }
                cell = kept;
            }
            if cell.len() < 3 {
                continue;
            }
            let (r, q) = (chance(a, b + n[0]), chance(b, a + n[2]));
            let tilt = V(r - 0.5, q - 0.5) * 0.05;
            let put = |c: V| {
                let lift = 0.05 + (c.0 - a) * tilt.0 + (c.1 - b) * tilt.1;
                plus(poly[0], plus(plus(mul(u, c.0), mul(v, c.1)), mul(n, lift)))
            };
            let white = chance(a * 0.13, b * 0.17) * 0.5 + r * 0.5 < s.snow;
            let (k, shade) = if white {
                (SNOW, 1.)
            } else {
                let k = match (s.panel, (r * 7.) as u32) {
                    (TITANIUM, 0) => 0x9ca9bb,
                    (TITANIUM, 1) => 0x99aebb,
                    (k, _) => k,
                };
                // A few panels catch the sky like a mirror.
                if s.panel == TITANIUM && r > 0.93 {
                    (0xa0a7aa, 1.8 + 0.2 * q)
                } else {
                    (k, tone * (0.92 + 0.13 * q))
                }
            };
            for c in 1..cell.len() - 1 {
                m.tri(put(cell[0]), put(cell[c]), put(cell[c + 1]), k, shade);
            }
        }
    }
}
/// A slashed window on a wall given by four corners. Points are fractions
/// along the first edge and up the wall.
pub(super) fn slash(m: &mut Mesh, wall: [Pt; 4], inside: Pt, cut: [(f32, f32); 4]) {
    let mut n = norm(cross(sub(wall[1], wall[0]), sub(wall[3], wall[0])));
    if dot(n, sub(wall[0], inside)) < 0. {
        n = mul(n, -1.);
    }
    let q = cut.map(|(a, b)| mix(mix(wall[0], wall[1], a), mix(wall[3], wall[2], a), b));
    let c = mul(q.iter().fold([0.; 3], |a, &b| plus(a, b)), 0.25);
    let ring = |out: f32, h: f32| q.map(|p| plus(plus(p, mul(norm(sub(p, c)), out)), mul(n, h)));
    let (outer, inner) = (ring(0.16, 0.13), ring(0., 0.13));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad([outer[i], outer[j], inner[j], inner[i]], STEEL, 1.35);
    }
    m.quad(ring(0., 0.09), GLASS, 1.);
    // Mullions across the long way.
    let long = |a: Pt, b: Pt| dot(sub(a, b), sub(a, b)).sqrt();
    let k = usize::from(long(q[0], q[1]) < long(q[1], q[2]));
    let bars = (long(q[k], q[k + 1]) / 1.1) as usize;
    let e = ring(0., 0.12);
    for i in 1..bars {
        let t = i as f32 / bars as f32;
        stick(
            m,
            mix(e[k], e[k + 1], t),
            mix(e[(k + 3) % 4], e[(k + 2) % 4], t),
            0.05,
            SEAM,
        );
    }
}
/// A leaning block: a base polygon pushed along `lean` and cut off by a
/// sloping roof. `roof` is the height at the first three corners.
pub(super) fn shard(m: &mut Mesh, base: &[V], lean: V, roof: Pt, s: Skin) -> Vec<[Pt; 4]> {
    // Roof height as a plane over the base.
    let (a, b, c) = (base[0], base[1] - base[0], base[2] - base[0]);
    let area = b.0 * c.1 - b.1 * c.0;
    let (p, q) = (roof[1] - roof[0], roof[2] - roof[0]);
    let slope = V((p * c.1 - q * b.1) / area, (q * b.0 - p * c.0) / area);
    let top: Vec<Pt> = base
        .iter()
        .map(|&v| {
            let h = roof[0] + slope.0 * (v.0 - a.0) + slope.1 * (v.1 - a.1);
            pt(v + lean * h, h)
        })
        .collect();
    let mid = base.iter().fold(V(0., 0.), |a, &b| a + b) * (1. / base.len() as f32);
    let inside = pt(mid + lean * 2., 2.);
    let mut walls = vec![];
    for i in 0..base.len() {
        let j = (i + 1) % base.len();
        let wall = [pt(base[i], 0.), pt(base[j], 0.), top[j], top[i]];
        clad(m, &wall, inside, s);
        walls.push(wall);
    }
    clad(
        m,
        &top,
        inside,
        Skin {
            snow: 0.21,
            lean: 0.4,
            ..s
        },
    );
    walls
}
/// A solid that runs from a polygon to a single point.
pub(super) fn spike(m: &mut Mesh, base: &[Pt], tip: Pt, s: Skin) {
    let c = mul(
        base.iter().fold([0.; 3], |a, &b| plus(a, b)),
        1. / base.len() as f32,
    );
    let inside = mix(c, tip, 0.2);
    for i in 0..base.len() {
        let j = (i + 1) % base.len();
        let up = norm(cross(sub(base[j], base[i]), sub(tip, base[i])))[1].abs();
        let above = base[i][1] + base[j][1] > 2. * c[1];
        let snow = if up > 0.6 && above { 0.2 } else { 0. };
        clad(m, &[base[i], base[j], tip], inside, Skin { snow, ..s });
    }
}
pub(super) fn hamilton(m: &mut Mesh) {
    // Low galleries, leaning out over the entrance.
    let base = [V(13., -25.), V(34., -24.6), V(36., -40.), V(11., -40.)];
    let walls = shard(m, &base, V(-0.05, 0.14), [10., 8.2, 11.], CLAD);
    let inside = [20., 3., -34.];
    for cut in [
        [(0.05, 0.62), (0.34, 0.80), (0.33, 0.86), (0.04, 0.70)],
        [(0.40, 0.50), (0.44, 0.50), (0.53, 0.93), (0.51, 0.93)],
        [(0.58, 0.88), (0.90, 0.56), (0.92, 0.63), (0.60, 0.94)],
        [(0.72, 0.52), (0.76, 0.52), (0.70, 0.70), (0.68, 0.70)],
    ] {
        slash(m, walls[0], inside, cut);
    }
    // The tall shard behind, leaning the other way.
    let base = [V(19., -31.), V(30., -29.), V(33., -42.), V(17., -42.)];
    let lean = Skin { lean: 0.22, ..CLAD };
    let walls = shard(m, &base, V(0.20, 0.10), [15., 21.5, 17.], lean);
    let inside = [25., 3., -36.];
    slash(
        m,
        walls[0],
        inside,
        [(0.12, 0.62), (0.2, 0.62), (0.62, 0.95), (0.56, 0.95)],
    );
    slash(
        m,
        walls[0],
        inside,
        [(0.62, 0.58), (0.94, 0.70), (0.94, 0.76), (0.62, 0.63)],
    );
    slash(
        m,
        walls[3],
        inside,
        [(0.2, 0.7), (0.8, 0.82), (0.8, 0.87), (0.2, 0.76)],
    );
    // A wedge at the far right that lifts off the ground.
    let base = [V(33., -26.), V(43., -28.), V(44., -40.), V(32., -40.)];
    let walls = shard(m, &base, V(0.32, 0.06), [8., 14.5, 10.], lean);
    slash(
        m,
        walls[0],
        [38., 3., -34.],
        [(0.1, 0.45), (0.8, 0.72), (0.82, 0.8), (0.1, 0.53)],
    );
    // Entrance: glass wedge, canopy and the museum's name.
    for i in 0..18 {
        let x = 14.3 + i as f32 * 1.06;
        m.bx(
            [x, 1.55, -24.55],
            [1.0, 3.1, 0.3],
            if i % 3 == 1 { NIGHT } else { GLASS },
        );
        m.bx([x + 0.53, 1.55, -24.38], [0.1, 3.1, 0.14], STEEL);
        m.bx([x, 2.3, -24.38], [1., 0.07, 0.12], STEEL);
    }
    for x in [21.6, 23.35] {
        m.bx([x - 0.3, 1.1, -24.3], [0.06, 0.9, 0.12], 0xd8dde2);
    }
    m.bx([23.3, 3.45, -24.], [20.6, 0.26, 1.7], STEEL);
    m.bx([23.3, 3.6, -24.], [20.4, 0.06, 1.5], SNOW);
    m.bx([23.3, 4.55, -23.5], [20., 1.9, 0.24], 0x1d262e);
    lettering(
        m,
        [23.3, 4.55, -23.35],
        V(1., 0.),
        "DENVER ART MUSEUM",
        0.182,
        0xf3f6fa,
    );
}
/// The prow reaches across 13th Avenue towards the Ponti building.
pub(super) fn prow(m: &mut Mesh) {
    let base = [
        [15.5, 3.4, -24.],
        [21., 13.5, -26.5],
        [23., 13., -40.],
        [15.5, 3.4, -40.],
    ];
    let tip = [-6.5, 14.2, -25.];
    spike(
        m,
        &base,
        tip,
        Skin {
            lean: -0.12,
            ..CLAD
        },
    );
    let front = [
        base[0],
        base[1],
        mix(base[1], tip, 0.9),
        mix(base[0], tip, 0.9),
    ];
    let inside = [10., 12., -30.];
    slash(
        m,
        front,
        inside,
        [(0.30, 0.10), (0.38, 0.10), (0.78, 0.55), (0.66, 0.55)],
    );
    slash(
        m,
        front,
        inside,
        [(0.70, 0.08), (0.92, 0.26), (0.86, 0.29), (0.63, 0.10)],
    );
}
/// Ponti's fortress: a folded wall of grey glass tile, cut with slits.
pub(super) fn ponti(m: &mut Mesh, at: V, size: f32, h: f32, seed: f32) {
    let n = 12;
    let ring: Vec<V> = (0..n)
        .map(|i| {
            // Flat faces of uneven width, some stepping back.
            let a = i as f32 * TAU / n as f32 + PI / n as f32;
            let r = size * [1., 1.08, 0.94][(i + seed as usize) % 3];
            at + V(r, 0.).rot(a)
        })
        .collect();
    fortress(m, &ring, at, h, seed);
}
/// Walls of glass tile around any outline. `at` is a point inside.
pub(super) fn fortress(m: &mut Mesh, ring: &[V], at: V, h: f32, seed: f32) {
    let n = ring.len();
    let tiles = Skin {
        size: V(0.5, 0.62),
        panel: TILE,
        seam: 0x74797d,
        lean: 0.,
        snow: 0.,
    };
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let out = ((a + b) * 0.5 - at).unit();
        // Nobody sees the back.
        if out.1 < -0.3 && out.0 > -0.5 {
            continue;
        }
        let top = h - 1.2 * ((i * 5 + seed as usize) % 3) as f32;
        clad(
            m,
            &[pt(a, 0.), pt(b, 0.), pt(b, top), pt(a, top)],
            pt(at, 1.),
            tiles,
        );
        let d = (b - a).unit();
        let len = (b - a).len();
        for j in 0..16 {
            let r = chance(j as f32 + seed, i as f32 * 1.7);
            let q = chance(i as f32 + 3.1, j as f32 * 2.3 + seed);
            let (w, tall) = if q > 0.72 {
                (0.62, 0.5)
            } else {
                (0.2, 1.1 + 1.5 * r)
            };
            let y = 1.6 + (j / 2) as f32 * (top - 4.2) / 7. + r * 0.5;
            let x = len * (0.12 + 0.36 * r + if j % 2 == 0 { 0. } else { 0.42 });
            let p = a + d * x + out * 0.1;
            m.oriented(pt(p, y), [w + 0.16, tall + 0.16, 0.1], 0xaab1b5, d);
            m.oriented(pt(p + out * 0.05, y), [w, tall, 0.09], NIGHT, d);
        }
        // Battlements: tall openings under a thin coping.
        for j in 0..3 {
            let p = a + d * (len * (j as f32 + 0.5) / 3.) + out * 0.12;
            m.oriented(pt(p, top - 0.95), [len * 0.17, 1.1, 0.08], 0xaebccb, d);
        }
        let c = (a + b) * 0.5;
        m.oriented(pt(c, top + 0.06), [len + 0.1, 0.16, 0.4], SNOW, d);
    }
    for i in 0..n {
        m.tri(
            pt(at, h - 2.6),
            pt(ring[i], h - 2.6),
            pt(ring[(i + 1) % n], h - 2.6),
            0x74797d,
            1.,
        );
    }
}
/// The round welcome center in fluted glass.
pub(super) fn welcome(m: &mut Mesh, at: V, r: f32) {
    m.drum(at, 0., 0.3, r + 0.5, PALE, 48);
    let n = 42;
    for (y, h, r) in [(0.3, 2.5, r - 0.7), (3.2, 3., r)] {
        for i in 0..n {
            let a = |t: f32| (i as f32 + t) * TAU / n as f32;
            let p = |j: usize| {
                let t = j as f32 / 5.;
                at + V(r + 0.34 * (t * PI).sin(), 0.).rot(a(t))
            };
            for j in 0..5 {
                let k = if j < 4 { 0x9ca9bb } else { 0x254458 };
                m.quad(
                    [
                        pt(p(j), y),
                        pt(p(j + 1), y),
                        pt(p(j + 1), y + h),
                        pt(p(j), y + h),
                    ],
                    k,
                    1.25,
                );
            }
            let v = p(0);
            m.oriented(
                pt(v, y + h / 2.),
                [0.09, h, 0.09],
                0xe5ebee,
                V(1., 0.).rot(a(0.)),
            );
        }
    }
    m.drum(at, 2.75, 0.5, r + 0.55, 0xe4e6e4, 48);
    m.drum(at, 6.2, 0.45, r + 0.65, 0xe4e6e4, 48);
    m.drum(at, 6.65, 0.05, r + 0.3, SNOW, 48);
    m.drum(at, 6.7, 0.5, r * 0.45, 0x9caabd, 28);
    m.bx([at.0 + 1.5, 7., at.1 + 3.2], [1.6, 0.6, 1.1], 0x83949b);
}
pub(super) fn welcome_sign(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for x in [-3.7, 3.7] {
            m.bx(pt(q + V(x, 0.), 1.5), [0.14, 3., 0.14], 0x33393f);
        }
        m.bx(pt(q, 3.1), [8.6, 1., 0.2], 0x1d262e);
        lettering(
            m,
            pt(q + V(0., 0.13), 3.1),
            V(1., 0.),
            "WELCOME CENTER",
            0.09,
            0xf3f6fa,
        );
    });
}
/// The library by Michael Graves: a village of coloured blocks round a drum.
pub(super) fn library(m: &mut Mesh) {
    // Center x and z, size, height, wall color, window spacing.
    for (x, z, w, d, h, k) in [
        (46., -13., 12., 9., 11., LIMESTONE),
        (45., 6., 13., 9., 10., LIMESTONE),
        (42.5, -6.3, 7., 4.6, 13.5, 0x5d7f68),
        (43., 1.4, 7., 4., 8.6, 0xa85440),
        (44., 12.4, 8., 4., 6.4, 0x4f6f86),
    ] {
        block(m, V(x, z), V(w, d), h, k);
    }
    rotunda(m, V(41.5, -1.6));
    yearling(m, V(37.4, 10.6), 0.);
}
/// One of its blocks, windows facing the camera.
pub(super) fn block(m: &mut Mesh, V(x, z): V, V(w, d): V, h: f32, k: u32) {
    m.bx([x, h / 2., z], [w, h, d], k);
    m.bx([x, 0.6, z], [w + 0.2, 1.2, d + 0.2], 0x8b5a52);
    for y in [h * 0.36, h * 0.70] {
        m.bx([x, y, z], [w + 0.1, 0.12, d + 0.1], 0xa98f72);
    }
    m.bx([x, h, z], [w + 0.5, 0.34, d + 0.5], COPPER);
    m.bx([x, h + 0.2, z], [w - 0.1, 0.12, d - 0.1], SNOW);
    // Skylights, plant and a ladder of copper beams on each roof.
    for i in 0..(w / 3.) as i32 {
        let q = x - w / 2. + 1.8 + i as f32 * 2.9;
        m.bx([q, h + 0.45, z - d * 0.2], [1.5, 0.5, 1.2], 0x92a1a6);
        m.bx([q, h + 0.38, z + d * 0.22], [1.9, 0.4, 0.8], GLASS);
        m.bx([q, h + 0.3, z + d * 0.22], [2.1, 0.34, 1.], PALE);
    }
    let side = x - w / 2. - 0.03;
    let n = (d / 0.95) as i32;
    for i in 0..n {
        let q = z + (i as f32 - (n - 1) as f32 / 2.) * 0.92;
        for j in 0..(h / 1.75) as i32 {
            let y = 2. + j as f32 * 1.6;
            if y > h - 0.9 {
                continue;
            }
            m.bx([side, y, q], [0.14, 1., 0.66], 0xefe5cb);
            m.bx([side - 0.06, y, q], [0.1, 0.8, 0.48], GLASS);
            m.bx([side - 0.1, y, q], [0.08, 0.8, 0.06], COPPER);
        }
    }
    for i in 0..(w / 1.05) as i32 {
        for j in 0..(h / 1.75) as i32 {
            let (q, y) = (x - w / 2. + 0.6 + i as f32 * 1.02, 2. + j as f32 * 1.6);
            if y < h - 0.9 {
                m.bx([q, y, z + d / 2. + 0.05], [0.56, 0.9, 0.12], GLASS);
            }
        }
    }
}
/// The drum, with its crown of copper beams.
pub(super) fn rotunda(m: &mut Mesh, p: V) {
    m.drum(p, 0., 14.6, 4., 0xb4705e, 40);
    for (y, h, k) in [
        (0., 1.4, 0x7c4a45),
        (4.6, 0.2, 0xe2cda8),
        (9.4, 0.2, 0xe2cda8),
        (12.9, 0.3, 0x5d7f68),
    ] {
        m.drum(p, y, h, 4.1, k, 40);
    }
    for i in 0..20 {
        let d = V(1., 0.).rot(i as f32 * TAU / 20.);
        let side = V(-d.1, d.0);
        for y in [2.6, 3.8, 5.8, 7., 8.2, 10.4, 11.6] {
            m.oriented(pt(p + d * 4.02, y), [0.6, 0.7, 0.14], GLASS, side);
        }
        // Struts lean out and carry the ring.
        stick(m, pt(p + d * 3.7, 14.4), pt(p + d * 5.4, 17.), 0.22, COPPER);
        stick(
            m,
            pt(p + d * 3.9, 13.6),
            pt(p + d * 5.2, 16.6),
            0.12,
            0x8d4f2c,
        );
        stick(
            m,
            pt(p + d * 3.2, 17.05),
            pt(p + d * 6., 17.05),
            0.2,
            COPPER,
        );
    }
    for (r, w) in [(5.7, 0.7), (4.4, 0.45), (3.3, 0.35)] {
        m.ring(p, 17.2, r, w, COPPER, 40);
        m.ring(p, 17., r, w, 0x8d4f2c, 40);
    }
    m.drum(p, 14.6, 0.06, 3.6, SNOW, 28);
    m.bx(pt(p - V(4.2, 0.), 3.9), [0.2, 1.3, 13.], 0x3c564a);
    lettering(
        m,
        pt(p - V(4.35, 0.), 3.9),
        V(0., 1.),
        "PUBLIC LIBRARY",
        0.14,
        0xffe6b4,
    );
}
/// A pinto on a giant red chair.
pub(super) fn yearling(m: &mut Mesh, q: V, y: f32) {
    let red = 0xc22a22;
    m.rigid(pt(q, y), |m| {
        m.bx(pt(q, y + 3.6), [2.6, 0.26, 2.6], red);
        for (x, z) in [(-1.15, -1.15), (1.15, -1.15), (-1.15, 1.15), (1.15, 1.15)] {
            m.bx(pt(q + V(x, z), y + 1.8), [0.26, 3.6, 0.26], red);
            for h in [1.2, 2.4] {
                m.bx(pt(q + V(x, 0.), y + h), [0.12, 0.12, 2.3], red);
                m.bx(pt(q + V(0., z), y + h), [2.3, 0.12, 0.12], red);
            }
        }
        for z in [-1.15, -0.4, 0.4, 1.15] {
            m.bx(pt(q + V(1.15, z), y + 5.2), [0.2, 3.2, 0.2], red);
        }
        m.bx(pt(q + V(1.15, 0.), y + 6.7), [0.24, 0.5, 2.6], red);
        beast(m, q, y + 3.73, V(0., 1.), 0.66, [0x7b4a2c, 0xeee6d8], false);
    });
}
/// A standing animal. Colors are coat and patches.
pub(super) fn beast(m: &mut Mesh, p: V, y: f32, f: V, k: f32, [coat, patch]: [u32; 2], cow: bool) {
    let side = V(-f.1, f.0);
    let at = |a: f32, h: f32, b: f32| pt(p + f * (a * k) + side * (b * k), y + h * k);
    // Rings from tail to nose: along, height, half width, half height.
    let rings: &[(f32, f32, f32, f32)] = if cow {
        &[
            (-1.72, 1.9, 0.02, 0.02),
            (-1.66, 1.84, 0.42, 0.4),
            (-1.35, 1.74, 0.64, 0.56),
            (-0.6, 1.62, 0.68, 0.6),
            (0.2, 1.58, 0.72, 0.62),
            (0.85, 1.66, 0.6, 0.62),
            (1.2, 1.88, 0.36, 0.5),
            (1.5, 2.18, 0.25, 0.34),
            (1.75, 2.38, 0.29, 0.29),
            (2., 2.32, 0.25, 0.25),
            (2.35, 2.08, 0.17, 0.17),
            (2.52, 1.96, 0.19, 0.17),
            (2.6, 1.92, 0.02, 0.02),
        ]
    } else {
        &[
            (-1.5, 2.2, 0.02, 0.02),
            (-1.42, 2.15, 0.36, 0.42),
            (-0.9, 2.1, 0.5, 0.52),
            (0., 2., 0.46, 0.46),
            (0.8, 2.12, 0.46, 0.52),
            (1.15, 2.45, 0.3, 0.46),
            (1.5, 2.95, 0.2, 0.36),
            (1.75, 3.3, 0.2, 0.28),
            (2.05, 3.22, 0.17, 0.22),
            (2.45, 2.9, 0.13, 0.15),
            (2.5, 2.86, 0.02, 0.02),
        ]
    };
    let n = 16;
    let spot = |(a, h, w, d): (f32, f32, f32, f32), i: usize| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        at(a, h + d * s, w * c)
    };
    for (j, r) in rings.windows(2).enumerate() {
        for i in 0..n {
            // Pintos are patched. Cattle only have a paler muzzle.
            let c = if cow {
                j + 3 >= rings.len()
            } else {
                chance((j / 2) as f32, (i / 4) as f32) > 0.55
            };
            let q = [
                spot(r[0], i),
                spot(r[1], i),
                spot(r[1], i + 1),
                spot(r[0], i + 1),
            ];
            m.quad(q, if c { patch } else { coat }, 1.);
        }
    }
    let (hip, w) = if cow { (1.45, 0.22) } else { (1.9, 0.17) };
    let (ear, top) = if cow { (1.7, 2.5) } else { (1.72, 3.5) };
    for b in [-1., 1.] {
        let out = if cow { 0.62 } else { 0.2 };
        let lift = if cow { -0.12 } else { 0.32 };
        stick(
            m,
            at(ear, top, b * 0.2),
            at(ear - 0.06, top + lift, b * out),
            0.15 * k,
            coat,
        );
        for a in [-1.3, 0.95] {
            stick(
                m,
                at(a, hip, b * 0.42),
                at(a - 0.05, 0.7, b * 0.42),
                w * 1.5 * k,
                coat,
            );
            stick(
                m,
                at(a - 0.05, 0.75, b * 0.42),
                at(a, 0., b * 0.42),
                w * k,
                coat,
            );
            m.bx(
                at(a + 0.04, 0.09, b * 0.42),
                [w * k * 1.3, 0.18 * k, w * k * 1.3],
                0x25211f,
            );
        }
    }
    if cow {
        m.bx(
            at(ear, top - 0.16, -0.58),
            [0.14 * k, 0.2 * k, 0.14 * k],
            GOLD,
        );
        m.bx(
            at(ear, top - 0.16, 0.58),
            [0.14 * k, 0.2 * k, 0.14 * k],
            GOLD,
        );
    }
    let tail = if cow { 2.1 } else { 2.4 };
    stick(m, at(-1.68, tail, 0.), at(-1.92, 0.9, 0.), 0.1 * k, coat);
    stick(m, at(-1.92, 1., 0.), at(-1.9, 0.5, 0.), 0.2 * k, 0x1d1a1b);
}
/// Broom and dustpan, far too big for anybody.
pub(super) fn sweep(m: &mut Mesh, broom: V, pan: V) {
    let (x, z) = (broom.0, broom.1);
    // Bristles splay a little towards the ground.
    for i in 0..34 {
        for j in 0..5 {
            let (u, v) = (i as f32 / 16.5 - 1., j as f32 / 2. - 1.);
            let k = [0xd9a441, 0xc88a2e, 0xe3b85c][(i * 7 + j * 3) % 3];
            stick(
                m,
                [x + u * 2.42, 0., z + v * 0.92],
                [x + u * 2.1, 2.45, z + v * 0.7],
                0.16,
                k,
            );
        }
    }
    m.bx([x, 1.1, z], [4.3, 2.2, 1.4], 0x9a6a22);
    m.bx([x, 2.72, z], [5., 0.96, 2.], BLUE);
    m.bx([x, 2.42, z], [5.06, 0.12, 2.06], 0xd8dde2);
    m.rigid([x, 3., z], |m| {
        stick(m, [x, 3., z], [x + 3.4, 13.6, z - 3.2], 0.42, BLUE);
        stick(m, [x, 3., z], [x + 0.5, 4.6, z - 0.47], 0.62, 0xd8dde2);
        blob(m, [x + 3.4, 13.6, z - 3.2], [0.34, 0.34, 0.34], 0xd8dde2);
    });
    // The pan: a sloping tray with raised sides, full of what was swept.
    let (x, z) = (pan.0, pan.1);
    m.bx([x, 0.36, z], [6.4, 0.72, 4.], 0x3a86b4);
    for s in [-1., 1.] {
        m.bx([x + s * 3.08, 0.6, z], [0.24, 1.2, 4.], BLUE);
    }
    m.bx([x, 0.6, z + 1.86], [6.4, 1.2, 0.28], BLUE);
    m.bx([x, 1.02, z + 1.86], [1.5, 0.12, 0.36], 0xd8dde2);
    for i in 0..44 {
        let (a, b) = (chance(i as f32, 1.), chance(i as f32, 2.));
        let q = V(x + (a - 0.5) * 5.4, z - 0.2 + (b - 0.5) * 2.8);
        let k = [0xe9e2d2, 0xc22a22, 0x3b444c, 0xd9a441, 0xf2f2ee][i % 5];
        let w = 0.4 + 0.5 * chance(a, b);
        m.rigid(pt(q, 0.7), |m| {
            m.oriented(pt(q, 0.9), [w, 0.42, w * 0.7], k, V(1., 0.).rot(a * 6.));
        });
    }
}
/// A gilded frame around whatever happens to stand behind it.
pub(super) fn frame(m: &mut Mesh, z: f32) {
    let x = 4.2;
    for s in [-1., 1.] {
        m.bx([s * x, 2.3, z], [1.2, 4.6, 1.2], GILT);
        for (w, d, k) in [
            (0.86, 1.32, 0xe0b54e),
            (0.5, 1.42, 0x8a5f1c),
            (0.24, 1.5, 0xf0cd70),
        ] {
            m.bx([s * x, 2.3, z], [w, 4.5, d], k);
        }
        for i in 0..6 {
            bead(
                m,
                [s * x, 0.5 + i as f32 * 0.74, z + 0.74],
                [0.2, 0.26, 0.1],
                0xf0cd70,
            );
        }
    }
    m.bx([0., 5.2, z], [9.6, 1.1, 1.2], GILT);
    for (h, d, k) in [
        (0.78, 1.32, 0xe0b54e),
        (0.46, 1.42, 0x8a5f1c),
        (0.22, 1.5, 0xf0cd70),
    ] {
        m.bx([0., 5.2, z], [9.4, h, d], k);
    }
    for i in -8..=8 {
        bead(
            m,
            [i as f32 * 0.46, 5.2, z + 0.74],
            [0.26, 0.2, 0.1],
            0xf0cd70,
        );
    }
    for s in [-1., 0., 1.] {
        bead(m, [s * x, 5.6, z + 0.4], [0.75, 0.6, 0.45], 0xe0b54e);
    }
    m.bx([0., 5.79, z], [9., 0.08, 0.9], SNOW);
    // The sill lies flush, so the picture is a gateway.
    m.bx([0., 0.02, z], [7.2, 0.04, 1.1], GILT);
    m.bx([0., 0.03, z], [7.2, 0.04, 0.4], 0x8a5f1c);
}
pub(super) fn crate_box(m: &mut Mesh, p: V, r: V, h: f32) {
    // Four to a stack, so that they still look like crates in the big arena.
    for (i, (x, z)) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)]
        .into_iter()
        .enumerate()
    {
        let q = p + V(x * r.0, z * r.1);
        one_crate(m, q, r * 0.5, h, [CRATE, 0xe89452, BATTEN, CRATE][i]);
    }
}
pub(super) fn one_crate(m: &mut Mesh, p: V, r: V, h: f32, wood: u32) {
    m.bx(
        pt(p, h / 2.),
        [r.0 * 2. - 0.16, h - 0.1, r.1 * 2. - 0.16],
        wood,
    );
    for y in [0.12, h - 0.12] {
        for s in [-1., 1.] {
            m.bx(
                pt(p + V(0., s * (r.1 - 0.06)), y),
                [r.0 * 2., 0.24, 0.12],
                0x67442e,
            );
            m.bx(
                pt(p + V(s * (r.0 - 0.06), 0.), y),
                [0.12, 0.24, r.1 * 2.],
                0x67442e,
            );
        }
    }
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        m.bx(
            pt(p + V(x * (r.0 - 0.09), z * (r.1 - 0.09)), h / 2.),
            [0.18, h, 0.18],
            0x67442e,
        );
    }
    let z = p.1 + r.1 + 0.01;
    stick(
        m,
        [p.0 - r.0 + 0.2, 0.3, z],
        [p.0 + r.0 - 0.2, h - 0.3, z],
        0.13,
        0x67442e,
    );
    // Shipping marks: this way up.
    let c = [p.0, h * 0.3, z + 0.09];
    m.rigid(c, |m| {
        for s in [-0.2, 0.2] {
            let at = |x: f32, y: f32| plus(c, [s + x, y, 0.]);
            m.tri(at(-0.13, 0.22), at(0.13, 0.22), at(0., 0.46), 0x3a2a20, 1.);
            m.bx(at(0., 0.1), [0.08, 0.24, 0.02], 0x3a2a20);
        }
    });
    if wood == CRATE {
        snow(m, p, h + 0.015, r.0 * 0.7);
    }
}
/// Irregular patch of snow, thin and grey towards the edge.
pub(super) fn snow(m: &mut Mesh, p: V, y: f32, r: f32) {
    let seed = p.0 * 1.3 + p.1 * 0.7;
    let v = |i: usize, k: f32| {
        let a = i as f32 * TAU / 22.;
        let lobes = 0.74 + 0.16 * (a * 2. + seed).sin() + 0.09 * (a * 5. - seed * 2.).sin();
        p + V(r * k * lobes, 0.).rot(a)
    };
    for i in 0..22 {
        let (a, b, c, d) = (v(i, 0.84), v(i + 1, 0.84), v(i + 1, 0.96), v(i, 0.96));
        m.tri(
            pt(p, y + 0.012),
            pt(a, y + 0.004),
            pt(b, y + 0.004),
            SNOW,
            0.97,
        );
        m.quad(
            [pt(a, y + 0.004), pt(b, y + 0.004), pt(c, y), pt(d, y)],
            0xc0c1c3,
            1.,
        );
    }
}
/// Bare branches with a few golden leaves still on them.
pub(super) fn bare_tree(m: &mut Mesh, p: V, y: f32, h: f32) {
    let bark = 0xcfc8ba;
    stick(m, pt(p, y), pt(p, y + h * 0.62), 0.17, bark);
    for i in 0..11 {
        let t = i as f32 / 11.;
        let d = V(1., 0.).rot(i as f32 * 2.4 + p.0);
        let a = pt(p, y + h * (0.28 + 0.34 * t));
        let b = plus(a, pt(d * (h * (0.30 - 0.15 * t)), h * 0.27));
        stick(m, a, b, 0.08, bark);
        for s in [-1., 1.] {
            let c = mix(a, b, 0.6);
            let e = plus(c, pt(d.rot(s * 0.8) * (h * 0.13), h * 0.13));
            stick(m, c, e, 0.045, bark);
            for (j, q) in [b, e, mix(c, e, 0.6)].into_iter().enumerate() {
                let w = 0.10 + 0.05 * chance(i as f32, j as f32 + p.1);
                let k = if (i + j) % 3 == 0 { 0xc9791f } else { 0xe0a52c };
                blob_leaf(m, plus(q, [s * 0.06, j as f32 * 0.04, 0.]), w, k);
            }
        }
    }
}
pub(super) fn blob_leaf(m: &mut Mesh, c: Pt, w: f32, k: u32) {
    let p = |x: f32, y: f32, z: f32| plus(c, [x * w, y * w, z * w]);
    m.quad(
        [
            p(-1., 0., 0.4),
            p(0., -1., 0.),
            p(1., 0., -0.4),
            p(0., 1., 0.),
        ],
        k,
        1.,
    );
    m.quad(
        [
            p(0., 0.4, 1.),
            p(-1., 0., 0.),
            p(0., -0.4, -1.),
            p(1., 0., 0.),
        ],
        k,
        0.85,
    );
}
pub(super) fn spruce(m: &mut Mesh, p: V, h: f32) {
    m.drum(p, 0., h * 0.2, 0.16, 0x67442e, 8);
    for i in 0..6 {
        let t = i as f32 / 6.;
        let (r, y) = (h * 0.30 * (1. - t * 0.86), h * (0.13 + 0.14 * i as f32));
        for j in 0..14 {
            // Drooping boughs with gaps between them, snow on every other tip.
            let d = |s: f32| V(1., 0.).rot((j as f32 + s) * TAU / 14. + i as f32);
            let reach = r * (0.84 + 0.3 * chance(j as f32, i as f32 + p.0));
            let top = pt(p, y + h * 0.21);
            let (a, b, c) = (
                pt(p + d(0.) * (reach * 0.72), y + 0.1),
                pt(p + d(0.5) * reach, y - 0.1),
                pt(p + d(1.) * (reach * 0.72), y + 0.1),
            );
            let k = if j % 2 == 0 { 0x3f5f58 } else { 0x4f746a };
            m.tri(top, a, b, k, 1.);
            m.tri(top, b, c, k, 0.9);
            if (i + j) % 2 == 0 {
                let up = [0., 0.05, 0.];
                m.tri(
                    plus(mix(top, b, 0.45), up),
                    plus(mix(a, b, 0.7), up),
                    plus(mix(c, b, 0.7), up),
                    SNOW,
                    1.,
                );
            }
        }
    }
}
pub(super) fn cover(m: &mut Mesh, &Cover(p, r, k): &Cover) {
    let left = p.0 < 0.;
    let w = r.0 * 2.;
    match (k, w) {
        (26, w) if w < 2. => {}
        (25, w) if w < 3.5 => {
            // A stray shard of the museum: a titanium vent.
            let c = [V(-1., 1.), V(1., 1.), V(1., -1.), V(-1., -1.)]
                .map(|v| p + V(v.0 * r.0, v.1 * r.1));
            let s = Skin {
                size: V(0.8, 0.5),
                lean: 0.3,
                ..CLAD
            };
            let walls = shard(m, &c, V(0., 0.), [3.15, 3.15, 3.15], s);
            slash(
                m,
                walls[0],
                pt(p, 1.),
                [(0.2, 0.2), (0.34, 0.2), (0.82, 0.82), (0.66, 0.82)],
            );
            slash(
                m,
                walls[3],
                pt(p, 1.),
                [(0.15, 0.6), (0.85, 0.3), (0.85, 0.42), (0.15, 0.74)],
            );
        }
        (25, w) if w > 5.5 => truck(m, p, left),
        (25, _) => {}
        (26, _) => {
            // Rough cast monoliths, stepped and notched.
            let c = 0x9a8d7c;
            m.bx(pt(p, 2.3), [w, 4.6, 2.], c);
            for (x, y, h) in [(-0.8, 1.3, 1.9), (0.1, 2.7, 2.6), (0.85, 1.7, 2.3)] {
                m.bx(pt(p + V(x, 1.), y), [0.42, h, 0.16], 0x7d7164);
                m.bx(pt(p + V(-r.0, x), y + 0.4), [0.16, h, 0.34], 0x7d7164);
            }
            m.bx(pt(p, 0.14), [w + 0.5, 0.28, 2.5], GRANITE);
            snow(m, p, 4.615, 0.8);
        }
        (23, w) if w > 4.6 && w < 5. => {
            // The Angus cow on one side, her calves on the other.
            m.bx(pt(p, 0.85), [w, 1.7, r.1 * 2.], PALE);
            m.bx(pt(p, 0.12), [w + 0.16, 0.24, r.1 * 2. + 0.16], GRANITE);
            for i in -2..=2 {
                m.bx(
                    pt(p + V(i as f32 * 0.96, 0.), 0.95),
                    [0.05, 1.3, r.1 * 2. + 0.03],
                    0x8f8b84,
                );
            }
            m.bx(pt(p + V(0.48, r.1), 1.1), [0.7, 0.4, 0.06], 0x6b4a2a);
            let coat = [0x3b3638, 0x5c5450];
            if left {
                for (x, z, g) in [(-1.05, 0.45, -1.), (1.05, -0.45, 1.)] {
                    let q = p + V(x, z);
                    m.rigid(pt(q, 1.7), |m| beast(m, q, 1.7, V(g, 0.), 0.6, coat, true));
                }
            } else {
                let q = p + V(0.3, 0.);
                m.rigid(pt(q, 1.7), |m| {
                    beast(m, q, 1.7, V(-1., 0.), 0.88, coat, true)
                });
            }
            snow(m, p + V(-1.7, -0.6), 1.715, 0.45);
            snow(m, p + V(1.6, 0.6), 1.715, 0.5);
        }
        (24, _) => crate_box(m, p, r, 2.4),
        (23, w) if w > 7. => {
            m.bx(pt(p, 0.85), [w, 1.7, 1.6], GRANITE);
            m.bx(pt(p, 0.12), [w + 0.2, 0.24, 1.8], 0x57555b);
            m.bx(pt(p + V(0., 0.8), 0.98), [w - 0.5, 1.1, 0.08], 0x23282e);
            sign(m, p.1 + 0.87, 0.98, "ACOMA PLAZA", 0.105, 0xf3f6fa);
            for x in [-2.4, 0.4, 2.8] {
                snow(m, p + V(x, 0.), 1.715, 0.62);
            }
        }
        (23, w) if w > 4. => tube(m, p, left),
        (23, _) if r.1 > 2. => {
            // Parked along the side streets.
            let n = (p.0 + p.1 * 1.7).abs() as usize;
            let k = [0x8e2320, 0xb9c2c8, 0x23486c, 0xf0a51e, 0x35564a, 0xd9d2c0][n % 6];
            let f = V(0., if n % 2 == 0 { 1. } else { -1. });
            street::car(m, p, f, k, 0.03, false);
        }
        (23, _) => {
            // Plinth and a small bright abstract piece.
            m.bx(pt(p, 0.85), [w, 1.7, r.1 * 2.], 0xd5d6d4);
            m.bx(pt(p, 0.1), [w + 0.14, 0.2, r.1 * 2. + 0.14], GRANITE);
            m.bx(pt(p + V(0., r.1), 1.2), [0.7, 0.34, 0.05], 0x23282e);
            let red = if left { 0xd98a1c } else { 0xc22a22 };
            let ring = |i: usize| {
                let a = i as f32 * TAU / 20.;
                plus(pt(p, 2.75), [a.cos() * 0.92, a.sin() * 1., a.cos() * 0.4])
            };
            m.rigid(pt(p, 1.7), |m| {
                for i in 0..18 {
                    stick(m, ring(i + 16), ring(i + 17), 0.17, red);
                }
                stick(
                    m,
                    pt(p + V(-0.7, 0.4), 1.7),
                    pt(p + V(0.8, -0.5), 4.1),
                    0.12,
                    0x23282e,
                );
            });
        }
        (22, w) if w > 6. => {}
        (22, w) if w > 4.5 => {
            // Bench folded out of the paving, like the museum's own.
            let (a, b) = (r.0, r.1);
            m.bx(pt(p, 0.58), [w - 0.04, 1.12, b * 2. - 0.12], GRANITE);
            let s = Skin {
                size: V(1.7, 0.56),
                ..CLAD
            };
            for z in [-1., 1.] {
                let q = |x: f32, y: f32| pt(p + V(x, z * b), y);
                clad(
                    m,
                    &[q(-a, 0.), q(a, 0.), q(a, 1.12), q(-a, 1.12)],
                    pt(p, 0.5),
                    s,
                );
            }
            m.bx(pt(p, 1.13), [w, 0.14, b * 2.], PALE);
            snow(m, p + V(a * 0.5, 0.), 1.215, 0.55);
        }
        (22, w) if w < 1.8 => {
            m.bx(pt(p, 0.6), [w, 1.2, r.1 * 2.], 0x8d8a8c);
            for i in -2..=2 {
                m.bx(
                    pt(p + V(0., i as f32 * 1.1), 0.6),
                    [w + 0.06, 1.1, 0.08],
                    GRANITE,
                );
            }
            for z in [-1.7, 0.9] {
                snow(m, p + V(0., z), 1.215, 0.55);
            }
        }
        (22, w) if w > 3. && w < 3.5 => {
            m.bx(pt(p, 0.6), [w, 1.2, w], 0xd5d6d4);
            m.bx(pt(p, 0.1), [w + 0.16, 0.2, w + 0.16], GRANITE);
            m.bx(pt(p + V(0., r.1), 0.8), [0.8, 0.4, 0.05], 0x23282e);
            if left {
                stabile(m, p, 1.2);
            } else {
                yearling(m, p, 1.2);
            }
        }
        (22, w) if w > 2.5 => {
            m.bx(pt(p, 0.55), [w, 1.1, w], GRANITE);
            m.bx(pt(p, 1.12), [w + 0.04, 0.16, w + 0.04], PALE);
            m.bx(pt(p, 1.15), [w - 0.6, 0.14, w - 0.6], 0x4b3a2c);
            snow(m, p + V(0.2, 0.2), 1.235, 0.8);
            m.rigid(pt(p, 1.2), |m| {
                if w > 3. {
                    spruce(m, p, 5.4)
                } else {
                    bare_tree(m, p, 1.2, 4.6)
                }
            });
        }
        (22, _) => crate_box(m, p, r, 1.2),
        _ => {}
    }
}
/// Arched steel plates in red, bolted together.
pub(super) fn stabile(m: &mut Mesh, p: V, y: f32) {
    let red = 0xc22a22;
    m.rigid(pt(p, y), |m| {
        let top = pt(p + V(0.1, 0.), y + 3.9);
        for i in 0..5 {
            let d = V(1., 0.).rot(i as f32 * TAU / 5. + 0.4);
            let side = V(-d.1, d.0);
            let (foot, knee) = (p + d * 1.35, pt(p + d * 0.75, y + 2.5));
            let (a, b) = (pt(foot + side * 0.16, y), pt(foot - side * 0.16, y));
            m.tri(a, b, knee, red, 0.9);
            m.quad([b, knee, top, pt(p + d * 0.3, y + 2.1)], red, 1.);
            m.quad([a, knee, top, pt(p + d * 0.3, y + 2.1)], red, 0.8);
        }
        stick(m, top, plus(top, [0.9, 1.5, 0.3]), 0.14, red);
        stick(m, top, plus(top, [-1.1, 0.9, 0.2]), 0.14, red);
    });
}
/// A tube of oil paint, squeezed out on the plaza.
pub(super) fn tube(m: &mut Mesh, p: V, left: bool) {
    let (paint, s) = if left {
        (0x1f4fa8, -1.)
    } else {
        (0xb8232a, 1.)
    };
    let at = |a: f32, y: f32, z: f32| pt(p + V(a * s, z), y);
    // Round at the shoulder, flat at the crimped end.
    let n = 18;
    let ring = |a: f32, w: f32, h: f32, i: usize| {
        let (sin, cos) = (i as f32 * TAU / n as f32).sin_cos();
        at(a, 0.85 + h * sin, w * cos)
    };
    let cuts = [
        (-2.2, 0.9, 0.82, 0xd5d9dc),
        (-1.8, 0.9, 0.84, 0xd5d9dc),
        (-1.3, 0.9, 0.85, paint),
        (0.5, 0.9, 0.85, 0xf0ece0),
        (1.25, 0.88, 0.85, 0xd5d9dc),
        (1.5, 0.45, 0.45, 0x23282e),
        (2.15, 0.45, 0.45, 0x23282e),
    ];
    for c in cuts.windows(2) {
        for i in 0..n {
            m.quad(
                [
                    ring(c[0].0, c[0].1, c[0].2, i),
                    ring(c[0].0, c[0].1, c[0].2, i + 1),
                    ring(c[1].0, c[1].1, c[1].2, i + 1),
                    ring(c[1].0, c[1].1, c[1].2, i),
                ],
                c[0].3,
                1.,
            );
        }
    }
    for (a, w, h) in [(-2.2, 0.9, 0.82), (2.15, 0.45, 0.45)] {
        for i in 0..n {
            m.tri(
                at(a, 0.85, 0.),
                ring(a, w, h, i),
                ring(a, w, h, i + 1),
                0x57606a,
                1.,
            );
        }
    }
    // A cradle squares it off, and a flat puddle of paint runs from the cap.
    for a in [-1.5, 0.9] {
        m.bx(at(a, 0.3, 0.), [0.3, 0.6, 1.8], BATTEN);
        m.bx(at(a, 1.62, 0.), [0.2, 0.14, 0.8], 0x3b444c);
    }
    for (a, z, r) in [(2.9, 0.1, 0.7), (3.7, 0.5, 0.5), (3.4, -0.5, 0.36)] {
        m.drum(p + V(a * s, z), 0.02 + r * 0.02, 0.01, r, paint, 20);
    }
}
pub(super) fn truck(m: &mut Mesh, p: V, left: bool) {
    let m = &mut m.coat();
    let s = if left { -1. } else { 1. };
    let at = |x: f32, y: f32, z: f32| pt(p + V(x * s, z), y);
    m.bx(at(-0.85, 1.85, 0.), [4.3, 2.7, 2.6], 0xe8e6df);
    m.bx(at(-0.85, 0.42, 0.), [4.2, 0.3, 2.2], 0x23282e);
    m.bx(at(2.15, 1.55, 0.), [1.7, 2.3, 2.4], BLUE);
    m.bx(at(2.15, 2.95, 0.), [1.7, 0.5, 2.3], 0xe8e6df);
    m.bx(at(2.97, 1.95, 0.), [0.1, 0.95, 2.1], GLASS);
    m.bx(at(2.98, 0.6, 0.), [0.1, 0.4, 2.3], STEEL);
    for z in [-1.21, 1.21] {
        m.bx(at(2.3, 1.95, z), [1., 0.85, 0.08], GLASS);
        m.bx(at(3., 0.95, z * 0.75), [0.08, 0.24, 0.4], 0xfff6ba);
    }
    // A strip of colour like a slashed canvas along the box.
    let z = 1.32;
    for (i, k) in [0xc22a22, 0xe0a52c, BLUE, 0x4f746a].into_iter().enumerate() {
        let x = -2.9 + i as f32 * 0.95;
        m.quad(
            [
                at(x, 0.62, z),
                at(x + 0.9, 0.62, z),
                at(x + 1.35, 1.35, z),
                at(x + 0.45, 1.35, z),
            ],
            k,
            1.,
        );
    }
    let c = plus(at(-0.85, 2.25, 0.), [0., 0., 1.34]);
    m.rigid(c, |m| {
        lettering(m, c, V(1., 0.), "FINE ART", 0.072, 0x23282e)
    });
    // Ribs, a hatch and a cooling unit break up the long roof.
    for i in 0..8 {
        m.bx(
            at(-2.8 + i as f32 * 0.55, 3.18, 0.),
            [0.07, 0.07, 2.5],
            0xb9bcbd,
        );
    }
    m.bx(at(-1.4, 3.2, 0.3), [0.7, 0.08, 0.8], 0x92a1a6);
    m.bx(at(1.42, 2.7, 0.), [0.3, 0.8, 1.5], 0x92a1a6);
    for x in [-2.1, 2.] {
        for z in [-1.1, 1.1] {
            let c = at(x, 0.46, z);
            m.rigid([c[0], 0., c[2]], |m| {
                for i in 0..16 {
                    let v = |i: usize| {
                        let (a, b) = (i as f32 * TAU / 16.).sin_cos();
                        plus(c, [a * 0.46, b * 0.46, 0.2])
                    };
                    let back = [0., 0., -0.4];
                    m.tri(plus(c, [0., 0., 0.2]), v(i), v(i + 1), 0x23282e, 1.);
                    m.quad(
                        [v(i), v(i + 1), plus(v(i + 1), back), plus(v(i), back)],
                        0x191c20,
                        1.,
                    );
                }
                m.bx(plus(c, [0., 0., 0.21]), [0.3, 0.3, 0.05], STEEL);
            });
        }
    }
}
/// Leaves blown off the trees.
pub(super) fn leaves(m: &mut Mesh, n: usize, r: V) {
    for i in 0..n {
        let f = i as f32;
        let q = V(
            (chance(f, 21.) * 2. - 1.) * r.0,
            (chance(f, 27.) * 2. - 1.) * r.1,
        );
        let d = V(0.1, 0.).rot(f);
        m.rigid(pt(q, 0.056), |m| {
            m.line(
                q - d,
                q + d,
                0.056,
                0.12,
                [0xc9791f, 0xe0a52c, 0x9a5a22][i % 3],
            )
        });
    }
}
pub(super) fn drain(m: &mut Mesh, x: f32, z: f32) {
    m.rigid([x, 0.05, z], |m| {
        m.bx([x, 0.045, z], [1.1, 0.012, 1.1], 0x4c4b50);
        for i in -3..=3 {
            m.line(
                V(x + i as f32 * 0.14, z - 0.42),
                V(x + i as f32 * 0.14, z + 0.42),
                0.057,
                0.06,
                0x1f2226,
            );
        }
    });
}
/// Granite slabs from corner `a` to corner `b`.
pub(super) fn paving(m: &mut Mesh, a: V, b: V) {
    let tones = [0x97948e, 0x8e8c8a, 0x9e9a92, 0x878587];
    let (c, r) = ((a + b) * 0.5, b - a);
    m.bx(pt(c, 0.), [r.0, 0.012, r.1], 0x69676a);
    let cell = |v: f32| (v / 1.3).round() as i32;
    for i in cell(a.0)..cell(b.0) {
        for j in cell(a.1)..cell(b.1) {
            // Mostly pairs of one tone, with odd slabs let in.
            let (a, b) = (i as f32, j as f32);
            let odd = chance(a, b);
            let t = if odd > 0.7 {
                odd * 13.
            } else {
                chance((a * 0.5).floor(), (b * 0.5).floor()) * 3.99
            };
            let q = V(a * 1.3 + 0.65, b * 1.3 + 0.65);
            m.quad(
                [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                    .map(|(x, z)| pt(q + V(x, z) * 0.632, 0.012)),
                tones[t as usize % 4],
                0.96 + 0.08 * odd,
            );
        }
    }
}
pub(super) fn plaza(m: &mut Mesh, layout: &[Cover]) {
    paving(m, V(-36.4, -46.8), V(39., 26.));
    for (i, (a, b)) in [
        (V(-34., 18.), V(6., -23.)),
        (V(-26., 23.), V(20., -23.)),
        (V(-34., -8.), V(-8., 23.)),
        (V(-4., 23.), V(34., -14.)),
        (V(2., -23.), V(34., 14.)),
        (V(-20., -23.), V(24., 23.)),
        (V(-34., -2.), V(34., -9.)),
        (V(-34., 6.), V(34., 15.)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.016 + i as f32 * 0.0018;
        m.line(a, b, y, 0.5, if i % 2 == 0 { 0x5c5b60 } else { 0xb9ad98 });
        m.line(a + V(0.6, 0.), b + V(0.6, 0.), y, 0.1, 0x4c4b50);
    }
    // Snow lingers in the lee of things and in drifts.
    for (i, &Cover(p, r, _)) in layout.iter().enumerate() {
        let y = 0.034 + (i % 3) as f32 * 0.002;
        snow(m, p + V(r.0 + 0.2, -r.1 * 0.4), y, 0.8 + r.1 * 0.35);
        snow(m, p + V(r.0 * 0.3, -r.1 - 0.1), y + 0.006, 0.7 + r.0 * 0.2);
    }
    for i in 0..46 {
        let f = i as f32;
        let p = V(chance(f, 5.) * 66. - 33., chance(f, 9.) * 44. - 22.);
        let r = 0.35 + 1.1 * chance(f, 13.).powi(2);
        snow(m, p, 0.046, r);
        snow(m, p + V(r, 0.3), 0.04, r * 0.7);
    }
    chalk(m);
    // Footprints across the fresh snow would melt first: dark damp trails.
    for i in 0..60 {
        let a = i as f32 * 0.25;
        for (x, s) in [(-13., 1.), (12., -1.)] {
            let q = V(x + a * 0.3 * s, 20. - a);
            let side = if i % 2 == 0 { 0.13 } else { -0.13 };
            m.rigid(pt(q, 0.053), |m| {
                m.line(q + V(side, 0.), q + V(side, -0.25), 0.053, 0.12, 0x66666a)
            });
        }
    }
    leaves(m, 420, V(35., 23.5));
    for (x, z) in [
        (-29., -13.),
        (-22., 7.),
        (-8., -20.),
        (-5., 16.),
        (7.5, 10.5),
        (14.5, -18.5),
        (22., 7.),
        (28.5, -4.),
        (-15., -4.5),
        (21.5, 20.5),
    ] {
        drain(m, x, z);
    }
}
/// Chalk pictures left from the street painting festival.
pub(super) fn chalk(m: &mut Mesh) {
    let y = 0.036;
    for (p, w, d) in [
        (V(-14., 11.5), 5.2, 3.6),
        (V(14., -0.5), 4.6, 3.4),
        (V(0., 6.8), 5.6, 3.4),
    ] {
        m.quad(
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(a, b)| pt(p + V(a * w / 2. + a * 0.12, b * d / 2. + b * 0.12), y)),
            0xe5e0d5,
            1.,
        );
    }
    let bands = |m: &mut Mesh, p: V, w: f32, d: f32, colors: &[u32]| {
        let h = d / colors.len() as f32;
        for (i, &k) in colors.iter().enumerate() {
            let z = p.1 - d / 2. + (i as f32 + 0.5) * h;
            m.line(V(p.0 - w / 2., z), V(p.0 + w / 2., z), y + 0.006, h, k);
        }
    };
    // Sunset behind the mountains.
    let p = V(-14., 11.5);
    bands(
        m,
        p,
        5.2,
        3.6,
        &[0x6d4f8f, 0xb4527c, 0xdb6b4c, 0xeb9a4a, 0xf0c063, 0x5a8067],
    );
    for (i, (x, h, k)) in [
        (-1.5, 1.9, 0x4d5f86),
        (1.4, 2.2, 0x47587d),
        (0.1, 2.6, 0x3a4a6e),
    ]
    .into_iter()
    .enumerate()
    {
        let y = y + 0.012 + i as f32 * 0.006;
        let at = |a: f32, b: f32| pt(p + V(x + a, 1.2 - b), y);
        m.tri(at(-1.1, 0.), at(1.1, 0.), at(0., h), k, 1.);
        m.tri(
            at(-0.32, h * 0.71),
            at(0.32, h * 0.71),
            at(0., h),
            0xf0ece0,
            1.,
        );
    }
    // Circles and squares.
    let p = V(14., -0.5);
    bands(m, p, 4.6, 3.4, &[0x2f7f8f, 0x2f7f8f]);
    for (i, (x, z, r, k)) in [
        (-1., 0.2, 1.2, 0xe2a72f),
        (-1., 0.2, 0.7, 0xc0392b),
        (1., -0.5, 0.95, 0xf0ece0),
        (1., -0.5, 0.55, 0x33406b),
        (0.8, 0.9, 0.55, 0xd96f8e),
    ]
    .into_iter()
    .enumerate()
    {
        m.drum(p + V(x, z), y + 0.01 + i as f32 * 0.006, 0.002, r, k, 28);
    }
    // The state flag.
    let p = V(0., 6.8);
    bands(m, p, 5.6, 3.4, &[0x2b4f93, 0xeeeae0, 0x2b4f93]);
    let c = p - V(0.5, 0.);
    m.drum(c, y + 0.014, 0.001, 0.84, 0xe3ac2f, 28);
    for i in 4..32 {
        let v = |r: f32, j: usize| {
            pt(
                c + V(r, 0.).rot((j as f32 / 36. + 1. / 18. - 0.055) * TAU),
                y + 0.021,
            )
        };
        m.quad(
            [v(0.84, i), v(1.45, i), v(1.45, i + 1), v(0.84, i + 1)],
            0xb7322c,
            1.,
        );
    }
}
pub(super) fn streets(m: &mut Mesh) {
    // 13th Avenue dives under the prow, 12th runs along the south.
    m.bx([-6., 0.01, -41.], [11., 0.04, 36.], 0x494f54);
    m.bx([0., 0.01, 30.5], [140., 0.04, 9.], 0x494f54);
    m.bx([-41.5, 0.01, 0.], [8., 0.05, 140.], 0x41475a);
    for i in 0..6 {
        m.line(
            V(-10.6 + i as f32 * 1.7, -23.7),
            V(-10.6 + i as f32 * 1.7, -26.2),
            0.045,
            0.8,
            PAINT,
        );
    }
    for i in -20..20 {
        let x = i as f32 * 3.4;
        m.line(V(x, 30.5), V(x + 1.7, 30.5), 0.045, 0.14, GOLD);
        m.line(V(-41.5, x), V(-41.5, x + 1.7), 0.05, 0.14, GOLD);
        if i < -7 {
            m.line(V(-6., x), V(-6., x + 1.7), 0.045, 0.14, GOLD);
        }
    }
    for (z, k) in [(25.7, PALE), (35.4, PALE)] {
        m.bx([0., 0.05, z], [74., 0.14, 0.5], k);
    }
    m.bx([-37.2, 0.05, 0.], [0.5, 0.14, 50.], PALE);
    let f = V(1., 0.);
    for (x, z, f, c) in [
        (-28., 27.2, f, 0x35564a),
        (-20., 27.2, f, 0xd9d2c0),
        (-4., 27.2, f, 0x8e2320),
        (8., 27.2, f, 0x23486c),
        (22., 27.2, f, 0xb9c2c8),
        (30., 27.2, f, 0xf0a51e),
        (-12., 33.8, f * -1., 0xb9c2c8),
        (13., 33.8, f * -1., 0x35564a),
        (-39., -12., V(0., 1.), 0x8e2320),
        (-39., 6., V(0., 1.), 0xb9c2c8),
        (-39., 14., V(0., 1.), 0x23486c),
        (-3.2, -33., V(0., 1.), 0xf0a51e),
        (-8.8, -29.5, V(0., -1.), 0xd9d2c0),
    ] {
        street::car(m, V(x, z), f, c, 0.03, false);
    }
}
pub(super) fn still(m: &mut Mesh, p: V) {
    m.bx(pt(p, 1.), [20., 2., 9.], GLASS);
    m.bx(pt(p, 3.2), [21., 2.8, 10.], 0x9b9790);
    for i in 0..42 {
        let x = -10.2 + i as f32 * 0.5;
        let d = 0.12 + 0.12 * chance(i as f32, 4.);
        m.bx(pt(p + V(x, 5.), 3.2), [0.16, 2.8, d], 0xaaa69e);
        m.bx(pt(p + V(x, 0.), 4.66), [0.12, 0.12, 9.6], 0x8a867f);
    }
}
pub(super) fn kirkland(m: &mut Mesh, p: V) {
    m.bx(pt(p, 2.3), [22., 4.6, 9.], 0xe2b542);
    for i in 0..44 {
        let k = [0xf1cf63, 0xd29a28, 0xe8c04f, 0xc98a1e, 0xf6e08c]
            [(chance(i as f32, 8.) * 4.99) as usize];
        let x = -10.7 + i as f32 * 0.5;
        let d = 9.2 + 0.4 * chance(i as f32, 3.);
        m.bx(
            pt(p + V(x, 0.), 2.4),
            [0.44, 4.7 + 0.3 * chance(i as f32, 2.), d],
            k,
        );
    }
    m.bx(pt(p, 4.9), [20., 0.16, 7.], 0x9aa0a2);
    snow(m, p - V(4., 0.), 5., 2.8);
    snow(m, p + V(4., 0.5), 5., 2.4);
}
pub(super) fn walkup(m: &mut Mesh, V(x, z): V, V(w, d): V, h: f32, k: u32, awning: bool) {
    m.bx([x, h / 2., z], [w, h, d], k);
    m.bx([x, h, z], [w + 0.4, 0.34, d + 0.4], PALE);
    m.bx([x, h + 0.19, z], [w - 0.4, 0.06, d - 0.4], 0x6b6f73);
    snow(m, V(x - 1.4, z + 1.), h + 0.24, 2.8);
    m.bx([x + 2., h + 0.6, z - 1.5], [1.7, 0.9, 1.4], 0x92a1a6);
    m.drum(V(x - 3., z - 2.), h + 0.2, 0.9, 0.3, 0x83949b, 12);
    for j in 0..(w / 1.2) as i32 {
        for y in [1.5, 3.4] {
            m.bx(
                [x - w / 2. + 0.8 + j as f32 * 1.15, y, z + d / 2.],
                [0.62, 1.2, 0.14],
                GLASS,
            );
            m.bx(
                [
                    x - w / 2. + 0.8 + j as f32 * 1.15,
                    y - 0.68,
                    z + d / 2. + 0.06,
                ],
                [0.76, 0.12, 0.2],
                PALE,
            );
        }
    }
    for j in 0..(d / 1.2) as i32 {
        for y in [1.5, 3.4, 5.3] {
            if y < h - 0.6 {
                m.bx(
                    [x - w / 2., y, z - d / 2. + 0.8 + j as f32 * 1.15],
                    [0.14, 1.2, 0.62],
                    GLASS,
                );
            }
        }
    }
    if awning {
        m.bx([x, 2.5, z + d / 2. + 0.5], [w * 0.7, 0.14, 1.], 0x35564a);
    }
}
pub(super) fn capitol(m: &mut Mesh, p: V) {
    m.bx(pt(p, 3.), [13., 6., 5.], 0xc9c6bf);
    for i in -4..=4 {
        m.bx(
            pt(p + V(i as f32 * 1.3, 2.7), 3.),
            [0.36, 5., 0.5],
            0xe0ddd4,
        );
    }
    m.bx(pt(p, 6.2), [13.6, 0.5, 5.8], 0xe0ddd4);
    m.drum(p, 6.4, 5., 2.5, 0xc9c6bf, 28);
    for i in 0..16 {
        m.drum(
            p + V(2.8, 0.).rot(i as f32 * TAU / 16.),
            6.8,
            4.,
            0.18,
            0xe0ddd4,
            6,
        );
    }
    m.drum(p, 11.2, 0.5, 3.1, 0xe0ddd4, 28);
    for i in 0..7 {
        let a = |j: usize| (j as f32 * PI / 14.).sin_cos();
        let ((y, r), (y2, r2)) = (a(i), a(i + 1));
        cone(
            m,
            p,
            (11.7 + y * 3.4, (y2 - y) * 3.4),
            (r * 2.8, r2 * 2.8),
            0xe6a823,
            24,
        );
    }
    m.drum(p, 15., 1.3, 0.5, 0xf2d27a, 12);
}
/// Neighbours to the south and west, kept low so they hide nobody.
pub(super) fn neighbours(m: &mut Mesh) {
    // The Clyfford Still museum: ribbed concrete, floating on a glass base.
    still(m, V(-22., 41.));
    // The Kirkland museum: bars of yellow and gold glazed tile.
    kirkland(m, V(4., 41.));
    // Brick walk-ups with cornices and fire stairs.
    for (i, (x, z, w, d, h, k)) in [
        (22., 41., 11., 9., 4.4, 0x904c39),
        (34., 41., 11., 9., 4.9, 0xc49474),
        (-50., -17., 9., 14., 5., 0xa85440),
        (-50., -1., 9., 15., 4.2, 0xbda384),
        (-50., 15., 9., 14., 4.8, 0x904c39),
        (-46., 41., 12., 9., 4.6, 0xb49172),
        (47., 23., 13., 12., 7., 0xc49474),
        (47., 38., 13., 12., 5., 0x904c39),
    ]
    .into_iter()
    .enumerate()
    {
        walkup(m, V(x, z), V(w, d), h, k, i % 2 == 0);
    }
    // The gold dome shines at the end of the avenue.
    capitol(m, V(-5., -50.));
}
pub(super) fn street_tree(m: &mut Mesh, q: V, h: f32) {
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 0.03), [1.3, 0.05, 1.3], 0x3a3c3e);
        bare_tree(m, q, 0.03, h);
    });
}
pub(super) fn lamp(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 1.9), [0.12, 3.8, 0.12], 0x33393f);
        m.bx(pt(q - V(0., 0.2), 3.85), [0.2, 0.1, 0.8], 0x33393f);
    });
}
pub(super) fn banner(m: &mut Mesh, q: V, k: u32) {
    m.rigid(pt(q, 0.), |m| {
        m.bx(pt(q, 2.6), [0.12, 5.2, 0.12], 0x33393f);
        m.bx(pt(q + V(0.65, 0.), 3.7), [1.1, 2.6, 0.06], k);
        m.bx(pt(q + V(0.65, 0.06), 4.3), [0.7, 0.8, 0.04], 0xf0ece0);
        let at = pt(q + V(0.65, 0.05), 3.);
        lettering(m, at, V(1., 0.), "ART", 0.05, 0xf3f6fa);
    });
}
pub(super) fn bike_racks(m: &mut Mesh, p: V) {
    for i in 0..6 {
        let q = p + V(i as f32 * 0.7, 0.);
        m.rigid(pt(q, 0.), |m| {
            let (a, b) = (q - V(0., 0.4), q + V(0., 0.4));
            stick(m, pt(a, 0.), pt(a, 0.9), 0.07, 0xc22a22);
            stick(m, pt(a, 0.9), pt(b, 0.9), 0.07, 0xc22a22);
            stick(m, pt(b, 0.9), pt(b, 0.), 0.07, 0xc22a22);
        });
    }
}
pub(super) fn ropes(m: &mut Mesh, p: V, n: usize) {
    for i in 0..n {
        let q = p + V(i as f32 * 1.7, 0.);
        m.rigid(pt(q, 0.), |m| {
            m.drum(q, 0., 0.06, 0.2, GOLD, 12);
            m.drum(q, 0., 0.95, 0.05, GOLD, 8);
        });
        if i % 4 != 3 {
            let a = pt(q, 0.88);
            let b = plus(a, [1.7, 0., 0.]);
            let c = plus(mix(a, b, 0.5), [0., -0.25, 0.]);
            stick(m, a, c, 0.06, 0xc22a22);
            stick(m, c, b, 0.06, 0xc22a22);
        }
    }
}
pub(super) fn dressing(m: &mut Mesh) {
    for (x, z, h) in [
        (-13.6, -25.6, 4.2),
        (-33.2, -25.2, 5.4),
        (-36., -20., 4.4),
        (36.2, -23.6, 5.2),
        (35.9, 15.6, 5.),
        (39.4, 16.8, 6.2),
        (-45.5, 23., 4.4),
        (39., 27., 5.),
    ] {
        m.rigid([x, 0., z], |m| spruce(m, V(x, z), h));
    }
    for (x, z, h) in [
        (-35.8, -12., 4.6),
        (-35.8, -4., 5.),
        (-35.8, 5., 4.6),
        (-35.8, 13., 5.1),
        (-35.8, 21., 4.5),
        (-26., 24.6, 3.6),
        (-14., 24.6, 3.9),
        (-32., 24.6, 3.9),
        (-20., 24.6, 3.5),
        (-7., 24.6, 3.8),
        (7., 24.6, 3.6),
        (20.5, 24.6, 3.9),
        (33., 24.6, 3.6),
        (-35.8, -8., 4.4),
        (-35.8, 0.5, 4.7),
        (-35.8, 9., 4.5),
        (36.2, -19., 4.4),
        (36.2, 18.5, 4.6),
        (0., 24.6, 3.5),
        (14., 24.6, 3.8),
        (27., 24.6, 3.6),
        (36.2, -15., 4.8),
        (36.2, 21.5, 4.8),
        (3., -24.6, 4.4),
    ] {
        street_tree(m, V(x, z), h);
    }
    // Lamps, bollards, bike racks and exhibition banners.
    for x in [-29., -23., -17., -10.5, -3.5, 3.5, 10.5, 17., 23.5, 30.] {
        lamp(m, V(x, 24.7));
    }
    for i in 0..11 {
        let q = V(-10.8 + i as f32 * 0.96, -23.3);
        m.rigid(pt(q, 0.), |m| m.drum(q, 0., 0.95, 0.12, STEEL, 10));
    }
    for (i, x) in [-32., -29., -17., -14.2].into_iter().enumerate() {
        let k = [0xc22a22, 0x4f746a, 0xe0a52c, 0x1f6f8f][i];
        banner(m, V(x, -23.6), k);
    }
    bike_racks(m, V(-30.5, 24.7));
    // Painters set up along the edge. Red ropes mark the way to the doors.
    for (i, (x, z)) in [
        (36., -11.),
        (36., -7.),
        (36., 3.2),
        (36.2, 7.),
        (-12.2, -24.4),
        (1., -24.),
        (6., -24.),
    ]
    .into_iter()
    .enumerate()
    {
        m.rigid([x, 0., z], |m| easel(m, V(x, z), i));
    }
    ropes(m, V(13.5, -23.3), 12);
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    plaza(m, layout);
    streets(m);
    hamilton(m);
    prow(m);
    ponti(m, V(-29., -42.5), 6.6, 20., 0.);
    ponti(m, V(-18., -41.), 5.6, 17.5, 1.);
    welcome(m, V(-23.5, -30.6), 5.9);
    welcome_sign(m, V(-23.5, -23.9));
    library(m);
    neighbours(m);
    dressing(m);
    sweep(m, V(0., -17.), V(0., -14.));
    frame(m, 1.);
    for c in layout {
        cover(m, c);
    }
}
pub(super) fn flurry(m: &mut Mesh, n: usize, r: V, t: f32) {
    for i in 0..n {
        let f = i as f32;
        let fall = 0.55 + 0.4 * chance(f, 1.);
        let y = 9. - (t * fall + f * 1.7).rem_euclid(9.);
        let x = (chance(f, 2.) * r.0 * 2. + t * 0.5).rem_euclid(r.0 * 2.) - r.0
            + (t * 0.7 + f).sin() * 0.4;
        let z = (chance(f, 3.) * 2. - 1.) * r.1 + (t * 0.5 + f * 2.).cos() * 0.4;
        let w = 0.035 + 0.03 * chance(f, 4.);
        m.rigid([x, y, z], |m| {
            let q = [
                [x - w, y, z],
                [x, y - w, z + w],
                [x + w, y, z],
                [x, y + w, z - w],
            ];
            m.quad(q, 0xf4f8ff, 1.)
        });
    }
}
pub(super) fn mobile(m: &mut Mesh, V(x, z): V, t: f32) {
    m.rigid([x, 0., z], |m| {
        stick(m, [x, 0., z], [x, 5.4, z], 0.12, 0x23282e);
        for (i, k) in [0xc22a22, 0x23282e, 0xe0a52c].into_iter().enumerate() {
            let d = V(1., 0.).rot(t * (0.35 - 0.12 * i as f32) + i as f32 * 2.);
            let y = 5.4 - i as f32 * 0.7;
            let r = 1.5 - i as f32 * 0.3;
            stick(
                m,
                pt(V(x, z) - d * r, y),
                pt(V(x, z) + d * r, y),
                0.05,
                0x23282e,
            );
            for s in [-1., 1.] {
                let c = V(x, z) + d * (r * s);
                m.quad(
                    [
                        pt(c - d * 0.45, y),
                        pt(c, y - 0.28),
                        pt(c + d * 0.45, y),
                        pt(c, y + 0.28),
                    ],
                    k,
                    1.,
                );
            }
        }
    });
}
pub(super) fn pigeons(m: &mut Mesh, p: V, t: f32) {
    for i in 0..9 {
        let a = t * 0.42 + i as f32 * 0.21 + chance(i as f32, 6.);
        let c = p + V(6. + i as f32 * 0.3, 0.).rot(a);
        let y = 12.5 + (a * 2. + i as f32).sin();
        let f = V(-a.sin(), a.cos());
        let side = V(-f.1, f.0);
        let flap = (t * 11. + i as f32 * 1.9).sin() * 0.16;
        m.rigid(pt(c, y), |m| {
            for s in [-1., 1.] {
                m.tri(
                    pt(c + f * 0.2, y),
                    pt(c - f * 0.12, y),
                    pt(c + side * (0.36 * s), y + flap),
                    0x59626b,
                    1.,
                );
            }
        });
    }
}
/// Dry snow blowing past, a mobile turning, pigeons and cars on 12th.
fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    flurry(m, 170, V(38., 28.), t);
    // Two mobiles turn just outside the boundary.
    mobile(m, V(-36.4, 17.), t);
    mobile(m, V(36.6, -19.), t);
    // Pigeons wheel around the prow.
    pigeons(m, V(-9., -26.), t);
    for (i, c) in [0x8e2320, 0xd9d2c0].into_iter().enumerate() {
        let s = if i == 0 { 1. } else { -1. };
        let x = ((t * 5.5 + i as f32 * 37.).rem_euclid(120.) - 60.) * s;
        street::car(m, V(x, 30.5 + s), V(s, 0.), c, 0.05, false);
    }
}
