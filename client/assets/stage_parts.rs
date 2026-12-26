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
}
