use serde::{Deserialize, Serialize};
pub const HZ: u32 = 30;
pub const ROUND: u32 = 600 * HZ;
pub const BLEED: u32 = 60 * HZ;
pub const INTERMISSION: u32 = 60 * HZ;
pub const FUEL: u32 = 120 * HZ;
pub const ALTITUDE: f32 = 4.;
pub const RAID_RADIUS: f32 = 12.;
pub const TRACKS: [(&str, u32); 4] = [
    ("Voltage Run", 132),
    ("Freight Train", 142),
    ("Night Shift", 88),
    ("Rust & Dust", 96),
];
pub fn radius(kind: u8) -> f32 {
    match kind {
        4 => 5.,
        5 => 5.5,
        _ => RAID_RADIUS,
    }
}
pub const X: f32 = 34.;
pub const Z: f32 = 23.;
// Keep network IDs 2–6 stable for weapon effects.
pub const WEAPONS: [&str; 5] = [
    "Machine gun",
    "Shotgun",
    "Rocket launcher",
    "Grenade",
    "Air raid",
];
pub const STAMINA: u32 = 5 * HZ * 2;
pub const RESPAWN: u32 = 2 * HZ;
pub const LOOT: [&str; 10] = [
    "Armor",
    "Medkit",
    "Overdrive",
    "Rapid fire",
    "Air raid",
    "",
    "MG ammo",
    "Shotgun shells",
    "Rocket",
    "Grenades",
];
pub const MAGS: [u8; 7] = [0, 0, 45, 6, 1, 2, 0];
pub const TEAMS: [&str; 2] = ["Cobalt", "Ember"];
#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct V(pub f32, pub f32);
impl V {
    pub fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    pub fn unit(self) -> V {
        self * (1. / self.len().max(0.001))
    }
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1
    }
    pub fn rot(self, r: f32) -> V {
        V(
            self.0 * r.cos() - self.1 * r.sin(),
            self.1 * r.cos() + self.0 * r.sin(),
        )
    }
    pub fn clamp(self) -> V {
        V(
            self.0.clamp(-X + 0.5, X - 0.5),
            self.1.clamp(-Z + 0.5, Z - 0.5),
        )
    }
}
impl std::ops::Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl std::ops::Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl std::ops::Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        V(self.0 * b, self.1 * b)
    }
}
#[derive(Clone, Copy)]
pub struct Cover(pub V, pub V, pub u8);
pub fn roof_height(kind: u8) -> f32 {
    match kind {
        2 => 1.51,
        3 => 10.,
        4 => 5.6,
        5 => 1.33,
        6 => 2.85,
        7 => 1.65,
        8 => 3.45,
        _ => 2.31,
    }
}
pub fn surface(walls: &[Cover], p: V) -> f32 {
    walls
        .iter()
        .filter_map(|&Cover(q, r, k)| {
            let delta = p - q;
            (delta.0.abs() <= r.0 && delta.1.abs() <= r.1).then(|| roof_height(k))
        })
        .fold(0., f32::max)
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Stain {
    pub victim: u32,
    pub team: usize,
    pub weapon: u8,
    pub tick: u32,
    pub p: V,
    pub dir: V,
    pub height: f32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Level {
    #[default]
    Breakwater,
    Denver,
}
impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Self::Breakwater => "BREAKWATER",
            Self::Denver => "UNION STATION",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Breakwater => Self::Denver,
            Self::Denver => Self::Breakwater,
        }
    }
    pub fn cover(self) -> Vec<Cover> {
        if self == Self::Breakwater {
            return map();
        }
        // The station faces the pedestrian plaza. X runs along Wynkoop Street.
        let mut walls = vec![Cover(V(0., -18.5), V(8., 4.5), 3)];
        for side in [-1., 1.] {
            for (x, z, w, d, k) in [
                (17., -20., 18., 6., 4), // station wings
                (20., -10., 5., 3., 6),
                (10., -8., 3., 2., 5),
                (25., -3., 2., 2., 8),
                (15., -2., 2., 2., 8),
                (6., -3., 4., 1.6, 5),
                (10., 4., 5., 2.4, 5),
                (22., 4., 4., 2.5, 6),
                (17., 8., 2., 2., 8),
                (4., 9., 2., 2., 8),
                (26., 12., 4.6, 2., 7),
                (11., 16., 4.6, 2., 7),
                (22., 21., 5., 1.8, 5),
                (3., 20., 4., 1.6, 5),
            ] {
                walls.push(Cover(V(side * x, z), V(w / 2., d / 2.), k));
            }
        }
        walls
    }
}
pub fn map() -> Vec<Cover> {
    let mut out = vec![];
    for k in [-1., 1.] {
        for (x, z, w, d, t) in [
            (5., 4., 6., 2.6, 0),
            (4., -8., 2.6, 6., 1),
            (11., -2., 2., 2., 2),
            (13., 8., 3., 3., 2),
            (15., -14., 6., 3., 0),
            (8., 16., 6., 2.6, 1),
            (20., 2., 2.6, 6., 1),
            (24., -8., 3., 3., 2),
            (23., 12., 6., 2.6, 0),
            (27., 18., 2., 2., 2),
            (27., -17., 2.6, 6., 1),
            (17., -7., 2., 2., 2),
            (1., 19., 2., 2., 2),
            (0., 12., 2., 2., 2),
            (15., 17., 2., 2., 2),
        ] {
            out.push(Cover(V(k * x, k * z), V(w / 2., d / 2.), t));
        }
    }
    out
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Input {
    pub mv: V,
    pub aim: V,
    pub fire: bool,
    pub help: bool,
    #[serde(default)]
    pub sprint: bool,
    #[serde(default)]
    pub thrust: bool,
    #[serde(default)]
    pub use_items: u8,
    pub slot: u8,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Player {
    pub id: u32,
    pub name: String,
    pub team: usize,
    pub bot: bool,
    pub p: V,
    pub dir: V,
    pub hp: i32,
    pub armor: i32,
    pub slot: u8,
    pub kills: u32,
    pub confirm: u32,
    pub saves: u32,
    pub dead: u32,
    pub down: u32,
    pub safe: u32,
    pub speed: u32,
    pub rapid: u32,
    pub load: u32,
    pub rescue: u32,
    pub ammo: [u8; 7],
    pub moving: bool,
    pub reserve: [u16; 7],
    pub stamina: u32,
    pub fuel: u32,
    pub flying: bool,
    pub height: f32,
    #[serde(skip)]
    pub pending_items: u8,
    pub stash: [u16; 4],
    #[serde(skip)]
    pub lift: f32,
    pub sprinting: bool,
    pub exhausted: bool,
    pub fall: V,
    pub hit_weapon: u8,
    #[serde(skip)]
    pub rest: u32,
    #[serde(skip)]
    pub fire_pending: bool,
    #[serde(skip)]
    pub hit_by: u32,
    #[serde(skip)]
    pub cooldown: u32,
    #[serde(skip)]
    pub input: Input,
    #[serde(skip)]
    pub target: u32,
    #[serde(skip)]
    pub last: u32,
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Score {
    pub kills: u32,
    pub saves: u32,
}
impl Score {
    pub fn points(self) -> u32 {
        self.kills * 100 + self.saves * 25
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct DropSite {
    pub p: V,
    pub kind: usize,
    pub timer: u32,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Shot {
    pub p: V,
    pub end: V,
    pub start_h: f32,
    pub end_h: f32,
    pub kind: u8,
    pub time: u32,
    pub owner: u32,
    pub team: usize,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub level: Level,
    pub tick: u32,
    pub left: u32,
    pub pause: u32,
    pub track: usize,
    pub players: Vec<Player>,
    pub scores: [Score; 2],
    pub drops: Vec<DropSite>,
    pub shots: Vec<Shot>,
    pub feed: Vec<(u32, String)>,
}
impl State {
    pub fn winner(&self) -> Option<usize> {
        let [a, b] = self.scores;
        match (a.kills, a.saves).cmp(&(b.kills, b.saves)) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            _ => None,
        }
    }
    pub fn humans(&self) -> usize {
        self.players.iter().filter(|p| !p.bot).count()
    }
}
