//! Ten songs, in the order of `TRACKS` in the simulation crate.
use crate::drums::*;
use crate::dsp::*;
use crate::studio::*;

mod black_ice;
mod freight_train;
mod front_range;
mod mile_high;
mod neon_canyon;
mod night_shift;
mod rust_and_dust;
mod sopapilla_stomp;
mod victory_lap;
mod voltage_run;

/// The song, its mix before mastering and how loud it should end up.
pub type Make = fn() -> (Song, Desk, f32);
pub const ALL: [Make; 10] = [
    voltage_run::make,
    freight_train::make,
    night_shift::make,
    rust_and_dust::make,
    mile_high::make,
    neon_canyon::make,
    black_ice::make,
    front_range::make,
    sopapilla_stomp::make,
    victory_lap::make,
];

/// A kick drum part, and its hits for the sidechain.
fn kicks(s: &mut Song, k: Kick, line: impl Fn(usize) -> &'static str) -> (Stereo, Vec<(f64, f32)>) {
    let (mut b, mut hits) = (s.tape(), vec![]);
    s.beat(line, |at, v, _, r| {
        kick(&mut b, at, k, v, r);
        hits.push((at, v));
    });
    (b, hits)
}
/// Closed and open hats on one tape. A closed hat cuts an open one short.
fn hats(
    s: &mut Song,
    m: [Metal; 2],
    closed: impl Fn(usize) -> &'static str,
    open: impl Fn(usize) -> &'static str,
) -> Stereo {
    let mut b = s.tape();
    let two = s.six() * 1.9;
    s.beat(closed, |at, v, _, r| metal(&mut b, at, m[0], v, 1., r));
    s.beat(open, |at, v, _, r| metal(&mut b, at, m[1], v, two, r));
    b
}
/// Crashes on the first beat of these bars, and noise that rises into them.
fn arrivals(s: &mut Song, crash: &[usize], rise: &[usize]) -> Stereo {
    let mut b = s.tape();
    let bar = s.six() * 16.;
    for (n, a) in s.order() {
        if crash.contains(&a) {
            metal(&mut b, s.at(n, 0.), CRASH, 0.8, 9., &mut s.r);
            sweep(&mut b, s.at(n, 0.), bar, 5000., 300., 0.12, &mut s.r);
        }
        if rise.contains(&a) {
            let len = bar * 2.;
            let from = s.at(n, 0.) - len as f64;
            sweep(&mut b, from, len, 500., 9000., 0.3, &mut s.r);
        }
    }
    b
}
