//! The sequencer, the mixing desk and mastering.
use crate::dsp::*;
use crate::synth::Note;

pub struct Song {
    pub bpm: f32,
    /// How late every second sixteenth is, in sixteenths. 0.33 is a triplet.
    pub swing: f32,
    /// Bars that are written but left off the record, so a match starts with a groove.
    pub skip: usize,
    /// Bars before the loop, with the skipped ones, and the bars that repeat after them.
    pub intro: usize,
    pub bars: usize,
    pub r: Rng,
}
/// A stretch of silence after the last bar that is rendered to let sounds ring out.
const AFTER: usize = 1;
impl Song {
    pub fn six(&self) -> f32 {
        15. / self.bpm
    }
    pub fn len(&self) -> usize {
        ((self.intro + self.bars + AFTER) as f32 * 16. * self.six() * SR) as usize
    }
    pub fn tape(&self) -> Stereo {
        [vec![0.; self.len()], vec![0.; self.len()]]
    }
    /// Every bar on the tape with the bar of the arrangement it plays.
    pub fn order(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let (intro, bars) = (self.intro, self.bars);
        (0..intro + bars + AFTER).map(move |b| (b, if b < intro + bars { b } else { b - bars }))
    }
    /// Seconds from the start. Swing bends the time between every two sixteenths.
    pub fn at(&self, bar: usize, step: f32) -> f64 {
        let pair = (step / 2.).floor() * 2.;
        let x = step - pair;
        let x = if x < 1. {
            x * (1. + self.swing)
        } else {
            1. + self.swing + (x - 1.) * (1. - self.swing)
        };
        (bar as f64 * 16. + (pair + x) as f64) * 15. / self.bpm as f64
    }
    /// Place in the arrangement, in bars, of a sample on the tape.
    pub fn pos(&self, i: usize) -> f32 {
        let bar = i as f32 / (SR * self.six() * 16.);
        let end = (self.intro + self.bars) as f32;
        if bar < end {
            bar
        } else {
            bar - self.bars as f32
        }
    }
    /// Plays a drum line. `line` picks sixteen steps for a bar of the arrangement:
    /// 1 to 9 is how hard, anything else is silence.
    pub fn beat(
        &mut self,
        line: impl Fn(usize) -> &'static str,
        mut hit: impl FnMut(f64, f32, usize, &mut Rng),
    ) {
        for (bar, a) in self.order() {
            let line = line(a);
            assert!(line.is_empty() || line.len() == 16, "{line}");
            for (step, c) in line.chars().enumerate() {
                if let Some(v) = c.to_digit(10) {
                    let vel = (v as f32 / 9.).powf(1.25) * (1. + 0.09 * self.r.bi());
                    let late = 0.0016 * (1. + self.r.bi()) as f64;
                    hit(self.at(bar, step as f32) + late, vel, step, &mut self.r);
                }
            }
        }
    }
    /// A line whose length does not fit the bar, so it keeps shifting against the beat.
    pub fn cycle(
        &mut self,
        on: impl Fn(usize) -> bool,
        line: &str,
        mut hit: impl FnMut(f64, f32, usize, &mut Rng),
    ) {
        let line = line.as_bytes();
        for (bar, a) in self.order() {
            for step in 0..16 {
                let n = (a * 16 + step) % line.len();
                if let (true, Some(v)) = (on(a), (line[n] as char).to_digit(10)) {
                    let vel = (v as f32 / 9.).powf(1.25) * (1. + 0.1 * self.r.bi());
                    hit(self.at(bar, step as f32), vel, n, &mut self.r);
                }
            }
        }
    }
    /// Plays a written line. `part` picks the line for a bar of the arrangement.
    pub fn play<'a>(
        &mut self,
        part: impl Fn(usize) -> Option<&'a Riff>,
        mut voice: impl FnMut(Note, usize, &mut Rng),
    ) {
        for (bar, a) in self.order() {
            let Some(riff) = part(a) else { continue };
            for n in &riff.0[a % riff.0.len()] {
                let start = self.at(bar, n.step);
                let end = self.at(bar, n.step + n.len);
                let mut note = Note::new(
                    start + 0.0015 * (1. + self.r.bi()) as f64,
                    (end - start) as f32 * 0.96,
                    n.pitch,
                    (n.vel * (1. + 0.06 * self.r.bi())).min(1.),
                );
                note.from = n.from;
                voice(note, a, &mut self.r);
            }
        }
    }
    /// Plays chords in a rhythm: digits strike, dashes hold.
    pub fn comp<'a>(
        &mut self,
        part: impl Fn(usize) -> Option<(&'static str, &'a [f32])>,
        mut voice: impl FnMut(Note, usize, usize, &mut Rng),
    ) {
        for (bar, a) in self.order() {
            let Some((line, chord)) = part(a) else {
                continue;
            };
            assert_eq!(line.len(), 16, "{line}");
            let b = line.as_bytes();
            for step in 0..16 {
                let Some(v) = (b[step] as char).to_digit(10) else {
                    continue;
                };
                let hold = b[step + 1..].iter().take_while(|c| **c == b'-').count();
                let start = self.at(bar, step as f32);
                let end = self.at(bar, (step + 1 + hold) as f32);
                for (i, &pitch) in chord.iter().enumerate() {
                    // Fingers do not land together.
                    let late = i as f64 * 0.0022 + 0.002 * (1. + self.r.bi()) as f64;
                    let vel = v as f32 / 9. * (1. + 0.08 * self.r.bi());
                    let note = Note::new(start + late, (end - start) as f32, pitch, vel.min(1.));
                    voice(note, a, i, &mut self.r);
                }
            }
        }
    }
    /// Turns the knob of a ladder filter by a curve in hertz.
    pub fn filter(&self, b: &mut Stereo, points: &[(f32, f32)], res: f32) {
        let points: Vec<_> = points.iter().map(|p| (p.0, p.1.log2())).collect();
        let mut f = [Ladder::default(); 2];
        let mut hz = 0.;
        for i in 0..b[0].len() {
            if i % 64 == 0 {
                hz = curve(&points, self.pos(i)).exp2();
            }
            for s in 0..2 {
                b[s][i] = f[s].run(b[s][i] * 0.5, hz, res) * 2.;
            }
        }
    }
}
/// Is bar `a` in one of these stretches?
pub fn on(a: usize, spans: &[(usize, usize)]) -> bool {
    spans.iter().any(|s| (s.0..s.1).contains(&a))
}

