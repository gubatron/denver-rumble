//! Voltage Run: a street brawl at midnight. Chip bass, a chopped break and brass stabs.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 126.,
        swing: 0.14,
        skip: 4,
        intro: 8,
        bars: 72,
        r: Rng::new(11),
    };
    // 8 groove, 16 stabs, 24 hook, 32 second part, 40 rest, 48 all in, 56 drums, 64 both leads.
    let break_down = |a| on(a, &[(40, 48)]);
    let (kick, hits) = kicks(&mut s, K909, |a| match a {
        0..4 => "",
        a if break_down(a) => ["9.........7.....", ""][usize::from(a > 45)],
        a if a % 8 == 7 => "9...9...9..6....",
        a if a % 4 == 3 => "9...9...9...9.5.",
        _ => "9...9...9...9...",
    });
    // The break has its own kick and snare, played by hand and then sampled.
    let mut chop = s.tape();
    let soft = Kick {
        tune: 66.,
        punch: 2.2,
        decay: 0.13,
        click: 0.8,
        drive: 1.6,
    };
    s.beat(
        |a| match a % 4 {
            _ if break_down(a) && a > 41 => "",
            0 | 2 => "8..5......8..5..",
            1 => "8.....5...8..5..",
            _ => "8..5......7.8..4",
        },
        |at, v, _, r| crate::drums::kick(&mut chop, at, soft, v * 0.8, r),
    );
    s.beat(
        |a| match a % 8 {
            _ if on(a, &[(46, 47)]) => "4.4.4.4.5.5.5.5.",
            _ if on(a, &[(47, 48)]) => "5555666677778899",
            _ if break_down(a) && a > 41 => "",
            7 => "....9..3.3..9.67",
            3 => "....9..3.4..9..5",
            1 | 5 => "....9..2.3..9...",
            _ => "....9..3.3.29..3",
        },
        |at, v, _, r| snare(&mut chop, at, WOOD, v, r),
    );
    s.beat(
        |a| {
            if on(a, &[(42, 48)]) {
                ""
            } else {
                "6.4.6.3.6.4.6.4."
            }
        },
        |at, v, _, r| metal(&mut chop, at, Metal { tone: 0.8, ..HAT }, v * 0.6, 1., r),
    );
    crush(&mut chop, 26_000., 11.);
    cut(&mut chop, 95., false);
    drive(&mut chop, 2.2);
    s.filter(
        &mut chop,
        &[
            (0., 500.),
            (7., 9000.),
            (8., 14000.),
            (72., 14000.),
            (79., 5000.),
            (80., 14000.),
        ],
        0.4,
    );

    let mut claps = s.tape();
    s.beat(
        |a| {
            if on(a, &[(16, 40), (48, 80)]) {
                "....8.......8..."
            } else {
                ""
            }
        },
        |at, v, _, r| clap(&mut claps, at, 1., 0.075, v, r),
    );
    let top = hats(
        &mut s,
        [Metal { tone: 1.12, ..HAT }, Metal { tone: 1.12, ..OPEN }],
        |a| match a {
            4..40 | 48..80 if a % 2 == 1 => "5236523652365264",
            4..40 | 48..80 => "5236523652365236",
            _ => "",
        },
        |a| match a {
            16..40 | 48..80 => "..8...8...8...8.",
            _ => "",
        },
    );
    let mut toms = s.tape();
    s.beat(
        |a| match a {
            56..64 if a % 2 == 0 => "...7..6...7..5..",
            56..64 => "...7..6..7.6.5.7",
            _ if a % 16 == 15 => "..........7.7.86",
            _ => "",
        },
        |at, v, step, r| {
            let tune = [7., 7., 5., 5., 3., 0., 0., -4.][step / 2];
            hit(&mut toms, at, TOM, tune, v, step as f32 / 12. - 0.6, r);
        },
    );
    let noise = arrivals(&mut s, &[8, 16, 24, 32, 48, 64], &[8, 24, 48, 64]);

    // The riff leans on the flat seventh and a passing note back to the root.
    let riff = Riff::new(
        "G1/2! r/1 G1/1, r/2 Bb1/2 r/1 G1/1 r/1 F1/2 r/1 F#1/2 |
         G1/2! r/1 G1/1, r/2 D2/2! r/1 C2/2 r/1 Bb1/1 r/1 F1/1 F#1/1 |
         Eb1/2! r/1 Eb1/1, r/2 G1/2 r/1 Eb1/1 r/1 Bb1/2 r/1 D2/2 |
         F1/2! r/1 F1/1, r/2 A1/2 r/1 C2/2! ~D2/2 r/1 F1/1 F#1/1",
    );
    let second = Riff::new(
        "C2/2! r/1 C2/1, r/2 Eb2/2 r/1 C2/1 r/1 Bb1/2 r/1 B1/2 |
         C2/2! r/1 C2/1, r/1 G1/1, Eb2/2 r/1 D2/2 r/1 C2/1 r/1 Bb1/2 |
         Ab1/2! r/1 Ab1/1, r/2 C2/2 r/1 Ab1/1 r/1 Eb2/2 r/1 C2/2 |
         D2/2! r/1 D2/1, r/2 C2/2 r/1 A1/2 r/1 F#1/2 r/1 F#1/1",
    );
    let in_second = |a| on(a, &[(32, 40), (72, 80)]);
    let mut bass = s.tape();
    s.play(
        |a| match a {
            0..4 | 40..46 => None,
            46..48 => None,
            a if in_second(a) => Some(&second),
            _ => Some(&riff),
        },
        |n, a, r| {
            let voice = if on(a, &[(24, 40), (48, 56), (64, 80)]) {
                &FM_SLAP
            } else {
                &FM_BASS
            };
            fm(&mut bass, n, voice, r);
            // A plain octave below holds the floor.
            sub(
                &mut bass,
                Note {
                    vel: n.vel * 0.55,
                    ..n
                },
                0.3,
            );
        },
    );
    drive(&mut bass, 1.8);
    s.filter(
        &mut bass,
        &[(4., 260.), (7.9, 1500.), (8., 7000.), (80., 7000.)],
        0.3,
    );

    let first = [
        chord("F3 Bb3 D4 A4"),
        chord("F3 Bb3 D4 A4"),
        chord("G3 Bb3 D4 F4"),
        chord("G3 A3 C4 D4"),
    ];
    let other = [
        chord("Eb3 G3 Bb3 D4"),
        chord("Eb3 G3 Bb3 D4"),
        chord("Eb3 G3 C4 D4"),
        chord("F#3 C4 F4 A4"),
    ];
    let changes = |a: usize| {
        if in_second(a) {
            &other[a % 4]
        } else {
            &first[a % 4]
        }
    };
    let mut stabs = s.tape();
    s.comp(
        |a| {
            let line = match a {
                16..24 | 56..64 => ["......7-........", "......7-..5....."][a % 2],
                24..40 | 48..56 | 64..80 => ["7-....8--.......", "......7-..5-..6-"][a % 2],
                _ => return None,
            };
            Some((line, changes(a)))
        },
        |n, _, _, r| {
            fm(&mut stabs, n, &FM_BRASS, r);
            let saw = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 9.,
                cutoff: 900.,
                sweep: 2.2,
                res: 0.7,
                filter: Env(0.001, 0.16, 0.1, 0.1),
                amp: Env(0.002, 0.3, 0.5, 0.09),
                wide: 1.,
            };
            analog(
                &mut stabs,
                Note {
                    vel: n.vel * 0.7,
                    ..n
                },
                &saw,
                1.,
                r,
            );
        },
    );
    crush(&mut stabs, 32_000., 12.);

    let mut pads = s.tape();
    s.comp(
        |a| {
            (on(a, &[(40, 48), (64, 80)]) && a % 2 == 0 || on(a, &[(43, 44), (47, 48)]))
                .then(|| ("6---------------", &changes(a)[..]))
        },
        |n, _, i, r| {
            let slow = Analog {
                pulse: 0.3,
                sub: 0.,
                detune: 14.,
                cutoff: 700.,
                sweep: 1.3,
                res: 0.3,
                filter: Env(0.9, 2., 0.7, 0.5),
                amp: Env(0.35, 2., 0.9, 0.7),
                wide: 1.6,
            };
            let long = Note {
                len: n.len * 1.9,
                ..n
            };
            let up = Note {
                pitch: n.pitch + 12.,
                ..long
            };
            analog(&mut pads, if i < 2 { up } else { long }, &slow, 1., r);
        },
    );
    chorus(&mut pads, 0.0022, 0.45, 0.6);

    let hook = Riff::new(
        "r/2 D5/2 F5/1 r/1 G5/3! r/1 F5/1 D5/1 r/1 C5/1 r/2 |
         D5/3 r/1 Bb4/2 r/10 |
         r/2 D5/2 F5/1 r/1 G5/3! r/1 Bb5/1 A5/1 r/1 F5/1 r/2 |
         G5/4 r/2 F5/1 D5/1 C5/2 ~D5/4! r/2",
    );
    let reply = Riff::new(
        "Eb5/2 r/1 D5/1 r/2 C5/2 r/1 D5/1 r/2 Eb5/2! r/2 |
         G5/6! r/2 F5/2 Eb5/2 D5/2 r/2 |
         C5/2 r/1 Eb5/1 r/2 G5/2! r/1 F5/1 r/2 Eb5/2 r/2 |
         F#5/3 r/1 A5/2 r/2 C6/2! Bb5/1 A5/1 F#5/2 r/2",
    );
    let mut lead = s.tape();
    s.play(
        |a| match a {
            24..32 | 48..56 | 64..72 => Some(&hook),
            32..40 | 72..80 => Some(&reply),
            _ => None,
        },
        |n, _, r| fm(&mut lead, n, &FM_LEAD, r),
    );
    // Bells answer in the gaps the lead leaves.
    let answer = Riff::new(
        "r/16 | r/8 D6/1 r/1 F6/1 r/1 A5/2 r/2 | r/16 | r/12 C6/1, D6/1, F6/2 |
         r/16 | r/8 A5/1 r/1 D6/1 r/1 F6/2 r/2 | r/16 | r/10 G6/2 F6/1, D6/1, C6/2",
    );
    let mut bells = s.tape();
    s.play(
        |a| match a {
            16..32 | 48..56 | 64..72 => Some(&answer),
            40..46 => Some(&answer),
            _ => None,
        },
        |n, _, r| fm(&mut bells, n, &FM_BELL, r),
    );

    let mut d = Desk::new(&s, SPACE, &hits);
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
        "break",
        &chop,
        Strip {
            level: -19.,
            duck: 0.3,
            room: 0.12,
            ..STRIP
        },
    );
    d.add(
        "clap",
        &claps,
        Strip {
            level: -22.,
            room: 0.3,
            plate: 0.12,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -28.,
            duck: 0.15,
            room: 0.05,
            ..STRIP
        },
    );
    d.add(
        "toms",
        &toms,
        Strip {
            level: -23.,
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
            duck: 0.55,
            ..STRIP
        },
    );
    d.add(
        "stabs",
        &stabs,
        Strip {
            level: -22.,
            duck: 0.3,
            room: 0.2,
            plate: 0.2,
            echo: 0.15,
            ..STRIP
        },
    );
    d.add(
        "pads",
        &pads,
        Strip {
            level: -25.,
            duck: 0.6,
            plate: 0.4,
            ..STRIP
        },
    );
    d.add(
        "lead",
        &lead,
        Strip {
            level: -23.,
            duck: 0.15,
            plate: 0.25,
            echo: 0.3,
            pan: 0.05,
            ..STRIP
        },
    );
    d.add(
        "bells",
        &bells,
        Strip {
            level: -28.,
            plate: 0.5,
            echo: 0.5,
            pan: -0.25,
            ..STRIP
        },
    );
    (s, d, -12.)
}
