// The campaign: one to eight players against everything the server sends.
use crate::*;

pub const SQUAD: usize = 8;
/// Waves of enemies before the objective.
pub const WAVES: u32 = 3;
/// A downed player has this long to be revived, get a kill or reach a supply.
pub const LAST_STAND: u32 = 25 * HZ;
/// Extra time a player who bled out sits on the ground.
pub const SIT_OUT: u32 = 8 * HZ;
/// Kills without dying that earn a star. Enemies come in crowds here.
pub const SQUAD_STREAK: u32 = 15;
/// Shot kinds that only campaign enemies use. All of them warn before they hit.
/// A ring that grows along the ground from `p`. Jump over it.
pub const SHOCKWAVE: u8 = 8;
/// Something thrown from `p` that bursts at `end`.
pub const LOB: u8 = 9;
/// A circle on the ground at `end` that strikes when its time comes.
pub const STRIKE: u8 = 10;
/// A lane from `p` to `end`, `size` wide on each side, that strikes along its length.
pub const BEAM: u8 = 11;
pub const SHOCKWAVE_TICKS: u32 = 90;
/// Anyone this far off the ground is above a shockwave.
pub const HOP: f32 = 0.9;
/// How far a shockwave has travelled with `left` ticks to go.
pub fn shockwave(left: f32) -> f32 {
    (SHOCKWAVE_TICKS as f32 - left) / HZ as f32 * 13.
}

/// Who an enemy is. Each stage describes its own cast in `stages`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Soldier,
    /// The usual enemy of the campaign: blue hair, a red shirt and no job.
    Comrade,
    /// A stage's own kind of small enemy.
    Minion(Level),
    /// Leads the last wave.
    Elite(Level),
    /// What the squad has to smash, hold or collect.
    Target(Level),
    Boss(Level),
}
impl Role {
    pub fn figure(self) -> &'static Figure {
        match self {
            Self::Soldier | Self::Comrade => &SOLDIER,
            Self::Minion(l) => &stage(l).minion,
            Self::Elite(l) => &stage(l).elite,
            Self::Target(l) => &stage(l).target,
            Self::Boss(l) => &stage(l).boss,
        }
    }
    pub fn level(self) -> Option<Level> {
        match self {
            Self::Soldier | Self::Comrade => None,
            Self::Minion(l) | Self::Elite(l) | Self::Target(l) | Self::Boss(l) => Some(l),
        }
    }
    pub fn is_target(self) -> bool {
        matches!(self, Self::Target(_))
    }
    pub fn is_boss(self) -> bool {
        matches!(self, Self::Boss(_))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Waiting for the host to start. Friends can still join later.
    #[default]
    Gather,
    Wave,
    Objective,
    Boss,
    Won,
    Lost,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Coop {
    /// What friends type to join.
    pub code: String,
    /// The player who can start the stage.
    pub host: u32,
    pub phase: Phase,
    pub wave: u32,
    /// Enemies of this wave still to arrive.
    pub queued: u32,
    /// Tick when this phase began, and when a pause in the action ends.
    pub since: u32,
    pub until: u32,
    /// Place in `CAMPAIGN`.
    pub stage: usize,
    /// How much of the objective is done, from 0 to 100.
    pub goal: u32,
}
/// One open campaign, as listed on the title screen.
#[derive(Clone, Serialize, Deserialize)]
pub struct Listing {
    pub code: String,
    pub host: String,
    pub stage: String,
    pub players: usize,
    pub waiting: bool,
}
