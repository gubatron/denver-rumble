// The campaign: waves, an objective and a boss. `stages` holds what differs.
use super::*;

/// How much one more player adds to the crowd, and to anything with a health bar.
fn crowd(base: u32, squad: usize) -> u32 {
    (base as f32 * (1. + 0.25 * (squad.max(1) - 1) as f32)).round() as u32
}
fn tough(base: i32, squad: usize) -> i32 {
    base + base * 3 / 4 * (squad.max(1) as i32 - 1)
}
/// How much of a target's walk enemy throws allow for.
const LEAD: f32 = 0.85;
impl Game {
    /// A campaign nobody has joined yet.
    pub fn campaign(code: &str) -> Self {
        let mut g = Self::with_level(0, CAMPAIGN[0]);
        g.s.coop = Some(Coop {
            code: code.into(),
            ..Default::default()
        });
        g.reset();
        g
    }
    pub fn enlist(&mut self, name: &str) -> Option<u32> {
        if self.s.humans() >= SQUAD {
            return None;
        }
        self.seq += 1;
        let id = self.seq;
        let mut name = callsign(name);
        if name.is_empty() {
            name = format!("Patriot{id}");
        }
        let coop = self.s.coop.as_mut()?;
        if coop.host == 0 {
            coop.host = id;
        }
        let lap = coop.lap;
        self.news(format!("{name} joined"));
        self.s.players.push(Player {
            joined: self.s.tick,
            lap,
            ..soldier(self.s.level, id, 0, false, name)
        });
        Some(id)
    }
    pub fn restore(&mut self, mut p: Player, same_body: bool) {
        // A new stage resets everyone, including players who were away.
        if !same_body {
            p = Player {
                hero: p.hero,
                run: p.run,
                lap: p.lap,
                joined: self.s.tick,
                ..soldier(self.s.level, p.id, 0, false, p.name)
            };
            moves::start(&mut p);
        }
        p.act = 0;
        p.special_pending = false;
        p.input = Input {
            slot: p.slot,
            ..Default::default()
        };
        p.fire_pending = false;
        let c = self.s.coop.as_mut().unwrap();
        if c.host == 0 {
            c.host = p.id;
        }
        if p.lap != c.lap {
            (p.run, p.lap) = (Run::default(), c.lap);
        }
        self.s.players.push(p);
    }

