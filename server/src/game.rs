use relay_sim::*;
use std::sync::Arc;
pub struct Game {
    pub s: State,
    pub stains: Arc<Vec<Stain>>,
    pub round: u64,
    walls: Vec<Cover>,
    seq: u32,
    seed: u32,
    bots: usize,
}
#[cfg(test)]
fn wall(walls: &[Cover], p: V, d: V, max: f32) -> f32 {
    ray(walls, p, d, max, 0., 0.)
}
// Clip a ray against each cover footprint and test height across that interval.
fn ray(walls: &[Cover], p: V, d: V, range: f32, h0: f32, h1: f32) -> f32 {
    let mut max = range;
    let slope = (h1 - h0) / range.max(0.001);
    for &Cover(q, r, kind) in walls {
        let mut lo = 0f32;
        let mut hi = max;
        for (a, b, c) in [(q.0 - p.0, r.0, d.0), (q.1 - p.1, r.1, d.1)] {
            if c.abs() < 0.00001 {
                if a.abs() > b {
                    hi = -1.;
                }
            } else {
                let (u, v) = ((a - b) / c, (a + b) / c);
                lo = lo.max(u.min(v));
                hi = hi.min(u.max(v));
            }
        }
        if hi >= lo {
            let clearance = roof_height(kind) - 1.13;
            if h0 + slope * lo <= clearance {
                max = lo
            } else if slope < 0. && h0 + slope * hi <= clearance {
                max = (clearance - h0) / slope
            }
        }
    }
    max
}
// Clear the player radius when descending immediately beside a wall.
fn land(walls: &[Cover], a: &mut Player) {
    a.flying = false;
    for &Cover(q, r, _) in walls {
        let v = a.p - q;
        let x = r.0 + 0.46 - v.0.abs();
        let z = r.1 + 0.46 - v.1.abs();
        if x > 0. && z > 0. {
            if x < z {
                a.p.0 += x.copysign(v.0)
            } else {
                a.p.1 += z.copysign(v.1)
            }
        }
    }
}
fn step(walls: &[Cover], p: V, d: V, height: f32) -> V {
    let free = |a: V| {
        !walls.iter().any(|&Cover(q, r, kind)| {
            height < roof_height(kind)
                && (q.0 - a.0).abs() < r.0 + 0.44
                && (q.1 - a.1).abs() < r.1 + 0.44
        })
    };
    let mut a = p;
    if free(a + V(d.0, 0.)) {
        a.0 += d.0
    }
    if free(a + V(0., d.1)) {
        a.1 += d.1
    }
    a.clamp()
}
fn spawn(team: usize, id: u32) -> V {
    let k = 1. - 2. * team as f32;
    V(
        (-31. + (id % 3) as f32) * k,
        ((id * 7 % 25) as f32 - 12.) * 1.55 * k,
    )
}
const RELOAD: [u32; 7] = [0, 0, 57, 50, 85, 65, 0];
fn pellet_damage(distance: f32) -> i32 {
    (40. * (-0.24 * distance).exp()).round() as i32
}
fn start_reload(a: &mut Player) {
    let k = a.slot as usize;
    if a.down == 0 && a.load == 0 && a.reserve[k] > 0 && a.ammo[k] == 0 {
        a.load = RELOAD[k];
    }
}
fn use_medkit(a: &mut Player) {
    if a.down > 0 {
        a.down = 0;
        a.hit_by = 0;
        a.safe = 45;
        a.rescue = 0;
    }
    a.hp = 100;
    a.stash[1] -= 1;
}
fn soldier(id: u32, team: usize, bot: bool, name: String) -> Player {
    Player {
        id,
        team,
        bot,
        name,
        p: spawn(team, id),
        dir: V(1. - 2. * team as f32, 0.),
        hp: 100,
        armor: 30,
        safe: 90,
        slot: 2,
        ammo: MAGS,
        reserve: [0, 0, 1, 1, 1, 1, 0],
        stamina: STAMINA,
        fuel: FUEL,
        input: Input {
            slot: 2,
            ..Default::default()
        },
        ..Default::default()
    }
}
impl Game {
    #[cfg(test)]
    pub fn new(bots: usize) -> Self {
        Self::with_level(bots, Level::Breakwater)
    }
    pub fn with_level(bots: usize, level: Level) -> Self {
        let mut g = Self {
            s: State {
                level,
                ..Default::default()
            },
            stains: Arc::default(),
            round: 0,
            walls: level.cover(),
            seq: 0,
            seed: 14791,
            bots: bots.min(25),
        };
        g.reset();
        g
    }
    fn rng(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    fn reset(&mut self) {
        self.stains = Arc::default();
        self.round += 1;
        let mut players = std::mem::take(&mut self.s.players);
        for p in &mut players {
            *p = soldier(p.id, p.team, p.bot, p.name.clone());
        }
        let random = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos() as usize
            / 1000;
        let track = (self.s.track + 1 + random % (TRACKS.len() - 1)) % TRACKS.len();
        self.s = State {
            level: self.s.level,
            track,
            players,
            left: ROUND,
            ..Default::default()
        };
        if self.s.level == Level::Denver {
            for side in [-1., 1.] {
                for (x, z, kind) in [
                    (27., 0., 0),
                    (13., -11., 0),
                    (6., 6., 0),
                    (27., -8., 1),
                    (12., 1., 1),
                    (21., 17., 1),
                    (16., -6., 2),
                    (8., 12., 3),
                    (2., -10., 4),
                    (24., -14., 6),
                    (18., 2., 6),
                    (7., 18., 6),
                    (23., 8., 7),
                    (5., -6., 7),
                    (15., 12., 8),
                    (8., -12., 8),
                    (19., -3., 9),
                    (2., 14., 9),
                ] {
                    self.s.drops.push(DropSite {
                        p: V(side * x, z),
                        kind,
                        timer: 0,
                    });
                }
            }
            self.fill();
            return;
        }
        for k in [-1., 1.] {
            for (x, z, kind) in [
                (24., 0., 0),
                (11., 12., 1),
                (10., -10., 2),
                (16., 3., 3),
                (1., -16., 4),
                (19., -19., 1),
                // Ammo routes are mirrored across the two halves.
                (7., -3., 1),
                (26., 6., 1),
                (19., 8., 6),
                (7., -14., 6),
                (12., 0., 6),
                (10., 6., 7),
                (21., -12., 7),
                (3., 9., 8),
                (22., 17., 8),
                (15., -3., 9),
                (11., -19., 9),
                (6., 0., 0),
            ] {
                self.s.drops.push(DropSite {
                    p: V(x * k, z * k),
                    kind,
                    timer: 0,
                });
            }
        }
        self.fill();
    }
    fn fill(&mut self) {
        let n = self.s.humans();
        let goal = if self.bots == 0 {
            0
        } else {
            self.bots.max(n.div_ceil(2)).min(25)
        };
        for team in 0..2 {
            let count = self.s.players.iter().filter(|p| p.team == team).count();
            for _ in goal..count {
                if let Some(i) = self.s.players.iter().position(|p| p.team == team && p.bot) {
                    self.s.players.swap_remove(i);
                }
            }
            for _ in count..goal {
                self.seq += 1;
                let id = self.seq;
                let mut b = soldier(
                    id,
                    team,
                    true,
                    format!(
                        "{}-{}",
                        [
                            "Kite", "Rook", "Hex", "Wolf", "Echo", "Nova", "Ash", "Bolt", "Lynx",
                            "Fuse"
                        ][id as usize % 10],
                        id % 100
                    ),
                );
                b.p.0 = if team == 0 { -30. } else { 30. };
                b.safe = 0;
                self.s.players.push(b);
            }
        }
    }
    pub fn join(&mut self, name: &str) -> Option<u32> {
        let n = self.s.humans();
        if n >= 50 {
            return None;
        }
        let a = self
            .s
            .players
            .iter()
            .filter(|p| !p.bot && p.team == 0)
            .count();
        let team = usize::from(a > n - a);
        self.seq += 1;
        let id = self.seq;
        let name: String = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || "_-".contains(*c))
            .take(14)
            .collect();
        if let Some(i) = self.s.players.iter().position(|p| p.team == team && p.bot) {
            self.s.players.swap_remove(i);
        }
        self.s.players.push(soldier(
            id,
            team,
            false,
            if name.is_empty() {
                format!("Ace{id}")
            } else {
                name
            },
        ));
        if n == 0 {
            self.reset()
        } else {
            self.fill()
        }
        Some(id)
    }
    pub fn leave(&mut self, id: u32) {
        self.s.players.retain(|p| p.id != id);
        self.fill();
    }
    pub fn input(&mut self, id: u32, mut input: Input) {
        if input.slot > 6 || !input.mv.len().is_finite() || !input.aim.len().is_finite() {
            return;
        }
        input.slot = input.slot.max(2);
        input.aim = input.aim.clamp();
        if let Some(p) = self.s.players.iter_mut().find(|p| p.id == id && !p.bot) {
            // Preserve taps when multiple control packets arrive between ticks.
            if input.slot != p.input.slot {
                p.fire_pending = false;
            }
            p.pending_items |= input.use_items;
            p.fire_pending |= input.fire;
            p.input = input;
            p.last = self.s.tick;
        }
    }
    fn news(&mut self, msg: String) {
        self.s.feed.insert(0, (self.s.tick, msg));
        self.s.feed.truncate(4)
    }
    fn kill(&mut self, i: usize, by: u32) {
        let v = &mut self.s.players[i];
        let team = 1 - v.team;
        v.flying = false;
        v.height = surface(&self.walls, v.p);
        Arc::make_mut(&mut self.stains).push(Stain {
            tick: self.s.tick,
            p: v.p,
            dir: v.fall,
            height: v.height,
        });
        v.dead = RESPAWN;
        v.moving = false;
        v.sprinting = false;
        v.load = 0;
        v.rescue = 0;
        v.hp = 0;
        v.down = 0;
        let name = v.name.clone();
        self.s.scores[team].kills += 1;
        let mut who = TEAMS[team].to_owned();
        if let Some(a) = self.s.players.iter_mut().find(|p| p.id == by) {
            a.kills += 1;
            who = a.name.clone();
        }
        self.news(format!("{who}  ×  {name}"));
    }
    fn damage(&mut self, i: usize, by: u32, team: usize, amount: i32, limb: bool, impact: V) {
        let p = &mut self.s.players[i];
        if p.dead > 0 || p.safe > 0 || p.team == team {
            return;
        }
        if let Some(a) = self.s.players.iter_mut().find(|a| a.id == by) {
            a.confirm = self.s.tick + 6;
        }
        let p = &mut self.s.players[i];
        p.fall = if impact.len() > 0.001 {
            impact.unit()
        } else {
            p.dir * (-1.)
        };
        let used = p.armor.min(amount * 2 / 3);
        p.armor -= used;
        p.hp -= amount - used;
        if limb && p.hp <= 23 && p.down == 0 {
            p.flying = false;
            p.down = BLEED;
            p.hp = 35;
            p.hit_by = by;
            p.load = 0;
            let name = p.name.clone();
            self.news(format!("{name} down"));
        } else if p.hp <= 0 {
            self.kill(i, by)
        }
    }
    fn blast(&mut self, shot: Shot) {
        let r = radius(shot.kind);
        let power = if shot.kind == 6 { 260. } else { 155. };
        for i in 0..self.s.players.len() {
            let offset = self.s.players[i].p - shot.end;
            let d = offset.len();
            if d < r {
                self.damage(
                    i,
                    shot.owner,
                    shot.team,
                    (power * (1. - 0.72 * d / r)) as i32,
                    false,
                    if d < 0.01 { shot.end - shot.p } else { offset },
                )
            }
        }
        self.s.shots.push(Shot {
            kind: 7,
            time: 14,
            p: V(r, 0.),
            ..shot
        });
    }
    fn fire(&mut self, i: usize) {
        let a = &mut self.s.players[i];
        let k = a.slot as usize;
        if a.cooldown > 0 || a.load > 0 || a.down > 0 || a.dead > 0 {
            return;
        }
        if a.ammo[k] == 0 {
            return;
        }
        a.ammo[k] -= 1;
        start_reload(a);
        a.safe = 0;
        a.cooldown = ([0, 0, 3, 27, 30, 24, 30][k] * if a.rapid > 0 { 2 } else { 3 } / 3).max(2);
        let (p, team, id, dir, aim, bot) = (a.p, a.team, a.id, a.dir, a.input.aim, a.bot);
        let altitude = a.height;
        let mut shot = Shot {
            start_h: altitude,
            end_h: 0.,
            p,
            end: aim,
            kind: k as u8,
            time: 3,
            team,
            owner: id,
        };
        if k >= 4 {
            let max = if k == 6 {
                45.
            } else if k == 5 {
                13.
            } else {
                29.
            };
            let mut range = (aim - p).len().min(max);
            if k == 4 {
                let aimed_height = self
                    .s
                    .players
                    .iter()
                    .filter(|t| t.team != team && t.dead == 0 && (t.p - aim).len() < 0.8)
                    .min_by(|a, b| (a.p - aim).len().total_cmp(&(b.p - aim).len()))
                    .map_or_else(|| surface(&self.walls, aim), |t| t.height);
                range = ray(&self.walls, p, dir, range, altitude, aimed_height);
                for t in &self.s.players {
                    let v = t.p - p;
                    let h = v.dot(dir);
                    if t.team != team && t.dead == 0 && h > 0. && (v - dir * h).len() < 0.65 {
                        range = range.min(h);
                    }
                }
            }
            shot.end = (p + dir * range).clamp();
            shot.end_h = surface(&self.walls, shot.end);
            shot.time = match k {
                4 => (range * 1.4) as u32 + 2,
                5 => 42,
                _ => 69,
            };
            self.s.shots.push(shot);
            return;
        }
        for _ in 0..if k == 3 { 8 } else { 1 } {
            let spread = if k == 3 {
                0.42
            } else if k == 2 {
                0.053
            } else {
                0.
            };
            let d = dir.rot((self.rng() - 0.5) * spread);
            let mut range = if k == 3 { 10. } else { 28. };
            shot.end_h = 0.;
            let mut hit = None;
            for (j, t) in self.s.players.iter().enumerate() {
                if t.team == team || t.dead > 0 {
                    continue;
                }
                let v = t.p - p;
                let h = v.dot(d);
                let side = (v - d * h).len();
                if h >= 0.
                    && h < range
                    && side < 0.67
                    && ray(&self.walls, p, d, h, altitude, t.height) >= h
                {
                    shot.end_h = t.height;
                    hit = Some((j, side > 0.39));
                    range = h;
                }
            }
            if hit.is_none() {
                range = ray(&self.walls, p, d, range, altitude, 0.);
            }
            shot.end = p + d * range;
            self.s.shots.push(shot);
            if let Some((j, limb)) = hit {
                let mut amount = if k == 3 {
                    pellet_damage((self.s.players[j].p - p).len().hypot(altitude - shot.end_h))
                } else {
                    16
                };
                if bot {
                    amount = amount * 2 / 3
                }
                self.damage(j, id, team, amount, limb, d);
            }
        }
    }
    fn ai(&mut self, i: usize) -> Input {
        let a = &self.s.players[i];
        let p = a.p;
        let phase = self.s.tick as f32 / 33. + a.id as f32 * 2.5;
        let mut aim = V(phase.sin() * 5., phase.cos() * 15.);
        let mut best = 100.;
        let mut help = false;
        let mut fire = false;
        for t in &self.s.players {
            if t.dead > 0 || t.id == a.id {
                continue;
            }
            let v = t.p - p;
            let d = v.len();
            let ally = t.team == a.team;
            if ally && (t.down == 0 || d > 9.) {
                continue;
            }
            let clear = ray(&self.walls, p, v.unit(), d, a.height, t.height) >= d;
            let cost = d + if clear { 0. } else { 14. } - if ally { 20. } else { 0. };
            if cost < best {
                best = cost;
                aim = t.p;
                help = ally;
                fire = !ally && clear && d < 19. && phase.sin() > -0.62
            }
        }
        let dest = aim - p;
        let mut mv = dest.unit();
        if help && dest.len() < 2. {
            mv = V(0., 0.)
        } else if fire && dest.len() < 10. {
            mv = mv.rot(if phase.sin() > 0. { 1.45 } else { -1.45 })
        }
        if (step(&self.walls, p, mv * 0.35, a.height) - p).len() < 0.2 {
            mv = mv.rot(if (phase * 0.6).sin() > 0. {
                1.57
            } else {
                -1.57
            });
        }
        if a.down > 0 {
            mv = mv * (-1.)
        }
        let preferred = if dest.len() < 6. { 3 } else { 2 };
        let slot = if a.load > 0 {
            a.slot
        } else {
            [preferred, 2, 3, 4, 5]
                .into_iter()
                .find(|&k| a.ammo[k] > 0 || a.reserve[k] > 0)
                .unwrap_or(2) as u8
        };
        if !help && a.ammo[slot as usize] == 0 && a.reserve[slot as usize] == 0 {
            fire = false;
            if let Some(d) = self
                .s
                .drops
                .iter()
                .filter(|d| d.kind >= 6 && d.timer == 0)
                .min_by(|a, b| (a.p - p).len().total_cmp(&(b.p - p).len()))
            {
                mv = (d.p - p).unit();
            }
        }
        Input {
            sprint: false,
            thrust: false,
            use_items: 0,
            mv,
            aim: aim + V(phase.sin(), (phase * 2.).cos()) * 1.23,
            fire,
            help,
            slot,
        }
    }
    fn update(&mut self, i: usize) {
        let s = &mut self.s;
        let a = &mut s.players[i];
        if a.dead > 0 {
            a.dead -= 1;
            if a.dead == 0 {
                // Preserve exact quantities, including empty magazines and unspent reloads.
                *a = Player {
                    p: spawn(a.team, a.id + a.kills + s.tick % 23),
                    kills: a.kills,
                    saves: a.saves,
                    fuel: a.fuel,
                    ammo: a.ammo,
                    reserve: a.reserve,
                    stash: a.stash,
                    slot: a.slot,
                    input: Input {
                        slot: a.slot,
                        ..Default::default()
                    },
                    ..soldier(a.id, a.team, a.bot, a.name.clone())
                };
            }
            return;
        }
        if a.down > 0 {
            a.down -= 1;
            if a.down == 0 {
                let by = a.hit_by;
                self.kill(i, by);
                return;
            }
        }
        for t in [&mut a.safe, &mut a.speed, &mut a.rapid, &mut a.cooldown] {
            *t = t.saturating_sub(1);
        }
        if !a.bot && s.tick.saturating_sub(a.last) > 15 {
            a.input = Input {
                slot: a.slot,
                aim: a.p + a.dir,
                ..Default::default()
            }
        }
        let use_items = std::mem::take(&mut a.pending_items);
        a.flying = a.input.thrust && a.down == 0 && a.fuel > 0;
        if a.flying {
            a.fuel -= 1;
        }
        let old_height = a.height;
        let floor = surface(&self.walls, a.p);
        let target = if a.flying { ALTITUDE } else { floor };
        let distance = target - a.height;
        if distance.abs() < 0.025 {
            a.height = target;
            a.lift = 0.;
        } else {
            // Ease at both ends and reverse promptly on release.
            if a.lift * distance < 0. {
                a.lift = 0.;
            }
            a.lift += 0.38 * ((distance * 0.26).clamp(-0.31, 0.26) - a.lift);
            a.height = (a.height + a.lift).clamp(floor, ALTITUDE);
        }
        if old_height > 0. && a.height == 0. {
            land(&self.walls, a);
        }
        let mut cmd = a.input;
        cmd.fire |= std::mem::take(&mut a.fire_pending);
        if a.slot != cmd.slot {
            a.load = 0;
            a.slot = cmd.slot;
        }
        if a.load > 0 {
            a.load -= 1;
            if a.load == 0 {
                a.ammo[a.slot as usize] = MAGS[a.slot as usize];
                a.reserve[a.slot as usize] -= 1;
            }
        }
        let grounded = !a.flying && a.height == floor;
        let wants_run = grounded && cmd.sprint && a.down == 0 && !a.exhausted && a.stamina >= 2;
        let pace = if a.down > 0 {
            1.35
        } else if a.speed > 0 {
            9.
        } else if a.bot {
            4.5
        } else {
            6.2
        };
        let pace = if wants_run { pace * 1.55 } else { pace };
        let speed = if grounded || a.down > 0 { pace } else { 8.4 };
        let pos = step(
            &self.walls,
            a.p,
            cmd.mv.unit() * (speed / HZ as f32),
            a.height,
        );
        a.moving = (a.p - pos).len() > 0.001;
        a.sprinting = wants_run && a.moving;
        if a.sprinting {
            a.stamina = a.stamina.saturating_sub(2);
            a.rest = HZ;
            if a.stamina < 2 {
                a.stamina = 0;
                a.exhausted = true;
            }
        } else if a.rest > 0 {
            a.rest -= 1;
        } else {
            a.stamina = (a.stamina + 1).min(STAMINA);
            if a.stamina >= STAMINA / 3 {
                a.exhausted = false;
            }
        }
        a.p = pos;
        if (cmd.aim - pos).len() > 0.01 {
            a.dir = (cmd.aim - pos).unit();
        }
        if a.height == 0. {
            for d in &mut s.drops {
                if d.timer > 0 || (a.p - d.p).len() >= 1.25 || (a.down > 0 && d.kind != 1) {
                    continue;
                }
                match d.kind {
                    0..=3 => a.stash[d.kind] += 1,
                    4 if !a.bot => a.ammo[6] += 1,
                    k @ 6..=9 => a.reserve[k - 4] += 1,
                    _ => continue,
                }
                d.timer = if d.kind == 4 { 45 * HZ } else { 18 * HZ };
                if a.down > 0 {
                    use_medkit(a);
                    return;
                }
            }
        }
        if (use_items & 2 != 0 || a.bot) && a.stash[1] > 0 && a.hp < 100 {
            use_medkit(a);
        }
        if a.down > 0 {
            return;
        }
        if (use_items & 1 != 0 || a.bot) && a.stash[0] > 0 && a.armor < 100 {
            a.armor = 100;
            a.stash[0] -= 1;
        }
        for (i, timer) in [(2, &mut a.speed), (3, &mut a.rapid)] {
            if a.stash[i] > 0 && (use_items & (1 << i) != 0 || (a.bot && *timer == 0)) {
                *timer += 10 * HZ;
                a.stash[i] -= 1;
            }
        }
        start_reload(a);
        let team = a.team;
        if cmd.help && grounded {
            if let Some(j) = s.players.iter().position(|t| {
                t.team == team
                    && t.down > 0
                    && (t.p - pos).len() < 2.7
                    && (t.height - floor).abs() < 0.5
                    && ray(
                        &self.walls,
                        pos,
                        (t.p - pos).unit(),
                        (t.p - pos).len(),
                        floor,
                        t.height,
                    ) >= (t.p - pos).len()
            }) {
                let id = s.players[j].id;
                let a = &mut s.players[i];
                if a.target != id {
                    a.target = id;
                    a.rescue = 0
                }
                a.rescue += 1;
                if a.rescue >= 60 {
                    a.rescue = 0;
                    a.saves += 1;
                    let name = a.name.clone();
                    s.scores[team].saves += 1;
                    let t = &mut s.players[j];
                    t.down = 0;
                    t.hp = 60;
                    t.safe = 45;
                    let who = t.name.clone();
                    self.news(format!("{name}  +  {who}"));
                }
                return;
            }
        }
        self.s.players[i].rescue = 0;
        if cmd.fire {
            self.fire(i);
        }
    }
    pub fn tick(&mut self) {
        if self.s.pause > 0 {
            self.s.pause -= 1;
            if self.s.pause == 0 {
                if self.s.humans() > 0 {
                    self.s.level = self.s.level.next();
                    self.walls = self.s.level.cover();
                }
                self.reset()
            }
            return;
        }
        self.s.tick += 1;
        for d in &mut self.s.drops {
            d.timer = d.timer.saturating_sub(1)
        }
        let mut blasts = vec![];
        self.s.shots.retain_mut(|x| {
            x.time -= 1;
            if x.time == 0 && (4..=6).contains(&x.kind) {
                blasts.push(*x)
            }
            x.time > 0
        });
        for shot in blasts {
            self.blast(shot)
        }
        let n = self.s.players.len();
        for j in 0..n {
            let i = (j + self.s.tick as usize) % n;
            if self.s.players[i].bot {
                self.s.players[i].input = self.ai(i);
            }
            self.update(i);
        }
        self.s.left -= 1;
        if self.s.left == 0 {
            self.s.shots.clear();
            self.s.pause = INTERMISSION;
        }
    }
}
