//! Night Shift: deep house for driving home at four in the morning.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 121.,
        swing: 0.24,
        skip: 4,
        intro: 8,
        bars: 72,
        r: Rng::new(23),
    };
    // 8 groove, 16 bass and keys, 32 strings and the vibes, 40 quiet, 48 full, 64 stripped.
    let quiet = |a| on(a, &[(40, 47)]);
    let deep = Kick {
        tune: 47.,
        punch: 2.6,
        decay: 0.27,
        click: 0.28,
        drive: 1.5,
    };
    let (kick, hits) = kicks(&mut s, deep, |a| match a {
        a if quiet(a) => "",
        47 => "........9...9.7.",
        a if a % 8 == 7 => "9...9...9...9..5",
        _ => "9...9...9...9...",
    });
    let mut claps = s.tape();
    s.beat(
        |a| match a {
            0..4 | 40..48 => "",
            a if a % 8 == 7 => "....8..2....8.3.",
            _ => "....8.......8...",
        },
        |at, v, _, r| {
            clap(&mut claps, at, 0.85, 0.06, v, r);
            hit(&mut claps, at, RIM, 0., v * 0.3, 0.1, r);
        },
    );
    let mut wood = s.tape();
    s.beat(
        |a| match a {
            8..40 | 48..80 if a % 4 == 3 => ".5.....6..4..6.4",
            8..40 | 48..80 => ".5.....6..4..6..",
            _ => "",
        },
        |at, v, _, r| hit(&mut wood, at, RIM, 3., v, -0.35, r),
    );
    let mut skins = s.tape();
    s.beat(
        |a| match a {
            24..40 | 56..80 => ["...6...4..5..4..", "...6..54..6...5."][a % 2],
            40..46 => "...4......4.....",
            _ => "",
        },
        |at, v, step, r| {
            let low = matches!(step, 10 | 11 | 14);
            let tune = if low { -5. } else { 0. };
            hit(&mut skins, at, CONGA, tune, v, 0.4, r);
        },
    );
    let top = hats(
        &mut s,
        [
            Metal {
                tone: 0.9,
                low_cut: 6200.,
                decay: 0.017,
                ..HAT
            },
            Metal {
                decay: 0.12,
                ..OPEN
            },
        ],
        |a| match a {
            0..40 | 48..80 => ["3.24.32432.4.324", "3.24.3243224.334"][a % 2],
            _ => "",
        },
        |a| match a {
            4..40 | 48..80 => "..7...7...7...7.",
            44..48 => "..3...3...4...5.",
            _ => "",
        },
    );
    let mut shake = s.tape();
    let six = s.six();
    s.beat(
        |a| {
            if on(a, &[(16, 40), (48, 72)]) {
                "5364536453645364"
            } else {
                ""
            }
        },
        |at, v, _, r| shaker(&mut shake, at, six * 0.9, v, -0.2, r),
    );
    let mut ride = s.tape();
    s.beat(
        |a| {
            if on(a, &[(32, 40), (48, 64)]) {
                "5.3.6.3.5.3.6.34"
            } else {
                ""
            }
        },
        |at, v, _, r| metal(&mut ride, at, RIDE, v, 2., r),
    );
    let noise = arrivals(&mut s, &[16, 32, 48, 64], &[16, 48]);

    // Eight bars that never quite come home until the last chord pulls them back.
    let keys = [
        chord("Bb3 D4 Eb4 G4"),
        chord("Bb3 D4 Eb4 G4"),
        chord("Ab3 C4 Eb4 G4"),
        chord("Ab3 C4 D4 G4"),
        chord("G3 Bb3 D4 F4"),
        chord("G3 Bb3 C4 Eb4"),
        chord("F3 Ab3 C4 Eb4"),
        chord("F3 B3 Eb4 Ab4"),
    ];
    let walk = Riff::new(
        "C2/3! r/3 C2/1, r/1 G1/2 r/1 Bb1/1 r/2 C2/2 |
         r/2 C2/2 r/3 Eb2/1 r/2 C2/2 r/1 G1/1 E1/2, |
         F1/3! r/3 F1/1, r/1 C2/2 r/1 Eb2/1 r/2 F1/2 |
         Bb1/3! r/3 Bb1/1, r/1 F1/2 r/1 Ab1/1 r/2 D2/2 |
         Eb2/3! r/3 Eb2/1, r/1 Bb1/2 r/1 D2/1 r/2 Eb2/2 |
         Ab1/3! r/3 Ab1/1, r/1 Eb2/2 r/1 C2/1 r/2 Ab1/2 |
         D2/3! r/3 D2/1, r/1 Ab1/2 r/1 C2/1 r/2 D2/2 |
         G1/3! r/3 G1/1, r/1 F1/2 r/1 G1/1 r/1 B1/1 r/1 G1/1",
    );
    let mut bass = s.tape();
    s.play(
        |a| on(a, &[(8, 40), (48, 80)]).then_some(&walk),
        |n, _, r| {
            fm(&mut bass, n, &ORGAN_BASS, r);
            sub(
                &mut bass,
                Note {
                    vel: n.vel * 0.5,
                    ..n
                },
                0.2,
            );
        },
    );
    drive(&mut bass, 1.5);

    let mut epiano = s.tape();
    let lines = [
        "7--.....5.4-....",
        "....5--...6--.4.",
        "7--....45.......",
        "..6--.....5-..4-",
    ];
    s.comp(
        |a| {
            let c = &keys[a % 8][..];
            match a {
                0..8 => None,
                40..48 => Some((["7------------...", "....4-....5-----"][a % 2], c)),
                64..80 if a % 4 > 1 => Some(("7---............", c)),
                _ => Some((lines[a % 4], c)),
            }
        },
        |n, _, _, r| {
            // Long enough to ring into the next chord, but not over it.
            rhodes(
                &mut epiano,
                Note {
                    len: n.len + 0.1,
                    vel: n.vel * 0.85,
                    ..n
                },
                r,
            )
        },
    );
    drive(&mut epiano, 1.7);
    chorus(&mut epiano, 0.0013, 0.6, 0.35);
    s.filter(
        &mut epiano,
        &[
            (8., 500.),
            (16., 3200.),
            (40., 4200.),
            (41., 2400.),
            (48., 7000.),
            (64., 5000.),
            (80., 600.),
        ],
        0.3,
    );
    // The first bars only hint at the chords, through the wall of the club.
    let mut ghost = s.tape();
    s.comp(
        |a| on(a, &[(0, 16), (72, 80)]).then(|| (lines[a % 4], &keys[a % 8][..])),
        |n, _, _, r| rhodes(&mut ghost, n, r),
    );
    s.filter(
        &mut ghost,
        &[
            (0., 260.),
            (8., 700.),
            (15., 420.),
            (72., 300.),
            (80., 700.),
        ],
        1.2,
    );

    let mut strings = s.tape();
    let sing = Riff::new(
        "D5/16 | r/8 Eb5/8 | C5/16 | r/8 D5/8 | Bb4/16 | r/8 C5/8 | Ab4/12 C5/4 | B4/8 Eb5/8",
    );
    s.play(
        |a| on(a, &[(32, 48), (56, 64)]).then_some(&sing),
        |n, _, r| {
            let bow = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 13.,
                cutoff: 1700.,
                sweep: 0.8,
                res: 0.2,
                filter: Env(0.5, 2., 0.8, 0.5),
                amp: Env(0.28, 1., 0.9, 0.6),
                wide: 1.8,
            };
            for (up, k) in [(0., 0.8), (12., 0.5), (-12., 0.5)] {
                let n = Note {
                    pitch: n.pitch + up,
                    vel: n.vel * k,
                    ..n
                };
                analog(&mut strings, n, &bow, 1., r);
            }
        },
    );
    chorus(&mut strings, 0.0028, 0.55, 0.8);
    cut(&mut strings, 300., false);

    // Vibes: short thoughts with long breaths between them.
    let tune = Riff::new(
        "r/3 G5/1 r/1 Eb5/1 r/1 D5/3! r/6 | r/10 C5/1, D5/1 r/1 Eb5/3 |
         r/3 G5/1 r/1 Ab5/1 r/1 G5/3! r/6 | r/6 F5/1 r/1 D5/2 r/6 |
         r/3 F5/1 r/1 D5/1 r/1 Bb4/3! r/6 | r/10 Bb4/1, C5/1 r/1 Eb5/3 |
         r/3 C5/1 r/1 Eb5/1 r/1 Ab5/3! r/1 G5/1 r/1 F5/3 | r/2 Eb5/2 r/2 B4/4 r/6",
    );
    let mut vibes = s.tape();
    s.play(
        |a| on(a, &[(24, 32), (40, 56)]).then_some(&tune),
        |n, _, r| {
            fm(
                &mut vibes,
                Note {
                    len: n.len + 0.15,
                    ..n
                },
                &FM_BELL,
                r,
            );
            rhodes(
                &mut vibes,
                Note {
                    len: n.len + 0.1,
                    vel: n.vel * 0.7,
                    ..n
                },
                r,
            );
        },
    );

    let space = Space {
        plate: 0.78,
        damp: 4200.,
        again: 0.5,
        echo_high: 2400.,
        pump: 0.12,
        ..SPACE
    };
    let mut d = Desk::new(&s, space, &hits);
    d.add(
        "kick",
        &kick,
        Strip {
            level: -17.5,
            room: 0.02,
            ..STRIP
        },
    );
    d.add(
        "clap",
        &claps,
        Strip {
            level: -22.5,
            room: 0.25,
            plate: 0.2,
            ..STRIP
        },
    );
    d.add(
        "rim",
        &wood,
        Strip {
            level: -30.,
            room: 0.2,
            echo: 0.25,
            ..STRIP
        },
    );
    d.add(
        "conga",
        &skins,
        Strip {
            level: -27.,
            room: 0.3,
            plate: 0.1,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -28.,
            duck: 0.2,
            room: 0.06,
            ..STRIP
        },
    );
    d.add(
        "shaker",
        &shake,
        Strip {
            level: -33.,
            duck: 0.3,
            ..STRIP
        },
    );
    d.add(
        "ride",
        &ride,
        Strip {
            level: -33.,
            duck: 0.3,
            room: 0.1,
            ..STRIP
        },
    );
    d.add(
        "noise",
        &noise,
        Strip {
            level: -34.,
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
        "keys",
        &epiano,
        Strip {
            level: -20.,
            duck: 0.35,
            room: 0.1,
            plate: 0.22,
            echo: 0.12,
            ..STRIP
        },
    );
    d.add(
        "ghost",
        &ghost,
        Strip {
            level: -25.,
            duck: 0.4,
            plate: 0.4,
            echo: 0.3,
            ..STRIP
        },
    );
    d.add(
        "strings",
        &strings,
        Strip {
            level: -26.,
            duck: 0.45,
            plate: 0.45,
            ..STRIP
        },
    );
    d.add(
        "vibes",
        &vibes,
        Strip {
            level: -24.5,
            plate: 0.35,
            echo: 0.4,
            pan: 0.12,
            ..STRIP
        },
    );
    (s, d, -12.5)
}
