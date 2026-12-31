use crate::game::Game;
use rumble_sim::*;
use std::collections::HashMap;

struct Dice(u32);
impl Dice {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 >> 8
    }
    fn vector(&mut self) -> V {
        V(
            self.next() as f32 / 8388608. - 1.,
            self.next() as f32 / 8388608. - 1.,
        )
    }
}

/// A bot that stands still this long, with no enemy near, is stuck.
const IDLE: u32 = 20 * HZ;
/// How long the sample plays an arena. King of the Hill begins with up to
/// ten seconds of flight and a parachute drop, when no bot counts as idle.
const SAMPLE: u32 = IDLE + 25 * HZ;
/// How long the sample plays a campaign stage.
const STAGE_SAMPLE: u32 = 2 * IDLE;

fn check(g: &Game, walls: &[Cover], idle: &mut HashMap<u32, (V, u32)>) {
    let s = &g.s;
    let mut kills = [0; 2];
    for shot in &s.shots {
        assert!(shot.p.len().is_finite() && shot.end.len().is_finite() && shot.time > 0);
    }
    for drop in &s.drops {
        assert!(drop.p.len().is_finite());
    }
    assert!(
        s.shots.len() < 512 && s.drops.len() < 512 && g.stains.len() < 20000 && s.feed.len() <= 4
    );
    for a in &s.players {
        assert!(a.energy <= CHARGE);
        assert_eq!(a.charge as u32, a.energy * READY as u32 / CHARGE);
        if a.hero == 0 || (a.bot && s.coop.is_some()) {
            assert_eq!(a.energy, 0);
        }
        kills[a.team] += a.kills;
        let p = a.p;
        assert!(p.len().is_finite() && a.height.is_finite() && a.dir.len().is_finite());
        assert!(
            (p - p.bounded(s.half())).len() < 0.001,
            "{:?} {} {} {:?}",
            s.level,
            s.tick,
            a.id,
            p
        );
        assert!(a.armor >= 0 && (0..=a.max.max(100)).contains(&a.hp));
        assert_eq!(a.dead > 0, a.hp == 0);
        if !a.bot || s.coop.is_none() {
            assert_eq!(a.killer_id.is_some(), a.dead > 0);
        }
        for (k, cap) in MAGS.iter().enumerate() {
            // Air raids stack like spare magazines.
            assert!(k == 6 || a.ammo[k] <= *cap);
        }
        if !s.hill && a.dead > 0 {
            assert!(s.tick - a.eliminated <= RESPAWN);
        }
        assert!(
            surface(walls, p) <= a.height + 0.001,
            "{:?} hill={} tick={} id={} {:?} h={} roof={}",
            s.level,
            s.hill,
            s.tick,
            a.id,
            p,
            a.height,
            surface(walls, p)
        );
        if a.height == 0. && a.dead == 0 && !a.role.figure().scripted {
            assert!(
                walls.iter().all(|&Cover(q, r, _)| {
                    (q.0 - p.0).abs() >= r.0 + 0.439 || (q.1 - p.1).abs() >= r.1 + 0.439
                }),
                "blocked {:?} hill={} tick={} id={} {:?}",
                s.level,
                s.hill,
                s.tick,
                a.id,
                p
            );
        }
        if !a.bot || a.role.figure().scripted {
            continue;
        }
        let contact = a.dead > 0
            || a.aboard
            || a.chute
            || a.down > 0
            || a.input.fire
            || a.hurt == s.tick
            || s.players.iter().any(|b| {
                let v = b.p - p;
                b.opponent(a.id, a.team, s.hill)
                    && v.len() < 19.
                    && ray(walls, p, v.unit(), v.len(), a.height, b.height) >= v.len()
            });
        let (origin, since) = idle.entry(a.id).or_insert((p, s.tick));
        if contact || (p - *origin).len() >= 1. {
            *origin = p;
            *since = s.tick;
        } else if s.tick - *since == IDLE {
            panic!(
                "stuck {:?} hill={} campaign={} tick={} id={} {:?} slot={} mv={:?}",
                s.level,
                s.hill,
                s.coop.is_some(),
                s.tick,
                a.id,
                p,
                a.slot,
                a.input.mv
            );
        }
    }
    if !s.hill && s.coop.is_none() {
        assert_eq!(kills, s.scores.map(|t| t.kills));
    }
}

