// Eight generated songs. Rust synthesizes every note as its own recording, with
// filters, plucked strings and detuned layers. Web Audio mixes them through a
// shared room, echo, sidechain and compressor on the audio thread.
use rumble_sim::TRACKS;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use web_sys::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum Inst {
    // Drums and textures
    Kick,
    Snare,
    Clap,
    Hat,
    Open,
    Ride,
    Shaker,
    Rim,
    Tom,
    Crash,
    Riser,
    Vinyl,
    // Bass
    Sub,
    Finger,
    Acid,
    Reese,
    Wobble,
    // Harmony and melody
    Rhodes,
    Stab,
    Pad,
    Organ,
    Chank,
    Pluck,
    Lead,
    Guitar,
}
use Inst::*;
/// `note` is a MIDI pitch, or an alternate take for drums. `var` is the length in
/// steps for single notes, the chord quality for chords and the kit for drums.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
struct Key {
    inst: Inst,
    note: u8,
    var: u8,
}
struct Note {
    key: Key,
    delay: f64,
    gain: f32,
    pan: f32,
}

const MINOR9: u8 = 0;
const MAJOR9: u8 = 1;
const NINTH: u8 = 2;
const MINOR: u8 = 3;
const MAJOR: u8 = 4;
const SUS: u8 = 5;
const CHORDS: [&[u8]; 6] = [
    &[0, 3, 7, 10, 14],
    &[0, 4, 7, 11, 14],
    &[0, 4, 7, 10, 14],
    &[0, 3, 7],
    &[0, 4, 7],
    &[0, 2, 7],
];
const HOUSE: u8 = 0;
const HARD: u8 = 1;
const DUSTY: u8 = 2;
const BREAK: u8 = 3;
const GATED: u8 = 4;

