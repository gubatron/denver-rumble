//! Light that bounces. When an arena loads, its scenery becomes a coarse grid of colored
//! blocks, and rays from points all over the arena find out what lights each place from
//! where: the sun and the lamps on walls and streets, and how much of the sky is in view.
//! The work is spread over many frames. Scene.frag reads the result, see `fill`.
use super::*;
use light::{Env, Light};

/// Rays from each point, and how far they go.
const RAYS: usize = 72;
const LONG: f32 = 22.;
/// Blocks at most, so that huge arenas take coarser ones.
const BLOCKS: f32 = 900_000.;
const HIGH: f32 = 11.;
/// Rows of points above each other, and the height of the lowest.
const LAYERS: usize = 6;
const LOW: f32 = 0.6;
const RISE: f32 = 1.7;
/// What scene.frag leaves of a palette color, on average.
const DULL: f32 = 0.72;
/// Blocks are empty, solid, or closed in where no light gets.
const AIR: u8 = 0;
const SOLID: u8 = 1;
const OPEN: u8 = 2;
const SHINING: u8 = 3;

/// The finished result: points along x, height and z, and two pictures of them.
pub(super) struct Volume {
    pub size: [usize; 3],
    pub from: Pt,
    pub step: Pt,
    /// Light from all around, and how much of the sky is in view.
    pub light: Vec<f32>,
    /// Where most of it comes from.
    pub lean: Vec<f32>,
}
enum Stage {
    Blocks(usize),
    Flood(Vec<u32>),
    Trace(usize),
    Spread,
    Done,
}
pub(super) struct Bounce {
    size: [usize; 3],
    from: Pt,
    block: f32,
    /// Color and kind of every block, then of the ground by itself.
    blocks: Vec<[u8; 4]>,
    ground: Vec<[u8; 3]>,
    /// Light that leaves a side of a block, once somebody asked. By block and side.
    lit: Vec<[f32; 3]>,
    known: Vec<u32>,
    sun: Pt,
    sun_color: Pt,
    sky: Pt,
    lamps: Vec<Light>,
    dirs: Vec<Pt>,
    volume: Volume,
    valid: Vec<bool>,
    stage: Stage,
}
fn linear(c: f32) -> f32 {
    c.clamp(0., 1.).powf(2.2)
}
impl Bounce {
    pub fn new(half: V, env: &Env, lamps: &[Light]) -> Self {
        let half = half + V(9., 9.);
        let block = (4. * half.0 * half.1 * HIGH / BLOCKS).cbrt().max(0.5);
        let n = |x: f32| (x / block).ceil() as usize;
        let size = [n(half.0 * 2.), n(HIGH), n(half.1 * 2.)];
        let from = [-half.0, 0., -half.1];
        // Points stand twice as close in small arenas.
        let gap = (block * 4.).clamp(2., 3.);
        let count = |x: f32| (x * 2. / gap) as usize + 1;
        let points = [count(half.0), LAYERS, count(half.1)];
        let total = points[0] * points[1] * points[2];
        let golden = std::f32::consts::PI * (3. - 5f32.sqrt());
        Self {
            size,
            from,
            block,
            blocks: vec![[0; 4]; size[0] * size[1] * size[2]],
            ground: vec![[70, 68, 66]; size[0] * size[2]],
            lit: vec![],
            known: vec![],
            sun: env.sun,
            sun_color: env.sun_color.map(|c| c * 1.2),
            sky: env.sky,
            lamps: lamps.to_vec(),
            dirs: (0..RAYS)
                .map(|i| {
                    let y = 1. - (i as f32 + 0.5) * 2. / RAYS as f32;
                    let (s, c) = (golden * i as f32).sin_cos();
                    let r = (1. - y * y).sqrt();
                    [r * c, y, r * s]
                })
                .collect(),
            volume: Volume {
                size: points,
                from: [from[0], LOW, from[2]],
                step: [gap, RISE, gap],
                light: vec![0.; total * 4],
                lean: vec![0.; total * 4],
            },
            valid: vec![false; total],
            stage: Stage::Blocks(0),
        }
    }
    fn index(&self, c: [usize; 3]) -> usize {
        (c[1] * self.size[2] + c[2]) * self.size[0] + c[0]
    }
    fn cell(&self, p: Pt) -> Option<[usize; 3]> {
        let c: [f32; 3] = std::array::from_fn(|i| ((p[i] - self.from[i]) / self.block).floor());
        (0..3)
            .all(|i| c[i] >= 0. && c[i] < self.size[i] as f32)
            .then(|| c.map(|x| x as usize))
    }
    /// Works for a while, until `late` says to stop. The result comes once.
    pub fn work(&mut self, scenery: &Mesh, late: &dyn Fn() -> bool) -> Option<Volume> {
        loop {
            match &mut self.stage {
                Stage::Blocks(from) => {
                    let from = *from;
                    let parts = scenery.0.len() / 18;
                    if from < parts {
                        let to = (from + 400).min(parts);
                        for v in scenery.0[from * 18..to * 18].chunks_exact(18) {
                            self.fill(v);
                        }
                        self.stage = Stage::Blocks(to);
                    } else if from - parts < scenery.1.len() {
                        self.model(&scenery.1[from - parts]);
                        self.stage = Stage::Blocks(from + 1);
                    } else {
                        // The sky gets in from above.
                        let top = self.size[1] - 1;
                        let mut edge = vec![];
                        for z in 0..self.size[2] {
                            for x in 0..self.size[0] {
                                let i = self.index([x, top, z]);
                                if self.blocks[i][3] == AIR {
                                    self.blocks[i][3] = OPEN;
                                    edge.push(i as u32);
                                }
                            }
                        }
                        self.stage = Stage::Flood(edge);
                    }
                }
                Stage::Flood(edge) => {
                    let [w, h, d] = self.size;
                    let layer = w * d;
                    for _ in 0..4000 {
                        let Some(i) = edge.pop() else { break };
                        let i = i as usize;
                        let (x, y, z) = (i % w, i / layer, i / w % d);
                        for (ok, n) in [
                            (y > 0, i.wrapping_sub(layer)),
                            (x > 0, i.wrapping_sub(1)),
                            (x + 1 < w, i + 1),
                            (z > 0, i.wrapping_sub(w)),
                            (z + 1 < d, i + w),
                            (y + 1 < h, i + layer),
                        ] {
                            if ok && self.blocks[n][3] == AIR {
                                self.blocks[n][3] = OPEN;
                                edge.push(n as u32);
                            }
                        }
                    }
                    if edge.is_empty() {
                        self.known = vec![0; self.blocks.len() + layer];
                        self.stage = Stage::Trace(0);
                    }
                }
                Stage::Trace(n) => {
                    let n = *n;
                    if n < self.valid.len() {
                        self.gather(n);
                        self.stage = Stage::Trace(n + 1);
                    } else {
                        self.stage = Stage::Spread;
                    }
                }
                Stage::Spread => {
                    self.spread();
                    self.stage = Stage::Done;
                    self.blocks = vec![];
                    self.lit = vec![];
                    self.known = vec![];
                    let empty = Volume {
                        size: [0; 3],
                        from: [0.; 3],
                        step: [0.; 3],
                        light: vec![],
                        lean: vec![],
                    };
                    return Some(std::mem::replace(&mut self.volume, empty));
                }
                Stage::Done => return None,
            }
            if late() {
                return None;
            }
        }
    }
    /// Puts a triangle into the grid.
    fn fill(&mut self, v: &[f32]) {
        if v[3] < 0. {
            return;
        }
        let kind = (v[5] / 8.) as u8;
        let green = if v[4] > 3. { v[4] - 4. } else { v[4] };
        let color = [v[3], green, v[5] - 8. * f32::from(kind)];
        let color = color.map(|c| (c.clamp(0., 1.) * 255.) as u8);
        let kind = if kind == GLOWING { SHINING } else { SOLID };
        self.triangle(
            [v[0], v[1], v[2]],
            [v[6], v[7], v[8]],
            [v[12], v[13], v[14]],
            color,
            kind,
        );
    }
    fn triangle(&mut self, a: Pt, b: Pt, c: Pt, color: [u8; 3], kind: u8) {
        let less = |p: Pt, q: Pt| -> Pt { std::array::from_fn(|i| p[i] - q[i]) };
        let long = |p: Pt| p.iter().map(|x| x * x).sum::<f32>().sqrt();
        let (u, v) = (less(b, a), less(c, a));
        let side = long(u).max(long(v)).max(long(less(c, b)));
        if side < 1e-5 {
            return;
        }
        let flat = a[1].max(b[1]).max(c[1]) < 0.3;
        // Enough samples that none of the blocks it crosses stays empty.
        let n = (side / self.block * 1.5).ceil().max(1.) as usize;
        for i in 0..=n {
            for j in 0..=n - i {
                // Pull the samples in a little, or a wall also fills the blocks next to it.
                let (s, t) = if n == 1 {
                    (1. / 3., 1. / 3.)
                } else {
                    let k = |x: usize| (x as f32 / n as f32) * 0.98 + 0.0067;
                    (k(i), k(j))
                };
                let p: Pt = std::array::from_fn(|k| a[k] + u[k] * s + v[k] * t);
                if let Some(c) = self.cell([p[0], p[1].max(0.), p[2]]) {
                    if flat {
                        self.ground[c[2] * self.size[0] + c[0]] = color;
                    } else {
                        let at = self.index(c);
                        if self.blocks[at][3] != SHINING {
                            self.blocks[at] = [color[0], color[1], color[2], kind];
                        }
                    }
                }
                if n == 1 {
                    return;
                }
            }
        }
    }
    /// Trees and cars, by one triangle in a few.
    fn model(&mut self, i: &models::Instance) {
        if i.clay > 0 {
            return;
        }
        let (at, n) = models::range(i.model);
        let d = &i.data;
        for t in (0..n as usize / 3).step_by(5) {
            let v = &models::DATA[(at as usize + t * 3) * 20..][..60];
            let f = |k: usize| f32::from_le_bytes(v[k..k + 4].try_into().unwrap());
            let p: Pt = std::array::from_fn(|k| (f(k * 4) + f(20 + k * 4) + f(40 + k * 4)) / 3.);
            let w: Pt = std::array::from_fn(|r| {
                (0..3).map(|k| d[r * 4 + k] * p[k]).sum::<f32>() + d[r * 4 + 3]
            });
            if w[1] < 0.2 {
                continue;
            }
            if let Some(c) = self.cell(w) {
                let at = self.index(c);
                if self.blocks[at][3] == AIR {
                    self.blocks[at] = [v[16], v[17], v[18], SOLID];
                }
            }
        }
    }
    /// The first thing in the way: block and side it was entered through, counted as in
    /// `lit`, or nothing. Blocks at the start do not count, so that surfaces can ask.
    fn hit(&self, p: Pt, d: Pt, far: f32) -> Option<(usize, usize, f32)> {
        let [w, h, l] = self.size;
        let mut c = [0i32; 3];
        let mut next = [0f32; 3];
        let mut gap = [0f32; 3];
        for i in 0..3 {
            let q = (p[i] - self.from[i]) / self.block;
            c[i] = q.floor() as i32;
            gap[i] = self.block / d[i].abs().max(1e-6);
            let left = if d[i] > 0. {
                c[i] as f32 + 1. - q
            } else {
                q - c[i] as f32
            };
            next[i] = left * gap[i];
        }
        let end = [w as i32, h as i32, l as i32];
        loop {
            let i = if next[0] < next[1] {
                if next[0] < next[2] { 0 } else { 2 }
            } else if next[1] < next[2] {
                1
            } else {
                2
            };
            let t = next[i];
            if t > far {
                return None;
            }
            c[i] += if d[i] > 0. { 1 } else { -1 };
            next[i] += gap[i];
            let side = i * 2 + usize::from(d[i] < 0.);
            if i == 1 && c[1] < 0 {
                // The ground lies below the lowest blocks.
                let q = c[2] as usize * w + c[0] as usize;
                return Some((self.blocks.len() + q, side, t));
            }
            if c[i] < 0 || c[i] >= end[i] {
                return None;
            }
            let at = (c[1] as usize * l + c[2] as usize) * w + c[0] as usize;
            if matches!(self.blocks[at][3], SOLID | SHINING) {
                return Some((at, side, t));
            }
        }
    }
    /// Light that leaves one side of a block towards everywhere.
    fn leaving(&mut self, at: usize, side: usize) -> [f32; 3] {
        if self.known[at] == 0 {
            self.lit.extend([[-1., 0., 0.]; 6]);
            self.known[at] = self.lit.len() as u32 / 6;
        }
        let slot = (self.known[at] as usize - 1) * 6 + side;
        if self.lit[slot][0] >= 0. {
            return self.lit[slot];
        }
        let [w, _, l] = self.size;
        let below = at >= self.blocks.len();
        let (color, kind) = if below {
            (self.ground[at - self.blocks.len()], SOLID)
        } else {
            let [r, g, b, kind] = self.blocks[at];
            ([r, g, b], kind)
        };
        let color = color.map(|c| linear(f32::from(c) / 255.));
        let cell = if below {
            let i = at - self.blocks.len();
            [i % w, 0, i / w]
        } else {
            [at % w, at / (w * l), at / w % l]
        };
        let mut n = [0.; 3];
        n[side / 2] = if side.is_multiple_of(2) { -1. } else { 1. };
        // Just in front of the middle of that side.
        let p: Pt = std::array::from_fn(|i| {
            let mid = self.from[i] + (cell[i] as f32 + 0.5) * self.block;
            if below && i == 1 {
                0.02
            } else {
                mid + n[i] * self.block * 0.52
            }
        });
        let mut sum = [0.; 3];
        let facing = (0..3).map(|i| n[i] * self.sun[i]).sum::<f32>();
        if facing > 0. && self.hit(p, self.sun, 60.).is_none() {
            for (sum, c) in sum.iter_mut().zip(self.sun_color) {
                *sum += c * facing;
            }
        }
        for lamp in &self.lamps {
            let d: Pt = std::array::from_fn(|i| lamp.at[i] - p[i]);
            let d2 = d.iter().map(|x| x * x).sum::<f32>();
            let r2 = lamp.reach * lamp.reach;
            let far = d2.sqrt().max(1e-3);
            let facing = (0..3).map(|i| n[i] * d[i]).sum::<f32>() / far;
            if d2 >= r2 || facing <= 0. {
                continue;
            }
            // Lamps hang close to things, so stop a little before them.
            if self.hit(p, d.map(|x| x / far), far - 1.2).is_some() {
                continue;
            }
            // The same falloff as in scene.frag.
            let fall = (1. - d2 * d2 / (r2 * r2)).powi(2) / (d2 + 1.) * facing;
            for (sum, c) in sum.iter_mut().zip(lamp.color) {
                *sum += c * fall;
            }
        }
        let plain = color[0] * 0.3 + color[1] * 0.58 + color[2] * 0.12;
        let up = if side == 3 { 0.45 } else { 0.2 };
        let out = std::array::from_fn(|i| {
            let albedo = (plain * 0.15 + color[i] * 0.85) * DULL;
            let own = if kind == SHINING { color[i] * 0.55 } else { 0. };
            albedo * (sum[i] / std::f32::consts::PI + self.sky[i] * up) + own
        });
        self.lit[slot] = out;
        out
    }
    /// Everything that arrives at one of the points.
    fn gather(&mut self, n: usize) {
        let [w, h, _] = self.volume.size;
        let c = [n % w, n / w % h, n / (w * h)];
        let p: Pt =
            std::array::from_fn(|i| self.volume.from[i] + c[i] as f32 * self.volume.step[i]);
        // Whoever stands inside a wall sees nothing.
        let Some(cell) = self.cell([
            p[0].max(self.from[0] + 0.01),
            p[1],
            p[2].max(self.from[2] + 0.01),
        ]) else {
            return;
        };
        if self.blocks[self.index(cell)][3] != OPEN {
            return;
        }
        let (mut sum, mut lean, mut bright) = ([0f32; 3], [0f32; 3], 0f32);
        let (mut sky, mut all) = (0., 0.);
        for i in 0..self.dirs.len() {
            let d = self.dirs[i];
            let up = d[1].max(0.);
            all += up;
            match self.hit(p, d, LONG) {
                Some((at, side, _)) => {
                    let c = self.leaving(at, side);
                    let luma = c[0] * 0.3 + c[1] * 0.58 + c[2] * 0.12;
                    bright += luma;
                    for k in 0..3 {
                        sum[k] += c[k];
                        lean[k] += luma * d[k];
                    }
                }
                None => sky += up,
            }
        }
        for k in 0..3 {
            self.volume.light[n * 4 + k] = sum[k] / self.dirs.len() as f32;
            self.volume.lean[n * 4 + k] = lean[k] / bright.max(1e-6);
        }
        self.volume.light[n * 4 + 3] = sky / all;
        self.valid[n] = true;
    }
    /// Points inside of things take over what their neighbors see, or walls would be dark.
    fn spread(&mut self) {
        let [w, h, d] = self.volume.size;
        for _ in 0..3 {
            let before = self.valid.clone();
            for n in 0..before.len() {
                if before[n] {
                    continue;
                }
                let (x, y, z) = (n % w, n / w % h, n / (w * h));
                let near = [
                    (x > 0, n.wrapping_sub(1)),
                    (x + 1 < w, n + 1),
                    (z > 0, n.wrapping_sub(w * h)),
                    (z + 1 < d, n + w * h),
                    (y > 0, n.wrapping_sub(w)),
                    (y + 1 < h, n + w),
                ];
                let from: Vec<usize> = near
                    .into_iter()
                    .filter(|&(ok, m)| ok && before[m])
                    .map(|(_, m)| m)
                    .collect();
                if from.is_empty() {
                    continue;
                }
                for list in [&mut self.volume.light, &mut self.volume.lean] {
                    for k in 0..4 {
                        list[n * 4 + k] =
                            from.iter().map(|m| list[m * 4 + k]).sum::<f32>() / from.len() as f32;
                    }
                }
                self.valid[n] = true;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn finish(m: &Mesh, env: &Env, lamps: &[Light]) -> Volume {
        let mut b = Bounce::new(V(16., 16.), env, lamps);
        // One step at a time gives the same as all at once.
        let steps = std::cell::Cell::new(0);
        loop {
            let late = || {
                steps.set(steps.get() + 1);
                steps.get() % 7 == 0
            };
            if let Some(v) = b.work(m, &late) {
                assert!(b.work(m, &|| false).is_none());
                return v;
            }
            assert!(steps.get() < 100_000);
        }
    }
    fn at(v: &Volume, p: Pt) -> (Pt, f32, Pt) {
        let c: [usize; 3] =
            std::array::from_fn(|i| ((p[i] - v.from[i]) / v.step[i]).round() as usize);
        let n = ((c[2] * v.size[1] + c[1]) * v.size[0] + c[0]) * 4;
        (
            [v.light[n], v.light[n + 1], v.light[n + 2]],
            v.light[n + 3],
            [v.lean[n], v.lean[n + 1], v.lean[n + 2]],
        )
    }
    #[test]
    fn a_red_wall_in_the_sun_warms_what_stands_before_it() {
        let env = Env {
            sun: light::toward(-1., 1., 0.),
            sun_color: [5., 5., 5.],
            ..Env::of(Level::WashPark)
        };
        let mut m = Mesh::default();
        m.bx([6., 3., 0.], [2., 6., 20.], 0xd02010);
        let v = finish(&m, &env, &[]);
        let (near, sky, lean) = at(&v, [3., 2.3, 0.]);
        let (off, open, _) = at(&v, [-12., 2.3, 0.]);
        assert!(
            near[0] / near[2] > off[0] / off[2] * 1.5,
            "{near:?} {off:?}"
        );
        assert!(near[0] > off[0] * 1.2);
        assert!(sky < open - 0.05 && open > 0.95, "{sky} {open}");
        assert!(lean[0] > 0.1, "it comes from the wall: {lean:?}");
        // Behind the wall there is no sun to bounce.
        let (behind, ..) = at(&v, [9., 1.2, 0.]);
        assert!(behind[0] < near[0] * 0.8, "{behind:?} {near:?}");
    }
    #[test]
    fn a_lamp_lights_its_side_of_a_wall_only_and_roofs_hide_the_sky() {
        let env = Env {
            sun_color: [0.; 3],
            sky: [0.01; 3],
            ..Env::of(Level::Denver)
        };
        let mut m = Mesh::default();
        m.bx([0., 4., 0.], [1., 8., 40.], 0xc0c0c0);
        m.bx([10., 5., 0.], [10., 1., 12.], 0xc0c0c0);
        let lamp = light::light(V(-4., 0.), 3., 12., 0x4080ff, 40.);
        let v = finish(&m, &env, &[lamp]);
        let (lit, ..) = at(&v, [-5., 2.3, 0.]);
        let (dark, sky, _) = at(&v, [9., 2.3, 0.]);
        assert!(lit[2] > 0.02 && lit[2] > lit[0] * 2., "{lit:?}");
        assert!(dark[2] < lit[2] * 0.05, "{dark:?} {lit:?}");
        assert!(sky < 0.5, "{sky}");
        assert!(v.light.iter().chain(&v.lean).all(|x| x.is_finite()));
    }
    #[test]
    fn nobody_inside_a_house_stays_dark() {
        let env = Env::of(Level::Mall);
        let mut m = Mesh::default();
        m.bx([0., 3., 0.], [5., 6., 5.], 0xa09080);
        let v = finish(&m, &env, &[]);
        let (inside, ..) = at(&v, [0., 1.2, 0.]);
        assert!(inside[0] > 0.01, "{inside:?}");
    }
    #[test]
    #[ignore = "prints how long every arena takes"]
    fn time_all_arenas() {
        std::thread::scope(|threads| {
            for hill in [false, true] {
                for level in Level::ALL.into_iter().chain(Level::CAMPAIGN_ONLY) {
                    if hill && Level::CAMPAIGN_ONLY.contains(&level) {
                        continue;
                    }
                    threads.spawn(move || {
                let s = State {
                    level,
                    hill,
                    ..Default::default()
                };
                let (m, lamps) = scenery(&s);
                let env = Env::of(level);
                let t = std::time::Instant::now();
                let mut b = Bounce::new(s.half(), &env, &lamps);
                let block = b.block;
                let v = b.work(&m, &|| false).unwrap();
                let took = t.elapsed();
                let n = v.light.len() as f32 / 4.;
                let mean = |k: usize| v.light.iter().skip(k).step_by(4).sum::<f32>() / n;
                println!(
                    "{level:?} {hill} {:?} block {block:.2} {took:?} light {:.3} {:.3} {:.3} sky {:.2} | sun {:?} sky {:?}",
                    v.size,
                    mean(0),
                    mean(1),
                    mean(2),
                    mean(3),
                    env.sun_color,
                    env.sky
                );
                });
                }
            }
        });
    }
}
