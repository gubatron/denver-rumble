//! Pitched voices: FM, analog, piano, organ, electric piano and plucked strings.
use crate::drums::put;
use crate::dsp::*;
use std::f32::consts::{PI, TAU};

/// One operator of an FM chip: frequency ratio, level, and envelope.
#[derive(Clone, Copy)]
pub struct Op(pub f32, pub f32, pub Env);
/// Four operators in the ways the 16-bit chips connected them.
#[derive(Clone, Copy)]
pub struct Fm {
    pub ops: [Op; 4],
    pub feedback: f32,
    /// 0: one chain of four. 1: two pairs. 2: three into one. 3: one pair and two sines.
    pub wires: u8,
    /// Vibrato depth in semitones after a moment, and drift between the ears.
    pub vibrato: f32,
    pub wide: f32,
    /// How much a soft note loses its edge.
    pub touch: f32,
}
#[derive(Clone, Copy)]
pub struct Note {
    pub at: f64,
    pub len: f32,
    pub pitch: f32,
    pub vel: f32,
    /// Slides here from this pitch.
    pub from: Option<f32>,
}
impl Note {
    pub fn new(at: f64, len: f32, pitch: f32, vel: f32) -> Self {
        Self {
            at,
            len,
            pitch,
            vel,
            from: None,
        }
    }
    fn glide(&self, t: f32) -> f32 {
        self.from
            .map_or(0., |f| (f - self.pitch) * (-t / 0.028).exp())
    }
}
pub fn fm(out: &mut Stereo, n: Note, v: &Fm, r: &mut Rng) {
    let tail = v.ops.iter().map(|o| o.2.3).fold(0f32, f32::max);
    let edge = 1. - v.touch * (1. - n.vel);
    let drift = 0.02 * r.bi();
    let mut p = [[0f32; 4]; 2];
    let mut last = [[0f32; 2]; 2];
    put(out, n.at, n.len + tail, |t| {
        let wave = v.vibrato * ((t - 0.18) * 5.).clamp(0., 1.) * (TAU * 5.6 * t).sin();
        let base = hz(n.pitch + drift + wave + n.glide(t));
        let e: [f32; 4] = std::array::from_fn(|i| v.ops[i].1 * v.ops[i].2.at(t, n.len));
        let ear = |s: usize, p: &mut [f32; 4], last: &mut [f32; 2]| {
            let base = base * (1. + v.wide * 0.0012 * (s as f32 * 2. - 1.));
            for (p, o) in p.iter_mut().zip(&v.ops) {
                *p = (*p + base * o.0 / SR).fract();
            }
            let sin = |i: usize, m: f32| (TAU * p[i] + m).sin() * e[i];
            let a = sin(0, (last[0] + last[1]) * 0.5 * v.feedback) * edge;
            *last = [last[1], a];
            match v.wires {
                0 => sin(3, sin(2, sin(1, a) * edge) * edge),
                1 => sin(1, a) + sin(3, sin(2, 0.) * edge),
                2 => sin(3, a + sin(1, 0.) * edge + sin(2, 0.) * edge),
                _ => sin(1, a) + sin(2, 0.) + sin(3, 0.),
            }
        };
        let [pl, pr] = &mut p;
        let [ll, lr] = &mut last;
        let l = ear(0, pl, ll);
        let r = if v.wide == 0. { l } else { ear(1, pr, lr) };
        [l * n.vel * 0.5, r * n.vel * 0.5]
    });
}
const fn op(ratio: f32, level: f32, a: f32, d: f32, s: f32, r: f32) -> Op {
    Op(ratio, level, Env(a, d, s, r))
}
/// Round and hard at once: the bass of a 16-bit street brawl.
pub const FM_BASS: Fm = Fm {
    ops: [
        op(1., 2.6, 0.001, 0.16, 0.18, 0.05),
        op(1., 1., 0.001, 0.5, 0.62, 0.05),
        op(3., 1.5, 0.001, 0.07, 0.02, 0.05),
        op(1., 0.75, 0.001, 0.35, 0.4, 0.05),
    ],
    feedback: 0.9,
    wires: 1,
    vibrato: 0.,
    wide: 0.,
    touch: 0.6,
};
/// Slapped: a bright knock, then a hollow body.
pub const FM_SLAP: Fm = Fm {
    ops: [
        op(2., 3.4, 0.001, 0.07, 0.1, 0.04),
        op(1., 1., 0.001, 0.4, 0.45, 0.05),
        op(7., 1.9, 0.001, 0.03, 0., 0.03),
        op(1., 0.6, 0.001, 0.22, 0.3, 0.05),
    ],
    feedback: 0.5,
    wires: 1,
    vibrato: 0.,
    wide: 0.,
    touch: 0.8,
};
pub const FM_BRASS: Fm = Fm {
    ops: [
        op(1., 2.1, 0.035, 0.4, 0.62, 0.12),
        op(1., 0.9, 0.012, 0.5, 0.8, 0.14),
        op(1.003, 1.5, 0.05, 0.5, 0.6, 0.12),
        op(2., 0.45, 0.018, 0.4, 0.7, 0.14),
    ],
    feedback: 0.7,
    wires: 1,
    vibrato: 0.05,
    wide: 1.6,
    touch: 0.7,
};
pub const FM_BELL: Fm = Fm {
    ops: [
        op(3.5, 1.7, 0.001, 0.5, 0.05, 0.6),
        op(1., 0.85, 0.001, 1.4, 0.1, 0.8),
        op(7.02, 0.7, 0.001, 0.12, 0., 0.3),
        op(2., 0.35, 0.001, 0.9, 0.05, 0.6),
    ],
    feedback: 0.,
    wires: 1,
    vibrato: 0.,
    wide: 1.2,
    touch: 0.6,
};
/// The singing lead of the mega-synth years.
pub const FM_LEAD: Fm = Fm {
    ops: [
        op(1., 1.7, 0.004, 0.5, 0.6, 0.12),
        op(1., 0.9, 0.006, 0.6, 0.8, 0.16),
        op(2., 1.1, 0.004, 0.25, 0.3, 0.1),
        op(1., 0.5, 0.006, 0.6, 0.8, 0.16),
    ],
    feedback: 1.1,
    wires: 1,
    vibrato: 0.22,
    wide: 1.2,
    touch: 0.5,
};
/// A house organ bass: sines with a knock and no filter.
pub const ORGAN_BASS: Fm = Fm {
    ops: [
        op(2., 0.95, 0.001, 0.09, 0.25, 0.04),
        op(1., 1., 0.001, 0.5, 0.7, 0.045),
        op(2., 0.42, 0.001, 0.14, 0.25, 0.04),
        op(3., 0.2, 0.001, 0.06, 0.08, 0.04),
    ],
    feedback: 0.2,
    wires: 3,
    vibrato: 0.,
    wide: 0.,
    touch: 0.5,
};
pub const ORGAN: Fm = Fm {
    ops: [
        op(6., 0.5, 0.001, 0.03, 0.04, 0.03),
        op(1., 0.75, 0.002, 0.3, 0.75, 0.05),
        op(2., 0.55, 0.002, 0.18, 0.55, 0.05),
        op(3., 0.36, 0.002, 0.1, 0.3, 0.05),
    ],
    feedback: 0.,
    wires: 3,
    vibrato: 0.04,
    wide: 1.5,
    touch: 0.5,
};
/// Struck metal bars with a hollow tube below.
pub const KALIMBA: Fm = Fm {
    ops: [
        op(5.4, 0.9, 0.001, 0.05, 0., 0.08),
        op(1., 1., 0.001, 0.5, 0.02, 0.3),
        op(2.01, 0.2, 0.001, 0.2, 0., 0.2),
        op(4.2, 0.12, 0.001, 0.09, 0., 0.1),
    ],
    feedback: 0.,
    wires: 3,
    vibrato: 0.,
    wide: 0.8,
    touch: 0.8,
};

