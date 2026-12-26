//! What the champions' signature moves sound like, in the order of `MOVES`.
use rumble_sim::*;
use std::f32::consts::{PI, TAU};

/// Seconds each one lasts. Facts sound once for every word. The last is the rocket's crash.
const LENGTH: [f32; MOVES.len() + 1] = [DESCENT as f32 / HZ as f32, 1.7, 2.8, 0.13, 2.4, 2.6, 2.];
/// The sound of the move of champion `n`, counted from zero. After the last: the crash.
pub fn theme(n: usize, rate: f32) -> Vec<f32> {
    let long = LENGTH[n];
    let mut seed = 77291u32 + n as u32;
    let (mut low, mut mid, mut phase) = (0f32, 0f32, 0f32);
    let saw = |x: f32| 2. * x.fract() - 1.;
    // A short burst that starts at `at` and dies away at `rate`.
    let burst = |t: f32, at: f32, decay: f32| {
        if t < at {
            0.
        } else {
            (-(t - at) * decay).exp()
        }
    };
    (0..(long * rate) as usize)
        .map(|i| {
            let t = i as f32 / rate;
            let u = t / long;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = (seed >> 8) as f32 / 8388608. - 1.;
            low += (noise - low) * 0.05;
            mid += (noise - mid) * 0.35;
            let mut tone = |hz: f32| {
                phase = (phase + hz / rate).fract();
                phase
            };
            let dry = match n {
                // Engines that come closer, and a whistle that falls.
                0 => {
                    let fall = (tone(1500. - 1050. * u) * TAU).sin() * 0.22 * (1. - u * 0.6);
                    (low * 5. + mid * 0.7) * (0.15 + 0.85 * u * u) * (0.8 + 0.2 * (t * 170.).sin())
                        + fall
                }
                // Tiny voices that squeak, each on its own squelch.
                1 => {
                    let step = (t * 9.).floor();
                    let x = (t * 9.).fract();
                    let base = 620. + 330. * (step * 2.4).sin();
                    let squeak = (tone(base * (1. + 0.7 * (x * PI).sin())) * TAU).sin();
                    let wet = mid * (0.6 + 0.4 * (t * 190.).sin()) * (-x * 9.).exp();
                    (squeak * 0.4 * (x * PI).sin().powi(2) + wet) * (1. - 0.5 * u)
                }
                // Heavy iron passes by once every turn, faster and faster.
                2 => {
                    let turn = t * (1.6 + 0.5 * t);
                    let pass = (0.5 + 0.5 * (turn * TAU).sin()).powi(4);
                    (mid * 1.1 + low * 3.2) * (0.08 + pass)
                        + (tone(58. + 34. * pass) * TAU).sin() * 0.35 * pass
                }
                // One word at four times normal speed: a buzz through two vowels.
                3 => {
                    let buzz = saw(tone(205. - 60. * u));
                    let vowel = (t * TAU * 720.).sin() * (1. - u) + (t * TAU * 1250.).sin() * u;
                    (buzz * 0.4 + buzz.abs() * vowel * 0.6 + noise * 0.5 * (-t * 90.).exp())
                        * (u * PI).sin().sqrt()
                }
                // A hundred hard little legs, claws, and a brass call to order.
                4 => {
                    let x = (t * 26.).fract();
                    let legs = (noise * 0.7 + (t * 7400.).sin() * 0.3) * (-x * 11.).exp();
                    let claws = (0..6)
                        .map(|k| burst(t, 0.35 + 0.33 * k as f32, 70.))
                        .sum::<f32>()
                        * (noise + (t * 13_000.).sin());
                    let call = if t < 0.16 { 233. } else { 349.2 };
                    let horn = saw(tone(call)) * 0.3 * burst(t, 0., 2.6);
                    legs * 0.5 + claws * 0.45 + low * 2.6 + horn
                }
                // Tons of steel hit the street, break up, and go off twice more.
                6 => {
                    let boom = (tone(34. + 95. * (-t * 9.).exp()) * TAU).sin();
                    let clang: f32 = [(0., 211.), (0.31, 287.), (0.58, 173.), (0.94, 341.)]
                        .into_iter()
                        .map(|(at, hz)| {
                            let ring = [1., 1.51, 2.76, 4.07]
                                .into_iter()
                                .map(|k| (t * TAU * hz * k).sin())
                                .sum::<f32>();
                            burst(t, at, 8.) * ring
                        })
                        .sum();
                    let blasts = burst(t, 0., 3.4) + 0.6 * (burst(t, 0.42, 7.) + burst(t, 0.7, 7.));
                    boom * 1.5 * burst(t, 0., 2.2)
                        + (low * 6. + mid * 1.3) * blasts
                        + noise * 1.4 * burst(t, 0., 22.)
                        + clang * 0.22
                }
                // A two-stroke engine the size of a car. It leaves and comes back.
                _ => {
                    let near = 0.35 + 0.65 * (u * PI).cos().powi(2);
                    let rev = 58. + 16. * (t * 19.).sin() + 26. * near;
                    let p = tone(rev);
                    let chop = 0.65 + 0.35 * (t * TAU * 7.5).sin();
                    (saw(p) * 0.45 + saw(p * 2.) * 0.3 + mid * 0.6 + saw(t * 910.) * 0.12)
                        * near
                        * chop
                }
            };
            // Both ends fade, so nothing clicks.
            dry.tanh() * 0.62 * (t * 160.).min(1.) * ((long - t) * 25.).clamp(0., 1.)
        })
        .collect()
}
#[test]
fn every_move_has_a_clean_sound() {
    for n in 0..=MOVES.len() {
        let pcm = theme(n, 48000.);
        let peak = pcm.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!((0.2..0.9).contains(&peak), "{n}: {peak}");
        assert!(pcm[0].abs() < 0.001 && pcm[pcm.len() - 1].abs() < 0.001);
        let rms = (pcm.iter().map(|v| v * v).sum::<f32>() / pcm.len() as f32).sqrt();
        assert!((0.05..0.45).contains(&rms), "{n}: {rms}");
    }
}
