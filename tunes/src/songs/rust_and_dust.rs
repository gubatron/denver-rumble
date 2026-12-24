//! Rust & Dust: hands on skins, a thumb piano and one lonely guitar in the desert.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 122.,
        swing: 0.18,
        skip: 4,
        intro: 8,
        bars: 64,
        r: Rng::new(53),
    };
    // 8 drums and drone, 16 thumb piano, 24 guitar, 32 more skins, 40 only skins, 48 full, 64 out.
    let (kick, hits) = kicks(
        &mut s,
        Kick {
            tune: 46.,
            punch: 2.8,
            click: 0.3,
            ..K909
        },
        |a| match a {
            0..4 => "",
            40..46 => "9...............",
            46..48 => "",
            a if a % 8 == 7 => "9...9...9..7..6.",
            _ => "9...9...9...9...",
        },
    );
    // Two players: one keeps the pattern, the other talks back.
    let mut one = s.tape();
    let mut keep = |s: &mut Song, line: [&'static str; 4], h: Hit, tune: f32, side: f32| {
        s.beat(
            |a| line[a % 4],
            |at, v, _, r| hit(&mut one, at, h, tune, v, side, r),
        );
    };
    keep(
        &mut s,
        [
            "...7..7....7..7.",
            "...7..7....7..54",
            "...7..7....7..7.",
            "...7..7...57..7.",
        ],
        CONGA,
        0.,
        -0.3,
    );
    keep(
        &mut s,
        [
            "6.........6.....",
            "6........66.....",
            "6.........6.....",
            "6.....4.........",
        ],
        CONGA,
        -5.,
        -0.15,
    );
    keep(
        &mut s,
        [
            "....7.......7...",
            "....7.......7..5",
            "....7.......7...",
            "....7..4....7.6.",
        ],
        SLAP,
        0.,
        -0.4,
    );
    keep(
        &mut s,
        [
            ".2.2.2.2.2.2.2.2",
            ".2.2.2.2.2.2.2.2",
            ".2.2.2.2.2.2.2.2",
            ".2.2.3.2.3.2.3.3",
        ],
        CONGA,
        3.,
        -0.35,
    );
    let mut two = s.tape();
    s.beat(
        |a| match a {
            32..64 | 68..72 => ["", "..........7.77.8", "", "..6.66.7..8..7.5"][a % 4],
            _ => "",
        },
        |at, v, step, r| {
            let tune = [9., 9., 7., 7., 4., 4., 0., -3.][step / 2];
            hit(&mut two, at, CONGA, tune + 2., v, 0.5, r);
        },
    );
    let mut wood = s.tape();
    s.cycle(
        |a| on(a, &[(12, 40), (44, 72)]),
        "7..5.6..4.5.",
        |at, v, n, r| {
            let tune = if n % 5 == 0 { 0. } else { -5. };
            hit(&mut wood, at, BLOCK, tune, v, 0.45, r);
        },
    );
    let mut toms = s.tape();
    s.beat(
        |a| match a {
            16..40 | 48..64 => ["..........5..6..", "...6......5....."][a % 2],
            40..48 => ["8.....7...8..7..", "8..7..7...8.77.8"][a % 2],
            _ => "",
        },
        |at, v, step, r| {
            let tune = [0., -5., 3., -2.][step / 4];
            hit(
                &mut toms,
                at,
                Hit { ring: 0.3, ..TOM },
                tune - 3.,
                v,
                0.1,
                r,
            );
        },
    );
    let mut claps = s.tape();
    s.beat(
        |a| {
            if on(a, &[(24, 40), (48, 64)]) {
                "....7.......7..."
            } else {
                ""
            }
        },
        |at, v, _, r| clap(&mut claps, at, 0.8, 0.05, v, r),
    );
    let mut shake = s.tape();
    let six = s.six();
    s.beat(
        |a| match a {
            44..46 => "",
            _ => ["7354635473546354", "7354635473546365"][a % 2],
        },
        |at, v, _, r| shaker(&mut shake, at, six * 1.05, v, 0.25, r),
    );
    let top = hats(
        &mut s,
        [HAT, Metal { decay: 0.1, ..OPEN }],
        |_| "",
        |a| {
            if on(a, &[(8, 40), (48, 68)]) {
                "..6...6...6...6."
            } else {
                ""
            }
        },
    );
    let noise = arrivals(&mut s, &[8, 24, 48], &[24, 48]);

    // The floor barely moves. When it does, it slides.
    let floor = Riff::new(
        "A1/6! r/4 A1/2, r/1 A1/2 r/1 | r/3 A1/3 r/4 G1/2 ~A1/3 r/1 |
         A1/6! r/4 A1/2, r/1 A1/2 r/1 | r/3 C2/3! r/2 ~B1/2 r/1 G1/2 r/3",
    );
    let mut bass = s.tape();
    s.play(
        |a| on(a, &[(8, 40), (48, 72)]).then_some(&floor),
        |n, _, r| {
            sub(&mut bass, n, 0.9);
            let v = Analog {
                pulse: 0.8,
                sub: 0.,
                detune: 2.,
                cutoff: 240.,
                sweep: 1.4,
                res: 0.8,
                filter: Env(0.001, 0.2, 0.1, 0.08),
                amp: Env(0.003, 0.4, 0.7, 0.07),
                wide: 0.,
            };
            analog(
                &mut bass,
                Note {
                    vel: n.vel * 0.8,
                    ..n
                },
                &v,
                1.,
                r,
            );
        },
    );
    drive(&mut bass, 1.8);

    let thumbs = Riff::new(
        "A4/1! r/2 E5/1 r/2 D5/1! r/1 A4/1, r/1 G4/1 r/1 C5/1! r/2 E5/1, |
         A4/1! r/2 E5/1 r/2 G5/1! r/1 E5/1, r/1 D5/1 r/1 C5/1! r/1 A4/1, r/1 |
         A4/1! r/2 E5/1 r/2 D5/1! r/1 A4/1, r/1 G4/1 r/1 C5/1! r/2 E5/1, |
         F#4/1! r/2 C5/1 r/2 B4/1! r/1 A4/1, r/1 G4/1 r/1 E4/1! r/3",
    );
    let mut kalimba = s.tape();
    s.play(
        |a| on(a, &[(16, 40), (44, 68)]).then_some(&thumbs),
        |n, _, r| {
            let n = Note {
                len: n.len + 0.25,
                ..n
            };
            fm(&mut kalimba, n, &KALIMBA, r);
        },
    );
    drive(&mut kalimba, 1.6);
    s.filter(
        &mut kalimba,
        &[
            (16., 600.),
            (28., 7000.),
            (44., 900.),
            (48., 8000.),
            (60., 8000.),
            (68., 500.),
        ],
        0.7,
    );

    let lonely = Riff::new(
        "A2/4! r/2 E3/2 ~G3/8 | r/4 E3/2 D3/2 ~C3/8 | r/16 | r/8 G2/2 ~A2/6 |
         A2/4! r/2 E3/2 ~A3/8! | r/2 G3/2 E3/2 D3/2 ~E3/8 | r/16 | r/6 D3/2 C3/2 ~A2/6",
    );
    let mut guitar = s.tape();
    s.play(
        |a| on(a, &[(24, 32), (40, 56)]).then_some(&lonely),
        |n, _, r| {
            string(
                &mut guitar,
                Note {
                    len: n.len + 0.3,
                    from: None,
                    ..n
                },
                0.75,
                5.,
                r,
            );
        },
    );
    drive(&mut guitar, 2.2);
    // Tremolo in eighths, like an old amplifier.
    for (e, b) in guitar.iter_mut().enumerate() {
        for (i, x) in b.iter_mut().enumerate() {
            let turn = i as f32 / (SR * six * 2.) + e as f32 * 0.12;
            *x *= 0.72 + 0.28 * (turn * std::f32::consts::TAU).cos();
        }
    }
    cut(&mut guitar, 140., false);

    // Heat over the road: a fifth that breathes.
    let haze_chord = chord("A3 E4 B4");
    let mut haze = s.tape();
    s.comp(
        |a| {
            (a % 4 == 0 && on(a, &[(0, 16), (24, 60)]))
                .then_some(("6---------------", &haze_chord[..]))
        },
        |n, _, _, r| {
            let v = Analog {
                pulse: 0.5,
                sub: 0.,
                detune: 11.,
                cutoff: 420.,
                sweep: 1.7,
                res: 1.2,
                filter: Env(2.5, 3., 0.4, 1.5),
                amp: Env(1.2, 3., 0.8, 1.6),
                wide: 1.6,
            };
            analog(
                &mut haze,
                Note {
                    len: n.len * 3.4,
                    ..n
                },
                &v,
                1.,
                r,
            );
        },
    );

    let space = Space {
        plate: 0.8,
        damp: 3400.,
        echo: 3.,
        again: 0.5,
        echo_high: 2200.,
        pump: 0.13,
    };
    let mut d = Desk::new(&s, space, &hits);
    d.add(
        "kick",
        &kick,
        Strip {
            level: -17.,
            room: 0.03,
            ..STRIP
        },
    );
    d.add(
        "congas",
        &one,
        Strip {
            level: -22.5,
            room: 0.35,
            duck: 0.15,
            ..STRIP
        },
    );
    d.add(
        "solo",
        &two,
        Strip {
            level: -23.,
            room: 0.4,
            plate: 0.1,
            ..STRIP
        },
    );
    d.add(
        "wood",
        &wood,
        Strip {
            level: -30.,
            room: 0.3,
            echo: 0.2,
            ..STRIP
        },
    );
    d.add(
        "toms",
        &toms,
        Strip {
            level: -23.,
            room: 0.35,
            duck: 0.2,
            ..STRIP
        },
    );
    d.add(
        "clap",
        &claps,
        Strip {
            level: -24.,
            room: 0.4,
            ..STRIP
        },
    );
    d.add(
        "shaker",
        &shake,
        Strip {
            level: -30.,
            duck: 0.3,
            room: 0.08,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -31.,
            room: 0.05,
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
            duck: 0.55,
            ..STRIP
        },
    );
    d.add(
        "kalimba",
        &kalimba,
        Strip {
            level: -23.,
            duck: 0.2,
            room: 0.1,
            plate: 0.2,
            echo: 0.3,
            pan: -0.1,
            ..STRIP
        },
    );
    d.add(
        "guitar",
        &guitar,
        Strip {
            level: -23.5,
            plate: 0.55,
            echo: 0.15,
            pan: 0.15,
            ..STRIP
        },
    );
    d.add(
        "haze",
        &haze,
        Strip {
            level: -29.,
            duck: 0.5,
            plate: 0.5,
            ..STRIP
        },
    );
    (s, d, -12.)
}