/// Two oscillators, a square an octave down and a ladder filter.
#[derive(Clone, Copy)]
pub struct Analog {
    /// 0 is all sawtooth and 1 all pulse.
    pub pulse: f32,
    pub sub: f32,
    pub detune: f32,
    pub cutoff: f32,
    /// How far the envelope opens the filter, in octaves.
    pub sweep: f32,
    pub res: f32,
    pub filter: Env,
    pub amp: Env,
    pub wide: f32,
}
/// `open` scales the filter, for knobs that turn during a song.
pub fn analog(out: &mut Stereo, n: Note, v: &Analog, open: f32, r: &mut Rng) {
    let ears = if v.wide > 0. { 2 } else { 1 };
    let mut o: [[Osc; 3]; 2] = std::array::from_fn(|_| std::array::from_fn(|_| Osc(r.uni())));
    let mut f = [Ladder::default(); 2];
    let drift = 0.03 * r.bi();
    let warm = 1. + 0.06 * r.bi();
    let mut i = 0u32;
    let (mut cut, mut base) = (0., 0.);
    put(out, n.at, n.len + v.amp.3, |t| {
        if i.is_multiple_of(16) {
            let e = v.filter.at(t, n.len) * (0.55 + 0.45 * n.vel);
            let key = ((n.pitch - 48.) / 12. * 0.35).exp2();
            cut = (v.cutoff * open * warm * key * (v.sweep * e).exp2()).clamp(30., 18000.);
            base = hz(n.pitch + drift + n.glide(t));
        }
        i += 1;
        let a = v.amp.at(t, n.len) * n.vel;
        let mut y = [0f32; 2];
        for s in 0..ears {
            let lean = s as f32 * 2. - 1.;
            let d = v.detune * 0.0006 * (1. + v.wide * lean * 0.5);
            let one = base * (1. + d);
            let two = base * (1. - d * 1.13);
            let w = 0.5 + 0.12 * (TAU * 0.31 * t + lean).sin();
            let x = (1. - v.pulse) * (o[s][0].saw(one) + o[s][1].saw(two))
                + if v.pulse > 0. {
                    v.pulse * (o[s][0].pulse(one, w) + 0.6 * o[s][1].pulse(two, 0.5))
                } else {
                    0.
                }
                + if v.sub > 0. {
                    v.sub * o[s][2].pulse(base * 0.5, 0.5)
                } else {
                    0.
                };
            y[s] = f[s].run(x * 0.42, cut, v.res) * a;
        }
        if ears == 1 {
            y[1] = y[0];
        }
        y
    });
}
/// A long sine for the lowest octave.
pub fn sub(out: &mut Stereo, n: Note, warm: f32) {
    let mut p = 0f32;
    let e = Env(0.006, 0.4, 0.8, 0.07);
    put(out, n.at, n.len + 0.07, |t| {
        p += hz(n.pitch + n.glide(t)) / SR;
        let y = ((TAU * p).sin() * (1. + warm)).tanh() * e.at(t, n.len) * n.vel * 0.8;
        [y, y]
    });
}
/// A hard, bright studio piano. Two strings per ear, each partial with its own decay.
pub fn piano(out: &mut Stereo, n: Note, bright: f32, r: &mut Rng) {
    let f0 = hz(n.pitch + 0.02 * r.bi());
    let stiff = 0.00035 * ((n.pitch - 60.) / 12. * 1.1).exp2();
    let hard = (0.45 + 0.75 * n.vel) * bright;
    // Each partial turns a pointer, which is much cheaper than a sine per sample.
    struct Partial {
        ear: usize,
        at: [f32; 2],
        turn: [f32; 2],
        level: f32,
        quick: f32,
        slow: f32,
        fast_mix: f32,
    }
    let mut ps = vec![];
    for k in 1..40 {
        let kf = k as f32;
        let f = f0 * kf * (1. + stiff * kf * kf).sqrt();
        if f > 14000. {
            break;
        }
        let strike = (kf * PI / 7.6).sin().abs() + 0.12;
        let level = strike * kf.powf(-0.62) * (-f / (2100. * hard)).exp();
        let rate = 0.55 + f / 1500.;
        for ear in 0..2 {
            let off = (ear as f32 * 2. - 1.) * 0.00045 + 0.00012 * r.bi();
            let w = TAU * f * (1. + off) / SR;
            let start = 0.6 * r.bi();
            ps.push(Partial {
                ear,
                at: [start.cos(), start.sin()],
                turn: [w.cos(), w.sin()],
                level: level * (1. + 0.15 * r.bi()),
                quick: (-rate * 4.2 / SR).exp(),
                slow: (-rate * 0.8 / SR).exp(),
                fast_mix: 1.,
            });
        }
    }
    let damp = 0.07;
    let mut f = Svf::default();
    let g = warp(420. + 6. * n.pitch);
    let mut noise = r.clone();
    r.bi();
    put(out, n.at, (n.len + damp * 4.).min(3.5), |t| {
        let mut y = [0f32; 2];
        for p in &mut ps {
            let [c, s] = p.at;
            p.at = [c * p.turn[0] - s * p.turn[1], c * p.turn[1] + s * p.turn[0]];
            // Struck strings fall fast at first, then sing.
            p.fast_mix *= p.quick;
            p.level *= p.slow;
            y[p.ear] += p.at[1] * p.level * (0.45 + 0.55 * p.fast_mix);
        }
        let knock = f.run(noise.bi(), g, 0.7)[1] * (-t / 0.012).exp() * 0.5 * n.vel;
        let off = if t > n.len {
            (-(t - n.len) / damp).exp()
        } else {
            1.
        };
        let a = n.vel * off * (t * 1500.).min(1.) * 0.34;
        [(y[0] + knock) * a, (y[1] + knock) * a]
    });
}
/// Electric piano: a tine, a tone bar and a pickup that growls when hit hard.
pub fn rhodes(out: &mut Stereo, n: Note, r: &mut Rng) {
    let f0 = hz(n.pitch + 0.035 * r.bi());
    let tine = 6.9 + 0.5 * r.bi();
    let mut p = [0f32; 3];
    let fall = 0.75 + (n.pitch - 48.) / 40.;
    let v = n.vel;
    put(out, n.at, (n.len + 0.35).min(4.), |t| {
        p[0] += f0 / SR;
        p[1] += f0 * tine / SR;
        p[2] += f0 * 1.0013 / SR;
        let e = (-t * fall).exp() * (t * 900.).min(1.);
        let off = if t > n.len {
            (-(t - n.len) / 0.08).exp()
        } else {
            1.
        };
        let bar = (TAU * p[0] + (0.25 + 1.5 * v * v * (-t * 3.4).exp()) * (TAU * p[2]).sin()).sin();
        let ting = (TAU * p[1]).sin() * 0.22 * v * (-t * 17.).exp();
        // The pickup hears one side of the swing louder.
        let x = bar * e + ting;
        let y = (x + 0.28 * v * x * x).tanh() * off * v * 0.6;
        // It drifts between the ears, as on the suitcase model.
        let sway = 0.22 * (TAU * 4.1 * (n.at as f32 + t)).sin();
        [y * (1. + sway), y * (1. - sway)]
    });
}
/// A plucked string: a loop of noise that dulls on every pass.
pub fn string(out: &mut Stereo, n: Note, bright: f32, ring: f32, r: &mut Rng) {
    let pitch = hz(n.pitch + 0.02 * r.bi());
    let period = SR / pitch;
    let size = period as usize + 3;
    let mut soft = 0.;
    let k = bright * (0.4 + 0.6 * n.vel) * 0.5;
    let raw: Vec<f32> = (0..size)
        .map(|_| {
            soft += (r.bi() - soft) * k;
            soft
        })
        .collect();
    let pick = (size as f32 * (0.13 + 0.03 * r.bi())) as usize;
    let mut line: Vec<f32> = (0..size)
        .map(|i| (raw[i] - 0.85 * raw[(i + size - pick) % size]) / k.sqrt())
        .collect();
    let keep = 0.001f32.powf(1. / (pitch * ring));
    let blend = 0.1 + 0.5 * bright;
    let delay = period - (1. - blend) / blend;
    let (mut last, mut w) = (0., 0usize);
    put(out, n.at, n.len + 0.12, |t| {
        let at = w as f32 + size as f32 - delay;
        let (i, f) = (at as usize, at.fract());
        let y = line[i % size] * (1. - f) + line[(i + 1) % size] * f;
        last = y * blend + last * (1. - blend);
        let mute = if t > n.len { 0.985 } else { 1. };
        line[w] = last * keep * mute;
        w = (w + 1) % size;
        let y = y * n.vel * 0.7;
        [y, y]
    });
}

