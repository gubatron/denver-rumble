//! Mile High: hands in the air, piano up front.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 127.,
        swing: 0.1,
        skip: 4,
        intro: 8,
        bars: 72,
        r: Rng::new(37),
    };
    // 8 organ groove, 16 piano, 32 second part, 40 piano alone, 48 everything, 64 organ, 72 out.
    let alone = |a| on(a, &[(40, 48)]);
    let (kick, hits) = kicks(
        &mut s,
        Kick {
            decay: 0.26,
            click: 0.6,
            ..K909
        },
        |a| match a {
            a if alone(a) => "",
            a if a % 16 == 15 => "9...9...9.......",
            a if a % 8 == 3 => "9...9...9...9..6",
            _ => "9...9...9...9...",
        },
    );
    let mut claps = s.tape();
    s.beat(
        |a| match a {
            0..4 | 40..44 => "",
            44..46 => "4...4...5...5...",
            46 => "5.5.5.5.6.6.6.6.",
            47 => "6666777788889...",
            a if a % 8 == 7 => "....8.......8.45",
            _ => "....8.......8...",
        },
        |at, v, _, r| {
            clap(&mut claps, at, 1.1, 0.085, v, r);
            snare(&mut claps, at, S909, v * 0.45, r);
        },
    );
    let top = hats(
        &mut s,
        [HAT, Metal { decay: 0.2, ..OPEN }],
        |a| match a {
            2..40 | 48..80 => ["4253425342534253", "4253425342534265"][a % 2],
            _ => "",
        },
        |a| match a {
            8..40 | 48..80 => "..9...9...9...9.",
            _ => "",
        },
    );
    let mut ride = s.tape();
    s.beat(
        |a| {
            if on(a, &[(24, 40), (48, 64)]) {
                "6...6...6...6..."
            } else {
                ""
            }
        },
        |at, v, _, r| metal(&mut ride, at, RIDE, v, 2., r),
    );
    let mut perc = s.tape();
    let six = s.six();
    s.beat(
        |a| {
            if on(a, &[(16, 40), (48, 80)]) {
                "6.46.46.6.46.464"
            } else {
                ""
            }
        },
        |at, v, _, r| shaker(&mut perc, at, six * 0.8, v, 0.3, r),
    );
    let mut skins = s.tape();
    s.beat(
        |a| match a {
            8..40 | 56..80 => ["..5..6....5..6.4", "..5..6..4.6.5..4"][a % 2],
            _ => "",
        },
        |at, v, step, r| {
            let tune = [0., 0., 5., 0., 0., 5., 0., -3.][step / 2];
            hit(&mut skins, at, CONGA, tune + 2., v, -0.4, r);
        },
    );
    let noise = arrivals(&mut s, &[8, 16, 32, 48, 56, 64], &[16, 32, 48, 64]);

    let first = [
        chord("A3 C4 G4 A4"),
        chord("B3 D4 G4 B4"),
        chord("B3 D4 G4 B4"),
        chord("C4 E4 G4 C5"),
    ];
    // A lift: each chord starts where the melody of the last one ended.
    let lift = [
        chord("A3 C4 F4 E5"),
        chord("B3 E4 G4 D5"),
        chord("C4 E4 A4 C5"),
        chord("C4 F4 G4 D5"),
    ];
    let up = |a| on(a, &[(32, 40), (56, 64)]);
    let changes = |a: usize| if up(a) { &lift[a % 4] } else { &first[a % 4] };
    let roots = |a: usize| {
        if up(a) {
            ["D2", "E2", "F2", "G1"][a % 4]
        } else {
            ["F1", "G1", "E1", "A1"][a % 4]
        }
    };
    let mut grand = s.tape();
    s.comp(
        |a| {
            let line = match a {
                16..40 | 48..64 | 72..80 => {
                    ["8-.7-.8-..7-.8-.", "8-.7-.8-..7-.7-6"][usize::from(a % 4 == 3)]
                }
                40..44 => ["7-----6---5---..", "7---5-.6--..5---"][a % 2],
                44..48 => "7-.6-.7-..6-.7-.",
                _ => return None,
            };
            Some((line, changes(a)))
        },
        |n, _, _, r| {
            piano(
                &mut grand,
                Note {
                    len: n.len * 1.15,
                    ..n
                },
                1.25,
                r,
            )
        },
    );
    // The left hand doubles the bottom of the chord an octave down.
    s.comp(
        |a| on(a, &[(24, 40), (40, 48), (48, 64)]).then(|| ("8---..7-..6-.7-.", &changes(a)[..1])),
        |n, _, _, r| {
            let low = Note {
                pitch: n.pitch - 12.,
                vel: n.vel * 0.8,
                ..n
            };
            piano(&mut grand, low, 1., r);
        },
    );
    squeeze(&mut grand, -24., 3.5, 0.006, 0.12, 4.);
    eq(&mut grand, Eq::Low(220., -3.));
    eq(&mut grand, Eq::Bell(1800., 2.5, 0.9));
    s.filter(
        &mut grand,
        &[
            (16., 900.),
            (24., 15000.),
            (40., 15000.),
            (40.1, 5000.),
            (47., 15000.),
            (72., 15000.),
            (80., 500.),
        ],
        0.25,
    );

    let mut bass = s.tape();
    for (bar, a) in s.order() {
        if a < 4 || alone(a) {
            continue;
        }
        let root = chord(roots(a))[0];
        let next = chord(roots(a + 1))[0];
        // Off the beat, with an octave jump and a step into the next root.
        let lines: &[(f32, f32, f32, f32)] = if a % 2 == 0 {
            &[
                (2., 2., 0., 1.),
                (6., 2., 0., 0.85),
                (9., 1., 12., 0.6),
                (10., 2., 0., 0.95),
                (13., 1., 7., 0.6),
                (14., 2., 0., 0.9),
            ]
        } else {
            &[
                (2., 2., 0., 1.),
                (5., 1., 0., 0.55),
                (6., 2., 12., 0.85),
                (10., 2., 0., 0.95),
                (12., 1., 7., 0.6),
                (14., 1., 99., 0.8),
                (15., 1., 98., 0.8),
            ]
        };
        for &(step, len, up, vel) in lines {
            let pitch = match up {
                99. => next + if next > root { -2. } else { 2. },
                98. => next + if next > root { -1. } else { 1. },
                _ => root + up,
            };
            let at = s.at(bar, step);
            let len = (s.at(bar, step + len) - at) as f32 * 0.9;
            let n = Note::new(at, len, pitch, vel);
            fm(&mut bass, n, &ORGAN_BASS, &mut s.r);
            sub(
                &mut bass,
                Note {
                    vel: vel * 0.6,
                    ..n
                },
                0.2,
            );
        }
    }
    drive(&mut bass, 1.9);
    s.filter(&mut bass, &[(4., 200.), (8., 6000.), (80., 6000.)], 0.3);

    let hook = Riff::new(
        "C5/1! r/1 C5/1 r/1 E5/1 r/1 G5/2! r/2 E5/1 r/1 D5/1 r/1 C5/1, r/1 |
         D5/2! r/2 B4/1 r/3 G4/1 r/1 A4/1 r/1 B4/2 r/2 |
         r/2 B4/1 r/1 D5/1 r/1 G5/2! r/2 D5/1 r/1 B4/1 r/1 D5/2 |
         E5/2! r/2 C5/1 r/1 A4/1 r/9",
    );
    let mut organ = s.tape();
    s.play(
        |a| on(a, &[(8, 16), (24, 32), (48, 56), (64, 72)]).then_some(&hook),
        |n, _, r| {
            fm(&mut organ, n, &ORGAN, r);
            fm(
                &mut organ,
                Note {
                    pitch: n.pitch - 12.,
                    vel: n.vel * 0.6,
                    ..n
                },
                &ORGAN,
                r,
            );
        },
    );
    drive(&mut organ, 2.2);
    s.filter(
        &mut organ,
        &[(8., 700.), (15., 5000.), (16., 9000.), (80., 9000.)],
        0.6,
    );

    let mut strings = s.tape();
    let high = Riff::new("C6/16 | B5/16 | D6/12 B5/4 | A5/8 C6/8");
    let rise = Riff::new("E6/16 | D6/16 | C6/8 E6/8 | F6/8 G6/8");
    s.play(
        |a| match a {
            32..40 | 56..64 => Some(&rise),
            44..56 => Some(&high),
            _ => None,
        },
        |n, _, r| {
            let bow = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 15.,
                cutoff: 2600.,
                sweep: 0.8,
                res: 0.2,
                filter: Env(0.3, 2., 0.8, 0.4),
                amp: Env(0.16, 1., 0.9, 0.5),
                wide: 1.8,
            };
            for (up, k) in [(0., 0.6), (-12., 0.8)] {
                let n = Note {
                    pitch: n.pitch + up,
                    vel: n.vel * k,
                    ..n
                };
                analog(&mut strings, n, &bow, 1., r);
            }
        },
    );
    chorus(&mut strings, 0.003, 0.6, 0.8);
    cut(&mut strings, 380., false);

    let space = Space {
        plate: 0.74,
        again: 0.4,
        echo: 3.,
        pump: 0.12,
        ..SPACE
    };
    let mut d = Desk::new(&s, space, &hits);
    d.add(
        "kick",
        &kick,
        Strip {
            level: -17.,
            room: 0.02,
            ..STRIP
        },
    );
    d.add(
        "clap",
        &claps,
        Strip {
            level: -21.,
            room: 0.25,
            plate: 0.18,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -26.5,
            duck: 0.15,
            room: 0.05,
            ..STRIP
        },
    );
    d.add(
        "ride",
        &ride,
        Strip {
            level: -33.,
            room: 0.1,
            ..STRIP
        },
    );
    d.add(
        "shaker",
        &perc,
        Strip {
            level: -33.,
            duck: 0.3,
            ..STRIP
        },
    );
    d.add(
        "conga",
        &skins,
        Strip {
            level: -28.,
            room: 0.3,
            ..STRIP
        },
    );
    d.add(
        "noise",
        &noise,
        Strip {
            level: -31.,
            plate: 0.4,
            ..STRIP
        },
    );
    d.add(
        "bass",
        &bass,
        Strip {
            level: -18.5,
            duck: 0.5,
            ..STRIP
        },
    );
    d.add(
        "piano",
        &grand,
        Strip {
            level: -19.5,
            duck: 0.3,
            room: 0.08,
            plate: 0.2,
            echo: 0.06,
            ..STRIP
        },
    );
    d.add(
        "organ",
        &organ,
        Strip {
            level: -22.5,
            duck: 0.25,
            plate: 0.15,
            echo: 0.2,
            pan: -0.1,
            ..STRIP
        },
    );
    d.add(
        "strings",
        &strings,
        Strip {
            level: -26.5,
            duck: 0.5,
            plate: 0.4,
            ..STRIP
        },
    );
    (s, d, -12.)
}
