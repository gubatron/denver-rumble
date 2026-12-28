//! The champions' signature moves. See `rumble_sim::MOVES`.
use super::*;
use std::f32::consts::{PI, TAU};

const BLAST: f32 = 9.4;
const SEEK: f32 = 20.;
const BELL: f32 = 8.65;
const WORD_RANGE: f32 = 20.;
const WORD: f32 = 1.15;
const CONE: f32 = 0.30;
const CLAW: f32 = 1.45;
/// Lobsters leave in every direction and crawl `SCENT` far. Each bends this much per tick
/// towards the nearest enemy ahead of it, and holds on to the first one it reaches.
const CLAWS: usize = 8;
const BEND: f32 = 0.06;
const SCENT: f32 = 14.;
const BLADE: f32 = 3.;
const REACH: f32 = 26.;
const STREAM: u32 = 3 * HZ;
const FLIGHT_TIME: u32 = 20;
const TOUGH_DAMAGE: i32 = 500;
const SPREAD: u32 = 8;
const HUNT: u32 = 47;
/// How many brains there are, how many heads each one eats, and how much it grows from one.
const BRAINS: usize = 10;
const BITES: u8 = 2;
const GROWTH: f32 = 1.35;
/// What one brain does to somebody whose head does not come off. All of them can bite the same one.
const GNAW: i32 = 120;
const CHASE: f32 = 11. / HZ as f32;
const FAN: f32 = 0.34;
const BOW: f32 = 5.;
/// Two dozen bots at full pace would drown everything else. They charge this many
/// times slower with time, and with kills.
pub(super) const BOT_PACE: u32 = 10;
pub(super) const BOT_KILLS: u32 = 4;

pub(super) fn start(p: &mut Player) {
    p.energy = 0;
    let most = CHARGE / 2;
    let share = match p.hero {
        0 => 0,
        // Bots start apart, so that they do not all go off together.
        _ if p.bot => most * (p.id % 7) / 7,
        _ => most,
    };
    gain(p, share);
}

pub(super) fn gain(p: &mut Player, ticks: u32) {
    p.energy = CHARGE.min(p.energy + ticks);
    p.charge = (p.energy * READY as u32 / CHARGE) as u8;
}

pub(super) fn eligible(p: &Player, coop: Option<&Coop>) -> bool {
    p.hero != 0
        && p.dead == 0
        && p.down == 0
        && !p.aboard
        && !p.chute
        && coop.is_none_or(|c| !p.bot && !matches!(c.phase, Phase::Gather | Phase::Won))
}

fn vulnerable(p: &Player, owner: u32, team: usize, hill: bool) -> bool {
    p.opponent(owner, team, hill) && p.safe == 0 && p.power == 0 && !p.bulletproof()
}

fn square(v: V) -> f32 {
    v.dot(v)
}

fn landing(p: V, aim: V) -> V {
    let d = aim - p;
    if square(d) > REACH * REACH {
        p + d.unit() * REACH
    } else {
        aim
    }
}

// A bowed path with the second half tethered to the thrower's current position.
fn arc(origin: V, dir: V, home: V, t: f32) -> V {
    let forward = (PI * t).sin() * REACH;
    let side = (TAU * t).sin() * BOW;
    origin + dir * forward + V(-dir.1, dir.0) * side + (home - origin) * t
}

/// The hit list belongs to a cast, not a projectile. IDs survive roster changes.
pub(super) struct Cast {
    base: Shot,
    dir: V,
    home: V,
    pieces: Vec<Shot>,
    hit: Vec<u32>,
    targets: [u32; BRAINS],
    eaten: [u8; BRAINS],
    /// Where each lobster is heading.
    ways: [V; CLAWS],
    // Cache each target's roster slot, checking its ID in case someone left.
    slots: [usize; BRAINS],
}

