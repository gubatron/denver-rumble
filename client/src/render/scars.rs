// Snapshot traces already stop at cover. Snap their rounded ends back to the
// collision face, then let the depth buffer supply the detail of the actual mesh.
use super::*;
use std::collections::VecDeque;

struct Mark {
    p: V,
    h: f32,
    side: V, // zero for an upward-facing surface
    cover: Option<Cover>,
    radius: f32,
    kind: u8,
    born: f32,
}

pub(super) const LIMIT: usize = 256;
pub(super) struct Scars {
    last: Option<u32>,
    // Snapshots may first show a shot after its birth tick. Match by expiry
    // and endpoints so pellets from a single shell remain separate.
    previous: Vec<(u32, u32, u8, V, V)>,
    marks: VecDeque<Mark>,
    pub instances: Vec<[f32; 8]>,
}

impl Default for Scars {
    fn default() -> Self {
        Self {
            last: None,
            previous: Vec::with_capacity(512),
            marks: VecDeque::with_capacity(LIMIT),
            instances: Vec::with_capacity(LIMIT),
        }
    }
}

fn face(c: Cover, end: V, height: f32) -> Mark {
    let Cover(p, r, k) = c;
    let d = end - p;
    let mut q = V(d.0.clamp(-r.0, r.0), d.1.clamp(-r.1, r.1));
    let side = if d.0.abs() - r.0 > d.1.abs() - r.1 {
        q.0 = r.0 * d.0.signum();
        V(d.0.signum(), 0.)
    } else {
        q.1 = r.1 * d.1.signum();
        V(0., d.1.signum())
    };
    Mark {
        p: p + q,
        h: height.clamp(0.15, roof_height(k) - 0.06),
        side,
        cover: Some(c),
        radius: 0.,
        kind: 0,
        born: 0.,
    }
}

fn floor(walls: &[Cover], p: V) -> Mark {
    let h = surface(walls, p);
    let cover = walls.iter().copied().find(|&Cover(q, r, k)| {
        let d = p - q;
        roof_height(k) == h && d.0.abs() <= r.0 && d.1.abs() <= r.1
    });
    Mark {
        p,
        h,
        side: V(0., 0.),
        cover,
        radius: 0.,
        kind: 0,
        born: 0.,
    }
}

impl Mark {
    /// Water splashes and closes again, see [`splash`].
    fn drowned(&self, water: &splash::Water) -> bool {
        self.cover.is_none() && water.covers(self.p)
    }
}

