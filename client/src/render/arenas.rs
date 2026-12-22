use super::*;
mod art_museum;
mod art_museum_huge;
mod casa_bonita;
mod casa_bonita_huge;
mod cheesman;
mod cheesman_huge;
mod city_park;
mod city_park_huge;
mod colfax;
mod colfax_huge;
mod confluence;
mod confluence_huge;
mod larimer;
mod larimer_huge;
mod tennyson;
mod tennyson_huge;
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
pub fn scene(level: Level, huge: bool) -> Option<Scene> {
    let a = arena(level)?;
    Some(match (level, huge) {
        (Level::Cheesman, true) => cheesman_huge::SCENE,
        (Level::CityPark, true) => city_park_huge::SCENE,
        (Level::Zoo, true) => zoo_huge::SCENE,
        (Level::Confluence, true) => confluence_huge::SCENE,
        (Level::Tennyson, true) => tennyson_huge::SCENE,
        (Level::Larimer, true) => larimer_huge::SCENE,
        (Level::ArtMuseum, true) => art_museum_huge::SCENE,
        (Level::CasaBonita, true) => casa_bonita_huge::SCENE,
        (Level::Colfax, true) => colfax_huge::SCENE,
        _ => Scene {
            focus: a.focus,
            reach: a.reach,
            signs: a.signs,
            build: a.build,
            live: a.live,
        },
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
        _ => return None,
    })
}
pub(super) fn build(ground: u32, scene: Scene, layout: &[Cover], huge: bool) -> Mesh {
    let mut m = Mesh(vec![], vec![], Finish::Scenery, vec![]);
    let k = if huge { HILL_SCALE } else { 1. };
    m.bx([0., -0.2, 0.], [145. * k, 0.39, 145. * k], ground);
    (scene.build)(&mut m, layout);
    colorado::covers(&mut m, layout);
    if huge {
        colorado::border(&mut m, V(34., 23.) * k);
    } else {
        colorado::bounds(&mut m);
    }
    m
}
