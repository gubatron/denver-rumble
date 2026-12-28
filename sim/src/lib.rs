pub mod arsenal;
pub mod wire;
use serde::{Deserialize, Serialize};
mod arenas;
mod coop;
mod moves;
mod stages;
mod wreck;
pub use coop::*;
pub use moves::*;
pub use stages::*;
pub use wreck::*;
pub const HZ: u32 = 30;
pub const MINUTE: u32 = 60 * HZ;
pub const HILL_ROUND: u32 = 10 * MINUTE;
pub const ROUND: u32 = 300 * HZ;
pub const BLEED: u32 = 15 * HZ;
/// Break after a Deathmatch, and after King of the Hill.
pub const INTERMISSION: u32 = 30 * HZ;
pub const HILL_INTERMISSION: u32 = INTERMISSION;
pub const FUEL: u32 = 120 * HZ;
pub const ALTITUDE: f32 = 4.;
pub const RAID_TICKS: u32 = 24;
pub const RAID_SECONDS: f32 = RAID_TICKS as f32 / HZ as f32;
// The visible terminal approach starts mid-fall. One world unit is one metre.
pub fn raid_height(ticks_left: f32) -> f32 {
    const G: f32 = 9.80665;
    const ENTRY_SPEED: f32 = 32.;
    let remaining = (ticks_left / HZ as f32).clamp(0., RAID_SECONDS);
    remaining * (ENTRY_SPEED + G * (RAID_SECONDS - 0.5 * remaining))
}
pub const RAID_RADIUS: f32 = 12.;
/// Blood marks fade out and disappear this long after they land.
pub const BLOOD: u32 = 90 * HZ;
/// Songs in web/music, in the order of their file names.
/// The songs. Those after the first `ROTATION` belong to one arena, see `Level::song`,
/// or to the moment after a boss falls.
pub const TRACKS: [&str; 10] = [
    "Voltage Run",
    "Freight Train",
    "Night Shift",
    "Rust & Dust",
    "Mile High",
    "Neon Canyon",
    "Black Ice",
    "Front Range",
    "Sopapilla Stomp",
    "Victory Lap",
];
pub const ROTATION: usize = 8;
pub const VICTORY: usize = 9;
pub fn radius(kind: u8) -> f32 {
    match kind {
        4 => 5.,
        5 => 5.5,
        _ => RAID_RADIUS,
    }
}
// Author scenery in the original grid. Scale horizontal dimensions only.
pub const SCALE: f32 = 1.224_744_9; // sqrt(1.5)
pub const HILL_SCALE: f32 = 2.236_068; // sqrt(5), relative to a deathmatch
pub const FLIGHT: u32 = 10 * HZ;
pub const DROP_HEIGHT: f32 = 18.;
pub const X: f32 = 34. * SCALE;
pub const Z: f32 = 23. * SCALE;
// Keep network IDs 2–6 stable for weapon effects.
pub const WEAPONS: [&str; 7] = [
    "Machine gun",
    "Shotgun",
    "Rocket launcher",
    "Grenade",
    "Air raid",
    "Flamethrower",
    "Chainsaw",
];
/// Weapon slots, as in `Player.slot`. Slots start at 2.
pub const FLAMER: u8 = 7;
pub const CHAINSAW: u8 = 8;
pub const LAST_SLOT: u8 = CHAINSAW;
/// Slots in the order of the number keys, the wheel and the weapon bar.
pub const RACK: [u8; 7] = [2, 3, 4, 5, CHAINSAW, FLAMER, 6];
/// Slots with magazines and spare packs.
pub const PACKED: [usize; 5] = [2, 3, 4, 5, FLAMER as usize];
/// What these two leave in `Shot.kind` and `Player.hit_weapon`. The numbers in
/// between belong to explosions and campaign attacks.
pub const FLAME: u8 = 12;
pub const SAW: u8 = 13;
pub const FLAME_REACH: f32 = 8.5;
pub const SAW_REACH: f32 = 3.4;
/// How long someone keeps burning after the last lick of flame.
pub const BURN: u32 = 4 * HZ;
/// Looks to choose from. Zero is plain armor.
pub const HEROES: [&str; 6] = [
    "Rocket Baron",
    "Glad Sad",
    "Joe Brogan",
    "Ben Sharpiro",
    "Jordan Lobsterson",
    "El León",
];
/// The one in `HEROES`, counted from one, who starts with a chainsaw in hand.
pub const LION: u8 = 6;
/// Whether a hit throws the body apart.
pub fn explosive(weapon: u8) -> bool {
    (4..FLAME).contains(&weapon) || weapon == ROCKET
}
/// Seven and a half seconds of sprinting, or ten of getting it back.
pub const STAMINA: u32 = 30 * HZ;
pub const RUN: u32 = 4;
pub const REST: u32 = 3;
/// How long a grenade is in the air.
pub const GRENADE: u32 = 42;
/// Health below this uses up a medkit.
pub const HURT: i32 = 50;
pub const RESPAWN: u32 = 2 * HZ;
/// Invincibility after a respawn, so nobody can camp at the spawn area. Shooting keeps it.
pub const FRESH: u32 = 5 * HZ;
/// Kills in a row, without dying, that earn an invincibility star.
pub const STREAK: u32 = 5;
/// How long a star waits for the player who earned it.
pub const STAR: u32 = 30 * HZ;
pub const INVINCIBLE: u32 = 30 * HZ;
/// Index of the star in `LOOT`.
pub const STAR_KIND: usize = 5;
/// What a fallen player leaves behind in King of the Hill. Index in `LOOT`.
pub const BAG_KIND: usize = 10;
pub const LOOT: [&str; 12] = [
    "Armor",
    "Medkit",
    "Overdrive",
    "Rapid fire",
    "Air raid",
    "Invincibility",
    "MG ammo",
    "Shotgun shells",
    "Rockets",
    "Grenades",
    "Loot",
    "Fuel",
];
/// The chainsaw never runs out, so its one round is never spent.
pub const MAGS: [u8; 9] = [0, 0, 45, 6, 1, 2, 0, 60, 1];
/// How many spare magazines a supply for this slot holds. A magazine of the launcher is one rocket.
pub fn supply(slot: usize) -> u16 {
    if slot == 4 { 3 } else { 1 }
}
pub const TEAMS: [&str; 2] = ["Cobalt", "Amber"];
#[derive(Default, Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct V(pub f32, pub f32);
/// Browsers get lengths to the centimetre. The digits beyond that cannot be seen, and they
/// are random, so they would be a third of all data sent.
impl Serialize for V {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        (cm(self.0), cm(self.1)).serialize(s)
    }
}
fn cm(x: f32) -> f32 {
    (x * 100.).round() / 100.
}
fn short<S: serde::Serializer>(x: &f32, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f32(cm(*x))
}
impl V {
    pub fn len(self) -> f32 {
        // Browsers have an instruction for the root, but not for hypot.
        (self.0 * self.0 + self.1 * self.1).sqrt()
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
    /// The nearest place inside an arena that reaches `half` from its middle: `State::half`.
    pub fn bounded(self, half: V) -> V {
        let V(x, z) = half;
        V(
            self.0.clamp(-x + 0.5, x - 0.5),
            self.1.clamp(-z + 0.5, z - 0.5),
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
/// The highest cover kind.
pub const KINDS: u8 = 30;
pub fn roof_height(kind: u8) -> f32 {
    match kind {
        2 => 1.51,
        3 => 10.,
        4 => 5.6,
        5 => 1.33,
        6 => 2.85,
        7 => 1.65,
        8 => 3.45,
        9 => 1.65,
        10 => 1.18,
        11 => 3.8,
        12 => 2.6,
        13 => 2.15,
        14 => 1.25,
        15 => 3.15,
        16 => 1.32,
        17 => 1.45,
        18 => 8.,
        19 => 6.,
        20 => 3.1,
        21 => 11.,
        // Plain blocks that each newer arena draws in its own way.
        22 => 1.2,
        23 => 1.7,
        24 => 2.4,
        25 => 3.2,
        26 => 4.6,
        27 => 6.,
        28 => 8.,
        29 => 10.,
        30 => 12.,
        _ => 2.31,
    }
}
/// True when standing exactly at the height of any roof a player can land on.
pub fn on_roof(height: f32) -> bool {
    height > 0. && (1..=KINDS).any(|k| height == roof_height(k))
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
/// How far a shot gets from `p` towards `d`. Clips against each cover footprint
/// and tests the height across that interval.
pub fn ray(walls: &[Cover], p: V, d: V, range: f32, h0: f32, h1: f32) -> f32 {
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
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Stain {
    /// Zero for a pool, otherwise the amount left on a boot (1 through 8).
    #[serde(default)]
    pub print: u8,
    pub victim: u32,
    pub team: usize,
    pub weapon: u8,
    #[serde(default)]
    pub point_blank: bool,
    pub tick: u32,
    pub p: V,
    pub dir: V,
    #[serde(serialize_with = "short")]
    pub height: f32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Level {
    #[default]
    Denver,
    Coors,
    RedRocks,
    WashPark,
    MeowWolf,
    Mall,
    Cheesman,
    CityPark,
    Zoo,
    Confluence,
    Tennyson,
    Larimer,
    ArtMuseum,
    CasaBonita,
    Colfax,
    Airport,
    /// Under the airport. Only the campaign goes there.
    Underground,
    /// Where the squad goes from the mall. Also only in the campaign.
    Capitol,
}
impl Level {
    /// Places that only the campaign visits.
    pub const CAMPAIGN_ONLY: [Self; 2] = [Self::Underground, Self::Capitol];
    pub const ALL: [Self; 16] = [
        Self::Denver,
        Self::Coors,
        Self::RedRocks,
        Self::WashPark,
        Self::MeowWolf,
        Self::Mall,
        Self::Cheesman,
        Self::CityPark,
        Self::Zoo,
        Self::Confluence,
        Self::Tennyson,
        Self::Larimer,
        Self::ArtMuseum,
        Self::CasaBonita,
        Self::Colfax,
        Self::Airport,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Denver => "UNION STATION",
            Self::Coors => "COORS FIELD",
            Self::RedRocks => "RED ROCKS",
            Self::WashPark => "WASH PARK",
            Self::MeowWolf => "MEOW WOLF",
            Self::Mall => "16TH ST MALL",
            Self::Cheesman => "CHEESMAN PARK",
            Self::CityPark => "CITY PARK",
            Self::Zoo => "DENVER ZOO",
            Self::Confluence => "CONFLUENCE PARK",
            Self::Tennyson => "TENNYSON STREET",
            Self::Larimer => "LARIMER STREET",
            Self::ArtMuseum => "ART MUSEUM",
            Self::CasaBonita => "CASA BONITA",
            Self::Colfax => "COLFAX AVENUE",
            Self::Airport => "DENVER AIRPORT",
            Self::Underground => "THE UNDERGROUND",
            Self::Capitol => "THE CAPITOL",
        }
    }
    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&l| l == self);
        Self::ALL[i.map_or(0, |i| i + 1) % Self::ALL.len()]
    }
    /// How far the ground reaches from the middle, in the grid arenas are drawn in.
    pub fn reach(self, hill: bool) -> V {
        match (self, hill) {
            (_, true) => V(34., 23.) * HILL_SCALE,
            // The longest avenue in the country.
            (Self::Colfax, false) => V(68., 23.),
            _ => V(34., 23.),
        }
    }
    /// The song that always plays here.
    pub fn song(self) -> Option<usize> {
        (self == Self::CasaBonita).then_some(8)
    }
    pub fn cover(self) -> Vec<Cover> {
        self.layout()
            .into_iter()
            .map(|Cover(q, r, k)| Cover(q * SCALE, r * SCALE, k))
            .collect()
    }
    pub fn layout(self) -> Vec<Cover> {
        if let Some(layout) = arenas::layout(self, false) {
            return layout;
        }
        if self == Self::Mall {
            let mut v = Vec::new();
            for s in [-1., 1.] {
                // The transit corridor runs along +Z, down and right on screen.
                for end in [-1., 1.] {
                    v.push(Cover(V(24.5 * s, 13.5 * end), V(9.5, 9.5), 21));
                }
                v.push(Cover(V(27. * s, 0.), V(7., 4.), 21));
                for (x, z, w, d, k) in [
                    (2.7, 9., 2.6, 8.6, 20),
                    (-6., 13., 2., 2., 8),
                    (6., 14., 2., 2., 8),
                    (-10.5, 8., 4., 2.6, 6),
                    (10., 6., 3.8, 1.6, 5),
                    (-6., 5., 2., 2., 8),
                    (7., 0., 2., 2., 8),
                    (13., -13., 2., 2., 8),
                    (15., 0., 4., 1.6, 5),
                ] {
                    v.push(Cover(V(s * x, s * z), V(w / 2., d / 2.), k));
                }
            }
            return v;
        }

        if self != Self::Denver {
            // Half layouts reflected about the north-south axis. Dimensions are full spans.
            let mut out = Vec::new();
            let pieces: &[(f32, f32, f32, f32, u8)] = match self {
                Self::Coors => {
                    out.push(Cover(V(0., -19.), V(8., 4.), 3));
                    &[
                        (17., -20., 18., 6., 4),
                        (20., -12., 4., 2.6, 6),
                        (9., -9., 2., 2., 8),
                        (4., -6., 4., 1.6, 5),
                        (15., -4., 2., 5., 9),
                        (24., -2., 4., 2.5, 6),
                        (7., 2., 3., 1.4, 9),
                        (19., 5., 4., 1.6, 5),
                        (12., 9., 4., 2.6, 6),
                        (25., 11., 4.6, 2., 7),
                        (6., 15., 4.6, 2., 7),
                        (17., 19., 2., 2., 8),
                        (22., 20., 2., 2., 8),
                    ]
                }
                Self::RedRocks => {
                    out.push(Cover(V(0., -18.), V(10., 4.8), 10));
                    &[
                        (14., -17., 4., 5., 11),
                        (23., -13., 6., 3., 12),
                        (18., -7., 3., 4., 11),
                        (8., -9., 2.6, 2., 13),
                        (3., -4., 3., 1.6, 13),
                        (12., -1., 5., 1.5, 14),
                        (24., 1., 3., 5., 12),
                        (6., 5., 6., 1.5, 14),
                        (18., 6., 6., 1.5, 14),
                        (12., 11., 6., 1.5, 14),
                        (24., 12., 4., 3., 11),
                        (4., 17., 3., 3., 13),
                        (17., 19., 6., 1.5, 14),
                    ]
                }
                Self::MeowWolf => {
                    for (i, width) in [3., 5., 7., 9., 11.].into_iter().enumerate() {
                        out.push(Cover(V(0., -10.5 + i as f32 * 3.), V(width, 1.5), 18));
                    }
                    &[
                        (13., -11., 1.6, 1.6, 19),
                        (17., 0., 1.6, 1.6, 19),
                        (21., 11., 1.6, 1.6, 19),
                        (22., -17., 1.6, 1.6, 19),
                        (6., -17., 1.6, 1.6, 19),
                        (23., -9., 4.6, 2., 7),
                        (25., -2., 2., 2., 8),
                        (24., 5., 4., 2.6, 6),
                        (13., 8., 4., 1.6, 5),
                        (4., 10., 4.6, 2., 7),
                        (9., 16., 2., 2., 8),
                        (18., 18., 4., 2.6, 6),
                        (26., 15., 4., 1.6, 5),
                    ]
                }
                Self::WashPark => &[
                    (25., -17., 2., 2., 8),
                    (19., -12., 4., 3., 15),
                    (10., -17., 2., 2., 8),
                    (4., -15., 3., 1.4, 16),
                    (13., -6., 2., 2., 8),
                    (24., -4., 4., 1.6, 16),
                    (7., -2., 2., 2., 17),
                    (18., 3., 2., 2., 17),
                    (25., 9., 2., 2., 8),
                    (11., 9., 4., 3., 15),
                    (4., 13., 2., 2., 8),
                    (16., 17., 4., 1.6, 16),
                    (22., 18., 2., 2., 8),
                ],
                _ => unreachable!(),
            };
            for side in [-1., 1.] {
                for &(x, z, w, d, k) in pieces {
                    out.push(Cover(V(side * x, z), V(w / 2., d / 2.), k));
                }
            }
            return out;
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
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Input {
    pub mv: V,
    pub aim: V,
    pub fire: bool,
    #[serde(default)]
    pub sprint: bool,
    #[serde(default)]
    pub thrust: bool,
    /// Use the signature move.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub special: bool,
    pub slot: u8,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Player {
    pub id: u32,
    pub name: String,
    pub team: usize,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bot: bool,
    pub p: V,
    pub dir: V,
    pub hp: i32,
    /// Full health. Zero means the usual 100.
    #[serde(default)]
    pub max: i32,
    #[serde(default)]
    pub role: Role,
    /// A look from `HEROES`, counted from one.
    #[serde(default)]
    pub hero: u8,
    /// How ready the signature move is, up to `READY`, and ticks left of the one going on.
    #[serde(default, skip_serializing_if = "zero")]
    pub charge: u8,
    #[serde(default, skip_serializing_if = "none")]
    pub act: u32,
    /// The exact charge in ticks. Only the percentage goes over the wire.
    #[serde(skip)]
    pub energy: u32,
    #[serde(skip)]
    pub special_pending: bool,
    /// Ticks left on fire, and who lit it.
    #[serde(default, skip_serializing_if = "none")]
    pub burn: u32,
    #[serde(skip)]
    pub lit_by: u32,
    /// Ticks left of walking at half speed.
    #[serde(default, skip_serializing_if = "none")]
    pub slow: u32,
    /// The campaign so far.
    #[serde(default, skip_serializing_if = "Run::is_empty")]
    pub run: Run,
    /// Tick of joining this stage, kills when they stopped counting, and which campaign `run` is from.
    #[serde(skip)]
    pub joined: u32,
    #[serde(skip)]
    pub counted: Option<u32>,
    #[serde(skip)]
    pub lap: u32,
    /// A note that one scripted boss keeps for itself.
    #[serde(skip)]
    pub wait: u32,
    pub armor: i32,
    pub slot: u8,
    #[serde(default, skip_serializing_if = "none")]
    pub kills: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub deaths: u32,
    /// Spares. One is used whenever health drops below `HURT`.
    #[serde(default)]
    pub medkits: u16,
    /// Kills since the last death.
    #[serde(default, skip_serializing_if = "none")]
    pub streak: u32,
    /// Ticks of invincibility left.
    #[serde(default, skip_serializing_if = "none")]
    pub power: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aboard: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chute: bool,
    #[serde(default, skip_serializing_if = "none")]
    pub eliminated: u32,
    #[serde(skip)]
    pub landing: V,
    /// Position and tick of the last progress a bot made outside combat.
    #[serde(skip)]
    pub progress: (V, u32),
    #[serde(default, skip_serializing_if = "none")]
    pub confirm: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub saves: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub dead: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub down: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub safe: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub speed: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub rapid: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub load: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub rescue: u32,
    pub ammo: [u8; 9],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moving: bool,
    pub reserve: [u16; 9],
    pub stamina: u32,
    pub fuel: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flying: bool,
    #[serde(default, skip_serializing_if = "nothing", serialize_with = "short")]
    pub height: f32,
    #[serde(skip)]
    pub bloody_steps: u8,
    #[serde(skip)]
    pub recoil: V,
    #[serde(skip)]
    pub recoil_ticks: u32,
    #[serde(skip)]
    pub stride: f32,
    #[serde(skip)]
    pub left_foot: bool,
    #[serde(skip)]
    pub wet_until: u32,
    #[serde(skip)]
    pub lift: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sprinting: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exhausted: bool,
    pub fall: V,
    pub hit_weapon: u8,
    /// The killer for this death, including zero for the zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub killer_id: Option<u32>,
    /// Ticks of the latest hit on a weakness and of the latest from behind, or zero.
    #[serde(default, skip_serializing_if = "none")]
    pub weak: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub back: u32,
    /// Tick of the latest damage, or zero. Drives the hit flash and blood mist.
    #[serde(default, skip_serializing_if = "none")]
    pub hurt: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub point_blank: bool,
    /// What the last bag held, shown to whoever took it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub haul: String,
    #[serde(skip)]
    pub haul_until: u32,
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
/// Everything a fallen player was carrying.
#[derive(Clone, Copy, Default)]
pub struct Bag {
    pub armor: i32,
    /// Spare packs by weapon slot.
    pub packs: [u16; 9],
    pub raids: u8,
    pub medkits: u16,
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct DropSite {
    pub p: V,
    pub kind: usize,
    pub timer: u32,
    /// Only this player sees and collects the drop. Zero is everyone.
    #[serde(default)]
    pub owner: u32,
    /// Tick when an unclaimed star vanishes. Zero is never.
    #[serde(default)]
    pub until: u32,
    #[serde(skip)]
    pub bag: Bag,
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Shot {
    pub p: V,
    pub end: V,
    #[serde(serialize_with = "short")]
    pub start_h: f32,
    #[serde(serialize_with = "short")]
    pub end_h: f32,
    pub kind: u8,
    pub time: u32,
    pub owner: u32,
    pub team: usize,
    /// The rest is for campaign attacks. Radius, or half the width of a lane.
    #[serde(default, skip_serializing_if = "nothing")]
    pub size: f32,
    /// Ticks it lasts in all. It strikes when `time` comes down to `after`.
    #[serde(default, skip_serializing_if = "none")]
    pub span: u32,
    #[serde(default, skip_serializing_if = "none")]
    pub after: u32,
    /// Lets one stage draw several attacks of the same kind differently.
    #[serde(default, skip_serializing_if = "none")]
    pub style: u32,
    #[serde(skip)]
    pub power: i32,
    /// Ticks of half speed for whoever is hit.
    #[serde(skip)]
    pub chill: u32,
    /// Players higher than this are missed. Zero reaches everyone.
    #[serde(skip)]
    pub reach: f32,
    /// Ends in an explosion.
    #[serde(skip)]
    pub boom: bool,
}
fn nothing(x: &f32) -> bool {
    *x == 0.
}
fn zero(x: &u8) -> bool {
    *x == 0
}
fn none(x: &u32) -> bool {
    *x == 0
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub level: Level,
    #[serde(default)]
    pub hill: bool,
    pub tick: u32,
    pub left: u32,
    pub pause: u32,
    pub track: usize,
    pub players: Vec<Player>,
    pub scores: [Score; 2],
    pub drops: Vec<DropSite>,
    pub shots: Vec<Shot>,
    pub feed: Vec<(u32, String)>,
    /// What explosives have damaged or destroyed this round.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrecks: Vec<Wreck>,
    /// Set while this is a campaign instead of a match between players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coop: Option<Coop>,
}
impl State {
    pub fn scale(&self) -> f32 {
        SCALE * if self.hill { HILL_SCALE } else { 1. }
    }
    /// How far the ground reaches from the middle.
    pub fn half(&self) -> V {
        self.level.reach(self.hill) * SCALE
    }
    /// The size of one unit of the map, which is always 68 wide.
    pub fn chart(&self) -> f32 {
        self.half().0 / 34.
    }
    /// Cover as built, in the units its arena was drawn in, and the size of one unit.
    pub fn plan(&self) -> (Vec<Cover>, f32) {
        match arenas::layout(self.level, self.hill) {
            Some(built) => (built, SCALE),
            None => (self.level.layout(), SCALE),
        }
    }
    /// Whatever still stands, in world units.
    pub fn walls(&self) -> Vec<Cover> {
        let (plan, unit) = self.plan();
        let gone = self.rubble(&plan);
        plan.into_iter()
            .zip(gone)
            .filter(|(_, gone)| !gone)
            .map(|(Cover(p, r, k), _)| Cover(p * unit, r * unit, k))
            .collect()
    }
    pub fn flight(&self) -> (V, V) {
        let (f, d) = if self.level == Level::Mall {
            (V(0., 1.), 20.)
        } else {
            (V(1., 0.), 31.)
        };
        (
            f * ((2. * self.tick as f32 / FLIGHT as f32 - 1.) * d * self.scale()),
            f,
        )
    }
    pub fn alive(&self) -> usize {
        self.players.iter().filter(|a| a.dead == 0).count()
    }
    pub fn standings(&self) -> Vec<&Player> {
        let mut list: Vec<_> = self.players.iter().collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.rank()));
        list
    }
    pub fn victor(&self) -> Option<&Player> {
        let list = self.standings();
        let first = *list.first()?;
        if list.get(1).is_some_and(|p| p.rank() == first.rank()) {
            None
        } else {
            Some(first)
        }
    }
    pub fn zone(&self) -> V {
        // Ten percentage points of the original area per minute, not per axis.
        let fraction = if self.hill {
            1. - (self.tick / MINUTE).min(9) as f32 * 0.1
        } else {
            1.
        };
        let V(x, z) = self.half();
        let x = if self.level == Level::Mall {
            20. * self.scale()
        } else {
            x
        };
        V(x, z) * fraction.sqrt()
    }
    pub fn outside(&self, p: V) -> bool {
        let r = self.zone();
        self.hill && (p.0.abs() > r.0 || p.1.abs() > r.1)
    }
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

impl Player {
    pub fn full(&self) -> i32 {
        if self.max > 0 { self.max } else { 100 }
    }
    /// Health left, from 0 to 100.
    pub fn health(&self) -> i32 {
        // Whoever still stands shows a sliver.
        (self.hp * 100 / self.full()).clamp(i32::from(self.hp > 0), 100)
    }
    fn loaded(&self, slot: u8) -> bool {
        self.ammo[slot as usize] > 0 || self.reserve[slot as usize] > 0
    }
    /// Keep the selected weapon while it has rounds or spares, else take the closest one to
    /// its left on the rack that does. With nothing there, look to the right.
    pub fn usable_slot(&self, slot: u8) -> u8 {
        if self.loaded(slot) {
            return slot;
        }
        let at = RACK.iter().position(|&k| k == slot).unwrap_or(0);
        let left = RACK[..at].iter().rev();
        left.chain(&RACK[at..])
            .copied()
            .find(|&k| self.loaded(k))
            .unwrap_or(slot)
    }
    /// Whether this kind of hit is the one that a boss cannot stand.
    pub fn weak_to(&self, hit: u8) -> bool {
        let slot = match hit {
            FLAME => FLAMER,
            SAW => CHAINSAW,
            n if n <= 5 => n,
            _ => 0,
        };
        matches!(self.role, Role::Boss(l) if slot > 0 && stage(l).weakness.0 == slot)
    }
    /// Whether something that flies along `way` strikes this one in the back.
    pub fn back_to(&self, way: V) -> bool {
        way.len() > 0.001
            && self.down == 0
            && !self.role.is_target()
            && way.unit().dot(self.dir.unit()) > 0.5
    }
    /// The next weapon with rounds, `step` places along and around the ends.
    pub fn cycle(&self, slot: u8, step: i32) -> u8 {
        let n = RACK.len() as i32;
        let at = RACK.iter().position(|&k| k == slot).unwrap_or(0) as i32;
        (1..n)
            .map(|i| RACK[(at + step * i).rem_euclid(n) as usize])
            .find(|&k| self.loaded(k))
            .unwrap_or(slot)
    }
    pub fn rank(&self) -> (bool, u32, u32, i32) {
        (
            self.dead == 0,
            self.eliminated,
            self.kills,
            self.hp + self.armor,
        )
    }
    /// Too big to saw in half in one go.
    pub fn tough(&self) -> bool {
        matches!(self.role, Role::Boss(_) | Role::Elite(_) | Role::Target(_))
    }
    /// Blown to pieces, so there is no body to draw.
    pub fn in_bits(&self) -> bool {
        self.point_blank || explosive(self.hit_weapon)
    }
    /// Something to hold or collect. Shooting it does nothing.
    pub fn bulletproof(&self) -> bool {
        self.role.is_target() && self.safe > 0
    }
    pub fn opponent(&self, owner: u32, team: usize, hill: bool) -> bool {
        self.id != owner
            && (hill || self.team != team)
            && self.dead == 0
            && !self.aboard
            && !self.chute
    }
}

#[test]
fn the_wheel_skips_empty_weapons_and_wraps() {
    let mut p = Player::default();
    (p.ammo[2], p.reserve[4], p.ammo[6]) = (5, 1, 1);
    assert_eq!([p.cycle(2, 1), p.cycle(4, 1), p.cycle(6, 1)], [4, 6, 2]);
    assert_eq!([p.cycle(2, -1), p.cycle(6, -1), p.cycle(3, -1)], [6, 4, 2]);
    p.ammo[6] = 0;
    p.reserve[4] = 0;
    assert_eq!(p.cycle(2, 1), 2);
}
#[test]
fn the_rack_ends_with_the_air_raid_and_has_the_chainsaw_fifth() {
    let names = RACK.map(|k| WEAPONS[k as usize - 2]);
    assert_eq!((names[4], names[6]), ("Chainsaw", "Air raid"));
    let p = Player {
        ammo: [1; 9],
        ..Default::default()
    };
    let mut slot = RACK[0];
    for next in RACK.into_iter().skip(1).chain([RACK[0]]) {
        slot = p.cycle(slot, 1);
        assert_eq!(slot, next, "every weapon once, in order");
    }
}
#[test]
fn empty_weapon_falls_back_to_the_one_on_its_left() {
    let mut p = Player::default();
    assert_eq!(p.usable_slot(4), 4, "nothing loaded, keep the choice");
    p.ammo[6] = 1;
    p.reserve[3] = 1;
    p.ammo[5] = 1;
    assert_eq!(p.usable_slot(2), 3, "a spare counts as ammo");
    assert_eq!(p.usable_slot(5), 5);
    p.ammo[2] = 1;
    assert_eq!(
        p.usable_slot(4),
        3,
        "the closest on the left, not the first"
    );
    p.reserve[3] = 0;
    assert_eq!(p.usable_slot(4), 2);
}
#[test]
fn every_landable_roof_counts_as_ground() {
    assert!(!on_roof(0.) && !on_roof(ALTITUDE));
    for kind in 1..=KINDS {
        assert!(on_roof(roof_height(kind)));
    }
}