fn play(mut g: Game, ids: &[u32], ticks: u32) {
    for &id in ids {
        g.dress(id, 1 + (id % HEROES.len() as u32) as u8);
    }
    let mut walls = g.s.walls();
    let mut fell = 0;
    let mut rng = Dice(0x5eed);
    let mut idle = HashMap::new();
    let round = g.round;
    let mut commands = vec![Input::default(); ids.len()];
    for tick in 0..ticks {
        for (&id, cmd) in ids.iter().zip(&mut commands) {
            if tick % 45 == 0 {
                *cmd = Input {
                    mv: rng.vector(),
                    aim: rng.vector() * (X * g.s.scale()),
                    sprint: rng.next() % 2 == 0,
                    thrust: rng.next() % 5 == 0,
                    special: tick % 90 == 0,
                    fire: rng.next() % 4 != 0,
                    slot: 2 + (rng.next() % 7) as u8,
                };
            }
            if tick % 6 == 0 {
                g.input(id, *cmd);
            }
        }
        g.tick();
        if g.round != round {
            assert_eq!(g.s.tick, 0);
            g.tick();
            assert_eq!(g.s.tick, 1);
            return;
        }
        if let Some(c) = &g.s.coop {
            // Campaign waves have no clock, but wins must transition.
            if c.phase == Phase::Won {
                assert!(g.s.tick < c.until);
            }
        }
        if g.s.pause == 0 {
            let gone = g.s.wrecks.iter().filter(|w| w.gone()).count();
            if gone != fell {
                fell = gone;
                walls = g.s.walls();
            }
            check(&g, &walls, &mut idle);
        }
    }
    assert!(
        g.s.coop.is_some() || ticks < ROUND,
        "round failed to restart"
    );
}

fn soak(full: bool) {
    for level in Level::ALL {
        if !full && !matches!(level, Level::Denver | Level::Airport | Level::Colfax) {
            continue;
        }
        for hill in [false, true] {
            let mut g = Game::with_level(4, level);
            let ids = [
                g.join(if hill { "hill:A" } else { "A" }).unwrap(),
                g.join("B").unwrap(),
                g.join("C").unwrap(),
            ];
            let ticks = if full {
                g.s.left
                    + if hill {
                        HILL_INTERMISSION
                    } else {
                        INTERMISSION
                    }
            } else {
                SAMPLE
            };
            play(g, &ids, ticks);
            if full && hill {
                // Keep exercising the final zone even if the humans die early.
                let mut bots = Game::with_level(4, level);
                bots.join("hill:A").unwrap();
                for p in &mut bots.s.players {
                    p.bot = true;
                }
                play(bots, &[], ticks);
            }
        }
    }
    for (n, level) in CAMPAIGN.into_iter().enumerate() {
        if !full && !matches!(level, Level::Mall | Level::Colfax | Level::Underground) {
            continue;
        }
        let mut g = Game::campaign("SOAK");
        let ids = [
            g.enlist("A").unwrap(),
            g.enlist("B").unwrap(),
            g.enlist("C").unwrap(),
        ];
        g.travel(ids[0], n);
        g.begin(ids[0]);
        play(g, &ids, if full { ROUND } else { STAGE_SAMPLE });
    }
}

/// Both samples must outlast the check for stuck bots, or it can never fail. This
/// bot has no opponent and never moves, because the game does not advance.
#[test]
#[should_panic(expected = "stuck")]
fn the_sample_is_long_enough_to_notice_a_stuck_bot() {
    let mut g = Game::with_level(4, Level::Denver);
    g.join("A").unwrap();
    g.s.players.truncate(1);
    g.s.players[0].bot = true;
    let walls = g.s.walls();
    let mut idle = HashMap::new();
    for tick in 1..=SAMPLE.min(STAGE_SAMPLE) {
        g.s.tick = tick;
        check(&g, &walls, &mut idle);
    }
}

#[test]
fn sample() {
    soak(false)
}

/// cargo test --release -p rumble-server full_matches -- --ignored
#[test]
#[ignore = "plays every arena to the end and every stage for a round"]
fn full_matches() {
    soak(true)
}

#[test]
fn malformed_controls_cannot_fire_or_move() {
    let mut g = Game::new(0);
    let id = g.join(&"🦀a_!".repeat(10000)).unwrap();
    assert_eq!(g.s.players[0].name, "a_".repeat(7));
    let p = g.s.players[0].p;
    let cmd = Input {
        fire: true,
        mv: V(1., 0.),
        aim: V(1., 1.),
        slot: 2,
        ..Default::default()
    };
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        g.input(
            id,
            Input {
                mv: V(bad, 0.),
                ..cmd
            },
        );
        g.input(
            id,
            Input {
                aim: V(0., bad),
                ..cmd
            },
        );
    }
    for slot in 0..=255 {
        if !(2..=LAST_SLOT).contains(&slot) {
            g.input(id, Input { slot, ..cmd });
            assert!(!g.s.players[0].fire_pending, "invalid slot {slot}");
        }
    }
    g.tick();
    assert_eq!((g.s.players[0].p - p).len(), 0.);
    assert!(g.s.shots.is_empty());
    g.input(
        id,
        Input {
            mv: V(f32::MAX, 0.),
            aim: V(0., -f32::MAX),
            fire: false,
            ..cmd
        },
    );
    g.tick();
    let a = &g.s.players[0];
    assert!((a.p - p).len() <= 6.21 / HZ as f32 && a.dir.len() <= 1.001);
    assert!((a.input.aim - a.input.aim.bounded(g.s.half())).len() < 0.001);
}

