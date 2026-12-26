// The campaign: one to eight players against everything the server sends.
use crate::*;

pub const SQUAD: usize = 8;
/// Waves of enemies before the objective.
pub const WAVES: u32 = 3;
/// A downed player has this long to be revived, get a kill or reach a supply.
pub const LAST_STAND: u32 = BLEED;
/// Kills without dying that earn a star. Enemies come in crowds here.
pub const SQUAD_STREAK: u32 = 15;
/// Shot kinds that only campaign enemies use. All of them warn before they hit.
/// A ring that grows along the ground from `p`. Jump over it, or hide: cover stops it.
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
/// How far a shockwave from `from` gets towards `dir` before cover stops it, up to `range`.
/// Whatever its source stands on does not count.
pub fn shockwave_reach(walls: &[Cover], from: V, dir: V, range: f32) -> f32 {
    walls
        .chunks(1)
        .filter(|one| surface(one, from) == 0.)
        .fold(range, |far, one| ray(one, from, dir, far, 0., 0.))
}
#[test]
fn every_kind_of_cover_stops_a_shockwave() {
    let ahead = V(1., 0.);
    for kind in 1..=KINDS {
        let walls = [Cover(V(10., 0.), V(1., 2.), kind)];
        let reach = |from, dir| shockwave_reach(&walls, from, dir, 39.);
        assert!((reach(V(0., 0.), ahead) - 9.).abs() < 0.01, "kind {kind}");
        assert_eq!(reach(V(0., 0.), V(0., 1.)), 39., "open ground");
        assert_eq!(reach(V(0., 3.), ahead), 39., "past the side");
        assert_eq!(reach(V(10., 0.), ahead), 39., "from on top of it");
    }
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
    /// The boss of the first part fell, and the second part is next.
    Moving,
    Won,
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
    /// Tick when the host started the stage.
    #[serde(default)]
    pub began: u32,
    /// How many times this squad has been through the whole campaign.
    #[serde(skip)]
    pub lap: u32,
}
/// How long the last victory lasts: the front pages, then time to read the score.
pub const FINALE: u32 = 75 * HZ;
/// Seconds on a stage that still earn points for speed. Kills count for as long,
/// or an endless boss fight would be the best place to collect them.
pub const PAR: u32 = 600;
/// What one player earned from the stages won since the campaign began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub points: u32,
    /// Points from the latest stage alone.
    pub latest: u32,
    /// Seconds of play.
    pub time: u32,
    pub kills: u32,
    pub deaths: u32,
    /// One bit for each stage won, so none counts twice.
    pub stages: u32,
}
impl Run {
    /// Speed, kills and staying alive on one stage, in points.
    pub fn worth(time: u32, kills: u32, deaths: u32) -> u32 {
        PAR.saturating_sub(time) * 10 + kills * 20 + 1000u32.saturating_sub(deaths * 250)
    }
    pub fn win(&mut self, stage: usize, time: u32, kills: u32, deaths: u32) {
        self.latest = 0;
        if self.stages >> stage & 1 == 1 {
            return;
        }
        self.latest = Self::worth(time, kills, deaths);
        self.stages |= 1 << stage;
        self.points += self.latest;
        self.time += time;
        self.kills += kills;
        self.deaths += deaths;
    }
    pub fn is_empty(&self) -> bool {
        self.stages == 0
    }
}
#[test]
fn a_stage_counts_once_and_speed_beats_waiting_for_more_to_shoot() {
    let mut run = Run::default();
    run.win(3, 200, 40, 1);
    assert_eq!((run.points, run.latest), (4000 + 800 + 750, 5550));
    run.win(3, 1, 500, 0);
    assert_eq!((run.points, run.latest, run.kills), (5550, 0, 40));
    run.win(4, 5000, 10, 9);
    assert_eq!((run.points, run.stages.count_ones()), (5750, 2));
    // Reinforcements for one player arrive every two and a half seconds at most.
    assert!(Run::worth(100, 10, 0) > Run::worth(125, 20, 0));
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
