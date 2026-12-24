//! Black Ice: one chord in a very large, very cold room.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 124.,
        swing: 0.1,
        skip: 4,
        intro: 8,
        bars: 72,
        r: Rng::new(79),
    };
    // 8 sub, 16 chord, 32 bell, 40 whiteout, 48 full, 64 chord moves, 72 thaw.
    let white = |a| on(a, &[(40, 48)]);
    let round = Kick {
        tune: 44.,
        punch: 2.4,
        decay: 0.34,
        click: 0.18,
        drive: 1.6,
    };
    let (kick, hits) = kicks(&mut s, round, |a| match a {
        a if white(a) => "",
        a if a % 16 == 15 => "9...9...9.......",
        _ => "9...9...9...9...",
    });
    let mut claps = s.tape();
    s.beat(
        |a| {
            if on(a, &[(16, 40), (48, 80)]) {
                "............7..."
            } else {
                ""
            }
        },
        |at, v, _, r| {
            clap(&mut claps, at, 0.6, 0.09, v, r);
            snare(&mut claps, at, Snare { tune: 150., ..S909 }, v * 0.3, r);
        },
    );
    let mut ticks = s.tape();
    s.cycle(
        |a| on(a, &[(4, 40), (44, 80)]),
        "5..3..4..3.",
        |at, v, n, r| hit(&mut ticks, at, RIM, 12., v, (n as f32 - 5.) * 0.13, r),
    );
    let top = hats(
        &mut s,
        [
            Metal {
                decay: 0.012,
                low_cut: 8200.,
                ..HAT
            },
            Metal {
                decay: 0.09,
                low_cut: 7600.,
                ..OPEN
            },
        ],
        |a| match a {
            a if white(a) => "",
            0..24 => ["....3..4....3...", "..3.....4..3..3."][a % 2],
            _ => ["2.3.2.432.3.2.34", "2.3.23.42.3.2.44"][a % 2],
        },
        |a| match a {
            12..40 | 48..80 => "..6...6...6...6.",
            _ => "",
        },
    );
    let mut toms = s.tape();
    s.beat(
        |a| match a {
            24..40 | 56..80 => ["", ".......5..4.....", "", "...4...5......6."][a % 4],
            _ => "",
        },
        |at, v, step, r| {
            hit(
                &mut toms,
                at,
                Hit { ring: 0.34, ..TOM },
                -5. + (step % 3) as f32 * 2.,
                v,
                -0.2,
                r,
            )
        },
    );
    // Wind over the lake.
    let mut wind = s.tape();
    {
        let mut f = [Svf::default(); 2];
        let mut n = Rng::new(5);
        let mut g = 0.;
        for i in 0..wind[0].len() {
            let bars = s.pos(i);
            if i % 64 == 0 {
                let turn = (bars * std::f32::consts::TAU / 8.).sin();
                g = warp(700. * (1.3 * turn).exp2());
            }
            for (e, f) in f.iter_mut().enumerate() {
                wind[e][i] = f.run(n.bi(), g, 0.35)[1] * 0.2;
            }
        }
    }
    let noise = arrivals(&mut s, &[16, 48, 64], &[48]);

    let pulse = Riff::new(
        "F#1/3! r/3 F#1/1, r/3 F#1/2 r/4 | r/3 F#1/2! r/2 F#1/1, r/2 E1/2 r/1 F#1/3 |
         F#1/3! r/3 F#1/1, r/3 F#1/2 r/4 | r/3 A1/2! r/2 F#1/1, r/2 C#1/2 r/1 E1/3",
    );
    let moved = Riff::new(
        "D1/3! r/3 D1/1, r/3 D1/2 r/4 | r/3 D1/2! r/2 D1/1, r/2 C#1/2 r/1 D1/3 |
         B0/3! r/3 B0/1, r/3 B0/2 r/4 | r/3 C#1/2! r/2 C#1/1, r/2 E1/2 r/1 F1/3",
    );
    let moves = |a: usize| on(a, &[(36, 40), (68, 72)]) || on(a, &[(60, 64)]);
    let mut bass = s.tape();
    s.play(
        |a| match a {
            0..8 => None,
            a if white(a) => None,
            a if moves(a) => Some(&moved),
            _ => Some(&pulse),
        },
        |n, _, r| {
            sub(&mut bass, n, 1.2);
            let v = Analog {
                pulse: 1.,
                sub: 0.4,
                detune: 2.,
                cutoff: 150.,
                sweep: 1.6,
                res: 0.9,
                filter: Env(0.002, 0.16, 0.1, 0.08),
                amp: Env(0.004, 0.4, 0.8, 0.07),
                wide: 0.,
            };
            analog(
                &mut bass,
                Note {
                    vel: n.vel * 0.7,
                    ..n
                },
                &v,
                1.3,
                r,
            );
        },
    );
    drive(&mut bass, 1.6);

    let cold = [
        chord("A3 C#4 E4 G#4"),
        chord("F#3 A3 C#4 E4"),
        chord("F#3 A3 B3 D4"),
        chord("F3 B3 C#4 G#4"),
    ];
    let mut dub = s.tape();
    s.comp(
        |a| {
            let c = if moves(a) {
                &cold[1 + (a % 4) / 2 + usize::from(a % 4 == 3)]
            } else {
                &cold[0]
            };
            let line = match a {
                0..8 => return None,
                8..16 => ["......5.........", ""][a % 2],
                a if white(a) => [
                    "7-..............",
                    "......6.........",
                    "...5............",
                    "..........6.....",
                ][a % 4],
                _ => [
                    "......7..5......",
                    "......7.........",
                    "...6..7.........",
                    "......7..5....6.",
                ][a % 4],
            };
            (!line.is_empty()).then_some((line, &c[..]))
        },
        |n, a, _, r| {
            let v = Analog {
                pulse: 0.35,
                sub: 0.,
                detune: 9.,
                cutoff: 380.,
                sweep: 2.,
                res: 1.3,
                filter: Env(0.002, 0.12, 0.05, 0.15),
                amp: Env(0.002, 0.18, 0.1, 0.16),
                wide: 1.5,
            };
            // The filter drifts by itself, slower than anything else in the song.
            let slow = (0.8 * (a as f32 * 0.61).sin()).exp2();
            let open = slow
                * curve(
                    &[
                        (8., 0.6),
                        (32., 1.5),
                        (40., 1.8),
                        (47., 4.5),
                        (48., 1.6),
                        (64., 2.4),
                        (80., 0.6),
                    ],
                    a as f32,
                );
            analog(&mut dub, n, &v, open, r);
        },
    );
    drive(&mut dub, 1.8);

    let far = Riff::new(
        "r/6 C#6/2 r/8 | r/16 | r/3 G#5/2 r/4 B5/2 r/5 | r/16 |
         r/6 E6/2 r/8 | r/16 | r/3 C#6/2 r/7 A5/2 r/2 | r/16",
    );
    let mut bell = s.tape();
    s.play(
        |a| on(a, &[(32, 48), (56, 72)]).then_some(&far),
        |n, _, r| fm(&mut bell, Note { len: 0.4, ..n }, &FM_BELL, r),
    );
    let mut ice = s.tape();
    s.comp(
        |a| {
            (a % 4 == 0 && !moves(a) && on(a, &[(24, 48), (56, 72)]))
                .then_some(("5---------------", &cold[0][..]))
        },
        |n, _, _, r| {
            let v = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 16.,
                cutoff: 600.,
                sweep: 1.8,
                res: 0.8,
                filter: Env(3., 3., 0.4, 1.5),
                amp: Env(1.6, 3., 0.8, 1.8),
                wide: 2.,
            };
            analog(
                &mut ice,
                Note {
                    len: n.len * 3.4,
                    pitch: n.pitch + 12.,
                    ..n
                },
                &v,
                1.,
                r,
            );
        },
    );

    let space = Space {
        plate: 0.86,
        damp: 3000.,
        echo: 3.,
        again: 0.7,
        echo_high: 1900.,
        pump: 0.15,
    };
    let mut d = Desk::new(&s, space, &hits);
    d.add(
        "kick",
        &kick,
        Strip {
            level: -16.5,
            room: 0.03,
            ..STRIP
        },
    );
    d.add(
        "clap",
        &claps,
        Strip {
            level: -24.,
            room: 0.2,
            plate: 0.4,
            ..STRIP
        },
    );
    d.add(
        "ticks",
        &ticks,
        Strip {
            level: -32.,
            room: 0.2,
            echo: 0.2,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -29.5,
            duck: 0.1,
            room: 0.05,
            ..STRIP
        },
    );
    d.add(
        "toms",
        &toms,
        Strip {
            level: -25.,
            room: 0.2,
            plate: 0.25,
            echo: 0.2,
            ..STRIP
        },
    );
    d.add(
        "wind",
        &wind,
        Strip {
            level: -37.,
            duck: 0.5,
            plate: 0.3,
            ..STRIP
        },
    );
    d.add(
        "noise",
        &noise,
        Strip {
            level: -35.,
            plate: 0.5,
            ..STRIP
        },
    );
    d.add(
        "bass",
        &bass,
        Strip {
            level: -18.5,
            duck: 0.6,
            ..STRIP
        },
    );
    d.add(
        "chord",
        &dub,
        Strip {
            level: -22.,
            duck: 0.35,
            plate: 0.35,
            echo: 0.85,
            ..STRIP
        },
    );
    d.add(
        "bell",
        &bell,
        Strip {
            level: -30.,
            plate: 0.8,
            echo: 0.7,
            pan: 0.25,
            ..STRIP
        },
    );
    d.add(
        "ice",
        &ice,
        Strip {
            level: -30.,
            duck: 0.6,
            plate: 0.5,
            ..STRIP
        },
    );
    (s, d, -12.5)
}
