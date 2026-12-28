use super::*;
mod airport;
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
mod confluence;
mod confluence_huge;
mod coors_huge;
mod larimer;
mod larimer_huge;
mod mall_huge;
mod meow_wolf_huge;
mod red_rocks_huge;
mod tennyson;
mod tennyson_huge;
mod underground;
mod union_station_huge;
mod wash_park_huge;
mod zoo;
mod zoo_huge;

/// Center x and z, full width and depth, then the cover kind.
type Piece = (f32, f32, f32, f32, u8);
/// Pieces on the middle line stand once. The others repeat on both sides of it,
/// so neither team gets the better half. The mall runs along z, so there the
/// other half is `turned` around the center instead.
fn mirrored(middle: &[Piece], pieces: &[Piece], turned: bool) -> Vec<Cover> {
    let cover = |side: f32, &(x, z, w, d, k): &Piece| {
        let z = if turned { side * z } else { z };
        Cover(V(side * x, z), V(w / 2., d / 2.), k)
    };
    let mut out: Vec<_> = middle.iter().map(|p| cover(1., p)).collect();
    for side in [-1., 1.] {
        out.extend(pieces.iter().map(|p| cover(side, p)));
    }
    out
}
/// King of the Hill always has a `huge` layout of its own. The first six arenas
/// keep their Deathmatch layouts in `Level::layout`.
pub(super) fn layout(level: Level, huge: bool) -> Option<Vec<Cover>> {
    let (middle, pieces) = match (level, huge) {
        (Level::Cheesman, false) => (cheesman::MIDDLE, cheesman::PIECES),
        (Level::Cheesman, true) => (cheesman_huge::MIDDLE, cheesman_huge::PIECES),
        (Level::CityPark, false) => (city_park::MIDDLE, city_park::PIECES),
        (Level::CityPark, true) => (city_park_huge::MIDDLE, city_park_huge::PIECES),
        (Level::Zoo, false) => (zoo::MIDDLE, zoo::PIECES),
        (Level::Zoo, true) => (zoo_huge::MIDDLE, zoo_huge::PIECES),
        (Level::Confluence, false) => (confluence::MIDDLE, confluence::PIECES),
        (Level::Confluence, true) => (confluence_huge::MIDDLE, confluence_huge::PIECES),
        (Level::Tennyson, false) => (tennyson::MIDDLE, tennyson::PIECES),
        (Level::Tennyson, true) => (tennyson_huge::MIDDLE, tennyson_huge::PIECES),
        (Level::Larimer, false) => (larimer::MIDDLE, larimer::PIECES),
        (Level::Larimer, true) => (larimer_huge::MIDDLE, larimer_huge::PIECES),
        (Level::ArtMuseum, false) => (art_museum::MIDDLE, art_museum::PIECES),
        (Level::ArtMuseum, true) => (art_museum_huge::MIDDLE, art_museum_huge::PIECES),
        (Level::CasaBonita, false) => (casa_bonita::MIDDLE, casa_bonita::PIECES),
        (Level::CasaBonita, true) => (casa_bonita_huge::MIDDLE, casa_bonita_huge::PIECES),
        (Level::Colfax, false) => (colfax::MIDDLE, colfax::PIECES),
        (Level::Colfax, true) => (colfax_huge::MIDDLE, colfax_huge::PIECES),
        (Level::Airport, false) => (airport::MIDDLE, airport::PIECES),
        (Level::Airport, true) => (airport_huge::MIDDLE, airport_huge::PIECES),
        (Level::Capitol, _) => (capitol::MIDDLE, capitol::PIECES),
        (Level::Underground, _) => (underground::MIDDLE, underground::PIECES),
        (Level::Denver, true) => (union_station_huge::MIDDLE, union_station_huge::PIECES),
        (Level::Coors, true) => (coors_huge::MIDDLE, coors_huge::PIECES),
        (Level::RedRocks, true) => (red_rocks_huge::MIDDLE, red_rocks_huge::PIECES),
        (Level::WashPark, true) => (wash_park_huge::MIDDLE, wash_park_huge::PIECES),
        (Level::MeowWolf, true) => (meow_wolf_huge::MIDDLE, meow_wolf_huge::PIECES),
        (Level::Mall, true) => (mall_huge::MIDDLE, mall_huge::PIECES),
        _ => return None,
    };
    Some(mirrored(middle, pieces, level == Level::Mall))
}
#[test]
fn layouts_leave_room_to_play() {
    let all = Level::ALL.into_iter().flat_map(|l| [(l, false), (l, true)]);
    for (level, huge) in all.chain(Level::CAMPAIGN_ONLY.map(|l| (l, false))) {
        let Some(walls) = layout(level, huge) else {
            continue;
        };
        let k = if huge { HILL_SCALE } else { 1. };
        let least = if huge { 60 } else { 16 };
        assert!(walls.len() >= least, "{level:?} {huge} needs more cover");
        for &Cover(q, r, kind) in &walls {
            assert!((1..=KINDS).contains(&kind), "{level:?} {huge}");
            // Deathmatch teams spawn beyond this line, and a long street goes on past them.
            let (near, far) = (q.0.abs() - r.0, q.0.abs() + r.0);
            let side = if huge { 34. * k } else { 28.4 };
            let beyond = near >= 34. && far <= level.reach(huge).0 - 5.;
            assert!(far <= side || beyond, "{level:?} {huge} {q:?}");
            assert!(q.1.abs() + r.1 <= 23. * k + 1., "{level:?} {huge} {q:?}");
        }
        // Walk the ground in half-unit steps. All of it must connect.
        // The mall is narrower. Buildings fill the sides beyond its zone.
        let wide = match level {
            Level::Mall => 19.,
            _ => level.reach(huge).0 / k - 1.,
        };
        let (nx, nz) = ((wide * k * 2.) as usize, (22. * k * 2.) as usize);
        let (w, h) = (nx * 2 + 1, nz * 2 + 1);
        let open: Vec<bool> = (0..w * h)
            .map(|i| {
                let at = |n: usize, half: usize| (n as f32 - half as f32) * 0.5;
                let p = V(at(i % w, nx), at(i / w, nz));
                walls.iter().all(|&Cover(q, r, _)| {
                    (p.0 - q.0).abs() >= r.0 + 0.44 || (p.1 - q.1).abs() >= r.1 + 0.44
                })
            })
            .collect();
        let start = open.iter().position(|&o| o).unwrap();
        let mut seen = vec![false; w * h];
        let mut next = vec![start];
        seen[start] = true;
        while let Some(i) = next.pop() {
            let (x, y) = (i % w, i / w);
            for (a, b) in [
                (x + 1, y),
                (x.wrapping_sub(1), y),
                (x, y + 1),
                (x, y.wrapping_sub(1)),
            ] {
                if a < w && b < h && open[b * w + a] && !seen[b * w + a] {
                    seen[b * w + a] = true;
                    next.push(b * w + a);
                }
            }
        }
        let total = open.iter().filter(|&&o| o).count();
        assert!(total * 2 > w * h, "{level:?} {huge} is too crowded");
        if let Some(i) = (0..w * h).find(|&i| open[i] && !seen[i]) {
            let p = V(
                (i % w) as f32 * 0.5 - wide * k,
                (i / w) as f32 * 0.5 - 22. * k,
            );
            panic!("{level:?} {huge}: nobody can walk to {p:?}");
        }
    }
}
