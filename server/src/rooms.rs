// Every match on this server: the public arena, and one room per campaign.
use crate::game::Game;
use axum::body::Bytes;
use axum::extract::ws::Utf8Bytes;
use rumble_sim::*;
use std::collections::{BTreeMap, VecDeque};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Campaigns this server runs at once.
const MOST: usize = 24;
/// An empty campaign waits this long, so a dropped phone can come back.
const GRACE: Duration = Duration::from_secs(180);
/// Short words that are easy to call across a room and to type on a phone.
const WORDS: [&str; 48] = [
    "BEAR", "ELK", "MOOSE", "WOLF", "HAWK", "EAGLE", "BISON", "LYNX", "OTTER", "TROUT", "GOOSE",
    "MULE", "PEAK", "MESA", "CREEK", "RIVER", "SNOW", "STORM", "PINE", "ASPEN", "ROCK", "GOLD",
    "SILVER", "MINER", "TRAIN", "TRAM", "BRONCO", "RODEO", "SADDLE", "BOOTS", "LASSO", "CABIN",
    "CAMP", "TRAIL", "RANCH", "WAGON", "CHILE", "TACO", "SALSA", "HONEY", "BACON", "MANGO",
    "COMET", "ROCKET", "ALIEN", "LIZARD", "TUNNEL", "BUNKER",
];
/// Snapshots between two whole ones: two seconds.
const KEY_EVERY: u32 = 30;
#[derive(Clone, Default)]
pub struct Frame {
    /// The latest whole snapshot. A browser needs each new one once.
    pub key: Bytes,
    pub number: u64,
    /// What changed since. Empty when the key is this very snapshot.
    pub state: Bytes,
    pub round: u64,
    pub stains: Arc<Vec<Stain>>,
    pub expired: usize,
}
/// The whole snapshot that the current differences refer to.
#[derive(Default)]
struct Key {
    writer: Option<wire::Writer>,
    sent: Bytes,
    /// Length of the latest snapshot, a good guess for the next.
    size: usize,
    number: u64,
    age: u32,
    round: u64,
}
pub struct Room {
    key: Mutex<Key>,
    pub game: Mutex<Game>,
    pub frames: watch::Sender<Frame>,
}
impl Room {
    pub fn new(game: Game) -> Arc<Self> {
        Arc::new(Self {
            key: Mutex::default(),
            game: Mutex::new(game),
            frames: watch::Sender::new(Frame::default()),
        })
    }
    fn tick(&self) {
        let mut g = self.game.lock().unwrap();
        g.tick();
        // The tick stands still during intermission, so alternate on its countdown.
        if !(g.s.tick + g.s.pause).is_multiple_of(2) {
            return;
        }
        let mut key = self.key.lock().unwrap();
        key.age += 1;
        if self.frames.receiver_count() == 0 {
            return;
        }
        let mut json = Vec::with_capacity(key.size + key.size / 4);
        serde_json::to_writer(&mut json, &g.s).unwrap();
        key.size = json.len();
        let (round, stains, expired) = (g.round, g.stains.clone(), g.expired);
        // Squeezing takes the longest and needs no game, so players' input can go on.
        drop(g);
        let stale = key.age >= KEY_EVERY || key.round != round;
        let state = match &key.writer {
            Some(w) if !stale => w.diff(&json).into(),
            _ => {
                key.number += 1;
                (key.age, key.round) = (0, round);
                key.sent = wire::key(&json, key.number as u8).into();
                key.writer = Some(wire::Writer::new(&json, key.number as u8));
                Bytes::new()
            }
        };
        self.frames.send_replace(Frame {
            key: key.sent.clone(),
            number: key.number,
            state,
            round,
            stains,
            expired,
        });
    }
}
struct Camp {
    room: Arc<Room>,
    empty: Option<Instant>,
    active: BTreeMap<u32, String>,
    away: VecDeque<Return>,
}
struct Return {
    ticket: String,
    player: Player,
    round: u64,
    since: Instant,
}
pub struct Rooms {
    pub arena: Arc<Room>,
    camps: Mutex<BTreeMap<String, Camp>>,
    /// The open campaigns as JSON, for title screens.
    pub list: watch::Sender<Utf8Bytes>,
}
impl Rooms {
    pub fn new(arena: Game) -> Self {
        Self {
            arena: Room::new(arena),
            camps: Mutex::default(),
            list: watch::Sender::new("[]".into()),
        }
    }
    /// Open a campaign and put its host inside. None when the server is full.
    pub fn open(&self, name: &str) -> Option<(String, Arc<Room>, u32)> {
        let mut camps = self.camps.lock().unwrap();
        if camps.len() >= MOST {
            return None;
        }
        // There are more words than rooms, so a free one is always found.
        let start = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos() as usize
            / 1000;
        let code = (0..WORDS.len())
            .map(|i| WORDS[(start + i) % WORDS.len()])
            .find(|w| !camps.contains_key(*w))?
            .to_owned();
        let mut game = Game::campaign(&code);
        let id = game.enlist(name)?;
        let room = Room::new(game);
        camps.insert(
            code.clone(),
            Camp {
                room: room.clone(),
                empty: None,
                active: BTreeMap::new(),
                away: VecDeque::new(),
            },
        );
        Some((code, room, id))
    }
    /// Join by code, in any case and with stray spaces.
    pub fn join(&self, code: &str, name: &str) -> Result<(String, Arc<Room>, u32), &'static str> {
        let code = code.trim().to_ascii_uppercase();
        let mut camps = self.camps.lock().unwrap();
        let camp = camps.get_mut(&code).ok_or("nocode")?;
        let id = camp.room.game.lock().unwrap().enlist(name).ok_or("full")?;
        camp.empty = None;
        Ok((code, camp.room.clone(), id))
    }
    /// Only the joining socket sees this. Never put it in a frame or invite link.
    pub fn ticket(&self, code: &str, id: u32) -> Option<String> {
        let mut bytes = [0; 16];
        std::fs::File::open("/dev/urandom")
            .ok()?
            .read_exact(&mut bytes)
            .ok()?;
        let ticket = format!("{:032x}", u128::from_ne_bytes(bytes));
        let mut camps = self.camps.lock().unwrap();
        camps.get_mut(code)?.active.insert(id, ticket.clone());
        Some(ticket)
    }

    pub fn disconnect(&self, code: &str, id: u32, left: bool, now: Instant) {
        let mut camps = self.camps.lock().unwrap();
        let Some(camp) = camps.get_mut(code) else {
            return;
        };
        let mut g = camp.room.game.lock().unwrap();
        if let Some(ticket) = camp.active.remove(&id)
            && !left
            && let Some(p) = g.s.players.iter().find(|p| p.id == id)
        {
            // Bound memory even when a public room sees many different visitors.
            if camp.away.len() == 4 * SQUAD {
                camp.away.pop_front();
            }
            camp.away.push_back(Return {
                ticket,
                player: p.clone(),
                round: g.round,
                since: now,
            });
        }
        g.leave(id);
    }

    pub fn resume(
        &self,
        code: &str,
        ticket: &str,
        now: Instant,
    ) -> Result<(Arc<Room>, u32), &'static str> {
        let mut camps = self.camps.lock().unwrap();
        let camp = camps.get_mut(code).ok_or("gone")?;
        // The browser may notice a broken connection before the server does.
        if camp.active.values().any(|key| key == ticket) {
            return Err("pending");
        }
        let index = camp
            .away
            .iter()
            .position(|r| r.ticket == ticket)
            .ok_or("gone")?;
        let mut g = camp.room.game.lock().unwrap();
        if g.s.humans() >= SQUAD {
            return Err("full");
        }
        let saved = camp.away.remove(index).unwrap();
        let id = saved.player.id;
        let same_body = g.round == saved.round && now.duration_since(saved.since) < GRACE;
        g.restore(saved.player, same_body);
        camp.active.insert(id, saved.ticket);
        camp.empty = None;
        Ok((camp.room.clone(), id))
    }

    pub fn tick(&self, now: Instant) {
        self.arena.tick();
        let mut camps = self.camps.lock().unwrap();
        camps.retain(|_, c| {
            if c.room.game.lock().unwrap().s.humans() > 0 {
                c.empty = None;
                c.room.tick();
                return true;
            }
            // Nobody inside: time stands still until someone returns.
            now.duration_since(*c.empty.get_or_insert(now)) < GRACE
        });
        let open: Vec<_> = camps
            .iter()
            .filter_map(|(code, c)| {
                let g = c.room.game.lock().unwrap();
                let coop = g.s.coop.as_ref()?;
                let host = g.s.players.iter().find(|p| p.id == coop.host)?;
                Some(Listing {
                    code: code.clone(),
                    host: host.name.clone(),
                    stage: g.s.level.name().into(),
                    players: g.s.humans(),
                    waiting: coop.phase == Phase::Gather,
                })
            })
            .collect();
        drop(camps);
        let text = serde_json::to_string(&open).unwrap();
        self.list.send_if_modified(|old| {
            let changed = old.as_str() != text;
            if changed {
                *old = text.into();
            }
            changed
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_are_shared_and_independent() {
        let mut game = Game::with_level(0, Level::Mall);
        for i in 0..50 {
            game.join(&format!("P{i}")).unwrap();
        }
        let room = Room::new(game);
        room.tick();
        room.tick();
        assert!(room.frames.borrow().key.is_empty(), "nobody watches");

        let slow = room.frames.subscribe();
        let fast = room.frames.subscribe();
        for _ in 0..4 {
            room.tick();
        }
        let frame = slow.borrow().clone();
        assert_eq!(frame.state.as_ptr(), fast.borrow().state.as_ptr());
        let mut browser = wire::Reader::default();
        browser.read(&frame.key).unwrap();
        let json = browser.read(&frame.state).unwrap();
        assert!(frame.state.len() < json.len() / 8);
        let state: State = serde_json::from_slice(&json).unwrap();
        assert_eq!(state.players.len(), 50);
        assert_eq!(state.tick, 6);
        assert_eq!(
            serde_json::to_value(state).unwrap(),
            serde_json::to_value(&room.game.lock().unwrap().s).unwrap()
        );
    }

    #[test]
    fn a_new_whole_snapshot_goes_out_every_two_seconds_and_every_round() {
        let room = Room::new(Game::with_level(6, Level::Mall));
        let watcher = room.frames.subscribe();
        let mut browser = wire::Reader::default();
        let (mut seen, mut keys) = (0, 0);
        for i in 0..4 * HZ {
            room.tick();
            let f = watcher.borrow().clone();
            if f.number != seen {
                seen = f.number;
                keys += 1;
                assert!(browser.read(&f.key).is_some());
            }
            // Read only now and then, like a slow phone.
            if i % 7 == 0 && !f.state.is_empty() {
                let s: State = serde_json::from_slice(&browser.read(&f.state).unwrap()).unwrap();
                assert!(room.game.lock().unwrap().s.tick - s.tick < 2);
            }
        }
        assert_eq!(keys, 2);
        room.game.lock().unwrap().round += 1;
        room.tick();
        room.tick();
        assert_eq!(watcher.borrow().number, seen + 1);
    }

    #[test]
    fn player_defaults_are_omitted_and_restored() {
        let mut player = Player::default();
        let json = serde_json::to_value(&player).unwrap();
        assert!(json.get("burn").is_none() && json.get("flying").is_none());
        let restored: Player = serde_json::from_value(json).unwrap();
        assert_eq!(restored.burn, 0);
        assert!(!restored.flying);

        player.burn = 17;
        player.flying = true;
        let restored: Player =
            serde_json::from_value(serde_json::to_value(player).unwrap()).unwrap();
        assert_eq!(restored.burn, 17);
        assert!(restored.flying);
    }

    fn listed(r: &Rooms) -> Vec<Listing> {
        serde_json::from_str(&r.list.borrow()).unwrap()
    }
    #[test]
    fn campaigns_run_side_by_side_and_friends_join_by_code() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (a, first, host) = r.open("Ann").unwrap();
        let (b, second, _) = r.open("Bob").unwrap();
        assert_ne!(a, b);
        let (_, same, _) = r.join(&format!(" {} ", a.to_lowercase()), "Cat").unwrap();
        assert!(Arc::ptr_eq(&first, &same) && !Arc::ptr_eq(&first, &second));
        assert_eq!(r.join("NOPE", "Dan").err(), Some("nocode"));
        first.game.lock().unwrap().begin(host);
        r.tick(Instant::now());
        let list = listed(&r);
        assert_eq!(list.len(), 2);
        let of = |code: &str| list.iter().find(|l| l.code == code).unwrap();
        assert_eq!((of(&a).players, of(&a).waiting), (2, false));
        assert_eq!((of(&b).players, of(&b).waiting), (1, true));
        assert_eq!(of(&b).host, "Bob");
        for i in 2..SQUAD {
            assert!(r.join(&a, &format!("P{i}")).is_ok());
        }
        assert_eq!(r.join(&a, "Late").err(), Some("full"));
        assert_eq!(r.arena.game.lock().unwrap().s.humans(), 0);
    }
    #[test]
    fn an_empty_campaign_waits_for_its_players_then_closes() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (code, room, id) = r.open("Ann").unwrap();
        let t = Instant::now();
        r.tick(t);
        room.game.lock().unwrap().leave(id);
        let tick = room.game.lock().unwrap().s.tick;
        r.tick(t);
        r.tick(t + GRACE / 2);
        assert_eq!(room.game.lock().unwrap().s.tick, tick, "time stands still");
        assert!(listed(&r).is_empty());
        let (_, _, back) = r.join(&code, "Ann").unwrap();
        r.tick(t + GRACE * 2);
        room.game.lock().unwrap().leave(back);
        r.tick(t + GRACE * 2);
        r.tick(t + GRACE * 4);
        assert_eq!(r.join(&code, "Ann").err(), Some("nocode"));
    }
    #[test]
    fn returning_after_a_stage_change_keeps_identity_and_the_new_host() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (code, room, id) = r.open("Fox").unwrap();
        let ticket = r.ticket(&code, id).unwrap();
        let (_, _, friend) = r.join(&code, "Fox").unwrap();
        let now = Instant::now();
        {
            let mut g = room.game.lock().unwrap();
            g.dress(id, LION);
            g.s.players[0].medkits = 8;
        }
        r.disconnect(&code, id, false, now);
        room.game.lock().unwrap().travel(friend, 1);
        r.resume(&code, &ticket, now).unwrap();
        let g = room.game.lock().unwrap();
        assert_eq!(g.s.coop.as_ref().unwrap().host, friend);
        assert_eq!(g.s.level, CAMPAIGN[1]);
        let p = g.s.players.iter().find(|p| p.id == id).unwrap();
        assert_eq!((p.hero, p.medkits), (LION, 0));
    }

    #[test]
    fn a_late_return_gets_a_fresh_body_only_if_the_campaign_survives() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (code, room, id) = r.open("Fox").unwrap();
        let ticket = r.ticket(&code, id).unwrap();
        let (_, _, friend) = r.join(&code, "Fox").unwrap();
        let now = Instant::now();
        room.game.lock().unwrap().s.players[0].kills = 8;
        r.disconnect(&code, id, false, now);
        r.tick(now + GRACE);
        let (_, back) = r.resume(&code, &ticket, now + GRACE).unwrap();
        assert_eq!(back, id);
        assert_eq!(
            room.game
                .lock()
                .unwrap()
                .s
                .players
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .kills,
            0
        );
        r.disconnect(&code, id, false, now + GRACE);
        r.disconnect(&code, friend, true, now + GRACE);
        r.tick(now + GRACE);
        r.tick(now + GRACE * 2);
        assert_eq!(
            r.resume(&code, &ticket, now + GRACE * 2).err(),
            Some("gone")
        );
    }

    #[test]
    fn a_return_cannot_overfill_a_squad() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (code, room, id) = r.open("Fox").unwrap();
        let ticket = r.ticket(&code, id).unwrap();
        let now = Instant::now();
        r.disconnect(&code, id, false, now);
        for _ in 0..SQUAD {
            r.join(&code, "Fox").unwrap();
        }
        assert_eq!(r.resume(&code, &ticket, now).err(), Some("full"));
        assert_eq!(room.game.lock().unwrap().s.humans(), SQUAD);
    }

    #[test]
    fn even_a_brief_return_restarts_the_empty_timer() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (code, room, id) = r.open("Ann").unwrap();
        let t = Instant::now();
        room.game.lock().unwrap().leave(id);
        r.tick(t);
        r.tick(t + GRACE - Duration::from_secs(1));
        let (_, _, back) = r.join(&code, "Ann").unwrap();
        room.game.lock().unwrap().leave(back);
        r.tick(t + GRACE);
        assert!(r.join(&code, "Ann").is_ok());
    }

    #[test]
    fn red_rocks_victory_keeps_the_squad_and_room() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        let (code, room, host) = r.open("Ann").unwrap();
        let (_, _, friend) = r.join(&code, "Bob").unwrap();
        {
            let mut g = room.game.lock().unwrap();
            assert_eq!(g.s.level, Level::RedRocks);
            // First tick with no boss left.
            g.s.coop.as_mut().unwrap().phase = Phase::Boss;
            g.tick();
            assert_eq!(g.s.coop.as_ref().unwrap().phase, Phase::Won);
            for _ in 0..10 * HZ {
                g.tick();
            }
            let c = g.s.coop.as_ref().unwrap();
            assert_eq!(
                (&c.code, c.host, c.phase, c.stage),
                (&code, host, Phase::Gather, 1)
            );
            assert_eq!(g.s.level, CAMPAIGN[1]);
            assert!(g.s.players.iter().any(|p| p.id == friend));
        }
        let (_, same, _) = r.join(&code, "Cat").unwrap();
        assert!(Arc::ptr_eq(&room, &same));
        assert_eq!(r.arena.game.lock().unwrap().s.humans(), 0);
    }

    #[test]
    fn the_server_has_a_limit() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        assert!((0..MOST).all(|_| r.open("Ann").is_some()));
        assert!(r.open("Ann").is_none());
    }
}
