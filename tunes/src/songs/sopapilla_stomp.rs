//! Sopapilla Stomp: a mariachi band walks into a techno club and nobody gives way.
use super::*;
use crate::synth::*;

/// Two trumpets that vibrate wide and fast, like a serenade under a balcony.
const TRUMPET: Fm = Fm {
    ops: [
        Op(1., 2.5, Env(0.018, 0.25, 0.72, 0.07)),
        Op(1., 1., Env(0.008, 0.3, 0.85, 0.08)),
        Op(1.002, 1.9, Env(0.026, 0.3, 0.65, 0.07)),
        Op(2., 0.5, Env(0.01, 0.25, 0.7, 0.08)),
    ],
    feedback: 0.85,
    wires: 1,
    vibrato: 0.32,
    wide: 0.6,
    touch: 0.6,
};
/// The rasp of the bell: it opens with the breath.
const BRASS: Analog = Analog {
    pulse: 0.,
    sub: 0.,
    detune: 4.,
    cutoff: 900.,
    sweep: 2.1,
    res: 0.6,
    filter: Env(0.03, 0.22, 0.7, 0.06),
    amp: Env(0.014, 0.3, 0.85, 0.07),
    wide: 0.5,
};

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 132.,
        swing: 0.,
        skip: 4,
        intro: 8,
        bars: 64,
        r: Rng::new(71),
    };
    // 4 strumming, 8 bass and calls, 16 tune, 32 acid, 40 solo without a beat, 48 tune and
    // acid, 56 second tune, 64 out.
    let (kick, hits) = kicks(
        &mut s,
        Kick {
            tune: 48.,
            punch: 3.2,
            click: 0.45,
            ..K909
        },
        |a| match a {
            40..46 => "",
            46 => "9...9...9...9...",
            47 => "9.9.9.9.99999...",
            a if a % 8 == 7 => "9...9...9...9.7.",
            _ => "9...9...9...9...",
        },
    );
    let mut claps = s.tape();
    s.beat(
        |a| match a {
            0..8 | 40..48 => "",
            // The audience claps along to the tune.
            56..64 => "....8..6..6.8...",
            _ => "....8.......8...",
        },
        |at, v, _, r| clap(&mut claps, at, 0.9, 0.06, v, r),
    );
    let top = hats(
        &mut s,
        [
            HAT,
            Metal {
                decay: 0.12,
                ..OPEN
            },
        ],
        |a| {
            if on(a, &[(16, 40), (48, 72)]) {
                "5.3.5.3.5.3.5.33"
            } else {
                ""
            }
        },
        |a| {
            if on(a, &[(8, 40), (48, 72)]) {
                "..8...8...8...8."
            } else {
                ""
            }
        },
    );
    // Castanets roll into every second bar.
    let mut clack = s.tape();
    s.beat(
        |a| match a {
            40..48 => ["7.....7.7.......", "7..7..7.77777777"][a % 2],
            _ => ["", "........6.6.6667"][a % 2],
        },
        |at, v, n, r| {
            let tune = 7. + (n % 2) as f32;
            hit(&mut clack, at, BLOCK, tune, v, 0.35, r);
        },
    );
    let mut shake = s.tape();
    let six = s.six();
    s.beat(
        |a| {
            if on(a, &[(40, 46)]) {
                ""
            } else {
                "6353635363536354"
            }
        },
        |at, v, _, r| shaker(&mut shake, at, six, v, -0.3, r),
    );
    let noise = arrivals(&mut s, &[8, 16, 32, 48, 56], &[16, 32, 48]);

    // The harmony of a ranchera: home, away, away, home. The solo walks down to A instead.
    let names = [
        "A3 D4 F#4 A4 D5",
        "A3 C#4 E4 G4 A4",
        "B3 D4 G4 B4 D5",
        "A3 D4 F4 A4 D5",
        "G3 C4 E4 G4 C5",
        "F3 Bb3 D4 F4 Bb4",
        "A3 C#4 E4 A4 C#5",
    ]
    .map(chord);
    let harmony = |a: usize| -> usize {
        match a {
            32..40 | 64..72 => 0,
            40..48 => [3, 4, 5, 6][a % 4],
            56..64 => [2, 0, 1, 0][a % 4],
            _ => [0, 0, 1, 1, 1, 1, 0, 0][a % 8],
        }
    };
    let mut vihuela = s.tape();
    s.comp(
        |a| {
            let line = match a {
                32..40 => ["......7.......7.", "......7...7..77."][a % 2],
                40..46 => "7-----5-6---5-5-",
                46..48 => "7.7.7.7.77777777",
                _ => ["..8...8...8...8.", "..8...8...8.6688"][a % 2],
            };
            Some((line, &names[harmony(a)][..]))
        },
        |n, _, _, r| {
            let n = Note {
                len: n.len.max(0.09),
                ..n
            };
            string(&mut vihuela, n, 0.85, 1.6, r);
        },
    );
    cut(&mut vihuela, 190., false);
    drive(&mut vihuela, 1.5);

    // A guitarrón plucks octaves. It jumps between root and fifth, with a skip before each.
    let ranchera = Riff::new(
        "D2/3! r/3 D2/2, A1/3! r/3 A1/2, | D2/3! r/3 D2/2, A1/2! B1/2 C#2/2 D2/2 |
         E2/3! r/3 E2/2, A1/3! r/3 A1/2, | E2/3! r/3 E2/2, A1/3! r/3 A1/2, |
         E2/3! r/3 E2/2, A1/3! r/3 A1/2, | E2/3! r/3 E2/2, A1/2! B1/2 C#2/2 E2/2 |
         D2/3! r/3 D2/2, A1/3! r/3 A1/2, | D2/3! r/3 A1/2, D2/3! r/5",
    );
    let second = Riff::new(
        "G1/3! r/3 G1/2, D2/3! r/3 D2/2, | D2/3! r/3 D2/2, A1/3! r/3 A1/2, |
         E2/3! r/3 E2/2, A1/3! r/3 A1/2, | D2/3! r/3 D2/2, A1/2! F#1/2 A1/2 D2/2",
    );
    let descent = Riff::new("D2/12! A1/4 | C2/12! G1/4 | Bb1/12! F1/4 | A1/8! C#2/4 E2/4");
    let club = Riff::new("r/2 D2/2! r/2 D2/2! r/2 D2/2! r/1 C2/1, ~D2/2!");
    let mut bass = s.tape();
    s.play(
        |a| match a {
            0..8 => None,
            32..40 | 64..72 => Some(&club),
            40..48 => Some(&descent),
            56..64 => Some(&second),
            _ => Some(&ranchera),
        },
        |n, _, r| {
            sub(&mut bass, n, 0.8);
            for (up, vel) in [(0., 0.9), (12., 0.6)] {
                let n = Note {
                    pitch: n.pitch + up,
                    vel: n.vel * vel,
                    from: None,
                    ..n
                };
                string(&mut bass, n, 0.4, 2.2, r);
            }
        },
    );
    drive(&mut bass, 1.8);

    // The little silver box. It learned the chords, more or less.
    let acid_home = Riff::new(
        "D2/1! D2/1, D3/1 D2/1, ~F2/1 D2/1, r/1 D3/1! C3/1 ~D3/1 D2/1, A2/1 ~C3/1! D2/1, F2/1 ~E2/1",
    );
    let acid_away = Riff::new(
        "A1/1! A1/1, A2/1 A1/1, ~C#2/1 A1/1, r/1 G2/1! E2/1 ~G2/1 A1/1, E2/1 ~G2/1! A1/1, C#2/1 ~E2/1",
    );
    let mut acid = s.tape();
    let knob = [
        (28., 0.35),
        (32., 0.6),
        (39., 3.4),
        (40., 0.5),
        (47.9, 2.6),
        (48., 1.2),
        (56., 1.8),
        (64., 3.6),
        (71., 0.5),
        (72., 0.4),
    ];
    let place = |a: usize, at: f64| {
        let start = (at / (six as f64 * 16.)) as usize;
        a as f32 + (at / (six as f64 * 16.) - start as f64) as f32
    };
    s.play(
        |a| match a {
            28..40 | 46..56 | 64..72 if harmony(a) != 1 => Some(&acid_home),
            28..32 | 46..56 => Some(&acid_away),
            _ => None,
        },
        |n, a, r| {
            let v = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 0.,
                cutoff: 330.,
                sweep: 2.4,
                res: 3.3,
                filter: Env(0.001, 0.13, 0.05, 0.05),
                amp: Env(0.002, 0.3, 0.6, 0.03),
                wide: 0.,
            };
            let n = Note {
                pitch: n.pitch + 12.,
                ..n
            };
            analog(&mut acid, n, &v, curve(&knob, place(a, n.at)), r);
        },
    );
    drive(&mut acid, 2.6);

    let tune = [
        "F#5/3! F#5/1 r/1 F#5/1 E5/1 F#5/1 A5/4! F#5/2 D5/2 | F#5/3! E5/1 D5/2 B4/2 A4/6! r/2 |
         E5/3! E5/1 r/1 E5/1 D5/1 E5/1 G5/4! E5/2 C#5/2 | E5/3! D5/1 C#5/2 B4/2 A4/6! r/2 |
         A4/2 C#5/2 E5/2! G5/2 r/2 G5/2! F#5/2 E5/2 | G5/3! F#5/1 E5/2 C#5/2 E5/6! r/2 |
         F#5/2! A5/2! r/1 A5/1 G5/1 F#5/1 E5/2 F#5/2 G5/2 E5/2 |
         D5/2! r/2 A4/1 A4/1 A4/2! D5/6! r/2",
        "D5/3! D5/1 r/1 D5/1 C#5/1 D5/1 F#5/4! D5/2 A4/2 | D5/3! C#5/1 A4/2 G4/2 F#4/6! r/2 |
         C#5/3! C#5/1 r/1 C#5/1 B4/1 C#5/1 E5/4! C#5/2 A4/2 | C#5/3! B4/1 A4/2 G4/2 E4/6! r/2 |
         E4/2 A4/2 C#5/2! E5/2 r/2 E5/2! D5/2 C#5/2 | E5/3! D5/1 C#5/2 A4/2 C#5/6! r/2 |
         D5/2! F#5/2! r/1 F#5/1 E5/1 D5/1 C#5/2 D5/2 E5/2 C#5/2 |
         A4/2! r/2 F#4/1 F#4/1 F#4/2! A4/6! r/2",
    ]
    .map(Riff::new);
    let answer = [
        "B4/2 D5/2 G5/4! F#5/2 G5/2 B5/4! | A5/3! F#5/1 r/4 D5/2 F#5/2 A5/4! |
         G5/2! G5/2 F#5/2 E5/2 C#5/2 E5/2 G5/4! | F#5/6! r/2 A4/2 D5/2 F#5/4! |
         G5/3! G5/1 B5/4! A5/2 G5/2 D5/4 | F#5/3! F#5/1 A5/4! G5/2 F#5/2 D5/4 |
         E5/1! E5/1 r/1 E5/1 G5/2! E5/2 C#5/1 C#5/1 r/1 C#5/1 E5/2! G5/2 |
         D5/2! A4/2 D5/2! F#5/2 D5/6! r/2",
        "G4/2 B4/2 D5/4! D5/2 D5/2 G5/4! | F#5/3! D5/1 r/4 A4/2 D5/2 F#5/4! |
         E5/2! E5/2 D5/2 C#5/2 A4/2 C#5/2 E5/4! | D5/6! r/2 F#4/2 A4/2 D5/4! |
         D5/3! D5/1 G5/4! F#5/2 D5/2 B4/4 | D5/3! D5/1 F#5/4! E5/2 D5/2 A4/4 |
         C#5/1! C#5/1 r/1 C#5/1 E5/2! C#5/2 A4/1 A4/1 r/1 A4/1 C#5/2! E5/2 |
         A4/2! F#4/2 A4/2! D5/2 F#4/6! r/2",
    ]
    .map(Riff::new);
    let call = [
        "r/16 | r/8 A4/1! A4/1 A4/2! D5/4! | r/16 | r/8 E5/1! E5/1 C#5/2! A4/4!",
        "r/16 | r/8 F#4/1! F#4/1 F#4/2! A4/4! | r/16 | r/8 C#5/1! C#5/1 A4/2! E4/4!",
    ]
    .map(Riff::new);
    let solo = Riff::new(
        "r/2 A4/2 D5/8! E5/2 F5/2 | E5/6! D5/1 C5/1 G4/8 |
         r/2 F5/2 D5/2 Bb4/2 F5/6! E5/1 D5/1 | C#5/8! E5/4 ~A5/4! |
         A5/6! G5/1 F5/1 D5/8 | G5/6! F5/1 E5/1 C5/8 |
         F5/2 D5/2 Bb4/2 D5/2 F5/2 D5/2 G5/2 F5/2 | E5/2 C#5/2 E5/2 G5/2 A5/8!",
    );
    let trumpets = [0, 1].map(|who: usize| {
        let mut b = s.tape();
        s.play(
            |a| match a {
                8..16 => Some(&call[who]),
                16..32 | 48..56 => Some(&tune[who]),
                40..48 if who == 0 => Some(&solo),
                56..64 => Some(&answer[who]),
                _ => None,
            },
            |n, _, r| {
                // Long notes start a little flat, as lips do.
                let n = Note {
                    from: n.from.or((n.len > 0.4).then_some(n.pitch - 0.7)),
                    ..n
                };
                fm(&mut b, n, &TRUMPET, r);
                // A second player on the same part, a hair behind and off, with more brass.
                let late = Note {
                    at: n.at + 0.011,
                    pitch: n.pitch + 0.06,
                    ..n
                };
                analog(&mut b, late, &BRASS, 1., r);
            },
        );
        drive(&mut b, 1.5);
        eq(&mut b, Eq::Bell(1300., 3.5, 0.8));
        eq(&mut b, Eq::Bell(2700., 2.5, 1.2));
        cut(&mut b, 240., false);
        b
    });
    let [first, other] = trumpets;

    // The violins saw away in sixteenths, or hold their breath under the solo.
    let high = [
        "F#5 A5", "E5 G5", "G5 B5", "F5 A5", "E5 G5", "D5 F5", "E5 A5",
    ]
    .map(chord);
    let mut violins = s.tape();
    s.comp(
        |a| {
            let line = match a {
                24..32 | 48..56 => ["8.55855585558555", "8-------7---7---"][a % 2],
                40..46 => "6---------------",
                46..48 => "5556667777888899",
                56..64 => "7-------7-------",
                _ => return None,
            };
            Some((line, &high[harmony(a)][..]))
        },
        |n, _, _, r| {
            let v = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 9.,
                cutoff: 1900.,
                sweep: 0.9,
                res: 0.4,
                filter: Env(0.05, 0.4, 0.7, 0.1),
                amp: Env(0.03, 0.3, 0.85, 0.1),
                wide: 1.4,
            };
            analog(&mut violins, n, &v, 1., r);
        },
    );
    chorus(&mut violins, 0.0018, 5.3, 0.45);
    cut(&mut violins, 320., false);

    let space = Space {
        plate: 0.74,
        damp: 5200.,
        echo: 3.,
        again: 0.4,
        echo_high: 3000.,
        pump: 0.13,
    };
    let mut d = Desk::new(&s, space, &hits);
    let mut add = |name: &str, b: &Stereo, level: f32, pan: f32, duck: f32, sends: [f32; 3]| {
        let [room, plate, echo] = sends;
        let strip = Strip {
            level,
            pan,
            duck,
            room,
            plate,
            echo,
        };
        d.add(name, b, strip);
    };
    add("kick", &kick, -17., 0., 0., [0.02, 0., 0.]);
    add("clap", &claps, -23., 0., 0., [0.35, 0.05, 0.]);
    add("hats", &top, -29., 0., 0.15, [0.05, 0., 0.]);
    add("castanets", &clack, -28., 0., 0., [0.35, 0.1, 0.]);
    add("shaker", &shake, -31., 0., 0.3, [0.08, 0., 0.]);
    add("noise", &noise, -33., 0., 0., [0., 0.4, 0.]);
    add("bass", &bass, -18., 0., 0.5, [0.03, 0., 0.]);
    add("vihuela", &vihuela, -20.5, 0.25, 0.15, [0.2, 0.06, 0.]);
    add("acid", &acid, -24., -0.1, 0.35, [0.05, 0.05, 0.15]);
    add("trumpet", &first, -16.5, -0.2, 0.1, [0.15, 0.28, 0.1]);
    add("second", &other, -18.5, 0.3, 0.1, [0.15, 0.28, 0.1]);
    add("violins", &violins, -23.5, 0.1, 0.3, [0.1, 0.35, 0.]);
    (s, d, -12.)
}