impl Game {
    pub(super) fn cast(&mut self, i: usize, aim: V) {
        let a = &mut self.s.players[i];
        let kind = MOVE + a.hero;
        let (span, size, count) = match kind {
            ROCKET => (DESCENT + WRECKAGE, BLAST, 1),
            BRAIN => (SPREAD + HUNT, 1.15, BRAINS),
            KETTLEBELL => (3 * HZ, BELL, 1),
            FACT => (STREAM + FLIGHT_TIME - 2, WORD, 0),
            LOBSTER => (55, CLAW, CLAWS),
            AFUERA => (70, BLADE, 1),
            _ => return,
        };
        a.safe = 0;
        a.energy = 0;
        a.charge = 0;
        a.act = span;
        if (aim - a.p).len() > 0.01 {
            a.dir = (aim - a.p).unit();
        }
        let base = Shot {
            p: a.p,
            end: a.p,
            start_h: a.height,
            end_h: a.height,
            owner: a.id,
            team: a.team,
            kind,
            span,
            time: span,
            size,
            ..Default::default()
        };
        let mut pieces = Vec::with_capacity(if kind == FACT {
            (FLIGHT_TIME / 2) as usize
        } else {
            count
        });
        for style in 0..count as u32 {
            let mut b = Shot { style, ..base };
            match kind {
                ROCKET => {
                    b.end = landing(a.p, aim);
                    b.end_h = surface(&self.walls, b.end);
                    b.after = WRECKAGE;
                }
                LOBSTER => {
                    b.p = a.p + a.dir.rot(TAU * style as f32 / CLAWS as f32) * CLAW;
                    b.end = b.p;
                }
                _ => {}
            }
            pieces.push(b);
        }
        self.casts.push(Cast {
            base,
            dir: a.dir,
            home: a.p,
            pieces,
            hit: Vec::new(),
            targets: [0; BRAINS],
            eaten: [0; BRAINS],
            ways: std::array::from_fn(|i| a.dir.rot(TAU * i as f32 / CLAWS as f32)),
            slots: [0; BRAINS],
        });
        let line = format!("{}: {}", a.name, MOVES[a.hero as usize - 1].name);
        self.news(line);
    }

    pub(super) fn advance_moves(&mut self) {
        if self.casts.is_empty() {
            return;
        }
        let mut casts = std::mem::take(&mut self.casts);
        casts.retain_mut(|c| c.advance(self));
        self.casts = casts;
    }

    pub(super) fn bot_move(&self, i: usize) -> Option<V> {
        let a = &self.s.players[i];
        let kind = MOVE + a.hero;
        let foes = self
            .s
            .players
            .iter()
            .filter(|p| p.opponent(a.id, a.team, self.s.hill));
        let need = foes.clone().take(2).count();
        let targets = foes.filter(|p| p.safe == 0 && p.power == 0);
        if matches!(kind, BRAIN | KETTLEBELL | LOBSTER) {
            let range = match kind {
                BRAIN => SEEK,
                LOBSTER => SCENT,
                _ => BELL,
            };
            return targets
                .filter(|p| square(p.p - a.p) <= range * range)
                .nth(need.saturating_sub(1))
                .map(|p| p.p);
        }
        // Try each group in range, stopping as soon as there are enough victims.
        for t in targets.clone() {
            let delta = t.p - a.p;
            if square(delta) > (REACH + BLAST).powi(2) {
                continue;
            }
            let center = landing(a.p, t.p);
            let mut dir = if delta.len() < 0.01 {
                a.dir
            } else {
                delta.unit()
            };
            if kind == AFUERA {
                // Lead to one side so the outward arc goes through the target.
                let f = (delta.len() / REACH).min(1.);
                dir = dir.rot(-(2. * BOW / REACH * (1. - f * f).sqrt()).atan());
            }
            let catches = |p: &&Player| {
                let v = p.p - a.p;
                let x = v.dot(dir);
                let z = v.dot(V(-dir.1, dir.0)).abs();
                match kind {
                    ROCKET => square(p.p - center) <= BLAST * BLAST,
                    FACT => {
                        x >= 0.
                            && square(v) <= WORD_RANGE * WORD_RANGE
                            && z <= x * CONE.tan() + WORD
                    }
                    AFUERA => {
                        let f = (x / REACH).clamp(0., 1.);
                        let side = 2. * BOW * f * (1. - f * f).sqrt();
                        (-BLADE..=REACH + BLADE).contains(&x) && (z - side).abs() <= BLADE
                    }
                    _ => false,
                }
            };
            if targets.clone().filter(catches).take(need).count() == need {
                return Some(if kind == ROCKET {
                    center
                } else {
                    a.p + dir * REACH
                });
            }
        }
        None
    }
}

