use super::*;

// Spray from a fresh hit. Each weapon throws its own shape, so the cloud tells
// a player what struck them.
pub struct Mist {
    p: V,
    h: f32,
    dir: V,
    weapon: u8,
    close: bool,
    seed: u32,
    born: f32,
}
const LIMIT: usize = 160;
/// Puffs, drops, seconds, reach and puff size.
fn shape(weapon: u8, close: bool) -> (u32, u32, f32, f32, f32) {
    match weapon {
        3 if close => (20, 16, 0.95, 3.6, 0.62),
        3 => (13, 10, 0.75, 2.7, 0.46),
        4 => (16, 14, 0.9, 2.5, 0.72),
        5 => (15, 12, 1., 2.1, 0.62),
        ROCKET => (22, 16, 1.3, 4., 0.94),
        6 => (22, 18, 1.4, 3.4, 0.98),
        BRAIN => (12, 18, 0.8, 1.6, 0.42),
        FACT => (9, 10, 0.63, 3.1, 0.36),
        LOBSTER => (14, 14, 0.76, 2.7, 0.58),
        KETTLEBELL => (14, 16, 0.86, 3.6, 0.53),
        SAW | AFUERA => (18, 22, 1.1, 2.4, 0.5),
        _ => (6, 4, 0.5, 1.9, 0.27),
    }
}
/// Record players whose damage tick moved since the previous snapshot.
pub fn track_mist(list: &mut Vec<Mist>, old: &State, new: &State, now: f32) {
    list.retain(|m| now - m.born < shape(m.weapon, m.close).2);
    for p in &new.players {
        // Zone damage carries no weapon, so it flashes without a spray.
        if p.hurt == 0 || p.hit_weapon < 2 || p.hit_weapon == FLAME || p.role.is_target() {
            continue;
        }
        let known = old.players.iter().find(|a| a.id == p.id);
        if known.is_none_or(|a| a.hurt == p.hurt) || list.len() >= LIMIT {
            continue;
        }
        list.push(Mist {
            p: p.p,
            h: p.height + if p.down > 0 { 0.35 } else { 1.1 },
            dir: if p.fall.len() > 0.01 {
                p.fall
            } else {
                V(1., 0.)
            },
            weapon: p.hit_weapon,
            close: p.point_blank,
            seed: p.id.wrapping_mul(977) ^ p.hurt.wrapping_mul(131),
            born: now,
        });
    }
}
fn cloud(m: &mut Mesh, q: V, y: f32, r: f32, alpha: f32) {
    particle(m, q, y, r, alpha, BLOODY);
}
impl Mist {
    pub fn p(&self) -> V {
        self.p
    }
    pub(super) fn draw(&self, m: &mut Mesh, t: f32) {
        let (puffs, drops, seconds, reach, size) = shape(self.weapon, self.close);
        let age = (t - self.born).max(0.);
        let u = age / seconds;
        if u >= 1. {
            return;
        }
        let noise = |n: u32| {
            let mut x = self.seed ^ n.wrapping_mul(3266489917);
            x = (x ^ (x >> 15)).wrapping_mul(0x7feb352d);
            ((x ^ (x >> 16)) >> 8) as f32 / 16777216.
        };
        // Fast exit, then drag.
        let burst = 1. - (1. - u).powi(3);
        for i in 0..puffs {
            let (a, b, c) = (noise(i * 3), noise(i * 3 + 1), noise(i * 3 + 2));
            let far = reach * (0.2 + 0.8 * b) * burst;
            let (offset, y) = match self.weapon {
                // Pellets fan out behind the target.
                3 | LOBSTER | KETTLEBELL => {
                    (self.dir.rot((a - 0.5) * 1.5) * far, (c - 0.4) * far * 0.5)
                }
                // A rocket bursts in every direction, pushed along its flight.
                4 => (
                    V(far * 0.75, 0.).rot(a * std::f32::consts::TAU) + self.dir * (far * 0.45),
                    (c - 0.25) * far * 0.8,
                ),
                // A grenade throws a column up from the ground.
                5 => (
                    V(far * 0.5 * (0.4 + burst), 0.).rot(a * std::f32::consts::TAU),
                    c * reach * burst - 0.6,
                ),
                // An air raid leaves a wide, low cloud that hangs.
                6 | ROCKET => (
                    V(far, 0.).rot(a * std::f32::consts::TAU),
                    c * 0.9 * burst - 0.4 * u,
                ),
                BRAIN => (
                    self.dir.rot(a * std::f32::consts::TAU) * far * 0.5,
                    0.45 + c * far,
                ),
                SAW | AFUERA => (
                    self.dir.rot(a * std::f32::consts::TAU) * far,
                    (c - 0.5) * 0.7,
                ),
                // A bullet leaves one narrow jet.
                _ => (self.dir.rot((a - 0.5) * 0.34) * far, (c - 0.5) * 0.3),
            };
            let r = size * (0.45 + 0.4 * a + 0.75 * burst);
            let alpha = 0.62 * (1. - u).powf(1.3) * (1. - 0.35 * b);
            cloud(m, self.p + offset, self.h + y, r, alpha);
        }
        for i in 0..drops {
            let (a, b, c) = (noise(i * 3 + 90), noise(i * 3 + 91), noise(i * 3 + 92));
            let cone = match self.weapon {
                2 | FACT => 0.6,
                3 | LOBSTER | KETTLEBELL => 1.8,
                _ => std::f32::consts::TAU,
            };
            let q = self.p + self.dir.rot((a - 0.5) * cone) * ((2.5 + 4. * b) * age);
            let y = self.h + (1.2 + 3. * c) * age - 9. * age * age;
            if y > 0.05 {
                cloud(m, q, y, 0.07 + 0.05 * c, 0.9 * (1. - u));
            }
        }
    }
}
#[test]
fn mist_follows_new_damage_and_varies_by_weapon() {
    let hit = |hurt, weapon| State {
        players: vec![Player {
            id: 4,
            hurt,
            hit_weapon: weapon,
            fall: V(1., 0.),
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut list = vec![];
    track_mist(&mut list, &State::default(), &hit(9, 2), 0.);
    assert!(list.is_empty(), "joining must not replay old hits");
    let mut sizes = vec![];
    for weapon in (2..=6).chain(ROCKET..=AFUERA) {
        list.clear();
        track_mist(&mut list, &hit(9, weapon), &hit(12, weapon), 1.);
        track_mist(&mut list, &hit(12, weapon), &hit(12, weapon), 1.);
        assert_eq!(list.len(), 1);
        let mut m = Mesh::default();
        list[0].draw(&mut m, 1.2);
        assert!(m.0.iter().all(|x| x.is_finite()));
        sizes.push(m.0);
        track_mist(&mut list, &hit(12, weapon), &hit(12, weapon), 3.);
        assert!(list.is_empty());
    }
    for i in 1..sizes.len() {
        assert_ne!(sizes[i - 1], sizes[i]);
    }
    track_mist(&mut list, &hit(12, 0), &hit(42, 0), 4.);
    assert!(list.is_empty(), "zone damage has no spray");
}