/// Drum lines give velocity 1-9 per sixteenth. Bass lines give intervals above the
/// chord root. Lead and arpeggio lines give scale degrees in hexadecimal.
struct Song {
    /// Loudness trim, so no song jumps out of the rotation.
    trim: f32,
    tonic: u8,
    scale: [u8; 7],
    chords: [(u8, u8); 4],
    /// Bars per chord.
    per: usize,
    swing: f64,
    kit: u8,
    kick: [&'static str; 2],
    snare: (Inst, &'static str),
    hat: &'static str,
    open: (Inst, &'static str),
    perc: (Inst, &'static str),
    bass: (Inst, [&'static str; 2]),
    comp: (Inst, &'static str),
    lead: (Inst, [&'static str; 4]),
    arp: (Inst, &'static str),
}
const AEOLIAN: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [u8; 7] = [0, 2, 3, 5, 7, 9, 10];
const SONGS: [Song; 8] = [
    // Voltage Run: rolling acid techno.
    Song {
        trim: 0.96,
        tonic: 41,
        scale: AEOLIAN,
        chords: [(0, MINOR9), (0, MINOR9), (8, MAJOR9), (10, SUS)],
        per: 2,
        swing: 0.04,
        kit: HOUSE,
        kick: ["9...9...9...9...", "9...9...9...9.3."],
        snare: (Clap, "....8.......8..."),
        hat: "3.5.3.5.3.5.3.54",
        open: (Open, "..7...7...7...7."),
        perc: (Shaker, "4253425342534253"),
        bass: (Acid, ["..00..08..0.3.0.", "..00..05..0.7.8."]),
        comp: (Stab, "...7..6....5...."),
        lead: (
            Lead,
            [
                "7.....6.4.......",
                "4...6...7...9...",
                "b.....9.7.......",
                "9...7...6...4...",
            ],
        ),
        arp: (Pluck, "7.9.b.9.7.4.9.b."),
    },
    // Freight Train: distorted warehouse techno.
    Song {
        trim: 0.8,
        tonic: 40,
        scale: [0, 1, 3, 5, 7, 8, 10],
        chords: [(0, MINOR), (0, MINOR), (1, MAJOR), (0, MINOR)],
        per: 4,
        swing: 0.,
        kit: HARD,
        kick: ["9...9...9...9...", "9...9...9..69..4"],
        snare: (Clap, "....7.......7..5"),
        hat: "4242424242424242",
        open: (Ride, "7.4.7.4.7.4.7.4."),
        perc: (Tom, "...5..4....5.4.."),
        bass: (Reese, ["0.......0.....0.", "0.....0...3....."]),
        comp: (Stab, "..6.....5..5...."),
        lead: (
            Acid,
            [
                "7.77.8.7..7.b.7.",
                "7.77.8.7..9.8.7.",
                "7.77.b.7..7.e.b.",
                "9.88.7.4..7.8.7.",
            ],
        ),
        arp: (Pluck, "7..7..7..7..8.7."),
    },
    // Night Shift: late-night boom bap with electric piano.
    Song {
        trim: 1.5,
        tonic: 38,
        scale: DORIAN,
        chords: [(0, MINOR9), (5, NINTH), (10, MAJOR9), (9, MINOR9)],
        per: 1,
        swing: 0.22,
        kit: DUSTY,
        kick: ["9......5..8.....", "9..4...5..8....6"],
        snare: (Snare, "....9..2....9.2."),
        hat: "6.4.6.4.6.436.4.",
        open: (Open, "..............4."),
        perc: (Rim, "...3.....3....3."),
        bass: (Finger, ["0......0..5.7...", "0..0...0..8.7.5."]),
        comp: (Rhodes, "8.........4....."),
        lead: (
            Guitar,
            [
                "....b.9.7.......",
                "......7.9.b...9.",
                "....e...b.9.7...",
                "........4.6.7...",
            ],
        ),
        arp: (Pluck, "......9.....b..."),
    },
    // Rust & Dust: desert stomp with slide guitar.
    Song {
        trim: 1.4,
        tonic: 40,
        scale: AEOLIAN,
        chords: [(0, MINOR), (3, MAJOR), (10, MAJOR), (5, MINOR)],
        per: 2,
        swing: 0.14,
        kit: DUSTY,
        kick: ["9.....7.9.......", "9.....7.9..7..5."],
        snare: (Clap, "....9.......9..3"),
        hat: "5..35..35..35..3",
        open: (Shaker, "6.436.436.436.43"),
        perc: (Tom, "..........4..5.6"),
        bass: (Finger, ["0.....0.8...7.5.", "0..0..0.5...7.8."]),
        comp: (Chank, "..7...6...7...6."),
        lead: (
            Guitar,
            [
                "7...9.b.....9.7.",
                "4...6.7.........",
                "b...c.b...9.7...",
                "9.7.6...4.......",
            ],
        ),
        arp: (Guitar, "0.4.7.4.9.7.4.2."),
    },
    // Mile High: drum and bass over open chords.
    Song {
        trim: 0.96,
        tonic: 45,
        scale: AEOLIAN,
        chords: [(8, MAJOR9), (10, SUS), (0, MINOR9), (3, MAJOR9)],
        per: 2,
        swing: 0.05,
        kit: BREAK,
        kick: ["9.........8.....", "9..5......8..4.."],
        snare: (Snare, "....9..2.2..9..3"),
        hat: "7.4.7.457.4.7.45",
        open: (Ride, "6...4...6...4..."),
        perc: (Shaker, "2.4.2.4.2.4.2.4."),
        bass: (Reese, ["0.........0.....", "0.....0...7..5.."]),
        comp: (Rhodes, "7..5......4....."),
        lead: (
            Lead,
            [
                "b.......9.......",
                "7.......9...b...",
                "e.......b.......",
                "9...b...7.......",
            ],
        ),
        arp: (Pluck, "7.b.e.b.9.b.7.9."),
    },
    // Neon Canyon: gated-snare synthwave.
    Song {
        trim: 1.,
        tonic: 45,
        scale: AEOLIAN,
        chords: [(0, MINOR), (8, MAJOR), (3, MAJOR), (10, MAJOR)],
        per: 2,
        swing: 0.,
        kit: GATED,
        kick: ["9.......9.......", "9.......9.6....."],
        snare: (Snare, "....9.......9..."),
        hat: "5.3.5.3.5.3.5.35",
        open: (Open, "......5.......5."),
        perc: (Tom, "............4.65"),
        bass: (Acid, ["0.0.0.0.0.0.0.8.", "0.0.0.8.0.0.5.8."]),
        comp: (Stab, "7.....5........."),
        lead: (
            Lead,
            [
                "7.....8.9.......",
                "b.......9...7...",
                "b.....c.b...9...",
                "8.......6.......",
            ],
        ),
        arp: (Pluck, "7.9.b.e.b.9.7.9."),
    },
    // Black Ice: half-time bass music.
    Song {
        trim: 0.88,
        tonic: 42,
        scale: AEOLIAN,
        chords: [(0, MINOR9), (0, MINOR9), (8, MAJOR9), (5, MINOR9)],
        per: 2,
        swing: 0.08,
        kit: BREAK,
        kick: ["9......6..7.....", "9..7......7..5.."],
        snare: (Snare, "........9......."),
        hat: "5.354.3.5.354.36",
        open: (Open, "......4.......5."),
        perc: (Rim, "...4..3....4.3.."),
        bass: (Wobble, ["0.......3...0...", "0.....0.7......."]),
        comp: (Rhodes, "6.........4....."),
        lead: (
            Pluck,
            [
                "b...9...7.......",
                "....7.9.b.......",
                "e...b...9.......",
                "....9.b.7.......",
            ],
        ),
        arp: (Pluck, "7..b..e..b..9..."),
    },
    // Front Range: funk house with organ and rhythm guitar.
    Song {
        trim: 1.02,
        tonic: 36,
        scale: DORIAN,
        chords: [(0, MINOR9), (5, NINTH), (0, MINOR9), (10, MAJOR9)],
        per: 2,
        swing: 0.12,
        kit: HOUSE,
        kick: ["9...9...9...9...", "9...9...9...9..4"],
        snare: (Clap, "....8.......8..2"),
        hat: "4.364.364.364.36",
        open: (Open, "..7...7...7...7."),
        perc: (Shaker, "5353535353535353"),
        bass: (Finger, ["0..0..8.0..7..5.", "0..0..8.7.5.3.0."]),
        comp: (Chank, "..64..6.4..6..4."),
        lead: (
            Organ,
            [
                "7..7..9.........",
                "b..9..7.....6...",
                "7..7..9...b.....",
                "e..b..9.........",
            ],
        ),
        arp: (Pluck, "..9...b...7...9."),
    },
];

fn digit(line: &str, step: usize) -> Option<u8> {
    (line.as_bytes()[step] as char)
        .to_digit(16)
        .map(|v| v as u8)
}
/// Steps from this note to the next one in its line.
fn length(line: &str, step: usize) -> u8 {
    (step + 1..16)
        .find(|&i| digit(line, i).is_some())
        .unwrap_or(16) as u8
        - step as u8
}
fn chance(n: usize, salt: usize) -> f32 {
    let mut x = (n as u32 ^ (salt as u32).wrapping_mul(2654435761)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(3266489917);
    ((x ^ (x >> 16)) >> 8) as f32 / 16777216.
}
const BARS: usize = 64;
// One entry per eight bars. Layers enter and leave so the loop has a shape.
#[derive(Clone, Copy)]
struct Section(&'static str);
const FORM: [Section; 8] = [
    Section("kick hat bass comp"),
    Section("kick snare hat open bass comp arp"),
    Section("kick snare hat open perc bass comp lead"),
    Section("kick snare hat open perc bass comp arp pad"),
    Section("pad arp comp"),
    Section("kick snare hat open perc bass comp lead pad"),
    Section("kick snare hat open perc bass comp lead arp"),
    Section("kick snare hat perc bass pad"),
];
/// Every note that starts on one sixteenth of the 64-bar form.
fn notes(track: usize, step: usize) -> Vec<Note> {
    let song = &SONGS[track % SONGS.len()];
    let step = step % (BARS * 16);
    let (bar, n) = (step / 16, step % 16);
    let form = FORM[bar / 8].0;
    let on = |layer: &str| form.split(' ').any(|x| x == layer);
    let turn = bar % 8 == 7;
    let mut out = vec![];
    let mut add = |inst: Inst, note: u8, var: u8, gain: f32, pan: f32| {
        // Players drift by a few milliseconds and never repeat a velocity. Kicks lead.
        let salt = inst as usize;
        let loose = if inst == Kick {
            0.
        } else {
            0.007 * chance(step, salt + 40)
        };
        out.push(Note {
            key: Key { inst, note, var },
            delay: loose as f64,
            gain: gain * (0.86 + 0.14 * chance(step, salt)),
            pan,
        });
    };
    let vel = |line: &str| digit(line, n).map(|v| (v as f32 / 9.).powf(1.35));
    let take = (step * 7 / 3 % 4) as u8;

    if on("kick") && !(turn && n >= 14) {
        if let Some(v) = vel(song.kick[bar % 2]) {
            add(Kick, 0, song.kit, v, 0.);
        }
    }
    if on("snare") {
        if let Some(v) = vel(song.snare.1) {
            add(song.snare.0, take, song.kit, v, 0.02);
        } else if turn && n >= 12 {
            add(
                Snare,
                take,
                song.kit,
                0.22 + (n - 12) as f32 * 0.13,
                n as f32 * 0.1 - 1.35,
            );
        }
    }
    if on("hat") {
        if let Some(v) = vel(song.hat) {
            add(Hat, take, song.kit, v, 0.22);
        }
    }
    if on("open") {
        if let Some(v) = vel(song.open.1) {
            add(song.open.0, take, song.kit, v, 0.3);
        }
    }
    if on("perc") {
        if let Some(v) = vel(song.perc.1) {
            let note = if song.perc.0 == Tom {
                song.tonic + [0, 5, 7, 3][n % 4]
            } else {
                take
            };
            add(song.perc.0, note, song.kit, v, -0.34);
        }
    }
    if n == 0 && bar % 8 == 0 && bar > 0 && on("kick") {
        add(Crash, 0, 0, 0.75, -0.2);
    }
    if bar == 38 && n == 0 {
        add(Riser, 0, 0, 0.8, 0.);
    }
    if song.kit == DUSTY && n == 0 {
        add(Vinyl, (bar % 2) as u8, 0, 1., 0.);
    }

    let (root, quality) = song.chords[bar / song.per % 4];
    if on("bass") {
        let line = song.bass.1[bar % 2];
        if let Some(v) = digit(line, n) {
            let mut low = song.tonic + root;
            // Keep roots in one low register so the line does not leap about.
            while low > 45 {
                low -= 12;
            }
            let interval = match v {
                3 => CHORDS[quality as usize][1],
                5 => 7,
                7 => 10,
                8 => 12,
                _ => 0,
            };
            let len = length(line, n).min(8);
            add(
                song.bass.0,
                low + interval,
                len,
                0.8 + 0.2 * (n % 4 == 0) as u8 as f32,
                0.,
            );
            if matches!(song.bass.0, Reese | Wobble) {
                add(Sub, low, len, 0.8, 0.);
            }
        }
    }
    let mut harmony = song.tonic + root;
    while harmony < 48 {
        harmony += 12;
    }
    if on("comp") {
        if let Some(v) = vel(song.comp.1) {
            add(song.comp.0, harmony, quality, v, -0.12);
        }
    }
    if on("pad") && n == 0 && bar % song.per.min(2) == 0 {
        add(Pad, harmony, quality, 0.8, 0.);
    }
    let pitch = |degree: u8, base: u8| base + song.scale[degree as usize % 7] + degree / 7 * 12;
    let mut middle = song.tonic;
    while middle < 50 {
        middle += 12;
    }
    if on("lead") {
        let line = song.lead.1[bar % 4];
        if let Some(d) = digit(line, n) {
            let base = if song.lead.0 == Acid {
                middle - 12
            } else {
                middle
            };
            add(
                song.lead.0,
                pitch(d, base),
                length(line, n).min(8),
                0.85,
                0.1,
            );
        }
    }
    if on("arp") {
        // Fold in different notes on alternate bars, so the pattern keeps moving.
        let line = song.arp.1;
        if let Some(d) = digit(line, n) {
            let d = if bar % 4 == 3 { (d + 2).min(14) } else { d };
            let side = if n % 4 < 2 { -0.5 } else { 0.5 };
            add(song.arp.0, pitch(d, middle), 2, 0.6, side);
        }
    }
    out
}
/// Every distinct recording a song needs.
fn kit(track: usize) -> Vec<Key> {
    let mut keys: Vec<_> = (0..BARS * 16)
        .flat_map(|step| notes(track, step))
        .map(|n| n.key)
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 8388608. - 1.
    }
}
/// Band-limited sawtooth.
struct Saw(f32);
impl Saw {
    fn next(&mut self, step: f32) -> f32 {
        self.0 = (self.0 + step).fract();
        let t = self.0;
        let blep = if t < step {
            let x = t / step;
            x + x - x * x - 1.
        } else if t > 1. - step {
            let x = (t - 1.) / step;
            x * x + x + x + 1.
        } else {
            0.
        };
        2. * t - 1. - blep
    }
}
/// State-variable filter. Returns low, band and high outputs.
#[derive(Default)]
struct Filter {
    a: f32,
    b: f32,
    g: f32,
}
impl Filter {
    fn tune(&mut self, hz: f32, rate: f32) {
        self.g = (PI * (hz / rate).min(0.45)).tan();
    }
    fn run(&mut self, x: f32, damp: f32) -> [f32; 3] {
        let g = self.g;
        let high = (x - self.b - (g + damp) * self.a) / (1. + g * (g + damp));
        let band = g * high + self.a;
        self.a = g * high + band;
        let low = g * band + self.b;
        self.b = g * band + low;
        [low, band, high]
    }
}
fn hz(note: f32) -> f32 {
    440. * 2f32.powf((note - 69.) / 12.)
}
/// Plucked string: a tuned delay line that loses its highs on every pass.
fn string(out: &mut [f32], rate: f32, pitch: f32, bright: f32, seconds: f32, seed: u32) {
    let period = rate / pitch;
    let size = period as usize + 2;
    let mut rng = Rng(seed);
    let mut soft = 0.;
    // The pick position notches some harmonics, as on a real string.
    let raw: Vec<f32> = (0..size)
        .map(|_| {
            soft += (rng.next() - soft) * bright;
            soft
        })
        .collect();
    let pick = (size as f32 * 0.17) as usize;
    let mut line: Vec<f32> = (0..size)
        .map(|i| raw[i] - 0.8 * raw[(i + size - pick) % size])
        .collect();
    let keep = 0.001f32.powf(1. / (pitch * seconds));
    let blend = 0.35 + 0.6 * bright;
    let (mut last, mut write) = (0., 0usize);
    // The averaging filter adds its own fraction of a sample to the loop.
    let delay = (period - (1. - blend)).max(2.);
    for x in out {
        let at = write as f32 + size as f32 - delay;
        let (i, f) = (at as usize, at.fract());
        let y = line[i % size] * (1. - f) + line[(i + 1) % size] * f;
        last = y * blend + last * (1. - blend);
        line[write] = last * keep;
        write = (write + 1) % size;
        *x += y;
    }
}
struct Sound {
    rate: f32,
    sides: Vec<Vec<f32>>,
}
/// Synthesize one recording. `six` is the length of a sixteenth in seconds.
fn render(key: Key, six: f32, rate: f32) -> Sound {
    let Key { inst, note, var } = key;
    // Dark sounds need no highs, so half the sample rate halves their cost.
    let rate = if matches!(inst, Pad | Sub | Rhodes) {
        rate / 2.
    } else {
        rate
    };
    let held = var as f32 * six;
    let seconds = match inst {
        Kick => 0.42,
        Snare => 0.34,
        Clap => 0.3,
        Hat => 0.09,
        Open => 0.34,
        Ride => 0.8,
        Shaker => 0.1,
        Rim => 0.08,
        Tom => 0.42,
        Crash => 2.2,
        Riser => six * 32.,
        Vinyl => six * 16.,
        Sub | Finger | Acid | Reese | Wobble => held + 0.05,
        Rhodes => (six * 14.).min(2.),
        Stab => 0.42,
        Pad => six * 32. + 0.5,
        Organ => held.min(six * 3.) + 0.06,
        Chank => 0.15,
        Pluck => 0.4,
        Lead => held + 0.16,
        Guitar => held.max(0.35) + 0.3,
    };
    let len = (seconds * rate) as usize;
    let stereo = matches!(
        inst,
        Reese | Rhodes | Stab | Pad | Lead | Crash | Riser | Chank | Vinyl
    );
    let mut sides = vec![vec![0f32; len]; if stereo { 2 } else { 1 }];
    let pitch = hz(note as f32);
    // Voice the chord inside one octave so changes move by small steps.
    let chord: Vec<f32> = if matches!(inst, Rhodes | Stab | Pad | Chank) {
        let mut v: Vec<u8> = CHORDS[var as usize]
            .iter()
            .map(|i| {
                let mut p = note + i;
                while p > 67 {
                    p -= 12;
                }
                p
            })
            .collect();
        v.sort();
        v.iter().map(|&p| p as f32).collect()
    } else {
        vec![]
    };
    for (side, out) in sides.iter_mut().enumerate() {
        let lean = side as f32 * 2. - 1.;
        let mut rng = Rng(9173 + note as u32 * 7919 + side as u32 * 104729 + inst as u32 * 31);
        let mut f = Filter::default();
        let mut f2 = Filter::default();
        let mut phase = [0f32; 6];
        let dt = 1. / rate;
        let env = |t: f32, k: f32| (-k * t).exp();
        match inst {
            Kick => {
                let (base, sweep, fall, decay, drive) = match var {
                    HARD => (47., 230., 34., 7.5, 4.5),
                    DUSTY => (57., 90., 26., 11., 1.9),
                    BREAK => (55., 170., 44., 13., 2.4),
                    _ => (48., 190., 36., 8.5, 2.),
                };
                f.tune(if var == DUSTY { 1700. } else { 5200. }, rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    phase[0] += (base + sweep * env(t, fall)) * dt;
                    let body = (TAU * phase[0]).sin() * env(t, decay);
                    let click = f.run(rng.next(), 1.)[0] * env(t, 210.) * 0.7;
                    *x = ((body + click) * drive).tanh();
                }
            }
            Snare => {
                let (tone, ring, tail, bright) = match var {
                    DUSTY => (176., 24., 19., 2600.),
                    BREAK => (214., 27., 17., 4300.),
                    GATED => (168., 15., 4., 2900.),
                    _ => (190., 26., 20., 3400.),
                };
                f.tune(bright * (1. + 0.05 * note as f32), rate);
                f2.tune(380., rate);
                let mut held = 0.;
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    let bend = 1. + 0.35 * env(t, 70.);
                    phase[0] += tone * bend * dt;
                    phase[1] += tone * 1.78 * bend * dt;
                    let shell = ((TAU * phase[0]).sin() + 0.55 * (TAU * phase[1]).sin())
                        * env(t, ring)
                        * 0.75;
                    let [low, band, _] = f.run(rng.next(), 0.9);
                    let wires = f2.run(low * 0.4 + band, 1.)[2] * env(t, tail);
                    let gate = if var == GATED && t > 0.21 {
                        env(t - 0.21, 90.)
                    } else {
                        1.
                    };
                    let hit = ((shell + wires * 1.2 + rng.next() * env(t, 260.) * 0.5) * 1.6)
                        .tanh()
                        * gate;
                    // Old samplers ran at a low rate. Holding values adds their grit.
                    if var != DUSTY || i % 3 == 0 {
                        held = hit;
                    }
                    *x = held;
                }
            }
            Clap => {
                f.tune(1250. + 60. * note as f32, rate);
                f2.tune(700., rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    // Several hands land just apart, followed by the room.
                    let hands: f32 = [0., 0.0105, 0.0212, 0.0305]
                        .iter()
                        .filter(|&&at| t >= at)
                        .map(|at| env(t - at, 230.))
                        .sum();
                    let room = if t > 0.03 { env(t - 0.03, 17.) } else { 0. };
                    let n = f.run(rng.next(), 0.65)[1];
                    *x = (f2.run(n, 1.)[2] * (hands + room * 0.7) * 2.).tanh();
                }
            }
            Hat | Open | Ride | Crash => {
                let decay = match inst {
                    Hat => 62. - 6. * note as f32,
                    Open => 11.,
                    Ride => 6.,
                    _ => 2.2,
                };
                f.tune(if inst == Ride { 5200. } else { 7600. }, rate);
                f2.tune(if inst == Crash { 3600. } else { 6400. }, rate);
                let wide = 1. + lean * 0.013;
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    let mut metal = 0.;
                    for (p, ratio) in phase.iter_mut().zip([2.05, 3.08, 3.69, 5.22, 7.86, 8.18]) {
                        *p = (*p + 187. * ratio * wide * dt).fract();
                        metal += if *p < 0.5 { 0.17 } else { -0.17 };
                    }
                    let grain = rng.next();
                    let mix = if inst == Ride {
                        metal * 1.4 + grain * 0.15
                    } else {
                        metal * 0.6 + grain * 0.6
                    };
                    let [_, band, high] = f.run(mix, 0.8);
                    let y = f2.run(band * 0.5 + high, 1.)[2];
                    let ping = if inst == Ride { env(t, 60.) } else { 0. };
                    *x = y * (env(t, decay) + ping) * (t * 2500.).min(1.);
                }
            }
            Shaker => {
                f.tune(6100. + 300. * note as f32, rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let u = i as f32 / len as f32;
                    *x = f.run(rng.next(), 0.7)[1] * (u * PI).sin().powi(2) * (1. - u);
                }
            }
            Rim => {
                f.tune(1900. + 80. * note as f32, rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    let wood = (TAU * 520. * t).sin() * 0.6 + (TAU * 1710. * t).sin();
                    *x = (wood + f.run(rng.next(), 0.3)[1]) * env(t, 75.);
                }
            }
            Tom => {
                f.tune(900., rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    phase[0] += pitch * (1. + 0.7 * env(t, 26.)) * dt;
                    let skin = f.run(rng.next(), 1.)[0] * env(t, 45.) * 0.6;
                    *x = ((TAU * phase[0]).sin() * env(t, 9.) * 1.5 + skin).tanh();
                }
            }
            Riser => {
                for (i, x) in out.iter_mut().enumerate() {
                    let u = i as f32 / len as f32;
                    if i % 16 == 0 {
                        f.tune(300. * 24f32.powf(u), rate);
                    }
                    *x = f.run(rng.next(), 0.35)[1] * u * u;
                }
            }
            Vinyl => {
                f.tune(1300., rate);
                let mut pop = 0.;
                for x in out.iter_mut() {
                    if rng.next() > 0.99968 {
                        pop = rng.next();
                    }
                    pop *= 0.86;
                    *x = pop * 0.8 + f.run(rng.next(), 1.)[0] * 0.05;
                }
            }
            Sub => {
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    let w = TAU * pitch * t;
                    *x = ((w.sin() + 0.16 * (2. * w).sin()) * 1.4).tanh() * (t * 160.).min(1.);
                }
            }
            Finger => {
                string(out, rate, pitch, 0.24, 2.4, 77 + note as u32);
                f.tune(1500., rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    let weight = (TAU * pitch * t).sin() * 0.3 * env(t, 3.);
                    *x = ((f.run(*x, 0.8)[0] + weight) * 2.2).tanh();
                }
            }
            Acid => {
                let mut saw = Saw(0.);
                // Accent the higher notes. The filter snaps open and closes.
                let open = 900. + 130. * (note % 12) as f32;
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    if i % 8 == 0 {
                        f.tune(190. + pitch + open * env(t, 15.), rate);
                    }
                    let y = f.run(saw.next(pitch * dt), 0.3)[0];
                    *x = (y * 1.7).tanh() * (t * 500.).min(1.);
                }
            }
            Reese | Wobble => {
                let mut saws = [Saw(0.13), Saw(0.57), Saw(0.81)];
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    if i % 8 == 0 {
                        let sweep = if inst == Reese {
                            420. + 330. * (TAU * 0.43 * t + lean * 0.6).sin() + 500. * env(t, 9.)
                        } else {
                            // The wobble doubles speed halfway through the note.
                            let steps = if t < held * 0.5 { 2. } else { 1. };
                            let u = 0.5 - 0.5 * (TAU * t / (six * steps)).cos();
                            150. + 1900. * u * u
                        };
                        f.tune(sweep, rate);
                    }
                    let y: f32 = saws
                        .iter_mut()
                        .zip([-0.0065, 0.0008, 0.0072])
                        .map(|(s, d)| s.next(pitch * (1. + d * (1. + lean * 0.12)) * dt))
                        .sum();
                    *x = (f.run(y * 0.6, 0.62)[0] * 2.1).tanh() * (t * 260.).min(1.);
                }
            }
            Rhodes => {
                for (j, &p) in chord.iter().enumerate() {
                    // Roll the hand across the keys and mistune each tine a little.
                    let begin = j as f32 * 0.009;
                    let w = TAU * hz(p + 0.05 * rng.next());
                    let spread = 1. + lean * (j as f32 - 2.) * 0.13;
                    for (i, x) in out.iter_mut().enumerate() {
                        let t = i as f32 * dt - begin;
                        if t < 0. {
                            continue;
                        }
                        let bark = (1.5 * env(t, 5.) + 0.22) * (w * t).sin();
                        let tine = 0.2 * env(t, 26.) * (w * 13.96 * t).sin();
                        let tremolo = 1. + lean * 0.2 * (TAU * 4.6 * t).sin();
                        *x += (w * t + bark + tine).sin()
                            * env(t, 1.7)
                            * (t * 500.).min(1.)
                            * spread
                            * tremolo;
                    }
                }
            }
            Stab | Pad | Lead | Pluck => {
                let single = [note as f32];
                let list: &[f32] = if chord.is_empty() { &single } else { &chord };
                let tones: Vec<f32> = list.iter().map(|&p| hz(p)).collect();
                let mut saws: Vec<_> = (0..tones.len() * 2)
                    .map(|_| Saw(rng.next().abs().min(0.99)))
                    .collect();
                let detune = match inst {
                    Pluck => 0.002,
                    Lead => 0.0045,
                    _ => 0.0062,
                };
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    if i % 8 == 0 {
                        f.tune(
                            match inst {
                                Stab => 380. + 3300. * env(t, 13.),
                                Pad => 520. + 900. * (1. - env(t, 0.8)),
                                Pluck => 500. + 4600. * env(t, 21.),
                                _ => 1500. + 1700. * env(t, 5.),
                            },
                            rate,
                        );
                    }
                    let vibrato = if inst == Lead {
                        1. + 0.005 * ((t - 0.16) * 4.).clamp(0., 1.) * (TAU * 5.3 * t).sin()
                    } else {
                        1.
                    };
                    let mut y = 0.;
                    for (j, pair) in saws.chunks_exact_mut(2).enumerate() {
                        let step = tones[j] * vibrato * dt;
                        // Each ear gets its own detuning, which is what sounds wide.
                        y += pair[0].next(step * (1. + detune * (1. + lean * 0.4)))
                            + pair[1].next(step * (1. - detune * (1. - lean * 0.4)));
                    }
                    let level = match inst {
                        Stab => env(t, 7.),
                        Pluck => env(t, 9.),
                        Pad => (t * 2.2).min(1.) * ((seconds - t) * 2.).min(1.),
                        _ => {
                            (t * 90.).min(1.)
                                * if t > held {
                                    env(t - held, 26.)
                                } else {
                                    0.75 + 0.25 * env(t, 6.)
                                }
                        }
                    };
                    *x = f.run(y, 0.75)[0] * level;
                }
            }
            Organ => {
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    let w = TAU * pitch * t + 0.05 * (TAU * 6.4 * t).sin();
                    let bars = (0.5 * w).sin() * 0.6
                        + w.sin()
                        + (1.5 * w).sin() * 0.55
                        + (2. * w).sin() * 0.4
                        + (4. * w).sin() * 0.14;
                    *x = (bars * 0.7 + rng.next() * env(t, 300.) * 0.4).tanh() * (t * 400.).min(1.);
                }
            }
            Chank => {
                for (j, &p) in chord.iter().enumerate() {
                    let begin = ((j as f32 * 0.0045 + side as f32 * 0.003) * rate) as usize;
                    let seed = 311 + j as u32 * 97 + side as u32 * 13;
                    string(&mut out[begin..], rate, hz(p + 12.), 0.8, 0.55, seed);
                }
                f.tune(1900., rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let [low, band, _] = f.run(*x, 0.9);
                    *x = (low * 0.35 + band) * env(i as f32 * dt, 15.);
                }
            }
            Guitar => {
                string(out, rate, pitch, 0.62, 3.2, 1201 + note as u32);
                f.tune(2700., rate);
                f2.tune(210., rate);
                for (i, x) in out.iter_mut().enumerate() {
                    let t = i as f32 * dt;
                    // A small amp: drive, speaker roll-off and a wooden body.
                    let y = (*x * 1.5).tanh();
                    let damp = if t > held.max(0.35) {
                        env(t - held.max(0.35), 14.)
                    } else {
                        1.
                    };
                    *x = (f.run(y, 0.9)[0] + 0.3 * f2.run(y, 0.6)[1]) * damp;
                }
            }
        }
    }
    let peak = sides
        .iter()
        .flatten()
        .fold(0.0001f32, |a, x| a.max(x.abs()));
    let fade = (rate * 0.006) as usize;
    for out in &mut sides {
        for (i, x) in out.iter_mut().enumerate() {
            *x *= 0.9 / peak * ((len - 1 - i) as f32 / fade as f32).min(1.);
        }
    }
    Sound { rate, sides }
}
fn level(inst: Inst) -> f32 {
    match inst {
        Kick => 0.95,
        Snare => 0.7,
        Clap => 0.6,
        Hat => 0.4,
        Open => 0.38,
        Ride => 0.28,
        Shaker => 0.22,
        Rim => 0.22,
        Tom => 0.34,
        Crash => 0.36,
        Riser => 0.16,
        Vinyl => 0.05,
        Sub => 0.5,
        Finger => 0.52,
        Acid => 0.36,
        Reese => 0.3,
        Wobble => 0.38,
        Rhodes => 0.36,
        Stab => 0.3,
        Pad => 0.2,
        Organ => 0.24,
        Chank => 0.3,
        Pluck => 0.2,
        Lead => 0.2,
        Guitar => 0.3,
    }
}

struct Tape {
    buffer: AudioBuffer,
}
pub struct Deck {
    sounds: HashMap<Key, Tape>,
    pending: Vec<Key>,
    /// Drums, bass and instruments, in that order.
    buses: [GainNode; 3],
    pump: GainNode,
    tone: BiquadFilterNode,
    echo: DelayNode,
    out: GainNode,
    track: usize,
    next: f64,
    step: usize,
    level: f32,
}
fn gain(ctx: &BaseAudioContext, v: f32) -> Result<GainNode, wasm_bindgen::JsValue> {
    let g = ctx.create_gain()?;
    g.gain().set_value(v);
    Ok(g)
}
/// Decaying stereo noise that darkens with time, used as the shared room.
fn room(ctx: &BaseAudioContext) -> Result<AudioBuffer, wasm_bindgen::JsValue> {
    let rate = ctx.sample_rate();
    let len = (rate * 1.7) as usize;
    let buffer = ctx.create_buffer(2, len as u32, rate)?;
    for side in 0..2 {
        let mut rng = Rng(4021 + side as u32 * 977);
        let mut soft = 0.;
        let data: Vec<f32> = (0..len)
            .map(|i| {
                let t = i as f32 / rate;
                soft += (rng.next() - soft) * (0.75 * (-2.2 * t).exp() + 0.06);
                soft * (-3.6 * t).exp() * (t * 90.).min(1.)
            })
            .collect();
        buffer.copy_to_channel(&data, side)?;
    }
    Ok(buffer)
}
impl Deck {
    pub fn new(ctx: &BaseAudioContext, to: &AudioNode) -> Result<Self, wasm_bindgen::JsValue> {
        let out = gain(ctx, 0.)?;
        out.connect_with_audio_node(to)?;
        // Gentle compression glues the parts into one mix.
        let glue = ctx.create_dynamics_compressor()?;
        glue.threshold().set_value(-15.);
        glue.knee().set_value(12.);
        glue.ratio().set_value(3.);
        glue.attack().set_value(0.012);
        glue.release().set_value(0.16);
        glue.connect_with_audio_node(&out)?;
        // Bass and instruments duck under each kick.
        let pump = gain(ctx, 1.)?;
        pump.connect_with_audio_node(&glue)?;
        let tone = ctx.create_biquad_filter()?;
        tone.set_type(BiquadFilterType::Lowpass);
        tone.frequency().set_value(16000.);
        tone.connect_with_audio_node(&pump)?;

        let buses = [gain(ctx, 1.)?, gain(ctx, 1.)?, gain(ctx, 1.)?];
        buses[0].connect_with_audio_node(&glue)?;
        buses[1].connect_with_audio_node(&pump)?;
        buses[2].connect_with_audio_node(&tone)?;

        let reverb = ctx.create_convolver()?;
        reverb.set_buffer(Some(&room(ctx)?));
        reverb.connect_with_audio_node(&pump)?;
        let echo = ctx.create_delay_with_max_delay_time(1.5)?;
        let dark = ctx.create_biquad_filter()?;
        dark.set_type(BiquadFilterType::Lowpass);
        dark.frequency().set_value(2400.);
        let again = gain(ctx, 0.36)?;
        echo.connect_with_audio_node(&dark)?;
        dark.connect_with_audio_node(&again)?;
        again.connect_with_audio_node(&echo)?;
        dark.connect_with_audio_node(&pump)?;
        dark.connect_with_audio_node(&reverb)?;
        for (from, amount, node) in [
            (&buses[0], 0.09, reverb.as_ref() as &AudioNode),
            (&buses[2], 0.3, reverb.as_ref()),
            (&buses[2], 0.2, echo.as_ref()),
        ] {
            let send = gain(ctx, amount)?;
            from.connect_with_audio_node(&send)?;
            send.connect_with_audio_node(node)?;
        }
        Ok(Self {
            sounds: HashMap::new(),
            pending: vec![],
            buses,
            pump,
            tone,
            echo,
            out,
            track: usize::MAX,
            next: 0.,
            step: 0,
            level: 0.,
        })
    }
    fn load(&mut self, ctx: &BaseAudioContext, key: Key, six: f32) {
        let sound = render(key, six, ctx.sample_rate());
        let (sides, len) = (sound.sides.len() as u32, sound.sides[0].len() as u32);
        let Ok(buffer) = ctx.create_buffer(sides, len, sound.rate) else {
            return;
        };
        for (i, side) in sound.sides.iter().enumerate() {
            let _ = buffer.copy_to_channel(side, i as i32);
        }
        self.sounds.insert(key, Tape { buffer });
    }
    fn play(
        &self,
        ctx: &BaseAudioContext,
        note: &Note,
        at: f64,
    ) -> Result<(), wasm_bindgen::JsValue> {
        let Some(tape) = self.sounds.get(&note.key) else {
            return Ok(());
        };
        let inst = note.key.inst;
        let source = ctx.create_buffer_source()?;
        source.set_buffer(Some(&tape.buffer));
        let volume = gain(ctx, note.gain * level(inst))?;
        source.connect_with_audio_node(&volume)?;
        let bus = &self.buses[if inst <= Vinyl {
            0
        } else if inst <= Wobble {
            1
        } else {
            2
        }];
        if note.pan == 0. {
            volume.connect_with_audio_node(bus)?;
        } else {
            let pan = ctx.create_stereo_panner()?;
            pan.pan().set_value(note.pan);
            volume.connect_with_audio_node(&pan)?;
            pan.connect_with_audio_node(bus)?;
        }
        if inst == Kick {
            let duck = self.pump.gain();
            duck.set_target_at_time(1. - 0.55 * note.gain, at, 0.004)?;
            duck.set_target_at_time(1., at + 0.045, 0.085)?;
        }
        source.start_with_when(at)
    }
    /// Call often. Prepares recordings in short slices, then keeps notes queued ahead.
    pub fn schedule(
        &mut self,
        ctx: &BaseAudioContext,
        track: usize,
        mute: bool,
        pause: bool,
        clock: impl Fn() -> f32,
    ) {
        let track = track % SONGS.len();
        let now = ctx.current_time();
        let level = match (mute, pause) {
            (true, _) => 0.,
            (_, true) => 0.13,
            _ => 0.22,
        } * SONGS[track].trim;
        if self.level != level {
            let _ = self.out.gain().set_target_at_time(level, now, 0.04);
            self.level = level;
        }
        let six = 15. / TRACKS[track].1 as f64;
        if self.track != track {
            self.track = track;
            self.step = 0;
            self.sounds.clear();
            self.pending = kit(track);
            let _ = self
                .echo
                .delay_time()
                .set_target_at_time(six as f32 * 3., now, 0.01);
        }
        if !self.pending.is_empty() {
            let begin = clock();
            while clock() - begin < 0.004 {
                let Some(key) = self.pending.pop() else { break };
                self.load(ctx, key, six as f32);
            }
            if !self.pending.is_empty() {
                return;
            }
        }
        if self.next < now {
            self.next = now + 0.04;
        }
        self.advance(ctx, now + 0.4, mute);
    }
    fn advance(&mut self, ctx: &BaseAudioContext, until: f64, mute: bool) {
        let song = &SONGS[self.track];
        let six = 15. / TRACKS[self.track].1 as f64;
        while self.next < until {
            let late = if self.step % 2 == 1 { song.swing } else { 0. };
            let at = self.next + six * late;
            if self.step % 16 == 0 {
                // Close the filter for the breakdown, then open it into the drop.
                let bar = self.step / 16 % BARS;
                let hz = match bar {
                    32..=39 => 700. * 1.5f32.powi(bar as i32 - 32),
                    0..=7 => 5000.,
                    _ => 16000.,
                };
                let _ = self.tone.frequency().set_target_at_time(hz, at, 0.5);
            }
            if !mute {
                for note in notes(self.track, self.step) {
                    let _ = self.play(ctx, &note, at + note.delay);
                }
            }
            self.next += six;
            self.step += 1;
        }
    }
}

/// Render part of a song offline for listening tests. Built only with
/// `--features preview`.
#[cfg(feature = "preview")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn preview(track: usize, bar: usize, seconds: f64) -> OfflineAudioContext {
    let ctx = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(
        2,
        (seconds * 44100.) as u32,
        44100.,
    )
    .unwrap();
    let mut deck = Deck::new(&ctx, &ctx.destination()).unwrap();
    let begin = crate::now();
    let mut slowest = (0f32, None);
    let keys = kit(track);
    deck.track = track;
    deck.step = bar * 16;
    let six = 15. / TRACKS[track].1 as f32;
    for &key in &keys {
        let t = crate::now();
        deck.load(&ctx, key, six);
        let cost = crate::now() - t;
        if cost > slowest.0 {
            slowest = (cost, Some(key));
        }
    }
    console::log_1(
        &format!(
            "{} {} sounds {:.0} ms, slowest {:?} {:.1} ms",
            TRACKS[track].0,
            keys.len(),
            (crate::now() - begin) * 1000.,
            slowest.1,
            slowest.0 * 1000.
        )
        .into(),
    );
    deck.echo.delay_time().set_value(six * 3.);
    deck.out.gain().set_value(0.22 * SONGS[track].trim);
    deck.advance(&ctx, seconds, false);
    ctx
}

#[test]
fn every_song_is_well_formed() {
    assert_eq!(SONGS.len(), TRACKS.len());
    for song in &SONGS {
        let lines = song
            .kick
            .iter()
            .chain(&song.bass.1)
            .chain(&song.lead.1)
            .chain([
                &song.snare.1,
                &song.hat,
                &song.open.1,
                &song.perc.1,
                &song.comp.1,
                &song.arp.1,
            ]);
        for line in lines {
            assert_eq!(line.len(), 16, "{line}");
        }
    }
}
#[test]
fn music_samples_are_finite() {
    let mut tested = std::collections::HashSet::new();
    for (track, song) in TRACKS.iter().enumerate() {
        for key in kit(track) {
            // Shared drums repeat between songs. Render each once.
            if key.inst < Sub && !tested.insert(key) {
                continue;
            }
            let sound = render(key, 15. / song.1 as f32, 44100.);
            for side in &sound.sides {
                assert!(side.iter().all(|s| s.abs() <= 0.901), "{key:?}");
                let power = side.iter().map(|s| s * s).sum::<f32>() / side.len() as f32;
                assert!(power.sqrt() > 0.004, "{key:?} is almost silent: {power}");
            }
        }
    }
}
#[test]
fn strings_play_in_tune() {
    for note in [36u8, 45, 57, 69] {
        let mut out = vec![0.; 44100];
        string(&mut out, 44100., hz(note as f32), 0.6, 3., 5);
        // Correlate against nearby pitches once the pick noise has gone.
        let power = |f: f32| {
            let (mut a, mut b) = (0., 0.);
            for (i, x) in out[8000..40000].iter().enumerate() {
                let (s, c) = (TAU * f * i as f32 / 44100.).sin_cos();
                a += x * s;
                b += x * c;
            }
            a.hypot(b)
        };
        let best = (-40..=40)
            .max_by(|&a, &b| {
                let at = |cents: i32| power(hz(note as f32 + cents as f32 / 100.));
                at(a).total_cmp(&at(b))
            })
            .unwrap();
        assert!(best.abs() <= 8, "note {note} is {best} cents out");
    }
}
#[test]
fn songs_change_across_the_form() {
    for track in 0..SONGS.len() {
        let bar = |b: usize| -> Vec<Key> {
            (0..16)
                .flat_map(|n| notes(track, b * 16 + n))
                .map(|n| n.key)
                .collect()
        };
        assert_ne!(bar(0), bar(16));
        assert_ne!(bar(16), bar(24));
        assert!(!bar(33).iter().any(|k| k.inst == Kick), "breakdown");
        assert!(bar(40).iter().any(|k| k.inst == Kick), "drop");
    }
}
