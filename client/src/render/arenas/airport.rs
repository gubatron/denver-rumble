use super::colfax::{
    Act, COP, DENIM, E, PARKA, PLUM, TWEED, W, ball, bar, barriers, on, part, person, say,
};
use super::zoo::{bison, disc, dot, put, rock, rod};
use super::*;
use crate::render::light::{light, toward};
/// Stormy dusk on the prairie. Peña Boulevard splits around the blue horse on its
/// way to the tents of the terminal.
pub(super) const ARENA: Arena = Arena {
    area: "Peña Boulevard, Denver",
    focus: V(-3.6, -16.8),
    reach: 33.,
    ground: 0xa89a68,
    env,
    signs: &[
        (0., -24.5, 4., 14., 0xffc880),
        (-20., -24.5, 4., 14., 0xffc880),
        (20., -24.5, 4., 14., 0xffc880),
        (0., 20., 1.6, 5., 0x60ff80),
        (-14., -13.2, 6.4, 12., 0xffd090),
        (14., -13.2, 6.4, 12., 0xffd090),
        (-3., 8., 6.4, 12., 0xffd090),
    ],
    build,
    live,
};
pub(super) const HORSE: V = V(0., -7.);
pub(super) const ROAD: u32 = 0x494f54;
pub(super) const CONCRETE: u32 = 0xb4aea2;
pub(super) const PAVING: u32 = 0x9c968e;
pub(super) const PRAIRIE: u32 = 0xadcd62;
pub(super) const WHITE: u32 = 0xe8e6de;
pub(super) const STEEL: u32 = 0x91959c;
pub(super) const GREEN: u32 = 0x17603c;
pub(super) const INK: u32 = 0x1b1c24;
pub(super) const GLASS: u32 = 0x254458;
pub(super) const LIT: u32 = 0xffd682;
/// Luggage. Nothing here is a team color.
pub(super) const CASES: [u32; 7] = [
    0x8c2f3a, 0x3a4c6c, 0x4c6a4a, 0x7a4a6c, 0x9a5a34, 0x3c3e46, 0xa89c8c,
];
pub(super) const CARS: [u32; 7] = [
    0xb9c2c8, 0x8e2320, 0x35564a, 0xd9d2c0, 0x4a3c5c, 0x6c7278, 0x23486c,
];

fn env() -> Env {
    Env {
        sun: toward(-0.95, 0.66, 0.42),
        sun_color: [7.4, 4.5, 2.3],
        sky: [0.50, 0.46, 0.92],
        ground: [0.32, 0.23, 0.18],
        backdrop: [0.04, 0.03, 0.07],
        exposure: 0.66,
        wet: 0.25,
        lamps: 1.2,
        haze: 0.,
        tints: [[0.98, 0.96, 1.10], [1.05, 1.0, 0.94]],
    }
}
/// Draw with enamel instead of stone.
pub(super) fn enamel(m: &mut Mesh, draw: impl FnOnce(&mut Mesh)) {
    let old = std::mem::replace(&mut m.2, Finish::Prop);
    draw(m);
    m.2 = old;
}

