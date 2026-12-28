// What each campaign stage is made of. Behaviour lives in `server/src/game/stages`,
// looks in `client/src/render/stages`.
use crate::*;
mod airport;
mod art_museum;
mod capitol;
mod casa_bonita;
mod cheesman;
mod city_park;
mod colfax;
mod confluence;
mod coors;
mod larimer;
mod mall;
mod meow_wolf;
mod red_rocks;
mod tennyson;
mod underground;
mod union_station;
mod wash_park;
mod zoo;

/// The stages in the order the squad crosses Denver, west to east.
pub const CAMPAIGN: [Level; 17] = [
    Level::RedRocks,
    Level::CasaBonita,
    Level::Tennyson,
    Level::MeowWolf,
    Level::Confluence,
    Level::Denver,
    Level::Coors,
    Level::Larimer,
    Level::Mall,
    Level::ArtMuseum,
    Level::WashPark,
    Level::Cheesman,
    Level::Colfax,
    Level::CityPark,
    Level::Zoo,
    Level::Airport,
    Level::Underground,
];
pub fn stage(level: Level) -> &'static Stage {
    match level {
        Level::RedRocks => &red_rocks::STAGE,
        Level::CasaBonita => &casa_bonita::STAGE,
        Level::Tennyson => &tennyson::STAGE,
        Level::MeowWolf => &meow_wolf::STAGE,
        Level::Confluence => &confluence::STAGE,
        Level::Denver => &union_station::STAGE,
        Level::Coors => &coors::STAGE,
        Level::Larimer => &larimer::STAGE,
        Level::Mall => &mall::STAGE,
        Level::ArtMuseum => &art_museum::STAGE,
        Level::WashPark => &wash_park::STAGE,
        Level::Cheesman => &cheesman::STAGE,
        Level::Colfax => &colfax::STAGE,
        Level::CityPark => &city_park::STAGE,
        Level::Zoo => &zoo::STAGE,
        Level::Airport => &airport::STAGE,
        Level::Underground => &underground::STAGE,
        Level::Capitol => &capitol::STAGE,
    }
}
/// Size, strength and habits of one kind of enemy.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub name: &'static str,
    /// Health against a single player. Elites, targets and bosses grow with the squad.
    pub hp: i32,
    /// How wide a target it is, relative to a soldier.
    pub bulk: f32,
    /// Height in world units. A soldier is 2.1.
    pub tall: f32,
    /// Units per second on foot. A soldier enemy does 4.5 and a player 6.2.
    pub pace: f32,
    /// Damage of a blow up close, once a second. Zero for none.
    pub melee: i32,
    /// Carries a gun and uses it.
    pub gun: bool,
    /// Floats this far off the ground. Jump height is about 4.
    pub hover: f32,
    /// Only moves when its script says so.
    pub scripted: bool,
}
pub const SOLDIER: Figure = Figure {
    name: "",
    hp: 70,
    bulk: 1.,
    tall: 2.1,
    pace: 4.5,
    melee: 0,
    gun: true,
    hover: 0.,
    scripted: false,
};
/// What the squad does with the targets between the waves and the boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Shoot them to pieces.
    Smash,
    /// Walk up to each one.
    Collect,
    /// Stay near the first one for this many seconds in all.
    Hold(u32),
}
/// Players this close to a target collect or hold it.
pub const COLLECT: f32 = 1.8;
pub const HOLD: f32 = 5.5;
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    /// Two short sentences for the waiting room.
    pub story: &'static str,
    /// Shown after the boss falls. Points at the next stage.
    pub won: &'static str,
    /// Names for the ordinary soldiers here.
    pub names: &'static [&'static str],
    /// Enemies in each wave for one player.
    pub waves: [u32; WAVES as usize],
    /// The share of a wave that are minions instead of soldiers, 0 to 1.
    pub minions: f32,
    pub minion: Figure,
    /// When the minions are of several kinds: the name of each, and its speed next to
    /// `minion`. They only differ in looks otherwise. Repeat one to see more of it.
    pub breeds: &'static [(&'static str, f32)],
    /// How much bigger and faster the crowd is than usual.
    pub horde: f32,
    /// The wave it starts with. A second part has fewer of them.
    pub first: u32,
    /// Where the squad goes when the boss falls, without a break. This place is then
    /// only the first part of the stage.
    pub then: Option<Level>,
    pub elite: Figure,
    pub target: Figure,
    pub goal: Goal,
    /// Where the targets stand, in the arena's drawing grid.
    pub targets: &'static [V],
    /// What to shout and what to explain when the objective starts.
    pub cue: &'static str,
    pub hint: &'static str,
    pub boss: Figure,
    /// The slot of the one weapon that hurts the boss twice as much, and what to shout then.
    pub weakness: (u8, &'static str),
    /// One boss for each entry: name, place in the drawing grid, height.
    pub bosses: &'static [(&'static str, V, f32)],
    /// How to survive the boss, in a few words.
    pub tip: &'static str,
}
/// Which of its stage's kinds of minion an enemy is: place in `breeds`, name and pace.
pub fn breed(role: Role, id: u32) -> (usize, &'static str, f32) {
    let f = role.figure();
    let kinds = match role {
        Role::Minion(level) => stage(level).breeds,
        _ => &[],
    };
    if kinds.is_empty() {
        return (0, f.name, f.pace);
    }
    let i = id as usize % kinds.len();
    (i, kinds[i].0, kinds[i].1 * f.pace)
}
/// A plain stage to start from.
pub const PLAIN: Stage = Stage {
    story: "",
    won: "",
    names: &[
        "Comrade",
        "Tankie",
        "Commissar",
        "Agitator",
        "Organizer",
        "Podcaster",
    ],
    waves: [6, 9, 12],
    minions: 0.,
    minion: SOLDIER,
    breeds: &[],
    horde: 1.,
    first: 1,
    then: None,
    elite: Figure {
        name: "Commissar",
        hp: 500,
        tall: 2.3,
        bulk: 1.15,
        ..SOLDIER
    },
    target: Figure {
        name: "Relay",
        hp: 600,
        bulk: 1.7,
        tall: 3.5,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    goal: Goal::Smash,
    targets: &[V(-19., 9.), V(1., 14.), V(20., 9.)],
    cue: "Smash the relays!",
    hint: "Smash the relays to cut the signal",
    boss: Figure {
        name: "Boss",
        hp: 3000,
        bulk: 1.9,
        tall: 3.9,
        gun: false,
        scripted: true,
        ..SOLDIER
    },
    weakness: (0, ""),
    bosses: &[("Boss", V(0., 0.), 0.)],
    tip: "Hide behind cover from the shockwaves, or fly over them",
};
#[test]
fn every_stage_is_filled_in() {
    for level in CAMPAIGN.into_iter().chain([Level::Capitol]) {
        let s = stage(level);
        assert!(!s.story.is_empty() && !s.won.is_empty(), "{level:?} story");
        assert!(!s.cue.is_empty() && !s.hint.is_empty() && !s.tip.is_empty());
        assert!(!s.targets.is_empty() && !s.bosses.is_empty() && !s.names.is_empty());
        assert!((0. ..=1.).contains(&s.minions), "{level:?}");
        assert!((1..=WAVES).contains(&s.first) && s.horde >= 1., "{level:?}");
        assert!(s.breeds.iter().all(|b| b.1 > 0.3), "{level:?}");
        // Everybody carries these from the start, unlike air raids.
        assert!(
            matches!(s.weakness.0, 2..=5 | FLAMER | CHAINSAW),
            "{level:?}"
        );
        assert!(!s.weakness.1.is_empty());
        // A part never leads to another stage, or back to itself.
        assert!(
            s.then
                .is_none_or(|l| !CAMPAIGN.contains(&l) && stage(l).then.is_none())
        );
        for f in [s.minion, s.elite, s.target, s.boss] {
            assert!(
                f.hp > 0 && f.bulk > 0. && f.tall > 0.5,
                "{level:?} {}",
                f.name
            );
            // Whatever cannot walk, shoot or hit must be driven by a script.
            assert!(f.scripted || f.gun || f.melee > 0, "{level:?} {}", f.name);
        }
        // The hold and collect circles must be on the map.
        for t in s.targets {
            let V(x, z) = level.reach(false);
            assert!(t.0.abs() < x - 1. && t.1.abs() < z - 1., "{level:?} {t:?}");
        }
    }
}
