use rumble_sim::*;
use std::sync::Arc;
mod coop;
mod moves;
mod stages;
pub struct Game {
    pub s: State,
    pub stains: Arc<Vec<Stain>>,
    /// Marks already expired this round. Offsets the indices sessions have sent.
    pub expired: usize,
    casts: Vec<moves::Cast>,
    /// Who wants to be which champion after dying.
    wishes: Vec<(u32, u8)>,
    wet: std::collections::VecDeque<(u32, V, f32)>,
    pub round: u64,
    walls: Vec<Cover>,
    seq: u32,
    seed: u32,
    bots: usize,
    last_human_alive: Option<u32>,
}
#[cfg(test)]
fn wall(walls: &[Cover], p: V, d: V, max: f32) -> f32 {
    ray(walls, p, d, max, 0., 0.)
}
// Clear the player radius when descending immediately beside a wall.
fn land(half: V, walls: &[Cover], a: &mut Player) {
    a.flying = false;
    for &Cover(q, r, _) in walls {
        let v = a.p - q;
        let x = r.0 + 0.46 - v.0.abs();
        let z = r.1 + 0.46 - v.1.abs();
        if x > 0. && z > 0. {
            // The closest edge can leave too little room against the arena boundary.
            let side = a.p + V(x.copysign(v.0), 0.);
            let end = a.p + V(0., z.copysign(v.1));
            a.p = if end.bounded(half).1 != end.1 || (x < z && side.bounded(half).0 == side.0) {
                side
            } else {
                end
            };
        }
    }
    // Between two walls, away from one can be into the other.
    a.p = touchdown(half, walls, a.p, 0.);
}
/// The nearest place to `p` where a player can stand, no higher than `top`.
fn touchdown(half: V, walls: &[Cover], p: V, top: f32) -> V {
    let valid = |q: V| {
        let h = surface(walls, q);
        h <= top
            && walls.iter().all(|&Cover(c, r, k)| {
                roof_height(k) <= h
                    || (q.0 - c.0).abs() >= r.0 + 0.45
                    || (q.1 - c.1).abs() >= r.1 + 0.45
            })
    };
    if valid(p) {
        return p;
    }
    for radius in 1..=180 {
        for i in 0..24 {
            let turn = i as f32 * std::f32::consts::TAU / 24.;
            let q = (p + V(radius as f32 * 0.5, 0.).rot(turn)).bounded(half);
            if valid(q) {
                return q;
            }
        }
    }
    p
}
fn step(half: V, walls: &[Cover], p: V, d: V, height: f32) -> V {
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
    a.bounded(half)
}
fn spawn(level: Level, team: usize, id: u32) -> V {
    let k = 1. - 2. * team as f32;
    if level == Level::Mall {
        let slot = id % 25;
        return V(
            (slot % 5) as f32 * 5. - 10.,
            -21.9 + (slot / 5) as f32 * 1.28,
        ) * (k * SCALE);
    }
    V(
        (-31. + (id % 3) as f32) * k,
        ((id * 7 % 25) as f32 - 12.) * 1.55 * k,
    ) * SCALE
}
/// Ticks to put in a new magazine. A rocket is in before the pause after a shot is over.
const RELOAD: [u32; 9] = [0, 0, 28, 50, 28, 65, 0, 60, 0];
/// What the saw does each time it bites something too big to cut in half.
const SAW_BITE: i32 = 22;
const KICK_TICKS: u32 = HZ / 3;
fn pellet_damage(distance: f32) -> i32 {
    2 * (40. * (-0.24 * distance).exp()).round() as i32
}
fn start_reload(a: &mut Player) {
    let k = a.slot as usize;
    if a.reserve[k] == 0 || a.ammo[k] != 0 || MAGS[k] == 0 {
        return;
    }
    if a.rapid > 0 {
        a.load = 0;
        a.ammo[k] = MAGS[k];
        a.reserve[k] -= 1;
    } else if a.load == 0 {
        a.load = RELOAD[k];
    }
}
/// Names reach every browser, so keep only harmless characters.
fn callsign(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric() || "_-".contains(*c))
        .take(14)
        .collect()
}
/// Hand over a bag and say what was in it.
fn plunder(a: &mut Player, bag: &Bag) -> String {
    let mut list = vec![];
    a.armor = a.armor.saturating_add(bag.armor);
    if bag.armor > 0 {
        list.push(format!("{} armor", bag.armor));
    }
    a.medkits = a.medkits.saturating_add(bag.medkits);
    if bag.medkits > 0 {
        list.push(format!("{} {}", bag.medkits, LOOT[1]));
    }
    for k in PACKED {
        a.reserve[k] = a.reserve[k].saturating_add(bag.packs[k]);
        if bag.packs[k] > 0 {
            list.push(format!("{} {}", bag.packs[k], LOOT[k + 4]));
        }
    }
    a.ammo[6] = a.ammo[6].saturating_add(bag.raids);
    if bag.raids > 0 {
        list.push(format!("{} {}", bag.raids, LOOT[4]));
    }
    list.join(" · ")
}
/// Put a downed player back on their feet.
fn get_up(a: &mut Player) {
    a.down = 0;
    a.hit_by = 0;
    a.hp = 60;
    a.safe = 45;
    a.rescue = 0;
}
fn soldier(level: Level, id: u32, team: usize, bot: bool, name: String) -> Player {
    Player {
        id,
        team,
        bot,
        name,
        p: spawn(level, team, id),
        dir: if level == Level::Mall {
            V(0., 1. - 2. * team as f32)
        } else {
            V(1. - 2. * team as f32, 0.)
        },
        hp: 100,
        armor: 30,
        safe: 90,
        slot: 2,
        ammo: MAGS,
        reserve: [0, 0, 1, 1, 1, 1, 0, 0, 0],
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
        Self::with_level(bots, Level::Denver)
    }
    pub fn with_level(bots: usize, level: Level) -> Self {
        let mut g = Self {
            s: State {
                level,
                ..Default::default()
            },
            stains: Arc::default(),
            expired: 0,
            casts: Vec::new(),
            wishes: Vec::new(),
            wet: Default::default(),
            round: 0,
            walls: level.cover(),
            seq: 0,
            seed: 14791,
            bots: bots.min(25),
            last_human_alive: None,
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
        self.expired = 0;
        self.wet.clear();
        self.casts.clear();
        self.round += 1;
        self.last_human_alive = (self.s.hill && self.s.humans() > 0).then_some(0);
        let mut players = std::mem::take(&mut self.s.players);
        for p in &mut players {
            *p = Player {
                hero: p.hero,
                run: p.run,
                lap: p.lap,
                ..soldier(self.s.level, p.id, p.team, p.bot, p.name.clone())
            };
            moves::start(p);
        }
        let random = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos() as usize
            / 1000;
        let next = (self.s.track + 1 + random % (ROTATION - 1)) % ROTATION;
        let track = self.s.level.song().unwrap_or(next);
        let coop = self.s.coop.take().map(|c| Coop {
            code: c.code,
            host: c.host,
            stage: c.stage,
            lap: c.lap,
            ..Default::default()
        });
        if coop.is_some() {
            players.retain(|p| !p.bot);
        }
        self.s = State {
            coop,
            level: self.s.level,
            track,
            players,
            hill: self.s.hill,
            left: if self.s.hill { HILL_ROUND } else { ROUND },
            ..Default::default()
        };
        self.walls = self.s.walls();
        let scale = self.s.scale();
        if self.s.level != Level::Denver || self.s.hill {
            // Keep paired pickups accessible when a landmark occupies a supply lane.
            for (x, z, kind, out) in [
                (26., 0., 0),
                (13., -10., 0),
                (7., 6., 0),
                (27., -8., 1),
                (10., 1., 1),
                (21., 17., 1),
                (16., -6., 2),
                (8., 12., 3),
                (2., -11., 4),
                (24., -14., 6),
                (18., 2., 6),
                (7., 18., 6),
                (23., 8., 7),
                (5., -6., 7),
                (15., 12., 8),
                (8., -12., 8),
                (19., -3., 9),
                (2., 14., 9),
                (10., -15., 11),
                (6., -16., 11),
            ]
            .into_iter()
            // A longer arena gets the same again farther out.
            .flat_map(|(x, z, kind)| {
                let blocks = (self.s.half().0 / (34. * scale)).round() as i32;
                (0..blocks).map(move |n| (x, z, kind, 34 * n))
            })
            .collect::<Vec<_>>()
            {
                let mall = self.s.level == Level::Mall;
                let target = if mall {
                    V(z * 0.69, x * 0.73)
                } else {
                    V(x + out as f32, z)
                } * scale;
                let p = (2 + out..=27 + out)
                    .flat_map(|x| {
                        (-20..=20).map(move |z| {
                            if mall {
                                V(z as f32, x as f32) * scale
                            } else {
                                V(x as f32, z as f32) * scale
                            }
                        })
                    })
                    .filter(|&p| {
                        (!mall || p.1 <= 20. * scale)
                            && self.walls.iter().all(|&Cover(q, r, _)| {
                                (p.0 - q.0).abs() > r.0 + 1. || (p.1 - q.1).abs() > r.1 + 1.
                            })
                            && self.s.drops.iter().all(|d| (d.p - p).len() > 2.5)
                    })
                    .min_by(|a, b| (*a - target).len().total_cmp(&(*b - target).len()))
                    .expect("open supply lane");
                for side in [-1., 1.] {
                    self.s.drops.push(DropSite {
                        p: if mall { p * side } else { V(side * p.0, p.1) },
                        kind,
                        timer: 0,
                        ..Default::default()
                    });
                }
            }
            self.prepare();
            return;
        }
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
                    (10., -15., 11),
                    (19., -7., 11),
                ] {
                    self.s.drops.push(DropSite {
                        p: V(side * x, z) * scale,
                        kind,
                        timer: 0,
                        ..Default::default()
                    });
                }
            }
            self.prepare();
            return;
        }
    }
    fn prepare(&mut self) {
        self.fill();
        if !self.s.hill {
            return;
        }
        let (p, dir) = self.s.flight();
        let scale = self.s.scale();
        let mall = self.s.level == Level::Mall;
        let n = self.s.players.len().max(1);
        for (index, a) in self.s.players.iter_mut().enumerate() {
            a.p = p;
            a.dir = dir;
            a.aboard = true;
            a.height = DROP_HEIGHT;
            // Each bot has its own exit time and landing corridor.
            let along = 2. * (index as f32 + 0.5) / n as f32 - 1.;
            let across = ((index * 17 % 29) as f32 / 14. - 1.) * if mall { 12. } else { 19. };
            a.landing =
                (dir * (along * if mall { 19. } else { 29. }) + V(-dir.1, dir.0) * across) * scale;
        }
    }
    fn fill(&mut self) {
        if self.s.coop.is_some() {
            return;
        }
        let n = self.s.humans();
        let goal = if self.bots == 0 {
            0
        } else {
            self.bots.max(n.div_ceil(2)).min(25)
        };
        // Solo matches have a single roster, without team quotas.
        let groups = if self.s.hill { 1 } else { 2 };
        let goal = if self.s.hill {
            (2 * self.bots).max(n)
        } else {
            goal
        };
        for team in 0..groups {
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
                    self.s.level,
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
                if self.s.level != Level::Mall {
                    b.p.0 = if team == 0 { -30. } else { 30. } * SCALE;
                }
                b.safe = 0;
                b.hero = 1 + (id % HEROES.len() as u32) as u8;
                moves::start(&mut b);
                self.s.players.push(b);
            }
        }
    }
    pub fn join(&mut self, name: &str) -> Option<u32> {
        let (hill, name) = name
            .strip_prefix("hill:")
            .map_or((false, name), |v| (true, v));
        if self.s.humans() == 0 {
            self.s.hill = hill;
            self.s.players.clear();
        }
        let name = if let Some((choice, call)) = name.split_once(':') {
            if self.s.humans() == 0 {
                if let Some(&level) = choice.parse::<usize>().ok().and_then(|i| Level::ALL.get(i)) {
                    self.s.level = level;
                    self.walls = level.cover();
                }
            }
            call
        } else {
            name
        };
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
        let team = usize::from(!self.s.hill && a > n - a);
        self.seq += 1;
        let id = self.seq;
        let name = callsign(name);
        let locked = self.s.hill && n > 0 && (self.s.tick >= FLIGHT || self.s.pause > 0);
        let bot = self
            .s
            .players
            .iter()
            .position(|p| {
                (self.s.hill || p.team == team)
                    && p.bot
                    && p.dead == 0
                    && !(locked && self.s.pause > 0)
            })
            .or_else(|| {
                // Spectators must not erase results. Only a full roster gives up its last place.
                if locked {
                    return (self.s.players.len() >= 50)
                        .then(|| {
                            let list = &self.s.players;
                            (0..list.len())
                                .filter(|&i| list[i].bot)
                                .min_by_key(|&i| list[i].rank())
                        })
                        .flatten();
                }
                self.s
                    .players
                    .iter()
                    .position(|p| (self.s.hill || p.team == team) && p.bot)
            })
            .map(|i| self.s.players.swap_remove(i));
        let mut recruit = soldier(
            self.s.level,
            id,
            team,
            false,
            if name.is_empty() {
                format!("Ace{id}")
            } else {
                name
            },
        );
        if locked {
            // Late arrivals inherit a surviving bot's position and health, or watch.
            if let Some(bot) = bot.filter(|a| a.dead == 0 && self.s.pause == 0) {
                recruit = Player {
                    id,
                    bot: false,
                    name: recruit.name,
                    kills: 0,
                    saves: 0,
                    deaths: 0,
                    input: recruit.input,
                    act: 0,
                    special_pending: false,
                    ..bot
                };
            } else {
                recruit.dead = 1;
                recruit.hp = 0;
            }
        }
        if self.s.hill && !locked {
            recruit.aboard = true;
            recruit.p = self.s.flight().0;
            recruit.height = DROP_HEIGHT;
        }
        self.s.players.push(recruit);
        if n == 0 {
            self.reset()
        } else if !self.s.hill {
            self.fill()
        }
        Some(id)
    }
    /// Wear one of the looks in `HEROES`, counted from one.
    pub fn dress(&mut self, id: u32, hero: u8) {
        if hero as usize <= HEROES.len()
            && let Some(p) = self.s.players.iter_mut().find(|p| p.id == id)
        {
            let fresh = p.hero == 0 || hero == 0;
            p.hero = hero;
            if fresh {
                moves::start(p);
            }
            if hero == LION {
                p.slot = CHAINSAW;
                p.input.slot = CHAINSAW;
            }
        }
    }
    /// Come back from the next death in the campaign as another champion.
    pub fn swap(&mut self, id: u32, hero: u8) {
        if self.s.coop.is_none() || !(1..=HEROES.len()).contains(&usize::from(hero)) {
            return;
        }
        match self.s.players.iter().find(|p| p.id == id) {
            Some(p) if p.dead > 0 => self.dress(id, hero),
            Some(p) if p.down > 0 => {
                self.wishes.retain(|w| w.0 != id);
                self.wishes.push((id, hero));
            }
            _ => {}
        }
    }
    pub fn leave(&mut self, id: u32) {
        self.s.players.retain(|p| p.id != id);
        self.s.drops.retain(|d| d.owner != id);
        self.promote();
        if self.s.hill && self.s.humans() == 0 {
            self.s.players.clear();
            self.s.hill = false;
            self.reset();
        } else if !self.s.hill {
            self.fill();
        }
    }
    pub fn input(&mut self, id: u32, mut input: Input) {
        if !(2..=LAST_SLOT).contains(&input.slot)
            || !input.mv.len().is_finite()
            || !input.aim.len().is_finite()
        {
            return;
        }
        input.aim = input.aim.bounded(self.s.half());
        if let Some(p) = self.s.players.iter_mut().find(|p| p.id == id && !p.bot) {
            // Preserve taps when multiple control packets arrive between ticks.
            if input.slot != p.input.slot {
                p.fire_pending = false;
            }
            p.fire_pending |= input.fire;
            p.special_pending |= input.special;
            p.input = input;
            p.last = self.s.tick;
        }
    }
    fn news(&mut self, msg: String) {
        self.s.feed.insert(0, (self.s.tick, msg));
        self.s.feed.truncate(4)
    }
    fn kill(&mut self, i: usize, by: u32) {
        let mut earned = false;
        let v = &mut self.s.players[i];
        let fate = signature(v.hit_weapon);
        let issued = arsenal::cause(v.hit_weapon);
        v.act = 0;
        let spot = v.p;
        v.streak = 0;
        v.power = 0;
        let team = 1 - v.team;
        v.flying = false;
        v.height = surface(&self.walls, v.p);
        let center = v.p + v.fall * if v.in_bits() { 0.25 } else { 0.67 };
        let machine = v.role.is_target();
        if !machine {
            self.wet.push_back((self.s.tick + BLOOD, center, v.height));
        }
        let mark = Stain {
            print: 0,
            victim: v.id,
            team: v.team,
            weapon: v.hit_weapon,
            point_blank: v.point_blank,
            tick: self.s.tick,
            p: v.p,
            dir: v.fall,
            height: v.height,
        };
        if !machine {
            Arc::make_mut(&mut self.stains).push(mark);
        }
        v.eliminated = self.s.tick;
        v.deaths += 1;
        v.killer_id = Some(by);
        v.dead = RESPAWN;
        v.burn = 0;
        v.moving = false;
        v.sprinting = false;
        v.load = 0;
        v.rescue = 0;
        v.hp = 0;
        v.down = 0;
        let (id, name) = (v.id, v.name.clone());
        if let Some(n) = self.wishes.iter().position(|w| w.0 == id) {
            let (_, hero) = self.wishes.swap_remove(n);
            self.dress(id, hero);
        }
        if self.s.hill {
            self.spill(i);
        } else if self.s.coop.is_some() {
            self.reward(i);
        }
        if by == 0 {
            self.news(format!("ZONE × {name}"));
            return;
        }
        if !self.s.hill {
            self.s.scores[team].kills += 1;
        }
        // The attacker may have disconnected before a victim bleeds out.
        let mut who = if self.s.hill { "GONE" } else { TEAMS[team] }.to_owned();
        if let Some(a) = self.s.players.iter_mut().find(|p| p.id == by) {
            a.kills += 1;
            if fate.is_none() && moves::eligible(a, self.s.coop.as_ref()) {
                let share = if a.bot { moves::BOT_KILLS } else { 1 };
                moves::gain(a, KILL_CHARGE / share);
            }
            who = a.name.clone();
            // A trade kill after your own death does not start the next streak.
            if a.dead == 0 {
                if a.down > 0 {
                    get_up(a);
                }
                a.streak += 1;
                let goal = if self.s.coop.is_some() {
                    SQUAD_STREAK
                } else {
                    STREAK
                };
                if a.streak % goal == 0 && !a.bot {
                    earned = true;
                }
            }
        }
        let mut line = format!("{who}  ×  {name}");
        if let Some(m) = fate {
            line.push_str("  ·  ");
            line.push_str(m.fate);
        }
        if let Some(w) = issued {
            line.push_str("  ·  ");
            line.push_str(w);
        }
        self.news(line);
        if earned {
            self.star(by, spot);
        }
    }
    /// Drop a star for one player on open ground near `spot`.
    fn star(&mut self, owner: u32, spot: V) {
        let Some(p) = self.clearing(spot, true) else {
            return;
        };
        // One star at a time. A new one replaces the old.
        self.s.drops.retain(|d| d.owner != owner);
        self.s.drops.push(DropSite {
            p,
            kind: STAR_KIND,
            timer: 0,
            owner,
            until: self.s.tick + STAR,
            ..Default::default()
        });
    }
    /// The nearest open ground to `spot`, clear of stars and bags already there.
    fn clearing(&self, spot: V, safe: bool) -> Option<V> {
        let zone = (safe && self.s.hill).then(|| self.s.zone());
        let open = |p: V| {
            zone.is_none_or(|z| p.0.abs() < z.0 - 1. && p.1.abs() < z.1 - 1.)
                && (p - p.bounded(self.s.half())).len() < 0.001
                && self.walls.iter().all(|&Cover(q, r, _)| {
                    (p.0 - q.0).abs() > r.0 + 0.6 || (p.1 - q.1).abs() > r.1 + 0.6
                })
                && self
                    .s
                    .drops
                    .iter()
                    .all(|d| !matches!(d.kind, STAR_KIND | BAG_KIND) || (d.p - p).len() > 1.2)
        };
        (0..90)
            .flat_map(|ring| {
                (0..16).map(move |i| {
                    spot + V(ring as f32 * 0.6, 0.).rot(i as f32 * std::f32::consts::TAU / 16.)
                })
            })
            .find(|&p| open(p))
    }
    /// Leave everything the player at `i` was carrying where they fell.
    fn spill(&mut self, i: usize) {
        let v = &self.s.players[i];
        let mut packs = v.reserve;
        // A magazine they had started counts as a pack.
        for k in PACKED {
            packs[k] += u16::from(v.ammo[k] > 0);
        }
        // Nobody finds an empty bag.
        packs[2] = packs[2].max(1);
        let bag = Bag {
            armor: v.armor,
            packs,
            raids: v.ammo[6],
            medkits: v.medkits,
        };
        if let Some(p) = self.clearing(v.p, false) {
            self.s.drops.push(DropSite {
                p,
                kind: BAG_KIND,
                bag,
                ..Default::default()
            });
        }
    }
    fn damage(
        &mut self,
        i: usize,
        by: u32,
        team: usize,
        amount: i32,
        limb: bool,
        impact: V,
        weapon: u8,
    ) {
        let p = &mut self.s.players[i];
        if !p.opponent(by, team, self.s.hill) || p.safe > 0 || p.power > 0 {
            return;
        }
        // However many enemies crowd around the wounded, a friend has time to get there.
        let wounded = self.s.coop.is_some() && !p.bot && p.down > 0;
        if wounded && self.s.tick < p.hurt + WOUNDED_REST {
            return;
        }
        let amount = if wounded { amount.min(5) } else { amount };
        let (pos, height) = (p.p, p.height);
        let mut close = false;
        if let Some(a) = self.s.players.iter_mut().find(|a| a.id == by) {
            close = weapon == 3 && (pos - a.p).len().hypot(height - a.height) <= 3.;
            a.confirm = self.s.tick + 6;
        }
        let squad = self.s.coop.is_some();
        let p = &mut self.s.players[i];
        p.hurt = self.s.tick;
        // Signature moves are strong enough. A crowd that comes from every side is, too.
        let plain = weapon > 0 && signature(weapon).is_none();
        let mut amount = amount;
        if plain && p.weak_to(weapon) {
            amount *= 2;
            // Fast weapons land several times a second. Let every burst play out.
            if p.weak == 0 || self.s.tick >= p.weak + 12 {
                p.weak = self.s.tick;
            }
        }
        if plain && !(squad && !p.bot) && p.back_to(impact) {
            amount += (amount + 1) / 2;
            if p.back == 0 || self.s.tick >= p.back + 9 {
                p.back = self.s.tick;
            }
        }
        p.hit_weapon = weapon;
        p.point_blank = close;
        p.fall = if impact.len() > 0.001 {
            impact.unit()
        } else {
            p.dir * (-1.)
        };
        let special = signature(weapon).is_some();
        if (weapon == SAW || special) && !p.tough() {
            // Neither armor nor a last stand can save them.
            self.kill(i, by);
            return;
        }
        // Ordinary weapons must get through all the armor before doing damage.
        let used = if special { 0 } else { p.armor.min(amount) };
        p.armor -= used;
        p.hp -= amount - used;
        // In the campaign players always go down first, and enemies never do.
        let falls = if squad {
            !p.bot && p.hp <= 0
        } else {
            limb && used < amount && p.hp <= 23
        };
        if falls && p.down == 0 {
            p.flying = false;
            p.burn = 0;
            if squad {
                p.safe = HZ;
            }
            p.down = if squad { LAST_STAND } else { BLEED };
            p.hp = 35;
            p.hit_by = by;
            p.load = 0;
            let name = p.name.clone();
            self.news(format!("{name} down"));
        } else if p.hp <= 0 {
            self.kill(i, by)
        }
    }
    /// Everyone on fire loses a little more, wherever they run.
    fn smoulder(&mut self) {
        for i in 0..self.s.players.len() {
            let p = &mut self.s.players[i];
            if p.burn == 0 {
                continue;
            }
            p.burn -= 1;
            if p.dead > 0 || p.power > 0 {
                p.burn = 0;
            } else if p.burn % 10 == 0 {
                let (by, team) = (p.lit_by, 1 - p.team);
                self.damage(i, by, team, 3, false, V(0., 0.), FLAME);
            }
        }
    }
    /// A cone of fire that lights everyone in it.
    fn torch(&mut self, i: usize, shot: Shot) {
        let a = &self.s.players[i];
        let (p, dir, bot) = (a.p, a.dir, a.bot);
        let reach = ray(&self.walls, p, dir, FLAME_REACH, shot.start_h, shot.start_h);
        for j in 0..self.s.players.len() {
            let t = &self.s.players[j];
            let v = t.p - p;
            let h = v.dot(dir);
            let wide = (0.55 + 0.2 * h) * t.role.figure().bulk.max(1.);
            if !t.opponent(shot.owner, shot.team, self.s.hill)
                || !(0. ..FLAME_REACH).contains(&h)
                || (v - dir * h).len() > wide
                || (t.height - shot.start_h).abs() > 2.2
                || ray(&self.walls, p, v.unit(), v.len(), shot.start_h, t.height) < v.len()
            {
                continue;
            }
            let burns = t.safe == 0 && t.power == 0;
            let amount = if bot { 4 } else { 7 };
            self.damage(j, shot.owner, shot.team, amount, false, dir, FLAME);
            let t = &mut self.s.players[j];
            if burns && t.dead == 0 && t.down == 0 {
                t.burn = BURN;
                t.lit_by = shot.owner;
            }
        }
        self.s.shots.push(Shot {
            end: p + dir * reach,
            end_h: shot.start_h,
            kind: FLAME,
            time: 6,
            ..shot
        });
    }
    /// The chain cuts the nearest one it touches.
    fn saw(&mut self, i: usize, shot: Shot) {
        let a = &self.s.players[i];
        let (p, dir) = (a.p, a.dir);
        let near = (0..self.s.players.len())
            .filter(|&j| {
                let t = &self.s.players[j];
                let v = t.p - p;
                let h = v.dot(dir);
                let bulk = t.role.figure().bulk.max(1.);
                t.opponent(shot.owner, shot.team, self.s.hill)
                    && t.safe == 0
                    && h > -0.2
                    && h < SAW_REACH + (bulk - 1.) * 0.67
                    && (v - dir * h).len() < 0.8 * bulk
                    && (t.height - shot.start_h).abs() < 1.5
                    && ray(&self.walls, p, v.unit(), v.len(), shot.start_h, t.height) >= v.len()
            })
            .min_by(|&a, &b| {
                let far = |j: usize| (self.s.players[j].p - p).len();
                far(a).total_cmp(&far(b))
            });
        if let Some(j) = near {
            self.damage(j, shot.owner, shot.team, SAW_BITE, false, dir, SAW);
            // It takes a moment to get through someone.
            let a = &mut self.s.players[i];
            a.slow = a.slow.max(12);
            if self.s.players[j].dead > 0 {
                self.s.players[i].cooldown = 15;
            }
        }
        self.s.shots.push(Shot {
            end: p + dir * SAW_REACH,
            end_h: shot.start_h,
            kind: SAW,
            time: 6,
            ..shot
        });
    }
    fn blast(&mut self, shot: Shot) {
        let r = radius(shot.kind);
        let power = match shot.kind {
            6 => 260.,
            _ => 155.,
        };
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
                    shot.kind,
                )
            }
        }
        self.s.shots.push(Shot {
            kind: 7,
            time: 14,
            p: V(r, 0.),
            ..shot
        });
        self.demolish(&shot, r, power);
    }
    /// Damage the scenery that a blast reaches, and blow up whatever has had enough.
    fn demolish(&mut self, shot: &Shot, r: f32, power: f32) {
        let (plan, unit) = self.s.plan();
        let gone = self.s.rubble(&plan);
        let gap = |i: usize| {
            let Cover(q, half, kind) = plan[i];
            let off = |p: f32, q: f32, half: f32| ((p - q * unit).abs() - half * unit).max(0.);
            V(off(shot.end.0, q.0, half.0), off(shot.end.1, q.1, half.1))
                .len()
                .hypot((shot.end_h - roof_height(kind)).max(0.))
        };
        let mut seen = vec![false; plan.len()];
        let mut fell = false;
        for i in 0..plan.len() {
            if seen[i] || gone[i] || gap(i) >= r {
                continue;
            }
            let object = joined(&plan, i);
            for &j in &object {
                seen[j] = true;
            }
            let Some(tough) = toughness(self.s.level, &plan, &object) else {
                continue;
            };
            let d = object.iter().map(|&j| gap(j)).fold(r, f32::min);
            let at = object[0] as u16;
            let n = self.s.wrecks.iter().position(|w| w.at == at);
            let n = n.unwrap_or_else(|| {
                self.s.wrecks.push(Wreck {
                    at,
                    tick: 0,
                    left: tough,
                });
                self.s.wrecks.len() - 1
            });
            let w = &mut self.s.wrecks[n];
            w.tick = self.s.tick;
            w.left = (w.left - (power * (1. - 0.72 * d / r)) as i32).max(0);
            if !w.gone() {
                continue;
            }
            fell = true;
            // For show. The blast that did it has already hurt whoever stood here.
            let Cover(q, half, _) = plan[i];
            self.s.shots.push(Shot {
                kind: 7,
                time: 14,
                p: V((half.len() * unit * 1.5).clamp(2.5, 6.), 0.),
                end: q * unit,
                end_h: 0.,
                // Browsers tell explosions of the same tick apart by their owner.
                owner: u32::MAX - at as u32,
                ..*shot
            });
        }
        if fell {
            self.walls = self.s.walls();
            // The living fall by themselves.
            for p in self.s.players.iter_mut().filter(|p| p.dead > 0) {
                p.height = p.height.min(surface(&self.walls, p.p));
            }
        }
    }
    fn fire(&mut self, i: usize) {
        let a = &mut self.s.players[i];
        let k = a.slot as usize;
        if a.act > 0 && MOVE + a.hero == KETTLEBELL {
            return;
        }
        if (a.cooldown > 0 && a.rapid == 0) || a.load > 0 || a.dead > 0 {
            return;
        }
        if a.ammo[k] == 0 {
            return;
        }
        if a.bot && self.s.coop.is_some() {
            if let Some(w) = arsenal::carried(a.role, a.id) {
                return self.launch(i, w);
            }
        }
        if a.slot != CHAINSAW {
            a.ammo[k] -= 1;
            start_reload(a);
        }
        a.safe = 0;
        a.cooldown = [0, 0, 3, 27, 30, 24, 30, 4, 5][k];
        let (p, team, id, dir, aim, bot) = (a.p, a.team, a.id, a.dir, a.input.aim, a.bot);
        if k == 4 {
            a.recoil = dir * (-2.);
            a.recoil_ticks = KICK_TICKS;
        }
        let altitude = a.height - if a.down > 0 && k != 5 { 0.67 } else { 0. };
        let mut shot = Shot {
            start_h: altitude,
            end_h: 0.,
            p,
            end: aim,
            kind: k as u8,
            time: 3,
            team,
            owner: id,
            ..Default::default()
        };
        match k as u8 {
            FLAMER => return self.torch(i, shot),
            CHAINSAW => return self.saw(i, shot),
            _ => {}
        }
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
                    .filter(|t| t.opponent(id, team, self.s.hill) && (t.p - aim).len() < 0.8)
                    .min_by(|a, b| (a.p - aim).len().total_cmp(&(b.p - aim).len()))
                    .map_or_else(|| surface(&self.walls, aim), |t| t.height);
                range = ray(&self.walls, p, dir, range, altitude, aimed_height);
                for t in &self.s.players {
                    let v = t.p - p;
                    let h = v.dot(dir);
                    if t.opponent(id, team, self.s.hill)
                        && h > 0.
                        && (v - dir * h).len() < 0.65 * t.role.figure().bulk
                    {
                        range = range.min(h);
                    }
                }
            }
            shot.end = (p + dir * range).bounded(self.s.half());
            shot.end_h = surface(&self.walls, shot.end);
            shot.time = match k {
                4 => (range * 1.4) as u32 + 2,
                5 => GRENADE,
                _ => RAID_TICKS,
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
                if !t.opponent(id, team, self.s.hill) {
                    continue;
                }
                let v = t.p - p;
                let h = v.dot(d);
                let side = (v - d * h).len();
                if h >= 0.
                    && h < range
                    && side < 0.67 * t.role.figure().bulk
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
                    amount = if self.s.coop.is_some() {
                        amount / 2
                    } else {
                        amount * 2 / 3
                    }
                }
                self.damage(j, id, team, amount, limb, d, k as u8);
            }
        }
    }
    fn ai(&mut self, i: usize) -> Input {
        let a = &self.s.players[i];
        let p = a.p;
        if a.aboard || a.chute || a.dead > 0 {
            return Input::default();
        }
        let phase = self.s.tick as f32 / 33. + a.id as f32 * 2.5;
        let mut aim = V(phase.sin() * 5., phase.cos() * 15.);
        let mut best = 100.;
        let mut help = false;
        let mut fire = false;
        let mut alive = 0;
        let mut nearest = f32::INFINITY;
        let mut quarry = p;
        for t in &self.s.players {
            if t.dead > 0 {
                continue;
            }
            alive += 1;
            if t.id == a.id || t.aboard || t.chute {
                continue;
            }
            if self.s.coop.is_some() && t.bulletproof() {
                continue;
            }
            let v = t.p - p;
            let d = v.len();
            let ally = !self.s.hill && t.team == a.team;
            if self.s.hill && d > 15. {
                if d < nearest {
                    nearest = d;
                    quarry = t.p;
                }
                continue;
            }
            if ally && (t.down == 0 || d > 9.) {
                continue;
            }
            // Walls only make a target worse, and testing them is most of the work.
            if d - if ally { 20. } else { 0. } >= best {
                continue;
            }
            let clear = ray(&self.walls, p, v.unit(), d, a.height, t.height) >= d;
            // Campaign enemies finish off the wounded, but whoever still stands comes first.
            let spared = self.s.coop.is_some() && !ally && t.down > 0;
            let cost = d + if clear { 0. } else { 14. } + if spared { 8. } else { 0. }
                - if ally { 20. } else { 0. };
            if cost < best {
                best = cost;
                aim = t.p;
                help = ally;
                fire = !ally && clear && d < 19. && phase.sin() > -0.62
            }
        }
        if self.s.hill && best >= 100. {
            if nearest.is_finite() && (self.s.tick >= 90 * HZ || alive < 10) {
                let r = self.s.zone() * 0.88;
                aim = V(quarry.0.clamp(-r.0, r.0), quarry.1.clamp(-r.1, r.1));
            } else {
                // Keep the patrol circle inside the zone even when the landing site is outside.
                let r = self.s.zone() * 0.78 - V(4., 4.);
                let center = V(a.landing.0.clamp(-r.0, r.0), a.landing.1.clamp(-r.1, r.1));
                aim = center + V(phase.sin(), phase.cos()) * 4.;
            }
        }
        let dest = aim - p;
        let mut mv = dest.unit();
        if help && dest.len() < 2. {
            mv = V(0., 0.)
        } else if fire && dest.len() < 10. {
            mv = mv.rot(if phase.sin() > 0. { 1.45 } else { -1.45 })
        }
        if !a.role.figure().gun {
            fire = false;
        }
        // Between players, some bots like it hot and some like it close.
        let duel = self.s.coop.is_none() && !help;
        let preferred = match a.id % 4 {
            1 if duel && dest.len() < 4.5 => CHAINSAW as usize,
            2 if duel && dest.len() < 7. => FLAMER as usize,
            _ if dest.len() < 6. => 3,
            _ => 2,
        };
        let slot = if a.load > 0 {
            a.slot
        } else {
            [preferred, 2, 3, 4, 5, 7, 8]
                .into_iter()
                .find(|&k| a.ammo[k] > 0 || a.reserve[k] > 0)
                .unwrap_or(2) as u8
        };
        if slot == CHAINSAW {
            // Get close instead of circling.
            fire &= dest.len() < SAW_REACH;
            if dest.len() < 9. && a.down == 0 {
                mv = dest.unit();
            }
        }
        let dry = a.ammo[slot as usize] == 0 && a.reserve[slot as usize] == 0;
        if !help && (dry || slot == CHAINSAW && dest.len() > 9.) {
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
        // Steer after choosing the destination, including ammo runs.
        if (step(self.s.half(), &self.walls, p, mv * 0.35, a.height) - p).len() < 0.2 {
            mv = mv.rot(if (phase * 0.6).sin() > 0. {
                1.57
            } else {
                -1.57
            });
        }
        if self.s.hill && self.s.outside(p * 1.12) {
            let inward = (V(0., 0.) - p).unit();
            mv = if (step(self.s.half(), &self.walls, p, inward * 0.4, a.height) - p).len() < 0.18 {
                inward.rot(1.4)
            } else {
                inward
            };
        } else if a.down > 0 {
            mv = mv * (-1.)
        }
        // Stepped walls can trap a bot even when it turns sideways. Back out
        // along an open axis for one second before trying the target again.
        let (tick, half) = (self.s.tick, self.s.half());
        let a = &mut self.s.players[i];
        let (origin, since) = a.progress;
        if fire
            || help
            || a.down > 0
            || a.hurt == tick
            || (p - origin).len() >= 2.
            || tick - since >= 6 * HZ
        {
            a.progress = (p, tick);
        } else if tick - since == 5 * HZ {
            mv = [V(1., 0.), V(-1., 0.), V(0., 1.), V(0., -1.)]
                .into_iter()
                .max_by_key(|&d| {
                    let end = (0..8).fold(p, |q, _| step(half, &self.walls, q, d * 0.3, a.height));
                    ((end - p).len() * 100.) as u32
                })
                .unwrap();
        } else if tick - since > 5 * HZ {
            mv = a.input.mv;
        }
        Input {
            sprint: false,
            thrust: false,
            special: false,
            mv,
            aim: aim + V(phase.sin(), (phase * 2.).cos()) * 1.23,
            fire,
            slot,
        }
    }
    fn update(&mut self, i: usize) {
        let s = &mut self.s;
        let (plane, dir) = s.flight();
        let half = s.half();
        let a = &mut s.players[i];
        let special = std::mem::take(&mut a.special_pending) || a.input.special;
        a.act = a.act.saturating_sub(1);
        let eligible = moves::eligible(a, s.coop.as_ref());
        if eligible && (!a.bot || s.tick % moves::BOT_PACE == a.id % moves::BOT_PACE) {
            moves::gain(a, 1);
        }
        if a.aboard {
            a.p = plane;
            let jump = if a.bot {
                (a.landing - plane).dot(dir) <= 0.
            } else {
                a.input.thrust
            };
            if !jump && s.tick < FLIGHT {
                return;
            }
            a.aboard = false;
            a.chute = true;
        }
        if a.chute {
            let drift = if a.bot { a.landing - a.p } else { a.input.mv };
            if drift.len() > 0.1 {
                a.dir = drift.unit();
                let next = (a.p + a.dir * (12. / HZ as f32)).bounded(half);
                if surface(&self.walls, next) <= a.height {
                    a.p = next;
                }
            }
            a.height -= 3. / HZ as f32;
            a.fire_pending = false;
            let floor = surface(&self.walls, a.p);
            if a.height <= floor {
                a.height = floor;
                a.chute = false;
                a.safe = HZ;
                // Find the nearest legal touchdown beside tall landmarks and roof edges.
                a.p = touchdown(half, &self.walls, a.p, ALTITUDE);
                a.height = surface(&self.walls, a.p);
                if a.bot {
                    a.landing = a.p;
                }
            }
            return;
        }
        if a.dead > 0 {
            if s.hill && a.dead == 1 {
                return;
            }
            a.dead -= 1;
            if a.dead == 0 {
                // Preserve exact quantities, including empty magazines and unspent reloads.
                // Like an arcade game, the campaign goes on where you fell.
                let (p, height) = if s.coop.is_some() {
                    (a.p, surface(&self.walls, a.p))
                } else {
                    (spawn(s.level, a.team, a.id + a.kills + s.tick % 23), 0.)
                };
                *a = Player {
                    p,
                    height,
                    hero: a.hero,
                    energy: a.energy,
                    charge: a.charge,
                    deaths: a.deaths,
                    kills: a.kills,
                    saves: a.saves,
                    fuel: a.fuel,
                    ammo: a.ammo,
                    reserve: a.reserve,
                    medkits: a.medkits,
                    slot: a.slot,
                    input: Input {
                        slot: a.slot,
                        ..Default::default()
                    },
                    power: FRESH,
                    ..soldier(s.level, a.id, a.team, a.bot, a.name.clone())
                };
            }
            return;
        }
        if a.hp < HURT && a.medkits > 0 {
            a.medkits -= 1;
            if a.down > 0 {
                get_up(a);
            }
            a.hp = 100;
        }
        if a.down > 0 {
            a.down -= 1;
            if a.down == 0 {
                let by = a.hit_by;
                self.kill(i, by);
                return;
            }
        }
        for t in [
            &mut a.safe,
            &mut a.speed,
            &mut a.rapid,
            &mut a.cooldown,
            &mut a.power,
            &mut a.slow,
        ] {
            *t = t.saturating_sub(1);
        }
        if !a.bot && s.tick.saturating_sub(a.last) > 15 {
            a.input = Input {
                slot: a.slot,
                aim: a.p + a.dir,
                ..Default::default()
            }
        }
        a.flying = a.input.thrust && a.down == 0 && a.fuel > 0;
        if a.flying {
            a.fuel -= 1;
        }
        if !a.haul.is_empty() && s.tick >= a.haul_until {
            a.haul.clear();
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
            land(half, &self.walls, a);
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
        let wants_run = grounded && cmd.sprint && a.down == 0 && !a.exhausted && a.stamina >= RUN;
        let pace = if a.down > 0 {
            1.35
        } else if a.speed > 0 {
            9.
        } else if a.bot {
            breed(a.role, a.id).2
        } else {
            6.2
        };
        let pace = if wants_run { pace * 1.55 } else { pace };
        let floats = a.role.figure().hover > 0.;
        let mut speed = if grounded || floats || a.down > 0 {
            pace
        } else {
            8.4
        };
        if a.slow > 0 {
            speed *= 0.5;
        }
        // Integrate a quadratic ease-out. Keep the launch direction even if aim changes.
        let mut movement = cmd.mv.unit() * (speed / HZ as f32);
        if a.recoil_ticks > 0 {
            let n = a.recoil_ticks;
            movement = movement * (1. - n as f32 / KICK_TICKS as f32)
                + a.recoil * ((2 * n - 1) as f32 / (KICK_TICKS * KICK_TICKS) as f32);
            a.recoil_ticks -= 1;
        }
        let pos = step(half, &self.walls, a.p, movement, a.height);
        a.moving = (a.p - pos).len() > 0.001;
        a.sprinting = wants_run && a.moving;
        if a.sprinting {
            a.stamina = a.stamina.saturating_sub(RUN);
            a.rest = HZ;
            if a.stamina < RUN {
                a.stamina = 0;
                a.exhausted = true;
            }
        } else if a.rest > 0 {
            a.rest -= 1;
        } else {
            a.stamina = (a.stamina + REST).min(STAMINA);
            if a.stamina >= STAMINA / 3 {
                a.exhausted = false;
            }
        }
        if grounded && a.down == 0 && a.moving {
            if self
                .wet
                .iter()
                .any(|&(_, center, h)| h == floor && (pos - center).len() < 0.68)
            {
                a.bloody_steps = 8;
                a.wet_until = s.tick + 12 * HZ;
            }
            if a.bloody_steps > 0 && s.tick < a.wet_until {
                let travel = pos - a.p;
                a.stride += travel.len();
                if a.stride >= 0.7 {
                    a.stride -= 0.7;
                    a.left_foot = !a.left_foot;
                    let dir = travel.unit();
                    let foot = pos + V(-dir.1, dir.0) * if a.left_foot { 0.13 } else { -0.13 };
                    if surface(&self.walls, foot) == floor {
                        Arc::make_mut(&mut self.stains).push(Stain {
                            print: a.bloody_steps,
                            tick: s.tick,
                            victim: a.id,
                            team: a.team,
                            p: foot,
                            dir,
                            height: floor,
                            weapon: 0,
                            point_blank: false,
                        });
                        a.bloody_steps -= 1;
                    }
                }
            } else {
                a.stride = 0.;
            }
        }
        a.p = pos;
        if (cmd.aim - pos).len() > 0.01 {
            a.dir = (cmd.aim - pos).unit();
        }
        if a.height == 0. && !(a.bot && s.coop.is_some()) {
            for d in &mut s.drops {
                if d.timer > 0 || (a.p - d.p).len() >= 1.25 || (d.owner != 0 && d.owner != a.id) {
                    continue;
                }
                let was_down = a.down > 0;
                match d.kind {
                    // Armor has no limit.
                    0 => a.armor = a.armor.saturating_add(100),
                    1 => a.medkits = a.medkits.saturating_add(1),
                    2 => a.speed += 10 * HZ,
                    3 => a.rapid += 10 * HZ,
                    4 if !a.bot => a.ammo[6] += 1,
                    STAR_KIND => {
                        a.power = INVINCIBLE;
                        // Gone at the end of this tick.
                        d.until = s.tick;
                    }
                    k @ (6..=9 | 11) => a.reserve[k - 4] += supply(k - 4),
                    BAG_KIND => {
                        a.haul = plunder(a, &d.bag);
                        a.haul_until = s.tick + 4 * HZ;
                        d.until = s.tick;
                    }
                    _ => continue,
                }
                d.timer = if d.kind == 4 { 45 * HZ } else { 18 * HZ };
                // Any supply gets a crawling player up.
                if was_down {
                    get_up(a);
                }
                if d.kind == 1 && (was_down || a.hp < HURT) {
                    a.medkits -= 1;
                    a.hp = 100;
                }
                if was_down {
                    return;
                }
            }
        }
        if a.down > 0 {
            start_reload(a);
            if cmd.fire {
                self.fire(i);
            }
            return;
        }
        start_reload(a);
        let team = a.team;
        // Standing by a downed teammate revives them. Shooting meanwhile is fine.
        let mut helping = false;
        if !s.hill && grounded {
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
                helping = true;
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
                    get_up(t);
                    let who = t.name.clone();
                    self.news(format!("{name}  +  {who}"));
                }
            }
        }
        if !helping {
            self.s.players[i].rescue = 0;
        }
        if eligible && self.s.players[i].charge == READY && self.s.players[i].act == 0 {
            if self.s.players[i].bot {
                if let Some(aim) = self.bot_move(i) {
                    self.cast(i, aim);
                }
            } else if special {
                self.cast(i, cmd.aim);
            }
        }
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
        // Whoever gets up again stays who they are.
        let players = &self.s.players;
        self.wishes
            .retain(|w| players.iter().any(|p| p.id == w.0 && p.down > 0));
        // Count the tick of the last death, including anyone still descending.
        if self.s.hill && self.s.players.iter().any(|p| !p.bot && p.dead == 0) {
            self.last_human_alive = Some(self.s.tick);
        }
        while self.wet.front().is_some_and(|w| w.0 <= self.s.tick) {
            self.wet.pop_front();
        }
        // Expire marks in batches so the shared list is not copied every tick.
        if self.s.tick % HZ == 0 {
            let tick = self.s.tick;
            let old = self.stains.partition_point(|b| tick - b.tick >= BLOOD);
            if old > 0 {
                Arc::make_mut(&mut self.stains).drain(..old);
                self.expired += old;
            }
        }
        let tick = self.s.tick;
        self.s.drops.retain(|d| d.until == 0 || d.until > tick);
        for d in &mut self.s.drops {
            d.timer = d.timer.saturating_sub(1)
        }
        let mut blasts = vec![];
        self.s.shots.retain_mut(|x| {
            // Casts republish their live pieces after movement.
            if signature(x.kind).is_some() {
                return false;
            }
            x.time -= 1;
            // Campaign attacks may stay in sight for a moment after they strike.
            if matches!(x.kind, LOB | STRIKE | BEAM) && x.time == x.after
                || x.time == 0 && matches!(x.kind, 4..=6)
            {
                blasts.push(*x)
            }
            x.time > 0
        });
        for shot in blasts {
            if matches!(shot.kind, LOB | STRIKE | BEAM) {
                self.strike(shot)
            } else {
                self.blast(shot)
            }
        }
        self.advance_issues();
        self.smoulder();
        let n = self.s.players.len();
        for j in 0..n {
            let i = (j + self.s.tick as usize) % n;
            if self.s.players[i].role.figure().scripted {
                continue;
            }
            if self.s.players[i].bot {
                self.s.players[i].input = self.ai(i);
            }
            self.update(i);
        }
        self.advance_moves();
        if self.s.coop.is_some() {
            self.direct();
            return;
        }
        self.s.left -= 1;
        if self.s.hill && self.s.tick % HZ == 0 {
            for i in 0..n {
                let p = &self.s.players[i];
                if p.dead == 0 && p.power == 0 && self.s.outside(p.p) {
                    let p = &mut self.s.players[i];
                    p.hp -= 10;
                    p.hurt = self.s.tick;
                    p.point_blank = false;
                    p.hit_weapon = 0;
                    if p.hp <= 0 {
                        self.kill(i, 0);
                    }
                }
            }
        }
        let elimination = self.s.hill && self.s.players.len() > 1 && self.s.alive() <= 1;
        let spectating = self.s.hill
            && self
                .last_human_alive
                .is_some_and(|t| self.s.tick - t >= 10 * HZ)
            && self.s.humans() > 0;
        if self.s.left == 0 || elimination || spectating {
            self.s.shots.clear();
            self.casts.clear();
            self.s.pause = if self.s.hill {
                HILL_INTERMISSION
            } else {
                INTERMISSION
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patrol_keeps_moving_after_the_zone_shrinks() {
        let mut g = Game::new(1);
        g.join("hill:A").unwrap();
        g.s.tick = 9 * MINUTE;
        g.walls.clear();
        let corner = g.s.zone() * 0.78;
        let i = g.s.players.iter().position(|p| p.bot).unwrap();
        let a = &mut g.s.players[i];
        a.aboard = false;
        a.height = 0.;
        a.landing = corner * 2.;
        a.p = corner;
        for _ in 0..2 * HZ {
            g.tick();
            if (g.s.players[i].p - corner).len() >= 1. {
                return;
            }
        }
        panic!("patrol collapsed to a single point");
    }

    #[test]
    fn empty_bot_steers_around_cover_for_ammo() {
        let mut g = Game::new(1);
        g.walls = vec![Cover(V(0., 0.), V(1., 1.), 2)];
        g.s.players[0].p = V(-1.5, 0.);
        g.s.players[1].p = V(20., 0.);
        g.s.players[0].ammo = [0; 9];
        g.s.players[0].ammo[8] = 1;
        g.s.players[0].reserve = [0; 9];
        g.s.drops = vec![DropSite {
            p: V(4., 0.),
            kind: 6,
            ..Default::default()
        }];
        assert!(g.ai(0).mv.1.abs() > 0.9);
    }

    #[test]
    fn bot_can_leave_a_corner_in_the_coors_stands() {
        let mut g = Game::with_level(1, Level::Coors);
        g.join("hill:A").unwrap();
        g.s.tick = 14345;
        let start = V(34.8939, 11.812708);
        for a in &mut g.s.players {
            a.aboard = false;
            a.height = 0.;
            a.p = if a.bot { start } else { V(29.857155, 4.29085) };
        }
        let i = g.s.players.iter().position(|p| p.bot).unwrap();
        for _ in 0..20 * HZ {
            g.tick();
            if (g.s.players[i].p - start).len() >= 1. {
                return;
            }
        }
        panic!("bot kept walking into the seats");
    }

    fn trio() -> Game {
        let mut g = Game::new(0);
        for x in ["Ace", "Bee", "Cat"] {
            g.join(x).unwrap();
        }
        for (i, p) in g.s.players.iter_mut().enumerate() {
            p.p = V(i as f32 * 1.05, 0.);
            p.safe = 0;
            p.armor = 0;
        }
        g
    }
    #[test]
    fn capacity_and_refill() {
        for b in [0, 6, 25] {
            let mut g = Game::new(b);
            for i in 0..50 {
                let id = g.join("Player").unwrap();
                assert_eq!(g.s.players.iter().find(|p| p.id == id).unwrap().team, i % 2);
                assert!(g.s.players.len() <= 50);
            }
            assert!(g.join("Overflow").is_none());
            assert_eq!(g.s.humans(), 50);
            let id = g.s.players.iter().find(|p| p.team == 1).unwrap().id;
            g.leave(id);
            let new = g.join("Replacement").unwrap();
            assert_eq!(g.s.players.iter().find(|p| p.id == new).unwrap().team, 1);
        }
    }
    #[test]
    fn five_kills_in_a_row_earn_a_star() {
        for hill in [false, true] {
            let mut g = trio();
            g.s.hill = hill;
            g.s.drops.clear();
            for n in 1..=4 {
                g.kill(1, 1);
                assert_eq!(g.s.players[0].streak, n);
                assert_eq!(g.s.drops.len(), usize::from(hill), "only loot");
                g.s.drops.clear();
                g.s.players[1].dead = 0;
            }
            g.kill(1, 1);
            g.s.drops.retain(|d| d.kind != BAG_KIND);
            assert_eq!(g.s.drops.len(), 1);
            let star = g.s.drops[0].p;
            assert!(g.s.drops[0].kind == STAR_KIND && g.s.drops[0].owner == 1);
            assert_eq!(surface(&g.walls, star), 0.);

            // Nobody else can take it.
            g.s.players[0].p = star + V(5., 0.);
            g.s.players[2].p = star;
            g.tick();
            assert_eq!((g.s.players[2].power, g.s.drops.len()), (0, 1));
            g.s.players[2].p = star + V(9., 0.);
            g.s.players[0].p = star;
            g.tick();
            assert_eq!(g.s.players[0].power, INVINCIBLE);
            g.tick();
            assert!(g.s.drops.is_empty());

            let hp = g.s.players[0].hp;
            g.damage(0, 2, 1, 500, false, V(1., 0.), 4);
            assert_eq!(g.s.players[0].hp, hp, "invincible");
            g.s.players[0].power = 0;
            g.damage(0, 2, 1, 500, false, V(1., 0.), 4);
            assert!(g.s.players[0].dead > 0);
            assert_eq!(g.s.players[0].streak, 0);
        }
    }
    #[test]
    fn the_fallen_leave_loot_in_king_of_the_hill() {
        let mut g = trio();
        g.s.drops.clear();
        g.kill(1, 1);
        assert!(g.s.drops.is_empty(), "teams respawn with their gear");

        g.s.hill = true;
        g.s.players[1].dead = 0;
        let v = &mut g.s.players[2];
        v.armor = 40;
        v.ammo = [0, 0, 12, 0, 1, 0, 2, 0, 0];
        v.reserve = [0, 0, 3, 1, 0, 0, 0, 0, 0];
        // Even someone who fell on a roof leaves loot within reach.
        let roof = g.walls.iter().find(|c| c.2 == 8).unwrap().0;
        v.p = roof;
        g.kill(2, 0);
        assert_eq!(g.s.drops.len(), 1);
        let at = g.s.drops[0].p;
        assert!(surface(&g.walls, at) == 0. && (at - roof).len() < 4.);

        let a = &mut g.s.players[0];
        (a.p, a.down, a.hp) = (at, BLEED, 35);
        let (ammo, reserve) = (a.ammo, a.reserve);
        g.tick();
        let a = &g.s.players[0];
        assert_eq!((a.armor, a.down), (40, 0), "loot gets you up too");
        assert_eq!(a.ammo[6], ammo[6] + 2);
        for (k, n) in [(2, 4), (3, 1), (4, 1), (5, 0)] {
            assert_eq!(a.reserve[k], reserve[k] + n, "slot {k}");
        }
        assert_eq!(
            a.haul,
            "40 armor · 4 MG ammo · 1 Shotgun shells · 1 Rockets · 2 Air raid"
        );
        g.tick();
        assert!(g.s.drops.is_empty(), "one bag, one looter");
        for _ in 0..4 * HZ {
            g.tick();
        }
        assert!(g.s.players[0].haul.is_empty());
    }
    #[test]
    fn stars_expire_and_never_go_to_bots() {
        let mut g = trio();
        g.s.drops.clear();
        g.s.players[0].streak = STREAK - 1;
        g.kill(1, 1);
        assert_eq!(g.s.drops.len(), 1);
        for _ in 0..STAR {
            g.s.players[0].p = V(300., 300.);
            g.tick();
        }
        assert!(g.s.drops.is_empty());
        g.s.players[1].dead = 0;
        g.s.players[0].bot = true;
        g.s.players[0].streak = STREAK - 1;
        g.kill(1, 1);
        assert_eq!(g.s.players[0].streak, STREAK);
        assert!(g.s.drops.is_empty());

        // A rocket that lands after its owner died starts nothing.
        g.s.players[0].dead = 30;
        g.s.players[0].streak = 0;
        g.s.players[1].dead = 0;
        g.kill(1, 1);
        assert_eq!(g.s.players[0].streak, 0);
    }
    #[test]
    fn wounded_fire_while_crawling_and_reload() {
        let mut g = trio();
        g.walls.clear();
        g.s.players[0].down = BLEED;
        g.s.players[0].ammo[2] = 1;
        g.input(
            1,
            Input {
                slot: 2,
                fire: true,
                mv: V(0., 1.),
                aim: V(2., 0.),
                ..Default::default()
            },
        );
        g.tick();
        assert!(g.s.players[1].hp < 100);
        assert!(g.s.players[0].p.1 > 0.);
        assert_eq!(g.s.players[0].down, BLEED - 1);
        assert_eq!(g.s.players[0].load, RELOAD[2]);
        assert!(g.s.shots[0].start_h < 0.);
    }
    #[test]
    fn supplies_get_a_downed_player_up() {
        // Kind, then the expected health and armor.
        for (kind, up) in [
            (0, (60, 100)),
            (1, (100, 0)),
            (4, (60, 0)),
            (6, (60, 0)),
            (9, (60, 0)),
            (2, (60, 0)),
            (3, (60, 0)),
        ] {
            let mut g = trio();
            g.s.players.truncate(1);
            g.s.players[0].armor = 0;
            g.damage(0, 2, 1, 85, true, V(1., 0.), 2);
            assert_eq!(g.s.players[0].down, BLEED);
            g.s.drops.truncate(1);
            g.s.drops[0].kind = kind;
            g.s.drops[0].timer = 0;
            g.s.drops[0].p = g.s.players[0].p;
            g.tick();
            let a = &g.s.players[0];
            assert_eq!((a.down, (a.hp, a.armor)), (0, up), "kind {kind}");
            assert!(a.safe > 0 && g.s.drops[0].timer > 0);
        }
    }
    #[test]
    fn medkits_stack_and_work_below_half_health() {
        let mut g = trio();
        g.s.players.truncate(1);
        g.s.drops.truncate(1);
        g.s.drops[0].kind = 1;
        g.s.drops[0].p = g.s.players[0].p;
        // Health before, then health and medkits after walking over one.
        for (hp, after) in [
            (100, (100, 1)),
            (50, (50, 2)),
            (49, (100, 1)),
            (20, (100, 0)),
        ] {
            g.s.players[0].hp = hp;
            g.s.drops[0].timer = if hp < 50 { 9 } else { 0 };
            g.tick();
            let a = &g.s.players[0];
            assert_eq!((a.hp, a.medkits), after, "from {hp}");
            assert!(g.s.drops[0].timer > 0, "never left behind");
        }
        // With none to spare, touching one while hurt heals at once.
        g.s.players[0].hp = 30;
        g.s.drops[0].timer = 0;
        g.tick();
        assert_eq!((g.s.players[0].hp, g.s.players[0].medkits), (100, 0));
    }
    #[test]
    fn spare_medkits_get_you_up_and_pass_to_the_looter() {
        let mut g = trio();
        g.s.drops.clear();
        g.s.players[0].medkits = 2;
        g.damage(0, 2, 1, 85, true, V(1., 0.), 2);
        assert!(g.s.players[0].down > 0);
        g.tick();
        let a = &g.s.players[0];
        assert_eq!((a.down, a.hp, a.medkits), (0, 100, 1));
        // A blow that kills outright leaves no time to use one.
        g.s.hill = true;
        g.s.players[0].safe = 0;
        g.damage(0, 2, 1, 500, false, V(1., 0.), 4);
        assert!(g.s.players[0].dead > 0);
        g.s.players[1].p = g.s.drops[0].p;
        g.tick();
        assert_eq!(g.s.players[1].medkits, 1);
        assert!(g.s.players[1].haul.contains("1 Medkit"));
    }
    #[test]
    fn a_kill_gets_a_downed_player_up() {
        let mut g = trio();
        g.damage(0, 2, 1, 85, true, V(1., 0.), 2);
        g.kill(1, 1);
        let a = &g.s.players[0];
        assert_eq!((a.down, a.hp, a.streak), (0, 60, 1));
        // The dead stay dead when a late shot of theirs lands.
        let mut g = trio();
        g.kill(0, 2);
        g.kill(1, 1);
        assert!(g.s.players[0].dead > 0);
        assert_eq!(g.s.players[0].hp, 0);
    }
    #[test]
    fn low_limb_crawl_and_revive() {
        let mut g = trio();
        g.damage(0, 2, 1, 85, true, V(1., 0.), 2);
        assert_eq!(g.s.players[0].down, BLEED);
        g.input(
            1,
            Input {
                slot: 2,
                mv: V(1., 0.),
                fire: true,
                ..Default::default()
            },
        );
        g.tick();
        assert!(g.s.players[0].p.0 < 0.06 && g.s.players[0].p.0 > 0.);
        assert!(!g.s.shots.is_empty());
        for _ in 0..60 {
            g.input(3, Input::default());
            g.tick();
        }
        assert_eq!(g.s.players[0].down, 0);
        assert_eq!(g.s.players[0].hp, 60);
        assert_eq!(g.s.scores[0].points(), 25);
        assert_eq!(g.s.players[2].saves, 1);
    }
    #[test]
    fn respawn_keeps_inventory_until_round_reset() {
        let mut g = trio();
        let a = &mut g.s.players[0];
        a.ammo = [0, 0, 17, 0, 0, 1, 3, 0, 0];
        a.reserve = [0, 0, 0, 4, 0, 2, 0, 0, 0];
        a.slot = 3;
        start_reload(a);
        assert!(a.load > 0);
        let before = a.clone();
        g.kill(0, 2);
        for _ in 0..RESPAWN {
            g.tick();
        }
        let a = &g.s.players[0];
        assert_eq!(a.dead, 0);
        assert_eq!(a.ammo, before.ammo);
        assert_eq!(a.reserve, before.reserve);
        assert_eq!(a.slot, 3);
        for _ in 0..=RELOAD[3] {
            g.tick();
        }
        assert_eq!(g.s.players[0].ammo[3], MAGS[3]);
        assert_eq!(g.s.players[0].reserve[3], 3);
        g.reset();
        let a = &g.s.players[0];
        assert_eq!(a.ammo, MAGS);
        assert_eq!(a.reserve, [0, 0, 1, 1, 1, 1, 0, 0, 0]);
    }
    #[test]
    fn five_seconds_of_invincibility_after_a_respawn() {
        let mut g = trio();
        g.kill(0, 2);
        for _ in 0..RESPAWN {
            g.tick();
        }
        // Shooting back does not end it. A camper with every weapon gets nothing.
        for tick in 0..5 * HZ {
            let a = &mut g.s.players[0];
            assert_eq!((a.dead, a.hp), (0, 100), "tick {tick}");
            assert!(a.power > 0);
            a.input.fire = true;
            a.last = g.s.tick;
            for weapon in [2, 4, 6, FLAME, SAW] {
                g.damage(0, 2, 1, 999, false, V(1., 0.), weapon);
            }
            g.tick();
        }
        assert!(g.s.players[0].ammo[2] < MAGS[2], "it did shoot");
        assert_eq!(g.s.players[0].power, 0);
        g.s.players[0].safe = 0;
        g.damage(0, 2, 1, 999, false, V(1., 0.), 4);
        assert!(g.s.players[0].dead > 0, "then it is over");
    }
    fn boom(g: &mut Game, kind: u8, end: V) {
        g.blast(Shot {
            kind,
            p: end + V(6., 0.),
            end,
            owner: 1,
            ..Default::default()
        });
    }
    /// Where the first piece of this kind stands.
    fn find(g: &Game, kind: u8) -> V {
        let (plan, unit) = g.s.plan();
        plan.iter().find(|c| c.2 == kind).unwrap().0 * unit
    }
    #[test]
    fn explosives_destroy_a_car_until_the_next_round() {
        for weapon in [4, 5, 6] {
            let mut g = Game::with_level(0, Level::Colfax);
            let car = find(&g, 7);
            let all = g.walls.len();
            assert!(surface(&g.walls, car) > 0.);
            boom(&mut g, weapon, car);
            assert_eq!(surface(&g.walls, car), 0., "weapon {weapon}");
            assert!(g.walls.len() < all);
            // Browsers reach the same conclusion from what they are sent.
            let sent = serde_json::to_string(&g.s).unwrap();
            let theirs: State = serde_json::from_str(&sent).unwrap();
            assert_eq!(theirs.wrecks, g.s.wrecks);
            assert_eq!(theirs.walls().len(), g.walls.len());
            // Its own explosion shows, and rubble cannot blow up twice.
            let shots = g.s.shots.len();
            assert!(shots >= 2);
            boom(&mut g, 5, car);
            assert_eq!(
                g.s.wrecks
                    .iter()
                    .filter(|w| w.at == g.s.wrecks[0].at)
                    .count(),
                1
            );
            g.reset();
            assert_eq!(g.walls.len(), all);
            assert!(g.s.wrecks.is_empty());
        }
    }
    #[test]
    fn bigger_things_take_more_and_landmarks_stand() {
        let mut g = Game::with_level(0, Level::Colfax);
        // The taco truck.
        let truck = V(0., 16.4) * SCALE;
        boom(&mut g, 4, truck);
        assert!(surface(&g.walls, truck) > 0., "one rocket only damages it");
        boom(&mut g, 4, truck);
        assert_eq!(surface(&g.walls, truck), 0.);
        let theater = V(0., -21.) * SCALE;
        for _ in 0..20 {
            boom(&mut g, 6, theater);
        }
        assert!(surface(&g.walls, theater) > 0.);
    }
    #[test]
    fn a_rocket_reaches_the_car_it_hits_and_whoever_stood_on_it_falls() {
        let mut g = trio();
        g.s.level = Level::Colfax;
        g.reset();
        let car = find(&g, 7);
        let roof = surface(&g.walls, car);
        for (p, at, h) in [(0, car + V(9., 0.), 0.), (2, car, roof)] {
            let a = &mut g.s.players[p];
            (a.p, a.height, a.safe) = (at, h, 0);
        }
        g.s.players[1].p = V(20., 20.);
        g.input(
            1,
            Input {
                slot: 4,
                aim: car,
                fire: true,
                ..Default::default()
            },
        );
        for _ in 0..HZ {
            g.tick();
        }
        assert_eq!(surface(&g.walls, car), 0.);
        assert_eq!(g.s.players[2].hp, 100, "friendly fire is off");
        for _ in 0..HZ {
            g.tick();
        }
        assert_eq!(g.s.players[2].height, 0.);
    }
    #[test]
    fn deaths_survive_respawn_but_reset_each_round() {
        let mut g = trio();
        g.kill(0, 2);
        for _ in 0..RESPAWN {
            g.tick();
        }
        assert_eq!(g.s.players[0].deaths, 1);
        g.reset();
        assert_eq!(g.s.players[0].deaths, 0);
    }
    #[test]
    fn killer_is_sent_only_for_a_death() {
        let mut g = trio();
        let old = serde_json::to_value(&g.s.players[0]).unwrap();
        assert!(old.get("killer_id").is_none());
        assert_eq!(
            serde_json::from_value::<Player>(old).unwrap().killer_id,
            None
        );
        g.damage(0, 2, 1, 150, false, V(1., 0.), 2);
        let dead = serde_json::to_value(&g.s.players[0]).unwrap();
        assert_eq!(dead["killer_id"], 2);
        g.reset();
        assert_eq!(g.s.players[0].killer_id, None);
    }

    #[test]
    fn bleed_and_respawn() {
        let mut g = trio();
        // No teammate close enough to help.
        g.s.players[2].p = V(-20., -18.);
        g.damage(0, 2, 1, 150, true, V(1., 0.), 2);
        for _ in 0..BLEED - 1 {
            g.tick()
        }
        assert_eq!(g.s.players[0].down, 1);
        assert_eq!(g.s.players[0].killer_id, None);
        g.tick();
        assert_eq!(g.s.players[0].killer_id, Some(2));
        assert_eq!(g.s.scores[1].kills, 1);
        assert_eq!(g.s.players[1].kills, 1);
        for _ in 0..120 {
            g.tick()
        }
        assert_eq!(g.s.players[0].hp, 100);
        assert_eq!(g.s.players[0].killer_id, None);
    }
    #[test]
    fn all_five_weapons_spare_allies() {
        for k in 2..7 {
            let mut g = trio();
            g.s.players[2].p = V(0.6, 0.);
            let a = &mut g.s.players[0];
            a.slot = k;
            a.ammo[6] = 1;
            a.input.aim = V(1.05, 0.);
            g.fire(0);
            for _ in 0..if k == 6 { 72 } else { 48 } {
                g.tick()
            }
            assert_eq!(g.s.players[2].hp, 100);
            assert_eq!(g.s.players[0].hp, 100);
            assert!(g.s.players[1].hp < 100, "weapon {k}");
        }
    }
    #[test]
    fn bots_spread_out_before_zone_closes() {
        for level in Level::ALL {
            let mut g = Game::with_level(6, level);
            g.join("hill:Test").unwrap();
            // Keep the round running even if the idle human would die early.
            g.s.players[0].power = 2 * MINUTE;
            for _ in 0..FLIGHT + 7 * HZ {
                g.tick();
            }
            assert!(
                g.s.players
                    .iter()
                    .all(|p| !p.aboard && !p.chute && p.team == 0)
            );
            let mut positions = std::collections::HashSet::new();
            for a in &g.s.players {
                positions.insert(((a.p.0 / 10.) as i32, (a.p.1 / 10.) as i32));
            }
            assert!(positions.len() >= 8, "{level:?}");
            for _ in 0..MINUTE {
                g.tick();
            }
            assert!(g.s.tick >= MINUTE && g.s.alive() > 1, "{level:?}");
        }
    }
    #[test]
    fn solo_drop_and_combat() {
        for (index, level) in Level::ALL.iter().enumerate() {
            let mut g = Game::new(0);
            for i in 0..50 {
                g.join(&format!("hill:{index}:Ace{i}")).unwrap();
            }
            assert_eq!(g.s.level, *level);
            assert_eq!(g.s.alive(), 50);
            assert!(g.s.players.iter().all(|a| a.aboard));
            let r = g.s.zone();
            let mut regular = g.s.clone();
            regular.hill = false;
            let q = regular.zone();
            // Five times the ground, unless the small arena is a long street already.
            let long = level.reach(false).0 / 34.;
            assert!((r.0 * r.1 / (q.0 * q.1) - 5. / long).abs() < 0.001);
            for i in 0..50 {
                g.input(
                    i + 1,
                    Input {
                        slot: 2,
                        thrust: true,
                        mv: V(1., 0.).rot(i as f32),
                        ..Default::default()
                    },
                );
                for _ in 0..5 {
                    g.tick();
                }
            }
            for _ in 0..230 {
                g.tick();
            }
            for p in &g.s.players {
                assert!(
                    !p.aboard && !p.chute && p.height <= ALTITUDE && !g.s.outside(p.p),
                    "{level:?} {:?}",
                    p.p
                );
            }
        }
        let mut g = trio();
        g.s.hill = true;
        g.damage(2, 1, 0, 120, false, V(1., 0.), 2);
        assert_eq!(g.s.players[2].deaths, 1);
        assert_eq!(g.s.players[0].kills, 1);
        assert_eq!(g.s.scores[0].kills, 0);
        g.tick();
        assert_eq!(g.s.pause, 0);
    }
    #[test]
    fn late_arrivals_keep_hill_results() {
        let mut g = Game::new(3);
        g.join("hill:Ace").unwrap();
        g.s.tick = FLIGHT;
        for p in &mut g.s.players {
            p.aboard = false;
            p.dead = u32::from(!p.bot);
        }
        let champion = g.s.players.iter().find(|p| p.bot).unwrap().id;
        for p in &mut g.s.players {
            p.dead = u32::from(p.id != champion);
        }
        g.s.pause = INTERMISSION;
        let before = g.s.players.len();
        let id = g.join("Late").unwrap();
        assert_eq!(g.s.victor().unwrap().id, champion);
        assert_eq!(g.s.players.len(), before + 1);
        assert!(g.s.players.iter().any(|p| p.id == id && p.dead > 0));
    }
    #[test]
    fn blood_expires_after_ninety_seconds() {
        let mut g = trio();
        g.kill(1, 1);
        g.s.tick += 40 * HZ;
        g.kill(2, 1);
        assert_eq!(g.stains.len(), 2);
        g.s.tick = BLOOD - 1;
        g.tick();
        assert_eq!((g.stains.len(), g.expired), (1, 1));
        assert!(g.stains[0].tick >= 40 * HZ);
        g.reset();
        assert_eq!((g.stains.len(), g.expired), (0, 0));
    }
    #[test]
    fn damage_reports_when_and_how_it_landed() {
        let mut g = trio();
        g.s.tick = 77;
        g.damage(1, 1, 0, 5, false, V(1., 0.), 3);
        assert_eq!((g.s.players[1].hurt, g.s.players[1].hit_weapon), (77, 3));
        g.damage(2, 1, 0, 5, false, V(1., 0.), 3);
        assert_eq!(g.s.players[2].hurt, 0, "teammates take no damage");
    }
    #[test]
    fn hill_spectators_get_ten_seconds_then_the_ranked_result() {
        let mut g = Game::new(2);
        g.join("hill:A").unwrap();
        g.walls.clear();
        for p in &mut g.s.players {
            p.power = MINUTE;
        }
        for _ in 0..FLIGHT + HZ {
            g.tick();
        }
        assert!(g.s.players[0].chute);
        assert_eq!(g.s.pause, 0);
        for _ in 0..17 * HZ {
            g.tick();
        }
        assert!(!g.s.players[0].chute);
        assert_eq!(g.s.pause, 0);
        g.s.players[1].kills = 3;
        g.s.players[0].down = 1;
        g.s.players[0].hit_by = g.s.players[1].id;
        g.tick();
        assert!(g.s.players[0].dead > 0);
        for _ in 0..10 * HZ - 1 {
            g.tick();
        }
        assert_eq!(g.s.pause, 0);
        g.tick();
        assert_eq!(g.s.pause, INTERMISSION);
        assert_eq!(g.s.victor().unwrap().id, g.s.players[1].id);
        for _ in 0..INTERMISSION {
            g.tick();
        }
        assert_eq!(g.s.tick, 0);
        assert!(g.s.players[0].killer_id.is_none());
    }

    #[test]
    fn hill_replacement_keeps_playing() {
        let mut g = Game::new(2);
        g.join("hill:A").unwrap();
        g.s.tick = FLIGHT;
        g.walls.clear();
        for p in &mut g.s.players {
            p.aboard = false;
            p.height = 0.;
            p.power = MINUTE;
        }
        g.tick();
        g.kill(0, 0);
        for _ in 0..5 * HZ {
            g.tick();
        }
        assert_eq!(g.s.pause, 0);
        g.join("B").unwrap();
        for _ in 0..11 * HZ {
            g.tick();
        }
        assert_eq!(g.s.pause, 0);
    }

    #[test]
    fn bots_alone_do_not_start_a_spectator_countdown() {
        let mut g = Game::new(2);
        g.s.players.clear();
        g.s.hill = true;
        g.reset();
        for _ in 0..11 * HZ {
            g.tick();
        }
        assert_eq!(g.s.pause, 0);
    }

    #[test]
    fn hill_hunters_wait_for_ninety_seconds_or_nine_survivors() {
        let mut g = Game::new(5);
        g.s.players.clear();
        g.s.hill = true;
        g.reset();
        assert_eq!(g.s.alive(), 10);
        g.walls.clear();
        for p in &mut g.s.players {
            p.aboard = false;
            p.p = V(0., 30.);
            p.height = 0.;
        }
        g.s.players[0].p = V(0., 0.);
        g.s.players[0].landing = V(-25., 0.);
        g.s.players[1].p = V(20., 0.);
        g.s.players[2].p = V(-3., 0.);
        g.s.players[2].aboard = true;
        g.s.players[3].p = V(-5., 0.);
        g.s.players[3].chute = true;
        g.s.tick = 90 * HZ - 1;
        assert!(g.ai(0).mv.0 < -0.9);
        g.s.tick += 1;
        assert!(g.ai(0).mv.0 > 0.99);
        g.s.tick -= 1;
        g.s.players[4].p = V(-2., 0.);
        g.s.players[4].dead = 1;
        assert!(g.ai(0).mv.0 > 0.99);
        g.s.players[5].p = V(-12., 0.);
        assert!(g.ai(0).mv.0 < -0.99);
        g.s.tick = 9 * MINUTE;
        g.s.players[0].p = g.s.zone() * 0.95;
        assert!(g.ai(0).mv.dot(g.s.players[0].p) < 0.);
    }

    #[test]
    fn hill_clock_and_zone() {
        assert_eq!(HILL_INTERMISSION, INTERMISSION);
        let mut g = Game::new(0);
        g.join("hill:5:Ace").unwrap();
        g.join("0:Bee").unwrap();
        assert!(g.s.hill);
        assert_eq!(g.s.left, HILL_ROUND);
        let area = |r: V| r.0 * r.1;
        let full = area(g.s.zone());
        for p in &mut g.s.players {
            p.aboard = false;
            p.p = V(0., 0.);
        }
        for minute in 1..=10 {
            for _ in 0..MINUTE {
                g.tick();
            }
            assert!((area(g.s.zone()) / full - (1. - 0.1 * minute.min(9) as f32)).abs() < 0.001);
        }
        assert_eq!(g.s.left, 0);
        assert_eq!(g.s.pause, HILL_INTERMISSION);
    }
    #[test]
    fn hill_elimination_and_zone_damage() {
        let mut g = trio();
        g.s.hill = true;
        g.s.tick = MINUTE * 7 - 1;
        g.s.players[2].p = V(X * HILL_SCALE - 1., 0.);
        g.s.players[2].hp = 10;
        g.tick();
        assert_eq!(g.s.players[2].deaths, 1);
        assert_eq!(
            serde_json::to_value(&g.s.players[2]).unwrap()["killer_id"],
            0
        );
        assert_eq!(g.s.scores[1].kills, 0);
        for _ in 0..RESPAWN + 2 {
            g.tick();
        }
        assert!(g.s.players[2].dead > 0);
        g.kill(1, 1);
        g.tick();
        assert_eq!(g.s.victor().unwrap().id, 1);
        assert_eq!(g.s.pause, HILL_INTERMISSION);
    }
    #[test]
    fn five_minutes_and_tiebreak() {
        let mut g = trio();
        assert_eq!(g.s.winner(), None);
        g.s.scores[1].saves = 5;
        assert_eq!(g.s.winner(), Some(1));
        g.s.scores[0].kills = 1;
        assert_eq!(g.s.winner(), Some(0));
        for _ in 0..9000 {
            g.tick()
        }
        assert_eq!(g.s.left, 0);
        assert_eq!(g.s.pause, 30 * HZ);
        let track = g.s.track;
        for _ in 0..INTERMISSION {
            g.tick()
        }
        assert_ne!(track, g.s.track);
        assert_eq!(g.s.left, ROUND);
        assert_eq!(g.s.winner(), None);
    }
    #[test]
    fn casa_bonita_has_a_song_of_its_own() {
        let mut g = Game::with_level(0, Level::CasaBonita);
        g.reset();
        assert_eq!(TRACKS[g.s.track], "Sopapilla Stomp");
        for level in Level::ALL {
            let theirs = level == Level::CasaBonita;
            for _ in 0..20 {
                g.s.level = level;
                g.reset();
                assert_eq!(g.s.track >= ROTATION, theirs, "{level:?}");
            }
        }
    }
    #[test]
    fn a_hit_from_behind_hurts_half_as_much_again() {
        let taken = |facing: V, by: V, weapon| {
            let mut g = trio();
            g.s.tick = 9;
            (g.s.players[0].dir, g.s.players[0].armor) = (facing, 100);
            g.damage(0, 2, 1, 21, false, by, weapon);
            let p = &g.s.players[0];
            (100 - p.armor, p.back)
        };
        let east = V(1., 0.);
        assert_eq!(taken(V(-1., 0.), east, 2), (21, 0), "face to face");
        assert_eq!(taken(V(0., 1.), east, 2), (21, 0), "from the side");
        assert_eq!(taken(east, east, 2), (32, 9));
        assert_eq!(taken(east, V(0., 0.), FLAME), (21, 0), "fire has no side");
    }
    #[test]
    fn every_boss_takes_double_from_one_weapon_only() {
        let hits = [
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 5),
            (FLAMER, FLAME),
            (CHAINSAW, SAW),
        ];
        for level in CAMPAIGN.into_iter().chain([Level::Capitol]) {
            for (slot, hit) in hits {
                let mut g = trio();
                g.s.tick = 9;
                let p = &mut g.s.players[0];
                (p.role, p.hp, p.armor, p.dir) = (Role::Boss(level), 1000, 0, V(-1., 0.));
                g.damage(0, 2, 1, 20, false, V(1., 0.), hit);
                let weak = stage(level).weakness.0 == slot;
                let p = &g.s.players[0];
                let want = if weak { (960, 9) } else { (980, 0) };
                assert_eq!((p.hp, p.weak), want, "{level:?} {slot}");
            }
        }
    }
    #[test]
    fn armor_cover_and_supplies() {
        let mut g = trio();
        g.s.players[0].dir = V(-1., 0.);
        g.s.players[0].armor = 100;
        g.damage(0, 2, 1, 30, false, V(1., 0.), 2);
        assert_eq!((g.s.players[0].hp, g.s.players[0].armor), (100, 70));
        assert!(wall(&g.walls, V(0., 0.), V(0., -1.), 30.) < 20.);
        g.s.players[0].p = g.s.drops.iter().find(|d| d.kind == 4).unwrap().p;
        g.tick();
        assert_eq!(g.s.players[0].ammo[6], 1);
    }
    #[test]
    fn armor_is_used_up_before_any_health() {
        for weapon in [2, 3, 4, 7, FLAME] {
            let mut g = trio();
            g.s.players[0].dir = V(-1., 0.);
            (g.s.players[0].hp, g.s.players[0].armor) = (20, 50);
            g.damage(0, 2, 1, 50, true, V(1., 0.), weapon);
            let a = &g.s.players[0];
            assert_eq!((a.hp, a.armor, a.down, a.dead), (20, 0, 0, 0), "{weapon}");
            // What the last of the armor cannot take goes through.
            (g.s.players[0].hp, g.s.players[0].armor) = (100, 10);
            g.damage(0, 2, 1, 30, false, V(1., 0.), weapon);
            assert_eq!((g.s.players[0].hp, g.s.players[0].armor), (80, 0));
        }
    }
    #[test]
    fn denver_spawns_supplies_and_rotation() {
        let mut g = Game::with_level(6, Level::Denver);
        g.join("Rider").unwrap();
        assert_eq!(g.s.level, Level::Denver);
        for p in
            g.s.players
                .iter()
                .map(|a| a.p)
                .chain(g.s.drops.iter().map(|d| d.p))
        {
            for &Cover(q, r, _) in &g.walls {
                assert!(
                    (q.0 - p.0).abs() > r.0 + 0.44 || (q.1 - p.1).abs() > r.1 + 0.44,
                    "blocked {p:?}"
                );
            }
        }
        for _ in 0..1200 {
            g.tick();
        }
        assert!(g.s.scores.iter().any(|s| s.kills > 0));
        for expected in Level::ALL
            .into_iter()
            .cycle()
            .skip(1)
            .take(Level::ALL.len())
        {
            g.s.pause = 1;
            g.tick();
            assert_eq!(g.s.level, expected);
            assert_eq!(g.walls.len(), expected.cover().len());
            assert_eq!(g.s.left, ROUND);
        }
    }
    #[test]
    fn colfax_goes_on_for_twice_as_long() {
        let mut g = Game::with_level(0, Level::Colfax);
        g.join("Ace").unwrap();
        let far = g.s.half().0;
        assert!((far - 2. * X).abs() < 0.01);
        // Nothing stops anyone at the old edge, and nobody leaves the new one.
        g.s.players[0].p = V(-30.5, -7.5) * SCALE;
        for _ in 0..12 * HZ {
            g.input(
                1,
                Input {
                    mv: V(-1., 0.),
                    slot: 2,
                    ..Default::default()
                },
            );
            g.tick();
        }
        let x = g.s.players[0].p.0;
        assert!((x + far - 0.5).abs() < 0.01, "stopped at {x}");
        assert!(g.s.drops.iter().any(|d| d.p.0 < -1.4 * X));
    }
    #[test]
    fn colorado_maps_are_playable() {
        for (n, level) in Level::ALL.into_iter().enumerate().skip(1) {
            let mut g = Game::new(6);
            g.join(&format!("{n}:Scout")).unwrap();
            g.join("0:Guest").unwrap();
            assert_eq!(g.s.level, level);
            for a in &g.s.players {
                assert_eq!(surface(&g.walls, a.p), 0.);
            }
            let blocks = (level.reach(false).0 / 34.) as usize;
            assert_eq!(g.s.drops.len(), 40 * blocks);
            for d in &g.s.drops {
                assert_eq!(surface(&g.walls, d.p), 0.);
                assert!(g.s.drops.iter().any(|o| o.kind == d.kind
                    && o.p.0 == -d.p.0
                    && o.p.1 == if level == Level::Mall { -d.p.1 } else { d.p.1 }));
            }
            for _ in 0..1200 {
                g.tick();
            }
            assert!(g.s.scores.iter().any(|s| s.kills > 0), "{level:?}");
        }
    }
    #[test]
    fn bots_can_fight() {
        let mut g = Game::new(6);
        for _ in 0..900 {
            g.tick()
        }
        assert!(g.s.scores.iter().map(|s| s.kills).sum::<u32>() > 0);
    }

    #[test]
    fn sprint_and_recovery() {
        let mut g = trio();
        for i in 0..STAMINA / RUN {
            assert!(!g.s.players[0].exhausted);
            let direction = if i % 2 == 0 { 1. } else { -1. };
            g.input(
                1,
                Input {
                    slot: 2,
                    mv: V(direction, 0.),
                    sprint: true,
                    ..Default::default()
                },
            );
            g.tick();
            if i == 0 {
                assert!(g.s.players[0].p.0 > 0.3);
            }
        }
        let p = &g.s.players[0];
        assert_eq!(p.stamina, 0);
        assert!(p.exhausted);
        g.input(
            1,
            Input {
                slot: 2,
                ..Default::default()
            },
        );
        for _ in 0..HZ {
            g.tick()
        }
        assert_eq!(g.s.players[0].stamina, 0);
        for _ in 0..10 * HZ {
            g.tick()
        }
        assert_eq!(g.s.players[0].stamina, STAMINA);
        assert!(!g.s.players[0].exhausted);
        g.damage(0, 2, 1, 90, true, V(1., 0.), 2);
        g.input(
            1,
            Input {
                slot: 2,
                mv: V(1., 0.),
                sprint: true,
                ..Default::default()
            },
        );
        g.tick();
        assert!(!g.s.players[0].sprinting);
    }
    #[test]
    fn rapid_fire_spends_ammo_on_consecutive_ticks_in_every_slot() {
        for slot in 2..=6 {
            let mut g = trio();
            let a = &mut g.s.players[0];
            let k = slot as usize;
            a.rapid = 100;
            a.cooldown = 18;
            a.ammo[k] = if k == 6 { 2 } else { 1 };
            a.reserve[k] = if k == 6 { 0 } else { 1 };
            let cmd = Input {
                slot,
                fire: true,
                aim: V(0., 10.),
                ..Default::default()
            };
            g.input(1, cmd);
            g.tick();
            g.tick();
            let a = &g.s.players[0];
            assert_eq!(a.ammo[k], MAGS[k].saturating_sub(1), "slot {slot}");
            assert_eq!(a.reserve[k], 0);
            assert_eq!(a.load, 0);
            if k == 5 {
                g.tick();
                g.tick();
                assert_eq!(g.s.shots.iter().filter(|b| b.kind == 5).count(), 3);
            }
        }
    }
    #[test]
    fn automatic_reload_and_stacking() {
        for k in 2..=5 {
            let mut g = trio();
            let cmd = Input {
                slot: k as u8,
                aim: V(-10., 0.),
                ..Default::default()
            };
            g.input(1, cmd);
            for boxes in 1..=2 {
                let count = 1 + boxes * supply(k);
                let site =
                    g.s.drops
                        .iter()
                        .find(|d| d.kind == k + 4 && d.timer == 0)
                        .unwrap();
                g.s.players[0].p = site.p;
                g.tick();
                assert_eq!(g.s.players[0].reserve[k], count);
                assert_eq!(g.s.players[0].ammo, MAGS);
            }
            g.s.players[0].ammo[k] = 1;
            g.tick();
            assert_eq!(g.s.players[0].load, 0);
            g.input(1, Input { fire: true, ..cmd });
            g.tick();
            assert_eq!(g.s.players[0].load, RELOAD[k]);
            g.input(1, cmd);
            for _ in 0..RELOAD[k] {
                g.tick();
            }
            assert_eq!(g.s.players[0].ammo[k], MAGS[k]);
            assert_eq!(g.s.players[0].reserve[k], 2 * supply(k));
            g.s.players[0].reserve[k] = 0;
            g.s.players[0].ammo[k] = 0;
            g.tick();
            assert_eq!(g.s.players[0].load, 0);
            let site =
                g.s.drops
                    .iter()
                    .find(|d| d.kind == k + 4 && d.timer == 0)
                    .unwrap();
            g.s.players[0].p = site.p;
            g.tick();
            assert_eq!(g.s.players[0].load, RELOAD[k]);
        }
    }
    #[test]
    fn a_rocket_leaves_every_second() {
        let mut g = facing(4, 20.);
        g.s.players[1].power = MINUTE;
        g.s.players[0].reserve[4] = 9;
        let shots = (0..5 * HZ).filter(|_| {
            let before = g.s.players[0].reserve[4];
            // The finger stays on the trigger.
            g.s.players[0].last = g.s.tick;
            g.tick();
            g.s.players[0].reserve[4] < before
        });
        assert_eq!(shots.count(), 5);
    }
    #[test]
    fn crawl_to_medkit() {
        let mut g = trio();
        g.s.players.truncate(1);
        g.damage(0, 2, 1, 85, true, V(1., 0.), 2);
        let kit = g.s.drops.iter().position(|d| d.kind == 1).unwrap();
        g.s.drops[kit].p = V(1.3, 0.);
        g.input(
            1,
            Input {
                slot: 2,
                mv: V(1., 0.),
                ..Default::default()
            },
        );
        g.tick();
        assert!(g.s.players[0].down > 0);
        g.tick();
        assert_eq!(g.s.players[0].down, 0);
        assert_eq!(g.s.players[0].hp, 100);
        assert_eq!(g.s.scores[0].saves, 0);
        assert_eq!(g.s.drops[kit].timer, 18 * HZ);
    }
    #[test]
    fn shotgun_falloff() {
        assert_eq!([1., 5., 9.].map(pellet_damage), [62, 24, 10]);
        for distance in [1., 9., 11.] {
            let mut g = trio();
            g.walls.clear();
            g.s.players[0].slot = 3;
            g.s.players[1].p = V(distance, 0.);
            g.fire(0);
            let victim = &g.s.players[1];
            if distance == 1. {
                assert!(g.stains[0].point_blank);
                assert!(victim.dead > 0)
            } else if distance == 9. {
                assert!(victim.hp >= 60)
            } else {
                assert_eq!(victim.hp, 100)
            }
        }
    }
    #[test]
    fn switch_and_explosion() {
        let mut g = trio();
        g.s.players[0].ammo[2] = 0;
        g.tick();
        assert!(g.s.players[0].load > 0);
        g.input(
            1,
            Input {
                slot: 3,
                ..Default::default()
            },
        );
        g.tick();
        assert_eq!(g.s.players[0].reserve[2], 1);
        assert_eq!(g.s.players[0].load, 0);
        g.blast(Shot {
            start_h: 0.,
            end_h: 0.,
            p: V(1., 0.),
            end: V(0., -1.),
            kind: 4,
            time: 0,
            owner: 2,
            team: 1,
            ..Default::default()
        });
        assert_eq!(g.s.players[0].dead, RESPAWN);
        assert_eq!(g.s.players[0].fall.1, 1.);
    }

    #[test]
    fn hold_release_and_instant_supplies() {
        let mut g = trio();
        for _ in 0..8 {
            g.input(
                1,
                Input {
                    slot: 2,
                    thrust: true,
                    ..Default::default()
                },
            );
            g.tick();
        }
        let height = g.s.players[0].height;
        g.input(
            1,
            Input {
                slot: 2,
                ..Default::default()
            },
        );
        g.tick();
        assert!(g.s.players[0].height < height && g.s.players[0].height > 0.);
        assert_eq!(g.s.players[0].fuel, FUEL - 8);
        for _ in 0..HZ {
            g.tick();
        }
        assert_eq!(g.s.players[0].height, 0.);
        // Everything works the moment it is touched.
        g.s.players[0].hp = 40;
        g.s.players[0].armor = 100;
        for _ in 0..2 {
            for kind in 0..=4 {
                let d =
                    g.s.drops
                        .iter()
                        .find(|d| d.kind == kind && d.timer == 0)
                        .unwrap();
                g.s.players[0].p = d.p;
                g.tick();
            }
        }
        let a = &g.s.players[0];
        assert_eq!((a.hp, a.armor, a.ammo[6]), (100, 300, 2));
        assert!(a.speed > 19 * HZ && a.rapid > 19 * HZ, "boosts add up");
        g.kill(0, 2);
        assert_eq!(g.s.players[0].dead, 2 * HZ);
    }
    #[test]
    fn landing_in_a_gap_too_narrow_to_stand_in() {
        // Two Colfax buildings, 0.6 apart, where a player needs 0.88.
        let mut g = Game::with_level(4, Level::Colfax);
        let id = g.join("A").unwrap();
        g.s.players.retain(|p| p.id == id);
        let gap = V(-60.36, -3.6);
        assert_eq!(surface(&g.walls, gap), 0.);
        g.s.players[0].p = gap;
        g.s.players[0].height = 2.;
        for _ in 0..2 * HZ {
            g.tick();
        }
        let p = g.s.players[0].p;
        assert_eq!(g.s.players[0].height, 0.);
        assert!(
            g.walls.iter().all(|&Cover(q, r, _)| {
                (q.0 - p.0).abs() >= r.0 + 0.44 || (q.1 - p.1).abs() >= r.1 + 0.44
            }),
            "inside a wall at {p:?}"
        );
        assert!((p - gap).len() < 8., "moved too far, to {p:?}");
    }

    #[test]
    fn landing_between_the_airport_shelter_and_boundary() {
        let mut g = Game::with_level(0, Level::Airport);
        g.join("A").unwrap();
        let a = &mut g.s.players[0];
        a.p = V(-32.82718, -27.669132);
        a.height = 0.01;
        g.tick();
        let p = g.s.players[0].p;
        assert_eq!((p - p.bounded(V(X, Z))).len(), 0.);
        assert!(
            g.walls
                .iter()
                .all(|&Cover(q, r, _)| (p.0 - q.0).abs() >= r.0 + 0.44
                    || (p.1 - q.1).abs() >= r.1 + 0.44)
        );
    }

    #[test]
    fn flight_budget_and_safe_landing() {
        let mut g = trio();
        let id = g.s.players[0].id;
        g.walls = vec![Cover(V(0., 0.), V(2., 1.), 1)];
        for _ in 0..120 * HZ {
            g.input(
                id,
                Input {
                    slot: 2,
                    thrust: true,
                    ..Default::default()
                },
            );
            g.tick();
            assert!(g.s.players[0].flying);
        }
        assert_eq!(g.s.players[0].fuel, 0);
        for _ in 0..HZ {
            g.tick();
        }
        let a = &g.s.players[0];
        assert!(!a.flying);
        assert_eq!(a.height, roof_height(1));
        assert_eq!(a.p.1, 0.);
        g.kill(0, g.s.players[1].id);
        for _ in 0..RESPAWN {
            g.tick();
        }
        assert_eq!(g.s.players[0].dead, 0);
        assert_eq!(g.s.players[0].fuel, 0);
        g.reset();
        assert_eq!(g.s.players[0].fuel, FUEL);
    }

    #[test]
    fn rooftop_landing_combat_and_step_off() {
        for kind in [0, 1, 2] {
            let mut g = trio();
            g.s.players.truncate(2);
            g.walls = vec![Cover(V(0., 0.), V(1., 1.), kind)];
            g.s.players[1].p = V(7., 0.);
            let a = &mut g.s.players[0];
            a.height = ALTITUDE;
            a.flying = true;
            let cmd = Input {
                slot: 2,
                aim: V(7., 0.),
                ..Default::default()
            };
            g.input(1, cmd);
            for _ in 0..HZ {
                g.tick();
            }
            assert_eq!(g.s.players[0].height, roof_height(kind));
            assert_eq!(g.s.players[0].fuel, FUEL);
            g.fire(0);
            assert!(g.s.players[1].hp < 100);
            g.s.players[1].dir = V(-1., 0.);
            g.fire(1);
            assert!(g.s.players[0].hp < 100);
            for _ in 0..HZ {
                g.input(
                    1,
                    Input {
                        mv: V(0., 1.),
                        ..cmd
                    },
                );
                g.tick();
            }
            assert_eq!(g.s.players[0].height, 0.);
            for _ in 0..HZ {
                g.input(
                    1,
                    Input {
                        mv: V(0., -1.),
                        ..cmd
                    },
                );
                g.tick();
            }
            assert!(g.s.players[0].p.1 >= 1.44);
        }
    }
    #[test]
    fn lethal_impacts_retain_cause_and_direction() {
        let mut g = trio();
        g.damage(1, 1, 0, 110, false, V(0., -1.), 3);
        assert_eq!(g.stains[0].weapon, 3);
        assert_eq!(g.stains[0].dir.1, -1.);
        let mut g = trio();
        g.blast(Shot {
            kind: 5,
            p: V(-4., 0.),
            end: V(0., 0.),
            owner: 1,
            team: 0,
            start_h: 0.,
            end_h: 0.,
            time: 0,
            ..Default::default()
        });
        assert_eq!(g.stains.len(), 1);
        assert_eq!(g.stains[0].weapon, 5);
        assert_eq!(g.stains[0].dir.0, 1.);
        assert_eq!(g.stains[0].victim, g.s.players[1].id);
    }
    #[test]
    fn rocket_recoil_moves_two_units_and_respects_cover() {
        for blocked in [false, true] {
            let mut g = trio();
            g.walls = if blocked {
                vec![Cover(V(-2., 0.), V(0.5, 2.), 2)]
            } else {
                vec![]
            };
            g.input(
                1,
                Input {
                    fire: true,
                    slot: 4,
                    aim: V(9., 0.),
                    ..Default::default()
                },
            );
            g.tick();
            g.input(
                1,
                Input {
                    slot: 4,
                    aim: V(0., 9.),
                    ..Default::default()
                },
            );
            for _ in 0..KICK_TICKS {
                g.tick();
            }
            let p = g.s.players[0].p;
            assert_eq!(p.1, 0.);
            if blocked {
                assert!(p.0 >= -1.06 && p.0 < -0.6);
            } else {
                assert!((p.0 + 2.).abs() < 0.001);
            }
            g.tick();
            assert_eq!(p.0, g.s.players[0].p.0);
        }
        let mut g = trio();
        let a = &mut g.s.players[0];
        a.slot = 4;
        a.ammo[4] = 0;
        g.fire(0);
        assert_eq!(g.s.players[0].recoil_ticks, 0);
    }
    #[test]
    fn footsteps_alternate_and_dry() {
        let mut g = trio();
        g.walls.clear();
        g.s.drops.clear();
        g.kill(1, 1);
        let cmd = Input {
            slot: 2,
            mv: V(1., 0.),
            ..Default::default()
        };
        for _ in 0..60 {
            g.input(1, cmd);
            g.tick();
        }
        let prints = &g.stains[1..];
        assert!(prints.len() >= 8 && prints.len() <= 10);
        assert!(prints.windows(2).all(|w| w[0].p.1 * w[1].p.1 < 0.));
        assert_eq!(prints.last().unwrap().print, 1);
        let count = g.stains.len();
        g.s.tick = 120 * HZ;
        g.s.players[0].p = V(0., 0.);
        for _ in 0..20 {
            g.input(1, cmd);
            g.tick();
        }
        assert!(g.wet.is_empty());
        assert_eq!(g.stains.len(), count);
        g.reset();
        assert!(g.stains.is_empty());
    }
    #[test]
    fn blood_survives_respawn_until_next_round() {
        let mut g = trio();
        g.s.players[0].p = g.walls.iter().find(|c| c.2 == 6).unwrap().0;
        g.s.players[0].height = roof_height(6);
        g.kill(0, 2);
        for _ in 0..RESPAWN + 1 {
            g.tick();
        }
        assert_eq!(g.stains.len(), 1);
        assert_eq!(g.stains[0].height, roof_height(6));
        g.reset();
        assert!(g.stains.is_empty());
    }
    #[test]
    fn airborne_crossfire_over_cover() {
        let mut g = trio();
        g.walls = vec![Cover(V(5., 0.), V(2., 1.), 1)];
        g.s.players[1].p = V(14., 0.);
        for i in 0..2 {
            let a = &mut g.s.players[i];
            a.slot = 2;
            a.dir = V(if i == 0 { 1. } else { -1. }, 0.);
        }
        g.fire(0);
        assert_eq!(g.s.players[1].hp, 100);
        g.s.players[0].height = ALTITUDE;
        g.s.players[0].cooldown = 0;
        g.fire(0);
        g.fire(1);
        assert!(g.s.players[1].hp < 100 && g.s.players[0].hp < 100);
    }

    #[test]
    fn raid_detonates_once_at_the_end_of_free_fall() {
        let mut g = trio();
        g.walls.clear();
        let a = &mut g.s.players[0];
        a.slot = 6;
        a.ammo[6] = 1;
        a.dir = V(1., 0.);
        a.input.aim = V(1., 0.);
        g.fire(0);
        assert_eq!(g.s.shots[0].time, RAID_TICKS);
        for left in (1..RAID_TICKS).rev() {
            g.tick();
            assert_eq!(g.s.shots[0].kind, 6);
            assert_eq!(g.s.shots[0].time, left);
            assert_eq!(g.s.players[1].hp, 100);
        }
        g.tick();
        // Whatever scenery it blew up shows explosions of its own.
        assert_eq!(g.s.shots.iter().filter(|b| b.owner == 1).count(), 1);
        assert_eq!(g.s.shots[0].kind, 7);
        assert!(g.s.players[1].dead > 0);
        assert_eq!(g.s.players[2].hp, 100);
        assert_eq!(raid_height(0.), 0.);
        let h = raid_height(24.);
        let mid = raid_height(12.);
        let acceleration = (2. * mid - h) / 0.4_f32.powi(2);
        assert!((acceleration - 9.80665).abs() < 0.001);
    }
    #[test]
    fn raid_hits_beyond_old_radius_and_spares_team() {
        let mut g = trio();
        g.s.players[1].p = V(9., 0.);
        g.s.players[0].slot = 6;
        g.s.players[0].ammo[6] = 1;
        g.fire(0);
        let shot = g.s.shots.pop().unwrap();
        g.blast(shot);
        assert!(g.s.players[1].dead > 0);
        assert_eq!(g.s.players[0].hp, 100);
        assert_eq!(g.s.players[2].hp, 100);
    }
    /// Two enemies `gap` apart, the first holding `slot` and pulling the trigger.
    fn facing(slot: u8, gap: f32) -> Game {
        let mut g = trio();
        g.s.players.truncate(2);
        g.s.drops.clear();
        g.walls.clear();
        g.s.players[1].p = V(gap, 0.);
        g.s.players[0].slot = slot;
        g.input(
            1,
            Input {
                slot,
                fire: true,
                aim: V(gap, 0.),
                ..Default::default()
            },
        );
        g
    }
    #[test]
    fn the_chainsaw_kills_at_once_and_never_runs_out() {
        for hill in [false, true] {
            let mut g = facing(CHAINSAW, 3.);
            g.s.hill = hill;
            g.s.players[1].armor = 500;
            g.tick();
            let v = &g.s.players[1];
            assert!(v.dead > 0 && v.down == 0 && !v.in_bits());
            assert_eq!((v.hit_weapon, g.s.players[0].kills), (SAW, 1));
            assert_eq!(g.s.players[0].ammo[CHAINSAW as usize], 1);
        }
        let mut g = facing(CHAINSAW, 4.5);
        g.tick();
        assert_eq!(g.s.players[1].hp, 100, "out of reach");
        for (safe, power) in [(90, 0), (0, 90)] {
            let mut g = facing(CHAINSAW, 2.);
            (g.s.players[1].safe, g.s.players[1].power) = (safe, power);
            g.tick();
            assert_eq!(g.s.players[1].dead, 0, "protected");
        }
        let mut g = facing(CHAINSAW, 2.);
        (g.s.players[1].role, g.s.players[1].hp) = (Role::Boss(Level::Zoo), 900);
        g.tick();
        assert_eq!(g.s.players[1].hp, 900 - SAW_BITE, "bosses take a while");
    }
    #[test]
    fn walls_stop_the_saw_and_the_flames() {
        for slot in [CHAINSAW, FLAMER] {
            let mut g = facing(slot, 3.);
            g.walls.push(Cover(V(1.5, 0.), V(0.3, 2.), 8));
            g.tick();
            assert_eq!((g.s.players[1].hp, g.s.players[1].burn), (100, 0));
        }
    }
    #[test]
    fn a_tank_of_fuel_runs_out_and_a_can_refills_it() {
        let mut g = facing(FLAMER, 5.);
        let k = FLAMER as usize;
        g.s.players[1].p = V(0., 20.);
        let mut burned = 0;
        while g.s.players[0].ammo[k] > 0 {
            g.s.players[0].last = g.s.tick;
            g.tick();
            burned += 1;
            assert!(burned < 9 * HZ, "never ran out");
        }
        assert!(burned > 7 * HZ);
        for _ in 0..HZ {
            g.s.players[0].last = g.s.tick;
            g.tick();
        }
        let a = &g.s.players[0];
        assert_eq!((a.ammo[k], a.load), (0, 0));
        assert!(g.s.shots.iter().all(|s| s.kind != FLAME));
        g.s.players[0].reserve[k] = 1;
        g.s.players[0].load = 1;
        g.tick();
        let a = &g.s.players[0];
        assert!(a.ammo[k] >= MAGS[k] - 1 && a.reserve[k] == 0);
    }
    #[test]
    fn flames_keep_burning_after_the_trigger_is_released() {
        let mut g = facing(FLAMER, 5.);
        g.tick();
        let first = g.s.players[1].hp;
        assert!(first < 100 && g.s.players[1].burn > 0);
        assert_eq!(
            g.s.players[0].ammo[FLAMER as usize],
            MAGS[FLAMER as usize] - 1
        );
        let at = g.s.players[1].p;
        g.input(
            1,
            Input {
                slot: FLAMER,
                aim: at,
                ..Default::default()
            },
        );
        for _ in 0..BURN + 2 {
            g.tick();
        }
        let v = &g.s.players[1];
        assert_eq!((v.burn, v.hp), (0, first - 36));
        // The burn itself can kill, and counts for whoever lit it.
        let mut g = facing(FLAMER, 5.);
        g.s.players[1].hp = 9;
        g.tick();
        g.s.players[0].slot = 2;
        g.s.players[0].input.fire = false;
        for _ in 0..30 {
            g.tick();
        }
        assert_eq!((g.s.players[0].kills, g.s.players[1].burn), (1, 0));
        assert_eq!(g.s.players[1].killer_id, Some(g.s.players[0].id));
    }
    #[test]
    fn a_look_lasts_through_deaths_and_rounds() {
        let mut g = trio();
        g.dress(1, 4);
        g.dress(2, 99);
        assert_eq!((g.s.players[0].hero, g.s.players[1].hero), (4, 0));
        g.s.players[0].dead = 1;
        g.tick();
        assert_eq!((g.s.players[0].dead, g.s.players[0].hero), (0, 4));
        g.reset();
        assert_eq!(g.s.players[0].hero, 4);
    }
    #[test]
    fn champions_change_only_through_death_in_the_campaign() {
        let mut g = trio();
        g.dress(1, 4);
        g.s.players[0].dead = 9;
        g.swap(1, 2);
        assert_eq!(g.s.players[0].hero, 4, "not in an arena");
        g.s.coop = Some(Coop::default());
        g.swap(1, 0);
        g.swap(1, 99);
        assert_eq!(g.s.players[0].hero, 4, "no such champion");
        g.swap(1, 2);
        assert_eq!(g.s.players[0].hero, 2);
        g.s.players[0].dead = 0;
        g.swap(1, 3);
        assert_eq!(g.s.players[0].hero, 2, "not on their feet");
        // While down it is a wish, which death grants.
        g.s.players[0].down = 90;
        g.swap(1, 3);
        g.swap(1, LION);
        assert_eq!(g.s.players[0].hero, 2);
        g.kill(0, 2);
        assert_eq!((g.s.players[0].hero, g.s.players[0].slot), (LION, CHAINSAW));
        // Getting up drops the wish.
        g.s.players[0].dead = 0;
        g.s.players[0].down = 90;
        g.swap(1, 5);
        get_up(&mut g.s.players[0]);
        g.tick();
        g.kill(0, 2);
        assert_eq!(g.s.players[0].hero, LION);
    }
}
/// A wounded player in the campaign can only be hurt this often.
const WOUNDED_REST: u32 = 2 * HZ / 3;
