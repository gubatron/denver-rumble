// The campaign's ordinary enemy: young, unemployed and ready for the revolution.
use super::models::{Look, Model, Pose};
use super::*;

// Never a clear light blue on clothes: that is what friends wear.
const HAIR: [u32; 5] = [0x2f7dff, 0xff4fa8, 0x3a5cff, 0x46c85a, 0x8f4be0];
const HATS: [u32; 3] = [0xb3202a, 0x1d1d22, 0x8c2a30];
const SHIRTS: [u32; 5] = [0xc0242c, 0x26262c, 0xd8d2c2, 0xd8641c, 0x8c2a30];
const PANTS: [u32; 5] = [0x4d627c, 0x2c2c33, 0x77705a, 0x6d7f94, 0x5a5348];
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
/// How many kinds of comrade there are. See comrades.clay.
pub(super) const TYPES: usize = 4;
/// Draw a comrade's part instead of the armor `part` that would be at `p`.
pub(super) fn wear(m: &mut Mesh, id: u32, part: Model, p: &Pose, look: Look, close: bool) {
    let n = id as usize;
    let kind = n % TYPES;
    // Ids often go up in steps, so each choice counts with its own.
    let of = |list: &[u32], step: usize| list[(n / step + n) % list.len()];
    let (name, color) = match part {
        // The comandante and the student cover their hair.
        Model::HEAD if kind % 2 == 1 => ("HEAD", of(&HATS, TYPES)),
        Model::HEAD => ("HEAD", of(&HAIR, TYPES)),
        Model::BODY => ("BODY", of(&SHIRTS, TYPES)),
        Model::ARM => ("ARM", of(&SHIRTS, TYPES)),
        Model::FORE => ("FORE", of(&SHIRTS, TYPES)),
        Model::THIGH => ("THIGH", of(&PANTS, TYPES)),
        Model::SHIN => ("SHIN", of(&PANTS, TYPES)),
        Model::FOOT => ("FOOT", 0xffffff),
        _ => return,
    };
    let look = Look {
        accent: color,
        ..look
    };
    let clay = heroes::clay(HEROES.len() + kind, name, close);
    m.clay(clay, *p, look);
    if part == Model::BODY && n % 5 == 2 {
        // A cardboard sign for the next rally.
        let sign = heroes::clay(HEROES.len(), "CAPE", false);
        m.clay(sign, p.of(Pose::at(-0.26, 0., 1.3)), look);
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
