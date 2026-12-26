// Two thumbs instead of a mouse and keyboard. The left half of the screen moves,
// the right half aims and shoots. Both sticks appear wherever the thumb lands.
use crate::render::unproject;
use rumble_sim::*;

/// Share of a stick's travel that a resting thumb may use up.
const DEAD: f32 = 0.24;
/// Seconds before a still thumb on the right counts as holding the trigger.
const HOLD: f32 = 0.16;
/// How far away an enemy can be and still attract the aim.
const SIGHT: f32 = 17.;

#[derive(Default)]
pub struct Stick {
    pub finger: Option<i32>,
    pub at: V,
    /// How far it is pushed on screen. Length 0 to 1.
    pub pull: V,
    since: f32,
    travel: f32,
    pulled: bool,
}
impl Stick {
    fn press(&mut self, finger: i32, at: V, now: f32) {
        *self = Self {
            finger: Some(finger),
            at,
            since: now,
            ..Self::default()
        };
    }
    fn drag(&mut self, to: V, travel: f32) {
        self.travel = travel;
        let v = to - self.at;
        // A thumb that overshoots takes the stick along.
        if v.len() > travel {
            self.at = to - v.unit() * travel;
        }
        self.pull = (to - self.at) * (1. / travel);
        self.pulled |= self.pull.len() > DEAD;
    }
    fn active(&self) -> bool {
        self.finger.is_some() && self.pull.len() > DEAD
    }
}
/// Rockets, grenades and air raids leave on release, so there is time to aim.
fn thrown(slot: u8) -> bool {
    (4..=6).contains(&slot)
}
#[derive(Default)]
pub struct Touch {
    /// The last input came from a finger.
    pub on: bool,
    pub walk: Stick,
    pub aim: Stick,
    pub jet: bool,
    pub map: Option<i32>,
    /// Two fingers on one side of the screen, zooming.
    pinch: Option<[(i32, V); 2]>,
    /// Where the right stick pointed when it let something go.
    shot: Option<V>,
}
impl Touch {
    pub fn press(&mut self, finger: i32, at: V, left: bool, now: f32) {
        let stick = if left { &mut self.walk } else { &mut self.aim };
        match stick.finger {
            None => stick.press(finger, at, now),
            // A second finger on the same side turns the stick into a pinch.
            Some(first) if self.pinch.is_none() => {
                let from = stick.at + stick.pull * stick.travel;
                *stick = Stick::default();
                self.pinch = Some([(first, from), (finger, at)]);
            }
            _ => {}
        }
    }
    /// Move a finger. Returns how much a pinch grew.
    pub fn drag(&mut self, finger: i32, to: V, travel: f32) -> f32 {
        if let Some(two) = &mut self.pinch {
            let gap = |t: &[(i32, V); 2]| (t[0].1 - t[1].1).len().max(20.);
            let before = gap(two);
            for (id, at) in two.iter_mut() {
                if *id == finger {
                    *at = to;
                    return gap(two) / before;
                }
            }
        }
        for stick in [&mut self.walk, &mut self.aim] {
            if stick.finger == Some(finger) {
                stick.drag(to, travel);
            }
        }
        1.
    }
    pub fn lift(&mut self, finger: i32, slot: u8, now: f32) {
        if self.map == Some(finger) {
            self.map = None;
        }
        if self.pinch.is_some_and(|t| t.iter().any(|p| p.0 == finger)) {
            self.pinch = None;
        }
        if self.walk.finger == Some(finger) {
            self.walk = Stick::default();
        }
        if self.aim.finger == Some(finger) {
            let a = std::mem::take(&mut self.aim);
            let tap = !a.pulled && now - a.since < HOLD;
            // Pulling a throw back to the middle calls it off.
            if tap || thrown(slot) && (a.pull.len() > DEAD || !a.pulled) {
                self.shot = Some(a.pull);
            }
        }
    }
    pub fn release(&mut self) {
        self.map = None;
        self.walk = Stick::default();
        self.aim = Stick::default();
        self.jet = false;
        self.pinch = None;
        self.shot = None;
    }
    /// One shot from a tap or a throw is waiting to be sent.
    pub fn waiting(&self) -> bool {
        self.shot.is_some()
    }
    pub fn sent(&mut self) {
        self.shot = None;
    }
    pub fn aiming(&self) -> bool {
        self.aim.finger.is_some() || self.waiting()
    }
    pub fn firing(&self, slot: u8, now: f32) -> bool {
        self.waiting()
            || !thrown(slot)
                && self.aim.finger.is_some()
                && (self.aim.active() || !self.aim.pulled && now - self.aim.since > HOLD)
    }
    /// Screen direction to walk in.
    pub fn stride(&self) -> V {
        if self.walk.active() {
            self.walk.pull
        } else {
            V(0., 0.)
        }
    }
    pub fn sprinting(&self) -> bool {
        self.walk.active() && self.walk.pull.len() > 0.9
    }
    /// The point on the ground, or the enemy, that the sticks ask for.
    pub fn target(&self, s: &State, walls: &[Cover], me: &Player, slot: u8) -> V {
        let pull = self.shot.unwrap_or(self.aim.pull);
        let enemies = || {
            s.players.iter().filter(|p| {
                let v = p.p - me.p;
                let d = v.len();
                p.opponent(me.id, me.team, s.hill)
                    && !p.bulletproof()
                    && d < SIGHT
                    && ray(walls, me.p, v.unit(), d, me.height, p.height) >= d
            })
        };
        let near = |a: &&Player, b: &&Player, q: V| (a.p - q).len().total_cmp(&(b.p - q).len());
        if self.aiming() && pull.len() <= DEAD {
            // No direction: the nearest enemy in the open.
            return enemies()
                .min_by(|a, b| near(a, b, me.p))
                .map_or(me.p + me.dir * 7., |p| p.p);
        }
        if !self.aiming() {
            let go = self.stride();
            return me.p
                + if go.len() > 0. {
                    unproject(go).unit()
                } else {
                    me.dir
                } * 7.;
        }
        let way = unproject(pull).unit();
        if matches!(slot, 5 | 6) {
            // The push sets the distance of a throw.
            let far = if slot == 5 { 13. } else { SIGHT };
            let q = me.p + way * (far * pull.len().min(1.));
            return enemies()
                .filter(|p| (p.p - q).len() < 2.2)
                .min_by(|a, b| near(a, b, q))
                .map_or(q, |p| p.p);
        }
        // Thumbs are blunt. Settle on an enemy close to the line.
        enemies()
            .filter_map(|p| {
                let v = p.p - me.p;
                let along = v.dot(way);
                let off = (v - way * along).len();
                (along > 0. && off < 0.7 + along * 0.22).then_some((off / along.max(1.), p.p))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(me.p + way * 12., |(_, p)| p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::screen;
    fn field(foes: &[V]) -> (State, Player) {
        let me = Player {
            id: 1,
            dir: V(1., 0.),
            ..Default::default()
        };
        let mut s = State {
            players: vec![me.clone()],
            ..Default::default()
        };
        for (i, &p) in foes.iter().enumerate() {
            s.players.push(Player {
                id: i as u32 + 2,
                team: 1,
                p,
                ..Default::default()
            });
        }
        (s, me)
    }
    fn at(a: V, b: V) -> bool {
        (a - b).len() < 0.01
    }
    /// Push the right stick towards a direction on the ground.
    fn push(t: &mut Touch, way: V, far: f32) {
        t.press(7, V(600., 200.), false, 0.);
        t.drag(7, V(600., 200.) + screen(way, 0.).unit() * (50. * far), 50.);
    }
    #[test]
    fn lifting_the_map_finger_leaves_the_aiming_thumb_alone() {
        let mut t = Touch {
            map: Some(3),
            ..Default::default()
        };
        t.press(7, V(600., 200.), false, 0.);
        t.lift(3, 2, 0.1);
        assert_eq!(t.map, None);
        assert_eq!(t.aim.finger, Some(7));
        assert!(!t.waiting());
        t.map = Some(9);
        t.release();
        assert_eq!(t.map, None);
    }
    #[test]
    fn thumbs_ignore_what_cannot_be_hurt() {
        let (mut s, me) = field(&[V(3., 0.), V(6., 0.)]);
        let mut t = Touch::default();
        t.press(7, V(600., 200.), false, 0.);
        assert_eq!(t.target(&s, &[], &me, 2).0, 3.);
        s.players[1].role = Role::Target(Level::Underground);
        assert_eq!(t.target(&s, &[], &me, 2).0, 3., "targets to smash count");
        s.players[1].safe = 9;
        assert_eq!(t.target(&s, &[], &me, 2).0, 6.);
    }
    #[test]
    fn a_tap_shoots_the_nearest_enemy_in_the_open() {
        let (s, me) = field(&[V(3., 0.), V(0., 6.), V(-9., 0.)]);
        let wall = [Cover(V(1.5, 0.), V(0.3, 1.), 3)];
        let mut t = Touch::default();
        t.press(7, V(600., 200.), false, 0.);
        assert!(!t.firing(2, 0.05), "it may still become a drag");
        t.lift(7, 2, 0.1);
        assert!(t.firing(2, 0.1));
        assert!(at(t.target(&s, &wall, &me, 2), V(0., 6.)));
        assert!(at(t.target(&s, &[], &me, 2), V(3., 0.)));
        t.sent();
        assert!(!t.firing(2, 0.2));
        // Holding still keeps shooting.
        t.press(7, V(600., 200.), false, 1.);
        assert!(t.firing(2, 1.3));
    }
    #[test]
    fn the_aim_settles_on_enemies_near_the_line() {
        let (s, me) = field(&[V(8., 1.), V(0., 5.)]);
        let mut t = Touch::default();
        push(&mut t, V(1., 0.), 1.);
        assert!(t.firing(2, 0.01));
        assert!(at(t.target(&s, &[], &me, 2), V(8., 1.)));
        t.release();
        push(&mut t, V(-1., 0.), 1.);
        assert!(at(t.target(&s, &[], &me, 2), V(-12., 0.)));
    }
    #[test]
    fn throws_leave_on_release_and_can_be_called_off() {
        let (s, me) = field(&[]);
        let mut t = Touch::default();
        push(&mut t, V(0., 1.), 0.5);
        assert!(!t.firing(5, 1.));
        t.lift(7, 5, 1.);
        assert!(t.firing(5, 1.));
        assert!(at(t.target(&s, &[], &me, 5), V(0., 6.5)));
        t.sent();
        push(&mut t, V(0., 1.), 1.);
        t.drag(7, t.aim.at, 50.);
        t.lift(7, 5, 2.);
        assert!(!t.firing(5, 2.));
    }
    #[test]
    fn thumbs_do_not_share_a_stick() {
        let mut t = Touch::default();
        t.press(1, V(100., 200.), true, 0.);
        t.press(3, V(700., 200.), false, 0.);
        t.drag(1, V(100., 120.), 50.);
        assert!(t.sprinting() && at(t.stride(), V(0., -1.)));
        assert!(at(t.walk.at, V(100., 170.)), "the stick follows the thumb");
        assert!(!t.aim.active());
        t.lift(3, 9, 0.);
        assert!(t.sprinting());
        t.lift(1, 2, 0.);
        assert_eq!(t.stride().len(), 0.);
    }
    #[test]
    fn two_fingers_on_one_side_pinch_and_never_shoot() {
        let mut t = Touch::default();
        t.press(1, V(100., 200.), true, 0.);
        t.press(3, V(600., 200.), false, 0.);
        t.press(4, V(700., 200.), false, 0.05);
        assert_eq!(t.drag(4, V(800., 200.), 50.), 2.);
        assert_eq!(t.drag(3, V(700., 200.), 50.), 0.5);
        assert_eq!(t.drag(1, V(100., 120.), 50.), 1.);
        assert!(t.sprinting(), "the other thumb keeps walking");
        assert!(!t.aiming() && !t.firing(2, 9.));
        t.lift(3, 2, 0.1);
        t.lift(4, 2, 0.1);
        assert!(!t.firing(2, 0.2) && !t.waiting());
        t.press(5, V(600., 200.), false, 1.);
        assert!(t.aiming());
    }
}
