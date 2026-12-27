// Procedural one-shots. Build once after a user gesture, then reuse the PCM.
mod moves;
use rumble_sim::*;
use std::cell::Cell;
use web_sys::{AudioBuffer, AudioContext, AudioContextState, AudioNode};
pub struct Bank {
    samples: Vec<AudioBuffer>,
    splash: AudioBuffer,
    cues: Vec<AudioBuffer>,
    /// When each cue last began, on the audio clock.
    started: Cell<[f64; CUES]>,
}
const CUES: usize = Cue::ALL.len();
/// Small sounds about yourself, the most important first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Won,
    Lost,
    Down,
    Up,
    LowHealth,
    /// A boss was hit where it hurts, by anybody.
    Weak,
    Zone,
    Kill,
    Medkit,
    Pickup,
    Empty,
    /// Your shot landed in somebody's back.
    Behind,
    Hit,
    Jetpack,
}
impl Cue {
    const ALL: [Self; 14] = [
        Self::Won,
        Self::Lost,
        Self::Down,
        Self::Up,
        Self::LowHealth,
        Self::Weak,
        Self::Zone,
        Self::Kill,
        Self::Medkit,
        Self::Pickup,
        Self::Empty,
        Self::Behind,
        Self::Hit,
        Self::Jetpack,
    ];
    /// Length in seconds, peak level, and the least time from one start to the next.
    fn spec(self) -> (f32, f32, f64) {
        match self {
            Self::Won => (1.1, 0.115, 5.),
            Self::Lost => (1.2, 0.105, 5.),
            Self::Down => (0.55, 0.11, 1.),
            Self::Up => (0.5, 0.105, 1.),
            Self::LowHealth => (1.15, 0.11, 5.),
            Self::Weak => (0.55, 0.19, 0.3),
            Self::Zone => (0.62, 0.088, 3.),
            Self::Kill => (0.2, 0.087, 0.25),
            Self::Medkit => (0.5, 0.084, 0.6),
            Self::Pickup => (0.24, 0.085, 0.25),
            Self::Empty => (0.1, 0.138, 0.3),
            Self::Behind => (0.17, 0.15, 0.2),
            // The machine gun, flames and chain hit far more often than this.
            Self::Hit => (0.05, 0.175, 0.12),
            // Each piece starts halfway through the one before.
            Self::Jetpack => (0.36, 0.05, 0.18),
        }
    }
    /// When to start, or nothing if it is too soon or too much is playing.
    fn start(self, started: &[f64; CUES], now: f64) -> Option<f64> {
        let next = started[self as usize] + self.spec().2;
        if self == Self::Jetpack {
            // Book the next piece a little early, so the stream has no gaps.
            return (now >= next - 0.07).then_some(now.max(next));
        }
        let playing = Self::ALL
            .iter()
            .filter(|&&c| c != Self::Jetpack)
            .filter(|&&c| now < started[c as usize] + c.spec().0 as f64)
            .count();
        let vital = matches!(self, Self::Won | Self::Lost);
        (now >= next && (playing < 3 || vital)).then_some(now)
    }
}
/// Rounds a player carries for one weapon, loaded or not. Reloading changes nothing.
fn rounds(p: &Player, k: usize) -> u32 {
    p.ammo[k] as u32 + p.reserve[k] as u32 * MAGS[k].max(1) as u32
}
/// Whether my side won between these snapshots. Nothing on a draw.
fn verdict(before: &State, after: &State, a: &Player) -> Option<bool> {
    if let (Some(b), Some(c)) = (&before.coop, &after.coop) {
        return match c.phase {
            now if now == b.phase => None,
            Phase::Won => Some(true),
            _ => None,
        };
    }
    // Whoever joined too late to play only watched.
    if before.pause > 0 || after.pause == 0 || (a.dead > 0 && a.deaths == 0) {
        return None;
    }
    if after.hill {
        match after.victor() {
            Some(v) => Some(v.id == a.id),
            // Nobody leads among the survivors, but the fallen still lost.
            None => (a.dead > 0 && after.alive() > 0).then_some(false),
        }
    } else {
        after.winner().map(|team| team == a.team)
    }
}
/// What just happened to player `me`, at most three things.
pub fn cues(before: &State, after: &State, me: u32) -> Vec<Cue> {
    let mut list = vec![];
    let find = |s: &State| s.players.iter().position(|p| p.id == me);
    let (Some(i), Some(j)) = (find(before), find(after)) else {
        return list;
    };
    let (b, a) = (&before.players[i], &after.players[j]);
    // The clock starts over with every round, and stands still between them.
    if me == 0
        || after.tick <= before.tick
        || (before.level, before.hill) != (after.level, after.hill)
        || before.coop.is_some() != after.coop.is_some()
        || b.bot != a.bot
    {
        return list;
    }
    match verdict(before, after, a) {
        Some(true) => list.push(Cue::Won),
        Some(false) => list.push(Cue::Lost),
        None => {}
    }
    // After a long silence the rest is old news.
    if after.tick - before.tick > HZ {
        return list;
    }
    // A respawn hands out a new body, so compare only within one life.
    if b.dead == 0 && a.dead == 0 && b.deaths == a.deaths {
        let landed = |p: &Player| !p.aboard && !p.chute;
        let astray = |s: &State, p: &Player| landed(p) && s.outside(p.p);
        let weak = |p: &Player| p.health() < 30;
        let rose = b.down > 0 && a.down == 0;
        let gun = b.slot as usize;
        for (happened, cue) in [
            (b.down == 0 && a.down > 0, Cue::Down),
            (rose, Cue::Up),
            (a.down == 0 && weak(a) && !weak(b), Cue::LowHealth),
            (astray(after, a) && !astray(before, b), Cue::Zone),
            (
                // A kit picked up while hurt is used at once and never counted.
                a.medkits < b.medkits || a.hp > b.hp + HURT && !rose,
                Cue::Medkit,
            ),
            (
                (2..MAGS.len()).any(|k| rounds(a, k) > rounds(b, k))
                    || a.armor > b.armor
                    || a.medkits > b.medkits
                    || a.speed > b.speed
                    || a.rapid > b.rapid
                    || a.power > b.power
                    || !a.haul.is_empty() && a.haul != b.haul,
                Cue::Pickup,
            ),
            (
                // Air raids come one at a time, so running out is normal.
                MAGS[gun] > 0 && rounds(b, gun) > 0 && rounds(a, gun) == 0,
                Cue::Empty,
            ),
            (a.flying && after.pause == 0, Cue::Jetpack),
        ] {
            if happened {
                list.push(cue);
            }
        }
    }
    let newer = |tick: fn(&Player) -> u32, p: &Player| {
        let old = before.players.iter().find(|q| q.id == p.id);
        tick(p) > old.map_or(0, tick)
    };
    if after.players.iter().any(|p| newer(|p| p.weak, p)) {
        list.push(Cue::Weak);
    }
    if a.confirm > b.confirm && after.players.iter().any(|p| newer(|p| p.back, p)) {
        list.push(Cue::Behind);
    }
    // Your last rocket may land after you fall.
    if a.kills > b.kills {
        list.push(Cue::Kill);
    } else if a.confirm > b.confirm {
        list.push(Cue::Hit);
    }
    list.sort_by_key(|&c| c as usize);
    list.truncate(3);
    list
}
/// The sound of a cue, already at its final level.
fn chime(cue: Cue, rate: f32) -> Vec<f32> {
    let (duration, peak, _) = cue.spec();
    let mut seed = 51973u32;
    let (mut low, mut mid) = (0., 0.);
    let count = (duration * rate) as usize;
    let edge = |i: usize| {
        let t = i as f32 / rate;
        (t * 500.).min(1.) * ((duration - t) * 80.).clamp(0., 1.)
    };
    let mut data: Vec<f32> = (0..count)
        .map(|i| {
            let t = i as f32 / rate;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = (seed >> 8) as f32 / 8388608. - 1.;
            low += (noise - low) * 0.06;
            mid += (noise - mid) * 0.39;
            // A struck bar: soft start, one overtone, then it rings out.
            let note = |at: f32, hz: f32, decay: f32| {
                let dt = (t - at).max(0.);
                let turn = std::f32::consts::TAU * hz * dt;
                (turn.sin() + 0.25 * (turn * 2.).sin()) * (dt * 300.).min(1.) * (-dt * decay).exp()
            };
            let click = |at: f32| {
                if t < at {
                    0.
                } else {
                    (noise - low) * (-(t - at) * 260.).exp()
                }
            };
            let tune = |notes: &[f32], step: f32, decay: f32| -> f32 {
                notes
                    .iter()
                    .enumerate()
                    .map(|(n, &hz)| note(n as f32 * step, hz, decay))
                    .sum()
            };
            let dry = match cue {
                Cue::Won => tune(&[523., 659., 784., 1047.], 0.13, 5.),
                Cue::Lost => tune(&[392., 311., 262., 196.], 0.17, 5.),
                Cue::Down => tune(&[330., 247., 165.], 0.11, 9.) + low * (-t * 9.).exp(),
                Cue::Up => tune(&[330., 440., 659.], 0.09, 10.),
                Cue::LowHealth => [0., 0.17, 0.62, 0.79]
                    .iter()
                    .enumerate()
                    .map(|(n, &at)| note(at, 92., 22.) * if n % 2 == 0 { 1. } else { 0.7 })
                    .sum(),
                // Something heavy breaks, and the jackpot rings.
                Cue::Weak => {
                    low * 5. * (-t * 20.).exp()
                        + click(0.)
                        + 1.3 * note(0., 98., 13.)
                        + tune(&[1047., 1568., 2093.], 0.055, 8.) * 0.7
                }
                Cue::Zone => tune(&[740., 587., 740., 587.], 0.14, 14.),
                Cue::Kill => note(0., 1480., 30.) + 0.8 * note(0.035, 2217., 26.) + 0.4 * click(0.),
                Cue::Medkit => tune(&[523., 698.], 0.12, 9.) + (mid - low) * 0.5 * (-t * 14.).exp(),
                Cue::Pickup => tune(&[880., 1319.], 0.06, 22.),
                Cue::Empty => click(0.) + 0.7 * click(0.045) + 0.4 * note(0., 310., 90.),
                // A blade goes in.
                Cue::Behind => {
                    (noise - mid) * 0.5 * (-t * 45.).exp() + note(0.02, 175., 28.) + click(0.03)
                }
                Cue::Hit => click(0.) + 0.5 * note(0., 1250., 120.),
                Cue::Jetpack => {
                    let swell = (t / duration * std::f32::consts::PI).sin();
                    ((mid - low) * 0.7 + low * 1.6) * swell
                }
            };
            dry * edge(i)
        })
        .collect();
    // Center it, keep both ends at zero, then set the level.
    let lean = data.iter().sum::<f32>() / (0..count).map(edge).sum::<f32>();
    for (i, x) in data.iter_mut().enumerate() {
        *x -= lean * edge(i);
    }
    let top = data.iter().fold(0f32, |m, x| m.max(x.abs()));
    data.iter_mut().for_each(|x| *x *= peak / top);
    data
}
/// One round from a belt-fed rifle: the crack of the bullet, the blast behind it, the
/// bolt running back and forth, then the street answering.
fn rifle(rate: f32) -> Vec<f32> {
    use std::f32::consts::TAU;
    let mut seed = 90_210_u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 8_388_608. - 1.
    };
    let n = (0.52 * rate) as usize;
    // How far a one-pole filter moves in one sample to cut at `hz`.
    let pole = |hz: f32| 1. - (-TAU * hz / rate).exp();
    let (deep, chest, edge, air) = (pole(140.), pole(850.), pole(3400.), pole(7800.));
    let (mut a, mut b, mut c, mut d) = (0., 0., 0., 0.);
    let mut thump = 0_f32;
    let mut dry = vec![0_f32; n];
    for (i, out) in dry.iter_mut().enumerate() {
        let t = i as f32 / rate;
        let x = noise();
        a += (x - a) * deep;
        b += (x - b) * chest;
        c += (x - c) * edge;
        d += (x - d) * air;
        // Pressure jumps at once and undershoots, as every blast wave does.
        let wave = (1. - t / 0.0016) * (-t / 0.0011).exp();
        let crack = (d - b) * (-t * 330.).exp() * 2.6;
        let blast = (c * 1.1 + b * 1.7) * (-t * 58.).exp() + b * 0.8 * (-t * 21.).exp();
        thump += TAU * (58. + 105. * (-t * 48.).exp()) / rate;
        let punch = thump.sin() * (-t * 27.).exp() * 0.95 + a * 3.4 * (-t * 19.).exp();
        let steel = |at: f32, hz: f32, loud: f32| {
            let u = t - at;
            if u < 0. {
                return 0.;
            }
            let ring = (u * hz * TAU).sin() + 0.6 * (u * hz * 1.593 * TAU).sin();
            loud * (ring * 0.5 * (-u * 210.).exp() + (d - b) * (-u * 480.).exp())
        };
        let bolt = steel(0.031, 2150., 0.2) + steel(0.058, 1480., 0.26);
        *out = ((wave * 1.5 + crack + blast + punch) * 1.7).tanh() + bolt;
    }
    // Walls send it back later and duller each time.
    let mut wet = dry.clone();
    for (at, loud, hz) in [
        (0.027, 0.24, 3200.),
        (0.049, 0.20, 2300.),
        (0.083, 0.17, 1500.),
        (0.131, 0.13, 1000.),
        (0.194, 0.09, 700.),
    ] {
        let (delay, k) = ((at * rate) as usize, pole(hz));
        let mut low = 0.;
        for i in delay..n {
            low += (dry[i - delay] - low) * k;
            wet[i] += low * loud;
        }
    }
    let top = wet.iter().fold(0_f32, |m, x| m.max(x.abs()));
    for (i, x) in wet.iter_mut().enumerate() {
        *x *= 0.8 / top * ((n - i) as f32 / (0.12 * rate)).min(1.);
    }
    wet
}
fn waveform(k: usize, rate: f32) -> Vec<f32> {
    if k == 2 {
        return rifle(rate);
    }
    let mut seed = 51973u32;
    let (duration, bass, decay, crack): (f32, f32, f32, f32) = match k {
        3 => (0.94, 81., 11., 1.12),
        4 => (0.9, 64., 6., 0.62),
        5 => (0.29, 360., 25., 0.15),
        6 => (RAID_SECONDS, 640., 3., 0.07),
        9 => (0.34, 70., 4., 0.),
        10 => (0.3, 88., 2., 0.),
        _ => (1.15, 48., 4.8, 0.9),
    };
    let mut low = 0.;
    let mut mid = 0.;
    let mut phase = 0f32;
    let mut data = vec![0f32; (duration * rate) as usize];
    for i in 0..data.len() {
        let t = i as f32 / rate;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed >> 8) as f32 / 8388608. - 1.;
        low += (noise - low) * 0.06;
        mid += (noise - mid) * 0.39;
        let tail = (-t * decay).exp();
        phase += std::f32::consts::TAU * bass * (1. + 1.55 * (-t * 66.).exp()) / rate;
        let snap = (noise - mid) * crack * (-t * 110.).exp();
        let body = (phase.sin() * 0.41 + low * 1.66 + mid * 0.48) * tail;
        let action = |at: f32| {
            if t < at {
                0.
            } else {
                (noise + 0.45 * (t * 9000.).sin()) * (-120. * (t - at)).exp()
            }
        };
        let dry = match k {
            3 => {
                // Pump travels back, spent hull hits the ground, bolt locks forward.
                let scrape = |at: f32, duration: f32| {
                    let x = ((t - at) / duration).clamp(0., 1.);
                    (x * std::f32::consts::PI).sin()
                        * (0.54 * mid + 0.21 * noise + 0.12 * (x * 93. + x * x * 80.).sin())
                };
                let ring = |at: f32, hz: f32| {
                    let dt = (t - at).max(0.);
                    (dt * hz * std::f32::consts::TAU).sin() * (-dt * 53.).exp()
                };
                body + snap
                    + mid * (-t * 9.).exp()
                    + scrape(0.205, 0.115)
                    + scrape(0.385, 0.119)
                    + 0.78 * action(0.31)
                    + 0.52 * action(0.333)
                    + 0.24 * ring(0.31, 910.)
                    + 0.92 * action(0.489)
                    + 0.55 * action(0.507)
                    + 0.44 * ring(0.49, 410.)
                    + 0.20 * ring(0.65, 2440.)
                    + 0.13 * ring(0.755, 2840.)
                    + 0.22 * action(0.65)
            }
            4 => body + snap + low * 2.1 * (-t * 3.9).exp(),
            5 => action(0.) + action(0.11) * 0.6 + body * 0.2,
            6 => {
                0.24 * ((t * 5800.).sin() + (t * 4200.).sin())
                    * if t % 0.25 < 0.1 { 1. } else { 0. }
                    + low * t
                    + 0.32
                        * (t / RAID_SECONDS).powi(2)
                        * (std::f32::consts::TAU * t * (1360. - 520. * t / RAID_SECONDS)).sin()
            }
            8 => {
                body + snap
                    + 0.78 * action(0.045)
                    + 0.46 * action(0.094)
                    + (low * 3. + 0.6 * (t * std::f32::consts::TAU * 47.).sin()) * (-t * 3.4).exp()
            }
            // Flames roar. Each piece swells and fades, so a stream has no seams.
            9 => {
                let swell = (t / duration * std::f32::consts::PI).sin();
                (low * 5. + mid * 0.9 + noise * 0.08) * swell * (0.8 + 0.2 * (t * 83.).sin())
            }
            // A two-stroke engine with the chain on top.
            10 => {
                let swell = (t / duration * std::f32::consts::PI).sin();
                let saw = |hz: f32| 2. * (t * hz).fract() - 1.;
                let rev = 96. + 14. * (t * 21.).sin();
                (saw(rev) * 0.5 + saw(rev * 2.02) * 0.3 + mid * 0.5 + saw(1210.) * 0.1) * swell
            }
            7 => body + snap + low * 2.6 * (-t * 3.).exp(),
            _ => body + snap + action(0.043) * 0.29,
        };
        let delay = (rate * 0.073) as usize;
        let echo = if i >= delay {
            data[i - delay] * 0.22
        } else {
            0.
        };
        data[i] = (dry.tanh() + echo) * ((duration - t) * 80.).clamp(0., 1.) * 0.68;
    }
    data
}
// The renderer sees the actual footfall between mixes. Keep only our own
// and the loudest nearby one, even in a crowded lake.
#[derive(Clone, Copy)]
struct Splash {
    tick: u32,
    volume: f32,
    pan: f32,
    rate: f32,
}
thread_local! {
    static SPLASHES: Cell<[Option<Splash>; 2]> = const { Cell::new([None; 2]) };
}
pub fn splash(tick: u32, local: bool, delta: V, size: f32) {
    let distance = delta.len();
    if distance > 24. {
        return;
    }
    let volume = if local { 0.44 } else { 0.19 } * size.sqrt().min(1.65) / (1. + distance * 0.17);
    let mut pending = SPLASHES.get();
    let slot = &mut pending[usize::from(local)];
    if slot.is_none_or(|s| tick.wrapping_sub(s.tick) > 4 || volume >= s.volume) {
        *slot = Some(Splash {
            tick,
            volume,
            pan: (delta.dot(V(0.8, 0.6)) / 14.).clamp(-0.85, 0.85),
            rate: pitch(tick as f64 * 0.71 + distance as f64) / size.sqrt().clamp(0.88, 1.53),
        });
        SPLASHES.set(pending);
    }
}
/// Slap, filtered spray, then small bubbles ringing at rising pitches.
fn slosh(rate: f32) -> Vec<f32> {
    let mut seed = 3731u32;
    let (mut low, mut high) = (0., 0.);
    let mut data = vec![0.; (rate * 0.32) as usize];
    for (i, x) in data.iter_mut().enumerate() {
        let t = i as f32 / rate;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed >> 8) as f32 / 8388608. - 1.;
        high += (noise - high) * (17500. / rate).min(1.);
        low += (high - low) * (2400. / rate).min(1.);
        let mut y = (high - low) * ((-53. * t).exp() + 0.45 * (-16. * t).exp())
            + low * 2.4 * (-22. * t).exp();
        for (delay, hz) in [
            (0.008, 190.),
            (0.04, 360.),
            (0.063, 670.),
            (0.102, 530.),
            (0.154, 980.),
            (0.197, 1250.),
        ] {
            let u = t - delay;
            if u > 0. {
                y +=
                    0.19 * (-61. * u).exp() * (std::f32::consts::TAU * hz * u * (1. + 6. * u)).sin()
            }
        }
        *x = y.tanh() * (t * 450.).min(1.) * ((0.32 - t) * 50.).min(1.);
    }
    data
}

