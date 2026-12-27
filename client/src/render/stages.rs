// What the campaign adds to each arena: enemies, props and the look of attacks.
use super::models::{Act, Kit};
use super::*;
pub(super) mod airport;
mod art_museum;
mod capitol;
mod casa_bonita;
mod cheesman;
mod city_park;
mod colfax;
mod confluence;
mod coors;
mod folk;
mod larimer;
pub(super) fn slogan(m: &mut Mesh, w: &str, px: f32, c: u32, at: impl Fn(f32, f32) -> Pt) {
    larimer::text(m, w, px, c, at)
}
mod mall;
mod meow_wolf;
mod red_rocks;
mod tennyson;
mod underground;
mod union_station;
mod wash_park;
mod zoo;

pub(super) struct Show {
    /// Armor color of the stage's own enemies when they use the usual fighter.
    pub tint: fn(Role) -> u32,
    /// Whether they keep the soldier's helmet. Without it, `dress` adds a head.
    pub helmet: fn(Role) -> bool,
    /// Extra parts on the usual fighter.
    pub dress: fn(&mut Kit, &Player),
    /// Draws an enemy from scratch and returns true, or returns false to use the fighter.
    /// Solid parts go in the first mesh, `particle`s in the second. Called for the fallen
    /// too (`p.dead > 0`), except targets.
    pub figure: fn(&mut Mesh, &mut Mesh, &Player, &Act) -> bool,
    /// Props that only stand here during the campaign.
    pub scene: fn(&mut Mesh, &mut Mesh, &State, f32),
    /// What a `LOB` looks like in the air: the shot, place, height and time.
    pub missile: fn(&mut Mesh, &mut Mesh, &Shot, V, f32, f32),
    /// Extra drawing for a `STRIKE` or `BEAM`, on top of the warning. The number runs from
    /// 0 to 1 until it strikes, then from 1 to 2 while it fades.
    pub blow: fn(&mut Mesh, &mut Mesh, &Shot, f32, f32),
    /// Color of the warnings on the ground.
    pub warn: u32,
}
pub(super) const PLAIN: Show = Show {
    tint: |role| if role.is_boss() { 0xd01028 } else { 0xc8543c },
    helmet: |_| true,
    dress: |_, _| {},
    figure: |m, _, p, act| {
        if p.role.is_target() {
            relay(m, p, act);
        }
        p.role.is_target()
    },
    scene: |_, _, _, _| {},
    missile: |m, puffs, _, at, h, t| {
        m.oriented(pt(at, h), [0.6; 3], 0x2a2030, V(1., 0.).rot(t * 9.));
        particle(puffs, at, h, 0.5, 0.8, SPARK);
    },
    blow: |_, _, _, _, _| {},
    warn: 0xff3021,
};
pub(super) fn show(level: Level) -> &'static Show {
    match level {
        Level::RedRocks => &red_rocks::SHOW,
        Level::CasaBonita => &casa_bonita::SHOW,
        Level::Tennyson => &tennyson::SHOW,
        Level::MeowWolf => &meow_wolf::SHOW,
        Level::Confluence => &confluence::SHOW,
        Level::Denver => &union_station::SHOW,
        Level::Coors => &coors::SHOW,
        Level::Larimer => &larimer::SHOW,
        Level::Mall => &mall::SHOW,
        Level::ArtMuseum => &art_museum::SHOW,
        Level::WashPark => &wash_park::SHOW,
        Level::Cheesman => &cheesman::SHOW,
        Level::Colfax => &colfax::SHOW,
        Level::CityPark => &city_park::SHOW,
        Level::Zoo => &zoo::SHOW,
        Level::Airport => &airport::SHOW,
        Level::Underground => &underground::SHOW,
        Level::Capitol => &capitol::SHOW,
    }
}
/// A plain transmitter mast, for stages without a target of their own.
fn relay(m: &mut Mesh, p: &Player, act: &Act) {
    let shell = if act.hurt > 0.3 { 0xffffff } else { 0x2c3038 };
    m.drum(p.p, 0.03, 0.3, 1.1, shell, 20);
    m.bx(pt(p.p, 1.6), [0.5, 2.8, 0.5], shell);
    m.glow(|m| m.ring(p.p, 3.1, 0.7 + 0.1 * (act.t * 5.).sin(), 0.08, 0xff2f55, 24));
}
/// The warning on the ground, then whatever the stage adds.
pub(super) fn attack(
    m: &mut Mesh,
    puffs: &mut Mesh,
    level: Level,
    b: &Shot,
    sub_tick: f32,
    t: f32,
) {
    let look = show(level);
    let left = (b.time as f32 - sub_tick).max(0.);
    let wait = (b.span - b.after).max(1) as f32;
    let u = if left > b.after as f32 {
        1. - (left - b.after as f32) / wait
    } else {
        2. - left / b.after.max(1) as f32
    }
    .clamp(0., 2.);
    // The bright line reaches the edge at the moment it strikes.
    let grow = u.min(1.);
    let y = b.end_h + 0.09;
    if u < 1. {
        if b.kind == BEAM {
            let side = (b.end - b.p).unit();
            let side = V(-side.1, side.0) * b.size;
            m.glow(|m| {
                for s in [-1., 1.] {
                    m.line(b.p + side * s, b.end + side * s, y, 0.1, look.warn);
                    let s = s * grow;
                    m.line(b.p + side * s, b.end + side * s, y, 0.07, 0xffcf30);
                }
            });
        } else {
            m.glow(|m| {
                m.ring(b.end, y, b.size, 0.1, look.warn, 48);
                m.ring(
                    b.end,
                    y + 0.01,
                    (b.size * grow).max(0.1),
                    0.07,
                    0xffcf30,
                    40,
                );
            });
        }
    }
    if b.kind == LOB {
        let (at, back) = (b.p + (b.end - b.p) * grow, 1. - grow);
        let h = 0.3 + (b.start_h + 2.) * back + b.end_h * grow + 12. * back * grow;
        (look.missile)(m, puffs, b, at, h, t);
    } else {
        (look.blow)(m, puffs, b, u, t);
    }
}