#[test]
fn every_voice_plays_in_tune() {
    type Voice = fn(&mut Stereo, Note, &mut Rng);
    let voices: [(&str, Voice); 7] = [
        ("bass", |b, n, r| fm(b, n, &FM_BASS, r)),
        ("lead", |b, n, r| fm(b, n, &FM_LEAD, r)),
        ("organ", |b, n, r| fm(b, n, &ORGAN, r)),
        ("piano", |b, n, r| piano(b, n, 1., r)),
        ("electric piano", rhodes),
        ("string", |b, n, r| string(b, n, 0.6, 4., r)),
        ("sub", |b, n, _| sub(b, n, 0.3)),
    ];
    for (name, voice) in voices {
        for note in [33., 45., 57., 69.] {
            let mut b = [vec![0.; SR as usize], vec![0.; SR as usize]];
            voice(&mut b, Note::new(0., 0.9, note, 0.8), &mut Rng::new(3));
            // The delay at which the sound matches itself best is one period.
            let x = &b[0][(0.1 * SR) as usize..];
            assert!(x.iter().all(|x| x.is_finite() && x.abs() < 2.), "{name}");
            let period = SR / hz(note);
            let match_at = |d: usize| {
                let n = (0.15 * SR) as usize;
                (0..n).map(|i| (x[i] - x[i + d]).powi(2)).sum::<f32>()
            };
            let near = (period * 0.94) as usize..(period * 1.06) as usize + 2;
            let best = near.min_by(|&a, &b| match_at(a).total_cmp(&match_at(b)));
            let cents = 1200. * (best.unwrap() as f32 / period).log2();
            assert!(cents.abs() < 12., "{name} {note}: {cents} cents");
        }
    }
}
