use super::*;
const INK: u32 = 0x20233e;
const ICE: u32 = 0xe9efff;
const GLASS: u32 = 0x184159;
const COLORS: [u32; 6] = [0xff3574, 0xff8531, 0xffce36, 0x23efdf, 0x2595ff, 0x933dff];
// Center, road tangent, asphalt height. The outer ramps cross above the north span.
fn roads() -> [(V, V, f32); 3] {
    [
        (V(0., -17.), V(1., 0.), 7.),
        (V(-17., 0.), V(-4., 11.).unit(), 11.),
        (V(17., 0.), V(4., 11.).unit(), 11.),
    ]
}
pub(super) fn cutaway(m: &mut Mesh, start: usize) {
    for v in m.0[start..].chunks_exact_mut(6) {
        v[4] += 4.;
    }
}
pub(super) fn site(m: &mut Mesh, walls: &[Cover]) {
    for side in [-1., 1.] {
        for i in -5..6 {
            let z = i as f32 * 4.;
            m.line(V(19. * side, z), V(27. * side, z), 0.014, 0.09, PAINT);
        }
        m.bx([side * 14., 0., -5.], [5., 0.03, 33.], 0x92899d);
    }
    // Concentric portal motif in the paved entry plaza.
    for i in 0..6 {
        m.ring(V(0., 6.), 0.029, 1.9 + i as f32 * 0.28, 0.21, COLORS[i], 48);
    }
    for &Cover(p, r, k) in walls {
        if k == 18 {
            m.bx(pt(p, 0.44), [2. * r.0, 0.88, 3.], INK);
        } else if k == 19 {
            m.bx(pt(p, 0.65), [1.65, 1.3, 1.65], 0x958d97);
        }
    }
    let start = m.0.len();
    for &Cover(p, r, k) in walls {
        if k == 18 {
            m.bx(pt(p, 4.4), [2. * r.0, 7.2, 3.], ICE);
            m.bx(pt(p, 7.99), [2. * r.0 - 0.3, 0.06, 2.95], 0xacbccc);
            for side in [-1., 1.] {
                for i in 0..6 {
                    let col = COLORS[(i + r.0 as usize) % 6];
                    let height = 2.7 + ((i * 7 + r.0 as usize) % 5) as f32 * 0.66;
                    m.bx(
                        [
                            side * (r.0 + 0.04),
                            1.1 + height / 2.,
                            p.1 - 1.25 + i as f32 * 0.5,
                        ],
                        [0.1, height, 0.46],
                        col,
                    );
                }
            }
        }
        if k == 19 {
            let (axis, h) = if p.1 == -17. {
                (V(1., 0.), 7.)
            } else {
                (V(p.0.signum() * 4., 11.).unit(), 11.)
            };
            m.bx(pt(p, h * 0.5), [1.54, h - 0.5, 1.54], 0xcac4be);
            m.oriented(pt(p, h - 1.27), [1.8, 0.95, 6.5], 0xb4abaa, axis);
            for i in 0..3 {
                m.bx(
                    pt(p, 1.65 + i as f32 * 0.32),
                    [1.58, 0.24, 1.58],
                    COLORS[i + 2],
                );
            }
        }
    }
    // Rooftop mechanical banks and circular exhausts.
    for sign in [-1., 1.] {
        for z in [-4.5, -1.5] {
            let q = V(sign * 3.7, z);
            m.bx(pt(q, 8.32), [2.8, 0.65, 1.72], 0x8996aa);
            for dx in [-0.67, 0.67] {
                let fan = q + V(dx, 0.);
                m.drum(fan, 8.65, 0.08, 0.55, INK, 12);
                m.ring(fan, 8.75, 0.39, 0.06, 0x9ca9bb, 12);
                m.drum(fan, 8.74, 0.07, 0.12, ICE, 6);
            }
        }
    }
    // Marquee, window mullions and a folded canopy.
    m.bx([0., 4.28, 3.05], [21.98, 7.44, 0.22], ICE);
    m.bx([0., 2.4, 3.19], [18., 3.9, 0.14], GLASS);
    for i in -8..=8 {
        m.bx([i as f32, 2.36, 3.27], [0.09, 3.98, 0.08], 0x75bddd);
    }
    m.bx([0., 4.34, 3.53], [18.6, 0.24, 1.25], INK);
    for i in 0..42 {
        let x = i as f32 * 0.5 - 10.25;
        let h = 0.38 + 0.48 * (1. + (x * 1.21).cos());
        m.bx(
            [x, 8. - 0.5 * h, 3.17],
            [0.49, h, 0.12],
            COLORS[(i / 2) % 6],
        );
        m.bx([x, 4.42, 4.18], [0.48, 0.13, 0.08], COLORS[(i / 3) % 6]);
    }
    m.bx([0., 5.73, 3.25], [13., 2.45, 0.16], INK);
    denver::sign(m, 3.36, 5.76, "MEOW WOLF", 0.205, 0x72fff5);
    for (o, d, h) in roads() {
        let side = V(-d.1, d.0);
        m.oriented(pt(o, h - 0.46), [112., 0.84, 7.4], 0xa59d99, d);
        m.oriented(pt(o, h - 0.04), [112., 0.08, 7.3], 0x41475a, d);
        for s in [-1., 1.] {
            m.oriented(
                pt(o + side * (3.55 * s), h + 0.25),
                [112., 0.52, 0.24],
                0xddd5ca,
                d,
            );
            for (offset, c) in [(3.15, ICE), (0.14, GOLD)] {
                let q = o + side * (s * offset);
                m.line(q - d * 56., q + d * 56., h + 0.022, 0.075, c);
            }
        }
    }
    cutaway(m, start);
}
pub(super) fn traffic(m: &mut Mesh, t: f32, cam: V, span: V) {
    let start = m.0.len();
    for (j, (o, d, h)) in roads().into_iter().enumerate() {
        for s in [-1., 1.] {
            let f = d * s;
            let side = V(-f.1, f.0);
            for i in 0..8 {
                let x = (t * (9. + j as f32 + s) + i as f32 * 14. + j as f32 * 17. + s * 6.)
                    .rem_euclid(112.)
                    - 56.;
                let q = o + f * x + side * 1.72;
                let v = screen(q - cam, h + 1.);
                if v.0.abs() > span.0 / 2. + 5. || v.1.abs() > span.1 / 2. + 5. {
                    continue;
                }
                let kind = (i + 2 * j + usize::from(s > 0.)) % 4;
                let len = match kind {
                    0 => 7.7,
                    1 => 6.8,
                    _ => 3.95,
                };
                let color = COLORS[(i + j) % 6];
                let mut part = |x, y, z, w, height, depth, c| {
                    m.oriented(pt(q + f * x + side * z, h + y), [w, height, depth], c, f)
                };
                part(0., 0.38, 0., len, 0.38, 1.94, INK);
                match kind {
                    0 => {
                        // City bus
                        part(0., 1.32, 0., len, 1.78, 2.24, ICE);
                        part(0., 1.64, 0., len + 0.04, 0.84, 2.28, GLASS);
                        part(0., 0.88, 0., len + 0.03, 0.34, 2.28, 0xe93b49);
                        for n in -3..=3 {
                            part(n as f32, 1.64, 0., 0.09, 0.85, 2.31, INK);
                        }
                        part(-1., 2.28, 0., 2.4, 0.21, 1.36, 0x9cacc6);
                    }
                    1 => {
                        // Box truck
                        part(-1.08, 1.71, 0., 4.64, 2.55, 2.32, ICE);
                        part(-1.08, 1.53, 0., 4.66, 0.42, 2.35, color);
                        part(2.39, 1.27, 0., 1.95, 1.78, 2.15, color);
                        part(2.69, 1.61, 0., 1.4, 0.72, 2.2, GLASS);
                    }
                    _ => {
                        part(0., 0.77, 0., len, 0.68, 1.93, color);
                        part(-0.16, 1.29, 0., 2.38, 0.55, 1.79, GLASS);
                        part(-0.21, 1.58, 0., 1.64, 0.1, 1.76, color);
                    }
                }
                for k in [-1., 1.] {
                    part(
                        k * (len / 2. - 0.82),
                        0.37,
                        0.,
                        0.68,
                        0.69,
                        if kind < 2 { 2.29 } else { 2.01 },
                        0x161925,
                    );
                    part(len / 2., 0.74, k * 0.72, 0.08, 0.22, 0.34, 0xffffb9);
                    part(-len / 2., 0.74, k * 0.72, 0.08, 0.22, 0.34, 0xff2727);
                }
            }
        }
    }
    cutaway(m, start);
}
