// Schedule against the audio clock so drum timing is independent of frame rate.
use relay_sim::TRACKS;
use std::f32::consts::TAU;
use web_sys::{AudioBuffer, AudioContext, GainNode};

pub struct Deck {
    sounds: Vec<AudioBuffer>,
    bus: GainNode,
    track: usize,
    next: f64,
    step: usize,
    level: f32,
}

fn voice(index: usize, rate: f32) -> Vec<f32> {
    let seconds = [0.48, 0.29, 0.09, 0.32, 0.52, 0.72, 1.8, 0.16][index];
    let mut seed = 1918u32;
    let mut prev = 0.;
    let mut lp = 0.;
    let mut out = Vec::new();
    for n in 0..(rate * seconds) as usize {
        let t = n as f32 / rate;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed >> 8) as f32 / 8388608. - 1.;
        lp += 0.28 * (noise - lp);
        let hp = noise - prev;
        prev = noise;
        let env = |k: f32| (-k * t).exp();
        let sine = |f: f32| (TAU * t * f).sin();
        let wave = match index {
            0 => {
                ((TAU * (49. * t + 2.8 * (1. - env(49.)))).sin() * 2.3).tanh() * env(9.)
                    + noise * env(280.) * 0.45
            }
            1 => (noise - lp) * env(16.) * 0.77 + sine(186.) * env(32.) * 0.7 + lp * env(9.) * 0.32,
            2 | 3 => {
                (hp * 0.32 + 0.14 * sine(7245.) * sine(4133.))
                    * env(if index == 2 { 58. } else { 13. })
            }
            4 => ((sine(55.) + 0.27 * sine(110.) + 0.12 * sine(165.)) * 1.8).tanh() * env(6.),
            5 => {
                ((TAU * t * 220. + 3.5 * env(12.) * sine(330.)).sin() + sine(221.2) * 0.41)
                    * env(5.3)
            }
            6 => {
                (sine(110.) + sine(130.81) + sine(164.81) + sine(246.94) * 0.6)
                    * 0.32
                    * env(1.9)
                    * (1. - env(14.))
            }
            _ => (sine(870.) + sine(1423.) * 0.43 + hp * 0.2) * env(34.),
        };
        out.push(wave * (t * 1800.).min(1.) * ((seconds - t) * 45.).min(1.));
    }
    out
}

impl Deck {
    pub fn new(ctx: &AudioContext) -> Option<Self> {
        let bus = ctx.create_gain().ok()?;
        bus.gain().set_value(0.);
        bus.connect_with_audio_node(&ctx.destination()).ok()?;
        let mut sounds = vec![];
        for i in 0..8 {
            let data = voice(i, ctx.sample_rate());
            let buf = ctx
                .create_buffer(1, data.len() as u32, ctx.sample_rate())
                .ok()?;
            buf.copy_to_channel(&data, 0).ok()?;
            sounds.push(buf);
        }
        Some(Self {
            sounds,
            bus,
            track: usize::MAX,
            next: 0.,
            step: 0,
            level: 0.,
        })
    }
    fn play(&self, ctx: &AudioContext, i: usize, at: f64, pitch: i32, level: f32) {
        let Ok(src) = ctx.create_buffer_source() else {
            return;
        };
        let Ok(g) = ctx.create_gain() else { return };
        src.set_buffer(Some(&self.sounds[i]));
        src.playback_rate().set_value(2f32.powf(pitch as f32 / 12.));
        g.gain().set_value(level);
        let _ = src.connect_with_audio_node(&g);
        let _ = g.connect_with_audio_node(&self.bus);
        let _ = src.start_with_when(at);
    }
    pub fn schedule(&mut self, ctx: &AudioContext, track: usize, mute: bool, pause: bool) {
        let now = ctx.current_time();
        let level = if mute {
            0.
        } else if pause {
            0.058
        } else {
            0.115
        };
        if self.level != level {
            let _ = self.bus.gain().set_target_at_time(level, now, 0.025);
            self.level = level;
        }
        if self.track != track {
            self.track = track;
            self.step = 0;
            self.next = self.next.max(now + 0.03);
        }
        if self.next < now {
            self.next = now + 0.025;
        }
        let sixteenth = 15. / TRACKS[track].1 as f64;
        let techno = track < 2;
        while self.next < now + 0.38 {
            let n = self.step % 16;
            let bar = self.step / 16 % 32;
            let at = self.next
                + if !techno && n % 2 == 1 {
                    sixteenth * 0.14
                } else {
                    0.
                };
            self.next += sixteenth;
            self.step += 1;
            if mute {
                continue;
            }
            let root = [
                [0, 0, -2, 3],
                [-3, 0, -3, 4],
                [-4, -4, -1, -6],
                [1, -2, -4, -2],
            ][track][bar / 2 % 4];
            let kick = [0x1111u16, 0x1111, 0x4521, 0x4981][track] & (1 << n) != 0;
            let breakdown = (14..16).contains(&bar);
            if kick && !breakdown {
                self.play(ctx, 0, at, if techno { 1 } else { -2 }, 0.96);
            }
            if n == 4 || n == 12 || bar % 8 == 7 && n == 15 {
                self.play(ctx, 1, at, if techno { 2 } else { -2 }, 0.79);
            }
            if n % 2 == 0 || bar % 4 == 3 || track == 1 {
                let open = techno && n % 4 == 2;
                self.play(
                    ctx,
                    if open { 3 } else { 2 },
                    at,
                    (n % 3) as i32,
                    if open { 0.53 } else { 0.31 },
                );
            }
            if bar % 8 == 7 && n >= 12 {
                self.play(ctx, 7, at, (n as i32 - 12) * 2, 0.29);
            }
            if n == 0 && (!techno || bar % 2 == 0) {
                self.play(ctx, 6, at, root, 0.37);
            }
            if !breakdown
                && (if techno {
                    n % 4 == 2 || n == 15
                } else {
                    kick || n == 10
                })
            {
                self.play(ctx, 4, at, root + if n == 15 { 7 } else { 0 }, 0.71);
            }
            let melody = [
                [0, 7, 12, 3, 10, 7, 15, 12],
                [0, 12, 7, 0, 3, 15, 10, 7],
                [7, 3, 0, -2, 7, 10, 3, 0],
                [0, 3, 7, 5, 12, 10, 7, 3],
            ][track];
            if (bar % 8 < 6 || breakdown)
                && (if techno {
                    n % 4 == 1 || bar >= 16 && n % 4 == 3
                } else {
                    n == 2 || n == 7 || n == 14
                })
            {
                let note = root + melody[(n / 2 + bar * 3) % 8];
                self.play(ctx, 5, at, note, 0.27);
                self.play(ctx, 5, at + sixteenth * 3., note, 0.085);
            }
        }
    }
}

#[test]
fn music_samples_are_finite() {
    for i in 0..8 {
        let v = voice(i, 44100.);
        assert!(v.iter().all(|s| s.is_finite()));
        assert!(v.iter().any(|s| s.abs() > 0.1));
    }
}
