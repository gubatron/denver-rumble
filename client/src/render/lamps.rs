//! Shadows from lamps, signs, muzzle flashes and explosions. Only the few lights that
//! matter most get them. Each has a slot with five square pictures of distances, one for
//! every side but straight up. What stands still is only drawn again when a light moves.
use super::*;
use light::Light;

/// Matches scene.frag and fog.frag, through the head that gpu.rs puts before them.
pub(super) const SLOTS: usize = 6;
pub(super) const FACES: usize = 5;
/// Side of one picture in texels.
pub(super) const TILE: i32 = 384;
/// Nothing farther from a light than this throws a shadow, and what moves even less far.
pub(super) const FAR: f32 = 18.;
pub(super) const NEAR_FOLK: f32 = 11.;
/// The planes of the projection, for every light.
pub(super) const PLANES: (f32, f32) = (0.3, 40.);
/// A little more than a right angle, so that soft edges stay inside a picture.
pub(super) const MARGIN: f32 = 0.96;

pub(super) struct Slot {
    pub at: Pt,
    /// Fades in and out, so that shadows of lamps do not jump.
    pub strength: f32,
    /// The scenery has to be drawn again.
    pub stale: bool,
    /// Somebody's shadow is in the picture and has to be wiped off.
    pub used: bool,
}
#[derive(Default)]
pub(super) struct Lamps {
    pub slots: [Option<Slot>; SLOTS],
    known: Vec<Pt>,
    time: f32,
}
fn apart(a: Pt, b: Pt) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}
impl Lamps {
    /// Everything starts over, for another arena or after something was blown away.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    /// Slot and strength for each light. No slot is -1.
    pub fn assign(&mut self, lights: &[Light], cam: V, t: f32) -> Vec<[f32; 2]> {
        let step = (t - self.time).clamp(0., 0.1) * 4.;
        self.time = t;
        let score = |l: &Light| {
            if !l.casts {
                return 0.;
            }
            let d = (V(l.at[0], l.at[2]) - cam).len();
            (l.color[0] * 0.3 + l.color[1] * 0.58 + l.color[2] * 0.12) * l.reach / (60. + d * d)
        };
        // Lights that stay come first, then the ones that moved on a little.
        let mut owner: Vec<Option<usize>> = vec![None; lights.len()];
        for reach in [0.01, 2.] {
            for (n, slot) in self.slots.iter_mut().enumerate() {
                let Some(s) = slot else { continue };
                if owner.contains(&Some(n)) {
                    continue;
                }
                let next = (0..lights.len())
                    .filter(|&i| owner[i].is_none() && lights[i].casts)
                    .map(|i| (apart(lights[i].at, s.at), i))
                    .filter(|(d, _)| *d <= reach)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((d, i)) = next {
                    owner[i] = Some(n);
                    if d > 0.004 {
                        s.at = lights[i].at;
                        s.stale = true;
                    }
                }
            }
        }
        for (n, slot) in self.slots.iter_mut().enumerate() {
            if !owner.contains(&Some(n)) {
                *slot = None;
            }
        }
        // Whoever has a slot keeps it, unless somebody else matters a lot more.
        let mut wanted: Vec<_> = (0..lights.len())
            .map(|i| {
                (
                    score(&lights[i]) * if owner[i].is_some() { 1.6 } else { 1. },
                    i,
                )
            })
            .filter(|(k, _)| *k > 0.)
            .collect();
        wanted.sort_by(|a, b| b.0.total_cmp(&a.0));
        wanted.truncate(SLOTS);
        for (i, owner) in owner.iter_mut().enumerate() {
            let Some(n) = *owner else { continue };
            let s = self.slots[n].as_mut().unwrap();
            if wanted.iter().any(|w| w.1 == i) {
                s.strength = (s.strength + step).min(1.);
            } else {
                s.strength -= step;
                if s.strength <= 0. {
                    self.slots[n] = None;
                    *owner = None;
                }
            }
        }
        for (_, i) in wanted {
            if owner[i].is_some() {
                continue;
            }
            let Some(n) = self.slots.iter().position(|s| s.is_none()) else {
                break;
            };
            let at = lights[i].at;
            // A flash has its shadows at once. A lamp that was there before fades in.
            let old = self.known.iter().any(|k| apart(*k, at) < 2.);
            owner[i] = Some(n);
            self.slots[n] = Some(Slot {
                at,
                strength: if old { step } else { 1. },
                stale: true,
                used: false,
            });
        }
        self.known = lights.iter().map(|l| l.at).collect();
        owner
            .iter()
            .map(|o| match o {
                Some(n) => [*n as f32, self.slots[*n].as_ref().unwrap().strength],
                None => [-1., 0.],
            })
            .collect()
    }
}
/// What a light sees on one side: east, west, south, north, down. By columns.
pub(super) fn side(at: Pt, face: usize) -> [f32; 16] {
    let (a, s) = [(0, 1.), (0, -1.), (2, 1.), (2, -1.), (1, -1.)][face];
    let (b, c) = ((a + 1) % 3, (a + 2) % 3);
    let (near, far) = PLANES;
    let (k, shift) = ((far + near) / (far - near), -2. * far * near / (far - near));
    let mut m = [0.; 16];
    m[b * 4] = MARGIN;
    m[12] = -MARGIN * at[b];
    m[c * 4 + 1] = MARGIN;
    m[13] = -MARGIN * at[c];
    m[a * 4 + 2] = k * s;
    m[14] = -k * s * at[a] + shift;
    m[a * 4 + 3] = s;
    m[15] = -s * at[a];
    m
}
/// Whether a ball reaches into what a light sees on one side.
pub(super) fn touches(at: Pt, face: usize, p: Pt, r: f32) -> bool {
    let (a, s) = [(0, 1.), (0, -1.), (2, 1.), (2, -1.), (1, -1.)][face];
    let d = (p[a] - at[a]) * s;
    let wide = |i: usize| (p[i] - at[i]).abs() - r * 1.5 <= (d / MARGIN).max(0.);
    d > -r && wide((a + 1) % 3) && wide((a + 2) % 3)
}
/// Whether a triangle can throw a shadow. Level ground, blood and light itself cannot.
pub(super) fn casts(v: &[f32]) -> bool {
    v[3] >= 0.
        && (v[5] / 8.) as u8 != GLOWING
        && v[1].max(v[7]).max(v[13]) > 0.12
        && (v[0..3] != v[6..9] || v[0..3] != v[12..15])
}
/// The scenery's triangles by place, so that a light only draws what stands around it.
#[derive(Default)]
pub(super) struct Cells {
    from: V,
    size: (usize, usize),
    /// Where each cell starts in the list, row by row, and the end.
    starts: Vec<u32>,
    /// Triangles too large for a cell come last.
    pub wide: (u32, u32),
}
const CELL: f32 = 5.;
const WIDE: f32 = 8.;
impl Cells {
    /// Also the vertices in that order, three for each triangle.
    pub fn new(m: &[f32]) -> (Self, Vec<u32>) {
        let (mut lo, mut hi) = (V(f32::MAX, f32::MAX), V(f32::MIN, f32::MIN));
        let mut kept = vec![];
        for (n, v) in m.chunks_exact(18).enumerate() {
            if !casts(v) {
                continue;
            }
            let x = [v[0].min(v[6]).min(v[12]), v[0].max(v[6]).max(v[12])];
            let z = [v[2].min(v[8]).min(v[14]), v[2].max(v[8]).max(v[14])];
            let wide = x[1] - x[0] > WIDE || z[1] - z[0] > WIDE;
            let p = V((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5);
            if !wide {
                lo = V(lo.0.min(p.0), lo.1.min(p.1));
                hi = V(hi.0.max(p.0), hi.1.max(p.1));
            }
            kept.push((n as u32, p, wide));
        }
        if lo.0 > hi.0 {
            (lo, hi) = (V(0., 0.), V(0., 0.));
        }
        let size = (
            ((hi.0 - lo.0) / CELL) as usize + 1,
            ((hi.1 - lo.1) / CELL) as usize + 1,
        );
        let cells = size.0 * size.1;
        let cell = |p: V, wide: bool| {
            if wide {
                cells
            } else {
                (((p.1 - lo.1) / CELL) as usize).min(size.1 - 1) * size.0
                    + (((p.0 - lo.0) / CELL) as usize).min(size.0 - 1)
            }
        };
        let mut starts = vec![0u32; cells + 2];
        for &(_, p, wide) in &kept {
            starts[cell(p, wide) + 1] += 3;
        }
        for i in 1..starts.len() {
            starts[i] += starts[i - 1];
        }
        let mut next = starts.clone();
        let mut order = vec![0; kept.len() * 3];
        for (n, p, wide) in kept {
            let at = &mut next[cell(p, wide)];
            for k in 0..3 {
                order[*at as usize + k] = n * 3 + k as u32;
            }
            *at += 3;
        }
        let wide = (starts[cells], starts[cells + 1] - starts[cells]);
        starts.pop();
        (
            Self {
                from: lo,
                size,
                starts,
                wide,
            },
            order,
        )
    }
    /// First and count of what stands within reach, one run for each row of cells.
    pub fn runs(&self, p: V, reach: f32) -> Vec<(u32, u32)> {
        if self.starts.len() < 2 {
            return vec![];
        }
        let r = reach + WIDE * 0.5;
        let clip = |x: f32, n: usize| ((x / CELL).floor().max(0.) as usize).min(n - 1);
        let q = p - self.from;
        let x = (clip(q.0 - r, self.size.0), clip(q.0 + r, self.size.0));
        (clip(q.1 - r, self.size.1)..=clip(q.1 + r, self.size.1))
            .map(|row| {
                let first = self.starts[row * self.size.0 + x.0];
                (first, self.starts[row * self.size.0 + x.1 + 1] - first)
            })
            .filter(|r| r.1 > 0)
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use light::light;

    fn lamp(x: f32, power: f32) -> Light {
        light(V(x, 0.), 4., 12., 0xffffff, power)
    }
    #[test]
    fn the_strongest_lights_near_the_middle_get_the_slots() {
        let mut l = Lamps::default();
        let mut all: Vec<_> = (0..12).map(|i| lamp(i as f32 * 5., 20.)).collect();
        all[0].casts = false;
        let got = l.assign(&all, V(0., 0.), 1.);
        assert_eq!(got[0], [-1., 0.]);
        assert!(got[1..=SLOTS].iter().all(|g| g[1] == 1.), "{got:?}");
        assert!(got[SLOTS + 1..].iter().all(|g| g[0] < 0.));
        // Nothing moved, so nothing is drawn again.
        for s in l.slots.iter_mut().flatten() {
            s.stale = false;
        }
        assert_eq!(l.assign(&all, V(0.5, 0.), 1.02), got);
        assert!(l.slots.iter().flatten().all(|s| !s.stale));
        // An explosion takes a slot as soon as one of the lamps has faded.
        all.push(light(V(1., 1.), 2., 28., 0xff7723, 400.));
        let mut seen = None;
        for i in 0..20 {
            let got = l.assign(&all, V(0., 0.), 1.04 + i as f32 / 60.);
            if got[12][1] > 0. && seen.is_none() {
                seen = Some(i);
            }
        }
        assert!(seen.is_some_and(|i| i < 18), "{seen:?}");
        // A light that moves keeps its slot.
        let before = l.assign(&all, V(0., 0.), 1.5);
        all[1].at[0] += 0.4;
        let after = l.assign(&all, V(0., 0.), 1.52);
        assert_eq!(before[1][0], after[1][0]);
        assert!(l.slots[after[1][0] as usize].as_ref().unwrap().stale);
        assert!(l.assign(&[], V(0., 0.), 1.6).is_empty());
        assert!(l.slots.iter().all(|s| s.is_none()));
    }
    #[test]
    fn five_sides_cover_everything_below_and_around() {
        let at = [3., 4., -2.];
        for p in [
            [9., 3., -1.],
            [-6., 5., -3.],
            [2., 1., 8.],
            [4., 0.5, -12.],
            [3.4, 0., -2.3],
        ] {
            let inside = (0..FACES)
                .filter(|&f| {
                    let m = side(at, f);
                    let q: [f32; 4] = std::array::from_fn(|r| {
                        (0..3).map(|c| m[c * 4 + r] * p[c]).sum::<f32>() + m[12 + r]
                    });
                    let seen = q[3] > 0. && q[..3].iter().all(|v| v.abs() <= q[3]);
                    assert!(!seen || touches(at, f, p, 0.));
                    seen
                })
                .count();
            assert_eq!(inside, 1, "{p:?}");
        }
        assert!(!touches(at, 0, [-9., 3., -2.], 1.));
    }
    #[test]
    fn a_lamp_finds_all_that_stands_near_it() {
        let mut m = Mesh::default();
        for i in 0..40 {
            m.bx(
                [i as f32 * 4. - 80., 1., (i % 7) as f32 * 6.],
                [1., 2., 1.],
                0x808080,
            );
        }
        m.bx([0., 6., 0.], [60., 1., 1.], 0x808080);
        m.bx([0., 0., 0.], [200., 0.02, 200.], 0x808080);
        let (cells, order) = Cells::new(&m.0);
        // Everything but the ground, in some other order.
        let mut all = order.clone();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), order.len());
        assert_eq!(order.len(), 41 * 10 * 3);
        assert_eq!(cells.wide.1 % 3, 0);
        let p = V(8., 12.);
        let mut listed = vec![false; m.0.len() / 18];
        for (first, n) in cells.runs(p, 9.) {
            for k in first..first + n {
                listed[order[k as usize] as usize / 3] = true;
            }
        }
        for (n, v) in m.0.chunks_exact(18).enumerate() {
            let near = (V(v[0], v[2]) - p).len() < 9. && casts(v);
            let long = (v[0] - v[6]).abs() > WIDE || (v[0] - v[12]).abs() > WIDE;
            assert!(!near || long || listed[n], "{n}");
        }
        assert!(listed.iter().filter(|l| **l).count() < listed.len() / 2);
        assert!(Cells::new(&[]).0.runs(p, 9.).is_empty());
    }
}
