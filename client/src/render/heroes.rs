// The champions a player can pick, and the two weapons that are built from boxes.
use super::comrade::{print, slab};
use super::models::{Act, Model, Pose};
use super::*;

/// Suit, plates, trim and skin.
const SUITS: [[u32; 4]; 6] = [
    [0x23262e, 0xe9edf0, 0x35d8ff, 0xf0c8a8],
    [0x1c1b20, 0x34323a, 0xf2f2ea, 0xd6a57c],
    [0x2a2320, 0xd8641c, 0xffc23c, 0xe2ab86],
    [0x16264a, 0x2c4f9e, 0xffd23c, 0xe8bd98],
    [0x2b2f3a, 0xc22a22, 0xf0b13a, 0xf0cdb4],
    [0x241c1a, 0xc98a1e, 0xffd54a, 0xe9b996],
];
/// Ten rows of ten pixels, the leftmost in the highest bit.
const EMBLEMS: [[u16; 10]; 6] = [
    [
        0b0000110000,
        0b0001111000,
        0b0001111000,
        0b0011001100,
        0b0011001100,
        0b0011111100,
        0b0111111110,
        0b1111111111,
        0b1100110011,
        0b0000110000,
    ],
    [
        0b1000000001,
        0b0100000010,
        0b0011111100,
        0b1111111111,
        0b0011001100,
        0b1111001111,
        0b0011001100,
        0b0111111110,
        0b1001111001,
        0b0000110000,
    ],
    [
        0b0001111000,
        0b0011001100,
        0b0110000110,
        0b0110000110,
        0b0011111100,
        0b0111111110,
        0b1111111111,
        0b1111111111,
        0b1111111111,
        0b0111111110,
    ],
    [
        0b0000011110,
        0b0000111100,
        0b0001111000,
        0b0011110000,
        0b0111111110,
        0b0000111100,
        0b0001111000,
        0b0001110000,
        0b0011000000,
        0b0010000000,
    ],
    [
        0b1100000011,
        0b1010000101,
        0b1110110111,
        0b0101111010,
        0b0011111100,
        0b0111111110,
        0b0011111100,
        0b0111111110,
        0b0001111000,
        0b0011001100,
    ],
    [
        0b0101111010,
        0b1111111111,
        0b1110000111,
        0b1101001011,
        0b1100000011,
        0b1100110011,
        0b1110000111,
        0b1111001111,
        0b0111111110,
        0b0010110100,
    ],
];
fn shade(k: u32, by: f32) -> u32 {
    let c = |s: u32| ((((k >> s) & 255) as f32 * by) as u32).min(255) << s;
    c(16) | c(8) | c(0)
}
/// Draw one part of a champion's suit instead of the armor `part` that would be at `p`.
pub(super) fn wear(m: &mut Mesh, who: &Player, part: Model, p: &Pose, act: &Act) {
    let n = (who.hero as usize - 1).min(5);
    let gold = light::gilded(who);
    let paint = |k: u32| {
        if act.hurt > 0.3 {
            0xffffff
        } else if gold {
            let lum = ((k >> 16) + (k >> 8 & 255) + (k & 255)) as f32 / 765.;
            shade(0xffc83a, 0.55 + 0.6 * lum)
        } else if who.dead > 0 {
            shade(k, 0.6)
        } else {
            k
        }
    };
    let [suit, plate, trim, skin] = SUITS[n].map(paint);
    let team = paint(tone(who.team));
    let steel = paint(0xb8c4cc);
    let dark = paint(0x15161a);
    let lit = who.dead == 0;
    let mut b = |at: Pt, box_: Pt, k: u32| slab(m, p, at, box_, k);
    match part {
        Model::BODY => {
            // A comic-book chest over a narrow waist.
            b([0., 0., 0.06], [0.27, 0.36, 0.2], suit);
            b([0., 0., 0.24], [0.25, 0.36, 0.2], suit);
            b([0., 0., 0.47], [0.33, 0.56, 0.3], suit);
            for y in [-0.135, 0.135] {
                b([0.17, y, 0.5], [0.05, 0.25, 0.2], plate);
            }
            for (i, z) in [0.19, 0.29].into_iter().enumerate() {
                for y in [-0.075, 0.075] {
                    b(
                        [0.128, y, z],
                        [0.03, 0.12, 0.08],
                        shade(plate, 0.85 - 0.1 * i as f32),
                    );
                }
            }
            b([0., 0., 0.13], [0.3, 0.4, 0.06], trim);
            b([0.15, 0., 0.13], [0.03, 0.12, 0.09], team);
            b([0., 0., 0.68], [0.14, 0.15, 0.12], skin);
            b([0., 0., 0.63], [0.24, 0.32, 0.06], plate);
            print(m, p, 0.198, 0.5, 0.24, &EMBLEMS[n], trim);
            back(m, who, n, p, act, [plate, trim, team, steel, dark], lit);
        }
        Model::HEAD => face(m, n, p, [skin, plate, trim, team, dark, steel], &paint, lit),
        Model::THIGH => {
            b([0.19, 0., 0.], [0.46, 0.18, 0.19], suit);
            b([0.2, 0., 0.09], [0.28, 0.15, 0.04], plate);
        }
        Model::SHIN => {
            b([0.17, 0., 0.], [0.4, 0.17, 0.18], suit);
            b([0.2, 0., 0.08], [0.34, 0.17, 0.06], plate);
            b([0.02, 0., 0.09], [0.12, 0.14, 0.08], trim);
        }
        Model::FOOT => {
            b([0.05, 0., -0.03], [0.31, 0.16, 0.14], plate);
            b([0.14, 0., -0.05], [0.14, 0.17, 0.09], trim);
            if n == 3 {
                // Winged heels, for someone who never slows down.
                for y in [-0.1, 0.1] {
                    b([-0.12, y, 0.05], [0.2, 0.02, 0.1], trim);
                }
            }
        }
        Model::ARM => {
            let wide = if n == 2 { 0.27 } else { 0.21 };
            b([0.13, 0., 0.], [0.34, wide * 0.8, wide * 0.8], suit);
            // Big shoulders. The rim is the color of the team.
            b([0.02, 0., 0.02], [0.24, 0.27, 0.28], plate);
            b([0.14, 0., 0.02], [0.05, 0.29, 0.3], team);
            match n {
                4 => {
                    // Lobster claws rise from the shoulders.
                    b([-0.12, 0., 0.06], [0.16, 0.14, 0.14], plate);
                    b([-0.26, 0.05, 0.08], [0.2, 0.06, 0.12], plate);
                    b([-0.24, -0.06, 0.08], [0.14, 0.05, 0.1], trim);
                }
                5 => {
                    for y in [-0.09, 0., 0.09] {
                        b([-0.13, y, 0.02], [0.12, 0.05, 0.12], trim);
                    }
                }
                _ => {}
            }
        }
        Model::FORE => {
            let wide = if n == 2 { 0.2 } else { 0.14 };
            b([0.15, 0., 0.], [0.32, wide, wide], suit);
            b([0.16, 0., 0.], [0.2, wide + 0.05, wide + 0.05], plate);
            b([0.27, 0., 0.], [0.04, wide + 0.06, wide + 0.06], trim);
            b([0.35, 0., 0.], [0.12, 0.13, 0.13], dark);
            if n == 1 {
                // Claws that dig bad ideas out of the ground.
                for y in [-0.05, 0., 0.05] {
                    b([0.45, y, 0.07], [0.2, 0.02, 0.03], steel);
                }
            }
        }
        _ => {}
    }
}
/// Capes, rockets and whatever else hangs behind.
fn back(m: &mut Mesh, who: &Player, n: usize, p: &Pose, act: &Act, k: [u32; 5], lit: bool) {
    let [plate, trim, team, steel, dark] = k;
    if n == 0 {
        // Two boosters that would rather be on their way to Mars.
        for y in [-0.17, 0.17] {
            slab(m, p, [-0.26, y, 0.42], [0.2, 0.2, 0.56], plate);
            slab(m, p, [-0.26, y, 0.75], [0.12, 0.12, 0.12], team);
            slab(m, p, [-0.26, y, 0.3], [0.22, 0.22, 0.06], team);
            slab(m, p, [-0.26, y, 0.1], [0.15, 0.15, 0.1], dark);
            for s in [-0.12, 0.12] {
                slab(m, p, [-0.28, y + s, 0.18], [0.12, 0.03, 0.18], trim);
            }
        }
        if lit {
            m.glow(|m| slab(m, p, [0.2, 0., 0.36], [0.03, 0.09, 0.09], trim));
        }
        return;
    }
    // A cape in the color of the team, swinging a little.
    let sway = 0.16 + 0.07 * (act.t * 3.1 + who.id as f32).sin();
    let mut fold = p.of(Pose::at(-0.19, 0., 0.64)).pitch(sway);
    for (i, wide) in [0.5, 0.58, 0.66].into_iter().enumerate() {
        slab(
            m,
            &fold,
            [0., 0., -0.17],
            [0.035, wide, 0.35],
            shade(team, 1. - 0.12 * i as f32),
        );
        fold = fold.of(Pose::at(0., 0., -0.33)).pitch(sway * 0.4);
    }
    match n {
        // The white stripe of a honey badger.
        1 => slab(m, p, [-0.225, 0., 0.42], [0.03, 0.2, 0.5], trim),
        2 => {
            for y in [-0.24, 0.24] {
                slab(m, p, [0.02, y, 0.02], [0.15, 0.1, 0.14], dark);
                slab(m, p, [0.02, y, 0.11], [0.09, 0.05, 0.05], steel);
            }
        }
        // A red tie, even in battle.
        3 => slab(m, p, [0.2, 0., 0.37], [0.02, 0.07, 0.3], 0xc8202a),
        // Waistcoat buttons and a bow tie.
        4 => {
            for z in [0.22, 0.3, 0.38] {
                slab(m, p, [0.2, 0., z], [0.02, 0.035, 0.035], trim);
            }
            for y in [-0.06, 0.06] {
                slab(m, p, [0.17, y, 0.63], [0.05, 0.09, 0.07], trim);
            }
        }
        // A mane across the shoulders.
        5 => {
            for i in 0..7 {
                let a = i as f32 - 3.;
                slab(
                    m,
                    p,
                    [-0.12, a * 0.1, 0.66 + 0.02 * (i % 2) as f32],
                    [0.2, 0.11, 0.16],
                    if i % 2 == 0 { plate } else { trim },
                );
            }
        }
        _ => {}
    }
}
fn face(m: &mut Mesh, n: usize, p: &Pose, k: [u32; 6], paint: &dyn Fn(u32) -> u32, lit: bool) {
    let [skin, plate, trim, team, dark, steel] = k;
    let mut b = |at: Pt, box_: Pt, k: u32| slab(m, p, at, box_, k);
    // Heads are a little big, so that a face reads from above.
    b([0.02, 0., 0.17], [0.29, 0.29, 0.34], skin);
    b([0.18, 0., 0.15], [0.05, 0.06, 0.08], shade(skin, 0.93));
    for y in [-0.075, 0.075] {
        b([0.167, y, 0.21], [0.01, 0.07, 0.05], paint(0xffffff));
        b([0.173, y * 0.95, 0.21], [0.01, 0.03, 0.045], dark);
    }
    let brow = |b: &mut dyn FnMut(Pt, Pt, u32), k: u32, tall: f32| {
        for y in [-0.075, 0.075] {
            b([0.175, y, 0.265], [0.03, 0.095, tall], k);
        }
    };
    match n {
        0 => {
            // Short, dark and swept up, with a pleased little smile.
            let hair = paint(0x4a3426);
            brow(&mut b, hair, 0.025);
            b([-0.05, 0., 0.36], [0.24, 0.3, 0.06], hair);
            b([0.07, 0.04, 0.38], [0.1, 0.2, 0.05], shade(hair, 1.2));
            b([-0.13, 0., 0.24], [0.07, 0.31, 0.22], hair);
            for y in [-0.15, 0.15] {
                b([-0.03, y, 0.28], [0.14, 0.025, 0.12], hair);
            }
            b([0.17, 0.02, 0.07], [0.01, 0.12, 0.025], paint(0x9a5248));
            b([0., 0., 0.02], [0.3, 0.32, 0.06], plate);
        }
        1 => {
            // A badger hood, glasses and a salt-and-pepper beard.
            let beard = paint(0x8b8a88);
            brow(&mut b, paint(0x2c2826), 0.03);
            b([0.08, 0., 0.03], [0.2, 0.3, 0.12], beard);
            b([0.17, 0., 0.095], [0.03, 0.15, 0.03], beard);
            b([-0.03, 0., 0.37], [0.34, 0.35, 0.12], dark);
            b([-0.13, 0., 0.18], [0.1, 0.35, 0.36], dark);
            b([-0.03, 0., 0.44], [0.36, 0.17, 0.04], trim);
            b([-0.19, 0., 0.22], [0.03, 0.17, 0.44], trim);
            for y in [-0.15, 0.15] {
                b([-0.06, y, 0.45], [0.06, 0.09, 0.09], dark);
            }
            for y in [-0.078, 0.078] {
                b([0.185, y, 0.255], [0.015, 0.12, 0.02], dark);
                b([0.185, y, 0.165], [0.015, 0.12, 0.02], dark);
            }
        }
        2 => {
            // Bald and proud, with headphones and a microphone that never leaves.
            brow(&mut b, paint(0x3b2c24), 0.03);
            b([0.01, 0., 0.35], [0.24, 0.24, 0.05], skin);
            b([0.09, 0., 0.03], [0.17, 0.3, 0.09], paint(0x6b5548));
            b([-0.01, 0., 0.41], [0.06, 0.34, 0.04], dark);
            for y in [-0.18, 0.18] {
                b([-0.01, y, 0.29], [0.06, 0.04, 0.24], dark);
                b([0., y, 0.18], [0.15, 0.09, 0.17], team);
            }
            b([0.13, 0.2, 0.1], [0.26, 0.025, 0.025], dark);
            b([0.27, 0.12, 0.09], [0.1, 0.11, 0.1], steel);
        }
        3 => {
            // A tidy parting and eyebrows that have already won the debate.
            let hair = paint(0x1c1614);
            brow(&mut b, hair, 0.05);
            b([-0.05, 0.05, 0.365], [0.25, 0.21, 0.06], shade(hair, 1.5));
            b([-0.05, -0.11, 0.355], [0.25, 0.09, 0.05], hair);
            b([0.09, 0.06, 0.36], [0.07, 0.17, 0.05], hair);
            b([-0.13, 0., 0.24], [0.07, 0.31, 0.22], hair);
            for y in [-0.15, 0.15] {
                b([-0.01, y, 0.27], [0.12, 0.03, 0.12], hair);
            }
            b([0.17, 0., 0.075], [0.01, 0.1, 0.04], paint(0x7a2f2a));
            b([0., 0., 0.02], [0.3, 0.32, 0.06], trim);
        }
        4 => {
            // A cloud of silver curls, a trimmed beard and two feelers.
            let curl = |i: usize| paint([0xdfe3e6, 0xc4cacf, 0xb2b9c0][i % 3]);
            brow(&mut b, curl(2), 0.03);
            b([0.1, 0., 0.02], [0.16, 0.28, 0.07], curl(2));
            for (i, (x, y, z)) in [
                (0.07, -0.11, 0.41),
                (0.08, 0.02, 0.44),
                (0.06, 0.13, 0.41),
                (-0.08, -0.1, 0.45),
                (-0.08, 0.06, 0.47),
                (-0.05, -0.2, 0.33),
                (-0.05, 0.2, 0.33),
                (-0.06, -0.21, 0.19),
                (-0.06, 0.21, 0.19),
                (-0.17, -0.09, 0.33),
                (-0.17, 0.09, 0.31),
                (-0.18, 0., 0.17),
                (-0.14, -0.15, 0.07),
                (-0.14, 0.15, 0.07),
            ]
            .into_iter()
            .enumerate()
            {
                let s = 0.16 + 0.02 * (i % 3) as f32;
                b([x, y, z], [s, s, s], curl(i));
            }
            for y in [-0.1, 0.1] {
                b([0.1, y, 0.58], [0.025, 0.025, 0.24], plate);
                b([0.2, y * 1.3, 0.7], [0.22, 0.025, 0.025], plate);
            }
        }
        _ => {
            // Hair that fears no comb, and sideburns to match.
            let hair = |i: usize| paint([0x4a3122, 0x5e4030, 0x3b271b][i % 3]);
            brow(&mut b, hair(0), 0.045);
            for (i, (x, y, z, s)) in [
                (0.12, -0.08, 0.4, 0.15),
                (0.13, 0.06, 0.42, 0.16),
                (0.02, -0.14, 0.42, 0.18),
                (0.02, 0.14, 0.43, 0.18),
                (0., 0., 0.47, 0.2),
                (-0.12, -0.1, 0.42, 0.2),
                (-0.12, 0.1, 0.44, 0.2),
                (-0.16, 0., 0.3, 0.2),
                (-0.1, -0.18, 0.28, 0.16),
                (-0.1, 0.18, 0.28, 0.16),
                (-0.15, 0., 0.13, 0.2),
            ]
            .into_iter()
            .enumerate()
            {
                b([x, y, z], [s, s, s], hair(i));
            }
            for y in [-0.16, 0.16] {
                b([0.05, y, 0.14], [0.15, 0.05, 0.2], hair(1));
                b([0.1, y * 0.95, 0.05], [0.13, 0.06, 0.09], hair(0));
            }
            // Mid-shout.
            b([0.17, 0., 0.065], [0.01, 0.13, 0.07], paint(0x6a1c1a));
            b([0.176, 0., 0.09], [0.01, 0.11, 0.018], paint(0xffffff));
        }
    }
    if lit && n == 0 {
        m.glow(|m| slab(m, p, [0.0, 0.17, 0.2], [0.1, 0.03, 0.06], trim));
    }
}
/// A chainsaw nobody should be able to lift. `gun` points along the blade.
pub(super) fn chainsaw(m: &mut Mesh, gun: &Pose, t: f32, running: bool, golden: bool, k: u32) {
    let (case, bar) = if golden {
        (0xf0b428, 0xffe08a)
    } else {
        (0xe8641c, 0xc3ccd2)
    };
    let shiver = if running { (t * 90.).sin() * 0.012 } else { 0. };
    let gun = &gun.of(Pose::at(0., 0., shiver));
    slab(m, gun, [0.08, 0., 0.02], [0.52, 0.26, 0.28], case);
    slab(m, gun, [0.06, 0., 0.18], [0.36, 0.2, 0.06], DARK);
    slab(m, gun, [-0.02, 0.15, 0.02], [0.2, 0.05, 0.2], DARK);
    slab(m, gun, [0.3, 0., 0.24], [0.05, 0.34, 0.05], DARK);
    slab(m, gun, [-0.24, 0., -0.02], [0.16, 0.08, 0.18], DARK);
    slab(m, gun, [0.36, 0., 0.], [0.08, 0.3, 0.36], k);
    let (from, len, tall) = (0.4, 2.15, 0.27);
    slab(m, gun, [from + len * 0.5, 0., 0.], [len, 0.05, tall], bar);
    slab(m, gun, [from + len, 0., 0.], [0.12, 0.05, tall * 0.7], bar);
    slab(
        m,
        gun,
        [from + len * 0.45, 0., 0.],
        [len * 0.6, 0.06, 0.05],
        DARK,
    );
    // Teeth run out along the top and back along the bottom.
    let step = len / 13.;
    let run = if running { (t * 9.).fract() * step } else { 0. };
    for i in 0..13 {
        let x = i as f32 * step;
        for (s, x) in [(1., x + run), (-1., x + step - run)] {
            slab(
                m,
                gun,
                [from + x, 0., s * (tall * 0.5 + 0.03)],
                [step * 0.55, 0.075, 0.075],
                0x3a4046,
            );
        }
    }
}
/// The gun of a flamethrower. Its tanks go on the back.
pub(super) fn flamer(m: &mut Mesh, gun: &Pose, t: f32, k: u32) {
    slab(m, gun, [0.12, 0., 0.], [0.6, 0.12, 0.14], 0x3c4448);
    slab(m, gun, [0.02, 0., -0.14], [0.09, 0.08, 0.2], DARK);
    slab(m, gun, [0.22, 0., 0.1], [0.3, 0.1, 0.07], k);
    slab(m, gun, [0.66, 0., 0.], [0.55, 0.08, 0.08], 0xa6b0b4);
    slab(m, gun, [0.95, 0., 0.], [0.16, 0.16, 0.16], 0xd23a1c);
    slab(m, gun, [0.35, 0., -0.12], [0.34, 0.13, 0.13], 0xd23a1c);
    let flick = 0.06 + 0.03 * (t * 23.).sin().abs();
    m.glow(|m| slab(m, gun, [1.06, 0., -0.06], [flick, 0.05, 0.05], 0xffa030));
}
pub(super) fn tanks(m: &mut Mesh, body: &Pose) {
    for y in [-0.13, 0.13] {
        slab(m, body, [-0.36, y, 0.36], [0.22, 0.22, 0.58], 0xd23a1c);
        slab(m, body, [-0.36, y, 0.36], [0.23, 0.23, 0.08], 0xffd23c);
        slab(m, body, [-0.36, y, 0.69], [0.1, 0.1, 0.1], 0xa6b0b4);
    }
}
#[test]
fn every_champion_looks_different() {
    let mut seen: Vec<Vec<f32>> = vec![];
    for hero in 1..=HEROES.len() as u8 {
        let who = Player {
            hero,
            hp: 100,
            ..Default::default()
        };
        let act = Act {
            t: 1.,
            kick: 0.,
            hurt: 0.,
        };
        let mut m = Mesh::default();
        wear(&mut m, &who, Model::HEAD, &Pose::HOME, &act);
        assert!(m.0.iter().all(|x| x.is_finite()) && !seen.contains(&m.0));
        seen.push(m.0);
    }
}
