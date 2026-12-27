// The campaign's ordinary enemy: young, unemployed and ready for the revolution.
use super::models::{Look, Model, Pose};
use super::*;

// Never a clear light blue on clothes: that is what friends wear.
const HAIR: [u32; 5] = [0x6921a7, 0xd32d76, 0xb8381c, 0x50861c, 0x433194];
const HATS: [u32; 3] = [0xb3202a, 0x1d1d22, 0x8c2a30];
const SHIRTS: [u32; 5] = [0xa51628, 0x39293e, 0x775628, 0xad411a, 0x651531];
const PANTS: [u32; 5] = [0x413342, 0x28262f, 0x574634, 0x343044, 0x45452b];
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
    let of = |list: &[u32], step: usize| list[(n / step + kind * 3) % list.len()];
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
    let mut joint = *p;
    if part == Model::HEAD {
        let tilt = ((n / 4) % 5) as f32 - 2.;
        joint = joint.of(Pose::at(0.02 * tilt, 0., 0.021 * tilt)
            .roll(0.075 * tilt)
            .pitch(0.045 * tilt));
    }
    if part == Model::BODY {
        joint.y = joint.y.map(|v| v * [1.09, 1.04, 0.91, 0.98][kind]);
    }
    // A zipped jacket, scarf over the nose and a rolled banner on the pack.
    let sign = n % 5 == 2;
    let rally = n / TYPES % 3 == 1;
    if part == Model::HEAD && !close {
        // The voxel grid joins the tips of the mohawk at arena scale.
        if kind == 2 {
            for i in -2..=2 {
                let f = i as f32;
                let tuft = joint.of(Pose::at(-0.056, 0., 0.422).pitch(f * 0.47 - 0.16));
                let z = 0.68 - 0.032 * f.abs();
                let base = [
                    [-0.087, 0., 0.397],
                    [0., -0.064, 0.397],
                    [0.087, 0., 0.397],
                    [0., 0.064, 0.397],
                ];
                for j in 0..4 {
                    let tip = [0., 0., z];
                    m.tri(
                        tuft.point(base[j]),
                        tuft.point(base[(j + 1) % 4]),
                        tuft.point(tip),
                        if look.hurt > 0.3 { 0xffffff } else { color },
                        [0.63, 0.9, 1., 0.79][j],
                    );
                }
            }
        }
        // Eyelids are smaller than one voxel at arena resolution.
        let c = |k| if look.hurt > 0.3 { 0xffffff } else { k };
        for side in [-1., 1.] {
            let brow = joint.of(Pose::at(0.192, side * 0.082, 0.339)
                .yaw(side * 0.26)
                .roll(side * 0.145));
            slab(
                m,
                &brow,
                [0.; 3],
                [0.063, 0.135, if kind % 3 == 0 { 0.118 } else { 0.079 }],
                c(0x2e1417),
            );
            for (x, y, w, k) in [
                (0.041, 0., 0.041, 0xe1b688),
                (0.048, -side * 0.008, 0.016, 0x1c1317),
            ] {
                let eye = [
                    [x, y - w, -0.029],
                    [x, y + w, -0.029],
                    [x, y + w, 0.011],
                    [x, y - w, 0.011],
                ];
                m.quad(eye.map(|v| brow.point(v)), c(k), 1.);
            }
        }
        slab(
            m,
            &joint,
            [0.188, 0., 0.147],
            [0.045, 0.112, 0.044],
            c(0x641922),
        );
    }
    if part == Model::HEAD && rally && !sign {
        let c = |k| if look.hurt > 0.3 { 0xffffff } else { k };
        stages::slab(
            m,
            &joint,
            [0.144, 0., 0.165],
            [0.198, 0.33, 0.168],
            c(0x401521),
        );
        slab(
            m,
            &joint,
            [0.245, 0., 0.197],
            [0.012, 0.29, 0.025],
            c(0xcc4829),
        );
    }
    if part == Model::BODY && !close {
        m.model(Model::JERKIN, joint, look);
        let c = |k| if look.hurt > 0.3 { 0xffffff } else { k };
        if rally && !sign {
            slab(m, p, [-0.26, 0., 0.33], [0.24, 0.44, 0.47], c(0x59321c));
            slab(m, p, [-0.26, 0., 0.63], [0.17, 0.63, 0.16], c(0xb53420));
            for side in [-1., 1.] {
                slab(
                    m,
                    p,
                    [-0.26, side * 0.16, 0.63],
                    [0.185, 0.045, 0.18],
                    c(0x261820),
                );
                slab(
                    m,
                    &p.roll(side * 0.12),
                    [0.177, side * 0.234, 0.43],
                    [0.072, 0.066, 0.49],
                    c(0x653820),
                );
            }
        } else {
            match kind {
                0 => fist(m, &joint, 0.235, 0.36, 0.301, c(0xe9a03f)),
                1 => {
                    let belt = joint.of(Pose::at(0.219, 0., 0.342).roll(0.641));
                    slab(m, &belt, [0.; 3], [0.058, 0.087, 0.762], c(0x6c4026));
                    slab(
                        m,
                        &belt,
                        [0.032, 0., 0.071],
                        [0.034, 0.104, 0.087],
                        c(0xd3a444),
                    );
                    slab(
                        m,
                        &joint,
                        [0., -0.327, 0.031],
                        [0.214, 0.145, 0.198],
                        c(0x542819),
                    );
                }
                2 => {
                    for side in [-1., 1.] {
                        slab(
                            m,
                            &joint.of(Pose::at(0.222, 0., 0.354).roll(0.644 * side)),
                            [0.; 3],
                            [0.038, 0.058, 0.295],
                            c(0xe03a1c),
                        );
                        for i in -1..=1 {
                            slab(
                                m,
                                &joint,
                                [i as f32 * 0.077, side * 0.256, 0.644],
                                [0.043, 0.036, 0.083],
                                c(0xd6b587),
                            );
                        }
                    }
                }
                _ => {
                    slab(
                        m,
                        &joint,
                        [0., 0., 0.647],
                        [0.34, 0.392, 0.118],
                        c(0xb41c22),
                    );
                    slab(
                        m,
                        &joint,
                        [-0.31, 0., 0.341],
                        [0.263, 0.415, 0.481],
                        c(0x754126),
                    );
                    slab(
                        m,
                        &joint,
                        [-0.441, 0., 0.302],
                        [0.074, 0.289, 0.174],
                        c(0x422221),
                    );
                    slab(
                        m,
                        &joint.of(Pose::at(-0.305, 0.074, 0.726).pitch(-0.204)),
                        [0.; 3],
                        [0.097, 0.104, 0.477],
                        c(0xd4bc8e),
                    );
                }
            }
        }
    } else if !close && let Some(model) = street_part(part) {
        let width = [0.94, 1.06, 0.83, 1.][kind];
        joint.y = joint.y.map(|v| v * width);
        joint.z = joint.z.map(|v| v * width);
        m.model(model, joint, look);
    } else {
        m.clay(heroes::clay(HEROES.len() + kind, name, close), joint, look);
    }
    if part == Model::BODY && sign {
        // Keep the lettering below the health bar, clear of the hair.
        let q = p.of(Pose::at(-0.35, 0.43, 0.88).roll(-0.29));
        let c = |k| if look.hurt > 0.3 { 0xffffff } else { k };
        slab(m, &q, [0., 0., -0.29], [0.049, 0.05, 0.94], c(0x69432d));
        slab(m, &q, [0., 0., 0.33], [0.048, 0.96, 0.58], c(0xd5ae73));
        let words = [
            ["FREE", "TACOS"],
            ["VOTE", "LATER"],
            ["RENT", "0"],
            ["NO", "FEES"],
        ][kind];
        for (i, w) in words.iter().enumerate() {
            stages::slogan(
                m,
                w,
                0.029,
                c(if i == 0 { 0x311720 } else { 0x95101a }),
                |x, y| q.point([-0.031, x, 0.46 - 0.25 * i as f32 + y]),
            );
        }
        fist(m, &q, 0.032, 0.33, 0.48, c(0x9a1622));
    }
}

