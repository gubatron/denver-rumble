//! Cache the actual shoreline once. Keep impacts in world space as snapshots change.
use super::*;
use std::f32::consts::{PI, TAU};

const RES: f32 = 8.;
#[derive(Default)]
struct Surface {
    half: V,
    width: usize,
    cells: Vec<u8>,
}
impl Surface {
    // The final mesh already includes shore(), river strips, both lake banks,
    // and the layout transform. Sample it at about a boot's width.
    fn new(s: &State, mesh: &Mesh, walls: &[Cover]) -> Self {
        if !matches!(
            s.level,
            Level::CityPark | Level::Cheesman | Level::Confluence | Level::Zoo
        ) && !(s.level == Level::WashPark && s.hill)
        {
            return Self::default();
        }
        // Include the ponds outside the zoo fence as well as the playing field.
        let extent = match (s.level, s.hill) {
            (Level::Zoo, true) => V(80., 81.),
            (Level::Zoo, false) => V(51., 41.),
            (_, true) => V(78., 54.),
            _ => V(35., 24.),
        };
        let half = extent * (SCALE * RES);
        let width = (2. * half.0).ceil() as usize;
        let mut out = Self {
            half,
            width,
            cells: vec![0; width * (2. * half.1).ceil() as usize],
        };
        // Lay down water first, then cut out decks, hulls and islands.
        for wet in [true, false] {
            for t in mesh.0.chunks_exact(18) {
                if (t[5] as u8 / 8 == WATER) != wet {
                    continue;
                }
                let y = t[1];
                let raised = s.level == Level::Zoo && (1.08..1.2).contains(&y);
                if wet {
                    if !(0.015..0.05).contains(&y) && !raised || y != t[7] || y != t[13] {
                        continue;
                    }
                } else if !(0.034..0.65).contains(&y) {
                    continue;
                }
                let [a, b, c] = [0, 6, 12].map(|i| V(t[i], t[i + 2]) * RES + half);
                let (u, v) = (b - a, c - a);
                // Ignore small flecks of foam, tile lines and reeds.
                if !wet && (u.0 * v.1 - u.1 * v.0).abs() < 0.19 * RES * RES {
                    continue;
                }
                let plank = !wet && t[5] as u8 / 8 == WOOD;
                out.paint(
                    [a, b, c],
                    if raised {
                        255
                    } else {
                        (y * 1000.).round().min(254.) as u8
                    },
                    wet,
                    plank,
                );
            }
        }
        for &Cover(p, r, k) in walls {
            let V(x, z) = p * RES + half;
            let V(w, h) = r * RES;
            for j in out.rows(z - h, z + h) {
                let range = out.cols(x - w, x + w);
                for cell in &mut out.cells[j * width + range.start..j * width + range.end] {
                    // The zoo's raised bathing pools sit on kind 22 platforms.
                    if *cell != 255 || k != 22 {
                        *cell = 0;
                    }
                }
            }
        }
        out
    }
    fn rows(&self, a: f32, b: f32) -> std::ops::Range<usize> {
        let n = self.cells.len() / self.width;
        (a.round() as usize).min(n)..(b.round() as usize).min(n)
    }
    fn cols(&self, a: f32, b: f32) -> std::ops::Range<usize> {
        (a.round() as usize).min(self.width)..(b.round() as usize).min(self.width)
    }
    fn paint(&mut self, mut p: [V; 3], layer: u8, wet: bool, plank: bool) {
        p.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        let [a, b, c] = p;
        // Close the hairline seams between boards.
        let pad = if plank { 0.55 } else { 0. };
        for j in self.rows(a.1 - pad, c.1 + pad) {
            let z = (j as f32 + 0.5).clamp(a.1, c.1);
            let x = |l: V, r: V| l.0 + (r.0 - l.0) * (z - l.1) / (r.1 - l.1).max(1e-6);
            let start = x(a, c);
            let end = if z < b.1 { x(a, b) } else { x(b, c) };
            let range = self.cols(start.min(end) - pad, start.max(end) + pad);
            let row = j * self.width;
            let slice = &mut self.cells[row + range.start..row + range.end];
            if wet {
                // Millimetres above grade, with 255 reserved for raised pools.
                slice.fill(layer)
            } else {
                for cell in slice {
                    if *cell <= layer {
                        *cell = 0
                    }
                }
            }
        }
    }
    fn water(&self, p: V) -> Option<f32> {
        let V(x, z) = p * RES + self.half;
        if x < 0. || z < 0. || x >= self.width as f32 || z >= 2. * self.half.1 {
            return None;
        }
        match self.cells[z as usize * self.width + x as usize] {
            0 => None,
            255 => Some(1.2),
            _ => Some(0.),
        }
    }
}

