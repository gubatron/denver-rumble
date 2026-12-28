use super::*;
pub(super) mod airport;
mod airport_huge;
mod art_museum;
mod art_museum_huge;
mod capitol;
mod casa_bonita;
mod casa_bonita_huge;
mod cheesman;
mod cheesman_huge;
mod city_park;
mod city_park_huge;
mod colfax;
mod colfax_huge;
mod colfax_places;
mod confluence;
mod confluence_huge;
mod coors_huge;
mod larimer;
mod larimer_huge;
mod mall_huge;
mod meow_wolf_huge;
mod red_rocks_huge;
pub(super) mod tennyson;
mod tennyson_huge;
mod underground;
mod union_station_huge;
mod wash_park_huge;
mod zoo;
mod zoo_huge;

/// Everything that makes a newer arena look like its place, at Deathmatch size.
/// Positions use the same grid as its layout in `sim/src/arenas`.
pub struct Arena {
    /// Where it is, above the name on the title screen.
    pub area: &'static str,
    /// Where the title screen looks, and how much of the ground fits up the screen.
    pub focus: V,
    pub reach: f32,
    pub(super) ground: u32,
    pub(super) env: fn() -> Env,
    /// Fixed lights: x, z, height, reach, color.
    pub(super) signs: &'static [(f32, f32, f32, f32, u32)],
    /// Scenery, and cover kinds 22 and up.
    pub(super) build: fn(&mut Mesh, &[Cover]),
    /// Whatever moves or flashes, given the time in seconds.
    pub(super) live: fn(&mut Mesh, &mut Vec<Light>, f32),
}
/// The same place built for King of the Hill, five times the ground.
#[derive(Clone, Copy)]
pub struct Scene {
    pub focus: V,
    pub reach: f32,
    pub(super) signs: &'static [(f32, f32, f32, f32, u32)],
    pub(super) build: fn(&mut Mesh, &[Cover]),
    pub(super) live: fn(&mut Mesh, &mut Vec<Light>, f32),
}
/// Where trees drop their leaves on the fight.
pub(super) fn leafy(level: Level) -> bool {
    use Level::*;
    matches!(
        level,
        WashPark | Cheesman | CityPark | Tennyson | Zoo | Confluence | Capitol | Denver
    )
}
pub fn scene(level: Level, huge: bool) -> Option<Scene> {
    Some(match (level, huge) {
        (Level::Denver, true) => union_station_huge::SCENE,
        (Level::Coors, true) => coors_huge::SCENE,
        (Level::RedRocks, true) => red_rocks_huge::SCENE,
        (Level::WashPark, true) => wash_park_huge::SCENE,
        (Level::MeowWolf, true) => meow_wolf_huge::SCENE,
        (Level::Mall, true) => mall_huge::SCENE,
        (Level::Cheesman, true) => cheesman_huge::SCENE,
        (Level::CityPark, true) => city_park_huge::SCENE,
        (Level::Zoo, true) => zoo_huge::SCENE,
        (Level::Confluence, true) => confluence_huge::SCENE,
        (Level::Tennyson, true) => tennyson_huge::SCENE,
        (Level::Larimer, true) => larimer_huge::SCENE,
        (Level::ArtMuseum, true) => art_museum_huge::SCENE,
        (Level::CasaBonita, true) => casa_bonita_huge::SCENE,
        (Level::Colfax, true) => colfax_huge::SCENE,
        (Level::Airport, true) => airport_huge::SCENE,
        _ => {
            let a = arena(level)?;
            Scene {
                focus: a.focus,
                reach: a.reach,
                signs: a.signs,
                build: a.build,
                live: a.live,
            }
        }
    })
}
pub fn arena(level: Level) -> Option<&'static Arena> {
    Some(match level {
        Level::Cheesman => &cheesman::ARENA,
        Level::CityPark => &city_park::ARENA,
        Level::Zoo => &zoo::ARENA,
        Level::Confluence => &confluence::ARENA,
        Level::Tennyson => &tennyson::ARENA,
        Level::Larimer => &larimer::ARENA,
        Level::ArtMuseum => &art_museum::ARENA,
        Level::CasaBonita => &casa_bonita::ARENA,
        Level::Colfax => &colfax::ARENA,
        Level::Airport => &airport::ARENA,
        Level::Underground => &underground::ARENA,
        Level::Capitol => &capitol::ARENA,
        _ => return None,
    })
}
/// Color under everything. It also picks the material.
fn ground_color(level: Level) -> u32 {
    match level {
        Level::Denver => 0x494f54,
        Level::Mall => 0x454853,
        Level::MeowWolf => 0x726b80,
        Level::Coors => 0xc79e80,
        Level::RedRocks => 0xac6948,
        level => arena(level).map_or(0x77aa52, |a| a.ground),
    }
}
pub(super) fn build(level: Level, scene: Scene, layout: &[Cover], huge: bool) -> Mesh {
    let mut m = Mesh(vec![], vec![], Finish::Scenery, vec![]);
    let k = if huge { HILL_SCALE } else { 1. };
    m.bx(
        [0., -0.2, 0.],
        [145. * level.reach(huge).0 / 34., 0.39, 145. * k],
        ground_color(level),
    );
    (scene.build)(&mut m, layout);
    colorado::covers(&mut m, layout);
    if huge {
        colorado::border(&mut m, level.reach(true));
    } else {
        colorado::bounds(&mut m, level.reach(false));
    }
    m
}