#[test]
fn malformed_text() {
    use axum::extract::ws::Utf8Bytes;
    let mut rng = Dice(0x5eed);
    let mut g = Game::new(0);
    let id = g.join("A").unwrap();
    let mut messages = vec![
        vec![0xff],
        b"{".to_vec(),
        b"null".to_vec(),
        br#"{"mv":[0,1],"aim":[0,1e999],"slot":2,"fire":true}"#.to_vec(),
    ];
    for len in 0..=512 {
        messages.push((0..len).map(|_| rng.next() as u8).collect());
    }
    for bytes in messages {
        if let Ok(text) = Utf8Bytes::try_from(bytes)
            && let Ok(input) = serde_json::from_str(&text)
        {
            g.input(id, input);
        }
    }
    assert!(!g.s.players[0].fire_pending);
    assert_eq!(g.s.players[0].input.mv.len(), 0.);
}

/// What one room costs, in microseconds. Only means something in a release build:
/// cargo test --release -p rumble-server costs -- --ignored --nocapture
#[test]
#[ignore = "a measurement"]
fn costs() {
    use std::{hint::black_box, time::Instant};
    let campaign = |level: Level| {
        let mut g = Game::campaign("COST");
        let ids: Vec<_> = ["A", "B", "C", "D"]
            .map(|name| g.enlist(name).unwrap())
            .into();
        let n = CAMPAIGN.iter().position(|l| *l == level).unwrap();
        g.travel(ids[0], n);
        g.begin(ids[0]);
        (g, ids)
    };
    let arena = |hill: &str| {
        let mut g = Game::with_level(50, Level::Mall);
        let ids = vec![g.join(hill).unwrap()];
        (g, ids)
    };
    let mut hash = 0u64;
    for (name, (mut g, ids)) in [
        ("deathmatch", arena("A")),
        ("king of the hill", arena("hill:A")),
        ("campaign mall", campaign(Level::Mall)),
        ("campaign underground", campaign(Level::Underground)),
    ] {
        let mut rng = Dice(0x5eed);
        let [mut rules, mut text, mut keys, mut diffs] = [0.; 4];
        let (mut bytes, mut wire, mut frames, mut whole) = (0, 0, 0, 0);
        let mut writer = None;
        let ticks = 90 * HZ;
        for tick in 0..ticks {
            for &id in &ids {
                // Nobody dies for good, so the work stays the same.
                if let Some(p) = g.s.players.iter_mut().find(|p| p.id == id && p.dead == 0) {
                    (p.hp, p.down) = (p.max.max(100), 0);
                }
                if tick % 15 == 0 {
                    g.input(
                        id,
                        Input {
                            mv: rng.vector(),
                            aim: rng.vector() * 12.,
                            fire: rng.next() % 3 != 0,
                            slot: 2,
                            ..Default::default()
                        },
                    );
                }
            }
            let start = Instant::now();
            g.tick();
            rules += start.elapsed().as_secs_f64();
            if tick % 2 == 1 {
                continue;
            }
            // The tune is picked by the clock.
            g.s.track = 0;
            let start = Instant::now();
            let json = serde_json::to_vec(&g.s).unwrap();
            text += start.elapsed().as_secs_f64();
            for b in &json {
                hash = (hash ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
            }
            bytes += json.len();
            frames += 1;
            let start = Instant::now();
            if frames % 30 == 1 {
                wire += black_box(wire::key(&json, 1)).len();
                writer = Some(wire::Writer::new(&json, 1));
                keys += start.elapsed().as_secs_f64();
                whole += 1;
            } else {
                wire += black_box(writer.as_ref().unwrap().diff(&json)).len();
                diffs += start.elapsed().as_secs_f64();
            }
        }
        let us = |t: f64, n: u32| t * 1e6 / f64::from(n);
        println!(
            "{name:>21}: rules {:5.1} a tick, text {:5.1}, key {:6.1}, difference {:6.1} | {} players, JSON {} B, wire {} B | {:.2}% of a core",
            us(rules, ticks),
            us(text, frames),
            us(keys, whole),
            us(diffs, frames - whole),
            g.s.players.len(),
            bytes / frames as usize,
            wire / frames as usize,
            (rules + text + keys + diffs) / f64::from(ticks / HZ) * 100.
        );
    }
    println!("states {hash:016x}");
}