const BURSTS: usize = 128;
const DROPS: usize = 420;
const LINES: usize = 1400;

#[derive(Default)]
pub(super) struct Water {
    map: Surface,
    feet: Vec<Foot>,
    bursts: std::collections::VecDeque<Burst>,
    tick: u32,
    now: f32,
}
#[derive(Default)]
struct Foot {
    id: u32,
    p: V,
    height: f32,
    dead: bool,
    stride: f32,
    speed: f32,
    dir: V,
    idle: f32,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Step,
    Idle,
    Fall,
    Bullet,
    Blast,
}
struct Burst {
    p: V,
    y: f32,
    dir: V,
    born: f32,
    kind: Kind,
    size: f32,
}
impl Burst {
    fn life(&self) -> f32 {
        match self.kind {
            Kind::Idle => 1.45,
            Kind::Bullet => 0.42,
            Kind::Blast => 1.65,
            Kind::Fall => 1.14,
            Kind::Step => 0.71,
        }
    }
}
impl Water {
    pub(super) fn new(s: &State, mesh: &Mesh, walls: &[Cover]) -> Self {
        Self {
            map: Surface::new(s, mesh, walls),
            ..Self::default()
        }
    }
    pub(super) fn draw(
        &mut self,
        m: &mut Mesh,
        puffs: &mut Mesh,
        s: &State,
        sub: f32,
        id: u32,
        visible: impl Fn(V, f32) -> bool,
    ) {
        if self.map.cells.is_empty() {
            return;
        }
        if s.tick < self.tick || s.tick - self.tick > HZ {
            self.feet.clear();
            self.bursts.clear();
            self.now = s.tick as f32;
        }
        let now = self.now.max(s.tick as f32 + sub);
        let dt = (now - self.now) / HZ as f32;
        self.now = now;
        self.bursts.retain(|b| now - b.born < b.life() * HZ as f32);
        let mut ink = Ink {
            map: &self.map,
            m,
            puffs,
            drops: DROPS,
            lines: LINES,
        };
        let mut emit = |b: Burst| {
            if self.bursts.len() == BURSTS {
                self.bursts.pop_front();
            }
            self.bursts.push_back(b);
        };
        if s.tick != self.tick {
            let elapsed = s.tick.saturating_sub(self.tick).clamp(1, 4);
            for shot in &s.shots {
                let (kind, age, size) = match shot.kind {
                    2 | 3 => (Kind::Bullet, 3u32.saturating_sub(shot.time), 0.55),
                    7 => (
                        Kind::Blast,
                        14u32.saturating_sub(shot.time),
                        (shot.p.0 * 0.6).clamp(2.6, 4.5),
                    ),
                    ROCKET if shot.time <= shot.after => (Kind::Blast, shot.after - shot.time, 4.),
                    _ => continue,
                };
                if age >= elapsed || !visible(shot.end, 6.) {
                    continue;
                }
                if let Some(y) = self
                    .map
                    .water(shot.end)
                    .filter(|y| (shot.end_h - y).abs() < 0.1)
                {
                    emit(Burst {
                        kind,
                        p: shot.end,
                        y,
                        dir: V::default(),
                        born: s.tick.saturating_sub(age) as f32,
                        size,
                    });
                }
            }
            self.tick = s.tick;
        }
        let listener = s.players.iter().find(|p| p.id == id);
        self.feet
            .resize_with(s.players.len().min(128), Foot::default);
        for (p, f) in s.players.iter().zip(&mut self.feet) {
            let delta = p.p - f.p;
            let dist = delta.len();
            let dead = p.dead > 0;
            if f.id != p.id || dist > 3. || p.chute || p.aboard || p.flying {
                *f = Foot {
                    id: p.id,
                    p: p.p,
                    height: p.height,
                    dead,
                    idle: now + (p.id % 31) as f32,
                    ..Foot::default()
                };
                continue;
            }
            let landed = f.height > p.height + 0.01;
            let died = dead && !f.dead;
            f.dead = dead;
            f.height = p.height;
            f.p = p.p;
            if dead && !died || !visible(p.p, 4.) {
                continue;
            }
            let bulk = p.role.figure().bulk.clamp(0.8, 3.2);
            if dt > 0. {
                f.speed += (dist / dt - f.speed) * (dt * 14.).min(1.);
            }
            if dist > 0.001 {
                f.dir = delta.unit()
            }
            // Match the operator's distance-driven gait, half a cycle per step.
            let step = PI / 2.9;
            let foot = (f.stride / step) as i32;
            f.stride += dist;
            let Some(y) = self.map.water(p.p).filter(|y| (p.height - y).abs() < 0.01) else {
                continue;
            };
            let (kind, q, size) = if landed || died {
                (Kind::Fall, p.p, 1.85 * bulk)
            } else if f.speed < 0.45 {
                if now < f.idle {
                    continue;
                }
                f.idle = now + HZ as f32 * 1.8;
                (Kind::Idle, p.p, bulk)
            } else {
                f.idle = now + HZ as f32 * 0.8;
                let run = ((f.speed - 6.4) / 3.1).clamp(0., 1.);
                if run > 0. {
                    ink.wake(p.p, y, f.dir, run, bulk)
                }
                if (f.stride / step) as i32 == foot {
                    continue;
                }
                let side = if foot % 2 == 0 { 1. } else { -1. };
                let q = p.p + V(-f.dir.1, f.dir.0) * (side * 0.19 * bulk) + f.dir * 0.12;
                if self.map.water(q) != Some(y) {
                    continue;
                }
                (Kind::Step, q, (0.86 + run * 0.62) * bulk)
            };
            if let Some(me) = listener.filter(|_| kind != Kind::Idle) {
                crate::sound::splash(s.tick, p.id == id, q - me.p, size);
            }
            emit(Burst {
                kind,
                p: q,
                y,
                dir: if kind == Kind::Step {
                    f.dir
                } else {
                    V::default()
                },
                born: now,
                size,
            });
        }
        for b in self.bursts.iter().rev() {
            if visible(b.p, 6.) {
                ink.draw(b, (now - b.born) / HZ as f32)
            }
        }
    }
}

