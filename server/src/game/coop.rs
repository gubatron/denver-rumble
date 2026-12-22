// The campaign script: waves, the speakers and the boss.
use super::*;

/// How much one more player adds to the crowd, and to anything with a health bar.
fn crowd(base: u32, squad: usize) -> u32 {
    (base as f32 * (1. + 0.25 * (squad.max(1) - 1) as f32)).round() as u32
}
fn tough(base: i32, squad: usize) -> i32 {
    base + base * 3 / 4 * (squad.max(1) as i32 - 1)
}
const WAVE_SIZE: [u32; WAVES as usize] = [6, 9, 12];
/// Centre stage, in front of the mural.
const DECK: V = V(0., -17. * SCALE);
const NAMES: [&str; 12] = [
    "Comrade",
    "Tankie",
    "Commissar",
    "Vanguard",
    "Agitator",
    "Organizer",
    "Trust-Fund",
    "Podcaster",
    "Useful-Idiot",
    "Grad-Student",
    "Manifesto",
    "Barista",
];
impl Game {
    /// A campaign nobody has joined yet.
    pub fn campaign(code: &str) -> Self {
        let mut g = Self::with_level(0, Level::RedRocks);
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
        self.news(format!("{name} joined"));
        self.s
            .players
            .push(soldier(self.s.level, id, 0, false, name));
        Some(id)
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
            self.wave(1);
        }
    }
    fn enter(&mut self, phase: Phase, pause: u32) {
        let tick = self.s.tick;
        if let Some(c) = &mut self.s.coop {
            c.phase = phase;
            c.queued = 0;
            c.since = tick;
            c.until = tick + pause;
        }
    }
    fn wave(&mut self, n: u32) {
        self.enter(Phase::Wave, 3 * HZ);
        let size = crowd(WAVE_SIZE[n as usize - 1], self.s.humans());
        let c = self.s.coop.as_mut().unwrap();
        c.wave = n;
        c.queued = size;
    }
    fn foes(&self) -> usize {
        let live = |p: &&Player| p.team == 1 && p.dead == 0;
        self.s.players.iter().filter(live).count()
    }
    fn alive_as(&self, role: Role) -> usize {
        let live = |p: &&Player| p.role == role && p.dead == 0;
        self.s.players.iter().filter(live).count()
    }
    /// Open ground away from every player.
    fn doorway(&mut self) -> V {
        let mut best = (-1., V(X * 0.9, 0.));
        for _ in 0..12 {
            let p = V(
                (self.rng() * 2. - 1.) * X * 0.92,
                (self.rng() * 2. - 1.) * Z * 0.9,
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
    fn send_in(&mut self, role: Role, name: &str, hp: i32, p: V, height: f32) {
        self.seq += 1;
        let id = self.seq;
        let mut foe = soldier(self.s.level, id, 1, true, name.into());
        foe.role = role;
        foe.p = p;
        foe.height = height;
        foe.max = hp;
        foe.hp = hp;
        foe.armor = 0;
        foe.safe = 0;
        // Plenty of rounds. One in four brings a shotgun for close work.
        foe.ammo = [0, 0, MAGS[2], 0, 0, 0, 0];
        foe.reserve = [0, 0, 999, 0, 0, 0, 0];
        if id % 4 == 0 {
            foe.ammo[3] = MAGS[3];
            foe.reserve[3] = 999;
        }
        self.s.players.push(foe);
    }
    fn grunt(&mut self) {
        let p = self.doorway();
        let name = NAMES[self.seq as usize % NAMES.len()];
        self.send_in(Role::Soldier, name, 70, p, 0.);
    }
    /// What an enemy drops: always some ammo now and then, sometimes a medkit.
    pub(super) fn reward(&mut self, i: usize) {
        let v = &self.s.players[i];
        if !v.bot {
            return;
        }
        let (p, role, end) = (v.p, v.role, v.p);
        if role == Role::Speaker {
            self.s.shots.push(Shot {
                p: V(5., 0.),
                end,
                start_h: 0.,
                end_h: 0.6,
                kind: 7,
                time: 14,
                owner: v.id,
                team: 1,
            });
        }
        let special = role != Role::Soldier;
        if !special && self.rng() > 0.4 {
            return;
        }
        let mut bag = Bag::default();
        bag.packs[2] = 1;
        let extra = 3 + (self.rng() * 3.) as usize;
        bag.packs[extra.min(5)] = 1;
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
            if p.role.scripted() && p.dead > 1 {
                p.dead -= 1;
            }
        }
        self.s.players.retain(|p| !(p.bot && p.dead == 1));
        self.chop();
        self.ripple();
        let c = self.s.coop.clone().unwrap();
        let tick = self.s.tick;
        let squad = self.s.humans();
        let fighting = matches!(c.phase, Phase::Wave | Phase::Speakers | Phase::Boss);
        if fighting && self.s.players.iter().all(|p| p.bot || p.dead > 0) {
            self.enter(Phase::Lost, 7 * HZ);
            return;
        }
        if tick < c.until {
            return;
        }
        // A few at a time, or one player would face a firing squad.
        let room = 3 + squad * 5 / 4;
        let arrivals = |g: &mut Self, every: u32, most: usize| {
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
                    // The last wave is led by the ghost of the place.
                    if c.wave == WAVES && c.queued == crowd(WAVE_SIZE[2], squad) / 2 {
                        let p = self.doorway();
                        self.send_in(Role::HatchetLady, "Hatchet Lady", tough(500, squad), p, 0.);
                        self.news("The Hatchet Lady rides".into());
                        self.s.coop.as_mut().unwrap().queued -= 1;
                    } else if arrivals(self, 20, room) {
                        self.s.coop.as_mut().unwrap().queued -= 1;
                    }
                } else if self.foes() == 0 {
                    if c.wave < WAVES {
                        self.wave(c.wave + 1);
                    } else {
                        self.enter(Phase::Speakers, 2 * HZ);
                        for spot in [V(-19., 9.), V(1., 14.), V(20., 9.)] {
                            let at = spot * SCALE;
                            let p = self.clearing(at, false).unwrap_or(at);
                            self.send_in(Role::Speaker, "Speaker", tough(600, squad), p, 0.);
                        }
                    }
                }
            }
            Phase::Speakers => {
                let left = self.alive_as(Role::Speaker);
                if left == 0 {
                    self.enter(Phase::Boss, 3 * HZ);
                    let deck = roof_height(10);
                    self.send_in(Role::DjMarx, "DJ Marx", tough(3000, squad), DECK, deck);
                } else {
                    arrivals(self, 75, left + 1 + squad);
                }
            }
            Phase::Boss => {
                if self.alive_as(Role::DjMarx) == 0 {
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
                    self.enter(Phase::Won, 20 * HZ);
                    return;
                }
                self.perform(tick - c.until);
                arrivals(self, 110, 2 + squad);
            }
            Phase::Won => self.reset(),
            Phase::Lost => {
                self.reset();
                self.wave(1);
            }
        }
    }
    /// DJ Marx paces the stage, throws records and drops the bass.
    fn perform(&mut self, beat: u32) {
        let Some(i) = self.s.players.iter().position(|p| p.role == Role::DjMarx) else {
            return;
        };
        let mut marks: Vec<V> = self
            .s
            .players
            .iter()
            .filter(|p| !p.bot && p.dead == 0 && p.down == 0)
            .map(|p| p.p)
            .collect();
        let a = &mut self.s.players[i];
        let was = a.p;
        a.p = DECK + V((beat as f32 / HZ as f32 * 0.7).sin() * 7. * SCALE, 0.);
        a.moving = (a.p - was).len() > 0.001;
        let near = marks
            .iter()
            .min_by(|x, y| (**x - a.p).len().total_cmp(&(**y - a.p).len()));
        a.dir = near.map_or(V(0., 1.), |&q| (q - a.p).unit());
        let angry = a.hp < a.full() / 2;
        let shot = Shot {
            p: a.p,
            end: a.p,
            start_h: a.height,
            end_h: 0.,
            kind: SHOCKWAVE,
            time: SHOCKWAVE_TICKS,
            owner: a.id,
            team: 1,
        };
        if beat % if angry { 85 } else { 130 } == 60 {
            self.s.shots.push(shot);
        }
        if beat % if angry { 45 } else { 70 } == 20 {
            for _ in 0..1 + self.s.humans() / 3 {
                if marks.is_empty() {
                    break;
                }
                let n = (self.rng() * marks.len() as f32) as usize % marks.len();
                let wide = V(self.rng() - 0.5, self.rng() - 0.5) * 3.;
                let end = (marks.swap_remove(n) + wide).bounded(false);
                self.s.shots.push(Shot {
                    end,
                    end_h: surface(&self.walls, end),
                    kind: RECORD,
                    time: RECORD_TICKS,
                    ..shot
                });
            }
        }
    }
    /// A shockwave hits whoever is on the ground as it passes.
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
                if p.team == 0 && p.down == 0 && p.height < HOP && d > was && d <= now {
                    self.damage(i, b.owner, 1, 30, false, away, 0);
                }
            }
        }
    }
    /// The Hatchet Lady needs no gun.
    fn chop(&mut self) {
        for i in 0..self.s.players.len() {
            let a = &self.s.players[i];
            if a.role != Role::HatchetLady || a.dead > 0 || a.cooldown > 0 {
                continue;
            }
            let (p, id, h) = (a.p, a.id, a.height);
            let hit = self.s.players.iter().position(|t| {
                t.team == 0
                    && t.dead == 0
                    && t.down == 0
                    && (t.p - p).len() < 1.7
                    && (t.height - h).abs() < 1.2
            });
            if let Some(j) = hit {
                self.s.players[i].cooldown = HZ;
                let push = self.s.players[j].p - p;
                self.damage(j, id, 1, 35, false, push, 2);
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
    fn eight_is_a_full_squad() {
        let (mut g, _) = squad(SQUAD);
        assert!(g.enlist("Ninth").is_none());
        assert!(g.s.players.iter().all(|p| p.team == 0));
    }
    #[test]
    fn the_stage_runs_from_waves_to_victory_and_back() {
        let (mut g, ids) = squad(1);
        g.begin(ids[0]);
        let mut seen = vec![];
        let mut lady = false;
        let mut records = 0;
        for _ in 0..200 {
            run(&mut g, HZ);
            lady |= g.alive_as(Role::HatchetLady) > 0;
            records += g.s.shots.iter().filter(|b| b.kind == RECORD).count();
            let now = (phase(&g), g.s.coop.as_ref().unwrap().wave);
            if seen.last() != Some(&now) {
                seen.push(now);
            }
            // Give the boss time to perform.
            let c = g.s.coop.as_ref().unwrap();
            if c.phase != Phase::Boss || g.s.tick > c.since + 12 * HZ {
                clear(&mut g);
            }
            if seen.len() > 6 {
                break;
            }
        }
        use Phase::*;
        assert_eq!(
            seen,
            [
                (Wave, 1),
                (Wave, 2),
                (Wave, 3),
                (Speakers, 3),
                (Boss, 3),
                (Won, 3),
                (Gather, 0)
            ]
        );
        assert!(lady && records > 0);
        assert_eq!(g.s.players.len(), 1);
    }
    #[test]
    fn nobody_is_out_until_the_whole_squad_is() {
        let (mut g, ids) = squad(2);
        g.begin(ids[0]);
        g.s.players[0].safe = 0;
        g.damage(0, 99, 1, 900, false, V(1., 0.), 4);
        let p = &g.s.players[0];
        assert!(p.down > 0 && p.dead == 0, "down first, whatever the blow");
        g.kill(0, 99);
        run(&mut g, RESPAWN + 5);
        assert_eq!(phase(&g), Phase::Wave);
        assert!(g.s.players[0].dead > 0, "sits out a while");
        run(&mut g, SIT_OUT + 5);
        assert_eq!(g.s.players.iter().find(|p| p.id == ids[0]).unwrap().dead, 0);
        for id in &ids {
            let i = g.s.players.iter().position(|p| p.id == *id).unwrap();
            g.kill(i, 99);
        }
        g.tick();
        assert_eq!(phase(&g), Phase::Lost);
        run(&mut g, 8 * HZ);
        let c = g.s.coop.as_ref().unwrap();
        assert_eq!((c.phase, c.wave), (Phase::Wave, 1), "the stage restarts");
        assert_eq!(c.code, "BEAR");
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
        });
        for left in (1..SHOCKWAVE_TICKS).rev() {
            g.s.shots[0].time = left;
            g.ripple();
        }
        assert_eq!(g.s.players[0].hp, 70);
        assert_eq!(g.s.players[1].hp, 100);
    }
    #[test]
    fn more_players_meet_a_bigger_crowd() {
        assert_eq!((crowd(12, 1), crowd(12, 8)), (12, 33));
        assert_eq!((tough(3000, 1), tough(3000, 8)), (3000, 18750));
    }
}
