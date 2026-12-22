use super::*;
include!(concat!(env!("OUT_DIR"), "/models.rs"));
pub(super) static DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/models.bin"));
/// First vertex and vertex count in the baked buffer.
pub(super) fn range(m: Model) -> (i32, i32) {
    RANGES[m as usize]
}
/// Three axes and an origin. Models are Z up, +X forward.
#[derive(Clone, Copy)]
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
    /// A bone from `a` to `b` with its front towards `front`.
    fn bone(a: Pt, b: Pt, front: Pt) -> Self {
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
/// light, darkness, glow and cutaway.
pub(super) struct Instance {
    pub model: Model,
    pub data: [f32; 20],
}
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub accent: u32,
    pub hurt: f32,
    pub rim: f32,
    pub dark: f32,
    pub glow: f32,
    pub cut: bool,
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
        }
    }
}
impl Mesh {
    pub fn model(&mut self, model: Model, p: Pose, l: Look) {
        let k = |shift: u32| ((l.accent >> shift) & 255) as f32 / 255.;
        let row = |i: usize| [p.x[i], p.y[i], p.z[i], p.o[i]];
        let mut data = [0.; 20];
        for i in 0..3 {
            data[i * 4..i * 4 + 4].copy_from_slice(&row(i));
        }
        data[12..].copy_from_slice(&[
            k(16),
            k(8),
            k(0),
            l.hurt,
            l.rim,
            l.dark,
            l.glow,
            f32::from(u8::from(l.cut)),
        ]);
        self.1.push(Instance { model, data });
    }
}
pub(super) fn tree(m: &mut Mesh, q: V, size: f32) {
    let f = V(1., 0.).rot(q.0 * 1.7 + q.1);
    m.model(
        Model::TREE,
        Pose::stand(q, 0., f).grow(size),
        Look::of(0xffffff),
    );
}
/// How a fighter moved lately, so feet match the ground they cover.
#[derive(Clone, Copy, Default)]
pub(super) struct Gait {
    pub id: u32,
    at: V,
    speed: V,
    phase: f32,
    /// The pose on show. It changes twelve times a second, like stop-motion.
    held: (V, f32),
    frame: i32,
    seen: f32,
}
const POSES: f32 = 12.;
impl Gait {
    pub fn follow(&mut self, p: &Player, t: f32) {
        let dt = t - self.seen;
        if self.id != p.id || !(0. ..0.5).contains(&dt) || (p.p - self.at).len() > 3. {
            *self = Self {
                id: p.id,
                at: p.p,
                seen: t,
                ..Self::default()
            };
        } else if dt > 0.001 {
            let step = p.p - self.at;
            self.speed = self.speed + (step * (1. / dt) - self.speed) * (dt * 12.).min(1.);
            self.phase += step.len() * 2.9;
            self.at = p.p;
            self.seen = t;
        }
        let frame = (t * POSES + p.id as f32 * 0.37) as i32;
        if frame != self.frame {
            self.frame = frame;
            self.held = (self.speed, self.phase);
        }
    }
}
/// Height of the hips over the ground, before scaling.
const HIPS: f32 = 0.87;
/// Overall size of a fighter. It makes them two units tall, the same as the
/// people in every arena and a little taller than a car.
const SIZE: f32 = 0.92;
/// Supplies are small enough to have been carried here.
const SUPPLY: f32 = 0.7;
pub(super) struct Act {
    pub t: f32,
    pub kick: f32,
    pub hurt: f32,
}
pub(super) fn operator(m: &mut Mesh, p: &Player, gait: &Gait, act: Act) {
    let look = Look {
        // Negative turns the whole figure to polished gold.
        hurt: if light::gilded(p) { -1. } else { act.hurt },
        rim: 1.,
        dark: if p.dead > 0 { 0.4 } else { 0. },
        glow: if p.dead > 0 { 0.05 } else { 1. },
        ..Look::of(match p.role {
            Role::DjMarx => 0xd01028,
            Role::HatchetLady => 0x9fd8c8,
            _ => TEAM[p.team],
        })
    };
    let size = SIZE * p.role.tall() / Role::Soldier.tall();
    let crawl = p.down > 0 && p.dead == 0;
    let t = (act.t * POSES).floor() / POSES;
    let mut root = Pose::stand(p.p, p.height, p.dir).grow(size);
    if p.dead > 0 {
        // Topple about the feet, away from the impact.
        let age = (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32;
        let u = (age / 0.46).min(1.);
        root = topple(root, p, u * u * std::f32::consts::FRAC_PI_2);
    } else if crawl {
        root = root.of(Pose::at(-0.95, 0., 0.24).pitch(1.45));
    }
    let (speed, phase) = gait.held;
    let side = V(-p.dir.1, p.dir.0);
    let go = V(speed.dot(p.dir), speed.dot(side));
    let pace = (go.len() / 6.).min(1.);
    let way = if go.len() > 0.2 { go.unit() } else { V(1., 0.) };
    let airborne = p.height > 0. && !on_roof(p.height) || p.chute;
    let breath = (t * 2.6 + p.id as f32).sin() * 0.012;
    let bounce = if airborne || crawl {
        0.
    } else {
        phase.cos().abs() * 0.05 * pace
    };
    let hips = [0., 0., HIPS - 0.035 * pace + bounce];
    // The torso leans into the run and turns side-on behind the weapon.
    let lean = if crawl { 0. } else { 0.07 + 0.2 * pace * way.0 };
    let body = Pose {
        o: hips,
        ..Pose::HOME
    }
    .yaw(if crawl { 0. } else { 0.42 } + 0.09 * phase.sin() * pace)
    .pitch(lean)
    .roll(-0.12 * pace * way.1);
    let mut part = |model, pose: Pose| m.model(model, root.of(pose), look);
    part(Model::BODY, body);
    let neck = body.point([0.01, 0., 0.7 + breath]);
    let nod = if crawl {
        -1.0
    } else if p.dead > 0 {
        0.35
    } else {
        0.06 + 0.05 * pace
    };
    let head = Pose {
        o: neck,
        ..Pose::HOME
    }
    .pitch(nod);
    if p.role == Role::Soldier {
        part(Model::HEAD, head);
    }

    for (i, s) in [(0., -1.), (1., 1.)] {
        let swing = phase + i * std::f32::consts::PI;
        let (reach, lift) = if airborne {
            (-0.12 - 0.1 * i, 0.16 + 0.1 * i)
        } else if crawl {
            (0., 0.05 * (phase + i * 3.).sin())
        } else {
            (swing.sin() * 0.4 * pace, swing.cos().max(0.) * 0.24 * pace)
        };
        let hip = [0., s * 0.125, hips[2]];
        let stance = if pace < 0.1 { 0.07 * s } else { 0. };
        let foot = [
            way.0 * reach + stance,
            s * 0.155 + way.1 * reach * 0.8,
            0.108 + lift,
        ];
        let (knee, ankle) = bend(hip, foot, 0.4, 0.4, [1., s * 0.18, 0.1]);
        part(Model::THIGH, Pose::bone(hip, knee, [1., 0., 0.35]));
        part(Model::SHIN, Pose::bone(knee, ankle, [1., 0., 0.1]));
        let tip = if airborne || crawl {
            0.7
        } else {
            (-swing.cos()).max(0.) * 0.15 * pace + lift * 1.7
        };
        part(
            Model::FOOT,
            Pose {
                o: ankle,
                ..Pose::HOME
            }
            .yaw(s * 0.14)
            .pitch(tip),
        );
    }
    // Hands follow the weapon, so every gun is held where it should be.
    let loading = if p.load > 0 {
        0.75 + 0.25 * (t * 9.).sin()
    } else {
        0.
    };
    let (gun, hold) = match p.slot {
        4 => (Pose::at(-0.06, 0.29, 1.44), [0.42, 0., -0.12]),
        5 | 6 => (Pose::at(0.36, 0.2, 1.16), [-0.02, -0.12, -0.04]),
        3 => (Pose::at(0.16, 0.17, 1.24), [0.56, 0., -0.08]),
        _ => (Pose::at(0.16, 0.17, 1.24), [0.5, 0., -0.07]),
    };
    let mut gun = gun;
    gun.o[0] -= act.kick * 0.1;
    gun.o[2] += hips[2] - HIPS + breath;
    let mut gun = gun.pitch(loading * 0.5 - act.kick * 0.09);
    let mut grips = [[0.04, 0., -0.14], hold];
    if crawl {
        // Drag forward on the elbows, one arm at a time.
        gun = Pose::at(0.1, 0.62, 1.28).pitch(-1.45);
        let pull = phase.sin() * 0.16;
        grips = [
            gun_free(gun, [0.2, 0.36, 1.62 + pull]),
            gun_free(gun, [0.2, -0.36, 1.62 - pull]),
        ];
    } else if p.dead > 0 {
        // Clutched along the body, so it does not sink into the ground.
        gun = Pose::at(0.2, 0.08, 0.95).pitch(-1.4);
    }
    let armed = p.role == Role::Soldier;
    if armed {
        part(equipped(p.slot), gun);
    }
    if p.load > 0 && !crawl {
        grips[1][2] -= 0.12 + 0.1 * (t * 9.).sin();
        grips[1][0] -= 0.14;
    }
    for (s, grip) in [(1., grips[0]), (-1., grips[1])] {
        let shoulder = body.point([-0.02, s * 0.335, 0.555]);
        let (elbow, hand) = bend(
            shoulder,
            gun.point(grip),
            0.31,
            0.33,
            [-0.25, s * 0.75, -0.8],
        );
        part(
            Model::ARM,
            Pose::bone(shoulder, elbow, [0.1, s * 0.7, 0.75]),
        );
        part(Model::FORE, Pose::bone(elbow, hand, [0.2, s * 0.5, 0.8]));
    }
    if p.flying || airborne && !p.chute {
        for s in [-1., 1.] {
            part(Model::JET, body.of(Pose::at(-0.43, s * 0.17, 0.42)));
        }
    }
    let mut block = |pose: Pose, at: Pt, box_: Pt, k: u32| {
        let q = root.of(pose).point(at);
        m.oriented(
            q,
            [box_[0] * size, box_[2] * size, box_[1] * size],
            k,
            p.dir,
        );
    };
    match p.role {
        Role::DjMarx => {
            const HAIR: u32 = 0xd9d6cf;
            const SKIN: u32 = 0xc98d68;
            const BLACK: u32 = 0x15161c;
            // Face, mane and beard, then the sunglasses and headphones.
            block(head, [0.02, 0., 0.14], [0.26, 0.28, 0.34], SKIN);
            block(head, [-0.06, 0., 0.36], [0.36, 0.44, 0.16], HAIR);
            block(head, [-0.13, 0., 0.16], [0.22, 0.54, 0.38], HAIR);
            block(head, [0.12, 0., 0.0], [0.16, 0.4, 0.14], HAIR);
            block(head, [0.14, 0., -0.12], [0.15, 0.32, 0.16], HAIR);
            block(head, [0.15, 0., -0.23], [0.12, 0.2, 0.1], HAIR);
            block(head, [0.17, 0., 0.13], [0.06, 0.08, 0.08], SKIN);
            block(head, [0.16, 0., 0.2], [0.05, 0.32, 0.08], BLACK);
            block(head, [-0.04, 0., 0.47], [0.09, 0.6, 0.06], BLACK);
            for s in [-1., 1.] {
                block(head, [-0.04, s * 0.29, 0.36], [0.09, 0.06, 0.24], BLACK);
                block(head, [-0.04, s * 0.31, 0.2], [0.2, 0.09, 0.22], 0xffcf30);
            }
        }
        Role::HatchetLady => {
            // Where the head should be.
            block(head, [0., 0., -0.02], [0.13, 0.13, 0.08], 0x7a1420);
            // Raised high, so nobody misses it.
            let up = Pose::at(0.3, 0.46, 1.5 + 0.12 * (t * 6.).sin());
            block(up, [0., 0., 0.], [0.07, 0.07, 1.], 0x6b4526);
            block(up, [0.17, 0., 0.36], [0.36, 0.06, 0.3], 0xd7dee2);
            block(up, [0.36, 0., 0.36], [0.06, 0.065, 0.38], 0xc01525);
            // A long skirt.
            block(Pose::HOME, [0., 0., 0.62], [0.36, 0.42, 0.42], 0x5b7f78);
            block(Pose::HOME, [-0.02, 0., 0.3], [0.5, 0.58, 0.34], 0x4d6e68);
        }
        _ => {}
    }
}
/// A stack of speakers whose cones pump with the music.
pub(super) fn speaker(m: &mut Mesh, p: &Player, hurt: f32, t: f32) {
    let f = V(-0.6, 0.8);
    let shell = if hurt > 0.3 { 0xffffff } else { 0x1c1824 };
    let beat = (t * 7.).sin().max(0.) * 0.07;
    m.drum(p.p, 0.03, 0.05, 1.5, 0x2c2622, 24);
    for (y, wide) in [(0.65, 1.7), (1.75, 1.5), (2.75, 1.25)] {
        m.oriented(pt(p.p, y), [1., 1.02, wide], shell, f);
        let front = p.p + f * 0.52;
        m.oriented(pt(front, y), [0.05, 0.8, wide * 0.82], 0x3a3145, f);
        m.glow(|m| {
            m.oriented(
                pt(front + f * (0.04 + beat), y),
                [0.08, 0.42 + beat, 0.42 + beat],
                0xff2f55,
                f,
            )
        });
    }
    m.glow(|m| m.ring(p.p, 0.09, 1.7 + beat * 4., 0.08, 0xff2f55, 40));
}
/// Turntables for the headliner.
pub(super) fn booth(m: &mut Mesh, t: f32) {
    let floor = roof_height(10);
    let q = V(0., -14.9 * SCALE);
    m.bx(pt(q, floor + 0.5), [4.6, 1., 1.1], 0x1c1824);
    m.glow(|m| {
        m.bx(
            pt(q + V(0., 0.57), floor + 0.55),
            [4.2, 0.5, 0.04],
            0xd01028,
        )
    });
    for x in [-1.3, 1.3] {
        let at = q + V(x, 0.);
        m.drum(at, floor + 1., 0.06, 0.46, 0x101014, 28);
        m.drum(at, floor + 1.06, 0.01, 0.17, 0xd01028, 16);
        let arm = V(0.3, 0.).rot(t * 4.);
        m.line(at, at + arm, floor + 1.09, 0.04, 0xe8e2d0);
    }
}
fn gun_free(gun: Pose, target: Pt) -> Pt {
    let d = less(target, gun.o);
    [dot(d, gun.x), dot(d, gun.y), dot(d, gun.z)]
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
    let check = |p: &Player, low: f32, high: f32| {
        let mut m = Mesh::default();
        let mut gait = Gait::default();
        gait.follow(p, 1.);
        operator(
            &mut m,
            p,
            &gait,
            Act {
                t: 1.,
                kick: 0.,
                hurt: 0.,
            },
        );
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in &m.1 {
            let (at, n) = range(i.model);
            for v in DATA[at as usize * 20..(at + n) as usize * 20].chunks_exact(20) {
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
}