#[derive(Debug)]
pub struct Written {
    step: f32,
    len: f32,
    pitch: f32,
    vel: f32,
    from: Option<f32>,
}
/// A melody written as text, one list of notes per bar.
/// `Eb2/3` is a note three sixteenths long and `r/2` a rest. `!` is loud, `,` soft and
/// a leading `~` slides from the note before. Bars end with `|`.
pub struct Riff(Vec<Vec<Written>>);
impl Riff {
    pub fn new(text: &str) -> Self {
        let mut last = None;
        Self(
            text.split('|')
                .map(|bar| {
                    let mut step = 0.;
                    let mut out = vec![];
                    for word in bar.split_whitespace() {
                        let (name, rest) = word.split_once('/').unwrap_or((word, "1"));
                        let vel = match rest.chars().last() {
                            Some('!') => 1.,
                            Some(',') => 0.55,
                            _ => 0.8,
                        };
                        let len: f32 = rest.trim_end_matches(['!', ',']).parse().unwrap();
                        if name != "r" {
                            let slide = name.starts_with('~');
                            let p = pitch(name.trim_start_matches('~'));
                            out.push(Written {
                                step,
                                len,
                                pitch: p,
                                vel,
                                from: last.filter(|_| slide),
                            });
                            last = Some(p);
                        }
                        step += len;
                    }
                    assert_eq!(step, 16., "{bar}");
                    out
                })
                .collect(),
        )
    }
}
fn pitch(name: &str) -> f32 {
    let b = name.as_bytes();
    let base = [9, 11, 0, 2, 4, 5, 7][(b[0] - b'A') as usize];
    let (shift, octave) = match b[1] {
        b'#' => (1, &name[2..]),
        b'b' => (-1, &name[2..]),
        _ => (0, &name[1..]),
    };
    (base + shift + (octave.parse::<i32>().unwrap() + 1) * 12) as f32
}
/// Pitches of a chord written as `"Bb3 D4 F4"`.
pub fn chord(text: &str) -> Vec<f32> {
    text.split_whitespace().map(pitch).collect()
}

