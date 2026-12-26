//! Symmetric castings in a unit box. Recessed edges shade into the next layer.
use super::{BTreeMap, Vertex, unit};
use std::f32::consts::TAU;

pub fn bake(groups: &mut BTreeMap<String, Vec<Vertex>>) {
    // Height, diameter, slope of the normal and ambient light.
    let mut cast = |name: &str, material: u8, sides: usize, profile: &[(f32, f32, f32, u8)]| {
        let mut out = vec![];
        let ring = |i: usize, j: usize| {
            let (z, d, slope, light) = profile[i];
            let (y, x) = (TAU * ((j % sides) as f32 + if sides == 4 { 0.5 } else { 0. })
                / sides as f32)
                .sin_cos();
            let normal = if d == 0. {
                [0., 0., slope.signum()]
            } else {
                unit([x, y, slope])
            };
            (
                [x * d * 0.5, y * d * 0.5, z],
                normal,
                [light, light, light, 128 | material],
            )
        };
        for i in 0..profile.len() - 1 {
            for j in 0..sides {
                let (a, b, c, d) = (
                    ring(i, j),
                    ring(i, j + 1),
                    ring(i + 1, j + 1),
                    ring(i + 1, j),
                );
                if a.0 != b.0 {
                    out.extend([a, b, c]);
                }
                if c.0 != d.0 {
                    out.extend([a, c, d]);
                }
            }
        }
        assert!(groups.insert(name.into(), out).is_none());
    };
    for (name, kind) in [("OVAL", 1), ("EMBER", 2)] {
        cast(
            name,
            kind,
            8,
            &[
                (-0.5, 0., -1., 168),
                (-0.34, 0.75, -0.9, 212),
                (0., 1., 0., 246),
                (0.34, 0.75, 0.9, 255),
                (0.5, 0., 1., 255),
            ],
        );
    }
    cast(
        "TAILORED",
        4,
        6,
        &[
            (-0.5, 0., -1., 164),
            (-0.43, 0.78, -0.32, 204),
            (0.36, 1., 0.08, 250),
            (0.5, 0., 1., 241),
        ],
    );

    // Four-sided taper for the forty-five walkers in the street.
    cast(
        "WALKER",
        4,
        4,
        &[
            (-0.5, 0., -1., 180),
            (-0.42, 1.1, -0.3, 207),
            (0.4, 1.36, 0.2, 246),
            (0.5, 0., 1., 244),
        ],
    );
    // Two octagonal rims with clipped corners. Keep the caps flat even on thin signs.
    let mut out = vec![];
    let edge = |i: usize, side: f32| {
        let (s, c) = (TAU * ((i % 8) as f32 + 0.5) / 8.).sin_cos();
        let corner = |x: f32| x.signum() * if x.abs() > 0.6 { 0.5 } else { 0.36 };
        let light = if side > 0. { 255 } else { 213 };
        (
            [corner(c), corner(s), side * 0.5],
            unit([c, s, side * 0.16]),
            [light, light, light, 129],
        )
    };
    for j in 0..8 {
        let (a, b, c, d) = (edge(j, -1.), edge(j + 1, -1.), edge(j + 1, 1.), edge(j, 1.));
        out.extend([a, b, c, c, d, a]);
        if (1..7).contains(&j) {
            for side in [-1., 1.] {
                let cap = |i| {
                    let (p, _, color) = edge(i, side);
                    (p, [0., 0., side], color)
                };
                let mut tri = [cap(0), cap(j), cap(j + 1)];
                if side < 0. {
                    tri.reverse();
                }
                out.extend(tri);
            }
        }
    }
    assert!(groups.insert("PANEL".into(), out).is_none());
    street(groups);
}

