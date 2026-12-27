//! Keeps frames on time. A change of resolution replaces every render target, which is a
//! stutter of its own, so it takes few steps and does not keep trying what failed before.

/// Shares of the full resolution, along each side.
const STEPS: [f32; 5] = [1., 0.86, 0.74, 0.64, 0.56];
/// A frame that took longer missed its turn on a screen with 60 of them a second.
const LATE: f32 = 0.0215;
/// Seconds to look at before each decision.
const LOOK: f32 = 1.2;

#[derive(PartialEq, Debug)]
pub enum Verdict {
    Keep,
    Resize,
    /// The lowest resolution is not enough: drop effects.
    Simplify,
}
pub struct Pace {
    seen: f32,
    frames: u32,
    late: u32,
    strikes: u32,
    step: usize,
    /// Seconds without trouble, and how many it takes to try a higher resolution.
    calm: f32,
    patience: f32,
}
impl Default for Pace {
    fn default() -> Self {
        Self {
            seen: 0.,
            frames: 0,
            late: 0,
            strikes: 0,
            step: 0,
            calm: 0.,
            patience: 10.,
        }
    }
}
impl Pace {
    pub fn scale(&self) -> f32 {
        STEPS[self.step]
    }
    pub fn frame(&mut self, dt: f32) -> Verdict {
        // Loading or a hidden tab says nothing about how fast this machine draws.
        if dt <= 0. || dt > 0.25 {
            (self.seen, self.frames, self.late) = (0., 0, 0);
            return Verdict::Keep;
        }
        self.seen += dt;
        self.frames += 1;
        self.late += u32::from(dt > LATE);
        if self.seen < LOOK {
            return Verdict::Keep;
        }
        let late = self.late as f32 / self.frames as f32;
        let look = std::mem::take(&mut self.seen);
        (self.frames, self.late) = (0, 0);
        if late < 0.08 {
            self.strikes = 0;
            self.calm += look;
            if self.step > 0 && self.calm > self.patience {
                self.step -= 1;
                self.calm = 0.;
                return Verdict::Resize;
            }
            return Verdict::Keep;
        }
        // Other programs cause short trouble too. Only trouble that lasts counts.
        self.strikes += if late > 0.5 { 2 } else { 1 };
        if self.strikes < 2 {
            return Verdict::Keep;
        }
        self.strikes = 0;
        // This resolution did not hold, so wait longer before the next attempt.
        self.patience = (self.patience * 2.).min(320.);
        self.calm = 0.;
        if self.step + 1 < STEPS.len() {
            self.step += 1;
            Verdict::Resize
        } else if late > 0.3 {
            Verdict::Simplify
        } else {
            Verdict::Keep
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Runs for so many seconds on a machine that takes `cost` seconds at full resolution.
    fn run(p: &mut Pace, cost: f32, seconds: f32) -> usize {
        let (mut t, mut changes) = (0., 0);
        while t < seconds {
            let need = cost * p.scale() * p.scale();
            let dt = (need * 60.).ceil().max(1.) / 60.;
            changes += usize::from(p.frame(dt) != Verdict::Keep);
            t += dt;
        }
        changes
    }
    #[test]
    fn a_fast_machine_never_changes() {
        assert_eq!(run(&mut Pace::default(), 0.012, 120.), 0);
    }
    #[test]
    fn a_slower_machine_settles_and_rarely_tries_again() {
        let mut p = Pace::default();
        assert_eq!(run(&mut p, 0.021, 10.), 1);
        assert_eq!(p.scale(), STEPS[1]);
        assert!(run(&mut p, 0.021, 300.) <= 8);
    }
    #[test]
    fn a_hopeless_machine_drops_effects() {
        let mut p = Pace::default();
        run(&mut p, 0.2, 20.);
        assert_eq!(p.scale(), STEPS[4]);
        assert_eq!(
            (0..200)
                .filter(|_| p.frame(0.05) == Verdict::Simplify)
                .count(),
            8
        );
    }
    #[test]
    fn single_hitches_and_loading_change_nothing() {
        let mut p = Pace::default();
        for i in 1..6000 {
            let dt = match i {
                i if i % 900 == 0 => 2.,
                i if i % 40 == 0 => 0.05,
                _ => 1. / 60.,
            };
            assert_eq!(p.frame(dt), Verdict::Keep);
        }
    }
}