/// How one tape goes into the mix. Sends are relative to its level.
#[derive(Clone, Copy)]
pub struct Strip {
    /// Loudness in LUFS while it plays.
    pub level: f32,
    pub pan: f32,
    /// How far each kick pushes it down, 0 to 1.
    pub duck: f32,
    pub room: f32,
    pub plate: f32,
    pub echo: f32,
}
pub const STRIP: Strip = Strip {
    level: -20.,
    pan: 0.,
    duck: 0.,
    room: 0.,
    plate: 0.,
    echo: 0.,
};
/// Settings of the effects a whole song shares.
#[derive(Clone, Copy)]
pub struct Space {
    pub plate: f32,
    pub damp: f32,
    /// Length of an echo in sixteenths, and how much of it repeats.
    pub echo: f32,
    pub again: f32,
    pub echo_high: f32,
    pub pump: f32,
}
pub const SPACE: Space = Space {
    plate: 0.72,
    damp: 5200.,
    echo: 3.,
    again: 0.45,
    echo_high: 3200.,
    pump: 0.13,
};
pub struct Desk {
    sum: Stereo,
    room: Stereo,
    plate: Stereo,
    echo: Stereo,
    duck: Vec<f32>,
    space: Space,
    six: f32,
    pub log: String,
}
impl Desk {
    /// `kicks`: when the kick plays and how hard.
    pub fn new(s: &Song, space: Space, kicks: &[(f64, f32)]) -> Self {
        let mut duck = vec![0f32; s.len()];
        for &(at, vel) in kicks {
            let start = (at * SR as f64) as usize;
            for i in 0..(space.pump * 4. * SR) as usize {
                let Some(d) = duck.get_mut(start + i) else {
                    break;
                };
                let t = i as f32 / SR;
                let fall = (t / 0.004).min(1.);
                let k = fall / (1. + ((t - 0.012).max(0.) / space.pump * 1.9).powi(3));
                *d = d.max(k * vel.min(1.));
            }
        }
        Self {
            sum: s.tape(),
            room: s.tape(),
            plate: s.tape(),
            echo: s.tape(),
            duck,
            space,
            six: s.six(),
            log: String::new(),
        }
    }
    pub fn add(&mut self, name: &str, b: &Stereo, s: Strip) {
        let now = loudness(b);
        self.log += &format!("{name} {now:.0}>{:.0}  ", s.level);
        // For listening to one instrument at a time.
        if let Ok(dir) = std::env::var("TUNES_PARTS") {
            crate::save(b, &format!("{dir}/{name}.wav"));
        }
        if now < -90. {
            return;
        }
        let k = db(s.level - now);
        let a = (s.pan + 1.) * std::f32::consts::FRAC_PI_4;
        let ears = [a.cos() * 1.414 * k, a.sin() * 1.414 * k];
        for e in 0..2 {
            for i in 0..b[e].len() {
                let x = b[e][i] * ears[e] * (1. - s.duck * self.duck[i]);
                self.sum[e][i] += x;
                self.room[e][i] += x * s.room;
                self.plate[e][i] += x * s.plate;
                self.echo[e][i] += x * s.echo;
            }
        }
    }
    /// Mixes the effects back in and masters the song to `target` LUFS.
    pub fn master(self, target: f32) -> Stereo {
        let Self {
            mut sum,
            room,
            mut plate,
            echo: sent,
            duck,
            space,
            six,
            ..
        } = self;
        let mut back = echo(&sent, space.echo * six, space.again, 260., space.echo_high);
        for e in 0..2 {
            for i in 0..sum[0].len() {
                plate[e][i] += back[e][i] * 0.3;
            }
        }
        let small = crate::dsp::plate(&room, 0.42, 0.34, 6800., 180., 0.004);
        let big = crate::dsp::plate(&plate, space.plate, 1.15, space.damp, 240., 0.021);
        for e in 0..2 {
            for i in 0..sum[0].len() {
                let push = 1. - 0.45 * duck[i];
                back[e][i] *= push;
                sum[e][i] += small[e][i] + (big[e][i] + back[e][i]) * push;
            }
        }
        cut(&mut sum, 27., false);
        center(&mut sum, 125.);
        // A little narrower, so nothing disappears on the one speaker of a phone.
        for i in 0..sum[0].len() {
            let side = (sum[0][i] - sum[1][i]) * 0.11;
            sum[0][i] -= side;
            sum[1][i] += side;
        }
        // Same drive into the bus compressor for every song.
        let k = db(-16. - loudness(&sum));
        gain(&mut sum, k);
        squeeze(&mut sum, -20., 2., 0.022, 0.16, 1.5);
        drive(&mut sum, 1.15);
        // Less rumble, and some presence for phones and laptops.
        eq(&mut sum, Eq::Low(75., -1.5));
        eq(&mut sum, Eq::High(1300., 3.));
        let k = db(target - loudness(&sum));
        gain(&mut sum, k);
        limit(&mut sum, db(-2.4));
        sum
    }
}
pub fn gain(b: &mut Stereo, k: f32) {
    b.iter_mut().flatten().for_each(|x| *x *= k);
}
/// Lowers the sample rate and the number of bits, like the samplers of the time.
pub fn crush(b: &mut Stereo, rate: f32, bits: f32) {
    let step = rate / SR;
    let q = bits.exp2() * 0.5;
    for out in b {
        let (mut phase, mut held) = (1f32, 0f32);
        for x in out {
            phase += step;
            if phase >= 1. {
                phase -= 1.;
                held = (*x * q).round() / q;
            }
            *x = held;
        }
    }
}
#[test]
fn riffs_are_read_right() {
    let r = Riff::new("C4/4! r/4 ~Eb4/8, | F#1/16");
    assert_eq!(r.0.len(), 2);
    let slid = &r.0[0][1];
    assert_eq!((slid.step, slid.pitch, slid.from), (8., 63., Some(60.)));
    assert_eq!(r.0[1][0].pitch, 30.);
    assert_eq!(chord("A4 Bb3"), [69., 58.]);
}
#[test]
fn swing_moves_only_the_second_sixteenth() {
    let s = Song {
        bpm: 120.,
        swing: 0.2,
        skip: 0,
        intro: 1,
        bars: 2,
        r: Rng::new(1),
    };
    assert!((s.at(1, 0.) - 2.).abs() < 1e-6);
    assert!((s.at(1, 1.) - 2.15).abs() < 1e-6);
    assert!((s.at(1, 2.) - 2.25).abs() < 1e-6);
    assert_eq!(s.order().last(), Some((3, 1)));
}