    /// The host leaves with everyone else still playing: the next player takes over.
    pub(super) fn promote(&mut self) {
        let next = self.s.players.iter().find(|p| !p.bot).map_or(0, |p| p.id);
        let here = |id| self.s.players.iter().any(|p| p.id == id);
        if let Some(host) = self.s.coop.as_ref().map(|c| c.host) {
            if !here(host) {
                self.s.coop.as_mut().unwrap().host = next;
            }
        }
    }
    /// Only the host can start, and only from the waiting room.
    pub fn begin(&mut self, id: u32) {
        let ready = |c: &Coop| c.host == id && c.phase == Phase::Gather;
        if self.s.coop.as_ref().is_some_and(ready) {
            self.s.coop.as_mut().unwrap().began = self.s.tick;
            self.wave(stage(self.s.level).first);
        }
    }
    /// Give everyone who was here for at least half of the stage their points.
    fn tally(&mut self) {
        let c = self.s.coop.as_ref().unwrap();
        let (tick, began, stage) = (self.s.tick, c.began, c.stage);
        for p in self.s.players.iter_mut().filter(|p| !p.bot) {
            p.run.latest = 0;
            if (tick - p.joined.max(began)) * 2 >= tick - began {
                let kills = p.counted.unwrap_or(p.kills);
                p.run.win(stage, (tick - began) / HZ, kills, p.deaths);
            }
        }
    }
    /// The host picks where to fight, from the waiting room.
    pub fn travel(&mut self, id: u32, stage: usize) {
        let Some(c) = &mut self.s.coop else { return };
        if c.host == id && c.phase == Phase::Gather && stage < CAMPAIGN.len() {
            c.stage = stage;
            self.arrive();
        }
    }
    fn arrive(&mut self) {
        let n = self.s.coop.as_ref().map_or(0, |c| c.stage);
        self.s.level = CAMPAIGN[n % CAMPAIGN.len()];
        self.reset();
    }
    /// On to the second part of the stage. The clock, the kills and the packs carry on, and
    /// everyone arrives in good health.
    pub(super) fn move_on(&mut self, level: Level) {
        let (tick, coop, scores) = (self.s.tick, self.s.coop.clone(), self.s.scores);
        let squad: Vec<_> = self.s.players.iter().filter(|p| !p.bot).cloned().collect();
        self.s.level = level;
        self.reset();
        (self.s.tick, self.s.coop, self.s.scores) = (tick, coop, scores);
        self.s.players = squad
            .into_iter()
            .map(|p| {
                let fresh = soldier(level, p.id, p.team, false, p.name);
                Player {
                    hero: p.hero,
                    joined: p.joined,
                    run: p.run,
                    lap: p.lap,
                    kills: p.kills,
                    counted: p.counted,
                    deaths: p.deaths,
                    streak: p.streak,
                    armor: p.armor.max(fresh.armor),
                    ammo: p.ammo,
                    reserve: p.reserve,
                    medkits: p.medkits,
                    fuel: p.fuel,
                    charge: p.charge,
                    slot: p.slot,
                    input: Input {
                        slot: p.slot,
                        ..Default::default()
                    },
                    ..fresh
                }
            })
            .collect();
        self.news(stage(level).story.into());
        self.wave(stage(level).first);
    }
    fn enter(&mut self, phase: Phase, pause: u32) {
        let tick = self.s.tick;
        if let Some(c) = &mut self.s.coop {
            c.phase = phase;
            c.queued = 0;
            c.goal = 0;
            c.since = tick;
            c.until = tick + pause;
        }
    }
    fn wave(&mut self, n: u32) {
        self.enter(Phase::Wave, 3 * HZ);
        let size = crowd(stage(self.s.level).waves[n as usize - 1], self.s.humans());
        let c = self.s.coop.as_mut().unwrap();
        c.wave = n;
        c.queued = size;
    }
    fn foes(&self) -> usize {
        let live = |p: &&Player| p.team == 1 && p.dead == 0;
        self.s.players.iter().filter(live).count()
    }
    pub(super) fn count(&self, which: fn(Role) -> bool) -> usize {
        let live = |p: &&Player| which(p.role) && p.dead == 0;
        self.s.players.iter().filter(live).count()
    }
    /// Open ground away from every player.
    fn doorway(&mut self) -> V {
        let zone = self.s.zone();
        let mut best = (-1., V(zone.0 * 0.9, 0.));
        for _ in 0..12 {
            let p = V(
                (self.rng() * 2. - 1.) * zone.0 * 0.92,
                (self.rng() * 2. - 1.) * zone.1 * 0.9,
            );
            let gap = self
                .s
                .players
                .iter()
                .filter(|a| !a.bot)
                .map(|a| (a.p - p).len())
                .fold(99., f32::min);
            // Far enough to be fair, near enough to arrive.
            let score = -(gap - 24.).abs() + 99.;
            if score > best.0 {
                best = (score, p);
            }
        }
        self.clearing(best.1, false).unwrap_or(best.1)
    }
    /// Add one enemy and return its place in the list.
    pub(super) fn send_in(&mut self, role: Role, name: &str, p: V, height: f32) -> usize {
        self.seq += 1;
        let id = self.seq;
        let f = role.figure();
        let hp = match role {
            Role::Soldier | Role::Comrade | Role::Minion(_) => f.hp,
            _ => tough(f.hp, self.s.humans()),
        };
        let mut foe = soldier(self.s.level, id, 1, true, name.into());
        foe.role = role;
        foe.p = p;
        foe.height = height.max(f.hover);
        foe.max = hp;
        foe.hp = hp;
        foe.armor = 0;
        foe.safe = 0;
        // Plenty of rounds. One in four brings a shotgun for close work.
        foe.ammo = [0, 0, MAGS[2], 0, 0, 0, 0, 0, 0];
        foe.reserve = [0, 0, 999, 0, 0, 0, 0, 0, 0];
        if id % 4 == 0 {
            foe.ammo[3] = MAGS[3];
            foe.reserve[3] = 999;
        }
        self.s.players.push(foe);
        self.s.players.len() - 1
    }
    /// One more ordinary enemy: a soldier, or one of the stage's minions.
    pub(super) fn grunt(&mut self) {
        let p = self.doorway();
        let level = self.s.level;
        let here = stage(level);
        if self.rng() < here.minions {
            let role = Role::Minion(level);
            self.send_in(role, breed(role, self.seq + 1).1, p, 0.);
        } else {
            let name = here.names[self.seq as usize % here.names.len()];
            self.send_in(Role::Comrade, name, p, 0.);
        }
    }
    /// What an enemy drops: always some ammo now and then, sometimes a medkit.
    pub(super) fn reward(&mut self, i: usize) {
        let v = &self.s.players[i];
        if !v.bot {
            return;
        }
        let (p, role, end) = (v.p, v.role, v.p);
        if role.is_target() {
            self.s.shots.push(Shot {
                p: V(5., 0.),
                end,
                start_h: 0.,
                end_h: 0.6,
                kind: 7,
                time: 14,
                owner: v.id,
                team: 1,
                ..Default::default()
            });
        }
        let special = !matches!(role, Role::Comrade | Role::Minion(_));
        if !special && self.rng() > 0.4 {
            return;
        }
        let mut bag = Bag::default();
        bag.packs[2] = 1;
        let extra = (3 + (self.rng() * 3.) as usize).min(5);
        bag.packs[extra] = supply(extra);
        bag.medkits = u16::from(special || self.rng() < 0.3);
        if let Some(p) = self.clearing(p, false) {
            self.s.drops.push(DropSite {
                p,
                kind: BAG_KIND,
                bag,
                until: self.s.tick + 40 * HZ,
                ..Default::default()
            });
        }
    }
    /// Runs once a tick, after everyone has moved.
    pub(super) fn direct(&mut self) {
        // Scripted enemies skip the usual update, so their bodies fade here.
        for p in &mut self.s.players {
            if p.role.figure().scripted {
                p.cooldown = p.cooldown.saturating_sub(1);
            }
            if p.role.figure().scripted && p.dead > 1 {
                p.dead -= 1;
            }
            let hover = p.role.figure().hover;
            if hover > 0. && p.dead == 0 && !p.role.figure().scripted {
                p.height = hover;
            }
        }
        self.s.players.retain(|p| !(p.bot && p.dead == 1));
        self.chop();
        self.ripple();
        let c = self.s.coop.clone().unwrap();
        let tick = self.s.tick;
        let squad = self.s.humans();
        let fighting = matches!(c.phase, Phase::Wave | Phase::Objective | Phase::Boss);
        if fighting && tick == c.began + PAR * HZ {
            for p in self.s.players.iter_mut().filter(|p| !p.bot) {
                p.counted = Some(p.kills);
            }
        }
        if tick < c.until {
            return;
        }
        let level = self.s.level;
        let here = stage(level);
        let script = stages::script(level);
        if fighting {
            (script.always)(self, tick - c.until);
        }
        // A few at a time, or one player would face a firing squad.
        // Unless the place is known for its crowds.
        let packed = |n: usize| (n as f32 * here.horde) as usize;
        let room = packed(3 + squad * 5 / 4);
        let arrivals = |g: &mut Self, every: u32, most: usize| {
            let every = (every as f32 / here.horde) as u32;
            if (tick - c.since) % every == 0 && g.foes() < most {
                g.grunt();
                return true;
            }
            false
        };
        match c.phase {
            Phase::Gather => {}
            Phase::Wave => {
                if c.queued > 0 {
                    // The last wave is led by someone the locals warn about.
                    if c.wave == WAVES && c.queued == crowd(here.waves[2], squad) / 2 {
                        let p = self.doorway();
                        self.send_in(Role::Elite(level), here.elite.name, p, 0.);
                        self.news(format!("{} is here", here.elite.name));
                        self.s.coop.as_mut().unwrap().queued -= 1;
                    } else if arrivals(self, 20, room) {
                        self.s.coop.as_mut().unwrap().queued -= 1;
                    }
                } else if self.foes() == 0 {
                    if c.wave < WAVES {
                        self.wave(c.wave + 1);
                    } else {
                        self.enter(Phase::Objective, 2 * HZ);
                        for &spot in here.targets {
                            let at = spot * SCALE;
                            let p = self.clearing(at, false).unwrap_or(at);
                            let i = self.send_in(Role::Target(level), here.target.name, p, 0.);
                            // Only bullets can end a smash. Cover the pause before it counts.
                            if here.goal != Goal::Smash {
                                self.s.players[i].safe = 3 * HZ;
                            }
                        }
                    }
                }
            }
            Phase::Objective => {
                self.pursue(here.goal);
                let left = self.count(Role::is_target);
                if left == 0 {
                    self.enter(Phase::Boss, 3 * HZ);
                    for &(name, at, height) in here.bosses {
                        self.send_in(Role::Boss(level), name, at * SCALE, height);
                    }
                } else {
                    arrivals(self, 75, left.min(3) + packed(1 + squad));
                }
            }
            Phase::Boss => {
                if self.count(Role::is_boss) == 0 {
                    for p in self.s.players.iter_mut().filter(|p| p.bot && p.dead == 0) {
                        p.hp = 0;
                        p.dead = RESPAWN;
                        p.eliminated = tick;
                    }
                    // Nobody bleeds out while celebrating.
                    for p in self.s.players.iter_mut().filter(|p| p.down > 0) {
                        get_up(p);
                    }
                    self.s.shots.retain(|b| b.team == 0);
                    if here.then.is_some() {
                        // A moment to watch it fall, then the next part.
                        self.enter(Phase::Moving, 4 * HZ);
                        return;
                    }
                    self.tally();
                    // The end of the campaign leaves time for the papers and the score.
                    let last = c.stage + 1 == CAMPAIGN.len();
                    self.enter(Phase::Won, if last { FINALE } else { 10 * HZ });
                    return;
                }
                let bosses: Vec<_> = self
                    .s
                    .players
                    .iter()
                    .filter(|p| p.role.is_boss() && p.dead == 0)
                    .map(|p| p.id)
                    .collect();
                for id in bosses {
                    // A script may add or remove enemies, so look the boss up again.
                    if let Some(i) = self.s.players.iter().position(|p| p.id == id) {
                        (script.boss)(self, i, tick - c.until);
                    }
                }
                arrivals(self, 110, packed(2 + squad));
            }
            Phase::Moving => {
                if let Some(level) = here.then {
                    self.move_on(level);
                }
            }
            Phase::Won => {
                let c = self.s.coop.as_mut().unwrap();
                c.stage = (c.stage + 1) % CAMPAIGN.len();
                if c.stage == 0 {
                    // From the top, with a clean sheet.
                    c.lap += 1;
                    for p in &mut self.s.players {
                        (p.run, p.lap) = (Run::default(), c.lap);
                    }
                }
                self.arrive();
            }
        }
    }
    /// Count what the squad did about the targets. Smashing needs no help.
    fn pursue(&mut self, goal: Goal) {
        let marks = self.marks();
        let near = |p: V, far: f32| marks.iter().any(|&m| (m - p).len() < far);
        let mut done = 0;
        let mut held = false;
        for p in self.s.players.iter_mut().filter(|p| p.role.is_target()) {
            if p.dead > 0 {
                continue;
            }
            match goal {
                Goal::Smash => {}
                Goal::Collect => {
                    p.safe = HZ;
                    if near(p.p, COLLECT) {
                        p.hp = 0;
                        p.dead = RESPAWN;
                        p.eliminated = self.s.tick;
                        done += 1;
                    }
                }
                Goal::Hold(_) => {
                    p.safe = HZ;
                    held |= near(p.p, HOLD);
                }
            }
        }
        if done > 0 {
            self.news("Got one".into());
        }
        if let (Goal::Hold(seconds), true) = (goal, held) {
            let c = self.s.coop.as_mut().unwrap();
            // Kept in ticks, then shown out of a hundred.
            c.queued += 1;
            c.goal = (c.queued * 100 / (seconds * HZ)).min(100);
            if c.goal == 100 {
                c.queued = 0;
                for p in self.s.players.iter_mut().filter(|p| p.role.is_target()) {
                    p.hp = 0;
                    p.dead = RESPAWN;
                    p.eliminated = self.s.tick;
                }
            }
        }
    }
    // Tools for the scripts in `stages`. `i` is the enemy's place in the list.

