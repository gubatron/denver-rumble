//! Drum machine and hand percussion voices. No two hits come out the same.
use crate::dsp::*;
use std::f32::consts::TAU;

/// Adds a sound of `seconds` at `at`. `f` returns both ears for a time in seconds.
pub fn put(out: &mut Stereo, at: f64, seconds: f32, mut f: impl FnMut(f32) -> [f32; 2]) {
    let start = (at * SR as f64).max(0.) as usize;
    let n = (seconds * SR) as usize;
    let fade = 0.004 * SR;
    for i in 0..n {
        let Some(l) = out[0].get_mut(start + i) else {
            return;
        };
        let k = ((n - i) as f32 / fade).min(1.);
        let y = f(i as f32 / SR);
        *l += y[0] * k;
        out[1][start + i] += y[1] * k;
    }
}
fn pan(p: f32) -> [f32; 2] {
    let a = (p.clamp(-1., 1.) + 1.) * TAU / 8.;
    [a.cos() * 1.414, a.sin() * 1.414]
}

#[derive(Clone, Copy)]
pub struct Kick {
    pub tune: f32,
    /// How far the pitch falls, in multiples of the tuning.
    pub punch: f32,
    pub decay: f32,
    pub click: f32,
    pub drive: f32,
}
pub const K909: Kick = Kick {
    tune: 49.,
    punch: 3.4,
    decay: 0.3,
    click: 0.5,
    drive: 1.9,
};
pub fn kick(out: &mut Stereo, at: f64, k: Kick, vel: f32, r: &mut Rng) {
    let tune = k.tune * (1. + 0.004 * r.bi());
    let mut phase = 0.;
    let mut f = Svf::default();
    let mut h = Svf::default();
    let (g, gh) = (warp(5200.), warp(900.));
    let mut n = r.clone();
    r.bi();
    let drive = k.drive * (0.75 + 0.25 * vel);
    put(out, at, k.decay * 2.4, |t| {
        let fall = 1. + k.punch * (-t / 0.011).exp() + 0.9 * (-t / 0.048).exp();
        phase += tune * fall / SR;
        // The body holds for a moment before it falls away, as in the machine.
        let body = (-((t - 0.02).max(0.) / k.decay).powf(1.15) * 2.6).exp();
        let edge = (t * 1800.).min(1.);
        let tap = f.run(n.bi(), g, 1.2)[0] * (-t / 0.0035).exp();
        let tick = h.run(tap, gh, 1.4)[2] * 1.8 * k.click;
        // A little second harmonic makes it audible on small speakers.
        let y = (TAU * phase).sin() + 0.13 * (2. * TAU * phase).sin() * (-t / 0.09).exp();
        let y = ((y * body * edge + tick) * drive).tanh() * vel * 0.92;
        [y, y]
    });
}
pub fn clap(out: &mut Stereo, at: f64, tone: f32, tail: f32, vel: f32, r: &mut Rng) {
    let shift = 1. + 0.05 * r.bi();
    let mut fs = [Svf::default(); 6];
    let gaps: Vec<f32> = (0..4)
        .map(|i| i as f32 * 0.0098 + 0.0012 * r.bi().abs())
        .collect();
    let mut a = Rng::new((r.uni() * 1e9) as u32);
    let mut b = Rng::new((r.uni() * 1e9) as u32 + 7);
    let (g, g2, gh) = (
        warp(1080. * tone * shift),
        warp(2300. * tone * shift),
        warp(620.),
    );
    put(out, at, tail * 5. + 0.05, |t| {
        let mut e = 0.;
        for (i, &at) in gaps.iter().enumerate() {
            if t >= at {
                let k = if i == 3 { 0.012 } else { 0.0042 };
                e += (-(t - at) / k).exp();
            }
        }
        let room = if t > gaps[3] {
            (-(t - gaps[3]) / tail).exp() * 0.42
        } else {
            0.
        };
        let e = (e + room) * vel;
        let common = a.bi();
        let mut ear = |i: usize, own: f32| {
            let x = common * 0.62 + own * 0.6;
            let y = fs[i].run(x, g, 0.62)[1] + 0.55 * fs[i + 1].run(x, g2, 0.9)[1];
            (fs[i + 2].run(y, gh, 1.3)[2] * e * 1.7).tanh()
        };
        [ear(0, b.bi()), ear(3, b.bi())]
    });
}
#[derive(Clone, Copy)]
pub struct Snare {
    pub tune: f32,
    pub ring: f32,
    pub wires: f32,
    pub bright: f32,
    pub body: f32,
}
pub const S909: Snare = Snare {
    tune: 188.,
    ring: 0.055,
    wires: 0.085,
    bright: 5200.,
    body: 0.8,
};
/// A wooden shell with loose wires, for the breakbeats.
pub const WOOD: Snare = Snare {
    tune: 206.,
    ring: 0.08,
    wires: 0.07,
    bright: 3900.,
    body: 0.95,
};
pub fn snare(out: &mut Stereo, at: f64, s: Snare, vel: f32, r: &mut Rng) {
    let tune = s.tune * (1. + 0.012 * r.bi());
    // Where the stick lands changes how the skin rings.
    let modes: Vec<(f32, f32, f32)> = [
        (1., 1., 1.),
        (1.59, 0.55, 0.7),
        (1.86, 0.4, 0.6),
        (2.32, 0.25, 0.45),
    ]
    .iter()
    .map(|&(f, a, d)| (f, a * (1. + 0.35 * r.bi()), d))
    .collect();
    let mut p = [0f32; 4];
    let mut fs = [Svf::default(); 4];
    let mut a = Rng::new((r.uni() * 1e9) as u32);
    let (g, gh) = (warp(s.bright * (0.6 + 0.4 * vel)), warp(1500.));
    put(out, at, 0.42, |t| {
        let bend = 1. + 0.5 * (-t / 0.009).exp();
        let mut shell = 0.;
        for (p, m) in p.iter_mut().zip(&modes) {
            *p += tune * m.0 * bend / SR;
            shell += (TAU * *p).sin() * m.1 * (-t / (s.ring * m.2)).exp();
        }
        let rattle = (-t / s.wires).exp() * 0.8 + (-t / 0.011).exp() * 0.9;
        let common = a.bi();
        let mut ear = |i: usize, own: f32| {
            let [low, band, _] = fs[i].run(common * 0.8 + own * 0.45, g, 0.9);
            let wires = fs[i + 1].run(low * 0.6 + band * 0.8, gh, 1.2)[2];
            ((shell * s.body + wires * rattle * 1.25) * (0.7 + vel)).tanh() * vel
        };
        let own = [a.bi(), a.bi()];
        [ear(0, own[0]), ear(2, own[1])]
    });
}
/// Metal: many partials that do not fit together, plus noise.
#[derive(Clone, Copy)]
pub struct Metal {
    pub tone: f32,
    /// Time to fall to a third, in seconds.
    pub decay: f32,
    pub noise: f32,
    pub low_cut: f32,
    pub pan: f32,
}
pub const HAT: Metal = Metal {
    tone: 1.,
    decay: 0.022,
    noise: 0.6,
    low_cut: 7000.,
    pan: 0.15,
};
pub const OPEN: Metal = Metal {
    decay: 0.16,
    low_cut: 6400.,
    ..HAT
};
pub const RIDE: Metal = Metal {
    tone: 0.72,
    decay: 0.34,
    noise: 0.2,
    low_cut: 4200.,
    pan: 0.3,
};
pub const CRASH: Metal = Metal {
    tone: 0.6,
    decay: 0.75,
    noise: 1.,
    low_cut: 2600.,
    pan: -0.2,
};
/// `choke`: seconds until another hat closes this one.
pub fn metal(out: &mut Stereo, at: f64, m: Metal, vel: f32, choke: f32, r: &mut Rng) {
    let tone = m.tone * (1. + 0.015 * r.bi());
    let decay = m.decay * (0.85 + 0.3 * r.uni()) * (0.7 + 0.4 * vel);
    let mut p: [f32; 12] = std::array::from_fn(|_| r.uni());
    let ratios = [
        263., 400., 421., 474., 587., 845., 1130., 1307., 1571., 1889., 2214., 2531.,
    ];
    let mut fs = [Svf::default(); 6];
    let mut n = Rng::new((r.uni() * 1e9) as u32);
    let (g, gb) = (warp(m.low_cut), warp(m.low_cut * 1.45));
    let [l, rr] = pan(m.pan + 0.05 * r.bi());
    let seconds = (decay * 7.).min(choke + 0.02);
    put(out, at, seconds, |t| {
        let sq = |x: f32| if x < 0.5 { 1f32 } else { -1. };
        let mut parts = [0f32; 2];
        for (i, (p, f)) in p.iter_mut().zip(ratios).enumerate() {
            *p = (*p + f * 2.1 * tone / SR).fract();
            parts[i % 2] += sq(*p);
        }
        // Ring modulation thickens twelve oscillators into a cymbal.
        let clang = (parts[0] + parts[1]) * 0.09 + parts[0] * parts[1] * 0.045;
        let e = (-t / decay).exp() * 0.75 + (-t / (decay * 0.16)).exp() * 0.5;
        let e = e * (t * 5000.).min(1.) * vel;
        let e = if t > choke {
            e * (-(t - choke) / 0.004).exp()
        } else {
            e
        };
        let mut ear = |i: usize, own: f32| {
            let x = clang * (1. - m.noise * 0.5) + own * m.noise * 0.55;
            let y = fs[i].run(x, g, 1.1)[2];
            let y = fs[i + 1].run(y, g, 1.1)[2];
            (y * 0.75 + fs[i + 2].run(y, gb, 0.6)[1] * 0.5) * e
        };
        let own = [n.bi(), n.bi()];
        [
            ear(0, own[0] * 0.8 + own[1] * 0.3) * l,
            ear(3, own[1] * 0.8 + own[0] * 0.3) * rr,
        ]
    });
}
pub fn shaker(out: &mut Stereo, at: f64, len: f32, vel: f32, side: f32, r: &mut Rng) {
    let mut f = [Svf::default(); 2];
    let mut n = Rng::new((r.uni() * 1e9) as u32);
    let (g, gh) = (warp(7400. * (1. + 0.08 * r.bi())), warp(4200.));
    let len = len * (0.9 + 0.2 * r.uni());
    let [l, rr] = pan(side);
    // Beads gather on the way out and scatter on the way back.
    let mut grain = 0f32;
    put(out, at, len, |t| {
        let u = t / len;
        if n.uni() < 0.06 {
            grain = 0.5 + n.uni();
        }
        grain *= 0.996;
        let e = (u * 3.4).min(1.) * (1. - u).powf(1.6);
        let y = f[0].run(n.bi() * grain, g, 0.8)[1];
        let y = f[1].run(y, gh, 1.2)[2] * e * vel;
        [y * l, y * rr]
    });
}
/// Struck skins and wood: a few ringing modes and the noise of the hand.
#[derive(Clone, Copy)]
pub struct Hit {
    pub pitch: f32,
    pub ring: f32,
    pub bend: f32,
    pub slap: f32,
    /// Frequency and strength of the other modes.
    pub modes: [(f32, f32); 3],
}
pub const CONGA: Hit = Hit {
    pitch: 210.,
    ring: 0.13,
    bend: 0.1,
    slap: 0.25,
    modes: [(1.58, 0.3), (2.24, 0.16), (2.92, 0.09)],
};
pub const SLAP: Hit = Hit {
    pitch: 340.,
    ring: 0.05,
    bend: 0.12,
    slap: 1.1,
    modes: [(1.58, 0.5), (2.3, 0.4), (3.4, 0.25)],
};
pub const TOM: Hit = Hit {
    pitch: 96.,
    ring: 0.2,
    bend: 0.65,
    slap: 0.2,
    modes: [(1.5, 0.16), (2.1, 0.08), (2.7, 0.)],
};
pub const RIM: Hit = Hit {
    pitch: 455.,
    ring: 0.012,
    bend: 0.,
    slap: 0.5,
    modes: [(2.41, 0.9), (3.83, 0.6), (5.1, 0.3)],
};
pub const BLOCK: Hit = Hit {
    pitch: 830.,
    ring: 0.022,
    bend: 0.03,
    slap: 0.12,
    modes: [(1.71, 0.35), (2.6, 0.2), (3.9, 0.1)],
};
pub const BELL: Hit = Hit {
    pitch: 562.,
    ring: 0.09,
    bend: 0.,
    slap: 0.05,
    modes: [(1.504, 0.8), (2.67, 0.35), (3.9, 0.2)],
};
pub fn hit(out: &mut Stereo, at: f64, h: Hit, tune: f32, vel: f32, side: f32, r: &mut Rng) {
    let pitch = h.pitch * 2f32.powf(tune / 12.) * (1. + 0.008 * r.bi());
    let ring = h.ring * (0.85 + 0.3 * r.uni());
    let soft: Vec<f32> = (0..3).map(|_| 1. + 0.4 * r.bi()).collect();
    let mut p = [0f32; 4];
    let mut f = Svf::default();
    let mut n = Rng::new((r.uni() * 1e9) as u32);
    let g = warp((pitch * 5.).clamp(1400., 5200.));
    let [l, rr] = pan(side);
    put(out, at, ring * 6. + 0.03, |t| {
        let bend = 1. + h.bend * (-t / 0.028).exp();
        p[0] += pitch * bend / SR;
        let mut y = (TAU * p[0]).sin() * (-t / ring).exp();
        for (i, (ratio, amount)) in h.modes.into_iter().enumerate() {
            p[i + 1] += pitch * ratio * bend / SR;
            let d = ring * (0.55 - 0.1 * i as f32);
            y += (TAU * p[i + 1]).sin() * amount * soft[i] * vel * (-t / d).exp();
        }
        let palm = f.run(n.bi(), g, 0.8)[1] * (-t / 0.006).exp() * h.slap * 2.2 * vel;
        let y = ((y + palm) * 1.3).tanh() * vel * (t * 3000.).min(1.);
        [y * l, y * rr]
    });
}
/// Noise that rises or falls through a filter over `seconds`.
pub fn sweep(out: &mut Stereo, at: f64, seconds: f32, from: f32, to: f32, vel: f32, r: &mut Rng) {
    let mut f = [Svf::default(); 2];
    let mut n = Rng::new((r.uni() * 1e9) as u32);
    let up = to > from;
    let mut g = 0.;
    let mut i = 0usize;
    put(out, at, seconds, |t| {
        let u = t / seconds;
        if i.is_multiple_of(32) {
            g = warp(from * (to / from).powf(u));
        }
        i += 1;
        let e = if up { u * u } else { (1. - u).powi(2) };
        let e = e * vel;
        [
            f[0].run(n.bi(), g, 0.5)[1] * e,
            f[1].run(n.bi(), g, 0.5)[1] * e,
        ]
    });
}
