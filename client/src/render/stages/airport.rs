use super::*;
use std::f32::consts::{PI, TAU};
pub(super) const SHOW: Show = Show {
    figure,
    scene,
    blow,
    ..PLAIN
};
// What the horse is doing. The numbers match `server/src/game/stages/airport.rs`.
const LEAP: u8 = 10;
const TROT: u8 = 11;
const PAW: u8 = 12;
const GALLOP: u8 = 13;
const REAR: u8 = 14;
const STOMP: u8 = 15;
const GLARE: u8 = 16;
const HOOVES: u32 = 1;
const TRAIL: u32 = 2;
const EYES: u32 = 3;
const CART: u32 = 4;
/// The statue's pedestal, in world space.
const PEDESTAL: V = V(0., -7. * SCALE);
const HIDE: u32 = 0x2456dc;
const VEIN: u32 = 0x6aa0ff;
const HAIR: [u32; 3] = [0x101219, 0x181c2c, 0x0d1220];
const SPARKS: u32 = 0x58c8ff;
const CASES: [u32; 6] = [0xc23a4a, 0x3f6fb0, 0x4c9a5a, 0xe0a030, 0x9a5cb8, 0xd86a34];

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => horse(m, puffs, p, act),
        Role::Elite(_) => gargoyle(m, p, act),
        Role::Minion(_) => stray(m, puffs, p, act),
        Role::Target(_) => lost(m, puffs, p, act.t),
        _ => return false,
    }
    true
}
fn less(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mix(a: Pt, b: Pt, t: f32) -> Pt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn dot(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Pt, b: Pt) -> Pt {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: Pt) -> Pt {
    let l = dot(a, a).sqrt().max(1e-5);
    a.map(|v| v / l)
}
/// Tapered bar with `n` sides.
fn rod(m: &mut Mesh, a: Pt, b: Pt, ra: f32, rb: f32, k: u32, n: usize) {
    let d = unit(less(b, a));
    let up = if d[1].abs() > 0.9 {
        [1., 0., 0.]
    } else {
        [0., 1., 0.]
    };
    let u = unit(cross(d, up));
    let v = cross(d, u);
    let at = |c: Pt, r: f32, i: usize| {
        let (s, t) = (TAU * i as f32 / n as f32).sin_cos();
        std::array::from_fn(|j| c[j] + (u[j] * t + v[j] * s) * r)
    };
    for i in 0..n {
        m.quad(
            [
                at(a, ra, i),
                at(a, ra, i + 1),
                at(b, rb, i + 1),
                at(b, rb, i),
            ],
            k,
            1.,
        );
        m.tri(b, at(b, rb, i), at(b, rb, i + 1), k, 1.);
    }
}
fn ball(m: &mut Mesh, c: Pt, r: Pt, k: u32) {
    oval(m, &Pose::HOME, c, r.map(|v| 2. * v), k);
}

// The horse. It is the statue of `arenas/airport.rs`, muscle for muscle, with joints.
const TORSO: usize = 0;
const NECK: usize = 1;
const HEAD: usize = 2;
const BONES: usize = 17;
/// For each bone: what it hangs on, its joint, and its angle in the statue, in degrees
/// up from straight ahead. Forward, up, side. Near legs come before far ones.
const JOINTS: [(usize, Pt, f32); BONES] = [
    (0, [-0.5, 4.3, 0.], 56.),
    (0, [1.0, 7.4, 0.], 71.),
    (1, [1.72, 9.3, -0.1], -10.6),
    // Hind legs: thigh, gaskin, cannon, hoof.
    (0, [-0.5, 4.1, -0.62], -47.7),
    (3, [0.32, 3.2, -0.74], -129.),
    (4, [-0.62, 2.05, -0.78], -75.6),
    (5, [-0.3, 0.8, -0.8], -65.8),
    (0, [-0.6, 4.1, 0.62], -66.8),
    (7, [-0.15, 3.05, 0.76], -140.4),
    (8, [-1.3, 2.1, 0.8], -85.6),
    (9, [-1.2, 0.8, 0.8], -67.),
    // Forelegs: arm, cannon, hoof.
    (0, [1.5, 6.4, -0.66], 16.2),
    (11, [3.12, 6.87, -0.74], -80.9),
    (12, [3.3, 5.75, -0.72], -121.),
    (0, [1.5, 6.3, 0.66], -16.1),
    (14, [3.02, 5.86, 0.74], -101.7),
    (15, [2.8, 4.8, 0.74], -145.5),
];
/// Bone, both ends, both radii, and how softly it melts into the rest.
type Muscle = (usize, Pt, Pt, f32, f32, f32);
const MUSCLES: &[Muscle] = &[
    // Rump, loin, barrel and chest.
    (0, [-0.62, 4.2, 0.], [-0.1, 4.9, 0.], 0.98, 0.92, 0.3),
    (0, [-0.1, 4.9, 0.], [0.75, 6.1, 0.], 0.92, 1.1, 0.4),
    (0, [0.75, 6.1, 0.], [1.2, 6.95, 0.], 1.1, 0.98, 0.4),
    (0, [0.3, 6.75, 0.], [0.72, 7.75, 0.], 0.42, 0.42, 0.5),
    (3, [-0.6, 4.3, -0.5], [-0.35, 3.75, -0.62], 0.66, 0.62, 0.18),
    (7, [-0.6, 4.3, 0.5], [-0.35, 3.75, 0.62], 0.66, 0.62, 0.18),
    // Shoulders and breast.
    (0, [0.75, 7.2, -0.6], [1.5, 6.4, -0.66], 0.42, 0.5, 0.16),
    (0, [0.75, 7.2, 0.6], [1.5, 6.4, 0.66], 0.42, 0.5, 0.16),
    (0, [1.75, 6.95, -0.34], [1.85, 6.6, -0.34], 0.5, 0.42, 0.12),
    (0, [1.75, 6.95, 0.34], [1.85, 6.6, 0.34], 0.5, 0.42, 0.12),
    // Neck.
    (1, [1.0, 7.4, 0.], [1.28, 8.3, -0.05], 0.84, 0.62, 0.35),
    (1, [1.28, 8.3, -0.05], [1.62, 9.2, -0.12], 0.62, 0.42, 0.3),
    (1, [0.72, 7.9, 0.], [1.35, 9.35, -0.1], 0.34, 0.26, 0.3),
    // Skull, cheeks, nose, muzzle and the open jaw.
    (2, [1.72, 9.3, -0.14], [2.3, 9.28, -0.24], 0.4, 0.36, 0.2),
    (2, [2.02, 9.0, -0.4], [2.12, 8.95, -0.42], 0.3, 0.26, 0.12),
    (2, [2.02, 9.0, 0.02], [2.12, 8.95, 0.0], 0.3, 0.26, 0.12),
    (2, [2.3, 9.28, -0.24], [3.22, 9.02, -0.44], 0.3, 0.21, 0.14),
    (2, [3.22, 9.02, -0.44], [3.4, 8.94, -0.48], 0.26, 0.22, 0.1),
    (2, [2.2, 8.78, -0.24], [2.98, 8.36, -0.4], 0.24, 0.15, 0.1),
    (2, [2.98, 8.36, -0.4], [3.1, 8.38, -0.42], 0.18, 0.15, 0.08),
    // Brows and ears.
    (2, [2.2, 9.56, -0.44], [2.5, 9.48, -0.46], 0.1, 0.08, 0.1),
    (2, [2.2, 9.56, 0.0], [2.5, 9.48, -0.06], 0.1, 0.08, 0.1),
    (2, [1.62, 9.6, -0.32], [1.4, 10.05, -0.42], 0.15, 0.05, 0.08),
    (2, [1.62, 9.6, 0.04], [1.4, 10.05, 0.12], 0.15, 0.05, 0.08),
    // Near hind leg.
    (3, [-0.4, 4.0, -0.62], [0.32, 3.2, -0.74], 0.72, 0.5, 0.2),
    (4, [0.32, 3.2, -0.74], [-0.62, 2.1, -0.78], 0.46, 0.24, 0.16),
    (4, [-0.85, 2.3, -0.78], [-0.6, 1.95, -0.78], 0.13, 0.23, 0.1),
    (5, [-0.62, 2.0, -0.78], [-0.3, 0.78, -0.8], 0.19, 0.17, 0.08),
    (6, [-0.3, 0.8, -0.8], [-0.12, 0.42, -0.8], 0.21, 0.19, 0.08),
    // Far hind leg.
    (7, [-0.6, 4.0, 0.62], [-0.15, 3.05, 0.76], 0.72, 0.5, 0.2),
    (8, [-0.15, 3.05, 0.76], [-1.3, 2.15, 0.8], 0.46, 0.24, 0.16),
    (8, [-1.52, 2.32, 0.8], [-1.28, 2.0, 0.8], 0.13, 0.23, 0.1),
    (9, [-1.3, 2.05, 0.8], [-1.2, 0.78, 0.8], 0.19, 0.17, 0.08),
    (10, [-1.2, 0.8, 0.8], [-1.0, 0.42, 0.8], 0.21, 0.19, 0.08),
    // Near foreleg.
    (11, [1.5, 6.4, -0.66], [2.2, 6.45, -0.72], 0.48, 0.36, 0.2),
    (
        11,
        [2.2, 6.45, -0.72],
        [3.05, 6.95, -0.74],
        0.34,
        0.21,
        0.12,
    ),
    (
        11,
        [3.05, 6.95, -0.74],
        [3.16, 6.88, -0.74],
        0.24,
        0.23,
        0.08,
    ),
    (
        12,
        [3.14, 6.85, -0.74],
        [3.3, 5.75, -0.72],
        0.18,
        0.15,
        0.08,
    ),
    (13, [3.3, 5.75, -0.72], [3.1, 5.4, -0.72], 0.2, 0.17, 0.08),
    // Far foreleg.
    (14, [1.5, 6.3, 0.66], [2.1, 6.0, 0.72], 0.48, 0.36, 0.2),
    (14, [2.1, 6.0, 0.72], [2.95, 5.95, 0.74], 0.34, 0.21, 0.12),
    (14, [2.95, 5.95, 0.74], [3.05, 5.85, 0.74], 0.24, 0.23, 0.08),
    (15, [3.02, 5.85, 0.74], [2.8, 4.8, 0.74], 0.18, 0.15, 0.08),
    (16, [2.8, 4.8, 0.74], [2.5, 4.55, 0.74], 0.2, 0.17, 0.08),
    // Root of the tail.
    (0, [-1.3, 4.65, 0.], [-1.75, 4.85, 0.], 0.2, 0.16, 0.15),
];
/// Hooves: bone, coronet and toe.
const HOOF: [(usize, Pt, Pt); 4] = [
    (6, [-0.12, 0.45, -0.8], [0.06, 0.0, -0.8]),
    (10, [-1.02, 0.45, 0.8], [-0.86, 0.0, 0.8]),
    (13, [3.1, 5.42, -0.72], [2.88, 5.05, -0.72]),
    (16, [2.52, 4.56, 0.74], [2.16, 4.36, 0.74]),
];
/// Side views of the veins.
const VEINS: &[&[(f32, f32)]] = &[
    &[(-0.1, 4.3), (0.35, 5.), (0.55, 5.6), (1.05, 6.1), (1.3, 6.)],
    &[(0.35, 5.), (0.75, 5.1), (0.95, 5.5)],
    &[(0.55, 5.6), (0.25, 6.), (0.35, 6.5)],
    &[(1.25, 7.3), (1.4, 7.9), (1.35, 8.4), (1.65, 8.9)],
    &[(1.4, 7.9), (1.68, 8.2), (1.75, 8.7)],
    &[(0.9, 7.1), (1.2, 6.8), (1.15, 6.4), (1.6, 6.2)],
    &[(-0.7, 4.5), (-0.45, 4.), (-0.1, 3.75), (0.1, 3.3)],
    &[(2.05, 9.15), (2.35, 9.1), (2.7, 9.16), (3.05, 9.)],
];
fn reach(p: Pt, &(_, a, b, ra, rb, _): &Muscle) -> f32 {
    let (ab, ap) = (less(b, a), less(p, a));
    let t = (dot(ap, ab) / dot(ab, ab)).clamp(0., 1.);
    let q = less(ap, ab.map(|v| v * t));
    dot(q, q).sqrt() - (ra + (rb - ra) * t)
}
/// Distance to the hide, negative inside.
fn hide(p: Pt) -> f32 {
    let mut d = 9f32;
    for x in MUSCLES {
        let (e, k) = (reach(p, x), x.5);
        let h = (k - (d - e).abs()).max(0.) / k;
        d = d.min(e) - h * h * k * 0.25;
    }
    d
}
fn outward(p: Pt) -> Pt {
    unit(std::array::from_fn(|i| {
        let (mut a, mut b) = (p, p);
        a[i] += 0.02;
        b[i] -= 0.02;
        hide(a) - hide(b)
    }))
}
/// A point on the horse: where it is on the statue, the bone that carries it, a second
/// bone that pulls at it, and how much the first one counts.
#[derive(Clone, Copy)]
struct Spot(Pt, usize, usize, f32);
impl Spot {
    fn new(p: Pt) -> Self {
        let mut near = [9f32; BONES];
        for x in MUSCLES {
            near[x.0] = near[x.0].min(reach(p, x));
        }
        let best = |ok: &dyn Fn(usize) -> bool| {
            (0..BONES)
                .filter(|&b| ok(b))
                .min_by(|&a, &b| near[a].total_cmp(&near[b]))
                .unwrap_or(TORSO)
        };
        let a = best(&|_| true);
        // Only bones that share a joint blend, or crossing legs would stick together.
        let b = best(&|b| b != a && (JOINTS[a].0 == b || JOINTS[b].0 == a));
        Self(p, a, b, 0.5 + ((near[b] - near[a]) / 0.9).clamp(0., 0.5))
    }
    fn at(&self, pose: &Bones) -> Pt {
        let (a, b) = (pose.at(self.1, self.0), pose.at(self.2, self.0));
        mix(b, a, self.3)
    }
}
/// Carving the horse takes longer than a frame lasts, so it is done slice by slice
/// before anyone gets here.
#[derive(Default)]
struct Skin {
    done: usize,
    field: Vec<f32>,
    /// The point in each cell, if the hide passes through it.
    cells: Vec<usize>,
    points: Vec<Spot>,
    /// Corners in `points`, and how light each patch is.
    quads: Vec<([usize; 4], f32)>,
    veins: Vec<[Spot; 2]>,
}
thread_local! {
    static SKIN: std::cell::RefCell<Skin> = std::cell::RefCell::default();
}
/// One slice of the horse. False when it is finished.
pub(in crate::render) fn rehearse() -> bool {
    SKIN.with_borrow_mut(Skin::step)
}
const STEP: f32 = 0.18;
const N: [usize; 3] = [40, 58, 20];
fn corner(i: usize, j: usize, k: usize) -> Pt {
    [
        -2.3 + i as f32 * STEP,
        0.1 + j as f32 * STEP,
        -1.68 + k as f32 * STEP,
    ]
}
fn id(i: usize, j: usize, k: usize) -> usize {
    (i * N[1] + j) * N[2] + k
}
impl Skin {
    fn step(&mut self) -> bool {
        const SETTLE: usize = N[0];
        const JOIN: usize = SETTLE + N[0] - 1;
        const VEIN: usize = JOIN + N[0] - 2;
        const END: usize = VEIN + 2 * VEINS.len();
        match self.done {
            i @ ..SETTLE => {
                for j in 0..N[1] {
                    for k in 0..N[2] {
                        self.field.push(hide(corner(i, j, k)));
                    }
                }
            }
            n @ SETTLE..JOIN => self.settle(n - SETTLE),
            n @ JOIN..VEIN => self.join(n - JOIN + 1),
            n @ VEIN..END => {
                let side = [-1., 1.][(n - VEIN) % 2];
                self.bleed(VEINS[(n - VEIN) / 2], side);
            }
            _ => {
                (self.field, self.cells) = Default::default();
                return false;
            }
        }
        self.done += 1;
        true
    }
    /// One point in every cell that the hide passes through.
    fn settle(&mut self, i: usize) {
        self.cells.resize(self.field.len(), usize::MAX);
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
                    let (d, n) = (hide(p), outward(p));
                    p = std::array::from_fn(|a| p[a] - n[a] * d);
                }
                self.cells[id(i, j, k)] = self.points.len();
                self.points.push(Spot::new(p));
            }
        }
    }
    /// One quad for every grid edge that crosses the hide.
    fn join(&mut self, i: usize) {
        let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        for j in 1..N[1] - 1 {
            for k in 1..N[2] - 1 {
                for a in 0..3 {
                    let [d, u, v] = [axes[a], axes[(a + 1) % 3], axes[(a + 2) % 3]];
                    let next = self.field[id(i + d[0], j + d[1], k + d[2])];
                    if (self.field[id(i, j, k)] < 0.) == (next < 0.) {
                        continue;
                    }
                    let cell = |s: usize, t: usize| {
                        self.cells[id(
                            i - s * u[0] - t * v[0],
                            j - s * u[1] - t * v[1],
                            k - s * u[2] - t * v[2],
                        )]
                    };
                    let q = [cell(0, 0), cell(1, 0), cell(1, 1), cell(0, 1)];
                    if q.contains(&usize::MAX) {
                        continue;
                    }
                    // Dark airbrushing where muscles meet, brighter on their crowns.
                    let mid = mix(self.points[q[0]].0, self.points[q[2]].0, 0.5);
                    let n = outward(mid);
                    let open = hide(std::array::from_fn(|i| mid[i] + n[i] * 0.34)) / 0.34;
                    self.quads.push((q, 0.2 + 0.88 * open.clamp(0., 1.)));
                }
            }
        }
    }
    fn bleed(&mut self, line: &[(f32, f32)], side: f32) {
        let mut last: Option<Pt> = None;
        for w in line.windows(2) {
            for i in 0..4 {
                let t = i as f32 / 4.;
                let x = w[0].0 + (w[1].0 - w[0].0) * t + 0.05 * (t * 6.3).sin();
                let p = touch(x, w[0].1 + (w[1].1 - w[0].1) * t, side);
                if let (Some(a), Some(b)) = (last, p) {
                    if dot(less(a, b), less(a, b)) < 0.3 {
                        self.veins.push([Spot::new(a), Spot::new(b)]);
                    }
                }
                last = p;
            }
        }
    }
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
/// Angles of all bones, in degrees like in `JOINTS`.
type Angles = [f32; BONES];
fn blend(a: Angles, b: Angles, t: f32) -> Angles {
    let t = t.clamp(0., 1.);
    let t = t * t * (3. - 2. * t);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// The horse in one pose: a turn and a place for each bone.
struct Bones([([Pt; 3], Pt); BONES]);
impl Bones {
    /// `yaw` turns the head and half the neck to the side.
    fn new(angles: &Angles, yaw: f32) -> Self {
        let mut out = Self([([[0.; 3]; 3], [0.; 3]); BONES]);
        for (i, &(up, joint, was)) in JOINTS.iter().enumerate() {
            let (s, c) = (angles[i] - was).to_radians().sin_cos();
            let (sy, cy) = match i {
                HEAD => yaw.sin_cos(),
                NECK => (yaw * 0.5).sin_cos(),
                _ => (0., 1.),
            };
            let turn = [[c * cy, -s * cy, -sy], [s, c, 0.], [c * sy, -s * sy, cy]];
            let at = if i == 0 { joint } else { out.at(up, joint) };
            out.0[i] = (turn, at);
        }
        out
    }
    fn at(&self, bone: usize, p: Pt) -> Pt {
        let (turn, o) = self.0[bone];
        let d = less(p, JOINTS[bone].1);
        std::array::from_fn(|i| o[i] + dot(turn[i], d))
    }
}
const STAND: Angles = [
    -3., 52., -38., -44., -134., -84., -62., -52., -128., -88., -64., -90., -90., -62., -86., -91.,
    -64.,
];
/// The statue: up on the hind legs, striking at the sky.
fn reared(t: f32) -> Angles {
    let mut a: Angles = std::array::from_fn(|i| JOINTS[i].2);
    a[TORSO] = 60.;
    let s = (t * 9.).sin();
    for (n, k) in [(11, s), (14, -s)] {
        a[n] += 22. * k;
        a[n + 1] += 34. * k;
        a[n + 2] += 34. * k;
    }
    a[HEAD] += 9. * (t * 7.).sin();
    a
}
/// Legs in motion. `stride` is how far they swing and `beats` when each one does:
/// near hind, far hind, near fore, far fore.
fn running(phase: f32, stride: f32, beats: [f32; 4]) -> Angles {
    let mut a = STAND;
    for (n, beat) in [(3, beats[0]), (7, beats[1])] {
        let (s, c) = (phase + beat).sin_cos();
        let lift = c.max(0.) * stride;
        a[n] = -64. + 40. * s * stride;
        a[n + 1] = -122. + 26. * s * stride - 34. * lift;
        a[n + 2] = -86. + 30. * s * stride - 62. * lift;
        a[n + 3] = -66. + 24. * s * stride - 70. * lift;
    }
    for (n, beat) in [(11, beats[2]), (14, beats[3])] {
        let (s, c) = (phase + beat).sin_cos();
        let lift = c.max(0.) * stride;
        a[n] = -86. + 52. * s * stride + 18. * lift;
        a[n + 1] = -88. + 44. * s * stride - 84. * lift;
        a[n + 2] = -70. + 30. * s * stride - 104. * lift;
    }
    a
}
/// Where the horse stands: world place of a point in the statue's space.
struct Mount {
    q: V,
    h: f32,
    f: V,
    /// How far it has rolled onto its side.
    roll: f32,
    lift: f32,
    back: f32,
}
/// Units of the world in one of the statue's. The statue itself uses 1.33.
const SIZE: f32 = 0.84;
impl Mount {
    fn at(&self, p: Pt) -> Pt {
        let (s, c) = self.roll.sin_cos();
        let (y, z) = (p[1] + self.lift, p[2]);
        let (y, z) = (y * c - z * s + self.roll * 0.65, z * c + y * s);
        let side = V(-self.f.1, self.f.0);
        pt(
            self.q + self.f * ((p[0] - self.back) * SIZE) + side * (z * SIZE),
            self.h + y * SIZE,
        )
    }
}
fn horse(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let (t, now) = (act.t, p.load as f32);
    let dead = p.dead > 0;
    // Before his script starts he is still inside the whirlwind on the pedestal.
    if p.slot < LEAP && !dead {
        return;
    }
    let angry = p.hp < p.full() / 2 && !dead;
    let white = act.hurt > 0.3;
    let trot = running(t * 8.5, 0.55, [0., PI, PI + 0.3, 0.3]);
    let mut yaw = 0.12 * (t * 1.7).sin();
    let mut bounce = 0.;
    let mut angles = match p.slot {
        LEAP => {
            // Out of the statue's own pose, stretched, and down on the forelegs.
            let mut fly = reared(t);
            (fly[TORSO], fly[NECK]) = (12., 50.);
            for n in [3, 7] {
                (fly[n], fly[n + 1], fly[n + 2], fly[n + 3]) = (-100., -150., -150., -160.);
            }
            blend(blend(reared(t), fly, now / 14.), STAND, (now - 24.) / 12.)
        }
        GALLOP => {
            let phase = t * 17.;
            bounce = 0.5 * phase.sin().max(0.);
            let mut a = running(phase, 1.15, [0., 0.5, 2.5, 3.1]);
            a[TORSO] = -2. + 7. * (phase + 0.6).sin();
            a[NECK] = 32. - 7. * (phase + 0.6).sin();
            a[HEAD] = -26.;
            blend(STAND, a, now / 5.)
        }
        PAW => {
            // Head down, and one hoof scrapes the ground.
            let mut a = STAND;
            let s = (t * 11.).sin();
            (a[TORSO], a[NECK], a[HEAD]) = (-9., 14., -58.);
            (a[11], a[12], a[13]) = (-62. + 26. * s, -104. + 40. * s, -120. + 40. * s);
            blend(trot, a, now / 9.)
        }
        REAR => blend(STAND, reared(t), now / 13.),
        STOMP => {
            let mut low = STAND;
            (low[TORSO], low[NECK], low[HEAD]) = (-14., 26., -50.);
            low[11] = -70.;
            low[14] = -66.;
            let down = blend(reared(t), low, now / 4.);
            blend(down, STAND, (now - 8.) / 8.)
        }
        GLARE => {
            let mut a = STAND;
            (a[NECK], a[HEAD]) = (44., -46.);
            (a[11], a[14]) = (-76., -100.);
            yaw = 0.;
            blend(trot, a, now / 10.)
        }
        TROT if p.moving => {
            bounce = 0.1 * (t * 17.).sin().abs();
            blend(STAND, trot, now / 6.)
        }
        _ => {
            let mut a = STAND;
            a[NECK] += 3. * (t * 2.).sin();
            a
        }
    };
    let mut roll = 0.;
    if dead {
        // Up once more, then over onto his side.
        let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
        angles = blend(blend(STAND, reared(t), age / 0.4), STAND, (age - 0.6) / 0.6);
        roll = ((age - 0.5) / 0.6).clamp(0., 1.).powi(2) * 1.45;
    }
    let pose = Bones::new(&angles, yaw);
    let low = HOOF.iter().map(|&(b, _, toe)| pose.at(b, toe)[1]);
    let place = Mount {
        q: p.p,
        h: p.height,
        f: p.dir,
        roll,
        lift: bounce - low.fold(9., f32::min),
        // On all fours the middle of his back is over the spot. Rearing, his hooves are.
        back: 1. - 0.9 * ((angles[TORSO] - 10.) / 45.).clamp(0., 1.),
    };
    let paint = |k: u32| if white { 0xffffff } else { k };
    let coat = paint(HIDE);
    SKIN.with_borrow_mut(|skin| {
        while skin.step() {}
        let points: Vec<Pt> = skin.points.iter().map(|s| place.at(s.at(&pose))).collect();
        for &(q, light) in &skin.quads {
            m.quad(q.map(|i| points[i]), coat, light);
        }
        let was = m.2;
        if angry {
            m.2 = Finish::Glow;
        }
        // The storm runs through his veins.
        let beat = (t * 6.).sin() > -0.3;
        let vein = paint(if angry && beat { SPARKS } else { VEIN });
        let thick = if angry { 0.055 } else { 0.042 };
        for [a, b] in &skin.veins {
            let (a, b) = (place.at(a.at(&pose)), place.at(b.at(&pose)));
            rod(m, a, b, thick, thick, vein, 4);
        }
        m.2 = was;
    });
    for (n, &(b, top, toe)) in HOOF.iter().enumerate() {
        let (a, z) = (place.at(pose.at(b, top)), place.at(pose.at(b, toe)));
        rod(m, a, z, 0.24 * SIZE, 0.36 * SIZE, paint(0x14161e), 10);
        if p.slot == GALLOP && !dead {
            // Sparks from every hoof that is close to the ground.
            let near = 1. - (z[1] - p.height).clamp(0., 1.);
            m.glow(|m| ball(m, z, [0.1 + 0.3 * near; 3], SPARKS));
        }
        if p.slot == PAW && n == 2 {
            particle(puffs, V(z[0], z[2]), z[1] + 0.1, 0.5, 0.7, SPARK);
        }
    }
    let on = |bone: usize, q: Pt| place.at(pose.at(bone, q));
    // Mane: locks off the crest that stream behind him.
    let wind = match p.slot {
        GALLOP | LEAP => 1.,
        TROT | REAR => 0.5,
        _ => 0.15,
    };
    let behind = |q: Pt, back: f32, down: f32, side: f32| {
        let v = p.dir * -back + V(-p.dir.1, p.dir.0) * side;
        [q[0] + v.0, q[1] - down, q[2] + v.1]
    };
    for i in 0..22 {
        let f = i as f32;
        let (u, s) = (f / 21., if i % 2 == 0 { -1. } else { 1. });
        let wave = (t * (5. + 6. * wind) + f * 1.3).sin();
        let root = mix([0.45, 8.0, 0.], [1.38, 9.68, -0.12], u);
        let bone = if u > 0.85 { HEAD } else { NECK };
        let l = SIZE * (0.42 + 0.1 * (f * 2.4).sin());
        let mut a = on(bone, root);
        for (n, r) in [0.2, 0.17, 0.12, 0.06].into_iter().enumerate() {
            let k = n as f32;
            let fall = 0.62 * k * (1. - 0.75 * wind) - 0.35 * f32::from(n == 0);
            let b = behind(
                a,
                l * (0.8 + 0.5 * wind),
                l * (fall + 0.22 * wave * k * wind),
                l * s * (0.42 + 0.12 * wave * k),
            );
            rod(m, a, b, r * SIZE, (r - 0.05) * SIZE, paint(HAIR[i % 3]), 4);
            a = b;
        }
        if angry && i % 4 == (t * 12.) as usize % 4 {
            m.glow(|m| ball(m, a, [0.1; 3], SPARKS));
        }
    }
    // Forelock and tail.
    for i in 0..4 {
        let z = -0.24 + i as f32 * 0.09;
        let (a, b) = (on(HEAD, [1.6, 9.7, z]), on(HEAD, [2.05, 9.9, z * 1.4]));
        rod(m, a, b, 0.1, 0.08, paint(HAIR[0]), 4);
        let c = on(HEAD, [2.45, 9.66 - 0.05 * i as f32, z * 1.7]);
        rod(m, b, c, 0.08, 0.03, paint(HAIR[0]), 4);
    }
    for i in 0..12 {
        let f = i as f32;
        let w = V(0.3, 0.).rot(f * 2.4);
        let mut a = on(TORSO, [-1.6 + w.0 * 0.4, 4.82, w.1 * 0.5]);
        for (n, r) in [0.2, 0.2, 0.17, 0.13, 0.07].into_iter().enumerate() {
            let k = n as f32;
            let wave = (t * (4. + 7. * wind) - k * 0.9 + f * 0.2).sin();
            let b = behind(
                a,
                SIZE * (0.75 - 0.12 * k * (1. - wind)),
                SIZE * (-0.3 + 0.36 * k * (1.1 - 0.85 * wind)),
                SIZE * (w.1 * 0.7 + 0.24 * wave * k * 0.6),
            );
            rod(m, a, b, r * SIZE, (r - 0.05) * SIZE, paint(HAIR[i % 3]), 4);
            a = b;
        }
    }
    // Hammered bridle rings and cheek straps follow the skull through the rear.
    for side in [-1., 1.] {
        let rim = [3.04, 8.875, -0.399 + side * 0.374];
        let bit = on(HEAD, rim);
        let brow = on(HEAD, [2.06, 9.711, -0.231 + side * 0.374]);
        rod(m, bit, brow, 0.064, 0.077, paint(0x39202a), 5);
        for i in 0..7 {
            let link = |j: usize| {
                let (y, x) = (j as f32 * TAU / 7.).sin_cos();
                on(HEAD, [rim[0] + x * 0.144, rim[1] + y * 0.144, rim[2]])
            };
            rod(m, link(i), link(i + 1), 0.036, 0.036, paint(0xb47840), 3);
        }
    }
    // Mouth, teeth and nostrils.
    let red = paint(0x7c1826);
    rod(
        m,
        on(HEAD, [2.4, 8.86, -0.3]),
        on(HEAD, [3.16, 8.68, -0.44]),
        0.11,
        0.11,
        red,
        6,
    );
    for i in 0..4 {
        let z = -0.56 + i as f32 * 0.07;
        for (a, b) in [
            ([3.38, 8.82, z], [3.36, 8.64, z]),
            ([3.08, 8.44, z + 0.06], [3.14, 8.62, z + 0.06]),
        ] {
            rod(m, on(HEAD, a), on(HEAD, b), 0.045, 0.04, paint(0xf4ead0), 4);
        }
    }
    let nose = on(HEAD, [3.6, 9.0, -0.48]);
    if matches!(p.slot, PAW | GLARE) {
        for i in 0..4 {
            let u = (t * 2.2 + i as f32 / 4.).fract();
            let at = V(nose[0], nose[2]) + p.dir * (u * 1.4);
            puff(puffs, at, nose[1] - u * 0.5, 0.2 + 0.5 * u, 0.6 * (1. - u));
        }
    }
    // The red eyes. They swell before they fire.
    if dead {
        return;
    }
    let hot = p.slot == GLARE;
    let size = if hot {
        0.24 + 0.14 * (now / 30.).min(1.) + 0.04 * (t * 40.).sin()
    } else {
        0.22
    };
    for (e, s) in [([2.42, 9.42, -0.58], -1.), ([2.42, 9.42, 0.09], 1.)] {
        let c = on(HEAD, e);
        ball(m, on(HEAD, [e[0] - 0.06, e[1], e[2]]), [0.26; 3], 0x0a0c14);
        m.glow(|m| {
            ball(
                m,
                on(HEAD, [e[0] + 0.05, e[1], e[2] + 0.08 * s]),
                [size; 3],
                0xff1a08,
            );
            if p.slot == GALLOP {
                // Two red streaks hang in the air behind them.
                rod(m, c, behind(c, 3.2, -0.1, 0.), 0.09, 0.01, 0xff1a08, 4);
            }
        });
    }
}

// The rest of the cast.
/// A stone gargoyle that has had enough of its ledge.
fn gargoyle(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let (stone, dark, pale) = (paint(0x605460), paint(0x302630), paint(0x927963));
    let bone = paint(0xe8e0c8);
    let mut root = Pose::stand(p.p, p.height + 0.1 * (t * 3.).sin(), p.dir).grow(1.25);
    if p.dead > 0 {
        let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
        root.o[1] = (root.o[1] - age * age * 6.).max(0.25);
        root = root.of(Pose::HOME.pitch((age * 3.).min(1.4)));
    } else {
        // It leans into the glide.
        root = root.of(Pose::HOME.pitch(if p.moving { 0.5 } else { 0.15 }));
    }
    let at = |q: Pt| root.point(q);
    let limb = |m: &mut Mesh, a: Pt, b: Pt, ra: f32, rb: f32, k: u32| {
        rod(m, at(a), at(b), ra * 1.25, rb * 1.25, k, 7);
    };
    for side in [-1., 1.] {
        let jaw = root.of(Pose::at(0.573, side * 0.207, 1.497).roll(side * 0.4));
        oval(m, &jaw, [0.; 3], [0.284, 0.153, 0.201], dark);
        for i in 0..3 {
            let tooth =
                root.of(Pose::at(0.854, side * (0.049 + 0.059 * i as f32), 1.347).pitch(-0.19));
            tailor(
                m,
                &tooth,
                [0.; 3],
                [0.063, 0.048, 0.079 + 0.028 * i as f32],
                bone,
            );
            let plate =
                root.of(Pose::at(0.387, side * 0.199, 0.8 + 0.143 * i as f32).roll(side * 0.47));
            oval(
                m,
                &plate,
                [0.; 3],
                [0.208, 0.466, 0.175],
                if i % 2 == 0 { stone } else { pale },
            );
        }
        for i in 0..4 {
            let f = i as f32;
            limb(
                m,
                [-0.372, side * 0.16, 0.81 + f * 0.196],
                [-0.61 - f * 0.046, side * 0.215, 1.02 + f * 0.213],
                0.087,
                0.006,
                pale,
            );
        }
    }
    // Hunched chest, belly and heavy brow.
    ball(m, at([0., 0., 1.15]), [0.62, 0.6, 0.62], stone);
    ball(m, at([0.02, 0., 0.68]), [0.42, 0.45, 0.42], stone);
    ball(m, at([0.4, 0., 1.6]), [0.4, 0.36, 0.4], pale);
    slab(m, &root, [0.66, 0., 1.72], [0.16, 0.56, 0.12], dark);
    slab(m, &root, [0.68, 0., 1.48], [0.34, 0.42, 0.2], stone);
    slab(m, &root, [0.74, 0., 1.34], [0.3, 0.38, 0.08], 0x2a1418);
    for s in [-1., 1.] {
        slab(m, &root, [0.86, s * 0.13, 1.4], [0.06, 0.07, 0.18], bone);
        limb(
            m,
            [0.3, 0.2 * s, 1.8],
            [0.1, 0.34 * s, 2.2],
            0.1,
            0.06,
            dark,
        );
        limb(
            m,
            [0.1, 0.34 * s, 2.2],
            [0.24, 0.36 * s, 2.42],
            0.06,
            0.01,
            dark,
        );
        limb(
            m,
            [0.3, 0.28 * s, 1.65],
            [0.12, 0.66 * s, 1.8],
            0.12,
            0.01,
            stone,
        );
        // Claws out in front, legs tucked behind.
        let grab = 0.16 * (t * 6. + s).sin();
        limb(
            m,
            [0.1, 0.46 * s, 1.3],
            [0.45, 0.72 * s, 0.9 + grab],
            0.17,
            0.12,
            stone,
        );
        let hand = [0.95, 0.5 * s, 1.0 + grab];
        limb(m, [0.45, 0.72 * s, 0.9 + grab], hand, 0.13, 0.14, stone);
        limb(
            m,
            [-0.1, 0.24 * s, 0.6],
            [-0.1, 0.34 * s, 0.2],
            0.22,
            0.14,
            stone,
        );
        limb(
            m,
            [-0.1, 0.34 * s, 0.2],
            [-0.6, 0.3 * s, 0.1],
            0.13,
            0.09,
            stone,
        );
        for c in [-1., 0., 1.] {
            let tip = [hand[0] + 0.26, hand[1] + 0.1 * c, hand[2] - 0.1];
            limb(m, hand, tip, 0.05, 0.01, bone);
            limb(
                m,
                [-0.6, 0.3 * s, 0.1],
                [-0.78, (0.3 + 0.1 * c) * s, -0.06],
                0.05,
                0.01,
                bone,
            );
        }
        // Bat wings: three fingers with skin between them.
        let flap = (t * 7.).sin() * 0.42;
        let wrist = [-0.35, 1.25 * s, 2.0 + flap * 0.7];
        let root_ = [-0.3, 0.25 * s, 1.35];
        let tips = [
            [-0.35, 2.35 * s, 1.75 + flap * 1.5],
            [-0.9, 1.95 * s, 1.1 + flap],
            [-1.1, 1.2 * s, 0.75 + flap * 0.5],
            [-0.75, 0.3 * s, 0.7],
        ];
        limb(m, root_, wrist, 0.12, 0.09, dark);
        for (n, tip) in tips.into_iter().enumerate() {
            if n < 3 {
                limb(m, wrist, tip, 0.07, 0.02, dark);
            }
            let next = if n == 0 { wrist } else { tips[n - 1] };
            let dip = mix(mix(next, tip, 0.5), wrist, 0.18);
            let shade = 0.72 + 0.12 * n as f32;
            if n > 0 {
                m.tri(at(wrist), at(next), at(dip), stone, shade);
                m.tri(at(wrist), at(dip), at(tip), stone, shade);
            }
        }
        m.tri(at(wrist), at(root_), at(tips[3]), stone, 0.9);
        m.glow(|m| ball(m, at([0.8, 0.17 * s, 1.62]), [0.15; 3], 0xff8a1a));
    }
    limb(
        m,
        [-0.3, 0., 0.6],
        [-0.9, 0.2 * (t * 4.).sin(), 0.35],
        0.12,
        0.06,
        stone,
    );
    limb(
        m,
        [-0.9, 0.2 * (t * 4.).sin(), 0.35],
        [-1.4, 0.4 * (t * 4. - 0.8).sin(), 0.6],
        0.07,
        0.02,
        dark,
    );
}
/// One cart of the automatic system: a yellow tub on a rail truck with a bag aboard.
/// `p` is on the ground, x forward, y left, z up.
fn cart(m: &mut Mesh, p: &Pose, n: usize, t: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let steel = paint(0x4a5058);
    let tub = paint(0xf2b81c);
    slab(m, p, [0., 0., 0.38], [1.7, 1., 0.18], steel);
    slab(m, p, [0.92, 0., 0.4], [0.16, 1.1, 0.26], paint(0x20222a));
    for x in [-0.55, 0.55] {
        for y in [-0.5, 0.5] {
            slab(m, p, [x, y, 0.22], [0.42, 0.14, 0.42], paint(0x16181e));
            slab(
                m,
                p,
                [x, y * 1.16, 0.22],
                [0.16, 0.04, 0.16],
                paint(0xc8ccd0),
            );
        }
    }
    // A tub that tips up at both ends.
    slab(m, p, [0., 0., 0.55], [1.5, 0.96, 0.18], tub);
    for s in [-1., 1.] {
        slab(m, p, [0.78 * s, 0., 0.78], [0.14, 0.96, 0.56], tub);
        slab(m, p, [0., 0.5 * s, 0.7], [1.5, 0.08, 0.36], tub);
        slab(
            m,
            p,
            [0.4 * s, 0.545, 0.7],
            [0.3, 0.02, 0.36],
            paint(0x20222a),
        );
        slab(
            m,
            p,
            [0.4 * s, -0.545, 0.7],
            [0.3, 0.02, 0.36],
            paint(0x20222a),
        );
    }
    let hop = 0.05 * (t * 21. + n as f32).sin().abs();
    let k = paint(CASES[n % 6]);
    slab(m, p, [0.02, 0., 0.98 + hop], [1.1, 0.5, 0.72], k);
    slab(
        m,
        p,
        [0.02, 0., 1.4 + hop],
        [0.34, 0.1, 0.12],
        paint(0x20222a),
    );
    for x in [-0.3, 0.34] {
        slab(
            m,
            p,
            [x, 0., 0.98 + hop],
            [0.09, 0.53, 0.75],
            paint(0x2c2a30),
        );
    }
}
/// A single cart that has picked a passenger. Angry headlights and a warning lamp.
fn stray(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32;
    let mut pose = Pose::stand(p.p, p.height, p.dir);
    if p.dead > 0 {
        let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
        let u = (age * 2.5).min(1.);
        pose.o[1] += 0.5 * u + 1.6 * u * (1. - u);
        pose = pose.roll(u * 2.6);
    } else {
        let shake = if p.moving { 0.05 * (t * 23.).sin() } else { 0. };
        pose = pose.roll(shake).yaw(shake);
    }
    cart(m, &pose, p.id as usize, t, act.hurt > 0.3);
    let c = |k| if act.hurt > 0.3 { 0xffffff } else { k };
    let trim = [0x672438, 0x805126, 0x49353f][p.id as usize % 3];
    for side in [-1., 1.] {
        let hub = pose.of(Pose::at(0.49, side * 0.536, 0.268).roll(-side * 1.57));
        cast(
            m,
            &hub,
            Model::BILLET,
            [0.; 3],
            [0.238, 0.238, 0.121],
            c(0xb47a36),
        );
        for i in 0..4 {
            let vent =
                pose.of(Pose::at(0.915, side * (0.06 + i as f32 * 0.095), 0.548).roll(side * 0.22));
            slab(m, &vent, [0.; 3], [0.08, 0.055, 0.139], c(trim));
        }
        let guard = pose.of(Pose::at(0.896, side * 0.284, 0.786).pitch(1.57));
        cast(
            m,
            &guard,
            Model::BILLET,
            [0.; 3],
            [0.461, 0.427, 0.161],
            c(0x32252b),
        );
    }
    if p.dead > 0 {
        return;
    }
    for s in [-1., 1.] {
        // Slanted brows over the lights make a face.
        let brow = pose.of(Pose::at(0.9, 0.27 * s, 1.0).roll(0.5 * s));
        slab(m, &brow, [0., 0., 0.], [0.1, 0.36, 0.1], 0x20222a);
        m.glow(|m| {
            slab(
                m,
                &pose,
                [0.96, 0.27 * s, 0.78],
                [0.2, 0.32, 0.26],
                0xff4a1a,
            )
        });
    }
    let on = (t * 3.).fract() < 0.5;
    let lamp = pose.point([-0.78, 0.36, 1.2]);
    m.glow(|m| ball(m, lamp, [0.12; 3], if on { 0xffa020 } else { 0x5c3410 }));
    if p.moving {
        let back = p.p - p.dir * 0.9;
        particle(
            puffs,
            back,
            p.height + 0.15,
            0.35,
            0.6 * (t * 17.).sin().abs(),
            SPARK,
        );
    }
}
/// A suitcase somebody will be glad to see again.
fn lost(m: &mut Mesh, puffs: &mut Mesh, p: &Player, t: f32) {
    let n = p.id as usize;
    let f = V(1., 0.).rot(1.9 + 0.25 * (t * 1.4 + p.id as f32).sin());
    let pose = Pose::stand(p.p, 0.12 + 0.08 * (t * 3.).sin(), f).grow(1.25);
    let k = CASES[n % 6];
    slab(m, &pose, [0., 0., 0.6], [0.5, 1.2, 0.96], k);
    for y in [-0.36, 0.36] {
        slab(m, &pose, [0., y, 0.6], [0.54, 0.12, 1.], 0x4c3426);
        for x in [-0.28, 0.28] {
            slab(m, &pose, [x, y, 0.82], [0.03, 0.17, 0.14], 0xf0c860);
        }
    }
    for y in [-0.18, 0.18] {
        slab(m, &pose, [0., y, 1.16], [0.08, 0.07, 0.2], 0x2c2a30);
    }
    slab(m, &pose, [0., 0., 1.27], [0.1, 0.42, 0.08], 0x2c2a30);
    // Stickers from its travels, and a big question mark on both sides.
    for x in [-0.262, 0.262] {
        slab(m, &pose, [x, 0., 0.62], [0.02, 0.5, 0.66], 0xf4ecd8);
        for (y, z, w, h) in [
            (0., 0.86, 0.26, 0.08),
            (0.11, 0.76, 0.08, 0.16),
            (0.04, 0.66, 0.16, 0.08),
            (-0.02, 0.56, 0.08, 0.14),
            (-0.02, 0.4, 0.09, 0.09),
        ] {
            // The same way round from both sides.
            let y = -y * x.signum();
            slab(m, &pose, [x * 1.06, y, z], [0.02, w, h], 0xd8283a);
        }
    }
    // A beacon that shows over the grass and the cars.
    m.glow(|m| {
        let pulse = 0.12 * (t * 4.).sin();
        m.ring(p.p, 0.1, COLLECT - 0.3 + pulse, 0.12, 0xffcf30, 32);
        for i in 0..4 {
            let v = V(0.24, 0.).rot(t * 2. + i as f32 * PI / 2.);
            let w = V(0.24, 0.).rot(t * 2. + (i + 1) as f32 * PI / 2.);
            let y = 2.75 + pulse;
            m.tri(
                pt(p.p, y - 0.6),
                pt(p.p + v, y),
                pt(p.p + w, y),
                0xffcf30,
                1.,
            );
            m.tri(
                pt(p.p, y + 0.25),
                pt(p.p + v, y),
                pt(p.p + w, y),
                0xffe890,
                1.,
            );
        }
    });
    particle(puffs, p.p, 1., 1.3, 0.07, SPARK);
}

// The place.
fn scene(m: &mut Mesh, puffs: &mut Mesh, s: &State, t: f32) {
    let Some(c) = &s.coop else { return };
    // Carve the horse before anybody has to dodge.
    rehearse();
    let age = s.tick.saturating_sub(c.since) as f32 / HZ as f32;
    match c.phase {
        Phase::Boss => {
            whirlwind(m, puffs, age / 0.8, t);
            let boss = s.players.iter().find(|p| p.role.is_boss());
            if boss.is_some_and(|b| b.hp < b.full() / 2) {
                storm(m, puffs, s, t);
            }
        }
        Phase::Won => {
            whirlwind(m, puffs, 1. - (age - 1.) / 1.4, t);
            stairway(m, puffs, ((age - 2.) / 1.5).clamp(0., 1.), t);
        }
        _ => {}
    }
}
/// The storm that brought the horse to life stands where the statue stood, and hides that
/// it never left. It grows from the ground and is gone again when `full` returns to zero.
fn whirlwind(m: &mut Mesh, puffs: &mut Mesh, full: f32, t: f32) {
    let full = full.clamp(0., 1.);
    if full <= 0. {
        return;
    }
    const ROWS: usize = 22;
    const SIDES: usize = 40;
    let tall = 16.5 * full;
    let row = |j: usize| {
        let u = j as f32 / ROWS as f32;
        let y = 0.9 + tall * u;
        // It leans towards the statue's raised hooves, and opens like a funnel.
        let sway = V(
            -1.5 * (u * 2.4).min(1.) + 0.25 * (t * 2. + u * 5.).sin(),
            0.1,
        );
        (
            PEDESTAL + sway,
            y,
            3.1 + 2.3 * (u * 2.6).min(1.) + 0.9 * u * u,
        )
    };
    let at = |i: usize, j: usize| {
        let (c, y, r) = row(j);
        let a = TAU * i as f32 / SIDES as f32;
        let r = r * (1. + 0.04 * (a * 3. + j as f32 * 0.9 - t * 9.).sin());
        pt(c + V(r, 0.).rot(a), y)
    };
    let start = m.0.len();
    for j in 0..ROWS {
        for i in 0..SIDES {
            // Bright and dark bands wind upwards.
            let a = TAU * i as f32 / SIDES as f32;
            let band = (a * 2. + j as f32 * 0.6 - t * 7.).sin();
            let fine = (a * 5. + j as f32 * 1.5 - t * 11.).sin();
            let light = 0.72 + 0.34 * band + 0.12 * fine;
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                0x7384a4,
                light,
            );
        }
    }
    let (c, y, _) = row(ROWS);
    for i in 0..SIDES {
        m.tri(pt(c, y - 1.5), at(i, ROWS), at(i + 1, ROWS), 0x3c465c, 0.8);
    }
    // Lost luggage goes round and round.
    for i in 0..14 {
        let f = i as f32;
        let u = (f * 0.618 + t * 0.05).fract();
        let (c, y, r) = row((u * ROWS as f32) as usize);
        let q = c + V(r + 0.7 + 0.3 * (f * 3.).sin(), 0.).rot(f * 2.4 + t * (3.4 - u));
        let spin = V(1., 0.).rot(t * 5. + f);
        m.oriented(pt(q, y), [0.9, 0.62, 0.4], CASES[i % 6], spin);
        m.oriented(pt(q, y), [0.12, 0.66, 0.44], 0x2c2a30, spin);
    }
    // Whoever stands behind it can still be seen, as with the statue. That one keeps its
    // legs, so the foot of the storm has to stay solid too.
    for v in m.0[start..].chunks_exact_mut(18) {
        if v[1].min(v[7]).min(v[13]) > 4.6 {
            for corner in v.chunks_exact_mut(6) {
                corner[4] += 4.;
            }
        }
    }
    if (t * 1.3).fract() < 0.12 {
        let side = V(4.6, 0.).rot((t * 1.3).floor() * 2.1);
        bolt(m, PEDESTAL + side, 1., 13. * full, t);
    }
    for i in 0..16 {
        let f = i as f32;
        let v = V(3.6 + (f * 1.7).sin(), 0.).rot(f * TAU / 16. + t * 2.);
        puff(puffs, PEDESTAL + v, 0.8, 1.5, 0.5 * full);
        // A ragged cloud hangs over the mouth of the funnel.
        let v = V(3.4 + 3.2 * (f * 2.3).sin(), 0.).rot(f * 2.4 - t * 0.8);
        let wide = 3. + (f * 1.3).sin();
        puff(
            puffs,
            PEDESTAL + V(-1.5, 0.) + v,
            tall + 0.8,
            wide,
            0.5 * full,
        );
    }
}
/// A jagged line of light from the clouds down to `q`.
fn bolt(m: &mut Mesh, q: V, floor: f32, tall: f32, t: f32) {
    let seed = (t * 18.).floor();
    m.glow(|m| {
        let mut a = pt(q, floor);
        for i in 1..=8 {
            let f = i as f32;
            let off = V((f * 7.3 + seed * 3.1).sin(), (f * 5.1 + seed * 1.7).cos()) * 0.75;
            let b = pt(q + off, floor + tall * f / 8.);
            rod(m, a, b, 0.17, 0.17, 0xbfeaff, 4);
            if i % 3 == 0 {
                let side = V(1.5, 0.).rot(f * 2. + seed);
                let c = plus(b, pt(side, -1.4));
                rod(m, b, c, 0.09, 0.02, SPARKS, 4);
            }
            a = b;
        }
    });
}
/// Low clouds drift over the arena, with slanted rain under them.
fn storm(m: &mut Mesh, puffs: &mut Mesh, s: &State, t: f32) {
    let focus = s
        .players
        .iter()
        .find(|p| p.role.is_boss())
        .map_or(V(0., 0.), |p| p.p);
    for i in 0..18 {
        let f = i as f32;
        let x = (f * 11.7 + t * 1.6).rem_euclid(84.) - 42.;
        let z = (f * 0.618).fract() * 56. - 28.;
        let y = 12.5 + (f * 1.7).sin();
        // Never between the players and the horse.
        if screen(V(x, z) - focus, y).len() > 12. {
            puff(puffs, V(x, z), y, 3.6 + (f * 2.3).sin(), 0.32);
        }
    }
    // Rain where the fight is.
    for i in 0..70 {
        let f = i as f32;
        let u = (t * 1.9 + f * 0.377).fract();
        let q = focus
            + V(
                (f * 0.7549).fract() * 44. - 22.,
                (f * 0.5698).fract() * 36. - 18.,
            );
        let y = 11. * (1. - u);
        let a = pt(q + V(-0.3, 0.) * u, y);
        rod(m, a, plus(a, [0.12, 0.9, 0.]), 0.018, 0.018, 0x9fb8d8, 3);
    }
}
/// The front of the pedestal swings open on a stairway with a green light far below.
fn stairway(m: &mut Mesh, puffs: &mut Mesh, open: f32, t: f32) {
    if open <= 0. {
        return;
    }
    // The pedestal reaches this far south. Its front is 1.2 high.
    let edge = PEDESTAL + V(0., 2.2 * SCALE + 0.12);
    let wide = 3.8 * open;
    m.bx(pt(edge, 0.62), [wide, 1.1, 0.12], 0x0c1210);
    m.glow(|m| {
        m.bx(
            pt(edge + V(0., 0.05), 0.35),
            [wide * 0.86, 0.5, 0.1],
            0x1c9c4c,
        );
    });
    // Two stone leaves, folded back.
    for s in [-1., 1.] {
        let hinge = edge + V(s * (wide * 0.5 + 0.1), 0.);
        let f = V(s, 0.).rot(s * open * 1.1);
        m.oriented(pt(hinge + f * 0.9, 0.62), [1.8, 1.14, 0.2], 0xb0a898, f);
    }
    // Steps, painted darker and greener towards the bottom.
    const STEPS: usize = 7;
    let deep = 3.6 * open;
    m.bx(
        pt(edge + V(0., deep * 0.5 + 0.1), 0.07),
        [wide + 0.7, 0.14, deep + 0.5],
        0xb0a898,
    );
    for i in 0..STEPS {
        let u = i as f32 / (STEPS - 1) as f32;
        let z = 0.2 + deep * (1. - (i as f32 + 0.5) / STEPS as f32);
        let step = deep / STEPS as f32;
        // The far end is the top one, so the eye walks down towards the door.
        let k = [
            0xa8a294, 0x8c8a7c, 0x6c7464, 0x4c604c, 0x345040, 0x244434, 0x16382a,
        ][i];
        let w = wide * (1. - 0.1 * u);
        m.bx(pt(edge + V(0., z), 0.15), [w, 0.03, step * 0.94], k);
        m.bx(
            pt(edge + V(0., z - step * 0.42), 0.17),
            [w, 0.03, step * 0.14],
            0x101814,
        );
    }
    // Two rows of lights and an arrow show the way.
    m.glow(|m| {
        for i in 0..5 {
            let u = i as f32 / 4.;
            let on = ((t * 2.).fract() * 5.) as usize == 4 - i;
            for s in [-1., 1.] {
                let q = edge + V(s * (wide * 0.5 + 0.22), 0.4 + u * (deep - 0.4));
                m.bx(
                    pt(q, 0.26),
                    [0.2, 0.2, 0.2],
                    if on { 0xb0ffc8 } else { 0x2cc864 },
                );
            }
        }
        let y = 3.4 + 0.25 * (t * 4.).sin();
        let q = edge + V(0., deep * 0.5);
        m.bx(pt(q, y + 0.9), [0.4, 1.1, 0.4], 0x50ff90);
        for i in 0..4 {
            let v = |i: usize| q + V(0.8, 0.).rot(i as f32 * PI / 2. + t);
            m.tri(
                pt(q, y - 0.7),
                pt(v(i), y + 0.4),
                pt(v(i + 1), y + 0.4),
                0x50ff90,
                1.,
            );
            m.tri(
                pt(q, y + 0.4),
                pt(v(i), y + 0.4),
                pt(v(i + 1), y + 0.4),
                0x50ff90,
                1.,
            );
        }
    });
    for i in 0..5 {
        let f = i as f32;
        let u = (t * 0.4 + f * 0.2).fract();
        let q = edge + V((f * 2.1).sin() * 1.4, 0.6);
        puff(puffs, q, 0.4 + u * 1.6, 0.5 + u, 0.35 * (1. - u) * open);
    }
}