// The horse.
fn less(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot3(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn mix(a: Pt, b: Pt, t: f32) -> Pt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// Bones and muscles as tapered capsules: both ends, both radii, and how softly
/// each one melts into the rest. Forward, up, side. The viewer is on the minus side.
type Muscle = (Pt, Pt, f32, f32, f32);
const MUSCLES: &[Muscle] = &[
    // Rump, loin, barrel and chest, reared to about 55 degrees.
    ([-0.62, 4.2, 0.], [-0.1, 4.9, 0.], 0.98, 0.92, 0.3),
    ([-0.1, 4.9, 0.], [0.75, 6.1, 0.], 0.92, 1.1, 0.4),
    ([0.75, 6.1, 0.], [1.2, 6.95, 0.], 1.1, 0.98, 0.4),
    ([0.3, 6.75, 0.], [0.72, 7.75, 0.], 0.42, 0.42, 0.5),
    ([-0.6, 4.3, -0.5], [-0.35, 3.75, -0.62], 0.66, 0.62, 0.18),
    ([-0.6, 4.3, 0.5], [-0.35, 3.75, 0.62], 0.66, 0.62, 0.18),
    // Shoulders and breast.
    ([0.75, 7.2, -0.6], [1.5, 6.4, -0.66], 0.42, 0.5, 0.16),
    ([0.75, 7.2, 0.6], [1.5, 6.4, 0.66], 0.42, 0.5, 0.16),
    ([1.75, 6.95, -0.34], [1.85, 6.6, -0.34], 0.5, 0.42, 0.12),
    ([1.75, 6.95, 0.34], [1.85, 6.6, 0.34], 0.5, 0.42, 0.12),
    // Neck, arched, and swelling at the throat.
    ([1.0, 7.4, 0.], [1.28, 8.3, -0.05], 0.84, 0.62, 0.35),
    ([1.28, 8.3, -0.05], [1.62, 9.2, -0.12], 0.62, 0.42, 0.3),
    ([0.72, 7.9, 0.], [1.35, 9.35, -0.1], 0.34, 0.26, 0.3),
    // Skull, cheek, nose, muzzle and the open lower jaw.
    ([1.72, 9.3, -0.14], [2.3, 9.28, -0.24], 0.4, 0.36, 0.2),
    ([2.02, 9.0, -0.4], [2.12, 8.95, -0.42], 0.3, 0.26, 0.12),
    ([2.02, 9.0, 0.02], [2.12, 8.95, 0.0], 0.3, 0.26, 0.12),
    ([2.3, 9.28, -0.24], [3.22, 9.02, -0.44], 0.3, 0.21, 0.14),
    ([3.22, 9.02, -0.44], [3.4, 8.94, -0.48], 0.26, 0.22, 0.1),
    ([2.2, 8.78, -0.24], [2.98, 8.36, -0.4], 0.24, 0.15, 0.1),
    ([2.98, 8.36, -0.4], [3.1, 8.38, -0.42], 0.18, 0.15, 0.08),
    // Brow ridges.
    ([2.2, 9.56, -0.44], [2.5, 9.48, -0.46], 0.1, 0.08, 0.1),
    ([2.2, 9.56, 0.0], [2.5, 9.48, -0.06], 0.1, 0.08, 0.1),
    // Ears, pinned halfway back.
    ([1.62, 9.6, -0.32], [1.4, 10.05, -0.42], 0.14, 0.03, 0.08),
    ([1.62, 9.6, 0.04], [1.4, 10.05, 0.12], 0.14, 0.03, 0.08),
    // Near hind leg, planted forward: thigh, gaskin, hock, cannon, pastern.
    ([-0.4, 4.0, -0.62], [0.32, 3.2, -0.74], 0.72, 0.5, 0.2),
    ([0.32, 3.2, -0.74], [-0.62, 2.1, -0.78], 0.46, 0.24, 0.16),
    ([-0.85, 2.3, -0.78], [-0.6, 1.95, -0.78], 0.13, 0.23, 0.1),
    ([-0.62, 2.0, -0.78], [-0.3, 0.78, -0.8], 0.19, 0.17, 0.08),
    ([-0.3, 0.8, -0.8], [-0.12, 0.42, -0.8], 0.21, 0.19, 0.08),
    // Far hind leg, stepping back.
    ([-0.6, 4.0, 0.62], [-0.15, 3.05, 0.76], 0.72, 0.5, 0.2),
    ([-0.15, 3.05, 0.76], [-1.3, 2.15, 0.8], 0.46, 0.24, 0.16),
    ([-1.52, 2.32, 0.8], [-1.28, 2.0, 0.8], 0.13, 0.23, 0.1),
    ([-1.3, 2.05, 0.8], [-1.2, 0.78, 0.8], 0.19, 0.17, 0.08),
    ([-1.2, 0.8, 0.8], [-1.0, 0.42, 0.8], 0.21, 0.19, 0.08),
    // Near foreleg, struck high.
    ([1.5, 6.4, -0.66], [2.2, 6.45, -0.72], 0.48, 0.36, 0.2),
    ([2.2, 6.45, -0.72], [3.05, 6.95, -0.74], 0.34, 0.21, 0.12),
    ([3.05, 6.95, -0.74], [3.16, 6.88, -0.74], 0.24, 0.23, 0.08),
    ([3.14, 6.85, -0.74], [3.3, 5.75, -0.72], 0.18, 0.15, 0.08),
    ([3.3, 5.75, -0.72], [3.1, 5.4, -0.72], 0.2, 0.17, 0.08),
    // Far foreleg, folded lower.
    ([1.5, 6.3, 0.66], [2.1, 6.0, 0.72], 0.48, 0.36, 0.2),
    ([2.1, 6.0, 0.72], [2.95, 5.95, 0.74], 0.34, 0.21, 0.12),
    ([2.95, 5.95, 0.74], [3.05, 5.85, 0.74], 0.24, 0.23, 0.08),
    ([3.02, 5.85, 0.74], [2.8, 4.8, 0.74], 0.18, 0.15, 0.08),
    ([2.8, 4.8, 0.74], [2.5, 4.55, 0.74], 0.2, 0.17, 0.08),
    // Root of the tail.
    ([-1.3, 4.65, 0.], [-1.75, 4.85, 0.], 0.2, 0.16, 0.15),
];
/// Distance to the hide, negative inside.
fn hide(p: Pt) -> f32 {
    stretch(p, MUSCLES)
}
/// Distance to a single muscle.
fn sinew(p: Pt, &(a, b, ra, rb, _): &Muscle) -> f32 {
    let (ab, ap) = (less(b, a), less(p, a));
    let t = (dot3(ap, ab) / dot3(ab, ab)).clamp(0., 1.);
    let q = less(ap, ab.map(|v| v * t));
    dot3(q, q).sqrt() - (ra + (rb - ra) * t)
}
/// Distance to the hide over these muscles only.
fn stretch<'a>(p: Pt, muscles: impl IntoIterator<Item = &'a Muscle>) -> f32 {
    let mut d = 9f32;
    for muscle in muscles {
        let (e, k) = (sinew(p, muscle), muscle.4);
        let h = (k - (d - e).abs()).max(0.) / k;
        d = d.min(e) - h * h * k * 0.25;
    }
    d
}
/// Distance to the hide over these muscles, and which way is out.
fn slope(p: Pt, muscles: &[Muscle]) -> (f32, Pt) {
    let (mut d, mut n) = (9f32, [0.; 3]);
    for &(a, b, ra, rb, k) in muscles {
        let (ab, ap) = (less(b, a), less(p, a));
        let long = 1. / dot3(ab, ab);
        let t = dot3(ap, ab) * long;
        let on = t.clamp(0., 1.);
        let q = less(ap, ab.map(|v| v * on));
        let l = dot3(q, q).sqrt();
        let e = l - (ra + (rb - ra) * on);
        if e >= d + k {
            continue;
        }
        // A tapering muscle leans towards its thin end.
        let lean = if t == on { (rb - ra) * long } else { 0. };
        let g: Pt = std::array::from_fn(|i| q[i] / l.max(1e-6) - ab[i] * lean);
        let h = (k - (d - e).abs()).max(0.) / k;
        let part = if d < e { h * 0.5 } else { 1. - h * 0.5 };
        n = mix(n, g, part);
        d = d.min(e) - h * h * k * 0.25;
    }
    let l = dot3(n, n).sqrt().max(1e-5);
    (d, n.map(|v| v / l))
}
/// Where a line from the side meets the hide.
fn touch(x: f32, y: f32, side: f32) -> Option<Pt> {
    let mut z = side * 1.9;
    for _ in 0..40 {
        let d = hide([x, y, z]);
        if d < 0.004 {
            return Some([x, y, z]);
        }
        z -= side * d * 0.8;
        if z * side < -1.6 {
            break;
        }
    }
    None
}
const EYES: [Pt; 2] = [[2.4, 9.4, -0.56], [2.42, 9.4, 0.05]];
/// How much bigger than life the horse is.
const GRAND: f32 = 1.2;
/// Horse space to arena space. The hooves straddle `q`.
fn mount(q: V, y: f32, f: V, p: Pt) -> Pt {
    pt(
        on(q, f, (p[0] + 0.6) * GRAND, p[2] * GRAND),
        y + p[1] * GRAND,
    )
}
const STEP: f32 = 0.105;
const N: [usize; 3] = [66, 97, 32];
/// Cells along each side of a block that shares one list of muscles.
const B: usize = 4;
fn corner(i: usize, j: usize, k: usize) -> Pt {
    [
        -2.3 + i as f32 * STEP,
        0.15 + j as f32 * STEP,
        -1.68 + k as f32 * STEP,
    ]
}
fn id(i: usize, j: usize, k: usize) -> usize {
    (i * N[1] + j) * N[2] + k
}
fn block(i: usize, j: usize, k: usize) -> usize {
    id(i / B * B, j / B * B, k / B * B) / B
}
/// The skin over the muscles, one quad for every grid edge that crosses the surface.
/// It takes longer than a frame lasts, so it is made slice by slice before anyone
/// gets to the airport.
#[derive(Default)]
struct Skin {
    done: usize,
    field: Vec<f32>,
    /// Each block of cells only looks at the muscles that can reach it. The hide is
    /// where it would be with all of them.
    near: Vec<Vec<Muscle>>,
    points: Vec<Option<Pt>>,
    /// Corners and shade.
    quads: Vec<([Pt; 4], f32)>,
}
thread_local! {
    static SKIN: std::cell::RefCell<Skin> = std::cell::RefCell::default();
}
/// One slice of the horse. False when it is finished.
pub(in crate::render) fn rehearse() -> bool {
    SKIN.with_borrow_mut(Skin::step)
}
impl Skin {
    fn step(&mut self) -> bool {
        let n = self.done;
        let blocks = N[0].div_ceil(B);
        if n == 0 {
            self.field = vec![1.; N[0] * N[1] * N[2]];
            self.near = vec![vec![]; self.field.len().div_ceil(B)];
            self.points = vec![None; self.field.len()];
        }
        if n < blocks {
            self.measure(n * B);
        } else if n < blocks + N[0] - 1 {
            self.settle(n - blocks);
        } else if n < blocks + 2 * N[0] - 3 {
            self.join(n + 2 - blocks - N[0]);
        } else {
            (self.field, self.near, self.points) = Default::default();
            return false;
        }
        self.done += 1;
        true
    }
    fn measure(&mut self, bi: usize) {
        let reach = 1.35 * (B as f32 * 0.87 * STEP + 0.12);
        for bj in (0..N[1]).step_by(B) {
            for bk in (0..N[2]).step_by(B) {
                let mid = corner(bi, bj, bk).map(|v| v + B as f32 * 0.5 * STEP);
                let least = MUSCLES.iter().map(|m| sinew(mid, m)).fold(9., f32::min);
                if least > reach + 0.2 {
                    continue;
                }
                let list: Vec<_> = MUSCLES
                    .iter()
                    .filter(|m| sinew(mid, m) < least + 2. * reach + m.4)
                    .copied()
                    .collect();
                for i in bi..(bi + B).min(N[0]) {
                    for j in bj..(bj + B).min(N[1]) {
                        for k in bk..(bk + B).min(N[2]) {
                            // Deep inside only the sign counts.
                            self.field[id(i, j, k)] = if least < -reach {
                                -1.
                            } else {
                                stretch(corner(i, j, k), &list)
                            };
                        }
                    }
                }
                self.near[block(bi, bj, bk)] = list;
            }
        }
    }
    /// One point per cell the surface passes through, pulled onto the surface.
    fn settle(&mut self, i: usize) {
        for j in 0..N[1] - 1 {
            for k in 0..N[2] - 1 {
                let inside = (0..8)
                    .filter(|b| self.field[id(i + (b & 1), j + (b >> 1 & 1), k + (b >> 2))] < 0.)
                    .count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let mut p = corner(i, j, k).map(|v| v + STEP / 2.);
                for _ in 0..2 {
                    let (d, n) = slope(p, &self.near[block(i, j, k)]);
                    p = std::array::from_fn(|a| p[a] - n[a] * d);
                }
                self.points[id(i, j, k)] = Some(p);
            }
        }
    }
    fn join(&mut self, i: usize) {
        let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        for j in 1..N[1] - 1 {
            for k in 1..N[2] - 1 {
                for a in 0..3 {
                    let [d, u, v] = [axes[a], axes[(a + 1) % 3], axes[(a + 2) % 3]];
                    let beyond = self.field[id(i + d[0], j + d[1], k + d[2])];
                    if (self.field[id(i, j, k)] < 0.) == (beyond < 0.) {
                        continue;
                    }
                    let cell = |s: usize, t: usize| {
                        self.points[id(
                            i - s * u[0] - t * v[0],
                            j - s * u[1] - t * v[1],
                            k - s * u[2] - t * v[2],
                        )]
                    };
                    let (Some(a), Some(b), Some(c), Some(e)) =
                        (cell(0, 0), cell(1, 0), cell(1, 1), cell(0, 1))
                    else {
                        continue;
                    };
                    let mid = mix(a, c, 0.5);
                    let (_, n) = slope(mid, &self.near[block(i, j, k)]);
                    // Dark airbrushing where muscles meet, brighter on their crowns.
                    let open = hide(std::array::from_fn(|i| mid[i] + n[i] * 0.34)) / 0.34;
                    let low = (mid[1] / 2.2).clamp(0.55, 1.);
                    let s = (0.22 + 0.9 * open.clamp(0., 1.)) * (0.6 + 0.4 * low);
                    self.quads.push(([a, b, c, e], s));
                }
            }
        }
    }
}
fn skin(m: &mut Mesh, at: &dyn Fn(Pt) -> Pt) {
    SKIN.with_borrow_mut(|skin| {
        while skin.step() {}
        for &(q, s) in &skin.quads {
            m.quad(q.map(at), 0x2456dc, s);
        }
    });
}
/// Smooth tapered strand through points.
fn strand(m: &mut Mesh, p: &[Pt], r: f32, k: u32, n: usize) {
    let steps = (p.len() - 1) * 3;
    let at = |i: usize| {
        let u = i as f32 / 3.;
        let j = (u as usize).min(p.len() - 2);
        let t = u - j as f32;
        let (a, b, c, d) = (
            p[j.saturating_sub(1)],
            p[j],
            p[j + 1],
            p[(j + 2).min(p.len() - 1)],
        );
        std::array::from_fn(|i| {
            0.5 * (2. * b[i]
                + (c[i] - a[i]) * t
                + (2. * a[i] - 5. * b[i] + 4. * c[i] - d[i]) * t * t
                + (3. * b[i] - a[i] - 3. * c[i] + d[i]) * t * t * t)
        })
    };
    let wide = |i: usize| r * GRAND * (1.02 - (i as f32 / steps as f32).powi(2));
    for i in 0..steps {
        rod(m, at(i), at(i + 1), wide(i), wide(i + 1), k, n);
    }
}
/// Side views of the veins, in horse space.
const VEINS: &[&[(f32, f32)]] = &[
    &[
        (-0.1, 4.3),
        (0.35, 5.0),
        (0.55, 5.6),
        (1.05, 6.1),
        (1.3, 6.0),
    ],
    &[(0.35, 5.0), (0.75, 5.1), (0.95, 5.5)],
    &[(0.55, 5.6), (0.25, 6.0), (0.35, 6.5)],
    &[(1.25, 7.3), (1.4, 7.9), (1.35, 8.4), (1.65, 8.9)],
    &[(1.4, 7.9), (1.68, 8.2), (1.75, 8.7)],
    &[(0.9, 7.1), (1.2, 6.8), (1.15, 6.4), (1.6, 6.2)],
    &[(-0.7, 4.5), (-0.45, 4.0), (-0.1, 3.75), (0.1, 3.3)],
    &[(-0.45, 4.0), (-0.75, 3.7), (-0.6, 3.4)],
    &[(2.05, 9.15), (2.35, 9.1), (2.7, 9.16), (3.05, 9.0)],
    &[(2.35, 9.1), (2.5, 8.98), (2.8, 9.02)],
];
/// Blue Mustang, about 10 high from hoof to ear, rearing along `f`. It fades around
/// a player behind it, down to its hocks.
pub(super) fn mustang(m: &mut Mesh, q: V, y: f32, f: V) {
    let at = |p: Pt| mount(q, y, f, p);
    m.rigid(pt(q, y), |m| {
        enamel(m, |m| {
            let start = m.0.len();
            skin(m, &at);
            let hoof = |m: &mut Mesh, a: Pt, b: Pt| {
                rod(m, at(a), at(b), 0.24, 0.36, 0x14161e, 14);
                let c = mix(a, b, 1.02);
                rod(m, at(b), at(c), 0.36, 0.33, 0x0c0d12, 14);
            };
            hoof(m, [-0.12, 0.45, -0.8], [0.06, 0.0, -0.8]);
            hoof(m, [-1.02, 0.45, 0.8], [-0.86, 0.0, 0.8]);
            hoof(m, [3.1, 5.42, -0.72], [2.88, 5.05, -0.72]);
            hoof(m, [2.52, 4.56, 0.74], [2.16, 4.36, 0.74]);
            for line in VEINS {
                for side in [-1., 1.] {
                    let mut last = None;
                    for w in line.windows(2) {
                        for i in 0..5 {
                            let t = i as f32 / 5.;
                            let wave = 0.05 * (t * 6.3 + w[0].0 * 7.).sin();
                            let p = touch(
                                w[0].0 + (w[1].0 - w[0].0) * t + wave,
                                w[0].1 + (w[1].1 - w[0].1) * t,
                                side,
                            );
                            if let (Some(a), Some(b)) = (last, p) {
                                if dot3(less(a, b), less(a, b)) < 0.2 {
                                    rod(m, at(a), at(b), 0.046, 0.046, 0x4a80ec, 5);
                                }
                            }
                            last = p;
                        }
                    }
                }
            }
            // Mane: locks blown back off the crest, and a forelock.
            for i in 0..34 {
                let (u, s) = (i as f32 / 33., if i % 2 == 0 { -1. } else { 1. });
                let w = (i as f32 * 2.4).sin();
                let a = mix([0.55, 8.0, 0.], [1.4, 9.62, -0.12], u);
                let l = 1.05 + 0.4 * w + 0.35 * u;
                let z = s * (0.12 + 0.1 * w.abs());
                strand(
                    m,
                    &[
                        [a[0] + 0.15, a[1] - 0.12, a[2] + z * 0.4],
                        [a[0] - 0.22 * l, a[1] + 0.14, a[2] + z],
                        [a[0] - 0.68 * l, a[1] - 0.06 + 0.16 * w, a[2] + z * 2.2],
                        [a[0] - 1.12 * l, a[1] - 0.42 - 0.2 * w, a[2] + z * 3.],
                        [a[0] - 1.45 * l, a[1] - 0.4 + 0.3 * w, a[2] + z * 3.4],
                    ]
                    .map(at),
                    0.15,
                    [0x101219, 0x181c2c, 0x0d1220][i % 3],
                    6,
                );
            }
            for i in 0..5 {
                let z = -0.14 + (i as f32 - 2.) * 0.09;
                strand(
                    m,
                    &[
                        [1.6, 9.68, z],
                        [1.95, 9.86, z * 1.3],
                        [2.3, 9.74 - 0.05 * i as f32, z * 1.6 - 0.05],
                    ]
                    .map(at),
                    0.1,
                    0x12151f,
                    5,
                );
            }
            // Tail, thrown out and hanging behind the hocks.
            for i in 0..22 {
                let a = i as f32 * 2.4;
                let w = V(0.16, 0.).rot(a);
                let l = 1. + 0.12 * (a * 1.7).sin();
                strand(
                    m,
                    &[
                        [-1.6 + w.0 * 0.3, 4.8 + w.1 * 0.3, w.1 * 0.3],
                        [-2.2, 4.95 + w.0, w.1],
                        [-2.72 + w.0, 4.1, w.1 * 1.9],
                        [-2.62 + w.0 * 1.6, 2.9, w.1 * 2.2],
                        [-2.9 + w.0 * 2., 3.6 - 2. * l, w.1 * 2.6],
                    ]
                    .map(at),
                    0.15,
                    [0x101219, 0x181c2c, 0x0d1220][i % 3],
                    6,
                );
            }
            // Mouth, teeth, nostrils and sockets.
            rod(
                m,
                at([2.4, 8.86, -0.3]),
                at([3.16, 8.68, -0.44]),
                0.12,
                0.12,
                0x5c1420,
                8,
            );
            for i in 0..5 {
                let z = -0.56 + i as f32 * 0.05;
                rod(
                    m,
                    at([3.36, 8.8, z]),
                    at([3.34, 8.66, z]),
                    0.035,
                    0.03,
                    0xe8dcc0,
                    5,
                );
                rod(
                    m,
                    at([3.08, 8.46, z + 0.06]),
                    at([3.12, 8.6, z + 0.06]),
                    0.035,
                    0.03,
                    0xe8dcc0,
                    5,
                );
            }
            for s in [-1., 1.] {
                let c = [3.44, 9.0, -0.48 + s * 0.17];
                rod(
                    m,
                    at(c),
                    at([c[0] + 0.05, c[1], c[2] + s * 0.03]),
                    0.08,
                    0.06,
                    0x0a0c14,
                    8,
                );
            }
            for e in EYES {
                dot(m, at(e), [0.2, 0.17, 0.2], 0x0a0c14);
            }
            let cut = y + 3.;
            for t in m.0[start..].chunks_exact_mut(18) {
                let leg = t[1].min(t[7]).min(t[13]) < cut && (V(t[0], t[2]) - q).len() < 1.9;
                if !leg {
                    for v in t.chunks_exact_mut(6) {
                        v[4] += 4.;
                    }
                }
            }
        });
    });
}
/// Red eyes with an unsteady current, and the light they throw on the face.
pub(super) fn stare(m: &mut Mesh, lights: &mut Vec<Light>, q: V, y: f32, f: V, t: f32) {
    let dip = ((t * 1.3).sin() * (t * 2.9).sin()).max(0.).powi(6);
    let power = (1. - 0.45 * dip) * (0.94 + 0.06 * (t * 23.).sin());
    m.rigid(pt(q, y), |m| {
        let start = m.0.len();
        m.glow(|m| {
            for (e, s) in EYES.into_iter().zip([-1., 1.]) {
                let c = mount(q, y, f, [e[0] + 0.05, e[1], e[2] + s * 0.07]);
                dot(
                    m,
                    c,
                    [0.18; 3],
                    if power > 0.7 { 0xd81608 } else { 0x9c0c06 },
                );
            }
        });
        wolf::cutaway(m, start);
    });
    for (x, z, r, p) in [(2.9, -1.3, 4.5, 15.), (3.4, 0.8, 4., 9.)] {
        let c = mount(q, 0., f, [x, 9.45, z]);
        let v = q + (V(c[0], c[2]) - q) * 0.904;
        lights.push(light(v, y + 9.45 * GRAND * 1.107, r, 0xff2010, p * power));
    }
}
/// Pad, stepped plinth and name plate. The top is at 1.2.
pub(super) fn plinth(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    part(m, p, E, [0., 0.5, 0.], [w, 1., d], 0x8c8478);
    part(m, p, E, [0., 0.14, 0.], [w + 0.5, 0.28, d + 0.5], 0xa49c8e);
    part(m, p, E, [0., 1.09, 0.], [w + 0.1, 0.22, d + 0.1], 0xc0b8a8);
    // Sod set into the top, with a pad under the hooves and what admirers left.
    slab(
        m,
        p - V(r.0 - 0.45, r.1 - 0.45),
        p + V(r.0 - 0.45, r.1 - 0.45),
        1.206,
        PRAIRIE,
    );
    patch(m, p + V(0.1, 0.), V(2.1, 1.7), 1.214, 0xa49c8e);
    for i in 0..46 {
        let f = i as f32;
        let q = p + V(
            ((f * 0.7549).fract() * 2. - 1.) * (r.0 - 0.6),
            ((f * 0.5698).fract() * 2. - 1.) * (r.1 - 0.6),
        );
        if (q - p).len() < 1.9 {
            continue;
        }
        if i % 5 == 0 {
            dot(
                m,
                pt(q, 1.42),
                [0.13, 0.09, 0.13],
                [0xc8485c, 0xe8d8c0, 0x9a5cb8][i % 3],
            );
        }
        for j in 0..5 {
            let v = V(0.24, 0.).rot(f + j as f32 * 2.4);
            let w = V(-v.1, v.0) * 0.26;
            m.tri(
                pt(q + w, 1.2),
                pt(q - w, 1.2),
                pt(q + v, 1.62),
                [0xb8a058, 0x949050][j % 2],
                1.,
            );
        }
    }
    part(m, p, E, [0., 0.64, r.1 + 0.03], [5.1, 0.6, 0.08], 0x2c3040);
    say(
        m,
        p,
        E,
        [0., 0.64, r.1 + 0.09],
        "BLUE MUSTANG",
        0.062,
        0xffd890,
    );
}

// Ground.
/// Band along a line of points, with square ends.
pub(super) fn band(m: &mut Mesh, p: &[V], shift: f32, w: f32, y: f32, k: u32) {
    let last = p.len() - 1;
    let side = |i: usize| {
        let d = (p[(i + 1).min(last)] - p[i.saturating_sub(1)]).unit();
        V(-d.1, d.0)
    };
    for i in 0..last {
        let q = |i: usize, s: f32| pt(p[i] + side(i) * (shift + s * w / 2.), y);
        m.quad([q(i, -1.), q(i + 1, -1.), q(i + 1, 1.), q(i, 1.)], k, 1.);
    }
}
/// Broken line along a road.
pub(super) fn dashed(m: &mut Mesh, p: &[V], shift: f32, y: f32) {
    let mut walked = 0.;
    for w in p.windows(2) {
        let (v, l) = ((w[1] - w[0]).unit(), (w[1] - w[0]).len());
        let side = V(-v.1, v.0) * shift;
        while walked < l {
            let a = w[0] + v * walked + side;
            m.line(a, a + v * (l - walked).min(1.9), y, 0.15, WHITE);
            walked += 4.6;
        }
        walked -= l;
    }
}
/// Straight points and curves through `p`, about two units apart.
pub(super) fn curve(p: &[V]) -> Vec<V> {
    let mut line = p.to_vec();
    for _ in 0..3 {
        let mut next = vec![line[0]];
        for w in line.windows(2) {
            next.push(w[0] + (w[1] - w[0]) * 0.25);
            next.push(w[0] + (w[1] - w[0]) * 0.75);
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    line
}
/// One direction of the boulevard: shoulders, asphalt, three lanes.
pub(super) fn highway(m: &mut Mesh, p: &[V], w: f32) {
    band(m, p, 0., w + 1.2, 0.014, 0x9c9070);
    band(m, p, 0., w, 0.021, ROAD);
    for s in [-1., 1.] {
        band(
            m,
            p,
            s * (w / 2. - 0.35),
            0.16,
            0.028,
            [0xd8a030, WHITE][usize::from(s > 0.)],
        );
        dashed(m, p, s * w / 6., 0.028);
    }
}
pub(super) fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
/// Straight ahead, or splitting: 0 ahead, 1 right, -1 left.
pub(super) fn arrow(m: &mut Mesh, q: V, f: V, turn: f32) {
    let p = |x: f32, z: f32| pt(on(q, f, x, z), 0.034);
    m.quad(
        [p(-1.6, -0.12), p(0.6, -0.12), p(0.6, 0.12), p(-1.6, 0.12)],
        WHITE,
        1.,
    );
    if turn == 0. {
        m.tri(p(0.5, -0.45), p(1.7, 0.), p(0.5, 0.45), WHITE, 1.);
    } else {
        let s = turn;
        m.quad(
            [p(0.4, 0.), p(0.64, 0.), p(0.9, 0.7 * s), p(0.66, 0.7 * s)],
            WHITE,
            1.,
        );
        m.tri(
            p(0.4, 0.6 * s),
            p(1.2, 0.6 * s),
            p(0.85, 1.4 * s),
            WHITE,
            1.,
        );
    }
}
/// Dry bunch grass, sage and yucca wherever `free` allows.
pub(super) fn meadow(m: &mut Mesh, half: V, n: usize, free: &dyn Fn(V) -> bool) {
    for i in 0..n {
        let f = i as f32;
        let seed = V(
            ((f * 0.754_877_7).fract() * 2. - 1.) * half.0,
            ((f * 0.569_840_3).fract() * 2. - 1.) * half.1,
        );
        // Grass gathers in drifts, thick in the middle and thin at the edge.
        let drift = (seed.0 * 0.31).sin() + (seed.1 * 0.43 + seed.0 * 0.13).cos();
        if drift < -0.9 {
            continue;
        }
        let sage = i % 29 == 7;
        for c in 0..if sage { 1 } else { 1 + (drift + 1.1) as usize } {
            let q = seed + V(0.5, 0.).rot(f + c as f32 * 2.1) * c.min(1) as f32;
            if !free(q) {
                continue;
            }
            let g = f + c as f32 * 5.3;
            let tall = 0.42 + 0.34 * (g * 1.7).sin().abs() + 0.12 * drift;
            let k = if sage {
                [0x7c8a70, 0x8c9880]
            } else {
                [
                    [0xb8a058, 0xd0bc78],
                    [0xa08c4c, 0xbca868],
                    [0x949050, 0xb4ac68],
                ][i % 3]
            };
            let blades = if sage { 12 } else { 5 };
            for j in 0..blades {
                let v = V(if sage { 0.4 } else { 0.26 }, 0.).rot(g + j as f32 * 2.4);
                let w = V(-v.1, v.0) * 0.26;
                let y = tall * (0.75 + 0.25 * (j as f32 * 2.1).cos());
                // The tips lean with the wind off the mountains.
                m.tri(
                    pt(q + w, 0.),
                    pt(q - w, 0.),
                    pt(q + v + V(0.14, 0.05), y),
                    k[j % 2],
                    1.,
                );
            }
        }
    }
}
/// Ragged patch of ground.
pub(super) fn patch(m: &mut Mesh, c: V, r: V, y: f32, k: u32) {
    let v = |i: usize| {
        let a = (i % 40) as f32 * std::f32::consts::TAU / 40.;
        let rough = 0.86
            + 0.09 * (a * 3. + c.0).sin()
            + 0.06 * (a * 7. + c.1).sin()
            + 0.03 * (a * 13. + c.0).cos();
        pt(c + V(r.0 * a.cos(), r.1 * a.sin()) * rough, y)
    };
    for i in 0..40 {
        m.tri(pt(c, y), v(i), v(i + 1), k, 1.);
    }
}
/// Greener ground with a dry margin.
pub(super) fn pasture(m: &mut Mesh, c: V, r: V) {
    patch(m, c, r * 1.16, 0.0015, 0xa39a5c);
    patch(m, c, r, 0.008, PRAIRIE);
}
/// Highway lamp: a thin mast with two arms along `f`.
pub(super) fn mast(m: &mut Mesh, q: V, f: V) {
    rod(m, pt(q, 0.), pt(q, 7.), 0.12, 0.07, 0x4a525c, 8);
    part(m, q, E, [0., 0.2, 0.], [0.4, 0.4, 0.4], CONCRETE);
    for s in [-1., 1.] {
        rod(
            m,
            pt(q, 6.8),
            pt(q + f * (1.5 * s), 7.2),
            0.05,
            0.04,
            0x4a525c,
            5,
        );
        part(
            m,
            q + f * (1.8 * s),
            f,
            [0., 7.2, 0.],
            [0.8, 0.12, 0.3],
            0x4a525c,
        );
        m.glow(|m| {
            part(
                m,
                q + f * (1.8 * s),
                f,
                [0., 7.12, 0.],
                [0.6, 0.05, 0.22],
                0xffe0a8,
            )
        });
    }
}
/// Commuter rail car, 4.6 high.
pub(super) fn railcar(m: &mut Mesh, p: V, r: V, name: &str) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let trucks = [-r.0 + 2.6, -r.0 + 4.4, r.0 - 4.4, r.0 - 2.6];
    wheels(m, p, E, &trucks, r.1 - 0.35, 0.42);
    part(m, p, E, [0., 0.7, 0.], [w - 1., 0.5, d - 0.5], INK);
    enamel(m, |m| {
        part(m, p, E, [0., 1.5, 0.], [w, 1.2, d], 0xc4c8ca);
        part(
            m,
            p,
            E,
            [0., 1.16, 0.],
            [w + 0.03, 0.22, d + 0.03],
            0x2c4a7c,
        );
        part(m, p, E, [0., 1.4, 0.], [w + 0.03, 0.1, d + 0.03], 0xb8502c);
    });
    let start = m.0.len();
    part(m, p, E, [0., 2.7, 0.], [w - 0.05, 1.3, d - 0.06], GLASS);
    enamel(m, |m| {
        part(m, p, E, [0., 3.66, 0.], [w, 0.7, d], 0xc4c8ca);
        part(m, p, E, [0., 4.1, 0.], [w - 0.2, 0.3, d - 0.6], 0xa8acb0);
        let n = (w / 2.2) as usize;
        for i in 0..=n {
            let x = (i as f32 / n as f32 - 0.5) * (w - 0.3);
            for s in [-1., 1.] {
                part(
                    m,
                    p,
                    E,
                    [x, 2.7, s * (r.1 - 0.02)],
                    [0.3, 1.32, 0.08],
                    0xc4c8ca,
                );
            }
        }
        for x in [-0.28, 0.28] {
            for s in [-0.55, 0.55] {
                part(
                    m,
                    p,
                    E,
                    [x * w + s, 2.3, r.1 + 0.02],
                    [1., 2.7, 0.08],
                    0xd0a838,
                );
                part(
                    m,
                    p,
                    E,
                    [x * w + s, 2.75, r.1 + 0.06],
                    [0.6, 1.2, 0.05],
                    INK,
                );
            }
        }
    });
    for i in 0..3 {
        let x = (i as f32 - 1.) * w * 0.3;
        part(m, p, E, [x, 4.42, 0.], [w * 0.16, 0.34, 1.7], 0x83949b);
    }
    m.glow(|m| {
        for i in 0..(w / 2.2) as usize {
            if i % 3 != 1 {
                let x = (i as f32 + 0.5) * 2.2 - r.0;
                part(m, p, E, [x, 2.85, r.1 - 0.01], [1.4, 0.7, 0.03], 0xd8b078);
            }
        }
        for s in [-0.9, 0.9] {
            part(m, p, E, [-r.0, 1.5, s], [0.08, 0.26, 0.34], 0xffe8b0);
            part(m, p, E, [r.0, 1.5, s], [0.08, 0.26, 0.34], 0xc02418);
        }
    });
    part(
        m,
        p - V(r.0, 0.),
        W,
        [0., 2.75, 0.],
        [d - 0.8, 1.2, 0.06],
        INK,
    );
    part(
        m,
        p,
        E,
        [0., 3.66, r.1 + 0.02],
        [name.len() as f32 * 0.42, 0.56, 0.06],
        INK,
    );
    say(m, p, E, [0., 3.66, r.1 + 0.08], name, 0.055, 0xffb050);
    // Pantograph.
    let at = |x: f32, y: f32, z: f32| pt(p + V(x, z), y);
    for z in [-0.4, 0.4] {
        bar(
            m,
            at(r.0 * 0.5, 4.3, z),
            at(r.0 * 0.5 + 1.1, 5., z),
            0.04,
            0.04,
            INK,
            5,
        );
        bar(
            m,
            at(r.0 * 0.5 + 1.1, 5., z),
            at(r.0 * 0.5 + 0.3, 5.6, z),
            0.04,
            0.04,
            INK,
            5,
        );
    }
    bar(
        m,
        at(r.0 * 0.5 + 0.3, 5.6, -0.9),
        at(r.0 * 0.5 + 0.3, 5.6, 0.9),
        0.05,
        0.05,
        INK,
        5,
    );
    wolf::cutaway(m, start);
}
/// Ballast, ties, rails and the wire overhead, along x.
pub(super) fn tracks(m: &mut Mesh, a: f32, b: f32, z: f32) {
    slab(m, V(a, z - 1.9), V(b, z + 1.9), 0.012, 0x7c7468);
    let n = ((b - a) / 1.1) as usize;
    for i in 0..n {
        let x = a + (i as f32 + 0.5) * 1.1;
        m.line(V(x, z - 1.4), V(x, z + 1.4), 0.024, 0.36, 0xa09888);
    }
    for s in [-0.75, 0.75] {
        m.line(V(a, z + s), V(b, z + s), 0.044, 0.13, STEEL);
    }
}

// Things.
pub(super) fn suitcase(m: &mut Mesh, q: V, y: f32, f: V, [w, h, d]: Pt, k: u32) {
    enamel(m, |m| {
        part(m, q, f, [0., y + h / 2., 0.], [w, h, d], k);
        for s in [-1., 1.] {
            part(
                m,
                q,
                f,
                [s * w * 0.28, y + h / 2., 0.],
                [0.07, h + 0.03, d + 0.03],
                0x2c2a30,
            );
        }
        part(
            m,
            q,
            f,
            [0., y + h + 0.03, 0.],
            [w * 0.3, 0.07, 0.08],
            0x2c2a30,
        );
    });
}
/// Shirts and socks around a case that burst.
pub(super) fn spill(m: &mut Mesh, q: V, n: usize) {
    for i in 0..n {
        let f = i as f32;
        let p = q + V(0.5 + 0.35 * (f * 1.7).sin().abs() * 3., 0.).rot(f * 2.4 + q.0);
        let v = E.rot(f * 1.3);
        let k = [0xa8484c, 0xd8d0c0, 0x4c5c84, 0x7c9484, 0xb88c9c][i % 5];
        let y = 0.036 + 0.0004 * f;
        m.line(p, p + v * 0.55, y, 0.38, k);
        m.line(
            p + v * 0.1 - V(-v.1, v.0) * 0.36,
            p + v * 0.1 + V(-v.1, v.0) * 0.36,
            y + 0.006,
            0.16,
            k,
        );
    }
}
/// Heap of luggage that fills its cover, 1.2 high.
pub(super) fn luggage(m: &mut Mesh, p: V, r: V, seed: usize) {
    let n = (r.0 / 0.62).round() as usize;
    let w = r.0 * 2. / n as f32;
    for i in 0..n {
        for j in 0..2 {
            let q = p + V((i as f32 + 0.5) * w - r.0, (j as f32 - 0.5) * r.1);
            let k = |a: usize| CASES[(i * 3 + j * 5 + seed + a) % 7];
            if (i + j + seed) % 3 == 0 {
                suitcase(m, q, 0., E, [w * 0.94, 1.17, r.1 * 0.9], k(0));
            } else {
                suitcase(m, q, 0., E, [w * 0.96, 0.62, r.1 * 0.94], k(1));
                suitcase(
                    m,
                    q,
                    0.62,
                    E.rot(0.08 * (i as f32 - 1.)),
                    [w * 0.86, 0.55, r.1 * 0.8],
                    k(4),
                );
            }
        }
    }
}
/// Tilted panels on a rack, over the steel cabinets that make them solid.
pub(super) fn solar(m: &mut Mesh, p: V, r: V, h: f32) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let low = h - 0.62;
    part(
        m,
        p,
        E,
        [0., low * 0.5 - 0.05, 0.],
        [w - 0.5, low - 0.1, d - 0.7],
        0x77766f,
    );
    let n = (w / 1.5).round() as usize;
    for i in 0..=n {
        let x = i as f32 / n as f32 * (w - 0.3) - r.0 + 0.15;
        part(m, p, E, [x, low / 2., r.1 - 0.2], [0.1, low, 0.1], STEEL);
        part(
            m,
            p,
            E,
            [x, h / 2. - 0.1, -r.1 + 0.2],
            [0.1, h - 0.2, 0.1],
            STEEL,
        );
        if i < n && i % 2 == 0 {
            part(
                m,
                p,
                E,
                [x + 0.75, low * 0.45, r.1 - 0.36],
                [1., low * 0.6, 0.06],
                0x5c5e60,
            );
        }
    }
    let at = |x: f32, u: f32, y: f32| pt(p + V(x, r.1 - u * d), low + u * 0.6 + y);
    enamel(m, |m| {
        m.quad(
            [
                at(-r.0, 0., 0.),
                at(r.0, 0., 0.),
                at(r.0, 1., 0.),
                at(-r.0, 1., 0.),
            ],
            0xb8bcc0,
            1.,
        );
        m.quad(
            [
                at(-r.0, 0., 0.),
                at(r.0, 0., 0.),
                at(r.0, 0., -0.12),
                at(-r.0, 0., -0.12),
            ],
            0xb8bcc0,
            0.8,
        );
        for s in [-1., 1.] {
            m.quad(
                [
                    at(s * r.0, 0., 0.),
                    at(s * r.0, 1., 0.),
                    at(s * r.0, 1., -0.12),
                    at(s * r.0, 0., -0.12),
                ],
                0xb8bcc0,
                0.8,
            );
        }
        for i in 0..n {
            for j in 0..2 {
                let cell = w / n as f32;
                let (x, u) = (i as f32 * cell - r.0 + 0.05, j as f32 * 0.5 + 0.02);
                let e = cell - 0.1;
                let k = [0x141f3c, 0x182646, 0x121b34][(i * 2 + j) % 3];
                m.quad(
                    [
                        at(x, u, 0.02),
                        at(x + e, u, 0.02),
                        at(x + e, u + 0.46, 0.02),
                        at(x, u + 0.46, 0.02),
                    ],
                    k,
                    1.,
                );
                for a in 1..4 {
                    let x = x + e * a as f32 / 4.;
                    m.quad(
                        [
                            at(x - 0.012, u, 0.03),
                            at(x + 0.012, u, 0.03),
                            at(x + 0.012, u + 0.46, 0.03),
                            at(x - 0.012, u + 0.46, 0.03),
                        ],
                        0x66728c,
                        1.,
                    );
                }
                for a in 1..3 {
                    let u = u + 0.153 * a as f32;
                    m.quad(
                        [
                            at(x, u, 0.03),
                            at(x + e, u, 0.03),
                            at(x + e, u + 0.008, 0.03),
                            at(x, u + 0.008, 0.03),
                        ],
                        0x66728c,
                        1.,
                    );
                }
            }
        }
    });
}
/// Inverter cabinet for the solar rows.
pub(super) fn inverter(m: &mut Mesh, p: V, r: V, h: f32) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    part(m, p, E, [0., 0.12, 0.], [w, 0.24, d], CONCRETE);
    part(
        m,
        p,
        E,
        [0., h / 2., 0.],
        [w - 0.1, h - 0.1, d - 0.1],
        0x8c958c,
    );
    part(m, p, E, [0., h - 0.06, 0.], [w, 0.12, d], 0xa8b0a4);
    for i in 0..7 {
        part(
            m,
            p - V(r.0, 0.),
            W,
            [0., 0.7 + i as f32 * 0.18, 0.],
            [d * 0.6, 0.06, 0.06],
            0x5a625c,
        );
    }
    for s in [-1., 1.] {
        part(
            m,
            p + V(0., r.1),
            E,
            [s * w * 0.23, 1.25, 0.],
            [w * 0.42, 1.8, 0.05],
            0x7a837a,
        );
        part(
            m,
            p + V(0., r.1),
            E,
            [s * 0.12, 1.2, 0.05],
            [0.06, 0.3, 0.06],
            INK,
        );
    }
    part(
        m,
        p + V(0., r.1),
        E,
        [w * 0.23, 1.7, 0.05],
        [0.4, 0.36, 0.04],
        0xd8b040,
    );
    m.drum(p, h, 0.05, 0.5, INK, 14);
}
fn wheels(m: &mut Mesh, p: V, f: V, xs: &[f32], half: f32, r: f32) {
    for &x in xs {
        for s in [-1., 1.] {
            let c = |z: f32| pt(on(p, f, x, s * z), r);
            bar(m, c(half - 0.35), c(half + 0.02), r, r, 0x16161c, 16);
            bar(m, c(half), c(half + 0.05), r * 0.55, r * 0.55, STEEL, 12);
        }
    }
}
/// Parking shuttle, 3.2 high. The lots really are named after mountains.
pub(super) fn shuttle(m: &mut Mesh, p: V, r: V, name: &str, stripe: u32) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let f = E * -1.;
    wheels(m, p, f, &[-w * 0.3, w * 0.32], r.1, 0.46);
    enamel(m, |m| {
        part(m, p, f, [0., 0.5, 0.], [w - 0.1, 0.4, d - 0.2], INK);
        part(m, p, f, [0., 1.02, 0.], [w, 0.8, d], WHITE);
        part(m, p, f, [0., 0.82, 0.], [w + 0.03, 0.2, d + 0.03], stripe);
        part(m, p, f, [0., 1.4, 0.], [w - 0.2, 0.05, d - 0.2], 0x5c5a62);
    });
    let start = m.0.len();
    part(m, p, f, [0., 1.92, 0.], [w - 0.06, 1.05, d - 0.06], GLASS);
    enamel(m, |m| {
        part(m, p, f, [0., 2.68, 0.], [w, 0.48, d], WHITE);
        part(
            m,
            p,
            f,
            [0.4, 3.04, 0.],
            [w * 0.5, 0.32, d * 0.62],
            0xc8c8c4,
        );
        let n = 6;
        for i in 0..=n {
            let x = (i as f32 / n as f32 - 0.5) * (w - 0.2);
            for s in [-1., 1.] {
                part(
                    m,
                    p,
                    f,
                    [x, 1.92, s * (r.1 - 0.02)],
                    [0.14, 1.06, 0.08],
                    WHITE,
                );
            }
        }
        // Mountains along the side, one per lot.
        for i in 0..5 {
            let x = i as f32 * 1.1 - 2.6;
            let v = |x: f32, y: f32| pt(p + V(x, r.1 + 0.03), y);
            m.tri(
                v(x - 0.8, 0.96),
                v(x + 0.8, 0.96),
                v(x, 1.36 - 0.06 * (i % 2) as f32),
                stripe,
                1.,
            );
        }
    });
    part(m, p, E, [0., 2.68, r.1], [4.4, 0.38, 0.06], INK);
    say(m, p, E, [0., 2.68, r.1 + 0.06], name, 0.045, 0xffb050);
    part(m, p - V(r.0, 0.), W, [0., 2.68, 0.], [1.8, 0.36, 0.06], INK);
    say(
        m,
        p - V(r.0 + 0.06, 0.),
        W,
        [0., 2.68, 0.],
        "LOT",
        0.05,
        0xffb050,
    );
    m.glow(|m| {
        for s in [-0.85, 0.85] {
            part(m, p, f, [r.0, 0.95, s], [0.06, 0.24, 0.34], 0xffe8b0);
            part(m, p, f, [-r.0, 1.05, s], [0.06, 0.32, 0.2], 0xc02418);
        }
    });
    wolf::cutaway(m, start);
}
/// Airport pickup with a light bar. 2.4 high.
pub(super) fn patrol(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    wheels(m, p, E, &[-w * 0.3, w * 0.32], r.1, 0.46);
    enamel(m, |m| {
        part(m, p, E, [0., 0.72, 0.], [w, 0.56, d - 0.1], WHITE);
        part(
            m,
            p,
            E,
            [w * 0.34, 1.08, 0.],
            [w * 0.31, 0.32, d - 0.16],
            WHITE,
        );
        part(
            m,
            p,
            E,
            [0., 0.74, 0.],
            [w + 0.02, 0.18, d - 0.06],
            0xc8642c,
        );
        for s in [-1., 1.] {
            part(
                m,
                p,
                E,
                [-w * 0.27, 1.16, s * (r.1 - 0.14)],
                [w * 0.45, 0.42, 0.14],
                WHITE,
            );
        }
        part(
            m,
            p,
            E,
            [-r.0 + 0.08, 1.16, 0.],
            [0.14, 0.42, d - 0.2],
            WHITE,
        );
        part(m, p, E, [0.35, 1.9, 0.], [1.7, 0.2, d - 0.3], WHITE);
        part(m, p, E, [0.35, 2.2, 0.], [0.5, 0.36, 1.5], 0x3a3c44);
    });
    part(m, p, E, [0.4, 1.52, 0.], [2., 0.62, d - 0.24], GLASS);
    // Cones and one lost case in the bed.
    for i in 0..3 {
        super::colfax::cone(m, p + V(-2.1 + i as f32 * 0.5, 0.4));
    }
    suitcase(m, p + V(-1.6, -0.4), 1., E, [1., 0.9, 0.5], 0x7a4a6c);
    m.glow(|m| {
        for s in [-0.7, 0.7] {
            part(m, p, E, [r.0, 0.8, s], [0.06, 0.22, 0.32], 0xffe8b0);
            part(m, p, E, [-r.0, 0.9, s], [0.06, 0.26, 0.2], 0xc02418);
        }
    });
}
/// Tug and carts, 1.7 high.
pub(super) fn baggage(m: &mut Mesh, p: V, r: V, seed: usize) {
    let w = r.0 * 2.;
    let tug = p - V(r.0 - 1.05, 0.);
    wheels(m, tug, E, &[-0.6, 0.6], r.1 - 0.1, 0.32);
    enamel(m, |m| {
        part(
            m,
            tug,
            E,
            [0., 0.6, 0.],
            [2.1, 0.56, r.1 * 2. - 0.1],
            0xb85c34,
        );
        part(m, tug, E, [-0.65, 0.95, 0.], [0.7, 0.3, 1.5], 0xb85c34);
        part(m, tug, E, [0.6, 1.3, 0.], [0.2, 0.8, 1.2], INK);
        part(m, tug, E, [0.3, 0.98, 0.], [0.6, 0.2, 1.2], INK);
        for s in [-0.8, 0.8] {
            part(m, tug, E, [-0.2, 1.24, s], [0.08, 0.8, 0.08], INK);
            part(m, tug, E, [0.9, 1.24, s], [0.08, 0.8, 0.08], INK);
        }
        part(m, tug, E, [0.35, 1.65, 0.], [1.3, 0.1, 1.8], WHITE);
    });
    let n = ((w - 2.1) / 2.4).round() as usize;
    let l = (w - 2.1) / n as f32;
    for c in 0..n {
        let q = p + V(-r.0 + 2.1 + (c as f32 + 0.5) * l, 0.);
        wheels(m, q, E, &[-l * 0.3, l * 0.3], r.1 - 0.2, 0.24);
        part(m, q, E, [-l / 2., 0.4, 0.], [0.5, 0.08, 0.1], INK);
        part(m, q, E, [0., 0.5, 0.], [l - 0.25, 0.14, r.1 * 2.], 0x5c6468);
        for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let at = q + V((i as f32 - 0.5) * (l - 0.4) / 2., (j as f32 - 0.5) * r.1);
            let k = |a: usize| CASES[(c * 3 + i * 5 + j * 2 + seed + a) % 7];
            suitcase(m, at, 0.57, E, [l / 2. - 0.24, 0.58, r.1 * 0.88], k(0));
            suitcase(m, at, 1.15, E, [l / 2. - 0.3, 0.5, r.1 * 0.8], k(3));
        }
    }
}
/// Bus stop on the kerb, 2.4 high.
pub(super) fn stop(m: &mut Mesh, p: V, r: V, name: &str) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    part(m, p, E, [0., 0.08, 0.], [w, 0.14, d], CONCRETE);
    part(m, p, E, [0., 1.25, -r.1 + 0.1], [w, 2.1, 0.1], GLASS);
    for x in [-r.0 + 0.1, 0., r.0 - 0.1] {
        for z in [-r.1 + 0.1, r.1 - 0.1] {
            part(m, p, E, [x, 1.15, z], [0.14, 2.3, 0.14], 0x4a525c);
        }
    }
    part(m, p, E, [0.4, 0.55, -0.35], [w - 1.6, 0.12, 0.6], 0xbb7244);
    for x in [-1., 0.4, 1.8] {
        part(m, p, E, [x, 0.3, -0.35], [0.1, 0.5, 0.5], 0x4a525c);
    }
    let start = m.0.len();
    // A small white peak, like its big brothers on the terminal.
    part(m, p, E, [0., 2.28, 0.], [w, 0.14, d], 0x4a525c);
    peaks(m, p, V(r.0, r.1), 2.35, 0.5, 2, 1);
    wolf::cutaway(m, start);
    part(m, p, E, [0., 2.12, r.1 + 0.02], [w * 0.8, 0.4, 0.08], GREEN);
    say(m, p, E, [0., 2.12, r.1 + 0.08], name, 0.042, 0xfff0e0);
}
/// Double-sided guard rail.
pub(super) fn guard(m: &mut Mesh, p: V, r: V) {
    let (f, r) = if r.0 > r.1 { (E, r) } else { (W, V(r.1, r.0)) };
    let n = (r.0 / 0.8) as usize;
    for i in 0..=n {
        let x = (i as f32 / n as f32 * 2. - 1.) * (r.0 - 0.15);
        part(m, p, f, [x, 0.58, 0.], [0.18, 1.16, 0.3], 0x67442e);
        part(
            m,
            p,
            f,
            [x, 0.86, 0.],
            [0.14, 0.24, r.1 * 2. - 0.16],
            0x67442e,
        );
    }
    // Two folds of steel on each side.
    let z = |s: f32, i: usize| s * (r.1 - [0.12, 0., 0.08, 0., 0.12][i]);
    let y = [0.52, 0.64, 0.82, 1., 1.12];
    for s in [-1., 1.] {
        for i in 0..4 {
            let at = |x: f32, i: usize| pt(on(p, f, x, z(s, i)), y[i]);
            m.quad(
                [at(-r.0, i), at(r.0, i), at(r.0, i + 1), at(-r.0, i + 1)],
                STEEL,
                1.,
            );
        }
        for e in [-1., 1.] {
            bar(
                m,
                pt(on(p, f, e * r.0, z(s, 2)), 0.5),
                pt(on(p, f, e * r.0, z(s, 2)), 1.14),
                0.1,
                0.1,
                STEEL,
                8,
            );
        }
    }
    m.glow(|m| {
        for i in 0..4 {
            let x = (i as f32 / 3. * 2. - 1.) * (r.0 - 0.3);
            part(m, p, f, [x, 1.2, 0.], [0.12, 0.12, 0.2], 0xff9030);
        }
    });
}
/// Overhead sign on two thin legs. `boards` are center, width and lines of text.
pub(super) fn gantry(m: &mut Mesh, p: V, span: f32, y: f32, boards: &[(f32, f32, &[&str])]) {
    for s in [-1., 1.] {
        for z in [-0.35, 0.35] {
            bar(
                m,
                pt(p + V(s * span / 2., z), 0.),
                pt(p + V(s * span / 2., z * 0.6), y + 1.2),
                0.11,
                0.09,
                STEEL,
                8,
            );
        }
    }
    for h in [y - 0.5, y + 0.7] {
        for z in [-0.2, 0.2] {
            bar(
                m,
                pt(p + V(-span / 2., z), h),
                pt(p + V(span / 2., z), h),
                0.07,
                0.07,
                STEEL,
                6,
            );
        }
    }
    let n = (span / 1.4) as usize;
    for i in 0..n {
        let x = |i: usize| (i as f32 / n as f32 - 0.5) * span;
        let h = |i: usize| y - 0.5 + 1.2 * (i % 2) as f32;
        bar(
            m,
            pt(p + V(x(i), 0.), h(i)),
            pt(p + V(x(i + 1), 0.), h(i + 1)),
            0.045,
            0.045,
            STEEL,
            5,
        );
    }
    let start = m.0.len();
    for &(x, w, lines) in boards {
        let h = lines.len() as f32 * 1.16 + 0.3;
        enamel(m, |m| {
            part(m, p, E, [x, y, 0.42], [w, h, 0.12], WHITE);
            part(m, p, E, [x, y, 0.46], [w - 0.14, h - 0.14, 0.12], GREEN);
        });
        for (i, line) in lines.iter().enumerate() {
            let h = y + ((lines.len() - 1) as f32 / 2. - i as f32) * 1.14;
            say(m, p, E, [x, h, 0.54], line, 0.082, 0xf4f0e4);
        }
        for s in [-0.3, 0.3] {
            m.glow(|m| {
                part(
                    m,
                    p,
                    E,
                    [x + s * w, y - h / 2. - 0.12, 0.8],
                    [0.5, 0.08, 0.16],
                    0xffe8c0,
                )
            });
        }
    }
    wolf::cutaway(m, start);
}
pub(super) fn boulders(m: &mut Mesh, p: V, r: V) {
    rock(
        m,
        p - V(r.0 * 0.42, 0.),
        0.,
        V(r.0 * 0.6, r.1),
        1.2,
        0.14,
        p.0,
    );
    rock(
        m,
        p + V(r.0 * 0.5, 0.05),
        0.,
        V(r.0 * 0.5, r.1 * 0.9),
        1.18,
        0.16,
        p.1,
    );
    rock(
        m,
        p + V(r.0 * 0.8, r.1 + 0.3),
        0.,
        V(0.5, 0.4),
        0.4,
        0.2,
        0.3,
    );
}
/// Gargoyle that travels light: a stone imp sitting up in an open case.
pub(super) fn gargoyle(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    enamel(m, |m| {
        part(m, p, E, [0., 0.3, 0.1], [w, 0.6, d - 0.2], 0x8a5a38);
        for x in [-1., 1.] {
            part(m, p, E, [x, 0.3, 0.1], [0.16, 0.63, d - 0.16], 0x4c3426);
            part(m, p, E, [x, 0.42, r.1], [0.2, 0.24, 0.06], 0xc8a860);
        }
        part(
            m,
            p,
            E,
            [0., 0.61, 0.1],
            [w - 0.24, 0.04, d - 0.44],
            0x8c2f3a,
        );
        part(m, p, E, [0., 0.85, -r.1 + 0.1], [w, 0.7, 0.2], 0x8a5a38);
        part(
            m,
            p,
            E,
            [0., 0.85, -r.1 + 0.21],
            [w - 0.24, 0.5, 0.04],
            0x8c2f3a,
        );
    });
    put(m, p + V(0., 0.1), 0.6, 2.2, 1., |t| {
        let k = 0x8c8a84;
        t.ball([0., 0.5, 0.], [0.36, 0.44, 0.38], k);
        t.ball([0.22, 1.12, 0.], [0.3, 0.27, 0.27], k);
        t.ball([0.46, 1.03, 0.], [0.16, 0.12, 0.17], k);
        for s in [-1., 1.] {
            t.limb(
                [0.12, 1.3, 0.14 * s],
                [-0.05, 1.68, 0.26 * s],
                0.08,
                0.01,
                k,
            );
            t.limb([0.1, 1.15, 0.25 * s], [0., 1.32, 0.52 * s], 0.1, 0.01, k);
            t.limb([0.05, 0.75, 0.3 * s], [0.5, 0.3, 0.3 * s], 0.11, 0.08, k);
            t.limb([-0.05, 0.25, 0.3 * s], [0.45, 0.1, 0.36 * s], 0.17, 0.1, k);
            // Folded wings.
            for i in 0..3 {
                let u = i as f32;
                t.limb(
                    [-0.25, 0.8, 0.18 * s],
                    [-0.6 - 0.05 * u, 1.45 - 0.4 * u, (0.5 + 0.12 * u) * s],
                    0.09,
                    0.03,
                    0x7c7a76,
                );
            }
            t.ball([0.46, 1.2, 0.12 * s], [0.05; 3], 0xff8531);
        }
    });
}
/// Service hatch with a ladder down and a green light nobody will explain.
pub(super) fn hatch(m: &mut Mesh, p: V, r: V) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    for s in [-1., 1.] {
        part(
            m,
            p,
            E,
            [s * (r.0 - 0.2), 0.58, 0.],
            [0.4, 1.16, d],
            CONCRETE,
        );
        part(
            m,
            p,
            E,
            [0., 0.58, s * (r.1 - 0.2)],
            [w, 1.16, 0.4],
            CONCRETE,
        );
        part(m, p, E, [s * 0.35, 1.3, 0.35], [0.08, 0.5, 0.08], STEEL);
    }
    m.glow(|m| part(m, p, E, [0., 0.3, 0.], [w - 0.8, 0.1, d - 0.8], 0x2c9c4c));
    for i in 0..3 {
        part(
            m,
            p,
            E,
            [0., 0.5 + i as f32 * 0.26, 0.6],
            [0.6, 0.06, 0.06],
            STEEL,
        );
    }
    // Lid thrown open, and a grille people can stand on.
    for i in 0..7 {
        part(
            m,
            p,
            E,
            [i as f32 * 0.32 - 0.96, 1.15, 0.],
            [0.07, 0.08, d - 0.7],
            STEEL,
        );
    }
    part(
        m,
        p,
        E,
        [0., 1.55, -r.1 + 0.1],
        [w - 0.6, 0.9, 0.1],
        0x7a7c74,
    );
    for i in -4..=4 {
        let k = if i % 2 == 0 { 0xc8a030 } else { INK };
        part(
            m,
            p,
            E,
            [i as f32 * (w - 0.3) / 9., 0.95, r.1 + 0.01],
            [(w - 0.3) / 9., 0.2, 0.05],
            k,
        );
    }
    part(m, p, E, [0., 0.55, r.1 + 0.02], [w - 0.3, 0.42, 0.05], INK);
    say(
        m,
        p,
        E,
        [0., 0.55, r.1 + 0.07],
        "NO TUNNELS HERE",
        0.028,
        0xf0e8d0,
    );
}
/// Commuter in a good suit. His flight is to Lemuria.
pub(super) fn lizard(m: &mut Mesh, q: V, f: V) {
    let turn = f.1.atan2(f.0);
    put(m, q, 0., turn, 1., |t| {
        let (suit, scale) = (0x34384a, 0x5c8a3c);
        for s in [-1., 1.] {
            t.limb(
                [0., 0.95, 0.11 * s],
                [0.02, 0.08, 0.13 * s],
                0.13,
                0.09,
                suit,
            );
            t.limb(
                [-0.03, 0.05, 0.13 * s],
                [0.24, 0.05, 0.14 * s],
                0.07,
                0.05,
                INK,
            );
            t.limb([0., 1.48, 0.24 * s], [0.12, 1.1, 0.32 * s], 0.1, 0.07, suit);
            t.limb(
                [0.12, 1.1, 0.32 * s],
                [0.36, 1.05, 0.22 * s],
                0.07,
                0.05,
                suit,
            );
            t.ball([0.4, 1.05, 0.2 * s], [0.07; 3], scale);
            t.ball([0.24, 1.86, 0.12 * s], [0.06; 3], 0xffb038);
        }
        t.limb([0., 0.85, 0.], [0., 1.5, 0.], 0.2, 0.25, suit);
        t.ball([0., 1.5, 0.], [0.2, 0.12, 0.26], suit);
        t.limb([0.21, 1.5, 0.], [0.23, 1.1, 0.], 0.05, 0.06, 0x9c2c34);
        t.ball([0.05, 1.8, 0.], [0.2, 0.17, 0.16], scale);
        t.limb([0.12, 1.77, 0.], [0.48, 1.7, 0.], 0.13, 0.07, scale);
        t.limb([-0.15, 0.85, 0.], [-0.5, 0.35, 0.1], 0.11, 0.07, scale);
        t.limb([-0.5, 0.35, 0.1], [-0.95, 0.12, 0.3], 0.07, 0.01, scale);
        for i in 0..4 {
            t.limb(
                [-0.02 - 0.06 * i as f32, 1.95 - 0.14 * i as f32, 0.],
                [-0.14 - 0.06 * i as f32, 2.04 - 0.14 * i as f32, 0.],
                0.04,
                0.005,
                0x3c6428,
            );
        }
        // Newspaper.
        t.limb([0.42, 1.2, -0.25], [0.42, 1.2, 0.25], 0.03, 0.03, 0xd8d4c8);
    });
}

