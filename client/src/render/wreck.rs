// Scenery that explosives destroyed. The arena is one big mesh, so whatever stood on the
// lost footprint is cut out of it. Chunks in its colors fly off and stay as rubble.
use super::*;

/// How far something may stick out of its cover and still go with it.
const OVERHANG: f32 = 0.7;
/// Paint and paving, which stay.
const FLAT: f32 = 0.2;
/// Smoke rises for this long after the explosion, in seconds.
const SMOKE: f32 = 16.;
/// Flames for this long.
const FIRE: f32 = 5.;
const GRAVITY: f32 = 18.;

/// One destroyed object, in world units.
pub(super) struct Ruin {
    pub at: u16,
    pub tick: u32,
    pub parts: Vec<Cover>,
    middle: V,
    half: V,
    roof: f32,
    /// Vertex colors of what stood here, surfaces included.
    colors: Vec<Pt>,
}
impl Ruin {
    pub fn new(at: u16, tick: u32, parts: Vec<Cover>) -> Self {
        let (mut lo, mut hi) = (V(f32::MAX, f32::MAX), V(f32::MIN, f32::MIN));
        for &Cover(p, r, _) in &parts {
            lo = V(lo.0.min(p.0 - r.0), lo.1.min(p.1 - r.1));
            hi = V(hi.0.max(p.0 + r.0), hi.1.max(p.1 + r.1));
        }
        Self {
            at,
            tick,
            middle: (lo + hi) * 0.5,
            half: (hi - lo) * 0.5,
            roof: parts.iter().map(|c| roof_height(c.2)).fold(0., f32::max),
            parts,
            colors: vec![],
        }
    }
    pub fn covers(&self, p: V, margin: f32) -> bool {
        self.parts.iter().any(|c| over(c, p, margin))
    }
    /// Whether something between these corners stood here. Tall things nearby and
    /// lights strung overhead did not.
    fn owns(&self, lo: Pt, hi: Pt) -> bool {
        hi[1] > FLAT
            && lo[1] < self.roof + 2.
            && self.parts.iter().any(|&Cover(p, r, _)| {
                lo[0] > p.0 - r.0 - OVERHANG
                    && hi[0] < p.0 + r.0 + OVERHANG
                    && lo[2] > p.1 - r.1 - OVERHANG
                    && hi[2] < p.1 + r.1 + OVERHANG
            })
    }
    /// Cut this object out of `m` from `start` on. `walls` is what still stands.
    /// Returns the ranges of vertex data that changed.
    pub fn cut(
        &mut self,
        m: &mut Mesh,
        start: (usize, usize),
        walls: &[Cover],
    ) -> Vec<std::ops::Range<usize>> {
        let reach = self.half + V(OVERHANG, OVERHANG) * 2.;
        let near: Vec<Cover> = walls
            .iter()
            .filter(|Cover(p, r, _)| {
                let d = *p - self.middle;
                d.0.abs() < r.0 + reach.0 && d.1.abs() < r.1 + reach.1
            })
            .copied()
            .collect();
        let standing = |p: V| near.iter().any(|c| over(c, p, 0.05));
        let mut changed: Vec<std::ops::Range<usize>> = vec![];
        let mut found = 0;
        for (i, v) in m.0[start.0..].chunks_exact_mut(18).enumerate() {
            // Most of the arena is somewhere else.
            if (v[0] - self.middle.0).abs() > reach.0 || (v[2] - self.middle.1).abs() > reach.1 {
                continue;
            }
            let side = |k: usize| {
                let [a, b, c] = [v[k], v[k + 6], v[k + 12]];
                (a.min(b).min(c), a.max(b).max(c))
            };
            let [x, y, z] = [side(0), side(1), side(2)];
            let center = V((v[0] + v[6] + v[12]) / 3., (v[2] + v[8] + v[14]) / 3.);
            if !self.owns([x.0, y.0, z.0], [x.1, y.1, z.1]) || standing(center) {
                continue;
            }
            if found % 37 == 0 && self.colors.len() < 24 {
                self.colors.push([v[3], v[4], v[5]]);
            }
            found += 1;
            // A triangle without any area is never drawn.
            let corner = [v[0], v[1], v[2]];
            v[6..9].copy_from_slice(&corner);
            v[12..15].copy_from_slice(&corner);
            let at = start.0 + i * 18;
            match changed.last_mut() {
                // Sending a few extra bytes beats another trip to the GPU.
                Some(last) if at - last.end < 4096 => last.end = at + 18,
                _ => changed.push(at..at + 18),
            }
        }
        let mut n = 0;
        m.1.retain(|i| {
            n += 1;
            let at = [i.data[3], i.data[7], i.data[11]];
            let ours = n > start.1
                && at[1] < self.roof + 1.
                && self.covers(V(at[0], at[2]), OVERHANG * 0.5)
                && !standing(V(at[0], at[2]));
            if ours && self.colors.len() < 40 {
                let k = |c: usize| i.data[c].clamp(0., 1.);
                self.colors
                    .push([k(12), k(13), k(14) + 8. * f32::from(PAINTED)]);
                self.colors.push([0.12, 0.13, 0.15 + 8. * f32::from(METAL)]);
            }
            !ours
        });
        changed
    }
    fn noise(&self, n: usize) -> f32 {
        let mut x =
            (self.at as u32 + 1).wrapping_mul(2654435761) ^ (n as u32 + 1).wrapping_mul(3266489917);
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb352d);
        x ^= x >> 15;
        (x >> 8) as f32 / 16777216.
    }
    fn chunks(&self) -> usize {
        (12. + self.half.0 * self.half.1 * self.roof * 1.6).min(56.) as usize
    }
    /// Where chunk `n` is: place, height and turn. It comes to rest and stays.
    fn chunk(&self, n: usize, age: f32) -> (V, f32, f32) {
        let r = |k: usize| self.noise(n * 8 + k);
        let from = V(
            (r(0) * 2. - 1.) * self.half.0,
            (r(1) * 2. - 1.) * self.half.1,
        ) * 0.85;
        let h = 0.3 + r(2) * self.roof * 0.8;
        let up = 3. + 6. * r(3);
        let flight = (up + (up * up + 2. * GRAVITY * h).sqrt()) / GRAVITY;
        let out = V(1., 0.).rot(from.1.atan2(from.0) + r(4) - 0.5) * (0.2 + 2.2 * r(5) * r(5));
        let t = age.min(flight);
        (
            self.middle + from + out * t,
            if age < flight {
                (h + up * t - GRAVITY / 2. * t * t).max(0.)
            } else {
                0.
            },
            r(6) * 6. + t * (r(7) * 16. - 8.),
        )
    }
    /// Rubble, and whatever is still in the air.
    pub fn draw(&self, m: &mut Mesh, puffs: &mut Mesh, walls: &[Cover], age: f32, t: f32) {
        // Scorched ground.
        let n = 22;
        let edge = |i: usize| {
            let d = V(1., 0.).rot(i as f32 / n as f32 * std::f32::consts::TAU);
            let far = 1.05 + 0.35 * self.noise(500 + i % n);
            // Between a circle and the box that stood here.
            let square = 1. / d.0.abs().max(d.1.abs()).max(0.75);
            pt(
                self.middle + V(d.0 * self.half.0, d.1 * self.half.1) * (far * square) + d * 0.25,
                0.058,
            )
        };
        for i in 0..n {
            m.tri(pt(self.middle, 0.058), edge(i), edge(i + 1), 0x1d1a18, 1.);
        }
        for i in 0..self.chunks() {
            let (q, h, turn) = self.chunk(i, age);
            if walls.iter().any(|c| over(c, q, 0.1)) {
                continue;
            }
            let r = |k: usize| self.noise(900 + i * 5 + k);
            // Low enough to walk over, since it stops nobody.
            let size = [0.3 + 0.65 * r(0), 0.08 + 0.2 * r(1), 0.2 + 0.4 * r(2)];
            let start = m.0.len();
            m.oriented(
                pt(q, h + size[1] / 2. + 0.04),
                size,
                DARK,
                V(1., 0.).rot(turn),
            );
            let burnt = 0.3 + 0.55 * r(3);
            let k = match self.colors.len() {
                0 => [0.3, 0.29, 0.28 + 8. * f32::from(STONE)],
                n => self.colors[(r(4) * n as f32) as usize % n],
            };
            // The part above the last multiple of eight is the color itself. Nothing in a
            // ruin shines, and red below zero or green above four has a meaning of its own.
            let surface = (k[2] / 8.).floor();
            let blue = k[2] - surface * 8.;
            let plain = matches!(surface as u8, GLOWING | WINDOW | WATER | GRASS | TINTED);
            let surface = if plain { f32::from(STONE) } else { surface };
            let green = if k[1] >= 4. { k[1] - 4. } else { k[1] };
            let k = [
                k[0].abs().min(1.) * burnt,
                green.min(1.) * burnt,
                blue.min(1.) * burnt + 8. * surface,
            ];
            for v in m.0[start..].chunks_exact_mut(6) {
                v[3..6].copy_from_slice(&k);
            }
        }
        if age < FIRE {
            let left = 1. - age / FIRE;
            for i in 0..14 {
                let u = (t * 1.3 + i as f32 * 0.618).fract();
                let (q, _, _) = self.chunk(i, 9.);
                let q = self.middle + (q - self.middle) * 0.6;
                particle(
                    puffs,
                    q,
                    0.15 + 1.5 * u,
                    0.5 * (1.1 - u),
                    left * (1. - u),
                    FIERY,
                );
            }
        }
        if age < SMOKE {
            let left = (1. - age / SMOKE).min(0.8);
            smoke(puffs, self.middle, 0.4, self.half.len() * 0.5, left, t);
        }
    }
}
fn over(&Cover(p, r, _): &Cover, q: V, margin: f32) -> bool {
    (q.0 - p.0).abs() < r.0 + margin && (q.1 - p.1).abs() < r.1 + margin
}
/// A column that leans with the wind.
fn smoke(puffs: &mut Mesh, p: V, floor: f32, wide: f32, strength: f32, t: f32) {
    for i in 0..9 {
        let n = i as f32;
        let u = (t * 0.24 + n / 9.).fract();
        let q = p + V(wide * 0.5, 0.).rot(n * 2.4) + V(1.1, 0.5) * u;
        let fade = (u * 5.).min(1.) * (1. - u);
        effects::smoke(
            puffs,
            q,
            floor + 3.2 * u,
            0.35 + 0.8 * u,
            0.6 * strength * fade,
            u,
        );
    }
}
/// Something that was hit but still stands gives off smoke, so the next shot makes sense.
pub(super) fn damaged(puffs: &mut Mesh, parts: &[Cover], t: f32) {
    let ruin = Ruin::new(0, 0, parts.to_vec());
    smoke(
        puffs,
        ruin.middle,
        ruin.roof - 0.2,
        ruin.half.len() * 0.6,
        0.9,
        t,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels() -> impl Iterator<Item = State> {
        Level::ALL
            .into_iter()
            .chain(Level::CAMPAIGN_ONLY)
            .flat_map(|level| [false, true].map(|hill| (level, hill)))
            .filter(|&(level, hill)| !hill || !Level::CAMPAIGN_ONLY.contains(&level))
            .map(|(level, hill)| State {
                level,
                hill,
                ..Default::default()
            })
    }
    /// Blow up everything that can be, one after the other. Returns the places where a part
    /// of the scenery is left hanging, and how much of it. A lamp arm or a shop sign that
    /// reaches over from next door is fine.
    fn leftovers(mut s: State) -> Vec<(V, V, u8, f32)> {
        let (plan, unit) = s.plan();
        let mut m = scenery(&s).0;
        let mut ruins = vec![];
        for i in 0..plan.len() {
            let whole = joined(&plan, i);
            if whole[0] == i && toughness(s.level, &plan, &whole).is_some() {
                let w = Wreck {
                    at: i as u16,
                    ..Default::default()
                };
                s.wrecks.push(w);
                ruins.push(Ruin::new(w.at, 0, s.wrecked(&w)));
            }
        }
        let walls = s.walls();
        for r in &mut ruins {
            let ranges = r.cut(&mut m, (0, 0), &walls);
            let at = r.middle * (1. / unit);
            assert!(
                !r.colors.is_empty(),
                "{:?}: nothing to see at {at:?}",
                s.level
            );
            assert!(ranges.len() < 60, "{:?}: {} uploads", s.level, ranges.len());
        }
        let mut left = vec![0.; ruins.len()];
        for v in m.0.chunks_exact(18) {
            let q = V((v[0] + v[6] + v[12]) / 3., (v[2] + v[8] + v[14]) / 3.);
            let (low, high) = (v[1].min(v[7]).min(v[13]), v[1].max(v[7]).max(v[13]));
            if high <= FLAT {
                continue;
            }
            for (r, left) in ruins.iter().zip(&mut left) {
                if low < r.roof + 2. && r.covers(q, -0.1) {
                    let e = |k: usize| [v[k] - v[0], v[k + 1] - v[1], v[k + 2] - v[2]];
                    let (a, b) = (e(6), e(12));
                    let c = [
                        a[1] * b[2] - a[2] * b[1],
                        a[2] * b[0] - a[0] * b[2],
                        a[0] * b[1] - a[1] * b[0],
                    ];
                    *left += c.iter().map(|x| x * x).sum::<f32>().sqrt() / 2.;
                }
            }
        }
        let of = |(r, left): (&Ruin, f32)| {
            let c = r.parts[0];
            (c.0 * (1. / unit), c.1 * (2. / unit), c.2, left)
        };
        ruins
            .iter()
            .zip(left)
            .map(of)
            .filter(|x| x.3 > 2.5)
            .collect()
    }
    #[test]
    fn nothing_is_left_hanging_where_cover_is_gone() {
        let bad: Vec<_> = std::thread::scope(|scope| {
            let runs: Vec<_> = levels()
                .map(|s| {
                    let name = (s.level, s.hill);
                    scope.spawn(move || (name, leftovers(s)))
                })
                .collect();
            runs.into_iter()
                .map(|run| run.join().unwrap())
                .filter(|(_, bad)| !bad.is_empty())
                .collect()
        });
        // Add whatever holds something up to `pillar` in the sim's wreck.rs.
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn rubble_settles_low_and_close() {
        let parts = vec![Cover(V(5., 5.), V(2.8, 1.2), 7)];
        let r = Ruin::new(3, 0, parts);
        for i in 0..r.chunks() {
            assert!(r.chunk(i, 0.2).1 > 0.);
            let (q, h, turn) = r.chunk(i, 3.);
            assert_eq!(h, 0.);
            assert!((q - V(5., 5.)).len() < 7.);
            assert_eq!(r.chunk(i, 300.).2, turn, "late arrivals see the same");
        }
        let mut m = Mesh::default();
        r.draw(&mut m, &mut Mesh::default(), &[], 30., 1.);
        assert!(m.0.chunks_exact(6).all(|v| v[1] < 0.36 && v[3] >= 0.));
    }
}