/// Keep glow and the white damage pulse independent of the casting's material.
fn cast(m: &mut Mesh, p: &Pose, model: Model, at: Pt, size: Pt, k: u32) {
    if m.2 == Finish::Glow && model != Model::EMBER {
        return comrade::slab(m, p, at, size, k);
    }
    if size.iter().any(|v| v.abs() < 0.00001) {
        return;
    }
    let mut q = *p;
    q.o = p.point(at);
    q.x = p.x.map(|v| v * size[0]);
    q.y = p.y.map(|v| v * size[1]);
    q.z = p.z.map(|v| v * size[2]);
    // Stage figures flash by painting their parts white. The operator's hurt
    // channel adds red, including on ordinary white details such as teeth.
    m.model(model, q, Look::of(k));
}

pub(super) fn slab(m: &mut Mesh, p: &Pose, at: Pt, size: Pt, k: u32) {
    cast(m, p, Model::PANEL, at, size, k);
}
fn oval(m: &mut Mesh, p: &Pose, at: Pt, size: Pt, k: u32) {
    cast(
        m,
        p,
        if m.2 == Finish::Glow {
            Model::EMBER
        } else {
            Model::OVAL
        },
        at,
        size,
        k,
    );
}
fn tailor(m: &mut Mesh, p: &Pose, at: Pt, size: Pt, k: u32) {
    cast(m, p, Model::TAILORED, at, size, k);
}

#[test]
fn stage_white_stays_white() {
    let mut m = Mesh::default();
    for shape in [Model::PANEL, Model::OVAL, Model::TAILORED, Model::BILLET] {
        cast(&mut m, &Pose::HOME, shape, [0.; 3], [1.; 3], 0xffffff);
        assert_eq!(&m.1.last().unwrap().data[12..16], &[1., 1., 1., 0.]);
    }
}

