//! Neon Canyon: new jack swing under rain and shop signs. The slow one.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 108.,
        swing: 0.3,
        skip: 0,
        intro: 4,
        bars: 64,
        r: Rng::new(67),
    };
    // 4 groove, 12 lead, 28 second part, 36 rain, 44 lead and brass, 60 out.
    let rain = |a| on(a, &[(36, 44)]);
    let fat = Kick {
        tune: 52.,
        punch: 3.,
        decay: 0.24,
        click: 0.7,
        drive: 2.2,
    };
    let (kick, hits) = kicks(&mut s, fat, |a| match a {
        a if rain(a) && a < 42 => "",
        a if a % 8 == 3 => "9..5..8...9.....",
        a => ["9.....8..59.....", "9..5..8...9..6.."][a % 2],
    });
    let mut snares = s.tape();
    s.beat(
        |a| match a {
            36..43 => "",
            43 => "....9.......9.99",
            a if a % 4 == 3 => "....9..3....9.57",
            _ => "....9..2....9..3",
        },
        |at, v, _, r| {
            let hard = Snare {
                tune: 176.,
                ring: 0.07,
                wires: 0.13,
                ..S909
            };
            snare(&mut snares, at, hard, v, r);
            if v > 0.7 {
                clap(&mut snares, at, 1.05, 0.05, v * 0.7, r);
            }
        },
    );
    crush(&mut snares, 30_000., 12.);
    // A big room that is shut off early, as on every record of 1990.
    let mut hall = plate(&snares, 0.8, 0.8, 6500., 300., 0.002);
    let beat = s.six() * 4.;
    let mut open = 0f32;
    let mut since = 1e9f32;
    for i in 0..hall[0].len() {
        let loud = snares[0][i].abs() > 0.45;
        since = if loud { 0. } else { since + 1. / SR };
        let want = if since < beat * 0.62 { 1. } else { 0. };
        open += (want - open) * if want > open { 0.02 } else { 0.0012 };
        hall[0][i] *= open;
        hall[1][i] *= open;
    }
    let top = hats(
        &mut s,
        [
            HAT,
            Metal {
                decay: 0.13,
                ..OPEN
            },
        ],
        |a| match a {
            a if rain(a) => "4...4...4...4...",
            _ => ["7363736373637363", "7363736373635.65"][a % 2],
        },
        |a| match a {
            4..36 | 44..68 => ["..............6.", ""][a % 2],
            _ => "",
        },
    );
    let mut bits = s.tape();
    s.beat(
        |a| match a {
            4..36 | 44..68 => ["...6.....5....6.", "...6..5..5.6...."][a % 2],
            _ => "",
        },
        |at, v, step, r| {
            if step % 2 == 1 {
                hit(&mut bits, at, BELL, 0., v * 0.8, 0.5, r);
            } else {
                hit(&mut bits, at, RIM, 2., v, -0.5, r);
            }
        },
    );
    let noise = arrivals(&mut s, &[4, 12, 28, 44], &[12, 44]);

    let low = Riff::new(
        "Bb1/2! r/1 Bb1/1, r/2 Ab1/1 Bb1/1! r/2 Db2/2 r/1 Bb1/1 F1/1 Ab1/1 |
         Gb1/2! r/1 Gb1/1, r/2 F1/1 Gb1/1! r/2 Bb1/2 r/1 Db2/2 r/1 |
         Eb1/2! r/1 Eb2/1, r/2 Db2/1 Eb2/1! r/2 Bb1/2 r/1 Gb1/1 Eb1/2 |
         F1/2! r/1 F1/1, r/2 C2/2! r/2 A1/2 r/1 F1/1 G1/1 A1/1",
    );
    let other = Riff::new(
        "Eb1/2! r/1 Eb1/1, r/2 Bb1/2 r/2 Db2/2 r/1 Eb2/1! r/2 |
         Ab1/2! r/1 Ab1/1, r/2 Eb2/2 r/2 C2/2 r/1 Ab1/1 r/2 |
         Db2/2! r/1 Db2/1, r/2 Ab1/2 r/2 F1/2 r/1 Db2/1! r/2 |
         C2/2! r/1 C2/1, r/2 Gb1/2 F1/2! r/2 A1/2 C2/2",
    );
    let second = |a| on(a, &[(28, 36), (52, 60)]);
    let mut bass = s.tape();
    s.play(
        |a| match a {
            0..4 => None,
            a if rain(a) => None,
            a if second(a) => Some(&other),
            _ => Some(&low),
        },
        |n, _, r| {
            fm(&mut bass, n, &FM_SLAP, r);
            sub(
                &mut bass,
                Note {
                    vel: n.vel * 0.5,
                    ..n
                },
                0.3,
            );
        },
    );
    drive(&mut bass, 1.8);

    let main = [
        chord("Ab3 C4 Db4 F4"),
        chord("F3 Ab3 Bb3 Db4"),
        chord("Gb3 Bb3 Db4 F4"),
        chord("Eb3 A3 C4 Gb4"),
    ];
    let turn = [
        chord("Gb3 Bb3 Db4 F4"),
        chord("Gb3 C4 F4 Bb4"),
        chord("F3 Ab3 C4 Eb4"),
        chord("Eb3 A3 C4 Gb4"),
    ];
    let changes = |a: usize| {
        if second(a) {
            &turn[a % 4][..]
        } else {
            &main[a % 4][..]
        }
    };
    let mut keys = s.tape();
    s.comp(
        |a| {
            let line = ["7---....5-..4---", "7-----....5--..."][a % 2];
            Some((if rain(a) { "7------------..." } else { line }, changes(a)))
        },
        |n, _, _, r| {
            // Half electric piano, half chip.
            rhodes(
                &mut keys,
                Note {
                    vel: n.vel * 0.8,
                    ..n
                },
                r,
            );
            fm(
                &mut keys,
                Note {
                    pitch: n.pitch + 12.,
                    vel: n.vel * 0.3,
                    ..n
                },
                &FM_BELL,
                r,
            );
        },
    );
    chorus(&mut keys, 0.002, 0.7, 0.6);
    s.filter(
        &mut keys,
        &[
            (0., 700.),
            (4., 5000.),
            (12., 9000.),
            (60., 9000.),
            (68., 700.),
        ],
        0.3,
    );

    let mut pads = s.tape();
    s.comp(
        |a| on(a, &[(28, 44), (52, 60)]).then(|| ("5---------------", changes(a))),
        |n, _, _, r| {
            let v = Analog {
                pulse: 0.2,
                sub: 0.,
                detune: 13.,
                cutoff: 900.,
                sweep: 1.2,
                res: 0.3,
                filter: Env(0.7, 1., 0.8, 0.6),
                amp: Env(0.3, 1., 0.9, 0.7),
                wide: 1.8,
            };
            analog(
                &mut pads,
                Note {
                    pitch: n.pitch + 12.,
                    ..n
                },
                &v,
                1.,
                r,
            );
        },
    );

    let song = Riff::new(
        "r/4 F5/3 ~Ab5/1 r/1 F5/2 r/1 Eb5/1 ~F5/3! | r/2 Db5/2 r/2 Eb5/1 Db5/1 Bb4/6 r/2 |
         r/4 Bb4/2 Db5/2 r/1 Eb5/2 r/1 F5/1 ~Gb5/3! | F5/6 r/2 Eb5/1 r/1 C5/2 r/4 |
         r/4 F5/3 ~Ab5/1 r/1 Bb5/2 r/1 Ab5/1 ~F5/3! | r/2 Eb5/1 F5/1 r/2 Db5/2 Bb4/6 r/2 |
         r/2 Bb4/1 Db5/1 r/1 F5/2 r/1 Eb5/1 r/1 Db5/2 ~Eb5/4! | C5/4 r/2 A4/2 ~Bb4/4 r/4",
    );
    let climb = Riff::new(
        "Bb5/3! r/1 Ab5/2 r/1 F5/3 r/2 Db5/2 r/2 | Eb5/6 r/2 C5/2 Eb5/2 ~F5/4! |
         Ab5/3! r/1 F5/2 r/1 Eb5/3 r/2 C5/2 r/2 | Gb5/4 F5/2 Eb5/2 C5/4! r/4",
    );
    let mut lead = s.tape();
    s.play(
        |a| match a {
            12..28 | 44..52 => Some(&song),
            a if second(a) => Some(&climb),
            _ => None,
        },
        |n, _, r| fm(&mut lead, n, &FM_LEAD, r),
    );
    let mut brass = s.tape();
    s.comp(
        |a| match a {
            44..60 if a % 4 == 3 => Some(("........7.7---..", changes(a))),
            44..60 if a % 2 == 1 => Some(("..........7.6...", changes(a))),
            _ => None,
        },
        |n, _, _, r| {
            fm(&mut brass, n, &FM_BRASS, r);
            fm(
                &mut brass,
                Note {
                    pitch: n.pitch + 12.,
                    vel: n.vel * 0.5,
                    ..n
                },
                &FM_BRASS,
                r,
            );
        },
    );
    let drops = Riff::new(
        "F6/1! r/2 C6/1, r/2 Ab5/1 r/3 Db6/1, r/2 Ab5/1 r/2 | r/3 Bb5/1! r/2 F6/1, r/5 Db6/1 r/3 |
         Gb6/1! r/2 Db6/1, r/2 Bb5/1 r/3 F6/1, r/2 Bb5/1 r/2 | r/3 A5/1! r/2 Eb6/1, r/5 C6/1 r/3",
    );
    let mut glass = s.tape();
    s.play(
        |a| on(a, &[(0, 12), (36, 44), (60, 68)]).then_some(&drops),
        |n, _, r| fm(&mut glass, Note { len: 0.3, ..n }, &FM_BELL, r),
    );

    let space = Space {
        plate: 0.8,
        damp: 5000.,
        echo: 3.,
        again: 0.42,
        echo_high: 3000.,
        pump: 0.1,
    };
    let mut d = Desk::new(&s, space, &hits);
    d.add(
        "kick",
        &kick,
        Strip {
            level: -17.,
            room: 0.04,
            ..STRIP
        },
    );
    d.add(
        "snare",
        &snares,
        Strip {
            level: -19.,
            room: 0.1,
            ..STRIP
        },
    );
    d.add(
        "hall",
        &hall,
        Strip {
            level: -26.,
            ..STRIP
        },
    );
    d.add(
        "hats",
        &top,
        Strip {
            level: -28.,
            room: 0.06,
            pan: 0.1,
            ..STRIP
        },
    );
    d.add(
        "bits",
        &bits,
        Strip {
            level: -31.,
            room: 0.2,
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
            duck: 0.4,
            ..STRIP
        },
    );
    d.add(
        "keys",
        &keys,
        Strip {
            level: -21.5,
            duck: 0.2,
            plate: 0.25,
            echo: 0.08,
            ..STRIP
        },
    );
    d.add(
        "pads",
        &pads,
        Strip {
            level: -27.,
            duck: 0.3,
            plate: 0.4,
            ..STRIP
        },
    );
    d.add(
        "lead",
        &lead,
        Strip {
            level: -21.5,
            plate: 0.3,
            echo: 0.28,
            ..STRIP
        },
    );
    d.add(
        "brass",
        &brass,
        Strip {
            level: -24.,
            room: 0.2,
            plate: 0.2,
            ..STRIP
        },
    );
    d.add(
        "glass",
        &glass,
        Strip {
            level: -26.,
            plate: 0.5,
            echo: 0.5,
            pan: 0.2,
            ..STRIP
        },
    );
    (s, d, -12.5)
}
