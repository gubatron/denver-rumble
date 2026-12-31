//! What a body remembers from one frame to the next, so that feet stay where they were
//! put down, and nothing about a fighter changes from one moment to another.
use super::{
    cloth::Cape,
    ragdoll::{Blow, Ragdoll},
    *,
};
use std::f32::consts::{PI, TAU};
/// How far ahead of the hips a foot lands and how far behind it leaves the ground.
const AHEAD: f32 = 0.28;
const BEHIND: f32 = 0.38;
/// Seconds a foot takes to find a better place under somebody who stands.
const SHUFFLE: f32 = 0.23;
/// Something that is pulled to its place and swings past it a little.
#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    v: f32,
}
impl Spring {
    /// `pull` is how fast it goes, in radians per second. `calm` is one if it never swings past.
    fn step(&mut self, goal: f32, pull: f32, calm: f32, dt: f32) {
        // Implicit, so a slow frame cannot blow it up.
        let k = pull * pull * dt;
        self.v = (self.v + (goal - self.at) * k) / (1. + 2. * calm * pull * dt + k * dt);
        self.at += self.v * dt;
    }
}
/// Move `x` towards `goal`. The same after a second at any frame rate.
fn ease(x: &mut f32, goal: f32, rate: f32, dt: f32) {
    *x += (goal - *x) * (1. - (-rate * dt).exp());
}
fn smooth(u: f32) -> f32 {
    u * u * (3. - 2. * u)
}
/// The angle from `a` to `b`, positive towards the right hand.
fn angle(a: V, b: V) -> f32 {
    (a.0 * b.1 - a.1 * b.0).atan2(a.dot(b))
}
#[derive(Clone, Copy)]
pub(super) struct Foot {
    pub at: V,
    pub face: V,
    /// How high it is off the ground.
    pub lift: f32,
    /// How far through its step, or one when it stands.
    u: f32,
}
impl Foot {
    /// Go on to `u` of a step that ends at `goal`, from wherever the foot is now.
    fn reach(&mut self, u: f32, goal: V, face: V) {
        let (was, now) = (smooth(self.u), smooth(u));
        let part = ((now - was) / (1. - was).max(1e-4)).clamp(0., 1.);
        self.at = self.at + (goal - self.at) * part;
        self.face = (self.face + (face - self.face) * part).unit();
        self.u = u;
    }
    pub fn swinging(&self) -> Option<f32> {
        (self.u < 1.).then_some(self.u)
    }
}
#[derive(Default)]
pub(super) struct Gait {
    pub id: u32,
    at: V,
    dir: V,
    height: f32,
    seen: f32,
    speed: V,
    /// Steps taken, in pairs.
    cycle: f32,
    feet: Option<[Foot; 2]>,
    going: bool,
    lean: [Spring; 2],
    squash: Spring,
    /// How fast the aim turns, in radians per second.
    turn: f32,
    pub twist: f32,
    /// From standing to lying on the elbows, and from the ground to the air.
    pub low: f32,
    pub air: f32,
    pub load: f32,
    /// From one, as another weapon comes up, to zero.
    pub draw: f32,
    slot: u8,
    /// Alive in the last frame.
    alive: bool,
    cape: Cape,
    /// How much of the cape hangs free. Nothing moves it under a body on the ground.
    loose: f32,
    pub fall: Option<Box<Fall>>,
}
/// A body that physics has taken over, and what it dropped.
pub(super) struct Fall {
    pub doll: Ragdoll,
    pub gun: models::Pose,
    speed: V,
    floor: f32,
    /// Where the floor is going.
    sinking: f32,
    pub age: f32,
}
impl Fall {
    /// Where the weapon is by now: it drops, turns onto its side and stays there.
    pub fn dropped(&self, size: f32) -> models::Pose {
        let low = self.floor + 0.07 * size;
        let fall = self.gun.o[1] - low;
        let time = (fall.max(0.01) / 4.9).sqrt();
        let u = (self.age / time).min(1.);
        let mut to = self.gun;
        let ahead = V(to.x[0], to.x[2]).unit();
        (to.x, to.z) = (pt(ahead, 0.), pt(V(-ahead.1, ahead.0), 0.));
        // It slides a little further once it is down.
        let far = time * u + 0.12 * (1. - (-(self.age - time).max(0.) * 9.).exp());
        to.o = pt(
            V(to.o[0], to.o[2]) + self.speed * far,
            low + fall.max(0.) * (1. - u * u),
        );
        let mut gun = self.gun.towards(to, u * u);
        gun.o = to.o;
        gun
    }
}
impl Gait {
    pub fn speed(&self) -> V {
        self.speed
    }
    /// Radians, for whatever swings with every pair of steps.
    pub fn phase(&self) -> f32 {
        self.cycle * TAU
    }
    pub fn feet(&self) -> Option<&[Foot; 2]> {
        self.feet.as_ref()
    }
    /// How far the body leans along `way`, in radians.
    pub fn lean(&self, way: V) -> f32 {
        V(self.lean[0].at, self.lean[1].at).dot(way)
    }
    /// How far the hips give way after a landing.
    pub fn squash(&self) -> f32 {
        self.squash.at.clamp(-0.05, 0.3)
    }
    /// Heavy things come around a little later than the eyes.
    pub fn lag(&self) -> f32 {
        (self.turn * 0.035).clamp(-0.3, 0.3)
    }
    pub fn follow(&mut self, p: &Player, size: f32, t: f32, walls: &[Cover]) {
        let dt = t - self.seen;
        let lost = self.id != p.id || !(0. ..0.5).contains(&dt) || (p.p - self.at).len() > 3.;
        if lost {
            // A paused tab does not stand the dead up again.
            let fall = self.fall.take().filter(|_| self.id == p.id && p.dead > 0);
            *self = Self {
                fall,
                id: p.id,
                at: p.p,
                dir: p.dir,
                height: p.height,
                seen: t,
                slot: p.slot,
                low: f32::from(u8::from(p.down > 0)),
                ..Self::default()
            };
        }
        if !lost && dt <= 0.001 {
            return;
        }
        let dt = if lost { 0. } else { dt };
        self.seen = t;
        let step = p.p - self.at;
        self.at = p.p;
        let was = self.speed;
        if dt > 0. {
            self.speed = was + (step * (1. / dt) - was) * (1. - (-14. * dt).exp());
            let push = (self.speed - was) * (1. / dt);
            for (spring, a) in self.lean.iter_mut().zip([push.0, push.1]) {
                spring.step((a * 0.011).clamp(-0.26, 0.26), 11., 0.55, dt);
            }
            ease(&mut self.turn, angle(self.dir, p.dir) / dt, 16., dt);
        }
        self.dir = p.dir;
        // The server lowers whoever is dead without telling, so they do not land.
        let airborne = p.dead == 0 && (p.height > 0. && !on_roof(p.height) || p.chute);
        let fell = if dt > 0. {
            (self.height - p.height) / dt
        } else {
            0.
        };
        if !airborne && self.air > 0.5 {
            self.squash.v += fell.clamp(1.5, 8.) * 0.42;
            self.air = 0.5;
        }
        self.height = p.height;
        self.squash.step(0., 15., 0.5, dt);
        let on = |b: bool| f32::from(u8::from(b));
        ease(&mut self.air, on(airborne), 14., dt);
        ease(&mut self.low, on(p.down > 0 && p.dead == 0), 9., dt);
        ease(&mut self.load, on(p.load > 0 && p.dead == 0), 12., dt);
        if self.slot != p.slot {
            self.slot = p.slot;
            self.draw = 1.;
        }
        self.draw = (self.draw - dt / 0.28).max(0.);
        self.walk(p, size, step, airborne, dt);
        self.fall(p, size, dt, walls);
        if p.hero > 1 {
            let up = p.dead == 0 && p.down == 0;
            ease(&mut self.loose, on(up), 10., dt);
            let tall = p.height + 1.46 * size * (1. - 0.6 * self.low);
            let back = pt(p.dir, 0.).map(|v| -v);
            let neck = pt(p.p - p.dir * (0.2 * size), tall);
            let floor = if on_roof(p.height) { p.height } else { 0. };
            self.cape.step(dt, neck, back, self.speed, floor);
        }
    }
    pub fn cape(&self) -> [[f32; 4]; 2] {
        self.cape
            .offsets()
            .map(|[x, y, z, _]| [x, y, z, 1.].map(|v| v * self.loose))
    }
    /// Let go of whoever just died, and keep whoever fell moving.
    fn fall(&mut self, p: &Player, size: f32, dt: f32, walls: &[Cover]) {
        let died = std::mem::replace(&mut self.alive, p.dead == 0) && p.dead > 0;
        if p.dead == 0 {
            self.fall = None;
        } else if died && models::falls(p) {
            let (joints, front, gun) = models::joints(p, self);
            // Someone shot out of the air falls onto whatever is under them.
            let under = surface(walls, p.p);
            let floor = if p.height > under - 0.05 { under } else { 0. };
            let blow = Blow {
                way: p.fall,
                weapon: p.hit_weapon,
                seed: p.id * 31 + p.deaths,
            };
            self.fall = Some(Box::new(Fall {
                doll: Ragdoll::new(&joints, front, size, self.speed, blow, floor),
                gun,
                speed: self.speed * 0.6 + p.fall * 0.8,
                floor,
                sinking: floor,
                age: 0.,
            }));
        }
        if let Some(f) = &mut self.fall {
            // The roof under a body can be blown away.
            let under = surface(walls, p.p);
            if under < f.floor - 0.01 {
                f.doll.sink(under);
                f.sinking = under;
            }
            let was = f.floor;
            ease(&mut f.floor, f.sinking.min(was), 9., dt);
            f.doll.step(dt, walls);
            f.age += dt;
        }
    }
    fn walk(&mut self, p: &Player, k: f32, step: V, airborne: bool, dt: f32) {
        let fast = self.speed.len();
        let moving = fast > 0.5 && !airborne && p.dead == 0;
        let way = self.speed.unit();
        // Hips turn into the run as far as they can. Beyond that the feet go backwards.
        let mut side = if moving { angle(p.dir, way) } else { 0. };
        let limit = if self.twist.abs() > 1. { 2.0 } else { 1.8 };
        if side.abs() > limit {
            side -= PI.copysign(side);
        }
        ease(&mut self.twist, side.clamp(-1.15, 1.15), 9., dt);
        let face = p.dir.rot(self.twist);
        // Slow walkers keep one foot on the ground. Runners leave it between short contacts.
        let length = k * (0.8 + 0.34 * fast / k).min(3.7);
        let duty = ((AHEAD + BEHIND) * k / length).clamp(0.16, 0.62);
        let place = |i: usize, spread: f32| {
            let s = [-1., 1.][i];
            p.p + V(-face.1, face.0) * (s * spread * k)
        };
        let stand = |i: usize| place(i, 0.17) + face * ([-0.07, 0.07][i] * k);
        let low = p.down > 0;
        let feet = self.feet.get_or_insert_with(|| {
            [0, 1].map(|i| Foot {
                at: stand(i),
                face,
                lift: 0.,
                u: 1.,
            })
        });
        if airborne || low {
            self.going = false;
            for (i, f) in feet.iter_mut().enumerate() {
                *f = Foot {
                    at: stand(i),
                    face,
                    lift: 0.,
                    u: 1.,
                };
            }
            self.cycle += step.len() * 0.46 / k;
            return;
        }
        if !moving {
            self.going = false;
            let error = |i: usize, f: &Foot| {
                (stand(i) - f.at).len() / (0.17 * k) + angle(f.face, face).abs() / 0.6
            };
            let busy = feet.iter().any(|f| f.u < 1.);
            if !busy && p.dead == 0 {
                let worst = usize::from(error(1, &feet[1]) > error(0, &feet[0]));
                if error(worst, &feet[worst]) > 1. {
                    feet[worst].u = 0.;
                }
            }
            for (i, f) in feet.iter_mut().enumerate() {
                if f.u < 1. {
                    let u = (f.u + dt / SHUFFLE).min(1.);
                    f.reach(u, stand(i), face);
                    ease(&mut f.lift, 0.075 * k * (PI * u).sin(), 40., dt);
                }
                if f.u >= 1. {
                    ease(&mut f.lift, 0., 40., dt);
                }
            }
            return;
        }
        if !std::mem::replace(&mut self.going, true) {
            // Set off with the foot that is further behind.
            let last = usize::from((feet[1].at - feet[0].at).dot(way) < 0.);
            self.cycle = (duty - 0.5 * last as f32).rem_euclid(1.) + 1e-4;
        }
        self.cycle += step.len() / length;
        let pace = (fast / 6. / k).min(1.4);
        // Running puts the feet closer to one line.
        let spread = 0.16 - 0.05 * pace.min(1.);
        for (i, f) in feet.iter_mut().enumerate() {
            let phase = (self.cycle + 0.5 * i as f32).rem_euclid(1.);
            if phase < duty {
                f.u = 1.;
                ease(&mut f.lift, 0., 60., dt);
                // Someone who changes direction can outrun a foot.
                let off = f.at - p.p;
                let far = 0.62 * k;
                if off.len() > far {
                    f.at = p.p + off.unit() * far;
                }
                continue;
            }
            let u = (phase - duty) / (1. - duty);
            if u < f.u {
                f.u = 0.;
            }
            let ahead = AHEAD * k + (1. - u) * (1. - duty) * length;
            f.reach(u, place(i, spread) + way * ahead, face);
            // The heel comes up behind first, then the knee carries it forward.
            let up = (PI * u.powf(0.75)).sin() * (0.1 + 0.26 * pace) * k;
            ease(&mut f.lift, up, 45., dt);
        }
    }
    /// Where in a stride the body is: one when a foot carries it, minus one between feet.
    pub fn weight(&self) -> f32 {
        let fast = self.speed.len();
        let duty = ((AHEAD + BEHIND) / (0.8 + 0.34 * fast)).clamp(0.16, 0.62);
        ((self.cycle - duty * 0.5) * 2. * TAU).cos()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn runner(p: V, dir: V) -> Player {
        Player {
            id: 4,
            p,
            dir,
            hp: 100,
            slot: 2,
            ..Default::default()
        }
    }
    #[test]
    fn a_foot_on_the_ground_stays_where_it_is() {
        for (speed, aim) in [(1.5, 0.), (3., 1.2), (6.2, 0.), (6.2, 3.), (9.6, 0.4)] {
            for hz in [30., 60., 144.] {
                let mut g = Gait::default();
                let mut p = runner(V(0., 0.), V(1., 0.).rot(aim));
                let (mut held, mut steps, mut last) = (0, 0, [None; 2]);
                for i in 1..(4. * hz) as i32 {
                    let t = 5. + i as f32 / hz;
                    p.p = V(speed * i as f32 / hz, 0.);
                    g.follow(&p, 1., t, &[]);
                    if (i as f32) < hz {
                        continue;
                    }
                    for (f, last) in g.feet().unwrap().iter().zip(&mut last) {
                        assert!((f.at - p.p).len() < 2.2, "{speed}: a foot was left behind");
                        assert!((0. ..0.6).contains(&f.lift));
                        let down = f.swinging().is_none().then_some(f.at);
                        if let (Some(a), Some(b)) = (down, *last) {
                            let b: V = b;
                            assert!((a - b).len() < 0.02, "{speed} at {hz} Hz slides");
                            held += 1;
                        }
                        steps += i32::from(last.is_none() && down.is_some());
                        *last = down;
                    }
                }
                assert!(held > 10, "{speed} at {hz} Hz never stands");
                let rate = steps as f32 / 3.;
                assert!((2. ..6.).contains(&rate), "{speed}: {rate} steps a second");
            }
        }
    }
    #[test]
    fn feet_follow_whoever_turns_on_the_spot() {
        let mut g = Gait::default();
        let mut p = runner(V(2., 1.), V(1., 0.));
        for i in 0..240 {
            p.dir = V(1., 0.).rot((i as f32 * 0.02).min(2.4));
            g.follow(&p, 1., 3. + i as f32 / 60., &[]);
        }
        for f in g.feet().unwrap() {
            assert!(f.face.dot(p.dir) > 0.75 && f.lift < 0.01);
            assert!((f.at - p.p).len() < 0.4);
        }
    }
    #[test]
    fn landings_and_stops_settle() {
        for hz in [12., 60., 144.] {
            let mut g = Gait::default();
            let mut p = runner(V(0., 0.), V(1., 0.));
            for i in 0..(4. * hz) as i32 {
                let t = i as f32 / hz;
                p.height = (1.2 - t * 3.).max(0.);
                p.p.0 = 6. * t.min(1.5);
                g.follow(&p, 1., 9. + t, &[]);
                assert!(g.squash().is_finite() && g.lean(p.dir).abs() < 0.6);
            }
            assert!(g.squash().abs() < 0.01 && g.lean(p.dir).abs() < 0.02 && g.air < 0.01);
        }
    }
    /// Kill `p` and let two seconds and a half go by.
    fn killed(g: &mut Gait, p: &mut Player, walls: &[Cover], t: f32) {
        (p.dead, p.hit_weapon, p.fall) = (RESPAWN, 2, V(1., 0.));
        for i in 1..150 {
            p.dead = RESPAWN.saturating_sub(i / 2).max(1);
            g.follow(p, 1., t + i as f32 / 60., walls);
        }
    }
    fn hips(g: &Gait) -> f32 {
        g.fall.as_ref().unwrap().doll.joints().hips[0][1]
    }
    #[test]
    fn whoever_dies_in_the_air_lands() {
        let (mut g, mut p) = (Gait::default(), runner(V(0., 0.), V(1., 0.)));
        p.height = 4.;
        g.follow(&p, 1., 1., &[]);
        killed(&mut g, &mut p, &[], 1.);
        assert!(hips(&g) < 0.6 && g.fall.unwrap().doll.asleep());
    }
    #[test]
    fn a_body_falls_with_its_roof() {
        let walls = [Cover(V(0., 0.), V(3., 3.), 2)];
        let (mut g, mut p) = (Gait::default(), runner(V(0., 0.), V(1., 0.)));
        p.height = roof_height(2);
        g.follow(&p, 1., 1., &walls);
        killed(&mut g, &mut p, &walls, 1.);
        assert!(hips(&g) > p.height);
        for i in 0..120 {
            g.follow(&p, 1., 3.5 + i as f32 / 60., &[]);
        }
        assert!(hips(&g) < 0.6);
        assert!(g.fall.unwrap().dropped(1.).o[1] < 0.2);
    }
    #[test]
    fn whoever_bleeds_out_stays_down() {
        for turn in 0..8 {
            let (mut g, mut p) = (
                Gait::default(),
                runner(V(0., 0.), V(1., 0.).rot(turn as f32)),
            );
            p.down = 5;
            g.follow(&p, 1., 1., &[]);
            p.down = 0;
            killed(&mut g, &mut p, &[], 1.);
            let j = g.fall.as_ref().unwrap().doll.joints();
            assert!(
                (j.neck[1] - j.hips[0][1]).abs() < 0.3,
                "{:?}",
                (j.neck, j.hips)
            );
            assert!(j.neck[1] < 0.55 && j.hips[0][1] < 0.55);
        }
    }
    #[test]
    fn a_paused_tab_leaves_the_dead_where_they_lie() {
        let (mut g, mut p) = (Gait::default(), runner(V(0., 0.), V(1., 0.)));
        g.follow(&p, 1., 1., &[]);
        killed(&mut g, &mut p, &[], 1.);
        let was = hips(&g);
        g.follow(&p, 1., 9., &[]);
        assert_eq!(hips(&g), was);
        p.dead = 0;
        g.follow(&p, 1., 9.1, &[]);
        assert!(g.fall.is_none());
    }
}