#[test]
fn boss_triangles() {
    let atelier = clay::Atelier::new(heroes::CLAY);
    let mut counts = [None; heroes::CLAYS];
    let mut triangles = |level, p: &Player, t| {
        let mut m = Mesh::default();
        let act = Act {
            t,
            ..Default::default()
        };
        if !(show(level).figure)(&mut m, &mut Mesh::default(), p, &act) {
            models::operator(&mut m, p, &models::Gait::default(), act);
        }
        let mut n = m.0.len() / 18;
        for i in m.1 {
            assert!(i.data.iter().all(|v| v.is_finite()));
            n += if i.clay == 0 {
                models::range(i.model).1 as usize / 3
            } else {
                let j = i.clay as usize - 1;
                *counts[j].get_or_insert_with(|| {
                    let (hero, part, detail) = heroes::unclay(j);
                    atelier.part(hero, part, detail).len() / 60
                })
            };
        }
        n
    };
    for level in Level::ALL
        .into_iter()
        .chain([Level::Underground, Level::Capitol])
    {
        for role in [Role::Minion(level), Role::Elite(level)] {
            let mut peak = 0;
            for id in 0..48 {
                let p = Player {
                    role,
                    id,
                    dir: V(1., 0.),
                    hp: 100,
                    max: 100,
                    moving: true,
                    slot: 2,
                    ..Default::default()
                };
                peak = peak.max(triangles(level, &p, 0.83));
            }
            println!("{role:?} {peak}");
            assert!((1..=3500).contains(&peak), "{role:?} {peak}");
        }
    }
    // Additional local snapshots.
    if let Some(dir) = std::env::var_os("RUMBLE_SCENES") {
        for f in std::fs::read_dir(dir).unwrap() {
            let path = f.unwrap().path();
            if !path.to_string_lossy().ends_with(".json") {
                continue;
            }
            let state: State = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            for p in &state.players {
                if let Role::Minion(l) | Role::Elite(l) = p.role {
                    let n = triangles(l, p, state.tick as f32 / HZ as f32);
                    assert!((1..=3500).contains(&n), "{l:?} {n}");
                }
                if let Role::Boss(l) = p.role {
                    let n = triangles(l, p, state.tick as f32 / HZ as f32);
                    println!("SCENE {:?} {n}", path.file_stem().unwrap());
                    assert!((1..12000).contains(&n));
                }
            }
        }
    }
    for level in Level::ALL
        .into_iter()
        .chain([Level::Underground, Level::Capitol])
    {
        let mut peak = 0;
        let names: &[&str] = match level {
            Level::WashPark => &["", "Secretary", "Treasurer"],
            Level::CityPark => &["", "Chairgoose", "Treasurer Gander"],
            _ => &[""],
        };
        for &name in names {
            for slot in 0..=16 {
                for (load, hp, t) in [(0, 100, 0.), (10, 10, 0.8), (30, 50, 1.6)] {
                    let p = Player {
                        role: Role::Boss(level),
                        name: name.into(),
                        id: slot as u32 + 1,
                        dir: V(1., 0.),
                        hp,
                        max: 100,
                        moving: true,
                        slot,
                        load,
                        ..Default::default()
                    };
                    let n = triangles(level, &p, t);
                    peak = peak.max(n);
                }
            }
        }
        println!("{level:?} {peak}");
        assert!((1..12000).contains(&peak), "{level:?} {peak}");
    }
}