struct Ink<'a> {
    map: &'a Surface,
    m: &'a mut Mesh,
    puffs: &'a mut Mesh,
    drops: usize,
    lines: usize,
}
impl Ink<'_> {
    fn line(&mut self, a: V, b: V, y: f32, w: f32, light: f32) {
        if self.lines == 0
            || w < 0.003
            || self.map.water(a) != Some(y)
            || self.map.water(b) != Some(y)
        {
            return;
        }
        self.lines -= 1;
        self.m.tri(
            pt(a, y + 0.065),
            pt(b, y + 0.065),
            pt((a + b) * 0.5 + (b - a).unit().rot(PI * 0.5) * w, y + 0.073),
            0xc2f9ff,
            light,
        );
    }
    fn wake(&mut self, p: V, y: f32, dir: V, run: f32, size: f32) {
        for side in [-1., 1.] {
            let across = V(-dir.1, dir.0) * side;
            let point =
                |u: f32| p + (across * (0.21 + 0.86 * u.sqrt()) - dir * (2.45 * u)) * size.sqrt();
            for j in 0..8 {
                let u = j as f32 / 8.;
                self.line(
                    point(u),
                    point(u + 0.13),
                    y,
                    0.104 * run * (1. - u),
                    1.6 - u * 0.7,
                );
            }
        }
    }
    fn draw(&mut self, b: &Burst, age: f32) {
        let u = age / b.life();
        let seed = b.p.0 * 3.71 + b.p.1 * 6.13 + b.born % 37.;
        let blast = b.kind == Kind::Blast;
        let idle = b.kind == Kind::Idle;
        let heavy = blast || b.kind == Kind::Fall;
        let n = if heavy { 32 } else { 16 };
        let power = if idle {
            0.035
        } else if heavy {
            0.145
        } else {
            0.084
        };
        for ring in 0..if heavy { 3 } else { 1 } {
            let v = u - ring as f32 * 0.13;
            if v < 0. || self.lines == 0 {
                break;
            }
            let r = (0.12 + 1.24 * (2. * v - v * v)) * b.size;
            let mut edge = V(1., 0.).rot(seed);
            let turn = TAU / n as f32;
            for i in 0..n {
                let next = edge.rot(turn);
                let glint = 0.5 + 0.5 * (seed + i as f32 * 1.7 + u * 3.).sin();
                self.line(
                    b.p + edge * r,
                    b.p + next * r,
                    b.y,
                    power * (1. - u) * (0.45 + glint),
                    0.68 + (1. - u) * (0.42 + glint * 0.66),
                );
                edge = next;
            }
        }
        if idle || self.drops == 0 {
            return;
        }
        let count = if blast { 76 } else { (11. * b.size) as usize };
        let mut random = seed.to_bits();
        let mut rand = || {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            (random >> 8) as f32 / 16777216.
        };
        for i in 0..count.min(self.drops) {
            let radial = V(1., 0.).rot(i as f32 * 2.4 + seed + rand() * 0.4);
            let column = blast && i % 3 != 0;
            let speed = if column { 0.24 } else { 1. };
            let drift = (radial * (1.2 + rand() * 1.65) * speed + b.dir * 1.65) * b.size.sqrt();
            let flight = (0.24 + rand() * 0.23) * b.size.sqrt() * if column { 1.52 } else { 1. };
            let t = age - rand() * 0.042;
            let w = (0.021 + rand() * 0.028) * b.size.sqrt();
            if t < 0. || t > flight {
                continue;
            }
            let at = b.p + radial * (0.09 * b.size) + drift * t;
            if self.map.water(at) != Some(b.y) {
                continue;
            }
            // A parabola through both contacts. Its previous position
            // stretches the drop along the direction of travel.
            let h = b.y + 0.08 + 11. * t * (flight - t);
            let tail = (0.017 + 0.018 * b.size).min(t);
            let a = pt(at - drift * tail, h - 11. * tail * (flight - 2. * t + tail));
            let across = V(0.8, 0.6) * (w * (1. - 0.4 * t / flight));
            // A wet facet for the reflection, a fine bright lip, and soft spray.
            let l = pt(at - across, h);
            let r = pt(at + across, h);
            self.m.tri(a, l, r, 0xc2f9ff, 1.6);
            self.m
                .glow(|m| m.tri(a, r, pt(at + across * 0.62, h + 0.012), 0xcffaff, 0.78));
            puff(self.puffs, at, h, w * 2.1, 0.26);
            self.drops -= 1;
            if t < 0.16 {
                let q = b.p + radial * ((0.1 + t * 1.9) * b.size);
                let d = V(-radial.1, radial.0) * (0.11 * b.size);
                self.line(q - d, q + d, b.y, 0.16 * (1. - t / 0.16), 1.85);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn arena(level: Level, hill: bool) -> Water {
        let s = State {
            level,
            hill,
            ..Default::default()
        };
        Water::new(&s, &scenery(&s).0, &s.walls())
    }
    #[test]
    fn shorelines() {
        use Level::*;
        let check = |level, hill, wet: &[V], dry: &[V]| {
            let w = arena(level, hill);
            for &p in wet.iter().chain(dry) {
                assert_eq!(
                    w.map.water(p * SCALE).is_some(),
                    wet.contains(&p),
                    "{level:?} hill={hill} {p:?}"
                );
            }
        };
        check(
            CityPark,
            false,
            &[V(5., -13.), V(-12., -10.), V(3., -20.)],
            &[
                V(0., 0.),
                V(0., -11.),
                V(9., -14.5),
                V(6.6, -19.8),
                V(19., -13.5),
                V(21., -18.),
            ],
        );
        check(
            CityPark,
            true,
            &[V(6., 2.), V(-16., -4.), V(4., 13.)],
            &[V(0., 2.), V(9., -5.), V(32., 1.5), V(0., 20.)],
        );
        check(
            Confluence,
            false,
            &[V(0., 7.), V(0., 19.), V(13., -8.)],
            &[V(0., 14.), V(20., -11.5), V(-20., -11.5), V(10., 12.)],
        );
        check(
            Confluence,
            true,
            &[V(0., 15.), V(0., 41.)],
            &[V(0., 33.), V(0., 21.5), V(20., -4.), V(8., 24.)],
        );
        check(WashPark, false, &[], &[V(0., 0.)]);
        check(
            WashPark,
            true,
            &[V(5., 11.), V(-10., 8.), V(6., 49.)],
            &[V(0., 0.), V(26., 2.), V(7.6, 5.4), V(0., 47.6), V(0., 26.)],
        );
        check(
            Zoo,
            false,
            &[V(-11., 10.), V(-44., 7.), V(-16., 33.), V(23.4, -31.4)],
            &[V(0., 0.), V(-44., 0.)],
        );
        check(
            Zoo,
            true,
            &[V(2., 69.), V(-29.6, -33.2)],
            &[V(20., 68.), V(0., 0.)],
        );
        check(
            Cheesman,
            false,
            &[V(0., -1.), V(2., 2.)],
            &[V(0., -4.5), V(3.3, -3.), V(0., 5.)],
        );
        check(Cheesman, true, &[V(0., -1.), V(38., -36.)], &[V(0., 12.)]);
    }

    fn crowd(p: V, count: u32) -> State {
        State {
            level: Level::CityPark,
            players: (1..=count)
                .map(|id| Player {
                    id,
                    p,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
    fn frame(w: &mut Water, s: &State) -> (usize, usize) {
        let (mut m, mut mist) = (Mesh::default(), Mesh::default());
        w.draw(&mut m, &mut mist, s, 0., 1, |_, _| true);
        assert!(m.0.iter().chain(&mist.0).all(|v| v.is_finite()));
        (m.0.len() / 18, mist.0.len() / 36)
    }
    #[test]
    fn fifty_runners_are_bounded() {
        let mut w = arena(Level::CityPark, false);
        let mut s = crowd(V(5., -13.) * SCALE, 50);
        let mut peak = 0;
        for tick in 1..45 {
            s.tick = tick;
            for p in &mut s.players {
                p.p.0 += if tick % 14 < 7 { 0.32 } else { -0.32 }
            }
            let (triangles, drops) = frame(&mut w, &s);
            assert!(w.bursts.len() <= BURSTS && drops <= DROPS && triangles <= LINES + 2 * DROPS);
            peak = peak.max(drops);
        }
        assert_eq!(peak, DROPS);
    }
    #[test]
    fn landings_deaths_and_shots_only_in_water() {
        let mut w = arena(Level::CityPark, false);
        for (point, wet) in [(V(5., 5.), false), (V(5., -13.), true)] {
            let p = point * SCALE;
            let mut s = crowd(p, 1);
            s.tick = 100;
            s.players[0].height = 1.;
            frame(&mut w, &s);
            s.tick += 2;
            s.players[0].height = 0.;
            s.shots = vec![
                Shot {
                    kind: 7,
                    time: 14,
                    end: p,
                    ..Default::default()
                },
                Shot {
                    kind: 2,
                    time: 3,
                    end: p,
                    ..Default::default()
                },
            ];
            frame(&mut w, &s);
            s.tick += 2;
            s.players[0].dead = RESPAWN;
            for b in &mut s.shots {
                b.time -= 2
            }
            let (triangles, drops) = frame(&mut w, &s);
            assert_eq!(frame(&mut w, &s), (triangles, drops));
            if wet {
                assert_eq!(w.bursts.len(), 4);
                assert!(triangles > 0 && drops > 0);
            } else {
                assert_eq!((triangles, drops), (0, 0));
                s.shots.clear();
                s.players[0].dead = 0;
                for _ in 0..60 {
                    s.tick += 1;
                    s.players[0].p.0 += 0.3;
                    assert_eq!(frame(&mut w, &s), (0, 0));
                }
                assert!(w.bursts.is_empty());
            }
        }
    }
}
