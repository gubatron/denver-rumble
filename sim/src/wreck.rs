// What explosives do to the arena. The server keeps the list, and both sides work out
// from it which cover is gone.
use super::*;

/// Largest ground area, in the units arenas are drawn in, and roof that a blast can bring
/// down. A bungalow fits. Landmarks, office blocks and highway pillars do not.
const AREA: f32 = 45.;
const ROOF: f32 = 5.;

/// Something that explosives have hit this round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wreck {
    /// Its first piece of cover in `State::plan`.
    pub at: u16,
    /// When it was last hit. Once nothing is `left`, when it blew up.
    pub tick: u32,
    /// How much more it can take.
    #[serde(default, skip_serializing_if = "Wreck::spent")]
    pub left: i32,
}
impl Wreck {
    fn spent(left: &i32) -> bool {
        *left == 0
    }
    pub fn gone(&self) -> bool {
        self.left == 0
    }
}
/// Every piece of the thing that piece `i` belongs to, in order. Pieces that overlap are
/// one thing, such as a round fountain made of three boxes.
pub fn joined(plan: &[Cover], i: usize) -> Vec<usize> {
    let mut out = vec![i];
    let mut next = 0;
    while let Some(&i) = out.get(next) {
        next += 1;
        let Cover(p, r, _) = plan[i];
        for (j, &Cover(q, s, _)) in plan.iter().enumerate() {
            let apart = |d: f32, reach: f32| d.abs() > reach - 0.05;
            if !out.contains(&j) && !apart(p.0 - q.0, r.0 + s.0) && !apart(p.1 - q.1, r.1 + s.1) {
                out.push(j);
            }
        }
    }
    out.sort_unstable();
    out
}
/// Cover that holds up something larger, which would be left hanging in the air. The
/// arenas are symmetric, so places count from the middle. A test in the client's wreck.rs
/// finds what is missing here.
fn pillar(level: Level, Cover(p, r, kind): Cover) -> bool {
    let x = p.0.abs();
    let at = |a: f32, z: f32| (x - a).abs() < 0.05 && (p.1 - z).abs() < 0.05;
    let is = |k: u8, w: f32, d: f32| {
        kind == k && (r.0 * 2. - w).abs() < 0.05 && (r.1 * 2. - d).abs() < 0.05
    };
    match level {
        // Platform canopy and the sleeping car below it.
        Level::Denver => is(23, 1.2, 1.2) || is(26, 14., 3.2),
        // Gate piers of the ballpark.
        Level::Coors => at(15.68, -40.44) || at(31.79, -24.93),
        Level::RedRocks => is(26, 4.4, 7.),
        // Porches between the bungalows.
        Level::WashPark => is(24, 7., 3.5),
        Level::MeowWolf => is(25, 13., 2.6),
        // Stairs of the pavilion.
        Level::Cheesman => is(23, 5.4, 1.4) || is(22, 5.4, 1.4),
        // The broom, and the posts of the picture frame.
        Level::ArtMuseum => is(25, 5., 2.) || is(26, 1.2, 1.2),
        // Engines under a wing.
        Level::Airport => is(24, 4., 1.8),
        // Tanks and what is wired to them.
        Level::Underground => is(24, 6.4, 6.),
        _ => false,
    }
}
/// How much blast it takes to destroy an object, or nothing if it always stands.
pub fn toughness(level: Level, plan: &[Cover], object: &[usize]) -> Option<i32> {
    let parts = || object.iter().map(|&i| plan[i]);
    let side = |f: fn(Cover) -> (f32, f32)| {
        let (lo, hi) = parts()
            .map(f)
            .fold((f32::MAX, f32::MIN), |(lo, hi), (p, r)| {
                (lo.min(p - r), hi.max(p + r))
            });
        hi - lo
    };
    let area = side(|Cover(p, r, _)| (p.0, r.0)) * side(|Cover(p, r, _)| (p.1, r.1));
    let roof = parts().map(|c| roof_height(c.2)).fold(0., f32::max);
    // Kinds 10 to 12 are a stage and natural rock.
    if parts().any(|c| pillar(level, c))
        || area > AREA
        || roof > ROOF
        || parts().any(|c| (10..=12).contains(&c.2))
    {
        return None;
    }
    Some(match area * roof {
        // Benches, planters, kiosks and cars: any explosion close by.
        v if v < 40. => 75,
        // Buses, food trucks and huts: an air raid, or two of anything else.
        v if v < 100. => 220,
        // Small houses.
        _ => 380,
    })
}
impl State {
    /// The cover of a damaged or destroyed object, in world units.
    pub fn wrecked(&self, w: &Wreck) -> Vec<Cover> {
        let (plan, unit) = self.plan();
        if w.at as usize >= plan.len() {
            return vec![];
        }
        let world = |i: usize| Cover(plan[i].0 * unit, plan[i].1 * unit, plan[i].2);
        joined(&plan, w.at as usize)
            .into_iter()
            .map(world)
            .collect()
    }
    /// Whether each piece of cover in `plan` has been destroyed.
    pub fn rubble(&self, plan: &[Cover]) -> Vec<bool> {
        let mut gone = vec![false; plan.len()];
        for w in self.wrecks.iter().filter(|w| w.gone()) {
            if (w.at as usize) < plan.len() {
                for i in joined(plan, w.at as usize) {
                    gone[i] = true;
                }
            }
        }
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_plan() -> impl Iterator<Item = (Level, bool, Vec<Cover>)> {
        Level::ALL
            .into_iter()
            .chain([Level::Underground])
            .flat_map(|level| [false, true].map(|hill| (level, hill)))
            .map(|(level, hill)| {
                let s = State {
                    level,
                    hill,
                    ..Default::default()
                };
                (level, hill, s.plan().0)
            })
    }
    #[test]
    fn every_arena_has_things_to_blow_up_and_things_that_stand() {
        for (level, hill, plan) in every_plan() {
            let breaks = |i| toughness(level, &plan, &joined(&plan, i)).is_some();
            let n = (0..plan.len()).filter(|&i| breaks(i)).count();
            assert!(n >= 8, "{level:?} {hill}: only {n} of {}", plan.len());
            for (i, &Cover(_, _, kind)) in plan.iter().enumerate() {
                // Cars, planters, stalls, benches. Then landmarks, cliffs and pillars.
                if matches!(kind, 3 | 4 | 10..=12 | 18 | 19 | 21 | 27..=30) {
                    assert!(!breaks(i), "{level:?} {hill} {i} must stand");
                }
            }
        }
    }
    #[test]
    fn overlapping_pieces_are_one_object() {
        let c = |x, w, k| Cover(V(x, 0.), V(w, 1.), k);
        let plan = [c(0., 2., 22), c(9., 1., 7), c(3., 2., 22), c(11., 1., 7)];
        assert_eq!(joined(&plan, 0), [0, 2]);
        assert_eq!(joined(&plan, 2), [0, 2]);
        assert_eq!(joined(&plan, 1), [1], "side by side is not one thing");
        // Whatever leans on a landmark stands with it.
        let plan = [c(0., 2., 22), c(3., 2., 3)];
        assert_eq!(toughness(Level::Denver, &plan, &joined(&plan, 0)), None);
    }
    #[test]
    fn destroyed_cover_is_no_longer_a_wall() {
        let mut s = State {
            level: Level::Colfax,
            ..Default::default()
        };
        let (plan, _) = s.plan();
        let all = s.walls().len();
        let at = plan.iter().position(|c| c.2 == 7).unwrap() as u16;
        let hit = |left| Wreck { at, tick: 9, left };
        s.wrecks = vec![hit(40)];
        assert_eq!(s.walls().len(), all, "damaged, but standing");
        s.wrecks = vec![hit(0)];
        assert_eq!(s.walls().len(), all - 1);
        // A damaged message must not bring the browser down.
        s.wrecks[0].at = u16::MAX;
        assert_eq!(s.walls().len(), all);
    }
}
