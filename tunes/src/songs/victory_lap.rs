//! Victory Lap: afro house for the moment the boss hits the floor. It starts with everything
//! playing, because nobody waits for a build-up after a win.
use super::*;
use crate::synth::*;

pub fn make() -> (Song, Desk, f32) {
    let mut s = Song {
        bpm: 122.,
        swing: 0.12,
        skip: 0,
        intro: 4,
        bars: 32,
        r: Rng::new(77),
    };
    // 0 fanfare, 4 groove and marimba, 12 the horns sing, 20 drums and voices, 24 all of it.
    let open = |a| on(a, &[(20, 23)]);
    let (kick, hits) = kicks(&mut s, K909, |a| match a {
        a if open(a) => "9.......7.......",
        23 => "9...9...9.9.9999",
        a if a % 8 == 3 => "9...9...9...9.6.",
        _ => "9...9...9...9...",
    });
    let mut claps = s.tape();
    s.beat(
        |a| match a {
            a if open(a) => "",
            23 => "....8...8.8.8888",
            a if a % 4 == 3 => "....8.......8..5",
            _ => "....8.......8...",
        },
        |at, v, _, r| clap(&mut claps, at, 1., 0.09, v, r),
    );
    // Hands on skins: a low answer to every high call.
    let mut skins = s.tape();
    s.beat(
        |a| {
            [
                "7..5..7...5.7.57",
                "7..5..7..75.7...",
                "7..5..7...5.7.57",
                "7..5.77..75.7777",
            ][a % 4]
        },
        |at, v, step, r| {
            let tune = [4., 4., -1., -1., -5., -1., 4., 2.][step / 2];
            hit(&mut skins, at, CONGA, tune, v, 0.35, r);
        },
    );
    s.beat(
        |a| ["....6.......6.4.", "....6..4....6..."][a % 2],
        |at, v, _, r| hit(&mut skins, at, SLAP, 0., v, -0.25, r),
    );
    let mut toms = s.tape();
    s.beat(
        |a| match a {
            a if open(a) => ["8..8..8...8.8...", "8..8..8.8.8.8.88"][a % 2],
            a if a % 4 == 3 => "...6..6...7.8.88",
            _ => "...6..6.......6.",
        },
        |at, v, step, r| {
            let tune = [0., 0., 3., -4., -4., 0., 3., -5.][step / 2];
            hit(&mut toms, at, TOM, tune, v, step as f32 / 10. - 0.7, r);
        },
    );
    // The bell holds the pattern everybody else leans on.
    let mut bell = s.tape();
    s.beat(
        |_| "8..6..8.6..6.6..",
        |at, v, _, r| {
            hit(&mut bell, at, BELL, 3., v, 0.5, r);
            hit(&mut bell, at, BLOCK, 0., v * 0.5, -0.5, r);
        },
    );
    let mut shake = s.tape();
    let six = s.six();
    s.beat(
        |_| "7354735473547365",
        |at, v, _, r| shaker(&mut shake, at, six * 0.95, v, -0.3, r),
    );
    let top = hats(
        &mut s,
        [HAT, OPEN],
        |_| "",
        |a| if open(a) { "" } else { "..7...7...7...7." },
    );
    let noise = arrivals(&mut s, &[0, 4, 12, 24], &[12, 24]);

    // Up from B minor to a bright D, and A to lift it round again.
    let chords = [
        chord("F#3 B3 D4 A4"),
        chord("G3 B3 D4 A4"),
        chord("F#3 A3 D4 E4"),
        chord("E3 A3 C#4 E4"),
    ];
    let low = Riff::new(
        "B1/3! r/3 B1/2 r/1 D2/1 r/2 B1/2 A1/2 |
         G1/3! r/3 G1/2 r/1 B1/1 r/2 G1/2 A1/2 |
         D2/3! r/3 D2/2 r/1 F#2/1 r/2 D2/2 E2/2 |
         A1/3! r/3 A1/2 r/1 C#2/1 r/2 E2/2 ~A1/2",
    );
    let mut bass = s.tape();
    s.play(
        |a| (!open(a)).then_some(&low),
        |n, _, r| {
            fm(&mut bass, n, &FM_BASS, r);
            let deep = Note {
                vel: n.vel * 0.7,
                ..n
            };
            sub(&mut bass, deep, 0.35);
        },
    );
    drive(&mut bass, 1.6);

    // Wooden keys run in threes over the four of the kick.
    let run = Riff::new(
        "B4/1! D5/1, F#5/1 B4/1! D5/1, A5/1 B4/1! D5/1, F#5/1 B4/1! D5/1, A5/1 F#5/1! D5/1, E5/1 D5/1 |
         B4/1! D5/1, G5/1 B4/1! D5/1, A5/1 B4/1! D5/1, G5/1 B4/1! D5/1, B5/1 A5/1! G5/1, D5/1 E5/1 |
         A4/1! D5/1, F#5/1 A4/1! D5/1, A5/1 A4/1! D5/1, F#5/1 A4/1! D5/1, D6/1 A5/1! F#5/1, E5/1 D5/1 |
         A4/1! C#5/1, E5/1 A4/1! C#5/1, A5/1 A4/1! C#5/1, E5/1 A4/1! C#5/1, B5/1 A5/1! E5/1, C#5/1 E5/1",
    );
    let mut keys = s.tape();
    s.play(|_| Some(&run), |n, _, r| fm(&mut keys, n, &KALIMBA, r));
    let mut stabs = s.tape();
    s.comp(
        |a| {
            let line = match a {
                0..4 | 24..36 => "7-.7-.7-..7-.7-.",
                a if open(a) => return None,
                _ => "..7-..7-..7-..7-",
            };
            Some((line, &chords[a % 4][..]))
        },
        |n, _, _, r| piano(&mut stabs, n, 0.7, r),
    );

    // Horns: a call everyone can shout along with.
    let call = Riff::new(
        "D5/3! r/1 D5/1 E5/1 F#5/4! r/2 E5/1 D5/1 r/2 |
         B4/3! r/1 B4/1 D5/1 G5/4! r/2 F#5/2 E5/2 |
         F#5/3! r/1 F#5/1 G5/1 A5/6! r/1 F#5/1 A5/2 |
         B5/2! A5/2 F#5/2 E5/2! r/2 C#5/2 E5/4!",
    );
    let mut horns = s.tape();
    s.play(
        |a| on(a, &[(0, 4), (12, 20), (24, 36)]).then_some(&call),
        |n, a, r| {
            // The section grows: a player and an octave, then thirds within D major.
            let third = match n.pitch.round() as i32 % 12 {
                1 | 6 | 11 => -4.,
                _ => -3.,
            };
            let parts: &[(f32, f32)] = match a {
                12..16 => &[(0., 0.9), (-12., 0.6)],
                _ => &[(0., 0.9), (-12., 0.7), (third, 0.5), (12., 0.25)],
            };
            for &(up, k) in parts {
                let n = Note {
                    pitch: n.pitch + up,
                    vel: n.vel * k,
                    ..n
                };
                fm(&mut horns, n, &FM_BRASS, r);
            }
        },
    );
    drive(&mut horns, 1.4);

    // A choir of soft saws behind it all, alone with the drums for four bars.
    let mut choir = s.tape();
    s.comp(
        |a| (on(a, &[(0, 4), (12, 36)])).then(|| ("7---------------", &chords[a % 4][..])),
        |n, _, i, r| {
            let voice = Analog {
                pulse: 0.2,
                sub: 0.,
                detune: 15.,
                cutoff: 900.,
                sweep: 1.1,
                res: 0.5,
                filter: Env(0.25, 1.5, 0.7, 0.4),
                amp: Env(0.12, 1.5, 0.9, 0.45),
                wide: 1.7,
            };
            let up = if i < 2 { 12. } else { 0. };
            let n = Note {
                pitch: n.pitch + up,
                ..n
            };
            analog(&mut choir, n, &voice, 1., r);
        },
    );
    chorus(&mut choir, 0.0026, 0.5, 0.7);
    cut(&mut choir, 220., false);

    let mut d = Desk::new(&s, SPACE, &hits);
    let mut add = |name: &str, b: &Stereo, level: f32, duck: f32, wet: [f32; 3], pan: f32| {
        d.add(
            name,
            b,
            Strip {
                level,
                pan,
                duck,
                room: wet[0],
                plate: wet[1],
                echo: wet[2],
            },
        );
    };
    add("kick", &kick, -16.5, 0., [0.02, 0., 0.], 0.);
    add("clap", &claps, -22., 0., [0.3, 0.2, 0.], 0.);
    add("skins", &skins, -21.5, 0.15, [0.3, 0.08, 0.], 0.);
    add("toms", &toms, -22., 0.2, [0.35, 0.1, 0.], 0.);
    add("bell", &bell, -30., 0.1, [0.2, 0.15, 0.1], 0.);
    add("shaker", &shake, -29., 0.25, [0.05, 0., 0.], 0.);
    add("hats", &top, -29., 0.2, [0.06, 0., 0.], 0.);
    add("noise", &noise, -31., 0., [0., 0.4, 0.], 0.);
    add("bass", &bass, -18., 0.55, [0., 0., 0.], 0.);
    add("keys", &keys, -23., 0.2, [0.15, 0.2, 0.3], -0.2);
    add("piano", &stabs, -23., 0.35, [0.15, 0.2, 0.1], 0.15);
    add("horns", &horns, -20., 0.15, [0.2, 0.3, 0.12], 0.05);
    add("choir", &choir, -25.5, 0.5, [0., 0.45, 0.], 0.);
    (s, d, -12.)
}
