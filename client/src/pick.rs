//! The champion screen: who to be, seen up close, once the kind of game is chosen.
use crate::render::Champion;
use rumble_sim::{HEROES, V};

/// What each champion would say, or what everyone else says about them.
pub const TAGS: [&str; HEROES.len()] = [
    "Promises to win this match by next year. Definitely next year.",
    "Just asking questions. Loudly. With a rocket launcher.",
    "This fight could have been a three-hour podcast. It will be anyway.",
    "Talks faster than the minigun. Reloads faster too.",
    "Clean your room. Then clear theirs.",
    "Brings the chainsaw to every meeting. The meetings got shorter.",
];
/// The game that starts once a champion is picked.
#[derive(Clone, Default, PartialEq)]
pub enum Goal {
    #[default]
    Arena,
    /// A campaign with this code, or a new one without.
    Coop(String),
}
impl Goal {
    pub fn call(&self) -> String {
        match self {
            Goal::Arena => "DEPLOY".into(),
            Goal::Coop(code) if code.is_empty() => "START CAMPAIGN".into(),
            Goal::Coop(_) => "JOIN CAMPAIGN".into(),
        }
    }
}
/// How the figure stands and where it looks.
#[derive(Default)]
pub struct Pick {
    pub open: bool,
    pub goal: Goal,
    /// When this champion came on.
    since: f32,
    turn: f32,
    spin: f32,
    close: f32,
    want: f32,
    look: V,
    /// Where the pointer is, from -1 to 1 both ways, and when it last moved.
    pointer: (V, f32),
    drag: Option<(i32, f32)>,
    last: f32,
}
const TURN: f32 = 0.3;
impl Pick {
    pub fn show(&mut self, goal: Goal, t: f32) {
        self.open = true;
        self.goal = goal;
        self.want = 0.6;
        self.enter(t);
    }
    /// A champion comes on: the face first, then a step back.
    pub fn enter(&mut self, t: f32) {
        self.since = t;
        self.close = 1.;
        self.turn = TURN - 0.9;
        self.spin = 0.;
        self.drag = None;
    }
    pub fn press(&mut self, id: i32, x: f32) {
        self.drag = Some((id, x));
        self.spin = 0.;
    }
    pub fn point(&mut self, id: i32, at: V, wh: V, t: f32) {
        self.pointer = (V(at.0 / wh.0 * 2. - 1., at.1 / wh.1 * 2. - 1.), t);
        if let Some((_, x)) = self.drag.as_mut().filter(|d| d.0 == id) {
            let by = (at.0 - *x) / wh.0.min(wh.1) * 4.;
            *x = at.0;
            self.turn += by;
            self.spin = by * 30.;
        }
    }
    pub fn release(&mut self, id: i32) {
        if self.drag.is_some_and(|d| d.0 == id) {
            self.drag = None;
        }
    }
    /// The wheel moves the camera between the whole figure and the face.
    pub fn wheel(&mut self, by: f32) {
        self.want = (self.want - by * 0.0012).clamp(0., 1.);
    }
    pub fn star(&mut self, hero: u8, wh: V, t: f32) -> Champion {
        let dt = (t - self.last).clamp(0., 0.05);
        self.last = t;
        let age = t - self.since;
        let ease = |k: f32| 1. - (-k * dt).exp();
        if age > 1.1 {
            self.close += (self.want - self.close) * ease(3.);
        }
        if self.drag.is_none() {
            self.turn += self.spin * dt;
            self.spin *= 1. - ease(3.);
            // Back to the front, the short way round.
            if self.spin.abs() < 0.3 {
                let off = (self.turn - TURN + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                self.turn -= off * ease(if age < 1.5 { 4. } else { 1.2 });
            }
        }
        let wide = wh.0 > wh.1;
        let (at, room) = if wide {
            (V(0.36, 0.02), V(0.72, 0.98))
        } else {
            (V(0., -0.44), V(1.1, 0.56))
        };
        // Eyes follow the pointer. Left alone, they wander.
        let idle = V((t * 0.7).sin() * 0.5, (t * 0.43).sin() * 0.18);
        let to = if t - self.pointer.1 < 4. {
            let d = self.pointer.0 - V(at.0, at.1 - room.1 * 0.3);
            V(d.0.clamp(-1., 1.), d.1.clamp(-1., 1.))
        } else {
            idle
        };
        self.look = self.look + (to - self.look) * ease(7.);
        // A blink every few seconds, and sometimes two.
        let beat = (t * 0.31).fract() / 0.31;
        let shut = |from: f32| (1. - ((beat - from) / 0.09 - 1.).abs()).max(0.);
        let twice = (t * 0.31).floor() as i32 % 3 == 0;
        Champion {
            hero,
            turn: self.turn,
            tilt: 0.05 * (1. - self.close),
            close: self.close,
            at,
            room,
            gaze: (
                self.look.0 * 0.5 - (self.turn - TURN).clamp(-0.4, 0.4),
                self.look.1 * 0.3,
            ),
            eyes: (self.look.0 * 0.45, self.look.1 * 0.3),
            blink: shut(0.).max(if twice { shut(0.24) } else { 0. }),
            brow: (1.6 - age).clamp(0., 1.) * (age * 7.).sin().max(0.),
        }
    }
}

#[test]
fn a_spun_champion_faces_front_again() {
    let mut p = Pick::default();
    let wh = V(1000., 600.);
    p.show(Goal::Arena, 0.);
    p.press(1, 100.);
    p.point(1, V(700., 300.), wh, 0.1);
    let turned = p.star(1, wh, 0.1).turn;
    assert!((turned - TURN).abs() > 1.);
    // Another finger lifting does not let go.
    p.release(2);
    assert!(p.drag.is_some());
    p.release(1);
    let mut star = Champion::default();
    for i in 0..900 {
        star = p.star(1, wh, 0.1 + i as f32 / 60.);
        assert!((0. ..=1.).contains(&star.blink) && star.turn.is_finite());
    }
    let off = (star.turn - TURN).rem_euclid(std::f32::consts::TAU);
    assert!(
        !(0.02..=std::f32::consts::TAU - 0.02).contains(&off),
        "{off}"
    );
    assert!((star.close - 0.6).abs() < 0.02);
}