// The terminal.
/// White fabric over two rows of masts: `n` along, `rows` deep, eaves at `y`.
pub(super) fn peaks(m: &mut Mesh, p: V, r: V, y: f32, h: f32, n: usize, rows: usize) {
    let step = r.0 * 2. / n as f32;
    let deep = r.1 * 2. / rows as f32;
    let mast = |i: usize, j: usize| {
        let tall = [1., 0.84, 0.92, 0.78][(i + j * 2) % 4];
        (
            V((i as f32 + 0.5) * step - r.0, (j as f32 + 0.5) * deep - r.1),
            h * tall,
        )
    };
    let rise = |v: V| {
        let mut y = 0f32;
        for i in 0..n {
            for j in 0..rows {
                let (c, tall) = mast(i, j);
                let d = V((v.0 - c.0) / step, (v.1 - c.1) / deep).len();
                // Fabric hangs in a steep cusp from every mast.
                y = y.max(tall * (1. - d / 0.8).max(0.).powf(1.75));
            }
        }
        // Edges are pulled down between masts.
        let edge = ((v.1.abs() - r.1 * 0.7) / (r.1 * 0.3)).clamp(0., 1.);
        let wave = (v.0 / step * std::f32::consts::TAU).cos();
        y + h * 0.05 * edge * wave
    };
    let (a, b) = ((n * 14).min(130), rows * 14);
    let v = |i: usize, j: usize| {
        V(
            (i as f32 / a as f32 * 2. - 1.) * r.0,
            (j as f32 / b as f32 * 2. - 1.) * r.1,
        )
    };
    let at = |i: usize, j: usize| {
        let v = v(i, j);
        pt(p + v, y + rise(v))
    };
    enamel(m, |m| {
        for i in 0..a {
            for j in 0..b {
                // Seams run down from the masts.
                let s = if i % 7 == 0 { 0.9 } else { 1. };
                m.quad(
                    [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                    0xf4f1ea,
                    s,
                );
            }
        }
        if h < 1. {
            return;
        }
        for i in 0..n {
            for j in 0..rows {
                let (c, tall) = mast(i, j);
                bar(
                    m,
                    pt(p + c, y + tall * 0.9),
                    pt(p + c, y + tall + 0.7),
                    0.16,
                    0.06,
                    0xd8d4cc,
                    6,
                );
                ball(m, pt(p + c, y + tall * 0.98), 0.24, 0xf4f1ea);
            }
        }
    });
}
/// Glass front under the tents, with a kerb canopy and level signs. `q` is the
/// middle of the wall that faces the viewer.
pub(super) fn concourse(m: &mut Mesh, q: V, w: f32, h: f32, d: f32, sign: &str, at: f32) {
    part(m, q, E, [0., h / 2., -d / 2.], [w, h, d], 0xc8c0b0);
    part(
        m,
        q,
        E,
        [0., 0.3, -d / 2.],
        [w + 0.2, 0.6, d + 0.2],
        0x8c8478,
    );
    let n = (w / 2.4) as usize;
    for i in 0..n {
        let x = (i as f32 + 0.5) / n as f32 * w - w / 2.;
        let b = w / n as f32;
        for (y, tall) in [(1.55, 2.3), (h - 1.3, 2.)] {
            part(m, q, E, [x, y, 0.03], [b - 0.3, tall, 0.1], GLASS);
            part(m, q, E, [x, y, 0.1], [0.07, tall, 0.06], STEEL);
            if (i * 7 + tall as usize) % 5 < 3 {
                m.glow(|m| {
                    part(
                        m,
                        q,
                        E,
                        [x - b * 0.2, y - 0.2, 0.09],
                        [b * 0.34, tall * 0.7, 0.03],
                        0xd8a868,
                    )
                });
            }
        }
        part(
            m,
            q,
            E,
            [x - b / 2., h / 2., 0.14],
            [0.26, h, 0.34],
            0xdcd4c4,
        );
    }
    // The side wall the viewer sees.
    let side = q - V(w / 2., d / 2.);
    for i in 0..(d / 2.6) as usize {
        let x = (i as f32 + 0.5) * 2.6 - d / 2.;
        for (y, tall) in [(1.55, 2.3), (h - 1.3, 2.)] {
            part(m, side, W, [x, y, 0.03], [2.1, tall, 0.1], GLASS);
            part(m, side, W, [x, y, 0.1], [0.07, tall, 0.06], STEEL);
        }
        part(
            m,
            side,
            W,
            [x - 1.3, h / 2., 0.12],
            [0.26, h, 0.3],
            0xdcd4c4,
        );
    }
    // Kerb canopy, lit from below.
    part(m, q, E, [0., 3., 1.2], [w, 0.24, 2.6], 0xe4dfd4);
    m.glow(|m| part(m, q, E, [0., 2.86, 1.6], [w - 0.4, 0.05, 0.3], LIT));
    part(m, q, E, [0., 3.02, 2.52], [w, 0.4, 0.1], 0x4a525c);
    let l = sign.len() as f32 * 6. * 0.15;
    part(m, q, E, [at, 4., 2.4], [l + 1.2, 1.5, 0.2], 0x2c3040);
    say(m, q, E, [at, 4., 2.54], sign, 0.15, 0xffe8c0);
}

// Beyond the line.
pub(super) fn tumbleweed(m: &mut Mesh, q: V, y: f32, r: f32, turn: f32) {
    m.rigid(pt(q, y), |m| {
        for i in 0..14 {
            let a = i as f32 * 2.4;
            let p = |t: f32| {
                let v = V(r, 0.).rot(t * 1.9 + a);
                let w = V(v.0, r * 0.8 * (a * 1.7 + t).sin()).rot(turn);
                [q.0 + w.0, y + w.1, q.1 + v.1]
            };
            for j in 0..2 {
                rod(
                    m,
                    p(j as f32 * 0.8),
                    p(j as f32 * 0.8 + 0.8),
                    0.035,
                    0.03,
                    [0x9c7c4c, 0xb8965c][i % 2],
                    3,
                );
            }
        }
    });
}
pub(super) fn prairie_dog(m: &mut Mesh, q: V, y: f32, turn: f32) {
    put(m, q, y, turn, 1., |t| {
        t.n = 7;
        let k = 0xb08850;
        t.ball([0., 0.24, 0.], [0.16, 0.27, 0.16], k);
        t.ball([0.04, 0.56, 0.], [0.14, 0.13, 0.12], k);
        t.ball([0.15, 0.53, 0.], [0.07, 0.05, 0.06], 0x8c6838);
    });
}
/// Burrow mound with a hole.
pub(super) fn burrow(m: &mut Mesh, q: V) {
    for i in 0..3 {
        disc(
            m,
            q,
            0.03 + i as f32 * 0.012,
            V(1. - 0.25 * i as f32, 0.8 - 0.2 * i as f32),
            [0x9c7c50, 0xa88858, 0x3a2c20][i],
            14,
        );
    }
}
fn hawk(m: &mut Mesh, q: V, y: f32, turn: f32, flap: f32) {
    put(m, q, y, turn, 1.4, |t| {
        t.n = 6;
        t.ball([0., 0., 0.], [0.42, 0.13, 0.14], 0x4c3828);
        t.ball([0.42, 0.04, 0.], [0.13, 0.1, 0.1], 0x8c6440);
        for s in [-1., 1.] {
            t.limb(
                [0.1, 0.03, 0.1 * s],
                [0.02, 0.1 + flap, 0.75 * s],
                0.11,
                0.09,
                0x54402e,
            );
            t.limb(
                [0.02, 0.1 + flap, 0.75 * s],
                [-0.2, 0.16 + flap * 1.6, 1.35 * s],
                0.09,
                0.02,
                0x4c3424,
            );
        }
        t.limb([-0.35, 0., 0.], [-0.78, 0., 0.], 0.07, 0.17, 0x7c4c34);
    });
}
/// Whether grass may grow here: off the paving and out from under the cover.
fn open(q: V, layout: &[Cover]) -> bool {
    let road = (-21.2..-11.8).contains(&q.1) || (6.2..15.8).contains(&q.1) || q.1 < -20.;
    !road
        && layout
            .iter()
            .all(|c| (q.0 - c.0.0).abs() > c.1.0 + 0.3 || (q.1 - c.0.1).abs() > c.1.1 + 0.3)
}
fn ground(m: &mut Mesh, layout: &[Cover]) {
    // Greener grass on the horse's mound and in the median, bare dirt between.
    pasture(m, V(0., -4.8), V(14.5, 7.6));
    for (x, z, a, b) in [
        (-30., 2., 9., 5.),
        (31., -7., 8., 6.),
        (-16., 19.4, 15., 3.6),
        (22., 24., 17., 6.),
        (0., 28., 15., 5.),
        (-40., 24., 13., 9.),
    ] {
        pasture(m, V(x, z), V(a, b));
    }
    for i in 0..26 {
        let f = i as f32;
        let q = V(
            (f * 0.7549).fract() * 96. - 48.,
            (f * 0.5698).fract() * 58. - 18.,
        );
        patch(
            m,
            q,
            V(3. + 2. * f.sin(), 1.8 + (f * 2.).cos()),
            -0.0015,
            [0x8c7c54, 0xb8a874][i % 2],
        );
    }
    let run = |z: f32| [V(-90., z), V(90., z)];
    highway(m, &run(-16.5), 8.);
    highway(m, &run(11.), 8.);
    // Gravel under the solar rows.
    for s in [-1f32, 1.] {
        let (a, b) = (s * 13., s * 29.);
        slab(m, V(a.min(b), -10.6), V(a.max(b), 4.2), 0.01, 0x988c74);
    }
    // Kerb and forecourt in front of the terminal.
    slab(m, V(-90., -26.6), V(90., -20.3), 0.036, PAVING);
    for i in -30..=30 {
        let x = i as f32 * 2.;
        m.line(V(x, -26.6), V(x, -20.3), 0.042, 0.05, 0x6c665e);
    }
    m.line(V(-90., -20.4), V(90., -20.4), 0.048, 0.3, 0xd0c8b8);
    m.line(V(-90., -23.6), V(90., -23.6), 0.042, 0.05, 0x6c665e);
    for (x, z, turn) in [
        (-3., -19.2, 0.),
        (-3., -16.5, 0.),
        (3., -13.8, 1.),
        (29., -19.2, 0.),
        (29., -13.8, 1.),
        (-16., -13.8, 1.),
    ] {
        arrow(m, V(x, z), E, turn);
    }
    for (x, z) in [(1., 8.3), (1., 11.), (-13., 8.3), (14., 9.3)] {
        arrow(m, V(x, z), E * -1., 0.);
    }
    // Skid marks and a zebra crossing from the kerb to the mound.
    for i in 0..5 {
        let z = -19.6 + i as f32 * 1.55;
        m.line(V(-1.6, z), V(1.6, z), 0.034, 0.7, 0xd2d0c0);
    }
    for s in [0., 1.4] {
        band(
            m,
            &curve(&[
                V(10., 12. + s),
                V(14., 11.2 + s),
                V(17., 8.4 + s),
                V(21., 7. + s),
            ]),
            0.,
            0.26,
            0.032,
            0x2c2e32,
        );
    }
    meadow(m, V(47., 40.), 5200, &|q| {
        open(q, layout)
            && !((13.4..28.6).contains(&q.0.abs())
                && (-10.4..4.).contains(&q.1)
                && (q.0 * 7. + q.1).sin() < 0.9)
    });
    // Wild sunflowers and penstemon at the horse's feet.
    for i in 0..90 {
        let f = i as f32;
        let q = V(0., -6.) + V(4.4 + 5. * (f * 0.7549).fract(), 0.).rot(f * f * 0.37);
        if !open(q, layout) {
            continue;
        }
        let k = [0xd86a3c, 0x9a5cb8, 0xe8d8c0, 0xc8485c][i % 4];
        rod(m, pt(q, 0.), pt(q, 0.4), 0.025, 0.02, 0x6c8a3c, 3);
        dot(m, pt(q, 0.44), [0.12, 0.07, 0.12], k);
    }
}
fn beyond(m: &mut Mesh) {
    // Terminal, close enough to read as the mountain range it copies.
    let q = V(0., -25.7);
    concourse(m, q, 84., 5.2, 17., "DENVER AIRPORT", 9.);
    peaks(m, q - V(0., 8.4), V(42., 8.8), 5.1, 8.6, 9, 2);
    for (x, name) in [(-27., "LEVEL 5 ARRIVALS"), (28., "LEVEL 6 DEPARTURES")] {
        part(m, q, E, [x, 4., 2.4], [9.4, 1., 0.16], GREEN);
        say(m, q, E, [x, 4., 2.52], name, 0.08, 0xfff4e0);
    }
    for i in -7..=7 {
        let x = i as f32 * 5.6;
        if i != 0 {
            rod(
                m,
                pt(V(x, -23.5), 0.),
                pt(V(x, -23.5), 2.9),
                0.16,
                0.13,
                0xd8d0c0,
                8,
            );
        }
    }
    // Solar farm rolling away at both ends, and across the south.
    for s in [-1., 1.] {
        for i in 0..5 {
            solar(m, V(s * 41., -9.6 + i as f32 * 3.8), V(5., 1.2), 1.7);
        }
        for x in [40., 52.] {
            solar(m, V(s * x, 20.), V(5., 1.2), 1.7);
        }
    }
    // The train to town passes behind the bison.
    tracks(m, -90., 90., 33.);
    for (x, name) in [(-13.6, "A LINE"), (13.6, "UNION STATION")] {
        railcar(m, V(x - 20., 33.), V(13.2, 1.6), name);
    }
    for i in -3..=3 {
        let q = V(i as f32 * 14., 35.4);
        rod(m, pt(q, 0.), pt(q, 6.4), 0.14, 0.1, 0x4a525c, 6);
        rod(
            m,
            pt(q, 6.),
            pt(q - V(0., 2.6), 6.),
            0.06,
            0.05,
            0x4a525c,
            5,
        );
    }
    rod(
        m,
        pt(V(-66., 33.), 5.75),
        pt(V(66., 33.), 5.75),
        0.02,
        0.02,
        INK,
        3,
    );
    // Bison, burrows and a fence along the prairie.
    for (x, z, a, s) in [
        (-4., 28., 0.5, 1.),
        (1.5, 29.6, 2.8, 0.95),
        (-38., 27., 0.2, 1.),
        (17., 27.6, 3.4, 1.05),
        (37., 28., 2.6, 1.),
        (3., 27.4, 1.4, 0.55),
    ] {
        put(m, V(x, z), 0., a, s, |t| bison(t, 0x3c2a20, 0x6a4a30));
    }
    for i in -22..=22 {
        let q = V(i as f32 * 3., 24.4);
        rod(m, pt(q, 0.), pt(q, 1.1), 0.07, 0.06, 0x6a4e39, 5);
    }
    for y in [0.45, 0.75, 1.02] {
        rod(
            m,
            pt(V(-66., 24.4), y),
            pt(V(66., 24.4), y),
            0.018,
            0.018,
            STEEL,
            3,
        );
    }
    for q in [V(-28.6, 4.8), V(30., 5.2), V(-3.4, 23.), V(31., 18.)] {
        burrow(m, q);
    }
}
fn cover(m: &mut Mesh, layout: &[Cover]) {
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        let east = p.0 > 0.;
        let w = (r.0 * 20.).round() as u32;
        match (k, w) {
            (22, 60) => plinth(m, p, r),
            (22, 30) if p.1 < 0. => gargoyle(m, p, r),
            (22, 30) => hatch(m, p, r),
            (24, 54) => patrol(m, p, r),
            (23, 90) => solar(m, p, r, 1.7),
            (24, 22) => inverter(m, p, r, 2.4),
            (25, 84) if east => shuttle(m, p, r, "PIKES PEAK", 0x5c3c84),
            (25, 84) => shuttle(m, p, r, "MT ELBERT", 0x8c3440),
            (22, 50) => barriers(m, p, r.0 * 2.),
            (22, 36) => luggage(m, p, r, i),
            (24, 50) => stop(m, p, r, if east { "PARKING LOTS" } else { "HOTELS" }),
            (22, 32) => boulders(m, p, r),
            (22, 80) => guard(m, p, r),
            (23, 70) => baggage(m, p, r, i),
            _ => {}
        }
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    ground(m, layout);
    cover(m, layout);
    mustang(m, HORSE, 1.2, E * -1.);
    beyond(m);
    gantry(
        m,
        V(-14.2, -20.2),
        13.,
        6.,
        &[
            (-3., 5.8, &["TERMINAL", "WEST"]),
            (3.2, 5.8, &["TERMINAL", "EAST"]),
        ],
    );
    gantry(
        m,
        V(13., 15.6),
        12.,
        6.,
        &[
            (-2.9, 5.4, &["I-70", "DENVER"]),
            (2.9, 5.4, &["E-470", "BOULDER"]),
        ],
    );
    for (x, z) in [
        (-9.6, -2.4),
        (10.4, -2.6),
        (13.2, -21.),
        (-18.4, -21.8),
        (3.4, 17.2),
    ] {
        spill(m, V(x, z), 9);
    }
    suitcase(m, V(-10.4, -1.2), 0., E.rot(0.6), [0.9, 0.3, 0.6], CASES[0]);
    for (x, z) in [
        (-14., -11.6),
        (14., -11.6),
        (-3., 6.4),
        (31., 6.4),
        (-31., 6.4),
    ] {
        mast(m, V(x, z), W);
    }
    // People keep to the kerb.
    for (i, (x, z, d)) in [
        (-13., -22.8, E),
        (-8.6, -22.9, V(0., 1.)),
        (10., -22.8, V(-0.6, 0.8)),
        (19.6, -22.9, V(0.4, 1.)),
        (30., -23.4, V(-1., 0.3)),
        (-31., -23.3, V(1., 0.4)),
    ]
    .into_iter()
    .enumerate()
    {
        let who = [DENIM, PARKA, TWEED, COP, PLUM][i % 5];
        person(
            m,
            V(x, z),
            0.04,
            d,
            who,
            [Act::Wait, Act::Hip, Act::Lean][i % 3],
            0.,
        );
        suitcase(
            m,
            V(x + 0.8, z + 0.1),
            0.04,
            d,
            [0.36, 0.8, 0.5],
            CASES[i % 7],
        );
    }
    lizard(m, V(-22.6, -20.8), V(-0.4, 1.));
}
/// Life on the prairie: a hawk, tumbleweeds and prairie dogs that duck.
pub(super) fn wildlife(
    m: &mut Mesh,
    t: f32,
    hawks: &[(V, f32)],
    weeds: &[(f32, f32)],
    reach: f32,
    dogs: &[V],
) {
    for (i, &(c, r)) in hawks.iter().enumerate() {
        let a = t * 0.22 + i as f32 * 2.;
        hawk(
            m,
            c + V(r, 0.).rot(a),
            9.5 + (t * 0.4).sin(),
            a + 1.7,
            0.12 * (t * 5.).sin() * (t * 0.7).sin().max(0.),
        );
    }
    for (i, &(z, speed)) in weeds.iter().enumerate() {
        let x = (t * speed + i as f32 * 31.).rem_euclid(reach * 2.) - reach;
        let hop = (x * 0.9).sin().abs() * 0.4;
        tumbleweed(
            m,
            V(x, z + (x * 0.13).sin() * 1.3),
            0.5 + hop,
            0.45,
            -x * 1.6,
        );
    }
    for (i, &q) in dogs.iter().enumerate() {
        let up = ((t * 0.5 + i as f32 * 1.9).sin() * 3.).clamp(-1., 1.) * 0.4 - 0.36;
        prairie_dog(m, q, up, 2.4 + (t * 0.8 + i as f32).sin().signum() * 0.7);
    }
}
/// Amber light bar on a truck.
pub(super) fn beacon(m: &mut Mesh, lights: &mut Vec<Light>, p: V, y: f32, t: f32) {
    let on = (t * 2.4).fract() < 0.5;
    m.glow(|m| {
        for s in [-1., 1.] {
            let k = if (s > 0.) == on { 0xffa020 } else { 0x5c3410 };
            part(m, p, E, [0., y, s * 0.42], [0.42, 0.22, 0.6], k);
        }
    });
    lights.push(light(
        p + V(0., if on { 1. } else { -1. }),
        y + 0.5,
        7.,
        0xffa030,
        10.,
    ));
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    stare(m, lights, HORSE, 1.2, E * -1., t);
    beacon(m, lights, V(0.35, 13.), 2.36, t);
    wildlife(
        m,
        t,
        &[(V(20., 6.), 9.)],
        &[(5., 2.6), (17., 1.9)],
        44.,
        &[V(-28.6, 4.8), V(30., 5.2), V(-3.4, 23.), V(31., 18.)],
    );
}
#[test]
fn airport_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 1.);
    println!("airport live {}", m.0.len() / 18);
    assert!(m.0.len() / 18 <= 2000);
    m.clear();
    build(&mut m, &Level::Airport.layout());
    println!("airport small {}", m.0.len() / 18);
    assert!(m.0.len() / 18 < 150_000);
}
