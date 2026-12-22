// Procedural one-shots. Build once after a user gesture, then reuse the PCM.
use rumble_sim::*;
use web_sys::{AudioBuffer, AudioContext, AudioNode};
pub struct Bank {
    samples: Vec<AudioBuffer>,
}
fn waveform(k: usize, rate: f32) -> Vec<f32> {
    let mut seed = 51973u32;
    let (duration, bass, decay, crack): (f32, f32, f32, f32) = match k {
        2 => (0.21, 114., 34., 1.05),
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
impl Bank {
    pub fn new(ctx: &AudioContext) -> Option<Self> {
        let mut samples = vec![];
        for k in 2..=10 {
            let data = waveform(k, ctx.sample_rate());
            let buf = ctx
                .create_buffer(1, data.len() as u32, ctx.sample_rate())
                .ok()?;
            buf.copy_to_channel(&data, 0).ok()?;
            samples.push(buf);
        }
        Some(Self { samples })
    }
    pub fn mix(&self, ctx: &AudioContext, to: &AudioNode, s: &State, prev: u32, me: &Player) {
        if s.tick == prev {
            return;
        }
        let elapsed = s.tick.saturating_sub(prev).clamp(1, 4);
        let mut heard = Vec::with_capacity(5);
        // Prioritize local fire, then mix up to four other nearby sources.
        for local in [true, false] {
            for shot in &s.shots {
                if (shot.owner == me.id) != local || heard.contains(&(shot.owner, shot.kind)) {
                    continue;
                }
                let duration = match shot.kind {
                    2..=3 => 3,
                    FLAME | SAW => 6,
                    4 => ((shot.p - shot.end).len() * 1.4) as u32 + 2,
                    5 => 42,
                    LOB | STRIKE | BEAM => shot.span,
                    SHOCKWAVE => SHOCKWAVE_TICKS,
                    6 => RAID_TICKS,
                    _ => 14,
                };
                if duration.saturating_sub(shot.time) >= elapsed {
                    continue;
                }
                let pos = if shot.kind == 7 || shot.kind == 6 {
                    shot.end
                } else {
                    shot.p
                };
                let delta = pos - me.p;
                let d = delta.len();
                // A shockwave leaves with the same boom as an air raid.
                let raid = shot.kind == SHOCKWAVE || shot.kind == 7 && shot.p.0 >= RAID_RADIUS;
                if d > 30. && !raid {
                    continue;
                }
                let Ok(src) = ctx.create_buffer_source() else {
                    return;
                };
                src.set_buffer(Some(
                    &self.samples[match shot.kind {
                        _ if raid => 6,
                        LOB | STRIKE | BEAM => 3,
                        FLAME => 7,
                        SAW => 8,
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
                let volume = if local { 0.63 } else { 0.32 };
                gain.gain().set_value(if raid {
                    0.78 / (1. + d * 0.036)
                } else {
                    volume / (1. + d * 0.14)
                });
                let _ = src.connect_with_audio_node(&pan);
                let _ = pan.connect_with_audio_node(&gain);
                let _ = gain.connect_with_audio_node(to);
                let _ = src.start();
                heard.push((shot.owner, shot.kind));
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