/// The arena uses fitted sleeves over the same animated bones as the close-up.
pub(super) fn street_part(part: Model) -> Option<Model> {
    Some(match part {
        Model::ARM => Model::CUFF,
        Model::FORE => Model::MITT,
        Model::THIGH => Model::DENIM,
        Model::SHIN => Model::GAITER,
        Model::FOOT => Model::TREAD,
        _ => return None,
    })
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

#[test]
fn crowd_budget() {
    let atelier = clay::Atelier::new(heroes::CLAY);
    let mut counts = [None; heroes::CLAYS];
    let mut peak = [0; TYPES];
    // A full cycle of bodies, jackets and signs, including the held weapon.
    for id in 0..60 {
        for slot in [2, 3, 4, 5] {
            let mut m = Mesh::default();
            let p = Player {
                role: Role::Comrade,
                id,
                slot,
                dir: V(1., 0.),
                hp: 70,
                max: 70,
                moving: true,
                ..Default::default()
            };
            models::operator(&mut m, &p, &models::Gait::default(), models::Act::default());
            let mut n = m.0.len() / 18;
            for i in m.1 {
                n += if i.clay == 0 {
                    models::range(i.model).1 as usize / 3
                } else {
                    let j = i.clay as usize - 1;
                    *counts[j].get_or_insert_with(|| {
                        let (hero, part, detail) = heroes::unclay(j);
                        atelier.part(hero, part, detail).len() / 60
                    })
                };
            }
            assert!(
                (1..=3500).contains(&n),
                "{id} slot {slot} has {n} triangles"
            );
            let kind = id as usize % TYPES;
            peak[kind] = peak[kind].max(n);
        }
    }
    println!("armed comrade peaks {peak:?}");
}

#[test]
fn each_costume_has_a_hand_prop() {
    let mut m = Mesh::default();
    let pose = Pose::at(0., 0., 0.);
    for id in 0..TYPES as u32 {
        m.clear();
        let p = Player {
            id,
            role: Role::Comrade,
            ..Default::default()
        };
        assert!(effects::issued(&mut m, &pose, &p));
        assert!((1..300).contains(&(m.0.len() / 18)));
    }
    assert!(!effects::issued(&mut m, &pose, &Player::default()));
}