/// A playback rate within eight percent of normal that differs from one start to the next.
fn pitch(at: f64) -> f32 {
    0.92 + 0.16 * (at * 7.31).fract() as f32
}
/// Short distant props, mixed through the same five-source limit as rifle fire.
fn prop(w: arsenal::Issue, rate: f32) -> Vec<f32> {
    use arsenal::Issue::*;
    let mut seed = 73u32;
    let mut phase = 0f32;
    let mut air = 0.;
    let mut samples = vec![0.; (rate * 0.21) as usize];
    for (i, s) in samples.iter_mut().enumerate() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = seed as f32 / 2147483648. - 1.;
        air += 0.14 * (noise - air);
        let t = i as f32 / rate;
        let u = t / 0.21;
        let (hz, tone, hiss) = match w {
            Latte => (330. + 700. * (u * 3.).fract(), 0.38, 1.),
            Shirt => (75. + 240. * (-36. * t).exp(), 0.88, 1.2),
            Chant => (440. - 160. * u, 0.82, 0.13),
            Petition => (910. - 670. * u, 0.23, 1.35),
            Gold => (1450. + 250. * (u * 31.).sin(), 0.42, 0.22),
            Staple => (210. + 1200. * (-t * 54.).exp(), 0.3, 1.7),
            Saucer => (600. + 210. * (u * 13.).sin(), 0.55, 0.1),
            Stamp => (135. - 75. * u, 0.94, 0.84),
            Bread => (1200. + (u * 22.).sin() * 104., 0.51, 0.34),
        };
        phase += std::f32::consts::TAU * hz / rate;
        let note = match w {
            Chant => (phase.sin() * 3.).tanh(),
            Staple => (phase.sin() + air) * ((u * 2.).fract() * -9.).exp(),
            Gold => phase.sin() * (phase * 0.49).cos(),
            Bread => phase.sin() * (89. * t).cos(),
            _ => phase.sin(),
        };
        *s = 0.19 * (note * tone + air * hiss) * (t * 420.).min(1.) * (1. - u).powi(2);
    }
    samples
}
impl Bank {
    pub fn new(ctx: &AudioContext) -> Option<Self> {
        let rate = ctx.sample_rate();
        let store = |data: Vec<f32>| {
            let buf = ctx.create_buffer(1, data.len() as u32, rate).ok()?;
            buf.copy_to_channel(&data, 0).ok()?;
            Some(buf)
        };
        Some(Self {
            splash: store(slosh(rate))?,
            samples: (2..=10)
                .map(|k| waveform(k, rate))
                .chain((0..=MOVES.len()).map(|n| moves::theme(n, rate)))
                .chain(arsenal::ALL.iter().map(|&w| prop(w, rate)))
                .map(store)
                .collect::<Option<_>>()?,
            cues: Cue::ALL
                .iter()
                .map(|&c| store(chime(c, rate)))
                .collect::<Option<_>>()?,
            started: Cell::new([f64::NEG_INFINITY; CUES]),
        })
    }
    /// Play a cue, unless it came too soon after the last one.
    pub fn play(&self, ctx: &AudioContext, to: &AudioNode, cue: Cue) {
        // A sleeping context would save them all up for later.
        if ctx.state() != AudioContextState::Running {
            return;
        }
        let mut started = self.started.get();
        let Some(at) = cue.start(&started, ctx.current_time()) else {
            return;
        };
        let Ok(src) = ctx.create_buffer_source() else {
            return;
        };
        src.set_buffer(Some(&self.cues[cue as usize]));
        if matches!(cue, Cue::Hit | Cue::Jetpack) {
            // Repeats at one pitch would drone.
            src.playback_rate().set_value(pitch(at));
        }
        let _ = src.connect_with_audio_node(to);
        let _ = src.start_with_when(at);
        started[cue as usize] = at;
        self.started.set(started);
    }
    pub fn mix(&self, ctx: &AudioContext, to: &AudioNode, s: &State, prev: u32, me: &Player) {
        if s.tick == prev {
            return;
        }
        for sound in SPLASHES.take().into_iter().flatten() {
            if s.tick.wrapping_sub(sound.tick) > 4 || ctx.state() != AudioContextState::Running {
                continue;
            }
            let (Ok(src), Ok(gain), Ok(pan)) = (
                ctx.create_buffer_source(),
                ctx.create_gain(),
                ctx.create_stereo_panner(),
            ) else {
                continue;
            };
            src.set_buffer(Some(&self.splash));
            src.playback_rate().set_value(sound.rate);
            gain.gain().set_value(sound.volume);
            pan.pan().set_value(sound.pan);
            let _ = src.connect_with_audio_node(&pan);
            let _ = pan.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(to);
            let _ = src.start();
        }
        let elapsed = s.tick.saturating_sub(prev).clamp(1, 4);
        let mut heard = Vec::with_capacity(5);
        // Prioritize local fire, then mix up to four other nearby sources.
        for local in [true, false] {
            for shot in &s.shots {
                // The steel rocket is heard twice: on its way down, and when it lands.
                let landed = shot.kind == ROCKET && shot.time <= shot.after;
                let name = (shot.owner, shot.kind + u8::from(landed) * 100);
                if (shot.owner == me.id) != local || heard.contains(&name) {
                    continue;
                }
                let duration = match shot.kind {
                    k if arsenal::issue(k).is_some() => {
                        if shot.style == arsenal::FAN {
                            arsenal::FAN_LIFE
                        } else {
                            arsenal::LIFE
                        }
                    }
                    2..=3 => 3,
                    FLAME | SAW => 6,
                    4 => ((shot.p - shot.end).len() * 1.4) as u32 + 2,
                    5 => GRENADE,
                    LOB | STRIKE | BEAM => shot.span,
                    ROCKET if landed => shot.after,
                    k if signature(k).is_some() => shot.span,
                    SHOCKWAVE => SHOCKWAVE_TICKS,
                    6 => RAID_TICKS,
                    _ => 14,
                };
                if duration.saturating_sub(shot.time) >= elapsed {
                    continue;
                }
                let pos = if matches!(shot.kind, 6 | 7 | ROCKET) {
                    shot.end
                } else {
                    shot.p
                };
                let delta = pos - me.p;
                let d = delta.len();
                // A shockwave leaves with the same boom as an air raid.
                let raid =
                    shot.kind == SHOCKWAVE || landed || shot.kind == 7 && shot.p.0 >= RAID_RADIUS;
                if d > 30. && !raid {
                    continue;
                }
                let Ok(src) = ctx.create_buffer_source() else {
                    return;
                };
                src.set_buffer(Some(
                    &self.samples[match shot.kind {
                        k if arsenal::issue(k).is_some() => {
                            10 + MOVES.len() + usize::from(k - arsenal::Issue::Latte as u8)
                        }
                        _ if landed => 9 + MOVES.len(),
                        _ if raid => 6,
                        LOB | STRIKE | BEAM => 3,
                        FLAME => 7,
                        SAW => 8,
                        k if k > MOVE => 8 + usize::from(k - MOVE),
                        k => k as usize - 2,
                    }],
                ));
                src.playback_rate().set_value(if raid {
                    0.93
                } else {
                    0.95 + ((s.tick + shot.owner) % 11) as f32 * 0.01
                });
                let Ok(pan) = ctx.create_stereo_panner() else {
                    return;
                };
                let Ok(gain) = ctx.create_gain() else { return };
                pan.pan()
                    .set_value(((delta.0 * 0.8 + delta.1 * 0.6) / 14.).clamp(-0.85, 0.85));
                let volume = match shot.kind {
                    // A move is a warning to everybody, but a stream of words adds up.
                    k if arsenal::issue(k).is_some() => 0.32,
                    k if k > MOVE && k != FACT => 0.7,
                    _ if local => 0.63,
                    _ => 0.32,
                };
                gain.gain().set_value(if raid {
                    (if landed { 1. } else { 0.78 }) / (1. + d * 0.036)
                } else {
                    volume / (1. + d * 0.14)
                });
                let _ = src.connect_with_audio_node(&pan);
                let _ = pan.connect_with_audio_node(&gain);
                let _ = gain.connect_with_audio_node(to);
                let _ = src.start();
                heard.push(name);
                if heard.len() >= 5 {
                    return;
                }
            }
        }
    }
}
#[test]
fn bounded_effects() {
    for k in 2..=10 {
        let pcm = waveform(k, 48000.);
        assert!(pcm.iter().all(|x| x.abs() < 1.));
        assert!(pcm.iter().any(|x| x.abs() > 0.1));
    }
}
#[test]
fn cues_are_clean_and_quieter_than_the_gun() {
    let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    // The loudest twentieth of a second.
    let loud = |x: &[f32]| x.chunks(2400).map(rms).fold(0., f32::max);
    let gun = 0.63 * loud(&waveform(2, 48000.));
    for cue in Cue::ALL {
        let pcm = chime(cue, 48000.);
        let peak = pcm.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!((0.04..0.2).contains(&peak), "{cue:?} peak {peak}");
        assert!(loud(&pcm) < gun * 0.5, "{cue:?} is too loud");
        let ends = pcm[0].abs().max(pcm[pcm.len() - 1].abs());
        assert!(ends < 0.001, "{cue:?} clicks");
        let mean = pcm.iter().sum::<f32>() / pcm.len() as f32;
        assert!(mean.abs() < 0.0001, "{cue:?} is off center");
    }
}
#[cfg(test)]
mod cue_tests {
    use super::*;
    /// Player 1 in good health, at tick 100.
    fn scene() -> State {
        let me = Player {
            id: 1,
            hp: 100,
            slot: 2,
            ammo: [0, 0, 45, 6, 1, 2, 0, 60, 1],
            ..Default::default()
        };
        let foe = Player {
            id: 2,
            team: 1,
            ..me.clone()
        };
        State {
            tick: 100,
            players: vec![me, foe],
            ..Default::default()
        }
    }
    /// What player 1 hears when `edit` happens one snapshot after `setup`.
    fn heard(setup: impl Fn(&mut State), edit: impl Fn(&mut State)) -> Vec<Cue> {
        let mut before = scene();
        setup(&mut before);
        let mut after = before.clone();
        after.tick += 2;
        edit(&mut after);
        cues(&before, &after, 1)
    }
    fn mine(edit: impl Fn(&mut Player)) -> Vec<Cue> {
        heard(|_| {}, |s| edit(&mut s.players[0]))
    }
    #[test]
    fn hits_and_kills() {
        assert_eq!(mine(|_| {}), []);
        assert_eq!(mine(|p| p.confirm = 108), [Cue::Hit]);
        assert_eq!(mine(|p| (p.confirm, p.kills) = (108, 1)), [Cue::Kill]);
        let late = heard(
            |s| s.players[0].dead = 40,
            |s| (s.players[0].dead, s.players[0].kills) = (38, 1),
        );
        assert_eq!(late, [Cue::Kill], "a rocket that lands after you fall");
        let theirs = heard(|_| {}, |s| s.players[1].confirm = 108);
        assert_eq!(theirs, []);
    }
    #[test]
    fn supplies() {
        assert_eq!(mine(|p| p.reserve[3] += 1), [Cue::Pickup]);
        assert_eq!(mine(|p| p.armor += 100), [Cue::Pickup]);
        assert_eq!(mine(|p| p.ammo[6] += 1), [Cue::Pickup]);
        assert_eq!(mine(|p| p.haul = "2 medkits".into()), [Cue::Pickup]);
        let reload = heard(
            |s| (s.players[0].ammo[2], s.players[0].reserve[2]) = (0, 2),
            |s| (s.players[0].ammo[2], s.players[0].reserve[2]) = (45, 1),
        );
        assert_eq!(reload, []);
        let kit = heard(
            |s| (s.players[0].hp, s.players[0].medkits) = (55, 1),
            |s| (s.players[0].hp, s.players[0].medkits) = (100, 0),
        );
        assert_eq!(kit, [Cue::Medkit]);
        let found = heard(|s| s.players[0].hp = 40, |s| s.players[0].hp = 100);
        assert_eq!(found, [Cue::Medkit]);
    }
    #[test]
    fn an_empty_weapon_clicks_once() {
        let last = |s: &mut State| s.players[0].ammo[2] = 1;
        let shoot = |s: &mut State| s.players[0].ammo[2] = 0;
        assert_eq!(heard(last, shoot), [Cue::Empty]);
        assert_eq!(heard(shoot, |_| {}), []);
        let spare = |s: &mut State| (s.players[0].ammo[2], s.players[0].reserve[2]) = (1, 1);
        assert_eq!(heard(spare, shoot), [], "a reload follows");
        let raid = |s: &mut State| (s.players[0].slot, s.players[0].ammo[6]) = (6, 1);
        assert_eq!(heard(raid, |s| s.players[0].ammo[6] = 0), []);
    }
    #[test]
    fn falling_and_rising() {
        assert_eq!(mine(|p| (p.hp, p.down) = (35, BLEED)), [Cue::Down]);
        let fallen = |s: &mut State| (s.players[0].hp, s.players[0].down) = (20, 900);
        let up = heard(fallen, |s| (s.players[0].hp, s.players[0].down) = (60, 0));
        assert_eq!(up, [Cue::Up]);
        let died = heard(fallen, |s| {
            let p = &mut s.players[0];
            (p.hp, p.down, p.dead, p.deaths) = (0, 0, RESPAWN, 1);
        });
        assert_eq!(died, []);
    }
    #[test]
    fn low_health_beats_once() {
        assert_eq!(mine(|p| p.hp = 29), [Cue::LowHealth]);
        assert_eq!(mine(|p| p.hp = 30), []);
        let weak = |s: &mut State| s.players[0].hp = 25;
        assert_eq!(heard(weak, |s| s.players[0].hp = 20), []);
    }
    #[test]
    fn jetpack_only_while_the_round_runs() {
        let fly = |s: &mut State| s.players[0].flying = true;
        assert_eq!(heard(fly, |_| {}), [Cue::Jetpack]);
        assert_eq!(heard(fly, |s| s.pause = INTERMISSION), []);
        let mut s = scene();
        fly(&mut s);
        s.pause = 200;
        let mut later = s.clone();
        later.pause = 198;
        assert_eq!(cues(&s, &later, 1), [], "the clock stands still");
    }
    #[test]
    fn leaving_the_zone() {
        let hill = |s: &mut State| (s.hill, s.tick) = (true, 5 * MINUTE);
        let out = |s: &mut State| s.players[0].p = V(1000., 0.);
        assert_eq!(heard(hill, out), [Cue::Zone]);
        assert_eq!(heard(|s| (hill(s), out(s)).0, |_| {}), [], "already out");
        assert_eq!(heard(|_| {}, out), [], "deathmatches have no zone");
        let jump = heard(hill, |s| {
            out(s);
            s.players[0].chute = true;
        });
        assert_eq!(jump, []);
        // The zone can also shrink away from somebody who stands still.
        let edge = |s: &mut State| {
            (s.hill, s.tick) = (true, 5 * MINUTE - 1);
            s.players[0].p = V(s.zone().0 - 0.1, 0.);
        };
        assert_eq!(heard(edge, |_| {}), [Cue::Zone]);
    }
    #[test]
    fn results() {
        let end = |s: &mut State| s.pause = INTERMISSION;
        let score = |team: usize| move |s: &mut State| s.scores[team].kills = 3;
        assert_eq!(heard(score(0), end), [Cue::Won]);
        assert_eq!(heard(score(1), end), [Cue::Lost]);
        assert_eq!(heard(|_| {}, end), [], "a draw");
        let last = |s: &mut State| {
            s.hill = true;
            (s.players[1].dead, s.players[1].deaths) = (1, 1);
        };
        assert_eq!(heard(last, end), [Cue::Won]);
        let beaten = |s: &mut State| {
            s.hill = true;
            (s.players[0].dead, s.players[0].deaths) = (1, 1);
        };
        assert_eq!(heard(beaten, end), [Cue::Lost]);
        let early = |s: &mut State| {
            beaten(s);
            s.players.push(Player {
                id: 3,
                ..s.players[1].clone()
            });
        };
        assert_eq!(heard(early, end), [Cue::Lost], "two rivals still tie");
        let watched = |s: &mut State| (s.hill, s.players[0].dead) = (true, 1);
        assert_eq!(heard(watched, end), [], "joined too late to play");
        let camp = |phase| {
            move |s: &mut State| {
                s.coop = Some(Coop {
                    phase,
                    ..Default::default()
                })
            }
        };
        assert_eq!(heard(camp(Phase::Boss), camp(Phase::Won)), [Cue::Won]);
        assert_eq!(heard(camp(Phase::Won), camp(Phase::Won)), []);
        assert_eq!(heard(camp(Phase::Wave), camp(Phase::Objective)), []);
    }
    #[test]
    fn no_false_alarms() {
        let changed = |s: &mut State| {
            let p = &mut s.players[0];
            (p.hp, p.armor, p.flying, p.confirm) = (20, 50, true, 900);
            (p.reserve[2], p.kills, p.down) = (3, 4, 50);
        };
        let mut next = scene();
        next.tick += 2;
        changed(&mut next);
        assert_eq!(cues(&State::default(), &next, 1), [], "joining");
        assert_eq!(cues(&scene(), &next, 0), [], "the title screen");
        assert_eq!(cues(&scene(), &next, 3), [], "not in the match");
        next.tick = 1;
        assert_eq!(cues(&scene(), &next, 1), [], "a new round");
        next.tick = 100 + 2 * HZ;
        assert_eq!(cues(&scene(), &next, 1), [], "a long silence");
        let respawn = heard(
            |s| (s.players[0].hp, s.players[0].dead, s.players[0].deaths) = (0, 1, 1),
            |s| {
                let p = &mut s.players[0];
                (p.hp, p.dead, p.armor, p.reserve[2]) = (100, 0, 50, 4);
            },
        );
        assert_eq!(respawn, []);
        // Down in one snapshot, already back from the dead in the next.
        let skipped = heard(
            |s| (s.players[0].hp, s.players[0].down) = (5, 2),
            |s| (s.players[0].hp, s.players[0].down, s.players[0].deaths) = (100, 0, 1),
        );
        assert_eq!(skipped, []);
    }
    #[test]
    fn never_too_many() {
        let all = mine(|p| {
            (p.hp, p.armor, p.reserve[3], p.flying) = (20, 5, 2, true);
            (p.kills, p.ammo[2]) = (1, 0);
        });
        assert_eq!(all, [Cue::LowHealth, Cue::Kill, Cue::Pickup]);
        // Ten seconds of hits in every snapshot.
        let mut started = [f64::NEG_INFINITY; CUES];
        let mut ticks = 0;
        for n in 0..300 {
            let now = n as f64 / 30.;
            if let Some(at) = Cue::Hit.start(&started, now) {
                started[Cue::Hit as usize] = at;
                ticks += 1;
            }
        }
        assert!((60..=84).contains(&ticks), "{ticks}");
        started = [f64::NEG_INFINITY; CUES];
        for cue in [Cue::Down, Cue::Zone, Cue::Medkit] {
            started[cue as usize] = cue.start(&started, 1.).unwrap();
        }
        assert_eq!(Cue::Pickup.start(&started, 1.1), None);
        assert_eq!(Cue::Won.start(&started, 1.1), Some(1.1));
        assert_eq!(Cue::Pickup.start(&started, 3.), Some(3.));
    }
    #[test]
    fn jetpack_pieces_overlap_evenly() {
        let mut started = [f64::NEG_INFINITY; CUES];
        let mut starts = vec![];
        for n in 0..60 {
            if let Some(at) = Cue::Jetpack.start(&started, n as f64 / 15.) {
                started[Cue::Jetpack as usize] = at;
                starts.push(at);
            }
        }
        assert!(starts.windows(2).all(|w| (w[1] - w[0] - 0.18).abs() < 1e-9));
    }
}

#[test]
fn splash_mix() {
    let pcm = slosh(48000.);
    assert!(pcm.iter().all(|x| x.abs() <= 1.) && pcm.iter().any(|x| x.abs() > 0.3));
    splash(10, true, V(0., 0.), 1.);
    splash(10, false, V(3., 0.), 1.);
    splash(10, false, V(17., 0.), 1.);
    let [Some(other), Some(local)] = SPLASHES.take() else {
        panic!()
    };
    assert!(other.volume < local.volume && other.pan > 0.);
    splash(12, false, V(17., 0.), 1.);
    let far = SPLASHES.take()[0].unwrap();
    assert!(far.volume < other.volume && far.rate != other.rate);
}

#[test]
fn campaign_props_have_short_distinct_quiet_reports() {
    let mut seen = std::collections::HashSet::new();
    for &w in arsenal::ALL {
        let s = prop(w, 48000.);
        assert!(s.len() <= 12000 && s.iter().all(|x| x.abs() < 0.36));
        assert!(s.iter().any(|x| x.abs() > 0.01));
        assert!(seen.insert(s[480].to_bits()));
    }
}
