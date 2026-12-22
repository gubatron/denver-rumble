// The campaign's ordinary enemy: young, unemployed and ready for the revolution.
use super::models::{Act, Model, Pose};
use super::*;

const HAIR: [u32; 8] = [
    0x2f7dff, 0x1fb6e8, 0x3a5cff, 0xff4fa8, 0x46c85a, 0x8f4be0, 0x2f7dff, 0x3b2a22,
];
const SKIN: [u32; 5] = [0xf0c3a2, 0xe0a883, 0xc98d68, 0x9a6744, 0xf4d2b8];
const PANTS: [u32; 5] = [0x4d627c, 0x6d7f94, 0x2c2c33, 0x77705a, 0x5a5348];
const SHOES: [u32; 4] = [0x23232a, 0xb8b0a2, 0x8a2f2a, 0x6b5138];
/// Shirt, print, then the picture.
const SHIRTS: [(u32, u32, &[u16; 10]); 6] = [
    (0xb3202a, 0xffd23c, &SICKLE),
    (0x1d1d22, 0xf03a34, &FIST),
    (0xb3202a, 0x141416, &CHE),
    (0xd8d2c2, 0xb3202a, &FIST),
    (0x4d5a3a, 0xf03a34, &CHE),
    (0x1d1d22, 0xffd23c, &SICKLE),
];
/// Ten rows of ten pixels, the leftmost in the highest bit.
const FIST: [u16; 10] = [
    0b0110110110,
    0b1110110111,
    0b1110110111,
    0b1110110111,
    0b0000000111,
    0b1111110111,
    0b1111110111,
    0b0111111110,
    0b0011111100,
    0b0011111100,
];
const SICKLE: [u16; 10] = [
    0b0001111000,
    0b0110011100,
    0b1111001110,
    0b1110000110,
    0b0111000011,
    0b0011100011,
    0b0001110110,
    0b0100111110,
    0b1111111100,
    0b1100000110,
];
const CHE: [u16; 10] = [
    0b0011111000,
    0b0111011110,
    0b1111111111,
    0b1100000011,
    0b1101001011,
    0b1100000011,
    0b1100110011,
    0b0110000110,
    0b0101111010,
    0b0011111100,
];
/// A box in any position: `at` and `box_` are forward, sideways and up in `p`.
pub(super) fn slab(m: &mut Mesh, p: &Pose, at: Pt, box_: Pt, k: u32) {
    let corner = |i: usize| {
        let s = |bit: usize| if i >> bit & 1 == 1 { 0.5 } else { -0.5 };
        p.point([
            at[0] + box_[0] * s(0),
            at[1] + box_[1] * s(1),
            at[2] + box_[2] * s(2),
        ])
    };
    for face in [
        [0, 1, 3, 2],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 3, 7, 5],
    ] {
        m.quad(face.map(corner), k, 1.);
    }
}
/// A picture on an upright surface `x` ahead of `p`, `size` wide, centered at height `z`.
pub(super) fn print(m: &mut Mesh, p: &Pose, x: f32, z: f32, size: f32, rows: &[u16; 10], k: u32) {
    let step = size / 10.;
    // Sideways is to the right of whoever wears it, so to the left of who looks at them.
    let flip = if x > 0. { -1. } else { 1. };
    for (j, row) in rows.iter().enumerate() {
        let top = z + size * 0.5 - j as f32 * step;
        let mut i = 0;
        while i < 10 {
            let set = |i: usize| i < 10 && row >> (9 - i) & 1 == 1;
            if !set(i) {
                i += 1;
                continue;
            }
            let from = i;
            while set(i) {
                i += 1;
            }
            let y = |i: usize| flip * (i as f32 * step - size * 0.5);
            let q = [(from, top), (i, top), (i, top - step), (from, top - step)];
            m.quad(q.map(|(i, z)| p.point([x, y(i), z])), k, 1.);
        }
    }
}
pub(super) fn fist(m: &mut Mesh, p: &Pose, x: f32, z: f32, size: f32, k: u32) {
    print(m, p, x, z, size, &FIST, k);
}
/// Draw clothes instead of the armor `part` that would be at `p`.
pub(super) fn wear(m: &mut Mesh, id: u32, part: Model, p: &Pose, act: &Act) {
    let n = id as usize;
    let of = |list: &[u32], n: usize| list[n % list.len()];
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let skin = paint(of(&SKIN, n / 2));
    let hair = paint(of(&HAIR, n));
    let (shirt, ink, picture) = SHIRTS[n % SHIRTS.len()];
    let shirt = paint(shirt);
    let pants = paint(of(&PANTS, n / 3));
    let mut b = |at, box_, k| slab(m, p, at, box_, k);
    match part {
        Model::BODY => {
            // A shirt two sizes too big over sagging trousers.
            b([0., 0., 0.4], [0.3, 0.54, 0.5], shirt);
            b([0., 0., 0.13], [0.35, 0.5, 0.1], shirt);
            b([0., 0., 0.03], [0.29, 0.4, 0.18], pants);
            b([0., 0., 0.68], [0.13, 0.14, 0.12], skin);
            // Stains.
            b([0.152, 0.17, 0.2], [0.01, 0.08, 0.06], 0x6e5a3c);
            for x in [0.153, -0.153] {
                print(m, p, x, 0.41, 0.44, picture, ink);
            }
            if n % 5 == 2 {
                // A cardboard sign for the next rally.
                slab(m, p, [-0.24, 0., 0.9], [0.05, 0.05, 1.3], 0x8a6a44);
                slab(m, p, [-0.24, 0., 1.6], [0.04, 0.82, 0.62], 0xc49a62);
                for x in [-0.215, -0.265] {
                    let near = Pose::at(x, 0., 0.);
                    let flip = if x > -0.24 { 0.001 } else { -0.001 };
                    print(m, &p.of(near), flip, 1.6, 0.54, &FIST, 0xb3202a);
                }
            }
        }
        Model::HEAD => {
            b([0.02, 0., 0.15], [0.25, 0.25, 0.3], skin);
            b([0.155, 0., 0.13], [0.04, 0.05, 0.06], skin);
            match n % 4 {
                // Long and unwashed, a shaved side, a bun, a knit cap.
                0 => {
                    b([-0.03, 0., 0.32], [0.34, 0.34, 0.1], hair);
                    b([-0.12, 0., 0.12], [0.12, 0.36, 0.42], hair);
                    b([0.11, 0.09, 0.27], [0.08, 0.14, 0.08], hair);
                }
                1 => {
                    b([-0.02, 0.05, 0.34], [0.34, 0.26, 0.14], hair);
                    b([0.04, 0.17, 0.2], [0.26, 0.06, 0.26], hair);
                }
                2 => {
                    b([-0.03, 0., 0.31], [0.32, 0.32, 0.1], hair);
                    b([-0.13, 0., 0.22], [0.08, 0.3, 0.2], hair);
                    b([-0.1, 0., 0.43], [0.17, 0.17, 0.16], hair);
                }
                _ => {
                    b([-0.01, 0., 0.33], [0.33, 0.33, 0.14], paint(0x8c2a30));
                    b([-0.1, 0., 0.14], [0.12, 0.33, 0.28], hair);
                    b([0.13, 0., 0.26], [0.05, 0.28, 0.05], hair);
                }
            }
            if n % 3 != 1 {
                // Big round glasses.
                for y in [-0.075, 0.075] {
                    b([0.153, y, 0.185], [0.02, 0.115, 0.1], 0x18181c);
                    b([0.165, y, 0.185], [0.01, 0.075, 0.06], 0xcfe6ee);
                }
            }
            if n % 3 == 1 {
                // The beard is a work in progress.
                b([0.12, 0., 0.02], [0.09, 0.22, 0.08], paint(0x5a4030));
            }
            // Nose ring.
            b([0.18, 0., 0.1], [0.015, 0.03, 0.02], 0xffd23c);
        }
        Model::THIGH => {
            b([0.19, 0., 0.], [0.46, 0.18, 0.19], pants);
            b([0.35, 0., 0.09], [0.1, 0.12, 0.03], skin);
        }
        Model::SHIN => {
            b([0.17, 0., 0.], [0.4, 0.16, 0.17], pants);
            if n % 2 == 0 {
                b([0.12, 0., 0.08], [0.07, 0.11, 0.02], skin);
            }
        }
        Model::FOOT => b([0.05, 0., -0.04], [0.29, 0.13, 0.12], paint(of(&SHOES, n))),
        Model::ARM => {
            b([0.08, 0., 0.], [0.24, 0.19, 0.19], shirt);
            b([0.22, 0., 0.], [0.2, 0.1, 0.1], skin);
        }
        Model::FORE => {
            b([0.16, 0., 0.], [0.32, 0.09, 0.09], skin);
            b([0.25, 0., 0.], [0.05, 0.11, 0.11], 0x1d1d22);
            b([0.35, 0., 0.], [0.1, 0.11, 0.11], skin);
        }
        _ => {}
    }
}
#[test]
fn prints_read_from_left_to_right_on_both_sides() {
    // One dot in the left column, on someone who faces the viewer (towards +z).
    let mut rows = [0; 10];
    rows[0] = 0b1000000000;
    for (x, side) in [(0.2, -1.), (-0.2, 1.)] {
        let mut m = Mesh::default();
        let p = Pose::stand(V(0., 0.), 0., V(0., 1.));
        print(&mut m, &p, x, 1., 1., &rows, 0xffffff);
        // On screen that is towards -x in front, and towards +x seen from behind.
        assert!(m.0[0] * side > 0.3, "{x} {}", m.0[0]);
    }
}
