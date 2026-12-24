//! Building blocks: oscillators, filters, envelopes and effects.
use std::f32::consts::{PI, TAU};

/// Everything runs at twice the final rate, so distortion does not alias.
pub const SR: f32 = 96_000.;
pub type Stereo = [Vec<f32>; 2];

pub fn hz(note: f32) -> f32 {
    440. * 2f32.powf((note - 69.) / 12.)
}
pub fn db(v: f32) -> f32 {
    10f32.powf(v / 20.)
}
pub fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761) | 1)
    }
    /// From -1 to 1.
    pub fn bi(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / 2_147_483_648. - 1.
    }
    /// From 0 to 1.
    pub fn uni(&mut self) -> f32 {
        self.bi() * 0.5 + 0.5
    }
}

/// Sawtooth and pulse without the harmonics that would fold back.
#[derive(Clone, Copy)]
pub struct Osc(pub f32);
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.
    } else if t > 1. - dt {
        let x = (t - 1.) / dt;
        x * x + x + x + 1.
    } else {
        0.
    }
}
impl Osc {
    pub fn saw(&mut self, f: f32) -> f32 {
        let dt = f / SR;
        self.0 = (self.0 + dt).fract();
        2. * self.0 - 1. - blep(self.0, dt)
    }
    pub fn pulse(&mut self, f: f32, width: f32) -> f32 {
        let dt = f / SR;
        self.0 = (self.0 + dt).fract();
        let t = self.0;
        (if t < width { 1. } else { -1. }) + blep(t, dt) - blep((t + 1. - width).fract(), dt) + 1.
            - 2. * width
    }
}

/// State-variable filter: low, band and high outputs. `damp` 2 is flat, 0.1 rings.
#[derive(Clone, Copy, Default)]
pub struct Svf(f32, f32);
impl Svf {
    pub fn run(&mut self, x: f32, g: f32, damp: f32) -> [f32; 3] {
        let high = (x - self.1 - (g + damp) * self.0) / (1. + g * (g + damp));
        let band = g * high + self.0;
        self.0 = g * high + band;
        let low = g * band + self.1;
        self.1 = g * band + low;
        [low, band, high]
    }
}
pub fn warp(f: f32) -> f32 {
    (PI * (f / SR).clamp(0.0001, 0.45)).tan()
}
/// Four-pole transistor ladder. `res` 4 is the edge of whistling.
#[derive(Clone, Copy, Default)]
pub struct Ladder([f32; 4], f32);
impl Ladder {
    pub fn run(&mut self, x: f32, f: f32, res: f32) -> f32 {
        let g = 1. - (-TAU * (f / SR).min(0.4)).exp();
        let fed = 0.5 * (self.0[3] + self.1);
        self.1 = self.0[3];
        // Some of the bass that resonance takes away is given back.
        let mut y = (x * (1. + res * 0.35) - res * fed).tanh();
        for s in &mut self.0 {
            *s += g * (y - *s);
            y = *s;
        }
        y
    }
}

/// Attack, decay, sustain and release, in seconds, for a key held for `len`.
#[derive(Clone, Copy)]
pub struct Env(pub f32, pub f32, pub f32, pub f32);
impl Env {
    pub fn at(self, t: f32, len: f32) -> f32 {
        let Self(a, d, s, r) = self;
        let held = |t: f32| {
            if t < a {
                (t / a).sqrt()
            } else {
                s + (1. - s) * (-(t - a) / (d * 0.4)).exp()
            }
        };
        if t < len {
            held(t)
        } else {
            held(len) * (-(t - len) / (r * 0.19)).exp()
        }
    }
}

/// Straight lines between points of (bar, value).
pub fn curve(points: &[(f32, f32)], at: f32) -> f32 {
    let next = points.partition_point(|p| p.0 <= at);
    if next == 0 {
        return points[0].1;
    }
    let a = points[next - 1];
    let Some(b) = points.get(next) else {
        return a.1;
    };
    mix(a.1, b.1, (at - a.0) / (b.0 - a.0))
}

