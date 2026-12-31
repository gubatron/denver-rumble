use super::{gait::Gait, ragdoll::Joints, *};
include!(concat!(env!("OUT_DIR"), "/models.rs"));
pub(super) static DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/models.bin"));
/// First vertex and vertex count in the baked buffer.
pub(super) fn range(m: Model) -> (i32, i32) {
    RANGES[m as usize]
}
fn mix(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}
fn blend(a: Pt, b: Pt, u: f32) -> Pt {
    plus(a, times(less(b, a), u))
}
/// Three axes and an origin. Models are Z up, +X forward.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    pub x: Pt,
    pub y: Pt,
    pub z: Pt,
    pub o: Pt,
}
fn times(a: Pt, k: f32) -> Pt {
    a.map(|v| v * k)
}
fn dot(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn less(a: Pt, b: Pt) -> Pt {
    plus(a, times(b, -1.))
}
fn cross(a: Pt, b: Pt) -> Pt {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: Pt) -> Pt {
    times(a, 1. / dot(a, a).sqrt().max(1e-5))
}
impl Pose {
    pub const HOME: Self = Self {
        x: [1., 0., 0.],
        y: [0., 1., 0.],
        z: [0., 0., 1.],
        o: [0., 0., 0.],
    };
    /// Standing in the world at `q`, facing `f`. World space is x, height, z.
    pub fn stand(q: V, h: f32, f: V) -> Self {
        Self {
            x: pt(f, 0.),
            y: pt(V(-f.1, f.0), 0.),
            z: [0., 1., 0.],
            o: pt(q, h),
        }
    }
    pub fn at(x: f32, y: f32, z: f32) -> Self {
        Self {
            o: [x, y, z],
            ..Self::HOME
        }
    }
    /// Turn left about the vertical.
    pub fn yaw(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            x: plus(times(self.x, c), times(self.y, s)),
            y: plus(times(self.y, c), times(self.x, -s)),
            ..self
        }
    }
    /// Tip the nose down.
    pub fn pitch(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            x: plus(times(self.x, c), times(self.z, -s)),
            z: plus(times(self.z, c), times(self.x, s)),
            ..self
        }
    }
    pub fn roll(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            y: plus(times(self.y, c), times(self.z, s)),
            z: plus(times(self.z, c), times(self.y, -s)),
            ..self
        }
    }
    pub fn grow(self, k: f32) -> Self {
        Self {
            x: times(self.x, k),
            y: times(self.y, k),
            z: times(self.z, k),
            ..self
        }
    }
    pub fn dir(&self, v: Pt) -> Pt {
        plus(
            plus(times(self.x, v[0]), times(self.y, v[1])),
            times(self.z, v[2]),
        )
    }
    pub fn point(&self, v: Pt) -> Pt {
        plus(self.dir(v), self.o)
    }
    /// Place a pose that was written in this one's space.
    pub fn of(&self, b: Pose) -> Pose {
        Pose {
            x: self.dir(b.x),
            y: self.dir(b.y),
            z: self.dir(b.z),
            o: self.point(b.o),
        }
    }
    /// Part of the way to another pose of the same size.
    pub(super) fn towards(self, b: Pose, u: f32) -> Self {
        let x = norm(blend(self.x, b.x, u));
        let z = blend(self.z, b.z, u);
        let z = norm(less(z, times(x, dot(z, x))));
        Self {
            x,
            y: cross(z, x),
            z,
            o: blend(self.o, b.o, u),
        }
    }
    /// A bone from `a` to `b` with its front towards `front`.
    pub(super) fn bone(a: Pt, b: Pt, front: Pt) -> Self {
        let x = norm(less(b, a));
        let z = norm(less(front, times(x, dot(front, x))));
        Self {
            x,
            y: cross(z, x),
            z,
            o: a,
        }
    }
}
/// Middle joint of a two-bone limb and the end it can actually reach.
fn bend(a: Pt, b: Pt, upper: f32, lower: f32, pole: Pt) -> (Pt, Pt) {
    let d = less(b, a);
    let full = dot(d, d).sqrt().max(1e-4);
    let dir = times(d, 1. / full);
    let len = full.clamp((upper - lower).abs() + 0.02, upper + lower - 0.002);
    let along = (upper * upper - lower * lower + len * len) / (2. * len);
    let out = (upper * upper - along * along).max(0.).sqrt();
    let side = norm(less(pole, times(dir, dot(pole, dir))));
    (
        plus(a, plus(times(dir, along), times(side, out))),
        plus(a, times(dir, len)),
    )
}
/// Matches the attributes in model.vert: three rows, accent and hurt, then rim
/// light, darkness, glow, cutaway and two joint bends (or cape offsets).
#[derive(Clone, Copy)]
pub(super) struct Instance {
    pub model: Model,
    /// A sculpted part to draw instead, counted from one. See heroes.rs.
    pub clay: u16,
    pub data: [f32; 28],
}
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub accent: u32,
    pub hurt: f32,
    pub rim: f32,
    pub dark: f32,
    pub glow: f32,
    pub cut: bool,
    pub bend: [[f32; 4]; 2],
}
impl Look {
    pub fn of(accent: u32) -> Self {
        Self {
            accent,
            hurt: 0.,
            rim: 0.,
            dark: 0.,
            glow: 1.,
            cut: false,
            bend: [[0.; 4]; 2],
        }
    }
}
impl Mesh {
    pub fn model(&mut self, model: Model, p: Pose, l: Look) {
        let k = |shift: u32| ((l.accent >> shift) & 255) as f32 / 255.;
        let row = |i: usize| [p.x[i], p.y[i], p.z[i], p.o[i]];
        let mut data = [0.; 28];
        for i in 0..3 {
            data[i * 4..i * 4 + 4].copy_from_slice(&row(i));
        }
        data[12..20].copy_from_slice(&[
            k(16),
            k(8),
            k(0),
            l.hurt,
            l.rim,
            l.dark,
            l.glow,
            f32::from(u8::from(l.cut)),
        ]);
        data[20..24].copy_from_slice(&l.bend[0]);
        data[24..28].copy_from_slice(&l.bend[1]);
        self.1.push(Instance {
            model,
            clay: 0,
            data,
        });
    }
    /// A part of a champion.
    pub fn clay(&mut self, clay: u16, p: Pose, l: Look) {
        self.model(Model::BODY, p, l);
        self.1.last_mut().unwrap().clay = clay;
    }
}
pub(super) fn tree(m: &mut Mesh, q: V, size: f32) {
    let f = V(1., 0.).rot(q.0 * 1.7 + q.1);
    m.model(
        [Model::TREE, Model::ELM, Model::LINDEN]
            [((q.0 * 12.989 + q.1 * 78.233).sin() * 43758.).abs() as usize % 3],
        Pose::stand(q, 0., f).grow(size),
        Look {
            cut: true,
            ..Look::of(0xffffff)
        },
    );
}
/// Overlap shrubs along the long axis without expanding the planter.
pub(super) fn hedge(m: &mut Mesh, p: V, y: f32, w: f32, h: f32, d: f32, c: u32) {
    let (f, l, b) = if w > d {
        (V(1., 0.), w, d)
    } else {
        (V(0., 1.), d, w)
    };
    let count = (l / 0.69).ceil() as usize;
    let stride = l / count as f32;
    for i in 0..count {
        let q = p + f * ((i as f32 + 0.5) * stride - l * 0.5);
        let mut pose = Pose::stand(q, y, if i % 2 == 0 { f } else { f * (-1.) });
        pose.x = times(pose.x, stride * 1.96);
        pose.y = times(pose.y, b * 1.5);
        pose.z = times(pose.z, h * (2.04 + 0.12 * q.0.sin()));
        m.model(
            Model::SHRUB,
            pose,
            Look {
                cut: true,
                ..Look::of(c)
            },
        );
    }
}
/// A low rosette fills the space between the stems in a flower bed.
pub(super) fn rosette(m: &mut Mesh, p: V, y: f32, h: f32, r: f32) {
    for i in 0..9 {
        let a = i as f32 * 2.4 + p.0 * 7. + p.1;
        let d = V(r, 0.).rot(a);
        let w = V(-d.1, d.0) * 0.31;
        let mid = p + d * 0.54;
        let top = y + h * (0.85 + 0.15 * a.cos());
        m.quad(
            [
                pt(p, y),
                pt(mid + w, top - h * 0.23),
                pt(p + d, top),
                pt(mid - w, top - h * 0.19),
            ],
            [0x558b44, 0x629740, 0x77aa52][i % 3],
            0.9,
        );
    }
}
/// Curled petals for beds with thousands of blooms and a strict instance cap.
pub(super) fn bloom(m: &mut Mesh, p: V, y: f32, r: f32, k: u32) {
    for j in 0..7 {
        let d = V(r, 0.).rot(j as f32 * 0.898 + p.0 + p.1);
        let side = V(-d.1, d.0) * 0.37;
        let h = y + r * (0.25 + 0.15 * (j as f32 * 2.).sin());
        m.quad(
            [
                pt(p, y),
                pt(p + d * 0.7 + side, h),
                pt(p + d, h + r * 0.16),
                pt(p + d * 0.7 - side, h),
            ],
            k,
            0.78 + 0.03 * j as f32,
        );
    }
    let d = V(r * 0.29, 0.);
    m.tri(
        pt(p + d, y + 0.02),
        pt(p + d.rot(2.1), y + 0.02),
        pt(p + d.rot(4.2), y + 0.02),
        0xffb636,
        1.,
    );
}
/// Bent ribbons with a wide base and a narrow, leaning tip.
pub(super) fn tuft(m: &mut Mesh, p: V, y: f32, h: f32, r: f32, colors: [u32; 3]) {
    for i in 0..7 {
        let a = i as f32 * 2.4 + p.0 * 3. + p.1;
        let d = V(r, 0.).rot(a);
        let w = V(-d.1, d.0) * 0.18;
        let b = p + d * 0.24;
        let knee = p + d * 0.5;
        let top = y + h * (0.83 + 0.17 * (a * 5.).cos());
        let k = colors[i % 3];
        let (l, t) = (
            pt(knee - w * 0.6, y + h * 0.56),
            pt(knee + w * 0.6, y + h * 0.56),
        );
        m.quad([pt(b - w, y), pt(b + w, y), t, l], k, 0.72);
        m.tri(l, t, pt(p + d, top), k, 1.);
    }
}
/// Height of the hips over the ground, before scaling.
const HIPS: f32 = 0.87;
/// Overall size of a fighter. It makes them two units tall, the same as the
/// people in every arena and a little taller than a car.
const SIZE: f32 = 0.92;
/// Supplies are small enough to have been carried here.
const SUPPLY: f32 = 0.7;
#[derive(Default)]
pub(super) struct Act {
    pub t: f32,
    pub kick: f32,
    pub bell: Option<f32>,
    /// From one, as a grenade leaves the hand, down to zero.
    pub toss: f32,
    pub hurt: f32,
    /// World-space offsets of the cape's middle and hem from hanging straight down, then how
    /// far it hangs free. See cloth.rs.
    pub cape: [[f32; 4]; 2],
    /// Set for the figure on the champion screen.
    pub star: Option<(heroes::Star, Pose)>,
}
/// How large a fighter is drawn, next to the models.
pub(super) fn size_of(p: &Player) -> f32 {
    SIZE * p.role.figure().tall / SOLDIER.tall
}
/// Where every part of a body is, in the space of its root.
struct Bones {
    body: Pose,
    head: Pose,
    /// Hip, knee and ankle, then where the knee points and the foot.
    legs: [([Pt; 3], Pt, Pose); 2],
    hands: [Pt; 2],
    gun: Pose,
}
/// A fighter who is alive, or was a moment ago.
fn bones(p: &Player, gait: &Gait, act: &Act, size: f32, cut: Option<usize>) -> Bones {
    let t = act.t;
    let on = |b: bool| f32::from(u8::from(b));
    let crawl = p.down > 0 && p.dead == 0;
    // Pictures show one moment, without anything before it.
    let feet = gait.feet().filter(|_| act.star.is_none());
    let (low, air, load) = match feet {
        Some(_) => (gait.low, gait.air, gait.load),
        None => (
            on(crawl),
            on(p.height > 0. && !on_roof(p.height) || p.chute),
            on(p.load > 0),
        ),
    };
    let speed = gait.speed();
    let facing = act.bell.map_or(p.dir, |_| moves::swing(t));
    let side = V(-p.dir.1, p.dir.0);
    let go = V(speed.dot(p.dir), speed.dot(side));
    let ground = (1. - air) * (1. - low);
    let run = (go.len() / 6. / size.max(0.5) * SIZE).min(1.3) * ground;
    let pace = run.min(1.);
    let way = if go.len() > 0.2 { go.unit() } else { V(1., 0.) };
    let stride = gait.phase();
    let breath = (t * 2.6 + p.id as f32).sin() * 0.012;
    let going = (pace * 4.).min(1.);
    // Walkers rise over the standing leg. Runners sink onto it.
    let bob = gait.weight() * mix(0.02, -0.045, pace) * going;
    let hips = [
        0.,
        // Over the foot that carries.
        -0.022 * (stride - 0.9).cos() * going,
        HIPS - 0.05 * pace + bob - gait.squash() / size * ground - 0.02 * air,
    ];
    let free = act.bell.is_none();
    // The torso leans into the run and turns side-on behind the weapon.
    let lean = if free {
        (0.07 + 0.12 * pace * way.0 + 0.05 * (run - pace) + gait.lean(p.dir) + 0.5 * gait.squash())
            * (1. - low)
    } else {
        -0.55
    };
    let twist = gait.twist * going;
    let turned = if free {
        (0.42 + 0.22 * twist - gait.lag()) * (1. - low)
    } else {
        0.
    };
    // Shoulders swing against the legs.
    let body = Pose {
        o: hips,
        ..Pose::HOME
    }
    .yaw(turned - 0.13 * stride.cos() * pace + 0.1 * stride.sin() * low)
    .pitch(lean)
    .roll((-0.07 * pace * way.1 - gait.lean(side)) * (1. - low) * on(free));
    let neck = body.point([0.01, 0., 0.7 + breath]);
    let nod = if p.dead > 0 {
        0.35
    } else if p.act > 0 && p.hero == FACT - MOVE && !crawl {
        -0.18 + 0.12 * (t * std::f32::consts::TAU * 8.).sin()
    } else {
        // Eyes stay level whatever the chest does.
        mix(0.06 + 0.05 * pace - 0.4 * gait.squash(), -1., low)
    };
    let head = Pose {
        o: neck,
        ..Pose::HOME
    };
    let head = match &act.star {
        // Eyes front, whatever the body does.
        Some((star, _)) => head.yaw(star.gaze.0).pitch(star.gaze.1),
        // They look where they are about to aim.
        None => head.yaw(gait.lag() * 0.8).pitch(nod),
    };
    let legs = [(0, -1.), (1, 1.)].map(|(i, s)| {
        let hip = [
            hips[0] - s * 0.125 * twist.sin(),
            hips[1] + s * 0.125 * twist.cos(),
            hips[2],
        ];
        let mut foot = [0.07 * s, s * 0.155, 0.108];
        let mut turn = s * 0.14;
        let mut tip = 0.;
        if let Some(f) = feet.map(|f| &f[i]).filter(|_| free) {
            let d = (f.at - p.p) * (1. / size);
            let near = V(d.dot(facing), d.dot(side));
            // The heel leaves the ground before the toes do.
            tip = match f.swinging() {
                Some(u) => mix(0.85, -0.3, (u * 1.25).min(1.)) * pace,
                None => ((-near.dot(way) - 0.12) / 0.33).clamp(0., 1.) * 0.7 * going,
            };
            foot = [
                near.0,
                near.1,
                0.108 + f.lift / size + 0.16 * tip.max(0.).sin(),
            ];
            turn += V(f.face.dot(facing), f.face.dot(side))
                .1
                .atan2(f.face.dot(facing));
        }
        // In the air the legs trail. On the elbows they push, one after the other.
        let i = i as f32;
        foot = blend(foot, [-0.12 - 0.16 * i, s * 0.15, 0.27 + 0.13 * i], air);
        let push = (stride + i * std::f32::consts::PI).sin();
        foot = blend(foot, [0., s * 0.17, 0.16 + 0.09 * push.max(0.)], low);
        tip = mix(tip, 0.7, air.max(low));
        let knee = [twist.cos(), twist.sin() + s * 0.18, 0.1];
        let (mid, ankle) = bend(hip, foot, 0.4, 0.4, knee);
        let sole = Pose {
            o: ankle,
            ..Pose::HOME
        };
        ([hip, mid, ankle], knee, sole.yaw(turn).pitch(tip))
    });
    // Hands follow the weapon, so every gun is held where it should be.
    let shake = (t * 9.).sin();
    let loading = load * (0.75 + 0.25 * shake);
    let (mut gun, hold) = match p.slot {
        4 => (Pose::at(-0.06, 0.29, 1.44), [0.42, 0., -0.12]),
        5 | 6 => (Pose::at(0.36, 0.2, 1.16), [-0.02, -0.12, -0.04]),
        3 => (Pose::at(0.16, 0.17, 1.24), [0.56, 0., -0.08]),
        CHAINSAW => (Pose::at(0.3, 0.12, 1.1), [0.3, 0., 0.24]),
        FLAMER => (Pose::at(0.16, 0.17, 1.2), [0.36, 0., -0.12]),
        _ => (Pose::at(0.16, 0.17, 1.24), [0.5, 0., -0.07]),
    };
    let draw = gait.draw * gait.draw * (3. - 2. * gait.draw);
    gun.o[0] -= act.kick * 0.1 + 0.08 * draw;
    gun.o[1] += 0.012 * stride.sin() * pace;
    gun.o[2] += hips[2] - HIPS + breath - 0.2 * draw;
    let mut gun = gun
        .yaw(-0.7 * gait.lag())
        .pitch(loading * 0.5 - act.kick * 0.09 + 0.75 * draw + 0.03 * (2. * stride).sin() * pace);
    let mut grips = [[0.04, 0., -0.14], hold];
    let toss = tossed(p, act);
    // One arm follows the grenade, the other flings the pin aside.
    gun.o[0] += 0.24 * toss;
    gun.o[2] += 0.3 * toss;
    grips[1] = plus(grips[1], [-0.3 * toss, -0.62 * toss, 0.02 * toss]);
    if cut.is_some() {
        // Hanging from hands that have other worries.
        gun = if cut == Some(1) {
            Pose::at(0.2, 0.08, 0.8).pitch(-1.4)
        } else {
            Pose::at(0.22, 0.1, 1.42).pitch(1.3)
        };
    } else if p.dead > 0 {
        // Clutched along the body, so it does not sink into the ground.
        gun = Pose::at(0.2, 0.08, 0.95).pitch(-1.4);
    }
    grips[1][2] -= load * (0.12 + 0.1 * shake) * (1. - low);
    grips[1][0] -= load * 0.14 * (1. - low);
    // Drag forward on the elbows, one arm at a time.
    let gun = gun.towards(Pose::at(0.1, 0.62, 1.28).pitch(-1.45), low);
    let pull = stride.sin() * 0.16;
    let hands = [(0, 1.), (1, -1.)].map(|(i, s)| {
        let hand = blend(gun.point(grips[i]), [0.2, 0.36 * s, 1.62 + pull * s], low);
        act.bell.map_or(hand, |radius| {
            [moves::grip(radius) / size, s * 0.28, 1.45 / size]
        })
    });
    Bones {
        body,
        head,
        legs,
        hands,
        gun,
    }
}
/// Whether this death leaves one whole body that can fall by itself.
pub(super) fn falls(p: &Player) -> bool {
    let bits = p.in_bits() && !p.role.is_boss();
    cut_of(p).is_none() && !bits && p.hit_weapon != LOBSTER && !p.role.is_target()
}
/// Where the joints are in the world as a fighter dies, the way the chest faces, and the weapon.
pub(super) fn joints(p: &Player, gait: &Gait) -> (Joints, Pt, Pose) {
    let size = size_of(p);
    let alive = Player {
        dead: 0,
        ..p.clone()
    };
    let b = bones(&alive, gait, &Act::default(), size, None);
    let root = laid(Pose::stand(p.p, p.height, p.dir).grow(size), gait.low);
    let at = |q: Pt| root.point(q);
    let shoulders = [-1., 1.].map(|s| b.body.point(shoulder(s)));
    let arms = [0, 1].map(|i| crook(shoulders[i], b.hands[1 - i], [-1., 1.][i]));
    let joints = Joints {
        hips: b.legs.map(|l| at(l.0[0])),
        knees: b.legs.map(|l| at(l.0[1])),
        ankles: b.legs.map(|l| at(l.0[2])),
        shoulders: shoulders.map(at),
        elbows: arms.map(|a| at(a.0)),
        hands: arms.map(|a| at(a.1)),
        neck: at(b.head.o),
        crown: at(b.head.point(CROWN)),
    };
    let gun = root.of(b.gun);
    let gun = Pose {
        x: norm(gun.x),
        y: norm(gun.y),
        z: norm(gun.z),
        ..gun
    };
    (joints, norm(root.dir(b.body.x)), gun)
}
/// The top of the skull, from the neck.
const CROWN: Pt = [0.02, 0., 0.36];
fn shoulder(s: f32) -> Pt {
    [-0.02, s * 0.335, 0.555]
}
/// The elbow and the hand on side `s`.
fn crook(from: Pt, hand: Pt, s: f32) -> (Pt, Pt) {
    bend(from, hand, 0.31, 0.33, [-0.25, s * 0.75, -0.8])
}
/// Lower a fighter onto the elbows, `low` of the way.
fn laid(root: Pose, low: f32) -> Pose {
    let u = low * low * (3. - 2. * low);
    root.of(Pose::at(-0.95 * u, 0., 0.24 * u).pitch(1.45 * u))
}
/// A body on its way down or at rest. Its root is the world, only larger.
fn fallen(f: &gait::Fall, size: f32) -> (Pose, Bones, [Pt; 2]) {
    let root = Pose::stand(V(0., 0.), 0., V(1., 0.)).grow(size);
    let at = |q: Pt| [q[0], q[2], q[1]].map(|v| v / size);
    let turn = |q: Pt| [q[0], q[2], q[1]];
    let j = f.doll.joints();
    let front = turn(f.doll.front());
    let mid = |p: [Pt; 2]| times(plus(at(p[0]), at(p[1])), 0.5);
    let (hips, neck) = (mid(j.hips), at(j.neck));
    let upright = |o: Pt, up: Pt, front: Pt| {
        let z = norm(up);
        let x = norm(less(front, times(z, dot(front, z))));
        Pose {
            x,
            y: cross(z, x),
            z,
            o,
        }
    };
    let body = upright(hips, less(neck, hips), front);
    let head = upright(neck, less(at(j.crown), neck), front);
    let legs = [0, 1].map(|i| {
        let hip = body.point([0., [-0.125, 0.125][i], 0.]);
        let ankle = at(j.ankles[i]);
        let knee = less(at(j.knees[i]), times(plus(hip, ankle), 0.5));
        let knee = plus(knee, times(body.x, 0.05));
        let (mid, ankle) = bend(hip, ankle, 0.4, 0.4, knee);
        // Loose ankles let the toes drop.
        let shin = norm(less(ankle, mid));
        let toes = norm(plus(body.x, times(shin, 0.55)));
        (
            [hip, mid, ankle],
            knee,
            upright(ankle, times(shin, -1.), toes),
        )
    });
    let elbows = j.elbows.map(at);
    let hands = [at(j.hands[1]), at(j.hands[0])];
    let mut gun = f.dropped(size);
    gun = Pose {
        x: turn(gun.x),
        y: turn(gun.y),
        z: turn(gun.z),
        o: at(gun.o),
    };
    let bones = Bones {
        body,
        head,
        legs,
        hands,
        gun,
    };
    (root, bones, elbows)
}
/// How far along the throw of a grenade is.
fn tossed(p: &Player, act: &Act) -> f32 {
    if p.slot == 5 {
        act.toss * act.toss * (3. - 2. * act.toss)
    } else {
        0.
    }
}
pub(super) fn operator(m: &mut Mesh, p: &Player, gait: &Gait, act: Act) {
    let look = Look {
        // Negative turns the whole figure to polished gold.
        hurt: if light::gilded(p) { -1. } else { act.hurt },
        rim: 1.,
        dark: if p.dead > 0 { 0.4 } else { 0. },
        glow: if p.dead > 0 { 0.05 } else { 1. },
        ..Look::of(match p.role.level() {
            Some(level) => (stages::show(level).tint)(p.role),
            None => tone(p.team),
        })
    };
    let size = size_of(p);
    let t = act.t;
    let mut root = match &act.star {
        Some((_, root)) => root.grow(size),
        None => Pose::stand(
            p.p,
            p.height,
            act.bell.map_or(p.dir, |_| moves::swing(act.t)),
        )
        .grow(size),
    };
    let crawl = p.down > 0 && p.dead == 0;
    if p.dead > 0 {
        // Topple about the feet, away from the impact.
        let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
        let seconds = match p.hit_weapon {
            KETTLEBELL => 0.22,
            FACT => 0.31,
            LOBSTER => 0.26,
            _ => 0.46,
        };
        let u = (age / seconds).min(1.);
        if p.hit_weapon == KETTLEBELL {
            root.o[1] += 1.4 * (std::f32::consts::PI * u).sin();
        }
        if p.hit_weapon == LOBSTER {
            root.z = times(root.z, 1. - 0.63 * u);
        }
        if cut_of(p).is_none() {
            root = topple(root, p, u * u * std::f32::consts::FRAC_PI_2);
        }
    } else {
        let low = if gait.feet().is_some() {
            gait.low
        } else {
            f32::from(u8::from(crawl))
        };
        root = laid(root, low);
    }
    let level = p.role.level();
    let cut = cut_of(p);
    let fell = gait.fall.as_ref().filter(|_| p.dead > 0);
    let (pose, elbows) = match fell {
        Some(f) => {
            let (world, pose, elbows) = fallen(f, size);
            root = world;
            (pose, Some(elbows))
        }
        None => (bones(p, gait, &act, size, cut), None),
    };
    let Bones {
        body,
        head,
        legs: steps,
        hands,
        gun,
    } = pose;
    let Pieces {
        head: top,
        torso,
        arms,
        legs,
        shins,
    } = cut.map_or(Pieces::whole(root), |c| Pieces::carve(root, p, c, size));
    let sculpted = level.is_none() && p.role != Role::Comrade;
    let placed = |root: Pose, pose: Pose, side: f32| {
        let mut at = root.of(pose);
        if p.role == Role::Comrade || sculpted {
            at.y = times(at.y, side);
        }
        at
    };
    let mut part = |root: Pose, model, pose: Pose, side: f32, bend: [[f32; 4]; 2]| {
        let mut at = root.of(pose);
        let look = Look { bend, ..look };
        let bare = !matches!(
            model,
            Model::BODY
                | Model::HEAD
                | Model::THIGH
                | Model::SHIN
                | Model::FOOT
                | Model::ARM
                | Model::FORE
                | Model::JET
        );
        if p.role == Role::Comrade && !bare {
            at.y = times(at.y, side);
            comrade::wear(m, p.id, model, &at, look, act.star.is_some());
        } else if sculpted && !bare && model != Model::JET {
            // One sculpt serves both sides.
            at.y = times(at.y, side);
            heroes::wear(m, p, model, &at, &act, look);
        } else {
            m.model(model, at, look);
        }
    };
    part(torso, Model::BODY, body, 1., [[0.; 4]; 2]);
    if level.is_none_or(|l| (stages::show(l).helmet)(p.role)) {
        // Closer to life than the sculpts, which have the big heads of figurines.
        let grown = if level.is_none() { 0.68 } else { 1. };
        part(top, Model::HEAD, head.grow(grown), 1., [[0.; 4]; 2]);
    }

    for (i, s) in [(0, -1.), (1, 1.)] {
        let ([hip, knee, ankle], front, foot) = steps[i];
        let (hint, shin) = (plus(front, [0., 0., 0.25]), shins[i]);
        let (upper, lower) = (Pose::bone(hip, knee, hint), Pose::bone(knee, ankle, front));
        // Two parts that a chainsaw left in different places no longer meet.
        let (above, below) = if cut == Some(3) {
            ([0.; 4], [0.; 4])
        } else {
            let (a, b) = (placed(legs, upper, s), placed(shin, lower, s));
            (joint::meet(&a, &b, 0.4), joint::meet(&b, &a, 0.))
        };
        part(legs, Model::THIGH, upper, s, [[0.; 4], above]);
        part(shin, Model::SHIN, lower, s, [below, [0.; 4]]);
        part(shin, Model::FOOT, foot, s, [[0.; 4]; 2]);
    }
    let toss = tossed(p, &act);
    let armed = p.role.figure().gun
        && act.bell.is_none()
        && !(p.hero == LION && p.act > 0 && p.slot == CHAINSAW);
    let held = arms[0].of(gun);
    for (s, hand, arm) in [(1., hands[0], arms[0]), (-1., hands[1], arms[1])] {
        let shoulder = body.point(shoulder(s));
        let (upper, lower) = if act.bell.is_some() {
            let elbow = plus(times(plus(shoulder, hand), 0.5), [0., s * 0.14, -0.13]);
            let stretch = |a, b, len| {
                let mut bone = Pose::bone(a, b, [0., 0., 1.]);
                let v = less(b, a);
                bone.x = times(bone.x, dot(v, v).sqrt() / len);
                bone
            };
            (stretch(shoulder, elbow, 0.31), stretch(elbow, hand, 0.33))
        } else {
            let (elbow, hand) = match elbows {
                Some(at) => {
                    let out = less(at[usize::from(s > 0.)], times(plus(shoulder, hand), 0.5));
                    bend(shoulder, hand, 0.31, 0.33, plus(out, times(body.x, -0.03)))
                }
                None => crook(shoulder, hand, s),
            };
            (
                Pose::bone(shoulder, elbow, [0.1, s * 0.7, 0.75]),
                Pose::bone(elbow, hand, [0.2, s * 0.5, 0.8]),
            )
        };
        let (a, b) = (placed(arm, upper, s), placed(arm, lower, s));
        let (above, below) = (joint::meet(&a, &b, 0.31), joint::meet(&b, &a, 0.));
        part(arm, Model::ARM, upper, s, [[0.; 4], above]);
        part(arm, Model::FORE, lower, s, [below, [0.; 4]]);
    }
    if p.flying || p.height > 0. && !on_roof(p.height) && !p.chute {
        for s in [-1., 1.] {
            part(
                torso,
                Model::JET,
                body.of(Pose::at(-0.43, s * 0.17, 0.42)),
                1.,
                [[0.; 4]; 2],
            );
        }
    }
    if armed {
        let close = act.star.is_some();
        match p.slot {
            2 | 3 if effects::issued(m, &held, p) => {}
            CHAINSAW => {
                let running = act.kick > 0. || close;
                heroes::chainsaw(m, &held, act.t, running, p.hero == LION, look, close);
            }
            FLAMER => {
                heroes::flamer(m, &held, act.t, look, close);
                heroes::tanks(m, &torso.of(body), look, close);
            }
            // The hand is empty until it takes out the next one.
            5 if toss > 0.05 => {}
            _ => m.model(equipped(p.slot), held, look),
        }
    }
    if let Some(cut) = cut {
        stumps(m, cut, &legs, &torso, &body, head.o);
    }
    if let Some(level) = level {
        let mut kit = Kit {
            m,
            root: torso,
            feet: if fell.is_some() {
                body.of(Pose::at(0., 0., -HIPS))
            } else {
                Pose::HOME
            },
            head,
            body,
            t,
            hurt: act.hurt > 0.3,
        };
        (stages::show(level).dress)(&mut kit, p);
    }
}
/// Which of the four ways a chainsaw took this body apart: head, waist, arms or legs.
pub(super) fn cut_of(p: &Player) -> Option<usize> {
    if p.dead > 0 && p.hit_weapon == BRAIN && !p.tough() {
        return Some(0);
    }
    let sawn = p.dead > 0 && matches!(p.hit_weapon, SAW | AFUERA) && !p.tough();
    sawn.then(|| {
        let n = (p.id + p.deaths) as usize % 4;
        // A stage's own creatures wear their heads and arms as costume.
        if matches!(p.role, Role::Minion(_)) {
            n | 1
        } else {
            n
        }
    })
}
/// Where each piece of a body belongs. They share one place until something cuts them.
struct Pieces {
    head: Pose,
    torso: Pose,
    arms: [Pose; 2],
    legs: Pose,
    shins: [Pose; 2],
}
impl Pieces {
    fn whole(root: Pose) -> Self {
        Self {
            head: root,
            torso: root,
            arms: [root; 2],
            legs: root,
            shins: [root; 2],
        }
    }
    /// The blade goes in slowly, the piece comes off, then the rest gives way.
    fn carve(mut root: Pose, p: &Player, cut: usize, size: f32) -> Self {
        let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
        let along = pt(p.fall, 0.);
        let across = pt(V(-p.fall.1, p.fall.0), 0.);
        let at = if p.hit_weapon == BRAIN {
            0.
        } else {
            [0.75, 0.7, 0.35, 0.65][cut]
        };
        let still = root;
        if age < at + 0.4 {
            let shake = (age * 73.).sin() * 0.035;
            root.o = plus(root.o, times(across, shake));
        }
        let fall = |late: f32| {
            let u = ((age - late) / 0.46).clamp(0., 1.);
            u * u * std::f32::consts::FRAC_PI_2
        };
        // Legs left behind tip the other way.
        let back = |r: Pose, a: f32| spin(r, r.o, p.fall, -a, [0., 0.16 * a.sin(), 0.]);
        // How far something has dropped after `u` seconds, thrown up at `v`.
        let drop = |u: f32, v: f32, room: f32| (v * u - 4.9 * u * u).max(-room);
        let mut out;
        let u = (age - at).max(0.);
        match cut {
            0 => {
                let neck = root.point([0., 0., HIPS + 0.75]);
                let room = (HIPS + 0.6) * size;
                let go = u.min(0.95);
                let mut shift = times(along, go * 1.5);
                shift[1] = drop(u, if p.hit_weapon == BRAIN { 3.65 } else { 2.4 }, room);
                out = Self::whole(topple(root, p, fall(1.2)));
                out.head = spin(root, neck, p.fall, go * 8.6, shift);
            }
            1 => {
                let hip = root.point([0., 0., HIPS]);
                let tip = (u * 2.6).min(std::f32::consts::FRAC_PI_2);
                let mut shift = times(along, (u * 1.4).min(0.55));
                shift[1] = drop((u - 0.15).max(0.), 0., (HIPS - 0.3) * size);
                out = Self::whole(spin(root, hip, p.fall, tip, shift));
                let legs = back(root, fall(1.3));
                (out.legs, out.shins) = (legs, [legs; 2]);
            }
            2 => {
                out = Self::whole(topple(root, p, fall(1.2)));
                for (i, s) in [(0, 1.), (1, -1.)] {
                    let u = (age - at - 0.4 * i as f32).max(0.);
                    if u > 0. {
                        let joint = root.point([0., s * 0.34, HIPS + 0.55]);
                        let away = norm(less(root.point([0., s, 0.]), root.o));
                        let mut shift = times(away, u.min(0.7) * 1.1);
                        shift[1] = drop(u, 1., (HIPS + 0.4) * size);
                        out.arms[i] =
                            spin(root, joint, V(away[0], away[2]), u.min(0.7) * 2.24, shift);
                    }
                }
            }
            _ => {
                // Down onto what is left of the legs, then over.
                let mut low = root;
                // Lying down, the body rests on the ground again.
                low.o[1] += drop(u, 0., 0.42 * size) * (1. - fall(1.15).sin());
                out = Self::whole(topple(low, p, fall(1.15)));
                out.shins = [0.85, 1.].map(|late| back(still, fall(late)));
            }
        }
        out
    }
}
/// Turn a pose towards `d` about a point in the world, then move it.
fn spin(p: Pose, pivot: Pt, d: V, a: f32, shift: Pt) -> Pose {
    let (sin, cos) = a.sin_cos();
    let d = pt(d, 0.);
    let turn = |v: Pt| {
        let (along, up) = (dot(v, d), v[1]);
        let mut out = plus(v, times(d, along * (cos - 1.) + up * sin));
        out[1] = up * cos - along * sin;
        out
    };
    Pose {
        x: turn(p.x),
        y: turn(p.y),
        z: turn(p.z),
        o: plus(plus(pivot, turn(less(p.o, pivot))), shift),
    }
}
/// Raw ends where something used to be.
fn stumps(m: &mut Mesh, cut: usize, legs: &Pose, torso: &Pose, body: &Pose, neck: Pt) {
    const RED: u32 = 0xa30c14;
    const BONE: u32 = 0xeee2cc;
    let mut end = |root: &Pose, at: Pt, box_: Pt| {
        comrade::slab(m, root, at, box_, RED);
        comrade::slab(
            m,
            root,
            at,
            [box_[0] * 0.4, box_[1] * 0.35, box_[2] * 1.3],
            BONE,
        );
    };
    match cut {
        0 => end(torso, plus(neck, [0., 0., 0.03]), [0.13, 0.14, 0.05]),
        1 => {
            end(legs, [0., 0., HIPS + 0.03], [0.26, 0.34, 0.06]);
            end(torso, [0., 0., HIPS - 0.03], [0.26, 0.34, 0.06]);
        }
        2 => {
            for s in [-1., 1.] {
                end(torso, body.point([0., s * 0.29, 0.52]), [0.17, 0.08, 0.17]);
            }
        }
        _ => {
            for s in [-1., 1.] {
                end(legs, [0.02, s * 0.14, 0.44], [0.18, 0.17, 0.06]);
            }
        }
    }
}
/// For dressing up the usual fighter. Places are x forward, y to its right and z up,
/// in the space of the part they hang on. The fighter is about 2.1 tall before scaling.
pub(super) struct Kit<'a> {
    pub m: &'a mut Mesh,
    /// Feet, neck and hips.
    pub root: Pose,
    feet: Pose,
    pub head: Pose,
    pub body: Pose,

    /// Seconds, in the same steps as the animation.
    pub t: f32,
    pub hurt: bool,
}
impl Kit<'_> {
    /// A box that is `box_` deep, wide and high, centered on `at`.
    pub fn block(&mut self, pose: Pose, at: Pt, box_: Pt, k: u32) {
        let k = if self.hurt { 0xffffff } else { k };
        stages::slab(self.m, &self.root.of(pose), at, box_, k);
    }
    pub fn head(&mut self, at: Pt, box_: Pt, k: u32) {
        self.block(self.head, at, box_, k);
    }
    pub fn body(&mut self, at: Pt, box_: Pt, k: u32) {
        self.block(self.body, at, box_, k);
    }
    /// Measured from the ground between the feet.
    pub fn stand(&mut self, at: Pt, box_: Pt, k: u32) {
        self.block(self.feet, at, box_, k);
    }
    /// The same box, but shining.
    pub fn lamp(&mut self, pose: Pose, at: Pt, box_: Pt, k: u32) {
        let was = std::mem::replace(&mut self.m.2, Finish::Glow);
        self.block(pose, at, box_, k);
        self.m.2 = was;
    }
}
fn topple(root: Pose, p: &Player, a: f32) -> Pose {
    let (sin, cos) = a.sin_cos();
    let d = pt(p.fall, 0.);
    let turn = |v: Pt| {
        let (along, up) = (dot(v, d), v[1]);
        let mut out = plus(v, times(d, along * (cos - 1.) + up * sin));
        out[1] = up * cos - along * sin;
        out
    };
    Pose {
        x: turn(root.x),
        y: turn(root.y),
        z: turn(root.z),
        // A body is thicker than a point. Rest it on its back, not inside the ground.
        o: plus(root.o, [0., 0.32 * sin, 0.]),
    }
}
/// A square bar between two points anywhere.
fn rod(m: &mut Mesh, a: Pt, b: Pt, w: f32, k: u32) {
    let pose = Pose::bone(a, b, [0.3, 0.9, 0.31]);
    let corner = |i: usize, p: Pt| {
        let (y, x) = (i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        plus(p, times(plus(times(pose.y, x), times(pose.z, y)), w * 0.7))
    };
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.quad(
            [corner(i, a), corner(i, b), corner(j, b), corner(j, a)],
            k,
            1.,
        );
    }
}
/// A grenade pin, big enough to see from up here. It tumbles, then lies flat.
pub(super) fn pin(m: &mut Mesh, q: V, h: f32, spin: f32) {
    let steel = 0xe4ebf2;
    let (tip, roll) = if h > 0. {
        (spin * 0.8, spin * 0.5)
    } else {
        (0., 0.)
    };
    let pose = Pose::stand(q, h + 0.05, V(1., 0.).rot(spin))
        .pitch(tip)
        .roll(roll);
    m.ring(q, 0.05, 0.17, 0.09, DARK, 10);
    let at = |i: usize| {
        let (y, x) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
        pose.point([0.16 * x, 0.16 * y, 0.])
    };
    for i in 0..10 {
        rod(m, at(i), at(i + 1), 0.05, steel);
    }
    rod(
        m,
        pose.point([0.15, 0., 0.]),
        pose.point([0.46, 0., 0.]),
        0.055,
        GOLD,
    );
}
/// Tips of the jet nozzles, for flame particles.
pub(super) fn nozzles(p: &Player) -> [Pt; 2] {
    let root = Pose::stand(p.p, p.height, p.dir).grow(SIZE);
    [-1., 1.].map(|s| root.point([-0.45 - s * 0.07, s * 0.16, HIPS - 0.02]))
}
pub(super) fn pickup(m: &mut Mesh, d: &DropSite, t: f32) {
    let q = d.p;
    let c = PICK[d.kind];
    let angle = t * 1.24 + q.0;
    let f = V(1., 0.).rot(angle);
    let h = 0.7 + 0.08 * (t * 3. + q.0).sin();
    m.drum(q, 0.047, 0.048, 0.52, DARK, 24);
    m.ring(q, 0.105, 0.46, 0.045, c, 24);
    for i in 0..3 {
        let v = V(0.56, 0.).rot(angle + i as f32 * std::f32::consts::TAU / 3.);
        m.glow(|m| m.line(q + v, q + v.rot(0.49), 0.108, 0.07, c));
    }
    if d.kind == STAR_KIND {
        return star(m, q, h + 0.75, f);
    }
    if d.kind == BAG_KIND {
        return bag(m, q, c);
    }
    use Model::*;
    let mut draw = |model, q: V, h: f32, grow: f32| {
        m.model(model, Pose::stand(q, h, f).grow(grow * SUPPLY), Look::of(c));
    };
    if d.kind <= 4 {
        draw([ARMOR, FIRST, BOOST, RAPID, JETICON][d.kind], q, h, 1.);
    } else {
        let r = V(-f.1, f.0);
        draw(CASE, q, 0.35, 1.);
        match d.kind {
            6 | 7 => {
                for j in -1..=1 {
                    draw(
                        if d.kind == 6 { BULLET } else { SHELL },
                        q + f * (j as f32 * 0.245),
                        0.71,
                        1.,
                    )
                }
            }
            8 => draw(ROCKET, q, 0.68, 1.),
            11 => {
                let can = Pose::stand(q, 0.72, f).grow(SUPPLY);
                comrade::slab(m, &can, [0., 0., 0.2], [0.44, 0.24, 0.5], 0xd23a1c);
                comrade::slab(m, &can, [0., 0., 0.2], [0.3, 0.26, 0.1], 0xffd23c);
                comrade::slab(m, &can, [0.12, 0., 0.5], [0.12, 0.12, 0.12], DARK);
            }
            _ => {
                for s in [-1., 1.] {
                    draw(GRN, q + f * (0.23 * s) + r * 0.03, 0.72, 1.7);
                }
            }
        }
    }
}
/// A dropped duffel with a gun across it. It lies still, unlike the supplies.
fn bag(m: &mut Mesh, q: V, c: u32) {
    let f = V(1., 0.).rot(q.0 * 2.3 + q.1);
    let side = V(-f.1, f.0);
    m.oriented(pt(q, 0.25), [0.86, 0.4, 0.44], 0x5b6443, f);
    m.oriented(pt(q, 0.48), [0.74, 0.08, 0.3], 0x474e35, f);
    for s in [-1., 1.] {
        m.oriented(pt(q + f * (0.24 * s), 0.27), [0.07, 0.46, 0.48], DARK, f);
        m.oriented(pt(q + f * (0.44 * s), 0.25), [0.05, 0.3, 0.32], 0x474e35, f);
    }
    m.model(
        Model::MG,
        Pose::stand(q - f * 0.4 + side * 0.06, 0.6, f.rot(0.3)).grow(0.8),
        Look::of(c),
    );
}
/// A faceted five-pointed star, upright and facing `f`.
fn star(m: &mut Mesh, p: V, h: f32, f: V) {
    let side = V(-f.1, f.0);
    let rim: [Pt; 10] = std::array::from_fn(|i| {
        let a = i as f32 * std::f32::consts::PI / 5.;
        let r = if i % 2 == 0 { 0.7 } else { 0.3 };
        pt(p + side * (a.sin() * r), h + a.cos() * r)
    });
    for s in [-1., 1.] {
        let apex = pt(p + f * (0.2 * s), h);
        for i in 0..10 {
            m.tri(apex, rim[i], rim[(i + 1) % 10], GOLD, 1.);
        }
    }
}
fn equipped(slot: u8) -> Model {
    match slot {
        2 => Model::MG,
        3 => Model::SG,
        4 => Model::RKT,
        5 => Model::GRN,
        _ => Model::RAD,
    }
}
#[test]
fn baked_models_fill_the_buffer_with_unit_normals() {
    let total: i32 = RANGES.iter().map(|r| r.1).sum();
    assert_eq!(DATA.len(), total as usize * 20);
    let mut next = 0;
    for (at, n) in RANGES {
        assert_eq!((at, n % 3), (next, 0));
        assert!(n > 0);
        next += n;
    }
    for v in DATA.chunks_exact(20) {
        let n: f32 = v[12..15].iter().map(|&b| (b as i8 as f32).powi(2)).sum();
        assert!((n.sqrt() / 127. - 1.).abs() < 0.02);
    }
}
#[test]
fn limbs_keep_their_length_and_stay_attached() {
    let a = [0., 0., 1.];
    for b in [[0.3, 0.1, 0.4], [0., 0., 0.98], [3., 0., 0.]] {
        let (mid, end) = bend(a, b, 0.4, 0.35, [1., 0., 0.]);
        let len = |p: Pt, q: Pt| dot(less(p, q), less(p, q)).sqrt();
        assert!((len(a, mid) - 0.4).abs() < 1e-3);
        assert!((len(mid, end) - 0.35).abs() < 1e-3);
        assert!(mid[0] >= 0., "joints bend towards the pole");
    }
}
#[test]
fn fighters_stand_on_the_ground_in_every_state() {
    let mut p = Player {
        id: 3,
        dir: V(0.6, 0.8),
        fall: V(1., 0.),
        slot: 2,
        hp: 100,
        ..Default::default()
    };
    let atelier = clay::Atelier::new(heroes::CLAY);
    let check = |p: &Player, low: f32, high: f32| {
        let mut m = Mesh::default();
        let mut gait = Gait::default();
        gait.follow(p, size_of(p), 1., &[]);
        operator(
            &mut m,
            p,
            &gait,
            Act {
                t: 1.,
                kick: 0.,
                hurt: 0.,
                ..Default::default()
            },
        );
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in &m.1 {
            let sculpt;
            let shape = if i.clay > 0 {
                let (who, part, detail) = heroes::unclay(i.clay as usize - 1);
                sculpt = atelier.part(who, part, detail);
                &sculpt[..]
            } else {
                let (at, n) = range(i.model);
                &DATA[at as usize * 20..(at + n) as usize * 20]
            };
            for v in shape.chunks_exact(20) {
                let c = |k: usize| f32::from_le_bytes(v[k * 4..k * 4 + 4].try_into().unwrap());
                let y = (0..3).map(|k| i.data[4 + k] * c(k)).sum::<f32>() + i.data[7];
                assert!(y.is_finite());
                lo = lo.min(y);
                hi = hi.max(y);
            }
        }
        assert!(lo > low && lo < 0.2, "lowest point {lo}");
        assert!(hi < high, "highest point {hi}");
    };
    check(&p, -0.06, 2.1);
    p.down = 5;
    check(&p, -0.15, 1.1);
    p.down = 0;
    p.dead = 1;
    check(&p, -0.25, 1.3);
    p.hit_weapon = SAW;
    for id in 0..4 {
        p.id = id;
        p.dead = RESPAWN;
        check(&p, -0.1, 2.1);
        p.dead = 1;
        check(&p, -0.3, 1.5);
    }
}
#[test]
fn the_dead_fall_onto_the_ground_and_stay_whole() {
    for (id, weapon, speed) in [(3, 2, 0.), (4, 3, 0.), (5, 2, 9.), (6, KETTLEBELL, 4.)] {
        let mut gait = Gait::default();
        let mut p = Player {
            id,
            dir: V(0.6, 0.8),
            fall: V(1., 0.),
            slot: 2,
            hp: 100,
            ..Default::default()
        };
        for i in 0..240 {
            let t = i as f32 / 60.;
            if t < 1. {
                p.p.0 = speed * t;
            } else {
                (p.dead, p.hit_weapon) = (RESPAWN - (i - 60) / 4, weapon);
            }
            gait.follow(&p, size_of(&p), 5. + t, &[]);
            let mut m = Mesh::default();
            operator(&mut m, &p, &gait, Act::default());
            for part in &m.1 {
                let at = [part.data[3], part.data[7], part.data[11]];
                let far = (V(at[0], at[2]) - p.p).len();
                assert!(
                    at[1] > -0.06 && at[1] < 3.4 && far < 4.2,
                    "{weapon}: {at:?}"
                );
                assert!(t < 3.5 || at[1] < 0.75, "{weapon} still stands: {at:?}");
            }
        }
        let fall = gait.fall.as_ref().unwrap();
        assert!(fall.doll.asleep());
    }
}
