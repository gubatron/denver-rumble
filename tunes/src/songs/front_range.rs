//! Front Range: a four-bar disco loop, a filter and the patience to open it slowly.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 124.,
        swing: 0.16,
        skip: 4,
        intro: 8,
        bars: 72,
        r: Rng::new(97),
    };
    // 8 opens, 24 organ, 40 under water, 48 wide open, 64 drums and bass, 72 closes.
    let under = |a| on(a, &[(40, 48)]);
    let (kick, hits) = kicks(
        &mut s,
        Kick {
            decay: 0.25,
            drive: 2.1,
            ..K909
        },
        |a| match a {
            a if under(a) && a > 43 => "",
            a if a % 8 == 7 => "9...9...9...9.65",
            _ => "9...9...9...9...",
        },
    );
    let mut claps = s.tape();
    s.beat(
        |a| match a {
            0..8 | 40..46 => "",
            46 => "4.4.4.4.5.5.5.5.",
            47 => "5555666677779...",
            a if a % 4 == 3 => "....8..3....8..4",
            _ => "....8.......8...",
        },
        |at, v, _, r| {
            clap(&mut claps, at, 1., 0.06, v, r);
            snare(&mut claps, at, WOOD, v * 0.4, r);
        },
    );
    let top = hats(
        &mut s,
        [
            Metal {
                tone: 0.82,
                noise: 0.9,
                low_cut: 6000.,
                ..HAT
            },
            Metal {
                tone: 0.82,
                noise: 0.9,
                decay: 0.17,
                low_cut: 5600.,
                ..OPEN
            },
        ],
        |a| match a {
            a if under(a) => "",
            _ => ["6.45634563456345", "6.45634563456364"][a % 2],
        },
        |a| match a {
            8..40 | 48..80 => "..8...8...8...8.",
            _ => "",
        },
    );
    let mut perc = s.tape();
    s.beat(
        |a| match a {
            16..40 | 48..80 => ["..6..5.6..6..5..", "..6..5.6..6.5.6."][a % 2],
            _ => "",
        },
        |at, v, step, r| {
            let tune = if step % 5 == 0 { 5. } else { 0. };
            hit(&mut perc, at, CONGA, tune + 1., v, 0.4, r);
        },
    );
    let mut cow = s.tape();
    s.beat(
        |a| {
            if on(a, &[(48, 72)]) {
                ["6..5..6...5.6...", "6..5..6..5..6.4."][a % 2]
            } else {
                ""
            }
        },
        |at, v, _, r| hit(&mut cow, at, BELL, 3., v, -0.45, r),
    );
    let mut tamb = s.tape();
    let six = s.six();
    s.beat(
        |a| if under(a) { "" } else { "5264526452645264" },
        |at, v, _, r| shaker(&mut tamb, at, six * 0.7, v, -0.3, r),
    );
    let noise = arrivals(&mut s, &[8, 24, 48, 64], &[24, 48]);

    // The loop: guitar, electric piano, strings and brass, then all of it through one filter.
    let changes = [
        chord("G3 B3 C4 E4"),
        chord("F#3 A3 C4 E4"),
        chord("F#3 A3 B3 D4"),
        chord("G3 B3 D4 F#4"),
    ];
    let mut disc = s.tape();
    let mut guitar = s.tape();
    s.comp(
        |a| {
            Some((
                ["7.57..6.5.7..65.", "7.57..6.5.76.5.6"][a % 2],
                &changes[a % 4],
            ))
        },
        |n, _, i, r| {
            // Down and up strokes over damped strings.
            let n = Note {
                at: n.at + i as f64 * 0.003,
                len: 0.045,
                pitch: n.pitch + 12.,
                ..n
            };
            string(&mut guitar, n, 0.85, 0.7, r);
        },
    );
    cut(&mut guitar, 500., false);
    let mut keys = s.tape();
    s.comp(
        |a| {
            Some((
                ["7---....6-......", "..6-....5--..6-."][a % 2],
                &changes[a % 4],
            ))
        },
        |n, _, _, r| rhodes(&mut keys, n, r),
    );
    let bow_line = Riff::new(
        "E5/12 r/1 D5/1 E5/1 G5/1 | F#5/10! r/2 E5/2 D5/2 | B4/12 r/1 A4/1 B4/1 D5/1 | F#5/6! E5/2 D5/4 B4/2 r/2",
    );
    let bow = Analog {
        pulse: 0.,
        sub: 0.,
        detune: 14.,
        cutoff: 2400.,
        sweep: 1.,
        res: 0.2,
        filter: Env(0.08, 0.6, 0.7, 0.2),
        amp: Env(0.05, 0.8, 0.85, 0.2),
        wide: 1.8,
    };
    let mut strings = s.tape();
    s.play(
        |_| Some(&bow_line),
        |n, _, r| {
            for (up, k) in [(0., 0.8), (12., 0.6), (-12., 0.4)] {
                analog(
                    &mut strings,
                    Note {
                        pitch: n.pitch + up,
                        vel: n.vel * k,
                        ..n
                    },
                    &bow,
                    1.,
                    r,
                );
            }
        },
    );
    chorus(&mut strings, 0.003, 0.6, 0.7);
    let mut horns = s.tape();
    s.comp(
        |a| (a % 4 == 3).then_some(("..........7.7--.", &changes[3][..])),
        |n, _, _, r| {
            fm(
                &mut horns,
                Note {
                    pitch: n.pitch + 12.,
                    ..n
                },
                &FM_BRASS,
                r,
            )
        },
    );
    for (b, lufs) in [
        (&guitar, -21.),
        (&keys, -20.),
        (&strings, -21.),
        (&horns, -22.),
    ] {
        let k = db(lufs - loudness(b));
        for e in 0..2 {
            for (o, x) in disc[e].iter_mut().zip(&b[e]) {
                *o += x * k;
            }
        }
    }
    // Pressed to vinyl, sampled, squeezed until it breathes with the kick.
    squeeze(&mut disc, -24., 4., 0.004, 0.14, 5.);
    crush(&mut disc, 36_000., 12.);
    s.filter(
        &mut disc,
        &[
            (0., 240.),
            (8., 380.),
            (16., 900.),
            (23., 5000.),
            (24., 1100.),
            (32., 4000.),
            (39.5, 9000.),
            (40., 320.),
            (44., 260.),
            (47.5, 7000.),
            (48., 15000.),
            (62., 15000.),
            (64., 700.),
            (71., 2600.),
            (72., 2000.),
            (80., 380.),
        ],
        1.9,
    );

    let line = Riff::new(
        "A1/2! r/1 A1/1, r/1 A2/1 r/1 G2/1 r/1 A1/1 C2/1 r/1 E2/1! r/1 D2/1 C2/1 |
         D2/2! r/1 D2/1, r/1 A1/1 r/1 D2/1 r/1 D2/1 F#2/1 r/1 A2/1! r/1 F#2/1 D2/1 |
         G1/2! r/1 G1/1, r/1 G2/1 r/1 F#2/1 r/1 G1/1 B1/1 r/1 D2/1! r/1 E2/1 D2/1 |
         E2/2! r/1 E2/1, r/1 B1/1 r/1 E2/1 r/1 D2/1 B1/1 r/1 G1/1! r/1 G#1/2",
    );
    let mut bass = s.tape();
    s.play(
        |a| if under(a) { None } else { Some(&line) },
        |n, _, r| {
            // Fingers on flat strings, and an amplifier behind them.
            string(
                &mut bass,
                Note {
                    vel: n.vel * 0.8,
                    ..n
                },
                0.16,
                1.4,
                r,
            );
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
    drive(&mut bass, 1.6);
    s.filter(
        &mut bass,
        &[
            (0., 160.),
            (4., 200.),
            (8., 1600.),
            (24., 4000.),
            (72., 4000.),
            (80., 1600.),
        ],
        0.4,
    );

    let hook = Riff::new(
        "E5/1! r/2 E5/1 r/2 G5/1! r/1 A5/2 r/6 | r/8 G5/1 r/1 E5/1 r/1 D5/1! r/3 |
         B4/1! r/2 B4/1 r/2 D5/1! r/1 E5/2 r/6 | r/6 D5/1 r/1 B4/1 r/1 D5/1 r/1 E5/2! r/2",
    );
    let mut organ = s.tape();
    s.play(
        |a| on(a, &[(24, 40), (56, 72)]).then_some(&hook),
        |n, _, r| {
            fm(&mut organ, n, &ORGAN, r);
            fm(
                &mut organ,
                Note {
                    pitch: n.pitch - 12.,
                    vel: n.vel * 0.7,
                    ..n
                },
                &ORGAN,
                r,
            );
        },
    );
    drive(&mut organ, 2.6);

    let space = Space {
        plate: 0.68,
        again: 0.4,
        pump: 0.14,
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
            level: -21.5,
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
            duck: 0.15,
            room: 0.05,
            ..STRIP
        },
    );
    d.add(
        "conga",
        &perc,
        Strip {
            level: -27.,
            room: 0.3,
            ..STRIP
        },
    );
    d.add(
        "cow",
        &cow,
        Strip {
            level: -33.,
            room: 0.2,
            ..STRIP
        },
    );
    d.add(
        "tamb",
        &tamb,
        Strip {
            level: -33.,
            duck: 0.3,
            ..STRIP
        },
    );
    d.add(
        "noise",
        &noise,
        Strip {
            level: -33.,
            plate: 0.4,
            ..STRIP
        },
    );
    d.add(
        "loop",
        &disc,
        Strip {
            level: -20.,
            duck: 0.6,
            plate: 0.06,
            ..STRIP
        },
    );
    d.add(
        "bass",
        &bass,
        Strip {
            level: -18.5,
            duck: 0.45,
            ..STRIP
        },
    );
    d.add(
        "organ",
        &organ,
        Strip {
            level: -22.5,
            duck: 0.2,
            plate: 0.15,
            echo: 0.2,
            pan: 0.1,
            ..STRIP
        },
    );
    (s, d, -12.)
}