    /// Where every player who is still on their feet is.
    pub(super) fn marks(&self) -> Vec<V> {
        let up = |p: &&Player| !p.bot && p.dead == 0 && p.down == 0;
        self.s.players.iter().filter(up).map(|p| p.p).collect()
    }
    /// The closest player on their feet.
    pub(super) fn nearest(&self, p: V) -> Option<V> {
        let far = |q: &V| (*q - p).len();
        self.marks()
            .into_iter()
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    /// One player on their feet, at random.
    pub(super) fn anyone(&mut self) -> Option<V> {
        let marks = self.marks();
        let n = (self.rng() * marks.len() as f32) as usize;
        marks.get(n).copied()
    }
    /// Below half health. Bosses get meaner then.
    pub(super) fn angry(&self, i: usize) -> bool {
        self.s.players[i].hp < self.s.players[i].full() / 2
    }
    /// Turn towards a place.
    pub(super) fn face(&mut self, i: usize, at: V) {
        let a = &mut self.s.players[i];
        if (at - a.p).len() > 0.01 {
            a.dir = (at - a.p).unit();
        }
    }
    /// Move there at once and show the walk. Ignores walls.
    pub(super) fn place(&mut self, i: usize, at: V) {
        let half = self.s.half();
        let a = &mut self.s.players[i];
        a.moving = (a.p - at).len() > 0.001;
        a.p = at.bounded(half);
    }
    /// Walk towards a place at `speed` units per second, around low cover it can step over.
    /// True once it is there.
    pub(super) fn walk(&mut self, i: usize, to: V, speed: f32) -> bool {
        let a = &self.s.players[i];
        let way = to - a.p;
        let stride = (speed / HZ as f32).min(way.len());
        let next = step(
            self.s.half(),
            &self.walls,
            a.p,
            way.unit() * stride,
            a.height.max(1.5),
        );
        self.face(i, to);
        self.place(i, next);
        way.len() < 0.5
    }
    /// The start of any attack by `i`.
    fn attack(&self, i: usize, kind: u8, ticks: u32) -> Shot {
        let a = &self.s.players[i];
        Shot {
            p: a.p,
            end: a.p,
            start_h: a.height,
            end_h: 0.,
            kind,
            time: ticks,
            span: ticks,
            owner: a.id,
            team: 1,
            ..Default::default()
        }
    }
    /// A shockwave along the ground from `i`.
    pub(super) fn pulse(&mut self, i: usize) {
        let shot = self.attack(i, SHOCKWAVE, SHOCKWAVE_TICKS);
        self.s.shots.push(shot);
    }
    /// Throw something that bursts at `end` after `ticks`. Returned for extra settings.
    pub(super) fn lob(&mut self, i: usize, end: V, size: f32, power: i32, ticks: u32) -> &mut Shot {
        let end = end.bounded(self.s.half());
        let shot = Shot {
            end,
            end_h: surface(&self.walls, end),
            size,
            power,
            boom: true,
            ..self.attack(i, LOB, ticks)
        };
        self.s.shots.push(shot);
        self.s.shots.last_mut().unwrap()
    }
    /// Warn about a circle for `ticks`, then hit everyone in it. It stays drawn for half a second.
    pub(super) fn mark(&mut self, i: usize, at: V, size: f32, power: i32, ticks: u32) -> &mut Shot {
        let shot = Shot {
            end: at.bounded(self.s.half()),
            size,
            power,
            after: HZ / 2,
            ..self.attack(i, STRIKE, ticks + HZ / 2)
        };
        self.s.shots.push(shot);
        self.s.shots.last_mut().unwrap()
    }
    /// Warn about a lane for `ticks`, then hit everyone in it. `size` is half its width.
    pub(super) fn lane(
        &mut self,
        i: usize,
        from: V,
        to: V,
        size: f32,
        power: i32,
        ticks: u32,
    ) -> &mut Shot {
        let shot = Shot {
            p: from,
            end: to,
            size,
            power,
            after: HZ / 2,
            ..self.attack(i, BEAM, ticks + HZ / 2)
        };
        self.s.shots.push(shot);
        self.s.shots.last_mut().unwrap()
    }
    /// A thrown thing, a marked circle or a lane goes off.
    pub(super) fn strike(&mut self, b: Shot) {
        for i in 0..self.s.players.len() {
            let p = &self.s.players[i];
            if p.team == b.team || p.down > 0 || b.reach > 0. && p.height > b.reach {
                continue;
            }
            let (away, d) = if b.kind == BEAM {
                let lane = b.end - b.p;
                let along = (p.p - b.p).dot(lane.unit()).clamp(0., lane.len());
                let off = p.p - (b.p + lane.unit() * along);
                (lane, off.len())
            } else {
                (p.p - b.end, (p.p - b.end).len())
            };
            if d >= b.size {
                continue;
            }
            let open = p.safe == 0 && p.power == 0 && p.dead == 0;
            self.damage(i, b.owner, b.team, b.power, false, away, 5);
            if open {
                let p = &mut self.s.players[i];
                p.slow = p.slow.max(b.chill);
            }
        }
        if b.boom {
            self.s.shots.push(Shot {
                p: V(b.size.min(6.), 0.),
                end: b.end,
                end_h: b.end_h,
                kind: 7,
                time: 14,
                owner: b.owner,
                team: b.team,
                ..Default::default()
            });
        }
    }
    /// A shockwave hits whoever is on the ground as it passes, unless cover is in the way.
    fn ripple(&mut self) {
        let rings: Vec<_> = self
            .s
            .shots
            .iter()
            .filter(|b| b.kind == SHOCKWAVE)
            .copied()
            .collect();
        for b in rings {
            let (was, now) = (shockwave(b.time as f32 + 1.), shockwave(b.time as f32));
            for i in 0..self.s.players.len() {
                let p = &self.s.players[i];
                let away = p.p - b.p;
                let d = away.len();
                let passes = p.team == 0 && p.down == 0 && p.height < HOP && d > was && d <= now;
                if passes && shockwave_reach(&self.walls, b.p, away.unit(), d) >= d {
                    self.damage(i, b.owner, 1, 30, false, away, 0);
                }
            }
        }
    }
    /// Bundle five rounds into one throw. A little timing variation keeps
    /// volleys from always sampling the same part of the bot's aim wobble.
    pub(super) fn launch(&mut self, i: usize, w: arsenal::Issue) {
        use arsenal::*;
        let spread = self.rng() - 0.5;
        let jitter = (self.rng() * 6.) as u32;
        let a = &mut self.s.players[i];
        let k = a.slot as usize;
        let fan = k == 3;
        a.ammo[k] -= if fan { 1 } else { 5 };
        a.cooldown = if fan { 27 } else { LIFE + jitter };
        a.safe = 0;
        start_reload(a);
        let far: f32 = if fan { 10. } else { 28. };
        let lob = matches!(w, Issue::Latte | Issue::Stamp) && !fan;
        let (from, dir, h0) = (a.p, a.dir, a.height);
        let (mut aim, id, team) = (a.input.aim, a.id, a.team);
        // Bullets arrive at once and these do not, so aim most of the way to where the
        // target is walking. Whoever turns during the warning gets away.
        let prey = (self.s.players.iter())
            .filter(|p| p.team != team && p.dead == 0 && (p.p - aim).len() < 3.)
            .min_by(|p, q| (p.p - aim).len().total_cmp(&(q.p - aim).len()));
        // The petition comes back for a second try, which is unfair enough.
        if let (Some(p), true) = (prey, w != Issue::Petition) {
            let life = if fan { FAN_LIFE } else { LIFE };
            let dist = (p.p - from).len();
            let left = (BURST..10)
                .rev()
                .find(|&left| !lob && w.progress(left as f32) * far >= dist)
                .unwrap_or(BURST);
            let pace = if p.slow > 0 { 3.1 } else { 6.2 } / HZ as f32;
            aim = aim + p.input.mv.unit() * (pace * LEAD * (life - left) as f32);
        }
        let (was, now) = (self.s.players[i].input.aim - from, aim - from);
        let turn = (was.0 * now.1 - was.1 * now.0).atan2(was.dot(now));
        let mut range = if lob { far.min(now.len()) } else { far };
        let d = dir.rot(turn + if fan { 0. } else { spread * 0.053 });
        let h = surface(&self.walls, aim);
        range = ray(&self.walls, from, d, range, h0, h);
        self.s.shots.push(Shot {
            p: from,
            end: from + d * range,
            start_h: h0,
            end_h: h,
            owner: id,
            team,
            time: if fan { FAN_LIFE } else { LIFE },
            kind: w as u8,
            style: if fan { FAN } else { 0 },
            power: 37,
            ..Default::default()
        });
    }
    /// Sweep the same section the client draws. The art may arc over a
    /// barricade but even the edge of a splash has to pass the bullet test.
    pub(super) fn advance_issues(&mut self) {
        use arsenal::*;
        for n in 0..self.s.shots.len() {
            let b = self.s.shots[n];
            let Some(w) = issue(b.kind) else { continue };
            if b.style == SPLAT {
                if w == Issue::Latte {
                    for p in &mut self.s.players {
                        let v = p.p - b.end;
                        if p.team != b.team
                            && p.dead == 0
                            && p.power == 0
                            && p.safe == 0
                            && v.len() < 1.15
                            && (p.height - b.end_h).abs() < 0.6
                            && ray(&self.walls, b.end, v.unit(), v.len(), b.end_h, p.height)
                                >= v.len()
                        {
                            p.slow = p.slow.max(6);
                        }
                    }
                }
                continue;
            }
            if b.time >= 10 || b.time < BURST {
                continue;
            }
            let fan = b.style == FAN;
            let lob = matches!(w, Issue::Latte | Issue::Stamp) && !fan;
            if lob && b.time > BURST {
                continue;
            }
            let lane = b.end - b.p;
            let len = lane.len();
            let dir = lane.unit();
            let from = w.progress(b.time as f32 + 1.) * len;
            let to = w.progress(b.time as f32) * len;
            if from == to && b.time > BURST {
                continue;
            }
            let mut best = f32::INFINITY;
            let mut hit = None;
            for (i, p) in self.s.players.iter().enumerate() {
                if !p.opponent(b.owner, b.team, self.s.hill) {
                    continue;
                }
                let v = p.p - b.p;
                let along = v.dot(dir);
                let side = (v - dir * along).len();
                // Low shots can be hurdled as well as sidestepped.
                if matches!(w, Issue::Gold | Issue::Bread)
                    && p.height > b.start_h.max(b.end_h) + HOP
                {
                    continue;
                }
                if lob {
                    let outside = if w == Issue::Stamp {
                        side >= 0.67 || (along - len).abs() > 1.5
                    } else {
                        (p.p - b.end).len() > 1.
                    };
                    if outside || (p.height - b.end_h).abs() > 1.3 {
                        continue;
                    }
                } else if along < from.min(to)
                    || along > from.max(to)
                    || (along - from).abs() >= best
                {
                    continue;
                }
                let amount = if fan {
                    // A single fan on the wire. Count the old spread's eight
                    // evenly spaced sectors covered by this silhouette.
                    let hits = (0..8)
                        .filter(|j| {
                            let d = dir.rot((*j as f32 - 3.5) * 0.0525);
                            (v - d * v.dot(d)).len() < 0.67
                        })
                        .count() as i32;
                    hits * (pellet_damage(v.len().hypot(p.height - b.start_h)) / 2)
                } else {
                    let width = if w == Issue::Chant {
                        0.666 + along * 0.002
                    } else {
                        0.67
                    };
                    if !lob && side >= width {
                        continue;
                    }
                    b.power
                };
                if amount == 0
                    || ray(&self.walls, b.p, v.unit(), v.len(), b.start_h, p.height) < v.len()
                {
                    continue;
                }
                best = (along - from).abs();
                hit = Some((i, amount, p.p, p.height));
            }
            if let Some((i, amount, q, h)) = hit {
                self.damage(i, b.owner, b.team, amount, false, dir, w as u8);
                let shot = &mut self.s.shots[n];
                shot.end = q;
                shot.end_h = h;
                shot.style = SPLAT;
                shot.time = BURST;
            } else if b.time == BURST {
                let shot = &mut self.s.shots[n];
                shot.style = SPLAT;
                if w == Issue::Petition {
                    shot.end = b.p;
                    shot.end_h = b.start_h;
                }
            }
        }
    }
    /// Enemies that hit instead of shooting.
    fn chop(&mut self) {
        for i in 0..self.s.players.len() {
            let a = &self.s.players[i];
            let f = a.role.figure();
            if f.melee == 0 || a.dead > 0 || a.cooldown > 0 {
                continue;
            }
            let (p, id, h) = (a.p, a.id, a.height - f.hover);
            let far = 0.7 + f.bulk * 0.87;
            let hit = self.s.players.iter().position(|t| {
                t.team == 0 && t.dead == 0 && (t.p - p).len() < far && (t.height - h).abs() < 1.2
            });
            if let Some(j) = hit {
                self.s.players[i].cooldown = HZ;
                let push = self.s.players[j].p - p;
                let weapon = arsenal::contact(self.s.players[i].role, id).unwrap_or(2);
                self.damage(j, id, 1, f.melee, false, push, weapon);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn squad(n: usize) -> (Game, Vec<u32>) {
        let mut g = Game::campaign("BEAR");
        let ids = (0..n).map(|_| g.enlist("Ace").unwrap()).collect();
        (g, ids)
    }
    /// Keep the old campaign bot as a control, including its aim wobble,
    /// pauses, magazine changes and the close-range shotgun preference.
    fn firing_line(
        role: Role,
        id: u32,
        distance: f32,
        ticks: u32,
        force: Option<u8>,
        walk: bool,
    ) -> (i32, f32) {
        let (mut g, _) = squad(1);
        g.walls.clear();
        g.s.drops.clear();
        g.seq = id - 1;
        let i = g.send_in(role, "Foe", V(0., 0.), 0.);
        let victim = &mut g.s.players[0];
        victim.p = V(distance, 0.);
        victim.safe = 0;
        victim.armor = 1_000_000;
        let mut range = 0f32;
        for tick in 1..=ticks {
            g.s.tick = tick;
            g.s.shots.retain_mut(|b| {
                b.time -= 1;
                b.time > 0
            });
            g.advance_issues();
            if walk {
                // Back and forth, a second and a half each way.
                let way = V(0., if tick / 45 % 2 == 0 { 1. } else { -1. });
                g.s.players[0].input.mv = way;
                let pace = if g.s.players[0].slow > 0 { 3.1 } else { 6.2 };
                g.s.players[0].p = g.s.players[0].p + way * (pace / HZ as f32);
                g.s.players[0].slow = g.s.players[0].slow.saturating_sub(1);
            }
            let mut cmd = g.ai(i);
            if let Some(slot) = force {
                cmd.slot = slot;
                cmd.aim = V(32., 0.);
                cmd.fire = true;
            }
            cmd.mv = V(0., 0.);
            g.s.players[i].input = cmd;
            g.update(i);
            if role != Role::Soldier {
                assert!(g.s.shots.len() <= 1);
            }
            for b in &g.s.shots {
                range = range.max((b.end - b.p).len());
            }
        }
        (1_000_000 - g.s.players[0].armor, range)
    }
    fn ranged() -> impl Iterator<Item = (Role, u32)> {
        [
            Role::Comrade,
            Role::Elite(Level::CityPark),
            Role::Elite(Level::CasaBonita),
        ]
        .into_iter()
        .flat_map(|role| (4..8).map(move |id| (role, id)))
        .chain((4..16).map(|id| (Role::Minion(Level::Underground), id)))
    }
    #[test]
    fn campaign_weapon_balance() {
        for (role, id) in ranged() {
            for d in [4., 12., 18.] {
                let (old, _) = firing_line(Role::Soldier, id, d, 18000, None, false);
                let (new, _) = firing_line(role, id, d, 18000, None, false);
                assert!(
                    old > 0 && (new - old).abs() * 100 <= old * 15,
                    "{role:?} id {id} at {d}: {new}/{old}"
                );
            }
            for d in [8., 14.] {
                let (old, _) = firing_line(Role::Soldier, id, d, 9000, None, true);
                let (new, _) = firing_line(role, id, d, 9000, None, true);
                assert!(
                    (60..=135).contains(&(new * 100 / old)),
                    "{role:?} {id} at {d}"
                );
            }
            // AI stops initiating fire at 19. Force the trigger to measure the
            // full reach, including late hits and throws that miss.
            for (slot, limit) in [(2, 28.), (3, 10.)] {
                if slot == 3 && id % 4 != 0 {
                    continue;
                }
                let (old, reach) =
                    firing_line(Role::Soldier, id, limit - 0.1, 900, Some(slot), false);
                let (new, range) = firing_line(role, id, limit - 0.1, 900, Some(slot), false);
                assert!(
                    old > 0 && new > 0 && (range - reach).abs() <= reach * 0.15,
                    "{role:?} {id} {slot} {range}/{reach}"
                );
                assert_eq!(
                    firing_line(role, id, limit * 1.16, 900, Some(slot), false).0,
                    0
                );
            }
        }
    }
    #[test]
    fn warnings_lock_aim_and_cover_stops_even_a_lob() {
        for (role, id) in ranged() {
            for wall in [false, true] {
                let (mut g, _) = squad(1);
                g.walls.clear();
                if wall {
                    g.walls.push(Cover(V(3., 0.), V(1., 3.), 1));
                }
                g.seq = id - 1;
                let i = g.send_in(role, "Foe", V(0., 0.), 0.);
                let p = &mut g.s.players[0];
                p.p = V(6., 0.);
                p.safe = 0;
                p.armor = 100;
                let p = &mut g.s.players[i];
                p.dir = V(1., 0.);
                p.input.aim = V(6., 0.);
                p.slot = 2;
                g.fire(i);
                assert_eq!(
                    arsenal::issue(g.s.shots[0].kind),
                    arsenal::carried(role, id)
                );
                if !wall {
                    g.s.players[0].p.1 = 2.;
                }
                for t in (1..arsenal::LIFE).rev() {
                    g.s.shots[0].time = t;
                    g.advance_issues();
                    assert_eq!((g.s.players[0].armor, g.s.players[0].slow), (100, 0));
                }
            }
        }
    }
    #[test]
    fn contact_attacks_keep_their_reach_and_one_blow_per_second() {
        for (_, l) in places() {
            for role in [Role::Minion(l), Role::Elite(l)] {
                let f = role.figure();
                if f.melee == 0 {
                    continue;
                }
                let (mut g, _) = squad(1);
                let i = g.send_in(role, "Foe", V(0., 0.), 0.);
                let reach = 0.7 + f.bulk * 0.87;
                let victim = &mut g.s.players[0];
                victim.p = V(reach + 0.01, 0.);
                victim.armor = 10000;
                victim.safe = 0;
                g.chop();
                assert_eq!(g.s.players[0].armor, 10000);
                g.s.players[0].p.0 = reach - 0.01;
                for tick in 1..=HZ * 60 {
                    g.s.tick = tick;
                    let cd = &mut g.s.players[i].cooldown;
                    *cd = cd.saturating_sub(1);
                    g.chop();
                }
                assert_eq!(10000 - g.s.players[0].armor, 60 * f.melee, "{role:?}");
                assert!(arsenal::cause(g.s.players[0].hit_weapon).is_some());
            }
        }
    }
    #[test]
    fn feed_uses_the_cause_even_after_the_attacker_leaves() {
        for &w in arsenal::ALL {
            let (mut g, _) = squad(1);
            g.s.players[0].hit_weapon = w as u8;
            g.kill(0, 99);
            assert!(g.s.feed[0].1.ends_with(w.name()));
        }
    }
    /// Every place in the campaign with the stage it belongs to, second parts included.
    fn places() -> impl Iterator<Item = (usize, Level)> {
        let parts = |(n, l): (usize, Level)| [(n, Some(l)), (n, stage(l).then)];
        let all = CAMPAIGN.into_iter().enumerate().flat_map(parts);
        all.filter_map(|(n, l)| Some((n, l?)))
    }
    /// Start there at once.
    fn open(g: &mut Game, host: u32, (n, level): (usize, Level)) {
        g.travel(host, n);
        g.begin(host);
        if g.s.level != level {
            g.move_on(level);
        }
    }
    fn phase(g: &Game) -> Phase {
        g.s.coop.as_ref().unwrap().phase
    }
    fn clear(g: &mut Game) {
        for i in 0..g.s.players.len() {
            if g.s.players[i].bot && g.s.players[i].dead == 0 {
                g.kill(i, 0);
            }
        }
    }
    /// Keep the squad out of trouble while the script runs.
    fn run(g: &mut Game, ticks: u32) {
        for _ in 0..ticks {
            for p in g.s.players.iter_mut().filter(|p| !p.bot) {
                p.safe = 9;
            }
            g.tick();
        }
    }
    #[test]
    fn only_the_host_starts_and_the_next_player_inherits() {
        let (mut g, ids) = squad(2);
        run(&mut g, 90);
        assert_eq!((phase(&g), g.foes()), (Phase::Gather, 0));
        g.begin(ids[1]);
        assert_eq!(phase(&g), Phase::Gather);
        g.leave(ids[0]);
        g.begin(ids[1]);
        assert_eq!(phase(&g), Phase::Wave);
        let late = g.enlist("Late").unwrap();
        assert!(g.s.players.iter().any(|p| p.id == late && p.team == 0));
        g.leave(ids[1]);
        g.leave(late);
        assert_eq!(g.s.coop.as_ref().unwrap().host, 0);
        let back = g.enlist("Back").unwrap();
        assert_eq!(g.s.coop.as_ref().unwrap().host, back);
    }
    #[test]
    fn the_second_part_keeps_the_score_and_the_packs() {
        let (mut g, ids) = squad(2);
        let n = CAMPAIGN.iter().position(|l| *l == Level::Mall).unwrap();
        open(&mut g, ids[0], (n, Level::Mall));
        run(&mut g, 5 * HZ);
        let began = g.s.coop.as_ref().unwrap().began;
        let tick = g.s.tick;
        let p = &mut g.s.players[0];
        (p.kills, p.deaths, p.reserve[4], p.armor, p.medkits) = (31, 2, 7, 250, 3);
        g.s.players[1].down = 40;
        g.s.players[1].hp = 5;
        g.move_on(Level::Capitol);
        let c = g.s.coop.as_ref().unwrap();
        assert_eq!(
            (c.began, c.stage, c.phase, c.wave),
            (began, n, Phase::Wave, 2)
        );
        assert_eq!((g.s.tick, g.s.players.len()), (tick, 2), "nobody follows");
        let p = &g.s.players[0];
        assert_eq!((p.kills, p.deaths, p.reserve[4]), (31, 2, 7));
        assert_eq!((p.armor, p.medkits), (250, 3));
        assert!(g.s.players.iter().all(|p| p.down == 0 && p.hp == 100));
        // The walls are the ones of the new place.
        assert_eq!(g.walls.len(), Level::Capitol.cover().len());
        // Winning here wins the stage, once.
        clear(&mut g);
        g.enter(Phase::Boss, 0);
        run(&mut g, 2);
        assert_eq!(phase(&g), Phase::Won);
        assert_eq!(g.s.players[0].run.stages, 1 << n);
    }
    #[test]
    fn the_capitol_is_full_of_zombies_and_colfax_of_everyone() {
        for (at, level, least) in [
            (8, Level::Capitol, 7),
            (
                CAMPAIGN.iter().position(|l| *l == Level::Colfax).unwrap(),
                Level::Colfax,
                5,
            ),
        ] {
            let (mut g, ids) = squad(1);
            open(&mut g, ids[0], (at, level));
            g.s.players[0].safe = 60 * HZ;
            run(&mut g, 16 * HZ);
            let names: Vec<_> = g.s.players.iter().map(|p| p.name.clone()).collect();
            assert!(g.foes() >= least, "{level:?}: {names:?}");
            for p in
                g.s.players
                    .iter()
                    .filter(|p| matches!(p.role, Role::Minion(_)))
            {
                assert_eq!(p.name, breed(p.role, p.id).1);
            }
        }
    }
    #[test]
    fn eight_is_a_full_squad() {
        let (mut g, _) = squad(SQUAD);
        assert!(g.enlist("Ninth").is_none());
        assert!(g.s.players.iter().all(|p| p.team == 0));
    }
    /// Win the stage the squad is on `seconds` after it began.
    fn win(g: &mut Game, seconds: u32) {
        let c = g.s.coop.as_ref().unwrap();
        let (host, at) = (c.host, g.s.tick + seconds * HZ);
        g.begin(host);
        g.enter(Phase::Boss, 0);
        while g.s.tick + 1 < at {
            // Nobody else should turn up, and nobody should fall.
            g.s.coop.as_mut().unwrap().until = at + 1;
            run(g, 1);
        }
        g.s.players.retain(|p| !p.bot);
        g.s.coop.as_mut().unwrap().until = 0;
        run(g, 1);
        assert_eq!(phase(g), Phase::Won);
    }
    #[test]
    fn points_add_up_over_the_campaign_and_start_again_after_it() {
        let (mut g, ids) = squad(1);
        win(&mut g, 100);
        let me = |g: &Game, id| g.s.players.iter().find(|p| p.id == id).unwrap().run;
        assert_eq!((me(&g, ids[0]).points, me(&g, ids[0]).time), (6000, 100));
        run(&mut g, 10 * HZ);
        assert_eq!((phase(&g), me(&g, ids[0]).points), (Phase::Gather, 6000));
        // Going back to a stage earns nothing more.
        g.travel(ids[0], 0);
        win(&mut g, 5);
        assert_eq!((me(&g, ids[0]).points, me(&g, ids[0]).latest), (6000, 0));
        run(&mut g, 10 * HZ);
        // Skipping to the end leaves out what was skipped.
        g.travel(ids[0], CAMPAIGN.len() - 1);
        g.s.players[0].kills = 7;
        g.s.players[0].deaths = 2;
        win(&mut g, 20);
        let end = me(&g, ids[0]);
        assert_eq!((end.latest, end.stages.count_ones()), (5800 + 140 + 500, 2));
        assert_eq!((end.kills, end.deaths, end.time), (7, 2, 120));
        let away = g.s.players[0].clone();
        run(&mut g, FINALE - HZ);
        assert_eq!(phase(&g), Phase::Won, "time to read the score");
        run(&mut g, HZ);
        assert_eq!((phase(&g), me(&g, ids[0])), (Phase::Gather, Run::default()));
        // Whoever comes back after the end begins again too.
        g.s.players.clear();
        g.restore(away, false);
        assert_eq!(me(&g, ids[0]), Run::default());
    }
    #[test]
    fn points_need_half_a_stage_and_kills_stop_counting_after_ten_minutes() {
        let (mut g, ids) = squad(1);
        g.begin(ids[0]);
        g.s.tick += 100 * HZ;
        let late = g.enlist("Late").unwrap();
        g.s.tick += 40 * HZ;
        g.tally();
        let points = |g: &Game, id| g.s.players.iter().find(|p| p.id == id).unwrap().run.points;
        assert_eq!((points(&g, ids[0]), points(&g, late)), (5600, 0));

        let (mut g, ids) = squad(1);
        g.begin(ids[0]);
        g.s.players[0].kills = 30;
        g.s.tick = PAR * HZ - 1;
        run(&mut g, 2);
        g.s.players[0].kills = 90;
        g.tally();
        assert_eq!(points(&g, ids[0]), 600 + 1000);
    }
    /// Every stage, from the first wave to the next stage's waiting room.
    #[test]
    fn every_stage_runs_to_victory_and_leads_to_the_next() {
        std::thread::scope(|s| {
            for n in 0..CAMPAIGN.len() {
                s.spawn(move || play_through(n));
            }
        });
    }
    fn play_through(n: usize) {
        {
            let (mut g, ids) = squad(1);
            g.travel(ids[0], n);
            assert_eq!(g.s.level, CAMPAIGN[n]);
            g.begin(ids[0]);
            let mut seen = vec![];
            let (mut elite, mut attacks) = (vec![], vec![]);
            for _ in 0..460 {
                // Walk to whatever has to be held or collected.
                let goal =
                    g.s.players
                        .iter()
                        .find(|p| p.role.is_target() && p.dead == 0);
                if let Some(at) = goal.map(|p| p.p) {
                    let me = g.s.players.iter_mut().find(|p| !p.bot).unwrap();
                    me.p = at;
                }
                for _ in 0..HZ {
                    run(&mut g, 1);
                    let boss = phase(&g) == Phase::Boss;
                    let theirs = g.s.shots.iter().filter(|b| b.team == 1).count();
                    if boss && theirs > 0 && !attacks.contains(&g.s.level) {
                        attacks.push(g.s.level);
                    }
                    assert!(g.s.players.len() < 60, "{:?} floods the map", CAMPAIGN[n]);
                    assert!(g.s.shots.len() < 200, "{:?} too many shots", CAMPAIGN[n]);
                    for p in &g.s.players {
                        assert!(p.p.len().is_finite() && p.p.len() < g.s.half().len() + 10.);
                    }
                }
                if g.count(|r| matches!(r, Role::Elite(_))) > 0 && !elite.contains(&g.s.level) {
                    elite.push(g.s.level);
                }
                let now = (phase(&g), g.s.coop.as_ref().unwrap().wave);
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
                // Give the boss time to perform.
                let c = g.s.coop.as_ref().unwrap();
                let smash = stage(g.s.level).goal == Goal::Smash;
                match c.phase {
                    Phase::Objective if !smash => {}
                    Phase::Boss if g.s.tick < c.since + 25 * HZ => {}
                    _ => clear(&mut g),
                }
                if now.0 == Phase::Gather {
                    break;
                }
            }
            use Phase::*;
            let parts: Vec<_> = places().filter(|p| p.0 == n).map(|p| p.1).collect();
            let mut want = vec![];
            for &part in &parts {
                want.extend((stage(part).first..=WAVES).map(|w| (Wave, w)));
                want.extend([(Objective, 3), (Boss, 3)]);
                want.push((
                    if stage(part).then.is_some() {
                        Moving
                    } else {
                        Won
                    },
                    3,
                ));
            }
            want.push((Gather, 0));
            assert_eq!(seen, want, "{parts:?}");
            assert_eq!(elite, parts, "each part has a leader");
            assert_eq!(attacks, parts, "each boss attacks");
            assert_eq!(g.s.level, CAMPAIGN[(n + 1) % CAMPAIGN.len()]);
            assert_eq!(g.s.players.len(), 1);
        }
    }
    /// Saves what players see at the best moments of a stage, for taking pictures.
    /// STAGE=casa_bonita SCENES=/some/folder cargo test -p rumble-server scenes -- --ignored
    #[test]
    #[ignore]
    fn scenes() {
        let want = std::env::var("STAGE").unwrap_or_default().replace('_', "");
        let dir = std::env::var("SCENES").unwrap();
        for (n, level) in places() {
            let name = format!("{level:?}").to_lowercase();
            if !name.contains(&want) {
                continue;
            }
            let (mut g, ids) = squad(2);
            open(&mut g, ids[0], (n, level));
            let save = |g: &mut Game, tag: &str, star: Option<V>| {
                if let Some(at) = star {
                    // Below and beside the star of the picture on screen.
                    for (id, off) in ids.iter().zip([V(2.4, 4.2), V(-2.6, 3.4)]) {
                        let spot = g.clearing(at + off, false).unwrap_or(at + off);
                        let p = g.s.players.iter_mut().find(|p| p.id == *id).unwrap();
                        (p.p, p.height) = (spot, 0.);
                        p.dir = (at - spot).unit();
                    }
                }
                let text = serde_json::to_string(&g.s).unwrap();
                std::fs::write(format!("{dir}/{name}-{tag}.json"), text).unwrap();
            };
            let here = stage(level);
            let (mut shots, mut met, mut last) = (0, 0, Phase::Gather);
            for _ in 0..400 * HZ {
                run(&mut g, 1);
                let (c, now) = (g.s.coop.clone().unwrap(), phase(&g));
                if now != last {
                    (last, met) = (now, 0);
                }
                met += 1;
                let find = |g: &Game, f: fn(Role) -> bool| {
                    g.s.players
                        .iter()
                        .find(|p| f(p.role) && p.dead == 0)
                        .map(|p| p.p)
                };
                match now {
                    Phase::Wave => {
                        let elite = find(&g, |r| matches!(r, Role::Elite(_)));
                        if c.wave == here.first && met == 12 * HZ {
                            let near = g.s.players.iter().find(|p| p.bot).map(|p| p.p);
                            save(&mut g, "wave", near);
                            clear(&mut g);
                        } else if elite.is_some() {
                            run(&mut g, 2 * HZ);
                            let elite = find(&g, |r| matches!(r, Role::Elite(_)));
                            save(&mut g, "elite", elite);
                            clear(&mut g);
                        } else if (c.wave > here.first || met > 13 * HZ) && g.s.tick % HZ == 0 {
                            clear(&mut g);
                        }
                    }
                    Phase::Objective if met == 4 * HZ => {
                        let at = find(&g, Role::is_target);
                        save(&mut g, "target", at);
                        let goal = stage(g.s.level).goal;
                        for p in &mut g.s.players {
                            if p.bot && (goal == Goal::Smash || p.role.is_target()) {
                                p.dead = RESPAWN;
                            }
                        }
                    }
                    Phase::Boss => {
                        // The busiest moments, a few seconds apart.
                        let busy = g.s.shots.iter().filter(|b| {
                            b.team == 1 && matches!(b.kind, SHOCKWAVE | LOB | STRIKE | BEAM)
                        });
                        if met > (4 + shots * 5) * HZ && busy.count() > 0 && shots < 5 {
                            shots += 1;
                            if shots == 4 {
                                for p in g.s.players.iter_mut().filter(|p| p.role.is_boss()) {
                                    p.hp = p.max * 2 / 5;
                                }
                            }
                            let at = find(&g, Role::is_boss);
                            save(&mut g, &format!("boss{shots}"), at);
                        }
                        if shots == 5 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            assert_eq!(shots, 5, "{name}: the boss needs attacks to photograph");
        }
    }
    /// Prints how a squad that never dodges does. Not a check, a tool for tuning:
    /// STAGE=casa_bonita cargo test --release -p rumble-server balance -- --ignored --nocapture
    #[test]
    #[ignore]
    fn balance() {
        let want = std::env::var("STAGE").unwrap_or_default().replace('_', "");
        for (n, level) in places() {
            let name = format!("{level:?}").to_lowercase();
            if !name.contains(&want) {
                continue;
            }
            for players in [1, 2, 4, 8] {
                for seed in 1..=5u32 {
                    let (mut g, ids) = squad(players);
                    g.seed = seed * 7919;
                    open(&mut g, ids[0], (n, level));
                    let mut log = String::new();
                    let mut last = (Phase::Gather, 0);
                    for t in 0..12 * MINUTE {
                        for id in &ids {
                            let i = g.s.players.iter().position(|p| p.id == *id).unwrap();
                            let mut c = g.ai(i);
                            let goal =
                                g.s.players
                                    .iter()
                                    .find(|p| p.role.is_target() && p.dead == 0);
                            if let Some(at) = goal.map(|p| p.p) {
                                // Straight there, with a step aside now and then to get round things.
                                let aside = [0., 0., 1.3, 0., -1.3][t as usize / 25 % 5];
                                c.mv = (at - g.s.players[i].p).rot(aside);
                            }
                            g.input(*id, c);
                        }
                        g.tick();
                        let c = g.s.coop.as_ref().unwrap();
                        if (c.phase, c.wave) != last {
                            last = (c.phase, c.wave);
                            log += &format!("{:?}{}@{}s ", c.phase, c.wave, t / HZ);
                        }
                        if matches!(c.phase, Phase::Won | Phase::Moving) {
                            break;
                        }
                    }
                    let deaths: u32 = g.s.players.iter().map(|p| p.deaths).sum();
                    println!("{name} players {players}: {log} deaths {deaths}");
                }
            }
        }
    }
    #[test]
    fn targets_to_hold_or_collect_cannot_be_shot() {
        for (n, &level) in CAMPAIGN.iter().enumerate() {
            if stage(level).goal == Goal::Smash {
                continue;
            }
            let (mut g, ids) = squad(1);
            g.travel(ids[0], n);
            g.begin(ids[0]);
            for _ in 0..200 * HZ {
                if phase(&g) == Phase::Objective {
                    break;
                }
                clear(&mut g);
                run(&mut g, 1);
            }
            for _ in 0..4 * HZ {
                for i in 0..g.s.players.len() {
                    if g.s.players[i].role.is_target() {
                        // Nobody collects while down, so only the shots could finish it.
                        g.s.players[0].down = LAST_STAND;
                        g.damage(i, ids[0], 0, 999, false, V(1., 0.), 2);
                        assert_eq!(g.s.players[i].dead, 0, "{level:?}");
                    }
                }
                run(&mut g, 1);
            }
        }
    }
    #[test]
    fn scripted_enemies_can_strike_up_close_more_than_once() {
        let (mut g, _) = squad(1);
        let scripted = stage(Level::RedRocks).boss;
        assert!(scripted.scripted);
        let i = g.send_in(Role::Boss(Level::RedRocks), "Foe", V(9., 0.), 0.);
        g.s.players[i].cooldown = 3;
        for _ in 0..3 {
            g.direct();
        }
        assert_eq!(g.s.players[i].cooldown, 0);
    }
    #[test]
    fn a_strike_hits_inside_only_and_slows() {
        let (mut g, _) = squad(3);
        for (i, x) in [0., 2., 6.].into_iter().enumerate() {
            let p = &mut g.s.players[i];
            (p.p, p.safe, p.armor) = (V(x, 0.), 0, 0);
        }
        g.s.players[1].height = 3.;
        let i = g.send_in(Role::Soldier, "Foe", V(20., 0.), 0.);
        let shot = g.mark(i, V(0., 0.), 3., 25, 1);
        (shot.chill, shot.reach) = (30, 1.);
        let shot = *shot;
        g.strike(shot);
        let hp: Vec<_> = g.s.players[..3].iter().map(|p| (p.hp, p.slow)).collect();
        assert_eq!(hp, [(75, 30), (100, 0), (100, 0)]);
        let shot = *g.lane(i, V(-9., 0.), V(9., 0.), 1., 25, 1);
        g.strike(shot);
        let hp: Vec<_> = g.s.players[..3].iter().map(|p| p.hp).collect();
        assert_eq!(hp, [50, 75, 75]);
    }
    #[test]
    fn the_fallen_get_up_where_they_fell_and_the_stage_goes_on() {
        for n in [1, 2] {
            let (mut g, ids) = squad(n);
            g.begin(ids[0]);
            g.s.players[0].safe = 0;
            g.damage(0, 99, 1, 900, false, V(1., 0.), 4);
            let p = &g.s.players[0];
            assert!(p.down > 0 && p.dead == 0, "down first, whatever the blow");
            // Everyone falls at the boss, who has already taken a beating.
            g.enter(Phase::Boss, 0);
            g.s.coop.as_mut().unwrap().wave = WAVES;
            let boss = g.send_in(Role::Boss(g.s.level), "DJ", V(0., -17. * SCALE), 1.18);
            g.s.players[boss].hp -= 500;
            let (boss, hp) = (g.s.players[boss].id, g.s.players[boss].hp);
            let find = |g: &Game, id| g.s.players.iter().find(|p| p.id == id).cloned().unwrap();
            let mut fell = vec![];
            for (k, id) in ids.iter().enumerate() {
                let i = g.s.players.iter().position(|p| p.id == *id).unwrap();
                let at = g.clearing(V(k as f32 * 6., 6.), false).unwrap();
                g.s.players[i].p = at;
                g.s.players[i].ammo[4] = 0;
                g.s.players[i].medkits = 2;
                g.kill(i, 99);
                fell.push(at);
            }
            for _ in 0..RESPAWN - 1 {
                g.tick();
                assert_eq!(phase(&g), Phase::Boss);
                assert!(ids.iter().all(|&id| find(&g, id).dead > 0));
            }
            g.tick();
            for (&id, at) in ids.iter().zip(fell) {
                let p = find(&g, id);
                assert_eq!((p.dead, p.hp, p.power, p.deaths), (0, 100, FRESH, 1));
                assert!((p.p - at).len() < 0.01, "back on the same spot");
                assert_eq!((p.ammo[4], p.medkits), (0, 2), "with the same gear");
            }
            assert_eq!(phase(&g), Phase::Boss);
            assert_eq!(find(&g, boss).hp, hp, "the boss keeps its wounds");
            assert_eq!(g.s.coop.as_ref().unwrap().wave, WAVES);
        }
    }
    #[test]
    fn a_shockwave_hits_once_and_misses_whoever_jumps() {
        let (mut g, _) = squad(2);
        for (i, h) in [0., 2.].into_iter().enumerate() {
            let p = &mut g.s.players[i];
            (p.p, p.height, p.safe, p.armor) = (V(10. + i as f32, 0.), h, 0, 0);
        }
        g.s.shots.push(Shot {
            p: V(0., 0.),
            end: V(0., 0.),
            start_h: 0.,
            end_h: 0.,
            kind: SHOCKWAVE,
            time: SHOCKWAVE_TICKS,
            owner: 99,
            team: 1,
            ..Default::default()
        });
        for left in (1..SHOCKWAVE_TICKS).rev() {
            g.s.shots[0].time = left;
            g.ripple();
        }
        assert_eq!(g.s.players[0].hp, 70);
        assert_eq!(g.s.players[1].hp, 100);
    }
    #[test]
    fn cover_shelters_from_the_dj() {
        let (mut g, _) = squad(3);
        assert_eq!(g.s.level, Level::RedRocks);
        let from = V(0., -17. * SCALE);
        // Behind a bench, in the open aisle, and right in front of the stage.
        let bench = V(12., -1.) * SCALE;
        let way = (bench - from).unit();
        let spots = [bench + way * 3., V(-1., 5.) * SCALE, V(0., -8.) * SCALE];
        for (p, at) in g.s.players.iter_mut().zip(spots) {
            (p.p, p.height, p.safe, p.armor) = (at, 0., 0, 0);
        }
        let i = g.send_in(Role::Boss(Level::RedRocks), "DJ", from, 1.18);
        g.pulse(i);
        for left in (0..SHOCKWAVE_TICKS).rev() {
            g.s.shots[0].time = left;
            g.ripple();
        }
        let hp: Vec<_> = g.s.players[..3].iter().map(|p| p.hp).collect();
        assert_eq!(hp, [100, 70, 70]);
    }
    #[test]
    fn more_players_meet_a_bigger_crowd() {
        assert_eq!((crowd(12, 1), crowd(12, 8)), (12, 33));
        assert_eq!((tough(3000, 1), tough(3000, 8)), (3000, 18750));
    }
    #[test]
    fn enemies_go_for_the_wounded_but_prefer_who_stands() {
        for melee in [false, true] {
            let (mut g, ids) = squad(2);
            g.begin(ids[0]);
            let role = if melee {
                Role::Minion(
                    CAMPAIGN
                        .into_iter()
                        .find(|&l| stage(l).minion.melee > 0)
                        .unwrap(),
                )
            } else {
                Role::Soldier
            };
            g.walls.clear();
            let i = g.send_in(role, "Foe", V(0., 0.), 0.);
            for (j, p) in g.s.players[..2].iter_mut().enumerate() {
                (p.p, p.safe, p.armor) = (V(0., if j == 0 { 5. } else { -9. }), 0, 0);
            }
            let towards = |g: &mut Game| {
                (0..60)
                    .map(|_| {
                        g.s.tick += 1;
                        g.ai(i).aim.1
                    })
                    .sum::<f32>()
            };
            assert!(towards(&mut g) > 0., "the closer one");
            (g.s.players[0].down, g.s.players[0].hp) = (LAST_STAND, 35);
            assert!(towards(&mut g) < 0., "the one who stands");
            g.s.players[1].down = LAST_STAND;
            assert!(towards(&mut g) > 0., "the closer of two wounded");
            if melee {
                g.s.players[i].p = g.s.players[0].p;
                g.chop();
                assert!(g.s.players[0].hp < 35);
            }
        }
    }
}
