// The campaign: one to eight players against everything the server sends.
use crate::*;

pub const SQUAD: usize = 8;
/// Waves of enemies before the speakers.
pub const WAVES: u32 = 3;
/// A downed player has this long to be revived, get a kill or reach a supply.
pub const LAST_STAND: u32 = 25 * HZ;
/// Extra time a player who bled out sits on the ground.
pub const SIT_OUT: u32 = 8 * HZ;
/// Kills without dying that earn a star. Enemies come in crowds here.
pub const SQUAD_STREAK: u32 = 15;
/// Shot kinds that only bosses use.
pub const SHOCKWAVE: u8 = 8;
pub const RECORD: u8 = 9;
pub const SHOCKWAVE_TICKS: u32 = 90;
pub const RECORD_TICKS: u32 = 42;
/// Anyone this far off the ground is above a shockwave.
pub const HOP: f32 = 0.9;
/// How far a shockwave has travelled with `left` ticks to go.
pub fn shockwave(left: f32) -> f32 {
    (SHOCKWAVE_TICKS as f32 - left) / HZ as f32 * 13.
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Soldier,
    /// The headless rider of Red Rocks legend. Runs people down with a hatchet.
    HatchetLady,
    /// A speaker stack that spreads the signal. It cannot move or shoot.
    Speaker,
    DjMarx,
}
impl Role {
    /// How wide a target it is, relative to a soldier.
    pub fn bulk(self) -> f32 {
        match self {
            Self::Soldier => 1.,
            Self::HatchetLady => 1.15,
            Self::Speaker => 1.7,
            Self::DjMarx => 1.9,
        }
    }
    /// Height of the figure, in world units.
    pub fn tall(self) -> f32 {
        match self {
            Self::Soldier => 2.1,
            Self::HatchetLady => 2.3,
            Self::Speaker => 3.5,
            Self::DjMarx => 3.9,
        }
    }
    /// Stays where the script puts it instead of walking around.
    pub fn scripted(self) -> bool {
        matches!(self, Self::Speaker | Self::DjMarx)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Waiting for the host to start. Friends can still join later.
    #[default]
    Gather,
    Wave,
    Speakers,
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