/// The operator has just emitted one fighter, torso first. Keep the exact
/// animated transforms and weapon, switching only the clothing on these bones.
fn uniform(k: &mut Kit, p: &Player) {
    if !matches!(p.role, Role::Minion(_) | Role::Elite(_)) {
        return;
    }
    let build = [0.94, 1., 1.08, 1.03][p.id as usize % 4];
    for i in k.m.1.iter_mut().rev() {
        if i.clay != 0 {
            continue;
        }
        let body = i.model == Model::BODY;
        if body {
            i.model = Model::JERKIN;
        } else if let Some(part) = comrade::street_part(i.model) {
            i.model = part;
        } else {
            continue;
        }
        for row in i.data[..12].chunks_exact_mut(4) {
            row[1] *= build;
        }
        if body {
            break;
        }
    }
    let b = k.root.of(k.body);
    let c = |v| if k.hurt { 0xffffff } else { v };
    // Rolled collar and a brass-clasped cross belt, visible from behind.
    let leather = [0x432722, 0x542421, 0x2f2722][p.id as usize / 3 % 3];
    for side in [-1., 1.] {
        let q = b.of(Pose::at(0., 0.18 * side, 0.59).roll(-side * 0.42));
        tailor(k.m, &q, [0.; 3], [0.49, 0.21, 0.23], c(leather));
        let belt = b.of(Pose::at(0.217 * side, 0., 0.347).roll(0.6));
        slab(k.m, &belt, [0.; 3], [0.053, 0.094, 0.74], c(leather));
        slab(
            k.m,
            &belt,
            [side * 0.032, 0., 0.12],
            [0.02, 0.106, 0.067],
            c(0xd49848),
        );
    }
}
/// Swept flight feathers. Alternate the vanes so the edge reads in silhouette.
fn plumage(m: &mut Mesh, q: &Pose, colors: [u32; 2], white: bool) {
    for i in 0..5 {
        let u = i as f32 - 2.;
        let feather = q.of(Pose::at(0.115 * u, 0., 0.031 * u * u).pitch(0.14 * u));
        tailor(
            m,
            &feather,
            [0.; 3],
            [0.183, 0.121, 0.58 - 0.042 * u.abs()],
            if white { 0xffffff } else { colors[i % 2] },
        );
        if !white {
            oval(
                m,
                &feather,
                [0., 0., -0.116],
                [0.112, 0.129, 0.207],
                colors[(i + 1) % 2],
            );
        }
    }
}
/// Fold a strip of saddle leather over a brass keeper. Local Z runs up the strap.
fn strap(m: &mut Mesh, p: &Pose, k: u32, white: bool) {
    let c = |v| if white { 0xffffff } else { v };
    slab(m, p, [0.; 3], [0.052, 0.16, 1.], c(k));
    for side in [-1., 1.] {
        slab(
            m,
            p,
            [0.034, side * 0.075, 0.],
            [0.03, 0.03, 0.22],
            c(0x966130),
        );
        slab(
            m,
            p,
            [0.038, 0., side * 0.1],
            [0.04, 0.17, 0.026],
            c(0xe1b466),
        );
        for i in [-4, -3, -2, 2, 3, 4] {
            slab(
                m,
                p,
                [0.027, side * 0.054, i as f32 * 0.105],
                [0.009, 0.014, 0.055],
                c(0xc09263),
            );
        }
    }
    cast(
        m,
        p,
        Model::BILLET,
        [0.05, 0., 0.04],
        [0.025, 0.032, 0.14],
        c(0xfad080),
    );
}
/// Knuckles close over the handle, with the thumb on the inside.
fn grasp(m: &mut Mesh, p: &Pose, side: f32, k: u32) {
    oval(m, p, [0.; 3], [0.9, 0.86, 0.72], k);
    for i in 0..4 {
        let u = i as f32 - 1.5;
        let finger = p.of(Pose::at(0.33 - 0.035 * u * u, side * 0.195 * u, -0.04).pitch(0.35));
        oval(m, &finger, [0.; 3], [0.36, 0.24, 0.68 - 0.05 * u * u], k);
    }
    oval(
        m,
        &p.of(Pose::at(0.14, -side * 0.38, 0.19).yaw(side * 0.44)),
        [0.; 3],
        [0.60, 0.34, 0.32],
        k,
    );
}
