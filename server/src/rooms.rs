// Every match on this server: the public arena, and one room per campaign.
use crate::game::Game;
use axum::body::Bytes;
use axum::extract::ws::Utf8Bytes;
use rumble_sim::*;
use std::collections::BTreeMap;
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
    json: Vec<u8>,
    sent: Bytes,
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
        let json = serde_json::to_vec(&g.s).unwrap();
        let (round, stains, expired) = (g.round, g.stains.clone(), g.expired);
        // Squeezing takes the longest and needs no game, so players' input can go on.
        drop(g);
        let state = if key.json.is_empty() || key.age >= KEY_EVERY || key.round != round {
            key.number += 1;
            (key.age, key.round) = (0, round);
            key.sent = wire::key(&json, key.number as u8).into();
            key.json = json;
            Bytes::new()
        } else {
            wire::diff(&json, &key.json, key.number as u8).into()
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
            },
        );
        Some((code, room, id))
    }
    /// Join by code, in any case and with stray spaces.
    pub fn join(&self, code: &str, name: &str) -> Result<(String, Arc<Room>, u32), &'static str> {
        let code = code.trim().to_ascii_uppercase();
        let camps = self.camps.lock().unwrap();
        let camp = camps.get(&code).ok_or("nocode")?;
        let id = camp.room.game.lock().unwrap().enlist(name).ok_or("full")?;
        Ok((code, camp.room.clone(), id))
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
    fn the_server_has_a_limit() {
        let r = Rooms::new(Game::with_level(0, Level::Mall));
        assert!((0..MOST).all(|_| r.open("Ann").is_some()));
        assert!(r.open("Ann").is_none());
    }
}