struct Line(Vec<f32>, usize);
impl Line {
    fn new(seconds: f32) -> Self {
        Self(vec![0.; (seconds * SR) as usize + 4], 0)
    }
    fn push(&mut self, x: f32) {
        self.0[self.1] = x;
        self.1 = (self.1 + 1) % self.0.len();
    }
    /// The sample that went in `back` samples ago.
    fn tap(&self, back: f32) -> f32 {
        let n = self.0.len();
        let i = back as usize;
        let f = back - i as f32;
        let a = self.0[(self.1 + 2 * n - 1 - i) % n];
        let b = self.0[(self.1 + 2 * n - 2 - i) % n];
        a + (b - a) * f
    }
    fn end(&self) -> f32 {
        self.0[self.1]
    }
    fn allpass(&mut self, x: f32, k: f32) -> f32 {
        let old = self.end();
        let y = x - k * old;
        self.push(y);
        old + k * y
    }
}
/// A plate reverb after Dattorro. `decay` below 1, `size` 1 for a plate and less for a room.
pub fn plate(input: &Stereo, decay: f32, size: f32, damp: f32, low_cut: f32, pre: f32) -> Stereo {
    // Delay lengths of the published design, given for 29761 samples a second.
    let s = |n: f32| n / 29761.;
    let n = input[0].len();
    let mut out = [vec![0.; n], vec![0.; n]];
    let mut wait = Line::new(pre.max(0.0001));
    let mut diff: Vec<_> = [142., 107., 379., 277.]
        .iter()
        .map(|&d| Line::new(s(d)))
        .collect();
    let mut tank: Vec<[Line; 4]> = [[672., 4453., 1800., 3720.], [908., 4217., 2656., 3163.]]
        .iter()
        .map(|d| {
            [
                Line::new(s(d[0] * size) + 0.002),
                Line::new(s(d[1] * size)),
                Line::new(s(d[2] * size)),
                Line::new(s(d[3] * size)),
            ]
        })
        .collect();
    let mut soft = [0f32; 2];
    let mut feed = [0f32; 2];
    let (mut cut, mut top) = (Svf::default(), 0f32);
    let (g, k) = (warp(low_cut), 1. - (-TAU * damp / SR).exp());
    for i in 0..n {
        let x = (input[0][i] + input[1][i]) * 0.5;
        wait.push(x);
        let mut x = cut.run(wait.end(), g, 1.4)[2];
        top += (x - top) * 0.6;
        x = top;
        for (line, k) in diff.iter_mut().zip([0.75, 0.75, 0.625, 0.625]) {
            x = line.allpass(x, k);
        }
        let mut ends = [0.; 2];
        for (side, t) in tank.iter_mut().enumerate() {
            let y = x + decay * feed[1 - side];
            // A slow wander keeps the tail from ringing on one note.
            let wander = 1. + (TAU * (0.9 + 0.23 * side as f32) * i as f32 / SR).sin();
            let base = s([672., 908.][side] * size) * SR;
            let old = t[0].tap(base + wander * 24.);
            let v = y + 0.7 * old;
            t[0].push(v);
            let y = old - 0.7 * v;
            let far = t[1].end();
            t[1].push(y);
            soft[side] += (far - soft[side]) * k;
            let y = t[2].allpass(soft[side] * decay, 0.5);
            ends[side] = t[3].end();
            t[3].push(y);
        }
        feed = ends;
        let tap = |side: usize, line: usize, d: f32| tank[side][line].tap(s(d * size) * SR);
        out[0][i] = 0.6
            * (tap(1, 1, 266.) + tap(1, 1, 2974.) - tap(1, 2, 1913.) + tap(1, 3, 1996.)
                - tap(0, 1, 1990.)
                - tap(0, 2, 187.)
                - tap(0, 3, 1066.));
        out[1][i] = 0.6
            * (tap(0, 1, 353.) + tap(0, 1, 3627.) - tap(0, 2, 1228.) + tap(0, 3, 2673.)
                - tap(1, 1, 2111.)
                - tap(1, 2, 335.)
                - tap(1, 3, 121.));
    }
    out
}
/// Repeats that bounce between the ears and lose their lows and highs on the way.
pub fn echo(input: &Stereo, seconds: f32, again: f32, low: f32, high: f32) -> Stereo {
    let n = input[0].len();
    let mut out = [vec![0.; n], vec![0.; n]];
    let mut lines = [Line::new(seconds + 0.01), Line::new(seconds + 0.01)];
    let mut cuts = [Svf::default(); 4];
    let (a, b) = (warp(low), warp(high));
    for i in 0..n {
        // Tape never runs at quite the same speed.
        let flutter = 60. + 40. * (TAU * 0.37 * i as f32 / SR).sin();
        let back = seconds * SR + flutter - 60.;
        let [l, r] = [0, 1].map(|side| {
            let y = cuts[side].run(lines[side].tap(back), a, 1.4)[2];
            cuts[side + 2].run(y, b, 1.4)[0].tanh()
        });
        out[0][i] = l;
        out[1][i] = r;
        let x = (input[0][i] + input[1][i]) * 0.5;
        lines[0].push(x + r * again);
        lines[1].push(l * again + (input[1][i] - input[0][i]) * 0.25);
    }
    out
}
/// Two detuned copies, one for each ear.
pub fn chorus(b: &mut Stereo, depth: f32, rate: f32, wet: f32) {
    for (side, out) in b.iter_mut().enumerate() {
        let mut line = Line::new(0.03);
        for (i, x) in out.iter_mut().enumerate() {
            line.push(*x);
            let turn = TAU * (rate * i as f32 / SR + side as f32 * 0.25);
            let one = line.tap((0.009 + depth * turn.sin()) * SR);
            let two = line.tap((0.014 + depth * (turn * 1.31 + 2.).sin()) * SR);
            *x = *x * (1. - wet * 0.4) + (one - two * 0.6) * wet;
        }
    }
}
/// Bell or shelf filter by the usual cookbook formulas.
#[derive(Clone, Copy)]
pub enum Eq {
    Bell(f32, f32, f32),
    Low(f32, f32),
    High(f32, f32),
}
pub fn eq(b: &mut Stereo, kind: Eq) {
    let (f, gain, q) = match kind {
        Eq::Bell(f, g, q) => (f, g, q),
        Eq::Low(f, g) | Eq::High(f, g) => (f, g, 0.707),
    };
    let a = 10f32.powf(gain / 40.);
    let (sin, cos) = (TAU * f / SR).sin_cos();
    let al = sin / (2. * q);
    let r = 2. * a.sqrt() * al;
    let ([b0, b1, b2], [a0, a1, a2]) = match kind {
        Eq::Bell(..) => (
            [1. + al * a, -2. * cos, 1. - al * a],
            [1. + al / a, -2. * cos, 1. - al / a],
        ),
        Eq::Low(..) => (
            [
                a * (a + 1. - (a - 1.) * cos + r),
                2. * a * (a - 1. - (a + 1.) * cos),
                a * (a + 1. - (a - 1.) * cos - r),
            ],
            [
                a + 1. + (a - 1.) * cos + r,
                -2. * (a - 1. + (a + 1.) * cos),
                a + 1. + (a - 1.) * cos - r,
            ],
        ),
        Eq::High(..) => (
            [
                a * (a + 1. + (a - 1.) * cos + r),
                -2. * a * (a - 1. + (a + 1.) * cos),
                a * (a + 1. + (a - 1.) * cos - r),
            ],
            [
                a + 1. - (a - 1.) * cos + r,
                2. * (a - 1. - (a + 1.) * cos),
                a + 1. - (a - 1.) * cos - r,
            ],
        ),
    };
    for out in b {
        let (mut s1, mut s2) = (0f64, 0f64);
        for x in out {
            let i = *x as f64;
            let y = (b0 / a0) as f64 * i + s1;
            s1 = (b1 / a0) as f64 * i - (a1 / a0) as f64 * y + s2;
            s2 = (b2 / a0) as f64 * i - (a2 / a0) as f64 * y;
            *x = y as f32;
        }
    }
}
/// Twelve decibels an octave.
pub fn cut(b: &mut Stereo, f: f32, high: bool) {
    let g = warp(f);
    for out in b {
        let mut s = Svf::default();
        for x in out {
            *x = s.run(*x, g, 1.414)[if high { 0 } else { 2 }];
        }
    }
}
/// Bass in the middle: takes the difference between the ears away below `f`.
pub fn center(b: &mut Stereo, f: f32) {
    let g = warp(f);
    let mut s = [Svf::default(); 2];
    for i in 0..b[0].len() {
        let mid = (b[0][i] + b[1][i]) * 0.5;
        let side = s[0].run((b[0][i] - b[1][i]) * 0.5, g, 1.414)[2];
        let side = s[1].run(side, g, 1.414)[2];
        b[0][i] = mid + side;
        b[1][i] = mid - side;
    }
}
/// Warm distortion that keeps the level of quiet parts.
pub fn drive(b: &mut Stereo, amount: f32) {
    for out in b {
        for x in out {
            // Slightly uneven, like a tube.
            let y = *x * amount;
            *x = ((y + 0.12 * y * y / (1. + y.abs())).tanh()) / amount;
        }
    }
}
/// Bus compressor. Levels in decibels, times in seconds.
pub fn squeeze(b: &mut Stereo, above: f32, ratio: f32, attack: f32, release: f32, makeup: f32) {
    let k = |s: f32| 1. - (-1. / (s * SR)).exp();
    let (up, down, rms) = (k(attack), k(release), k(0.004));
    let (mut power, mut held) = (0f32, 0f32);
    let make = db(makeup);
    // The lowest bass does not push the rest down.
    let (mut s, g) = ([Svf::default(); 2], warp(90.));
    for i in 0..b[0].len() {
        let l = s[0].run(b[0][i], g, 1.4)[2];
        let r = s[1].run(b[1][i], g, 1.4)[2];
        power += ((l * l + r * r) * 0.5 - power) * rms;
        let over = 10. * power.max(1e-9).log10() - above;
        // Six decibels of soft knee.
        let over = if over < -3. {
            0.
        } else if over < 3. {
            (over + 3.).powi(2) / 12.
        } else {
            over
        };
        let want = over * (1. - 1. / ratio);
        held += (want - held) * if want > held { up } else { down };
        let gain = db(-held) * make;
        b[0][i] *= gain;
        b[1][i] *= gain;
    }
}
/// Nothing passes `ceiling`. Looks 3 ms ahead, so it turns down before a peak.
pub fn limit(b: &mut Stereo, ceiling: f32) {
    let look = (0.003 * SR) as usize;
    let n = b[0].len();
    let need: Vec<f32> = (0..n)
        .map(|i| (ceiling / b[0][i].abs().max(b[1][i].abs()).max(1e-6)).min(1.))
        .collect();
    // The smallest gain in the window ahead, then an average over the same window.
    let mut low = vec![1f32; n];
    let mut queue: std::collections::VecDeque<usize> = Default::default();
    for i in 0..n + look {
        if i < n {
            while queue.back().is_some_and(|&j| need[j] >= need[i]) {
                queue.pop_back();
            }
            queue.push_back(i);
        }
        if i >= look {
            while queue.front().is_some_and(|&j| j + look < i) {
                queue.pop_front();
            }
            low[i - look] = queue.front().map_or(1., |&j| need[j]);
        }
    }
    let back = 1. - (-1. / (0.09 * SR)).exp();
    let (mut held, mut sum) = (1f32, look as f64);
    let mut window: std::collections::VecDeque<f32> = vec![1.; look].into();
    for i in 0..n {
        held = if low[i] < held {
            low[i]
        } else {
            held + (low[i] - held) * back
        };
        sum += held as f64 - window.pop_front().unwrap_or(1.) as f64;
        window.push_back(held);
        let g = (sum / look as f64) as f32;
        b[0][i] *= g.min(1.);
        b[1][i] *= g.min(1.);
    }
}
/// Halves the sample rate with a long, steep filter.
pub fn halve(x: &[f32]) -> Vec<f32> {
    const N: usize = 95;
    let taps: Vec<f32> = (0..N)
        .map(|i| {
            let m = i as f32 - (N / 2) as f32;
            let fc = 0.232; // just under a quarter of the high rate
            let sinc = if m == 0. {
                2. * fc
            } else {
                (TAU * fc * m).sin() / (PI * m)
            };
            let w = i as f32 / (N - 1) as f32;
            sinc * (0.42 - 0.5 * (TAU * w).cos() + 0.08 * (2. * TAU * w).cos())
        })
        .collect();
    let whole: f32 = taps.iter().sum();
    (0..x.len() / 2)
        .map(|i| {
            let at = (2 * i + N / 2) as isize;
            let y: f32 = taps
                .iter()
                .enumerate()
                .map(|(j, t)| t * x.get((at - j as isize) as usize).copied().unwrap_or(0.))
                .sum();
            y / whole
        })
        .collect()
}
/// Loudness in LUFS by ITU-R BS.1770, with both gates.
pub fn loudness(b: &Stereo) -> f32 {
    let mut w = b.clone();
    eq(&mut w, Eq::High(1682., 4.));
    let g = warp(38.);
    for out in &mut w {
        let mut s = Svf::default();
        for x in out {
            *x = s.run(*x, g, 2.)[2];
        }
    }
    let (len, hop) = ((0.4 * SR) as usize, (0.1 * SR) as usize);
    let blocks: Vec<f32> = (0..w[0].len().saturating_sub(len) / hop)
        .map(|i| {
            w.iter()
                .map(|s| s[i * hop..i * hop + len].iter().map(|x| x * x).sum::<f32>() / len as f32)
                .sum()
        })
        .collect();
    let level = |p: f32| -0.691 + 10. * p.max(1e-12).log10();
    let mean = |floor: f32| {
        let v: Vec<f32> = blocks
            .iter()
            .copied()
            .filter(|&p| level(p) > floor)
            .collect();
        level(v.iter().sum::<f32>() / v.len().max(1) as f32)
    };
    mean(mean(-70.) - 10.)
}
