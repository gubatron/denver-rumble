// What the campaign adds to each arena: enemies, props and the look of attacks.
use super::models::{Act, Kit};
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
mod folk;
mod larimer;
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
    m.model(
        model,
        q,
        Look {
            hurt: if k == 0xffffff { 1. } else { 0. },
            ..Look::of(k)
        },
    );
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
fn boss_triangles() {
    let atelier = clay::Atelier::new(heroes::CLAY);
    let mut counts = [None; heroes::CLAYS];
    for level in Level::ALL
        .into_iter()
        .chain([Level::Underground, Level::Capitol])
    {
        let mut peak = 0;
        for slot in 0..=16 {
            for (load, hp, t) in [(0, 100, 0.), (10, 10, 0.8), (30, 50, 1.6)] {
                let p = Player {
                    role: Role::Boss(level),
                    id: slot as u32 + 1,
                    dir: V(1., 0.),
                    hp,
                    max: 100,
                    moving: true,
                    slot,
                    load,
                    ..Default::default()
                };
                let mut m = Mesh::default();
                let act = Act {
                    t,
                    ..Default::default()
                };
                if !(show(level).figure)(&mut m, &mut Mesh::default(), &p, &act) {
                    models::operator(&mut m, &p, &models::Gait::default(), act);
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
                peak = peak.max(n);
            }
        }
        println!("{level:?} {peak}");
        assert!((1..12000).contains(&peak), "{level:?} {peak}");
    }
}