/// Folded cloth and leather on the same joints as the full-size fighter.
/// Bake the layers together so a trouser leg still costs one instance.
fn street(groups: &mut BTreeMap<String, Vec<Vertex>>) {
    let mut build = |name: &str, pieces: &[(&str, super::Point, super::Point, u32, u8)]| {
        let mut out = vec![];
        for &(shape, at, size, k, mat) in pieces {
            for &(p, n, c) in &groups[shape] {
                let pos = std::array::from_fn(|i| at[i] + size[i] * p[i]);
                let normal = unit(std::array::from_fn(|i| n[i] / size[i]));
                let tint = |s: u32| (((k >> s) & 255) * c[0] as u32 / 255) as u8;
                out.push((pos, normal, [tint(16), tint(8), tint(0), mat]));
            }
        }
        assert!(groups.insert(name.into(), out).is_none());
    };
    const DYE: u8 = 128 | 4;
    build(
        "DENIM",
        &[
            (
                "TAILORED",
                [0.18, 0., 0.],
                [0.60, 0.26, 0.25],
                0xe4d9cf,
                DYE,
            ),
            ("WALKER", [0.34, 0., 0.04], [0.17, 0.19, 0.15], 0x79533d, 4),
            (
                "WALKER",
                [0.17, 0., 0.116],
                [0.21, 0.014, 0.012],
                0xb98c60,
                4,
            ),
        ],
    );
    build(
        "GAITER",
        &[
            (
                "TAILORED",
                [0.16, 0., 0.],
                [0.52, 0.22, 0.21],
                0xdbd0c8,
                DYE,
            ),
            ("WALKER", [0.30, 0., 0.], [0.24, 0.22, 0.22], 0x35241f, 3),
            ("WALKER", [0.23, 0., 0.], [0.05, 0.23, 0.24], 0x966741, 4),
        ],
    );
    build(
        "TREAD",
        &[
            (
                "TAILORED",
                [0.07, 0., -0.026],
                [0.36, 0.205, 0.166],
                0x54372b,
                3,
            ),
            (
                "WALKER",
                [0.077, 0., -0.09],
                [0.36, 0.2, 0.042],
                0x1c1719,
                3,
            ),
            (
                "WALKER",
                [0.09, 0., 0.04],
                [0.047, 0.15, 0.036],
                0xb88a58,
                4,
            ),
        ],
    );
    build(
        "CUFF",
        &[
            (
                "TAILORED",
                [0.13, 0., 0.],
                [0.50, 0.265, 0.26],
                0xffffff,
                DYE,
            ),
            (
                "WALKER",
                [0.235, 0., 0.],
                [0.09, 0.24, 0.235],
                0xa7947d,
                DYE,
            ),
            ("WALKER", [0.29, 0., 0.], [0.09, 0.18, 0.18], 0x35232a, 4),
        ],
    );
    build(
        "MITT",
        &[
            (
                "TAILORED",
                [0.12, 0., 0.],
                [0.42, 0.202, 0.196],
                0xe6d7ce,
                DYE,
            ),
            ("WALKER", [0.24, 0., 0.], [0.11, 0.165, 0.165], 0x633e29, 3),
            (
                "TAILORED",
                [0.35, 0., 0.],
                [0.186, 0.158, 0.148],
                0x302228,
                3,
            ),
            (
                "WALKER",
                [0.334, -0.056, 0.029],
                [0.096, 0.075, 0.083],
                0x805639,
                3,
            ),
        ],
    );
    build(
        "JERKIN",
        &[
            (
                "TAILORED",
                [0., 0., 0.30],
                [0.43, 0.68, 0.81],
                0xffffff,
                DYE,
            ),
            (
                "TAILORED",
                [0., 0., 0.53],
                [0.40, 0.787, 0.277],
                0xf5e6d9,
                DYE,
            ),
            ("TAILORED", [0., 0., 0.65], [0.29, 0.32, 0.26], 0x312024, 4),
            ("WALKER", [0., 0., 0.066], [0.39, 0.53, 0.093], 0x301e19, 3),
            (
                "WALKER",
                [0.20, 0., 0.065],
                [0.037, 0.108, 0.073],
                0xd59b54,
                5,
            ),
            (
                "WALKER",
                [0.202, 0., 0.354],
                [0.025, 0.027, 0.456],
                0x311f22,
                4,
            ),
        ],
    );
}