// Attacks. `u` runs from 0 to 1 until the blow lands, then on to 2.
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match b.style {
        HOOVES => hooves(m, puffs, b, u),
        TRAIL => trail(m, puffs, b, u, t),
        EYES => lasers(m, puffs, b, u, t),
        CART => train(m, puffs, b, u, t),
        _ => thunder(m, puffs, b, u, t),
    }
}
/// Four horseshoes show where the forelegs come down, and the ground cracks.
fn hooves(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32) {
    let y = b.end_h + 0.1;
    if u < 1. {
        m.glow(|m| {
            for s in [-1., 1.] {
                let q = b.end + V(s * 1.1, 0.);
                for i in 0..6 {
                    let v = |i: usize| q + V(0.7, 0.).rot(PI * 0.75 + i as f32 * PI / 4.);
                    m.line(v(i), v(i + 1), y, 0.2, 0xffcf30);
                }
            }
        });
        return;
    }
    let u = u - 1.;
    m.glow(|m| {
        for i in 0..9 {
            let a = V(1., 0.).rot(i as f32 * TAU / 9. + b.owner as f32);
            let bend = a.rot(0.3 * (i as f32 * 2.).sin());
            let mid = b.end + a * (b.size * 0.5);
            let w = 0.24 * (1. - u);
            m.line(b.end + a * 0.5, mid, y, w, SPARKS);
            m.line(mid, mid + bend * (b.size * 0.55), y, w * 0.6, SPARKS);
        }
    });
    for i in 0..10 {
        let v = V(b.size * (0.4 + 0.8 * u), 0.).rot(i as f32 * TAU / 10.);
        puff(puffs, b.end + v, 0.5 + u, 1. + u, 0.7 * (1. - u));
    }
}
/// Horseshoe prints run ahead down the lane. After the horse has passed, blue fire.
fn trail(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let way = b.end - b.p;
    let (f, long) = (way.unit(), way.len());
    let side = V(-f.1, f.0);
    if u < 1. {
        m.glow(|m| {
            for i in 0..3 {
                let along = long * ((i as f32 + t * 2.) / 3.).fract();
                let q = b.p + f * along;
                for s in [-1., 1.] {
                    m.line(q + side * (s * 1.2), q + f * 1., 0.1, 0.24, SPARKS);
                }
            }
        });
        return;
    }
    let left = 2. - u;
    let size = (left * 3.).min(1.);
    for i in 0..22 {
        let n = i as f32;
        let q =
            b.p + f * (long * (n + 0.5) / 22.) + side * (b.size * 0.8 * (n * 2.4 + b.p.0).sin());
        let lick = 0.8 + 0.4 * (t * 13. + n * 1.9).sin();
        let high = (1.9 + 0.8 * (n * 1.3).sin()) * lick * size;
        m.glow(|m| {
            // Thin tongues that bend twice on the way up.
            let mut a = pt(q, 0.05);
            for (j, r) in [0.2, 0.17, 0.1].into_iter().enumerate() {
                let bend = 0.16 * (t * 11. + n * 2. + j as f32 * 1.6).sin();
                let b = plus(a, [bend, high / 3., bend * 0.6]);
                let k = [0x90e8ff, 0x3c9cff, 0x1c4cff][j];
                let next = [0.17, 0.1, 0.][j];
                rod(m, a, b, r * size, next * size, k, 5);
                a = b;
            }
            m.line(q - f * 0.8, q + f * 0.8, 0.07, 0.12 * size, 0x1c5cff);
        });
        if i % 5 == 0 {
            puff(puffs, q, high + 0.4, 0.6, 0.25 * size);
        }
    }
}
/// Aiming lines from both eyes, then the beams, and a red-hot line on the ground.
fn lasers(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let way = b.end - b.p;
    let f = way.unit();
    let side = V(-f.1, f.0);
    let from = b.p + f * 0.9;
    if u < 1. {
        return;
    }
    let left = 2. - u;
    m.glow(|m| {
        // The line glows long after the beam has moved on.
        m.line(b.p + f, b.end, 0.11, 0.9 * left, 0xff4a10);
        m.line(b.p + f, b.end, 0.12, 0.35 * left, 0xffe0a0);
    });
    if u < 1.42 {
        let shake = 0.05 * (t * 60.).sin();
        m.glow(|m| {
            for s in [-1., 1.] {
                let eye = pt(from + side * (s * 0.3), b.start_h + 5.);
                let far = pt(b.end + side * (s * 0.35), 0.15);
                rod(m, eye, far, 0.13 + shake, 0.3 + shake, 0xff1408, 6);
                rod(m, eye, far, 0.17 + shake, 0.1, 0xffb090, 4);
            }
        });
        for i in 0..4 {
            let q = b.p + way * (0.4 + 0.2 * i as f32);
            particle(puffs, q, 0.4, 1.1, 0.8 * left, SPARK);
        }
        particle(puffs, b.end, 0.5, 1.8, 0.9, FIERY);
    }
}
/// The baggage train. Its front reaches the start of each piece of its lane as that
/// piece strikes, so the piece it is on draws all of it.
fn train(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let way = b.end - b.p;
    let (f, long) = (way.unit(), way.len());
    let side = V(-f.1, f.0);
    if u < 1. {
        // Hazard stripes along both edges.
        for i in 0..6 {
            let k = if (i + (t * 4.) as usize) % 2 == 0 {
                0xffc020
            } else {
                0x20222a
            };
            let (a, z) = (i as f32 / 6., (i + 1) as f32 / 6.);
            for s in [-1., 1.] {
                let q = b.p + side * (s * (b.size + 0.22));
                m.line(q + way * a, q + way * z, 0.1, 0.26, k);
            }
        }
        return;
    }
    // Nine ticks from one piece to the next, as in the script.
    let front = (u - 1.) * b.after as f32 / 9.;
    if front > 1. {
        return;
    }
    let head = b.p + f * (long * front);
    let shake = |n: usize| 0.05 * (t * 31. + n as f32 * 2.).sin();
    for n in 0..4 {
        let q = head - f * (1.2 + n as f32 * 2.5);
        let pose = Pose::stand(q, 0., f)
            .grow(1.25)
            .roll(shake(n))
            .yaw(shake(n) * 1.5);
        cart(m, &pose, n + 2, t, false);
        m.oriented(pt(q - f * 1.25, 0.5), [0.6, 0.12, 0.12], 0x20222a, f);
        particle(puffs, q + side * 0.7, 0.2, 0.5, 0.8, SPARK);
        puff(puffs, q - f * 0.6 - side * 0.8, 0.4, 0.9, 0.5);
    }
    // A flashing lamp and two lights on the first one.
    m.glow(|m| {
        for s in [-1., 1.] {
            m.oriented(
                pt(head + side * (s * 0.42), 0.95),
                [0.12, 0.3, 0.3],
                0xfff0b0,
                f,
            );
        }
        let on = (t * 5.).fract() < 0.5;
        ball(
            m,
            pt(head - f * 0.4, 2.),
            [0.22; 3],
            if on { 0xff5020 } else { 0x7a2010 },
        );
    });
}
fn thunder(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let y = b.end_h + 0.1;
    if u < 1. {
        // Charge crackles inwards.
        m.glow(|m| {
            for i in 0..5 {
                let a = V(b.size, 0.).rot(i as f32 * TAU / 5. + t * 1.5);
                let kink = a.rot(0.35) * 0.55;
                m.line(b.end + a, b.end + kink, y, 0.09, SPARKS);
                m.line(b.end + kink, b.end + a * (1. - u) * 0.5, y, 0.09, SPARKS);
            }
        });
        return;
    }
    let left = 2. - u;
    if u < 1.45 {
        bolt(m, b.end, b.end_h, 11., t);
        particle(puffs, b.end, b.end_h + 0.6, b.size * 0.4, 0.4 * left, SPARK);
    }
    m.glow(|m| {
        m.ring(
            b.end,
            y,
            b.size * (1.6 - left * 0.6),
            0.3 * left,
            0xbfeaff,
            36,
        );
        for i in 0..7 {
            let a = V(1., 0.).rot(i as f32 * TAU / 7. + b.end.0);
            let mid = b.end + a * (b.size * 0.5);
            m.line(b.end, mid, y, 0.2 * left, SPARKS);
            m.line(
                mid,
                mid + a.rot(0.6) * (b.size * 0.4),
                y,
                0.12 * left,
                SPARKS,
            );
        }
    });
}
#[test]
fn the_living_horse_is_whole_and_light() {
    let mut p = Player {
        role: Role::Boss(Level::Airport),
        dir: V(1., 0.),
        hp: 10,
        max: 100,
        moving: true,
        ..Default::default()
    };
    for slot in LEAP..=GLARE {
        for load in [0, 10, 30] {
            (p.slot, p.load) = (slot, load);
            let (mut m, mut puffs) = (Mesh::default(), Mesh::default());
            let act = Act {
                t: load as f32 * 0.1,
                kick: 0.,
                hurt: 0.,
                ..Default::default()
            };
            horse(&mut m, &mut puffs, &p, &act);
            let n = m.0.len() / 18
                + m.1
                    .iter()
                    .map(|i| models::range(i.model).1 as usize / 3)
                    .sum::<usize>();
            assert!((4000..12_000).contains(&n), "{n} triangles");
            for v in m.0.chunks_exact(6) {
                assert!(v[..3].iter().all(|x| x.is_finite()));
                assert!((-0.4..12.).contains(&v[1]), "pose {slot}: {}", v[1]);
            }
        }
    }
}
