// How the bosses fight. `sim/src/stages` says who they are.
use super::*;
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

pub(super) struct Script {
    /// Runs every tick for each living boss: its place in the list, and ticks since the fight began.
    pub boss: fn(&mut Game, usize, u32),
    /// Runs every tick of the waves, the objective and the boss fight: hazards of the place.
    pub always: fn(&mut Game, u32),
}
pub(super) fn script(level: Level) -> Script {
    match level {
        Level::RedRocks => red_rocks::SCRIPT,
        Level::CasaBonita => casa_bonita::SCRIPT,
        Level::Tennyson => tennyson::SCRIPT,
        Level::MeowWolf => meow_wolf::SCRIPT,
        Level::Confluence => confluence::SCRIPT,
        Level::Denver => union_station::SCRIPT,
        Level::Coors => coors::SCRIPT,
        Level::Larimer => larimer::SCRIPT,
        Level::Mall => mall::SCRIPT,
        Level::ArtMuseum => art_museum::SCRIPT,
        Level::WashPark => wash_park::SCRIPT,
        Level::Cheesman => cheesman::SCRIPT,
        Level::Colfax => colfax::SCRIPT,
        Level::CityPark => city_park::SCRIPT,
        Level::Zoo => zoo::SCRIPT,
        Level::Airport => airport::SCRIPT,
        Level::Underground => underground::SCRIPT,
        Level::Capitol => capitol::SCRIPT,
    }
}
/// Nothing special happens.
fn calm(_: &mut Game, _: u32) {}
