use super::*;
const STONE: u32 = 0xe7d7bb;
const TRIM: u32 = 0xffedcf;
const GLASS: u32 = 0x254458;
const IRON: u32 = 0x243239;

// Raised block lettering on the two rooftop marquees.
pub(super) fn sign(m: &mut Mesh, z: f32, y: f32, text: &str, size: f32, color: u32) {
    lettering(m, [0., y, z], V(1., 0.), text, size, color);
}
/// Rows of a capital, five dots wide.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        'W' => [17, 17, 17, 17, 21, 21, 10],
        'G' => [15, 16, 16, 23, 17, 17, 15],
        'C' => [15, 16, 16, 16, 16, 16, 15],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        _ => [0; 7],
    }
}
/// Capitals painted on a flat surface. `right` is the way they read, `down` their feet.
pub(super) fn painted(m: &mut Mesh, at: Pt, right: Pt, down: Pt, text: &str, size: f32, k: u32) {
    for (i, c) in text.chars().enumerate() {
        for (j, bits) in glyph(c).iter().enumerate() {
            for n in (0..5).filter(|n| bits & (16 >> n) != 0) {
                let x = (6. * i as f32 + n as f32 - 3. * text.len() as f32 + 1.) * size;
                let y = (j as f32 - 3.) * size * 1.52;
                let (w, d) = (size * 0.51, size * 0.78);
                let p =
                    |x: f32, y: f32| std::array::from_fn(|a| at[a] + right[a] * x + down[a] * y);
                m.quad(
                    [
                        p(x - w, y + d),
                        p(x + w, y + d),
                        p(x + w, y - d),
                        p(x - w, y - d),
                    ],
                    k,
                    1.,
                );
            }
        }
    }
}
/// Glowing capitals centered on `at`. `along` is the unit direction they read in.
pub(super) fn lettering(m: &mut Mesh, at: Pt, along: V, text: &str, size: f32, color: u32) {
    for (i, c) in text.chars().enumerate() {
        let rows = glyph(c);
        for (j, bits) in rows.iter().enumerate() {
            for k in 0..5 {
                if bits & (16 >> k) == 0 {
                    continue;
                }
                let x = (6. * i as f32 + k as f32 - 3. * text.len() as f32 + 1.) * size;
                let h = at[1] + (3. - j as f32) * size * 1.52;
                let w = size * 0.51;
                let d = size * 0.78;
                let corner = |x: f32, h: f32| [at[0] + along.0 * x, h, at[2] + along.1 * x];
                m.glow(|m| {
                    m.quad(
                        [
                            corner(x - w, h - d),
                            corner(x + w, h - d),
                            corner(x + w, h + d),
                            corner(x - w, h + d),
                        ],
                        color,
                        1.,
                    )
                });
            }
        }
    }
}
fn station(m: &mut Mesh) {
    // Main hall, stepped limestone parapet and a copper barrel roof.
    m.bx([0., 4.5, -18.5], [16., 9., 9.], STONE);
    for (h, w, k) in [
        (0.35, 0.7, 0xab9782),
        (3., 0.25, TRIM),
        (8.2, 0.34, TRIM),
        (8.7, 0.18, IRON),
        (9., 0.24, STONE),
    ] {
        m.bx([0., h, -18.5], [16.46, w, 9.44], k);
    }
    for j in -8..=8 {
        let z = j as f32 * 0.48;
        m.bx(
            [0., 9.04 + 0.84 * (1. - (z / 4.).powi(2)), -18.5 + z],
            [15., 0.16, 0.5],
            if j % 2 == 0 { 0x487171 } else { 0x578485 },
        );
    }
    for i in -3..=3 {
        let x = i as f32 * 2.18;
        m.bx([x, 1.44, -13.94], [1.7, 2.72, 0.16], GLASS);
        for j in [-0.37, 0.37] {
            m.bx([x + j, 1.45, -13.82], [0.64, 2.25, 0.08], 0xbb8851);
        }
        m.bx([x, 2.3, -13.76], [1.44, 0.43, 0.12], 0xffd682);
    }
    for x in [-5., 0., 5.] {
        let face = |a, b| [x + a, b, -13.86];
        m.bx([x, 4.68, -13.94], [4.12, 2.93, 0.16], GLASS);
        for i in 0..20 {
            let v = |i| V(2.06, 0.).rot(std::f32::consts::PI * i as f32 / 20.);
            let (a, b) = (v(i), v(i + 1));
            m.tri(
                face(0., 6.1),
                face(a.0, 6.1 + a.1),
                face(b.0, 6.1 + b.1),
                GLASS,
                1.,
            );
            m.quad(
                [
                    face(a.0, 6.1 + a.1),
                    face(b.0, 6.1 + b.1),
                    face(b.0 * 1.1, 6.1 + b.1 * 1.1),
                    face(a.0 * 1.1, 6.1 + a.1 * 1.1),
                ],
                TRIM,
                1.,
            );
        }
        for j in -4..=4 {
            let dx = j as f32 * 0.46;
            let h = 2.9 + (4.24 - dx * dx).sqrt();
            m.bx([x + dx, 3.2 + h / 2., -13.8], [0.065, h, 0.08], 0x92a9a6);
        }
        for j in 1..=4 {
            m.bx(
                [x, 3.18 + j as f32 * 0.72, -13.75],
                [4.12, 0.07, 0.12],
                0xb8b9a7,
            );
        }
    }
    for x in [-7.52, -2.5, 2.5, 7.52] {
        m.bx([x, 4.2, -13.83], [0.48, 8.4, 0.5], TRIM);
        for h in [0.6, 3., 6.15, 8.25] {
            m.bx([x, h, -13.8], [0.72, 0.23, 0.63], STONE);
        }
    }
    m.bx([0., 3.05, -13.45], [15.9, 0.2, 1.55], 0x35635e);
    m.bx([0., 3.05, -12.65], [15.92, 0.13, 0.08], 0xffc569);
    // Gold-rimmed analog clock above the central entrance.
    for (r, z, k) in [
        (1.21, -13.5, IRON),
        (1.1, -13.46, GOLD),
        (1., -13.43, 0xfff3d4),
    ] {
        for j in 0..32 {
            let v = |i| V(r, 0.).rot(i as f32 * std::f32::consts::TAU / 32.);
            let (a, b) = (v(j), v(j + 1));
            m.tri([0., 6., z], [a.0, 6. + a.1, z], [b.0, 6. + b.1, z], k, 1.);
        }
    }
    for j in 0..12 {
        let v = V(0.84, 0.).rot(j as f32 * std::f32::consts::PI / 6.);
        m.bx([v.0, 6. + v.1, -13.39], [0.11, 0.12, 0.05], IRON);
    }
    for (x, h) in [(-0.5, 0.27), (0.53, 0.46)] {
        m.quad(
            [
                [-0.04, 6., -13.32],
                [0.04, 5.92, -13.32],
                [x + 0.05, 6. + h, -13.32],
                [x - 0.05, 6.09 + h, -13.32],
            ],
            IRON,
            1.,
        );
    }
    m.bx([0., 10.25, -14.1], [16.45, 2.48, 0.2], 0x192634);
    sign(m, -13.94, 10.25, "UNION STATION", 0.199, 0xff4937);
    m.bx([0., 9.62, -21.69], [13., 1.54, 0.15], IRON);
    sign(m, -21.57, 9.62, "TRAVEL BY TRAIN", 0.132, 0xffb051);
    for side in [-1., 1.] {
        let x = 17. * side;
        m.bx([x, 2.7, -20.], [18., 5.4, 6.], 0xb49172);
        for y in [0.3, 2.6, 5.21, 5.56] {
            m.bx([x, y, -20.], [18.2, 0.23, 6.35], STONE);
        }
        m.bx([x, 5.66, -20.], [17.5, 0.22, 5.62], 0x405568);
        for n in -5..=5 {
            let q = x + n as f32 * 1.57;
            for y in [1.36, 3.86] {
                m.bx([q, y, -16.96], [1., 1.89, 0.19], GLASS);
                m.bx([q, y, -16.84], [0.07, 1.92, 0.08], TRIM);
                m.bx([q, y - 0.95, -16.86], [1.22, 0.11, 0.25], STONE);
            }
            m.bx([q, 2.53, -16.58], [1.51, 0.15, 0.96], 0x27615c);
        }
        for j in -2..=2 {
            m.bx([x + j as f32 * 3., 5.92, -20.], [2., 0.52, 1.6], 0x83949b);
        }
    }
}
pub(super) fn street_cover(m: &mut Mesh, Cover(p, r, k): Cover) {
    let mut b = |x, y, z, w, d, l, c| m.bx(pt(p + V(x, z), y), [w, d, l], c);
    match k {
        5 => {
            // raised brick flowerbeds
            b(0., 0.58, 0., 2. * r.0, 1.16, r.1 * 2., 0xab6449);
            b(0., 1.12, 0., 2. * r.0 + 0.04, 0.18, r.1 * 2. + 0.04, STONE);
            b(
                0.,
                1.24,
                0.,
                2. * r.0 - 0.32,
                0.18,
                r.1 * 2. - 0.32,
                0x558b44,
            );
            street::bed(m, p, r);
        }
        6 => {
            // espresso kiosks
            b(0., 1.35, 0., 2. * r.0, 2.7, 2. * r.1, 0x1c5860);
            b(0., 1.57, r.1, 2. * r.0 - 0.46, 1.03, 0.08, IRON);
            b(0., 1., r.1 + 0.1, 2. * r.0, 0.13, 0.36, STONE);
            for j in -4..=4 {
                b(
                    j as f32 * r.0 * 0.22,
                    2.35,
                    r.1,
                    0.22 * r.0,
                    0.25,
                    0.66,
                    if j % 2 == 0 { 0xd64e37 } else { TRIM },
                );
            }
            b(
                0.,
                2.77,
                0.,
                2. * r.0 + 0.18,
                0.15,
                2. * r.1 + 0.18,
                0x395460,
            );
        }
        7 => {
            street::parked(m, p);
        }
        8 => {
            b(0., 0.37, 0., 2., 0.74, 2., 0x968373);
            models::tree(m, p, 1.12);
        }
        _ => {}
    }
}
/// Compass rose let into the paving, four units in radius.
pub(super) fn compass(m: &mut Mesh, center: V) {
    m.drum(center, 0.008, 0.005, 4., 0x98867b, 48);
    for r in [1.3, 3.65, 3.94] {
        m.ring(center, 0.019, r, 0.09, TRIM, 48);
    }
    for i in 0..8 {
        let d = V(1., 0.).rot(i as f32 * std::f32::consts::FRAC_PI_4);
        // Long points sit over short ones.
        let y = if i % 2 == 0 { 0.031 } else { 0.021 } + i as f32 * 0.001;
        for f in [-1., 1.] {
            m.tri(
                pt(center, y),
                pt(center + d * if i % 2 == 0 { 3.45 } else { 2.25 }, y),
                pt(center + d.rot(f * 0.91) * 0.91, y),
                if f > 0. { 0xf6ce83 } else { 0x475562 },
                1.,
            );
        }
    }
}
pub(super) fn plaza(walls: &[Cover]) -> Mesh {
    let mut m = Mesh(vec![], vec![], Finish::Scenery, vec![]);
    m.bx([0., -0.41, 0.], [170., 0.7, 170.], 0x494f54);
    m.bx([0., -0.15, 0.], [69., 0.29, 47.], 0xbcb5a7);
    for n in -17..=17 {
        let x = 2. * n as f32;
        m.line(V(x, -20.), V(x, 23.), 0., 0.026, 0x837c78);
    }
    for n in -10..=11 {
        let z = n as f32 * 2.;
        m.line(V(-34., z), V(34., z), 0., 0.026, 0x837c78);
    }
    for side in [-1., 1.] {
        for x in [3.8, 8., 13., 22., 28.] {
            m.line(V(side * x, -17.), V(side * x, 23.), 0.006, 0.32, 0x956c57);
        }
        for z in [-11., -5., 5., 9.] {
            m.line(V(-34., z), V(34., z), 0.007, 0.28, 0x956c57);
        }
        for z in [-13., 0., 13.] {
            m.ring(
                V(side * 31., z),
                0.026,
                1.8,
                0.16,
                tone(usize::from(side > 0.)),
                32,
            );
        }
        // Brick commercial blocks across Wynkoop and along the side streets.
        for i in -3..=3 {
            let x = i as f32 * 10.;
            let h = 4. + (i + 3) as f32 % 3.;
            let brick = if i % 2 == 0 { 0x904c39 } else { 0xc49474 };
            m.bx([x, h / 2., 31.], [9.8, h, 10.], brick);
            m.bx([x, h, 31.], [10., 0.31, 10.2], STONE);
            m.bx([x, h + 0.2, 31.], [9.5, 0.12, 9.6], 0x516575);
            m.bx([x - 2., h + 0.5, 29.], [2., 0.7, 1.4], 0x92a1a6);
            m.bx([side * 43., 3., x], [8., 6., 9.8], brick);
            m.bx([side * 43., 6., x], [8.2, 0.25, 10.], STONE);
            for j in -2..=2 {
                m.bx(
                    [side * 38.95, 3., x + j as f32 * 1.8],
                    [0.18, 3.7, 1.21],
                    GLASS,
                );
            }
        }
        for x in [4., 16., 27.] {
            for j in -3..=3 {
                let q = V(side * x, 14. + j as f32 * 1.12);
                m.line(q - V(1.44, 0.), q + V(1.44, 0.), 0.019, 0.54, 0xe8e2d4);
            }
        }
        for z in [-23., 23.] {
            m.line(V(-34., z), V(34., z), 0.05, 0.14, GOLD);
        }
        m.line(V(side * 34., -23.), V(side * 34., 23.), 0.05, 0.14, GOLD);
    }
    m.bx([0., 0., 14.], [76., 0.02, 9.], 0x404851);
    for z in [9.55, 18.45] {
        m.line(V(-34., z), V(34., z), 0.021, 0.25, TRIM);
    }
    for z in [13.85, 14.15] {
        m.line(V(-34., z), V(34., z), 0.015, 0.08, GOLD);
    }
    for i in -8..=8 {
        let x = i as f32 * 4.;
        for z in [11.3, 16.7] {
            m.line(V(x, z), V(x + 1.4, z), 0.014, 0.09, PAINT);
        }
    }
    // Inlaid compass and two flush fountains keep the middle lane open.
    compass(&mut m, V(0., 0.));
    for side in [-1., 1.] {
        let q = V(side * 16., 4.);
        m.drum(q, 0.008, 0.008, 2., 0x428c9c, 24);
        m.ring(q, 0.022, 2., 0.14, TRIM, 24);
        for j in 0..8 {
            let a = q + V(1.36, 0.).rot(j as f32 * 0.7854);
            m.ring(a, 0.027, 0.28, 0.05, 0xb8efed, 10);
            m.drum(a, 0.02, 0.27, 0.075, 0xc2f9ff, 5);
        }
    }
    for z in [-27., -32., -37.] {
        for j in -40..40 {
            m.bx([j as f32, 0., z], [0.28, 0.17, 3.], 0x6a4e39);
        }
        for side in [-1., 1.] {
            m.bx([0., 0.17, z + side], [84., 0.15, 0.15], 0x9caabd);
        }
    }
    for i in -2..=2 {
        let x = i as f32 * 12.;
        m.bx([x, 1.75, -32.], [11.7, 2.9, 3.4], 0xcad4d9);
        m.bx([x, 3.3, -32.], [11.7, 0.25, 3.4], 0x879398);
        m.bx([x, 0.85, -30.23], [11.7, 0.36, 0.15], 0x2279aa);
        for j in -4..=4 {
            m.bx([x + j as f32 * 1.2, 2.1, -30.27], [1., 0.9, 0.14], GLASS);
        }
    }
    for &c in walls {
        street_cover(&mut m, c);
    }
    station(&mut m);
    m
}
