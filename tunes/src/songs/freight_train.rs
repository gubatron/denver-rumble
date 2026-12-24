//! Freight Train: one groove that rolls on and on, with small things moving past it.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 128.,
        swing: 0.06,
        skip: 4,
        intro: 8,
        bars: 72,
        r: Rng::new(41),
    };
    // 8 bass, 16 stab, 24 blips, 32 acid, 40 tunnel, 48 out of it, 64 thin, 72 back.
    let tunnel = |a| on(a, &[(40, 47)]);
    let heavy = Kick {
        tune: 45.,
        punch: 3.,
        decay: 0.32,
        click: 0.4,
        drive: 2.3,
    };
    let (kick, hits) = kicks(&mut s, heavy, |a| match a {
        a if tunnel(a) => "",
        47 => "............9.9.",
        a if a % 16 == 15 => "9...9...9...9.75",
        _ => "9...9...9...9...",
    });
    // Wheels over the joints in the rails: two knocks, then two more.
    let mut rails = s.tape();
    s.beat(
        |a| match a {
            2..80 if a % 4 == 3 => "...75......75.4.",
            2..80 => "...75......75...",
            _ => "",
        },
        |at, v, step, r| {
            let side = if step < 8 { -0.55 } else { 0.55 };
            hit(&mut rails, at, RIM, -4., v, side, r);
            hit(&mut rails, at, BLOCK, -15., v * 0.4, side, r);
        },
    );
    let mut steam = s.tape();
    let six = s.six();
    s.beat(
        |a| match a {
            0..40 | 47..80 => ["7253725372537253", "7253725372537365"][usize::from(a % 8 == 7)],
            _ => "4131413141314131",
        },
        |at, v, step, r| {
            let len = if step % 4 == 0 { 1.3 } else { 0.7 };
            shaker(&mut steam, at, six * len, v, 0.1, r);
        },
    );
    let top = hats(
        &mut s,
        [
            Metal {
                tone: 1.3,
                noise: 0.3,
                ..HAT
            },
            Metal {
                tone: 1.3,
                decay: 0.11,
                noise: 0.35,
                ..OPEN
            },
        ],
        |a| {
            if on(a, &[(16, 40), (56, 72)]) {
                ".3.4.3.5.3.4.3.6"
            } else {
                ""
            }
        },
        |a| match a {
            8..40 | 48..80 => "..7...7...7...7.",
            _ => "",
        },
    );
    let mut claps = s.tape();
    s.beat(
        |a| match a {
            16..40 | 48..80 if a % 8 == 7 => "....7..3....7..5",
            16..40 | 48..80 => "....7.......7...",
            _ => "",
        },
        |at, v, _, r| clap(&mut claps, at, 0.72, 0.045, v, r),
    );
    let mut toms = s.tape();
    s.cycle(
        |a| on(a, &[(24, 40), (52, 64), (72, 80)]),
        "6.....4..5..",
        |at, v, n, r| {
            let tune = [0., 0., 7., 3.][n / 3];
            hit(&mut toms, at, TOM, tune - 2., v, 0.25 - n as f32 * 0.05, r);
        },
    );
    // Five steps against sixteen: it takes five bars to line up again.
    let mut blips = s.tape();
    s.cycle(
        |a| on(a, &[(20, 48), (56, 80)]),
        "6..3.",
        |at, v, n, r| {
            let pitch = if n == 0 { 76. } else { 83. };
            fm(&mut blips, Note::new(at, 0.05, pitch, v), &KALIMBA, r);
        },
    );
    s.filter(
        &mut blips,
        &[
            (20., 500.),
            (32., 5000.),
            (46., 1200.),
            (56., 700.),
            (72., 5000.),
            (80., 400.),
        ],
        1.5,
    );
    let noise = arrivals(&mut s, &[16, 32, 48, 64], &[32, 48]);

    let roll = Riff::new(
        "r/2 E1/1! r/1 E1/1, r/1 E1/1! r/3 E1/1! r/1 E1/1, E1/1, G1/1! r/1 |
         r/2 E1/1! r/1 E1/1, r/1 E1/1! r/3 E1/1! r/1 D1/1, r/1 E1/1! r/1 |
         r/2 E1/1! r/1 E1/1, r/1 E1/1! r/3 E1/1! r/1 E1/1, E1/1, G1/1! r/1 |
         r/2 E1/1! r/1 E1/1, r/1 A1/1! r/1 G1/1, r/1 E1/1! r/1 D1/1, r/1 B1/1! r/1",
    );
    let round = Analog {
        pulse: 0.55,
        sub: 0.7,
        detune: 3.,
        cutoff: 210.,
        sweep: 2.1,
        res: 1.1,
        filter: Env(0.001, 0.11, 0.05, 0.05),
        amp: Env(0.002, 0.3, 0.7, 0.05),
        wide: 0.,
    };
    let mut bass = s.tape();
    s.play(
        |a| on(a, &[(8, 40), (48, 80)]).then_some(&roll),
        |n, a, r| {
            // Someone keeps a hand on the filter.
            let open = curve(
                &[
                    (8., 0.7),
                    (32., 1.5),
                    (40., 2.4),
                    (48., 1.1),
                    (64., 1.9),
                    (80., 0.7),
                ],
                a as f32,
            );
            analog(&mut bass, n, &round, open, r);
            sub(
                &mut bass,
                Note {
                    vel: n.vel * 0.8,
                    ..n
                },
                0.3,
            );
        },
    );
    drive(&mut bass, 2.);

    let metal_chord = chord("E3 G3 B3 F#4 A4");
    let mut stab = s.tape();
    s.comp(
        |a| {
            let line = match a {
                16..40 | 48..80 => [
                    "......7.........",
                    "...........6....",
                    "......7..5......",
                    "................",
                ][a % 4],
                40..48 => ["7...............", "...............5"][a % 2],
                _ => return None,
            };
            Some((line, &metal_chord))
        },
        |n, a, _, r| {
            let v = Analog {
                pulse: 0.4,
                sub: 0.,
                detune: 10.,
                cutoff: 520.,
                sweep: 2.4,
                res: 1.6,
                filter: Env(0.001, 0.14, 0., 0.12),
                amp: Env(0.001, 0.22, 0.1, 0.12),
                wide: 1.4,
            };
            let open = curve(
                &[
                    (16., 0.6),
                    (40., 2.4),
                    (47., 5.),
                    (48., 1.),
                    (64., 2.2),
                    (80., 0.6),
                ],
                a as f32,
            );
            analog(&mut stab, n, &v, open, r);
        },
    );

    // The horn is far away the first time and right here in the tunnel.
    let horn = chord("B3 D4 F4 G#4 B4");
    let mut call = s.tape();
    s.comp(
        |a| match a {
            31 | 63 => Some(("....5---7-------", &horn)),
            42 => Some(("7---....7-------", &horn)),
            43 | 46 => Some(("7-------------..", &horn)),
            _ => None,
        },
        |n, _, _, r| {
            // It sags a little as it goes by.
            fm(
                &mut call,
                Note {
                    from: Some(n.pitch - 0.9),
                    ..n
                },
                &FM_BRASS,
                r,
            );
        },
    );

    let line = Riff::new(
        "E2/1! r/1 E2/1 G2/1 r/1 E3/1! ~D3/1 r/1 E2/1 r/1 B2/1! ~D3/2 r/1 E2/1 r/1 |
         E2/1! r/1 E2/1 G2/1 r/1 E3/1! ~G3/1 r/1 E2/1 r/1 A2/1! ~B2/2 r/1 D2/1 r/1 |
         E2/1! r/1 E2/1 G2/1 r/1 E3/1! ~D3/1 r/1 E2/1 r/1 B2/1! ~D3/2 r/1 E2/1 r/1 |
         r/2 E2/1 B2/1! r/1 ~E3/2 r/1 D3/1 ~B2/1 r/2 G2/1! ~A2/1 r/1 D2/1",
    );
    let mut acid = s.tape();
    s.play(
        |a| on(a, &[(32, 48), (48, 64)]).then_some(&line),
        |n, a, r| {
            let v = Analog {
                pulse: 0.,
                sub: 0.,
                detune: 0.,
                cutoff: 170.,
                sweep: 3.1,
                res: 3.3,
                filter: Env(0.001, 0.13, 0., 0.05),
                amp: Env(0.002, 0.25, 0.6, 0.03),
                wide: 0.,
            };
            let open = curve(
                &[
                    (32., 0.7),
                    (40., 1.6),
                    (47., 5.),
                    (48., 1.8),
                    (56., 3.2),
                    (64., 0.7),
                ],
                a as f32,
            );
            analog(&mut acid, n, &v, open, r);
        },
    );
    drive(&mut acid, 3.2);
    cut(&mut acid, 170., false);

    let space = Space {
        plate: 0.8,
        damp: 3600.,
        echo: 3.,
        again: 0.62,
        echo_high: 2600.,
        pump: 0.11,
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
        "rails",
        &rails,
        Strip {
            level: -27.,
            room: 0.35,
            echo: 0.1,
            ..STRIP
        },
    );
    d.add(
        "steam",
        &steam,
        Strip {
            level: -30.,
            duck: 0.35,
            room: 0.1,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -28.,
            duck: 0.1,
            room: 0.06,
            ..STRIP
        },
    );
    d.add(
        "clap",
        &claps,
        Strip {
            level: -24.,
            room: 0.35,
            plate: 0.1,
            ..STRIP
        },
    );
    d.add(
        "toms",
        &toms,
        Strip {
            level: -25.,
            duck: 0.3,
            room: 0.3,
            ..STRIP
        },
    );
    d.add(
        "blips",
        &blips,
        Strip {
            level: -30.,
            echo: 0.35,
            plate: 0.2,
            pan: 0.35,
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
        "bass",
        &bass,
        Strip {
            level: -18.,
            duck: 0.6,
            ..STRIP
        },
    );
    d.add(
        "stab",
        &stab,
        Strip {
            level: -24.,
            duck: 0.3,
            plate: 0.3,
            echo: 0.7,
            ..STRIP
        },
    );
    d.add(
        "horn",
        &call,
        Strip {
            level: -28.,
            duck: 0.3,
            plate: 0.8,
            echo: 0.3,
            ..STRIP
        },
    );
    d.add(
        "acid",
        &acid,
        Strip {
            level: -23.,
            duck: 0.3,
            room: 0.1,
            echo: 0.2,
            pan: -0.08,
            ..STRIP
        },
    );
    (s, d, -12.)
}