impl Cast {
    fn advance(&mut self, g: &mut Game) -> bool {
        let b = self.base;
        let age = b.span - b.time;
        let owner = if matches!(b.kind, KETTLEBELL | FACT | AFUERA) {
            g.s.players
                .iter()
                .find(|p| p.id == b.owner && p.dead == 0 && p.act > 0)
        } else {
            None
        };

        let mut check = true;
        match b.kind {
            ROCKET => {
                check = age == DESCENT;
                if check {
                    g.demolish(&self.pieces[0], BLAST, 500.);
                }
            }
            KETTLEBELL => {
                let Some(a) = owner else { return false };
                let bell = &mut self.pieces[0];
                // Extrapolate one sub-tick from the last actual displacement.
                bell.end = a.p + (a.p - bell.p);
                bell.p = a.p;
                bell.end_h = a.height + (a.height - bell.start_h);
                bell.start_h = a.height;
            }
            FACT => {
                if age < STREAM
                    && age.is_multiple_of(2)
                    && let Some(a) = owner
                {
                    let style = age / 2;
                    let angle = ((style * 5 % 9) as f32 / 4. - 1.) * CONE;
                    self.pieces.push(Shot {
                        p: a.p,
                        end: a.p + a.dir.rot(angle) * (WORD_RANGE / FLIGHT_TIME as f32),
                        start_h: a.height,
                        end_h: a.height,
                        style,
                        span: FLIGHT_TIME,
                        time: FLIGHT_TIME,
                        ..b
                    });
                }
            }
            AFUERA => {
                if let Some(a) = owner {
                    self.home = a.p;
                }
                let saw = &mut self.pieces[0];
                saw.p = saw.end;
                saw.end = arc(b.p, self.dir, self.home, (age + 1) as f32 / b.span as f32);
            }
            LOBSTER => {
                for claw in &mut self.pieces {
                    let way = &mut self.ways[claw.style as usize];
                    claw.p = claw.end;
                    let prey =
                        g.s.players
                            .iter()
                            .filter(|p| {
                                let d = p.p - claw.p;
                                square(d) <= SCENT * SCENT
                                    && d.dot(*way) > 0.6 * d.len()
                                    && vulnerable(p, b.owner, b.team, g.s.hill)
                                    && !self.hit.contains(&p.id)
                            })
                            .min_by(|p, q| square(p.p - claw.p).total_cmp(&square(q.p - claw.p)));
                    if let Some(p) = prey {
                        let d = (p.p - claw.p).unit();
                        let off = (way.0 * d.1 - way.1 * d.0).atan2(way.dot(d));
                        *way = way.rot(off.clamp(-BEND, BEND));
                    }
                    claw.end = claw.p + *way * (SCENT / b.span as f32);
                }
            }
            _ => {}
        }
        if b.kind == BRAIN {
            self.hunt(g, age);
        } else if check {
            self.collide(g);
        }
        for piece in &mut self.pieces {
            g.s.shots.push(*piece);
            piece.time -= 1;
            if b.kind == FACT {
                let velocity = piece.end - piece.p;
                piece.p = piece.end;
                piece.end = piece.p + velocity;
            }
        }
        self.pieces.retain(|p| p.time > 0);
        self.base.time -= 1;
        self.base.time > 0 && !self.pieces.is_empty()
    }

    fn collide(&mut self, g: &mut Game) {
        let b = self.base;
        let center = |piece: &Shot| if b.kind == ROCKET { piece.end } else { piece.p };
        // Bound the whole group first, especially the lobsters.
        let mut lo = V(f32::INFINITY, f32::INFINITY);
        let mut hi = V(f32::NEG_INFINITY, f32::NEG_INFINITY);
        for piece in &self.pieces {
            let q = center(piece);
            lo = V(lo.0.min(q.0), lo.1.min(q.1));
            hi = V(hi.0.max(q.0), hi.1.max(q.1));
        }
        for i in 0..g.s.players.len() {
            let p = &g.s.players[i];
            if p.p.0 < lo.0 - b.size
                || p.p.0 > hi.0 + b.size
                || p.p.1 < lo.1 - b.size
                || p.p.1 > hi.1 + b.size
                || !vulnerable(p, b.owner, b.team, g.s.hill)
                || self.hit.contains(&p.id)
            {
                continue;
            }

            let claws = b.kind == LOBSTER;
            if let Some(piece) = self.pieces.iter_mut().find(|piece| {
                let at = center(piece);
                square(at - p.p) <= b.size * b.size && !(claws && piece.time == 1)
            }) {
                // A lobster that has hold of somebody does not let go for the next one.
                if claws {
                    piece.time = 1;
                }
                self.hit.push(p.id);
                let impact = p.p - center(piece);
                g.damage(i, b.owner, b.team, TOUGH_DAMAGE, false, impact, b.kind);
            }
        }
    }