impl Scars {
    pub fn remove(&mut self, parts: &[Cover]) {
        self.marks.retain(|m| {
            !m.cover
                .is_some_and(|Cover(p, r, k)| parts.iter().any(|c| (c.0, c.1, c.2) == (p, r, k)))
        });
    }
    fn add(&mut self, mut m: Mark, b: &Shot, r: f32, t: f32, cap: usize) {
        if self.marks.len() == cap {
            self.marks.pop_front();
        }
        m.born = t;
        m.radius = r;
        m.kind = b.kind;
        self.marks.push_back(m);
    }
    fn hit(&mut self, walls: &[Cover], water: &splash::Water, b: &Shot, t: f32, cap: usize) {
        if b.kind == 7 {
            let reach = b.p.0.clamp(1., 7.);
            // A rounded rocket endpoint on the boundary counts as roof in
            // surface(). Sample just outside so the pavement also gets soot.
            let mut base = floor(walls, b.end);
            if let Some(c) = base.cover {
                let edge = face(c, b.end, b.end_h);
                if (edge.p - b.end).len() < 0.04 {
                    base = floor(walls, edge.p + edge.side * 0.05);
                }
            }
            if !base.drowned(water) {
                self.add(base, b, (reach * 0.38).clamp(1.2, 1.65), t, cap);
            }
            let mut count = 0;
            for &c in walls {
                let m = face(c, b.end, b.end_h + 0.72);
                let d = (m.p - b.end).len().hypot((b.end_h - m.h).max(0.));
                if d < reach && (b.end - m.p).dot(m.side) >= -0.03 {
                    self.add(m, b, ((reach - d) * 0.65).min(1.55), t, cap);
                    count += 1;
                    if count == 6 {
                        break;
                    }
                }
            }
            return;
        }
        let v = b.end - b.p;
        let mut end = b.end;
        if b.kind == SAW {
            let dir = v.unit();
            end = b.p + dir * ray(walls, b.p, dir, v.len(), b.start_h, b.start_h);
        }
        let range = if b.kind == 3 { 10. } else { 28. };
        let height = 1.13
            + b.start_h
                * if b.kind <= 3 {
                    1. - (v.len() / range).min(1.)
                } else {
                    1.
                };
        let radius = match b.kind {
            FLAME => 0.84,
            SAW => 0.56,
            3 => 0.135,
            _ => 0.16,
        };
        for &c in walls {
            if height > roof_height(c.2) + 0.03 {
                continue;
            }
            let mut m = face(c, end, height);
            if (m.p - end).len() < 0.04 && v.dot(m.side) < 0. {
                if b.kind == 3 {
                    m.h = (m.h + (end.0 * 27. + end.1 * 17.).sin() * 0.31)
                        .clamp(0.12, roof_height(c.2) - 0.05);
                }
                self.add(m, b, radius, t, cap);
                return;
            }
        }
        if b.kind == SAW {
            return;
        }
        let m = floor(walls, end);
        if m.drowned(water) {
            return;
        }
        // Short traces in open space stop on a fighter.
        if (b.kind == FLAME && (m.h - b.end_h).abs() < 0.5)
            || (b.kind <= 3 && (v.len() >= range - 0.04 || (height - m.h).abs() < 0.05))
        {
            self.add(m, b, radius, t, cap);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        s: &State,
        walls: &[Cover],
        water: &splash::Water,
        t: f32,
        cap: usize,
        cam: V,
        span: V,
    ) {
        while self.marks.len() > cap {
            self.marks.pop_front();
        }
        if self.last.is_some_and(|tick| tick > s.tick) {
            self.last = None;
            self.marks.clear();
            self.previous.clear();
        }
        if self.last != Some(s.tick) {
            let recent = s.shots.iter().rev().take(512);
            let key = |b: &Shot| (s.tick.saturating_add(b.time), b.owner, b.kind, b.p, b.end);
            for b in recent.clone().rev() {
                let life: u32 = match b.kind {
                    2 | 3 => 3,
                    7 => 14,
                    FLAME | SAW => 6,
                    _ => continue,
                };
                let age = life.saturating_sub(b.time);
                if age == 0 || !self.previous.contains(&key(b)) {
                    self.hit(walls, water, b, t - age as f32 / HZ as f32, cap);
                }
            }
            self.previous.clear();
            self.previous.extend(recent.map(key));
            self.last = Some(s.tick);
        }
        self.instances.clear();
        for (i, m) in self.marks.iter().enumerate() {
            let q = screen(m.p - cam, m.h);
            if m.side.dot(V(-0.6, 0.8)) < 0. {
                continue;
            }
            let pad = m.radius + 0.38;
            if q.0.abs() > span.0 * 0.5 + pad || q.1.abs() > span.1 * 0.5 + pad {
                continue;
            }
            let fade = ((cap - self.marks.len() + i + 1) as f32 / (cap / 8).max(6) as f32).min(1.);
            let side = if m.side.0 != 0. {
                m.side.0
            } else {
                2. * m.side.1
            };
            self.instances.push([
                m.p.0,
                m.h,
                m.p.1,
                m.radius,
                side,
                m.kind as f32,
                (1. - (t - m.born)).clamp(0., 1.),
                fade,
            ]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const WALL: Cover = Cover(V(3., 0.), V(1., 2.), 5);
    fn shot(kind: u8, end: V) -> Shot {
        Shot {
            kind,
            end,
            time: 3,
            ..Default::default()
        }
    }
    #[test]
    fn traces_snap_to_faces_and_follow_destroyed_cover() {
        let mut a = Scars::default();
        for b in [
            shot(2, V(1.995, 0.)),
            shot(SAW, V(3.4, 0.)),
            shot(2, V(0., 28.)),
        ] {
            a.hit(&[WALL], &splash::Water::default(), &b, 0., 64);
        }
        assert_eq!(a.marks.len(), 3);
        for m in a.marks.iter().take(2) {
            assert_eq!((m.p, m.side), (V(2., 0.), V(-1., 0.)));
            assert!(m.h > 0. && m.h < roof_height(5));
        }
        a.remove(&[WALL]);
        assert_eq!(a.marks.len(), 1);
        assert_eq!(a.marks[0].h, 0.);
    }
    #[test]
    fn blast_reaches_the_near_wall_and_ground() {
        let mut a = Scars::default();
        a.hit(
            &[WALL],
            &splash::Water::default(),
            &Shot {
                p: V(4., 0.),
                ..shot(7, V(1., 0.))
            },
            0.,
            64,
        );
        assert_eq!(a.marks.len(), 2);
        assert_eq!(a.marks[0].h, 0.);
        assert_eq!(a.marks[1].p, V(2., 0.));
        assert_eq!(floor(&[WALL], WALL.0).h, roof_height(5));
    }
    #[test]
    fn rocket_on_boundary_leaves_pavement_soot_after_demolition() {
        let mut a = Scars::default();
        a.hit(
            &[WALL],
            &splash::Water::default(),
            &Shot {
                p: V(5., 0.),
                end_h: roof_height(5),
                ..shot(7, V(2., 0.))
            },
            0.,
            64,
        );
        a.remove(&[WALL]);
        assert_eq!(a.marks.len(), 1);
        assert_eq!(a.marks[0].h, 0.);
    }
    #[test]
    fn pellets_survive_repeat_snapshots_until_the_next_round() {
        let mut a = Scars::default();
        let mut s = State {
            tick: 100,
            shots: (0..8).map(|i| shot(3, V(2., i as f32 * 0.1))).collect(),
            ..Default::default()
        };
        let mut update = |s: &State| {
            a.update(
                s,
                &[WALL],
                &splash::Water::default(),
                0.,
                LIMIT,
                V(0., 0.),
                V(20., 20.),
            );
            a.instances.len()
        };
        assert_eq!(update(&s), 8);
        s.tick += 2;
        for b in &mut s.shots {
            b.time = 1;
        }
        assert_eq!(update(&s), 8);
        s.tick = 1;
        s.shots.clear();
        assert_eq!(update(&s), 0);
    }
    #[test]
    fn newly_visible_old_shots_are_recorded_once() {
        let mut a = Scars::default();
        let mut s = State {
            tick: 91,
            ..Default::default()
        };
        let mut update = |s: &State| {
            a.update(
                s,
                &[WALL],
                &splash::Water::default(),
                0.,
                LIMIT,
                V(0., 0.),
                V(20., 20.),
            );
            a.instances.len()
        };
        assert_eq!(update(&s), 0);
        s.tick += 1;
        s.shots.push(Shot {
            time: 2,
            ..shot(2, V(2., 0.))
        });
        assert_eq!(update(&s), 1);
        s.tick += 1;
        s.shots[0].time -= 1;
        assert_eq!(update(&s), 1);
    }
    #[test]
    fn newest_survive_and_oldest_fade_at_every_budget() {
        for cap in [24, 64, LIMIT] {
            let mut a = Scars::default();
            let mut s = State::default();
            for tick in 1..=300 {
                s.tick = tick;
                s.shots = vec![shot(2, V(2., 0.))];
                a.update(
                    &s,
                    &[WALL],
                    &splash::Water::default(),
                    tick as f32,
                    cap,
                    V(0., 0.),
                    V(20., 20.),
                );
            }
            assert_eq!(a.instances.len(), cap);
            assert_eq!(a.marks[0].born, 301. - cap as f32);
            assert!(a.instances[0][7] < 0.2);
            assert_eq!(a.instances[cap - 1][7], 1.);
            a.update(
                &s,
                &[WALL],
                &splash::Water::default(),
                301.,
                cap,
                V(32., 0.),
                V(20., 20.),
            );
            assert!(a.instances.is_empty());
        }
    }
    #[test]
    fn water_closes_over_shots_and_blasts_but_the_shore_burns() {
        let s = State {
            level: Level::CityPark,
            ..Default::default()
        };
        let walls = s.walls();
        let water = splash::Water::new(&s, &scenery(&s).0, &walls);
        for (p, marks) in [(V(5., 5.), 1), (V(5., -13.), 0)] {
            for (kind, reach) in [(2, 28.), (FLAME, 5.), (7, 1.)] {
                let mut a = Scars::default();
                let end = p * SCALE;
                let b = Shot {
                    p: if kind == 7 {
                        V(reach, 0.)
                    } else {
                        end - V(reach, 0.)
                    },
                    ..shot(kind, end)
                };
                a.hit(&walls, &water, &b, 0., 64);
                let ground = a.marks.iter().filter(|m| m.side == V(0., 0.)).count();
                assert_eq!(ground, marks, "kind {kind} at {p:?}");
            }
        }
    }
}