    fn hunt(&mut self, g: &mut Game, age: u32) {
        for worm in &mut self.pieces {
            worm.p = worm.end;
            worm.start_h = worm.end_h;
            let slot = worm.style as usize;
            if age < SPREAD {
                worm.end = worm.p + self.dir.rot(TAU * slot as f32 / BRAINS as f32) * FAN;
                continue;
            }
            let players = &g.s.players;
            let id = self.targets[slot];
            let cached = self.slots[slot];
            let lock = if id == 0 {
                None
            } else if players.get(cached).is_some_and(|p| p.id == id) {
                Some(cached)
            } else {
                players.iter().position(|p| p.id == id)
            };
            let target = lock
                .filter(|&i| vulnerable(&players[i], worm.owner, worm.team, g.s.hill))
                .or_else(|| {
                    // Search for an unclaimed head five times a second.
                    self.targets[slot] = 0;
                    if !(age - SPREAD).is_multiple_of(6) {
                        return None;
                    }
                    players
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| {
                            vulnerable(p, worm.owner, worm.team, g.s.hill)
                                && square(p.p - worm.p) <= SEEK * SEEK
                                && (p.tough()
                                    || !self.targets.contains(&p.id) && !self.hit.contains(&p.id))
                        })
                        // Free heads first. Whoever is left over gnaws on the big ones.
                        .min_by(|(_, p), (_, q)| {
                            let far = |p: &Player| square(p.p - worm.p);
                            (p.tough().cmp(&q.tough())).then(far(p).total_cmp(&far(q)))
                        })
                        .map(|(i, _)| i)
                });
            if let Some(i) = target {
                let p = &players[i];
                self.targets[slot] = p.id;
                self.slots[slot] = i;
                let d = p.p - worm.p;
                worm.end = worm.p + d.unit() * CHASE;
                worm.end_h += (p.height - worm.end_h) * 0.2;
                if square(d) <= worm.size * worm.size {
                    if p.tough() {
                        worm.time = 1;
                    } else {
                        self.hit.push(p.id);
                        self.eaten[slot] += 1;
                        worm.size *= GROWTH;
                        if self.eaten[slot] == BITES {
                            worm.time = 1;
                        }
                    }
                    self.targets[slot] = 0;
                    g.damage(i, worm.owner, worm.team, GNAW, false, d, BRAIN);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel(kind: u8) -> Game {
        let mut g = Game::new(0);
        let id = g.join("Ace").unwrap();
        g.join("Bee").unwrap();
        g.dress(id, kind - MOVE);
        g.walls.clear();
        g.s.drops.clear();
        let [a, b] = &mut g.s.players[..] else {
            unreachable!()
        };
        a.p = V(0., 0.);
        b.p = V(3., 0.);
        b.safe = 0;
        gain(a, CHARGE);
        g
    }

    fn tap(g: &mut Game) {
        let id = g.s.players[0].id;
        for special in [true, false] {
            g.input(
                id,
                Input {
                    special,
                    aim: V(3., 0.),
                    slot: 2,
                    ..Default::default()
                },
            );
        }
        g.tick();
    }

    #[test]
    fn taps_kill_through_cover_and_leave_no_pieces_or_kill_charge() {
        for kind in ROCKET..=AFUERA {
            let mut g = duel(kind);
            g.walls.push(Cover(V(1.5, 0.), V(0.4, 3.), 7));
            g.s.players[1].armor = 1000;
            g.s.players[1].height = ALTITUDE;
            tap(&mut g);
            let a = &g.s.players[0];
            assert_eq!((a.safe, a.energy, a.charge), (0, 0, 0));
            let span = a.act;
            assert!(span > 0 && g.s.shots.iter().any(|s| s.kind == kind));
            let m = signature(kind).unwrap();
            assert!(
                g.s.feed
                    .iter()
                    .any(|(_, line)| line == &format!("Ace: {}", m.name))
            );
            for _ in 0..span {
                g.tick();
            }
            let a = &g.s.players[0];
            assert_eq!(
                (a.kills, a.streak, a.energy, a.act),
                (1, 1, span, 0),
                "kind {kind}"
            );
            assert_eq!(g.s.players[1].deaths, 1);
            assert_eq!(g.s.feed[0].1, format!("Ace  ×  Bee  ·  {}", m.fate));
            assert!(g.casts.is_empty() && g.s.shots.iter().all(|s| signature(s.kind).is_none()));
        }
    }

    #[test]
    fn every_move_hits_a_boss_and_spares_friends_and_invincible_players() {
        for kind in ROCKET..=AFUERA {
            let mut g = duel(kind);
            for id in 3..=6 {
                let mut p = g.s.players[1].clone();
                p.id = id;
                match id {
                    3 => p.team = 0,
                    4 => p.safe = 200,
                    5 => p.power = 200,
                    _ => {
                        p.safe = 200;
                        p.role = Role::Target(Level::RedRocks);
                    }
                }
                g.s.players.push(p);
            }
            let boss = &mut g.s.players[1];
            boss.role = Role::Boss(Level::RedRocks);
            boss.armor = 100;
            boss.hp = 2000;
            tap(&mut g);
            for _ in 0..120 {
                g.tick();
            }
            let left = if kind == BRAIN {
                2000 - GNAW * BRAINS as i32
            } else {
                1500
            };
            assert_eq!(g.s.players[1].hp, left, "kind {kind}");
            assert_eq!(g.s.players[1].hit_weapon, kind);
            assert!(g.s.players[2..].iter().all(|p| p.hp == 100 && p.dead == 0));
        }
    }

    #[test]
    fn time_kills_death_and_round_reset() {
        let mut g = duel(ROCKET);
        g.reset();
        for _ in 0..10 {
            g.tick();
        }
        let energy = CHARGE / 2 + 10;
        assert_eq!(g.s.players[0].energy, energy);
        assert_eq!(g.s.players[1].energy, 0);
        g.kill(1, 1);
        assert_eq!(g.s.players[0].energy, energy + KILL_CHARGE);
        g.kill(0, 2);
        for _ in 0..RESPAWN {
            g.tick();
        }
        let p = &g.s.players[0];
        assert_eq!((p.dead, p.energy, p.charge), (0, energy + KILL_CHARGE, 63));
        g.s.players[0].down = 3;
        g.tick();
        g.s.pause = 5;
        g.tick();
        assert_eq!(g.s.players[0].energy, energy + KILL_CHARGE);
        g.reset();
        assert_eq!(g.s.players[0].energy, CHARGE / 2);
    }

    #[test]
    fn bot_time_kills_and_hill_takeover() {
        let mut g = Game::new(1);
        g.join("hill:A").unwrap();
        let i = g.s.players.iter().position(|p| p.bot).unwrap();
        let start = g.s.players[i].energy;
        assert!(start < CHARGE / 2);
        for _ in 0..BOT_PACE {
            g.tick();
        }
        assert_eq!(g.s.players[i].energy, start);
        let b = &mut g.s.players[i];
        b.aboard = false;
        b.chute = true;
        g.tick();
        assert_eq!(g.s.players[i].energy, start);
        g.s.players[i].chute = false;
        g.s.players[i].p = g.clearing(V(0., 0.), false).unwrap();
        g.s.players[i].height = 0.;
        for _ in 0..BOT_PACE {
            g.tick();
        }
        assert_eq!(g.s.players[i].energy, start + 1);
        let id = g.s.players[i].id;
        g.kill(1 - i, id);
        g.s.tick = FLIGHT;
        let new_id = g.join("B").unwrap();
        g.dress(new_id, 2);
        let p = g.s.players.iter().find(|p| p.id == new_id).unwrap();
        assert_eq!(p.energy, start + 1 + KILL_CHARGE / BOT_KILLS);
    }

    #[test]
    fn campaign_charge_resumes_until_the_next_stage() {
        let mut g = Game::campaign("TEST");
        let id = g.enlist("Ace").unwrap();
        g.dress(id, 1);
        g.tick();
        assert_eq!(g.s.players[0].energy, CHARGE / 2);
        g.begin(id);
        let j = g.send_in(Role::Comrade, "Foe", V(5., 0.), 0.);
        g.s.players[j].hero = 1;
        g.tick();
        assert_eq!(g.s.players[j].energy, 0);
        let p = g.s.players.remove(0);
        g.restore(p, true);
        let p = g.s.players.pop().unwrap();
        assert_eq!(p.energy, CHARGE / 2 + 1);
        g.restore(p, false);
        assert_eq!(g.s.players.last().unwrap().energy, CHARGE / 2);
    }

    #[test]
    fn bots_wait_for_a_group_or_the_last_enemy() {
        for hill in [false, true] {
            for kind in ROCKET..=AFUERA {
                let mut g = duel(kind);
                g.s.hill = hill;
                g.s.players[0].bot = true;
                let mut far = g.s.players[1].clone();
                far.p = V(40., 0.);
                far.id = 3;
                g.s.players.push(far);
                assert!(g.bot_move(0).is_none());
                g.s.players[2].dead = 5;
                assert!(g.bot_move(0).is_some());
                g.s.players[2].dead = 0;
                g.s.players[2].p = V(3., 0.1);
                g.update(0);
                assert_eq!(g.casts[0].base.kind, kind);
            }
        }
    }

    #[test]
    fn bell_allows_movement_but_no_shots_and_stops_on_death() {
        let mut g = duel(KETTLEBELL);
        g.input(
            1,
            Input {
                fire: true,
                special: true,
                mv: V(1., 0.),
                slot: 2,
                ..Default::default()
            },
        );
        g.tick();
        g.tick();
        let a = &g.s.players[0];
        assert!((a.p.0 - 2. * 6.2 / HZ as f32).abs() < 0.001);
        assert_eq!(a.ammo[2], MAGS[2]);
        assert_eq!(g.s.shots[0].p, a.p);
        g.kill(0, 2);
        g.tick();
        assert!(g.casts.is_empty() && g.s.shots.is_empty());
    }

    #[test]
    fn rocket_lands_once_after_disconnect_and_wrecks_a_car() {
        let mut g = Game::with_level(0, Level::Colfax);
        g.join("Ace").unwrap();
        g.join("Bee").unwrap();
        g.dress(1, 1);
        let (plan, scale) = g.s.plan();
        let car = plan.iter().find(|c| c.2 == 7).unwrap().0 * scale;
        g.s.players[0].p = car - V(26., 0.);
        g.s.players[1].p = car;
        g.s.players[1].safe = 0;
        g.cast(0, car + V(10., 0.));
        g.leave(1);
        for _ in 0..DESCENT {
            g.tick();
        }
        assert_eq!(g.s.players[0].dead, 0);
        assert!(surface(&g.walls, car) > 0.);
        g.tick();
        assert_eq!(g.s.players[0].dead, RESPAWN);
        assert_eq!(surface(&g.walls, car), 0.);
        let wreck = g.s.shots.iter().find(|s| s.kind == ROCKET).unwrap();
        assert_eq!((wreck.time, wreck.after), (WRECKAGE, WRECKAGE));
        assert!((wreck.end - car).len() < 0.001);
    }

    #[test]
    fn parasites_fan_out_lock_distinct_heads_and_pop() {
        let mut g = duel(BRAIN);
        for j in 1..8 {
            let mut p = g.s.players[1].clone();
            p.id += j;
            p.p = V(6., 0.).rot(TAU * j as f32 / 8.);
            g.s.players.push(p);
        }
        g.s.players[1].p = V(6., 0.);
        tap(&mut g);
        for _ in 0..SPREAD {
            g.tick();
        }
        assert_eq!(g.s.shots.len(), BRAINS);
        for s in &g.s.shots {
            assert!((s.p.len() - SPREAD as f32 * FAN).abs() < 0.001);
        }
        let mut heads = g.casts[0].targets.to_vec();
        heads.retain(|&id| id != 0);
        heads.sort_unstable();
        assert_eq!(heads, (2..=9).collect::<Vec<_>>(), "one brain for each");
        for _ in 0..15 {
            g.tick();
        }
        assert_eq!(g.s.players[0].kills, 8);
        assert!(
            g.s.drops
                .iter()
                .any(|d| d.kind == STAR_KIND && d.owner == 1)
        );
    }

    #[test]
    fn a_fed_brain_grows_and_eats_once_more() {
        let mut g = duel(BRAIN);
        for j in 0..40 {
            let mut p = g.s.players[1].clone();
            p.id = 10 + j;
            p.p = V(5. + (j / 20) as f32 * 3., 0.).rot(TAU * j as f32 / 20.);
            g.s.players.push(p);
        }
        tap(&mut g);
        let size = g.s.shots[0].size;
        let mut largest = 0f32;
        while !g.casts.is_empty() {
            g.tick();
            largest = g.s.shots.iter().map(|s| s.size).fold(largest, f32::max);
        }
        assert_eq!(g.s.players[0].kills as usize, BRAINS * BITES as usize);
        assert!(largest >= size * GROWTH);
    }

    #[test]
    fn thrown_rocket_revives_a_downed_caster() {
        let mut g = duel(ROCKET);
        tap(&mut g);
        g.s.players[0].down = BLEED;
        for _ in 0..DESCENT {
            g.tick();
        }
        let p = &g.s.players[0];
        assert_eq!((p.kills, p.down, p.hp, p.energy), (1, 0, 60, 0));
    }

    #[test]
    fn words_follow_new_aim_and_only_launched_words_survive_death() {
        let mut g = duel(FACT);
        g.s.players[1].safe = 200;
        tap(&mut g);
        g.input(
            1,
            Input {
                aim: V(0., 10.),
                slot: 2,
                ..Default::default()
            },
        );
        g.tick();
        g.tick();
        let words = &g.s.shots;
        assert_eq!(words.len(), 2);
        assert!(words[0].end.0 > words[0].p.0 && words[1].end.1 > words[1].p.1);
        g.kill(0, 2);
        g.tick();
        assert_eq!(g.s.shots.len(), 2);
        for _ in 0..FLIGHT_TIME {
            g.tick();
        }
        assert!(g.s.shots.is_empty() && g.casts.is_empty());
    }

    #[test]
    fn saw_bends_back_to_a_moving_home() {
        let mut g = duel(AFUERA);
        tap(&mut g);
        let span = g.s.players[0].act;
        g.s.players[0].p = V(-3., 4.);
        for _ in 1..span {
            let prev = g.s.shots[0].end;
            g.tick();
            assert_eq!(g.s.shots[0].p, prev);
        }
        assert!((g.s.shots[0].end - g.s.players[0].p).len() < 0.001);
    }

    #[test]
    fn lobsters_reach_enemies_on_every_side() {
        for n in 0..24 {
            // Between two lobsters or in front of one, near or far, the claws find them.
            let mut g = duel(LOBSTER);
            let at = V(4. + (n % 3) as f32 * 5., 0.).rot(TAU * n as f32 / 24. + 0.1);
            g.s.players[1].p = at;
            tap(&mut g);
            assert_eq!(g.s.shots.len(), CLAWS);
            let away = g.s.shots.iter().fold(V(0., 0.), |v, b| v + (b.end - b.p));
            assert!(away.len() < 0.2, "they leave in all directions");
            for _ in 0..55 {
                g.s.players[1].p = at;
                g.tick();
            }
            assert_eq!(g.s.players[0].kills, 1, "{at:?}");
        }
    }

    // Replay identical paths for every move. Bots take a new heading each second;
    // sample wall collisions every four ticks and interpolate the short steps.
    fn crowd(level: Level, campaign: bool, seed: u32, radius: f32) -> [u32; 6] {
        let mut g = Game::with_level(0, level);
        if campaign {
            g.s.coop = Some(Coop {
                phase: Phase::Wave,
                ..Default::default()
            });
            g.enlist("Ace").unwrap();
        } else {
            g.join("Ace").unwrap();
        }
        g.seed = seed;
        let origin = g.clearing(V(-6., 0.), false).unwrap();
        g.s.players[0].p = origin;
        let mut paths = [[V(0., 0.); 24]; 120];
        for j in 0..24 {
            let mut p = loop {
                let v = V(g.rng().sqrt() * radius, 0.).rot(g.rng() * TAU);
                if v.1.abs() < Z - 1.
                    && g.walls.iter().all(|&Cover(q, r, _)| {
                        (q.0 - v.0).abs() > r.0 + 0.45 || (q.1 - v.1).abs() > r.1 + 0.45
                    })
                {
                    break v;
                }
            };
            let bot = g.send_in(
                if campaign {
                    Role::Comrade
                } else {
                    Role::Soldier
                },
                "Bot",
                p,
                0.,
            );
            let mut dir = V(0., 0.);
            for t in (0..120).step_by(4) {
                if t % 32 == 0 {
                    dir = V(g.s.players[bot].role.figure().pace, 0.).rot(g.rng() * TAU);
                }
                let end = step(g.s.half(), &g.walls, p, dir * (4. / HZ as f32), 0.);
                for k in 0..4 {
                    paths[t + k][j] = p + (end - p) * (k as f32 / 4.);
                }
                p = end;
            }
        }
        // Aim at the enemy with the most neighbours within eight units.
        let aim = |range: f32| {
            paths[0]
                .iter()
                .copied()
                .filter(|&p| square(p - origin) <= range * range)
                .max_by_key(|&p| paths[0].iter().filter(|&&q| square(q - p) <= 64.).count())
                .unwrap_or(origin)
        };
        let roster = g.s.players.clone();
        std::array::from_fn(|n| {
            g.s.players.clone_from(&roster);
            if !g.s.wrecks.is_empty() {
                g.s.wrecks.clear();
                g.walls = g.s.walls();
            }
            g.s.drops.clear();
            g.s.players[0].hero = n as u8 + 1;
            let range = match MOVE + g.s.players[0].hero {
                BRAIN => SEEK,
                FACT => WORD_RANGE,
                KETTLEBELL => BELL,
                _ => REACH,
            };
            g.cast(0, aim(range));
            for frame in &paths {
                for (p, &pos) in g.s.players[1..].iter_mut().zip(frame) {
                    p.p = pos;
                }
                g.s.shots.clear();
                g.advance_moves();
                if g.casts.is_empty() {
                    break;
                }
            }
            assert!(g.casts.is_empty());
            g.s.players[0].kills
        })
    }

    #[test]
    fn moves_are_equally_deadly_except_for_the_brains() {
        const RUNS: usize = 96;
        let others = |v: &[f32; 6]| {
            let mut v = v.to_vec();
            v.remove(1);
            v.into_iter()
        };
        let fair = |v: &[f32; 6]| others(v).sum::<f32>() / 5.;
        let mut all = [0.; 6];
        let mut worst = 0f32;
        let mut dm = [0.; 6];
        let mut campaign = [0.; 6];
        for radius in [32., 26., 20.] {
            let mut row = [0.; 6];
            for i in 0..RUNS {
                let level = [Level::Denver, Level::Airport, Level::Coors, Level::RedRocks][i % 4];
                let kills = crowd(level, i % 4 == 3, 0x5eed + i as u32 * 7919, radius);
                for n in 0..6 {
                    if i % 4 == 3 {
                        campaign[n] += kills[n] as f32 / (3 * RUNS / 4) as f32;
                    } else {
                        dm[n] += kills[n] as f32 / (9 * RUNS / 4) as f32;
                    }
                    row[n] += kills[n] as f32 / RUNS as f32;
                    all[n] += kills[n] as f32 / (3 * RUNS) as f32;
                }
            }
            println!("radius {radius}: {row:.3?}");
            let mean = fair(&row);
            for v in others(&row) {
                worst = worst.max((v / mean - 1.).abs());
            }
        }
        println!("deathmatch: {dm:.3?} campaign: {campaign:.3?}");
        println!("overall: {all:.3?}");
        let mean = fair(&all);
        assert!(worst <= 0.25);
        assert!(others(&dm).all(|v| (4. ..=6.).contains(&v)));
        assert!(others(&all).all(|v| (v / mean - 1.).abs() <= 0.1));
        // The brains are meant to be the meanest.
        assert!((1.7..2.3).contains(&(all[1] / mean)), "{}", all[1] / mean);
    }
}
