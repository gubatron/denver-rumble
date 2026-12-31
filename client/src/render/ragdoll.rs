use super::{Cover, Pt, V, plus, pt, roof_height};

/// Where a body's joints are in the world.
#[derive(Clone, Copy)]
pub(super) struct Joints {
    pub hips: [Pt; 2],
    pub knees: [Pt; 2],
    pub ankles: [Pt; 2],
    pub shoulders: [Pt; 2],
    pub elbows: [Pt; 2],
    pub hands: [Pt; 2],
    pub neck: Pt,
    pub crown: Pt,
}

pub(super) struct Blow {
    pub way: V,
    pub weapon: u8,
    pub seed: u32,
}

fn mul(a: Pt, k: f32) -> Pt {
    a.map(|x| x * k)
}
fn sub(a: Pt, b: Pt) -> Pt {
    plus(a, mul(b, -1.))
}
fn dot(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: Pt) -> f32 {
    dot(a, a).sqrt()
}
fn unit(a: Pt) -> Pt {
    mul(a, len(a).max(1e-6).recip())
}
fn mid(a: Pt, b: Pt) -> Pt {
    mul(plus(a, b), 0.5)
}
const H: f32 = 1. / 90.;
const REST: u8 = 140;
const Y: Pt = [0., 1., 0.];

#[derive(Clone, Copy)]
struct Mass {
    p: Pt,
    old: Pt,
    r: f32,
}
impl Mass {
    fn new(p: Pt, v: Pt, r: f32) -> Self {
        Self {
            p,
            old: sub(p, mul(v, H)),
            r,
        }
    }
    fn advance(&mut self, floor: f32, gravity: f32, drag: f32) {
        let mut v = mul(sub(self.p, self.old), drag);
        if self.p[1] <= floor + self.r + 0.001 {
            v = mul(v, 0.33);
        }
        self.old = self.p;
        self.p = plus(self.p, v);
        self.p[1] -= gravity;
    }
}

struct Limb {
    joint: Mass,
    end: Mass,
    upper: f32,
    lower: f32,
}

pub(super) struct Ragdoll {
    pose: Joints,
    chest: Pt,
    side: Pt,
    origin: Pt,
    way: Pt,
    pelvis: Mass,
    shoulder: Mass,
    limbs: [Limb; 4],
    head: Mass,
    neck_len: f32,
    size: f32,
    floor: f32,
    tick: u8,
    carry: f32,
    sin: f32,
    cos: f32,
    /// Sine and cosine of the turn that lays the trunk flat.
    flat: V,
}

impl Ragdoll {
    pub fn new(at: &Joints, front: Pt, size: f32, speed: V, blow: Blow, floor: f32) -> Self {
        let noise = |i: u32| {
            let n = blow.seed.wrapping_add(i).wrapping_mul(2654435769);
            (n >> 16) as f32 / 32768. - 1.
        };
        let facing = V(front[0], front[2]).unit();
        let hit = if blow.way.len() > 0.1 {
            blow.way
        } else {
            facing * (-1.)
        };
        let push = match blow.weapon {
            3 => 3.5,
            4 | 5 => 2.,
            6 | 8 | 13 => 1.3,
            _ => 0.85,
        };
        let along = if hit.dot(facing) < 0. { -1. } else { 1. };
        let way = pt(
            (hit + facing * (1.65 * along)).unit().rot(0.10 * noise(0)),
            0.,
        );
        // Whoever lies on the ground already only has to settle.
        let trunk = unit(sub(at.neck, mid(at.hips[0], at.hips[1])));
        let way = if trunk[1] < 0.6 {
            unit([trunk[0], 0., trunk[2]])
        } else {
            way
        };
        let flat = V(trunk[1].max(0.), dot(trunk, way)).unit();
        let drift = pt(speed + hit * (push * (1. + 0.09 * noise(1))), 0.);
        let origin = mid(at.hips[0], at.hips[1]);
        // Two virtual masses carry the rigid trunk. Their difference is
        // the tilt axis, independent of any lean already in the pose.
        let spin = mul(way, (1.13 + 0.12 * noise(2)) * size);
        let pelvis = Mass::new(origin, sub(drift, spin), 0.17 * size);
        let shoulder = Mass::new(
            plus(origin, mul(Y, 0.56 * size)),
            plus(drift, spin),
            0.17 * size,
        );
        let side = unit(sub(at.shoulders[1], at.shoulders[0]));
        let limbs = std::array::from_fn(|i| {
            let s = i % 2;
            let (a, b, c) = if i < 2 {
                (at.hips[s], at.knees[s], at.ankles[s])
            } else {
                (at.shoulders[s], at.elbows[s], at.hands[s])
            };
            let out = mul(side, if s == 0 { -1. } else { 1. });
            let kick = mul(out, size * (0.65 + 0.4 * noise(i as u32 + 3)));
            let v = if i < 2 {
                plus(pt(speed, 0.), mul(front, 1.2 * size))
            } else {
                plus(drift, spin)
            };
            Limb {
                joint: Mass::new(b, plus(v, kick), 0.105 * size),
                end: Mass::new(c, plus(pt(speed, 0.), kick), 0.095 * size),
                upper: len(sub(b, a)),
                lower: len(sub(c, b)),
            }
        });
        Self {
            pose: *at,
            chest: front,
            side,
            origin,
            way,
            pelvis,
            shoulder,
            limbs,
            head: Mass::new(at.crown, plus(drift, spin), 0.18 * size),
            neck_len: len(sub(at.crown, at.neck)),
            size,
            floor,
            tick: 0,
            carry: 0.,
            sin: 0.,
            cos: 1.,
            flat,
        }
    }

    fn rotate(&self, v: Pt) -> Pt {
        let x = dot(self.way, v);
        let mut p = plus(v, mul(self.way, (self.cos - 1.) * x + self.sin * v[1]));
        p[1] = self.cos * v[1] - self.sin * x;
        p
    }
    fn world(&self, p: Pt) -> Pt {
        plus(self.pelvis.p, self.rotate(sub(p, self.origin)))
    }
    pub fn joints(&self) -> Joints {
        let [a, b, c, d] = &self.limbs;
        Joints {
            hips: self.pose.hips.map(|p| self.world(p)),
            shoulders: self.pose.shoulders.map(|p| self.world(p)),
            neck: self.world(self.pose.neck),
            crown: self.head.p,
            knees: [a.joint.p, b.joint.p],
            ankles: [a.end.p, b.end.p],
            elbows: [c.joint.p, d.joint.p],
            hands: [c.end.p, d.end.p],
        }
    }
    pub fn front(&self) -> Pt {
        self.rotate(self.chest)
    }
    /// The ground gave way.
    pub fn sink(&mut self, floor: f32) {
        self.floor = floor;
        self.tick = self.tick.min(40);
    }
    pub fn asleep(&self) -> bool {
        self.tick >= REST
    }
    pub fn step(&mut self, dt: f32, walls: &[Cover]) {
        if self.asleep() {
            return;
        }
        self.carry += dt;
        while self.carry + 1e-6 >= H && !self.asleep() {
            self.carry -= H;
            // In the air there is nothing to come to rest on.
            let low = self.pelvis.p[1].min(self.shoulder.p[1]);
            if self.tick < 40 || low < self.floor + 0.7 * self.size {
                self.tick += 1;
            }
            self.solve(walls);
        }
    }

    fn solve(&mut self, walls: &[Cover]) {
        let size = self.size;
        let floor = self.floor;
        let gravity = 10.5 * size * H * H;
        // The air hardly slows a long drop, only the first stumble on the ground.
        let high = self.pelvis.p[1].min(self.shoulder.p[1]) > floor + 1.1 * size;
        let drag = if high {
            0.993
        } else if self.tick < 55 {
            0.973
        } else {
            0.88
        };
        let brace = (1. - self.tick as f32 / 18.).max(0.);
        self.pelvis
            .advance(floor, gravity * (1. - 0.65 * brace), drag);
        self.shoulder
            .advance(floor, gravity * (1. - 0.65 * brace), drag);
        // Gravity turns the trunk about the hips once they meet the ground.
        let span = 0.56 * size;
        let d = sub(self.shoulder.p, self.pelvis.p);
        let x = dot(d, self.way);
        let y = d[1];
        // Once supported, keep the torque even when contact friction
        // has cancelled the differential velocity of the two masses.
        let supported = self.pelvis.p[1] < floor + 0.30 * size || self.tick > 48;
        let turn = if supported { 2.9 * H } else { 0. };
        let sin = self.sin + turn * self.cos;
        let cos = self.cos - turn * self.sin;
        let (x, y) = if x * cos < y * sin {
            (sin, cos)
        } else {
            (x, y)
        };
        let inv = (x * x + y * y).sqrt().max(1e-6).recip();
        let V(far, near) = self.flat;
        (self.sin, self.cos) = if x * near >= y * far {
            (far, near)
        } else {
            (x * inv, y * inv)
        };
        let half = mul(plus(mul(self.way, self.sin), mul(Y, self.cos)), span * 0.5);
        let mut center = mid(self.pelvis.p, self.shoulder.p);
        let prev = mid(self.pelvis.old, self.shoulder.old);
        let mut travel = sub(center, prev);
        travel[1] = 0.;
        center = sub(center, mul(travel, (len(travel) / H - 3.).max(0.) * 0.027));
        self.pelvis.p = sub(center, half);
        self.shoulder.p = plus(center, half);

        let mut j = self.joints();
        let mut lift = 0_f32;
        for p in j.hips.into_iter().chain(j.shoulders).chain([j.neck]) {
            lift = lift.max(floor + 0.17 * size - p[1]);
        }
        // Cull once before iterating the limb constraints.
        let mut near = [Cover(V(0., 0.), V(0., 0.), 0); 8];
        let mut count = 0;
        let mut shift = mul(Y, lift);
        for &wall @ Cover(c, h, k) in walls {
            if (center[0] - c.0).abs() > h.0 + 2. * size
                || (center[2] - c.1).abs() > h.1 + 2. * size
                || roof_height(k) <= floor
            {
                continue;
            }
            for p in j.hips.into_iter().chain(j.shoulders).chain([j.neck]) {
                shift = plus(shift, push_out(plus(p, shift), 0.17 * size, wall));
            }
            let head = plus(j.neck, mul(self.rotate(Y), self.neck_len));
            shift = plus(shift, push_out(plus(head, shift), self.head.r, wall));
            if count < near.len() {
                near[count] = wall;
            }
            count += 1;
        }
        let near = if count > near.len() {
            walls
        } else {
            &near[..count]
        };
        for m in [&mut self.pelvis, &mut self.shoulder] {
            m.p = plus(m.p, shift);
            for i in [0, 2] {
                if shift[i] != 0. {
                    m.old[i] = m.p[i];
                }
            }
            if lift > 0. {
                m.old = plus(m.p, mul(sub(m.old, m.p), 0.64));
                m.old[1] = m.p[1];
            }
        }
        j = self.joints();
        let up = self.rotate(Y);
        self.head.advance(floor, gravity * 0.89, drag);
        for _ in 0..4 {
            let v = sub(self.head.p, j.neck);
            let v = plus(v, mul(up, (0.81 * self.neck_len - dot(v, up)).max(0.)));
            self.head.p = plus(j.neck, mul(unit(v), self.neck_len));
            contact(&mut self.head, floor, near);
        }
        let side = self.rotate(self.side);
        let front = self.front();
        for (i, l) in self.limbs.iter_mut().enumerate() {
            let leg = i < 2;
            let s = i % 2;
            let root = if leg { j.hips[s] } else { j.shoulders[s] };
            let axis = if leg {
                mid(j.hips[0], j.hips[1])
            } else {
                mid(j.shoulders[0], j.shoulders[1])
            };
            let out = mul(side, if s == 0 { -1. } else { 1. });
            let pole = if leg { front } else { mul(front, -1.) };
            l.joint
                .advance(floor, gravity * if leg { 1. } else { 0.83 }, drag);
            l.end.advance(floor, gravity * 0.78, drag);
            if brace > 0. {
                let rest = if leg {
                    sub(self.pose.knees[s], self.pose.hips[s])
                } else {
                    sub(self.pose.elbows[s], self.pose.shoulders[s])
                };
                let target = plus(root, rest);
                l.joint.p = plus(l.joint.p, mul(sub(target, l.joint.p), brace * 0.016));
            }
            if leg {
                let v = sub(l.joint.p, root);
                let fold = (dot(v, up) + 0.6 * l.upper).max(0.);
                l.joint.p = plus(l.joint.p, mul(sub(mul(out, 0.35), up), fold * 0.18));
            }
            for pass in 0..12 {
                let b = &mut l.joint.p;
                let c = &mut l.end.p;
                *b = bone(root, *b, l.upper, floor + l.joint.r);
                *c = bone(*b, *c, l.lower, floor + l.end.r);
                // Hinge stops at a straight limb. Share correction with the free end.
                let bend = dot(sub(*b, mid(root, *c)), pole);
                if bend < 0.005 * size {
                    let fix = mul(pole, 0.8 * (0.005 * size - bend));
                    *b = plus(*b, fix);
                    *c = sub(*c, mul(fix, 0.5));
                }
                for p in [b, c] {
                    let gap = if leg { 0.09 } else { 0.27 };
                    *p = plus(*p, mul(out, (gap * size - dot(sub(*p, axis), out)).max(0.)));
                }
                contact(&mut l.joint, floor, near);
                contact(&mut l.end, floor, near);
                let good = |d: Pt, r: f32| (dot(d, d) - r * r).abs() < 0.002 * r * r;
                if good(sub(l.joint.p, root), l.upper)
                    && good(sub(l.end.p, l.joint.p), l.lower)
                    && dot(sub(l.joint.p, mid(root, l.end.p)), pole) >= 0.
                {
                    break;
                }
                if pass == 11 {
                    fit(&mut l.joint, root, l.upper, floor, near);
                    fit(&mut l.end, l.joint.p, l.lower, floor, near);
                }
            }
        }
    }
}
fn bone(root: Pt, p: Pt, length: f32, floor: f32) -> Pt {
    let d = mul(unit(sub(p, root)), length);
    if root[1] + d[1] >= floor {
        return plus(root, d);
    }
    let y = floor - root[1];
    let v = mul(
        unit([d[0], 0., d[2]]),
        (length * length - y * y).max(0.).sqrt(),
    );
    [root[0] + v[0], floor, root[2] + v[2]]
}
/// When pinned between wall and floor, slide along their intersection
/// to recover the remaining length without lifting the foot.
fn fit(m: &mut Mass, root: Pt, length: f32, floor: f32, walls: &[Cover]) {
    let target = bone(root, m.p, length, floor + m.r);
    m.p = target;
    contact(m, floor, walls);
    for (normal, tangent) in [(0, 2), (2, 0)] {
        if m.p[normal] != target[normal] {
            let v = sub(m.p, root);
            let reach = (length * length - v[normal] * v[normal] - v[1] * v[1])
                .max(0.)
                .sqrt();
            m.p[tangent] = root[tangent] + reach.copysign(v[tangent]);
            contact(m, floor, walls);
            break;
        }
    }
}
fn contact(m: &mut Mass, floor: f32, walls: &[Cover]) {
    m.p[1] = m.p[1].max(floor + m.r);
    for &wall in walls {
        m.p = plus(m.p, push_out(m.p, m.r, wall));
    }
}
fn push_out(p: Pt, r: f32, Cover(c, h, k): Cover) -> Pt {
    if p[1] >= roof_height(k) {
        return [0.; 3];
    }
    let x = p[0] - c.0;
    let z = p[2] - c.1;
    let dx = h.0 + r - x.abs();
    let dz = h.1 + r - z.abs();
    if dx <= 0. || dz <= 0. {
        [0.; 3]
    } else if dx < dz {
        [dx.copysign(x), 0., 0.]
    } else {
        [0., 0., dz.copysign(z)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(size: f32, seed: u32, weapon: u8, way: V, speed: V) -> Ragdoll {
        let pair = |x, y, z: f32| [-1., 1.].map(|s| mul([x, y, s * z], size));
        let pose = Joints {
            hips: pair(0., 0.87, 0.125),
            knees: pair(0.12, 0.49, 0.16),
            ankles: pair(0., 0.11, 0.155),
            shoulders: pair(0.04, 1.42, 0.335),
            elbows: pair(0.14, 1.13, 0.37),
            hands: pair(0.42, 1.23, 0.22),
            neck: mul([0.06, 1.55, 0.], size),
            crown: mul([0.08, 1.99, 0.], size),
        };
        Ragdoll::new(
            &pose,
            [1., 0., 0.],
            size,
            speed,
            Blow { way, weapon, seed },
            0.,
        )
    }
    #[test]
    fn falls_at_different_frame_rates() {
        for seed in 0..27 {
            for size in [1., 1.6, 3.] {
                let way = V(1., 0.).rot(seed as f32 * 2.4);
                let speed = V((seed % 4) as f32 * 2., 0.).rot(seed as f32);
                let mut reference = None;
                for hz in [30, 60, 144] {
                    let mut r = body(size, seed, seed as u8 % 9, way, speed);
                    let start = r.joints();
                    r.step(0., &[]);
                    assert_eq!(start.crown, r.joints().crown);
                    for _ in 0..(hz * 16 + 9) / 10 {
                        r.step(1. / hz as f32, &[]);
                        check(&r);
                    }
                    assert!(r.asleep());
                    let j = r.joints();
                    assert!(j.crown[1] < 0.45 * size, "{seed} {size} {:?}", j.crown);
                    let center = mid(r.pelvis.p, r.shoulder.p);
                    assert!(V(center[0], center[2]).len() < 2.05);
                    let rest = points(j);
                    assert_eq!(*reference.get_or_insert(rest), rest);
                    r.step(0.5, &[]);
                    assert_eq!(points(r.joints()), rest);
                }
            }
        }
    }
    fn points(j: Joints) -> [Pt; 14] {
        [
            j.hips,
            j.knees,
            j.ankles,
            j.shoulders,
            j.elbows,
            j.hands,
            [j.neck, j.crown],
        ]
        .as_flattened()
        .try_into()
        .unwrap()
    }
    fn check(r: &Ragdoll) {
        let j = r.joints();
        let size = r.size;
        for p in points(j) {
            assert!(p.into_iter().all(f32::is_finite) && p[1] >= r.floor + 0.09 * size);
        }
        assert!((len(r.front()) - 1.).abs() < 1e-4);
        assert!(len(sub(j.knees[0], j.knees[1])) >= 0.15 * size);
        let length = |a, b, expected: f32| {
            let ratio = len(sub(a, b)) / expected;
            assert!(
                (ratio - 1.).abs() < 0.03,
                "tick {} {a:?} to {b:?}: {ratio}",
                r.tick
            );
        };
        length(j.neck, j.crown, r.neck_len);
        assert!(dot(sub(j.crown, j.neck), r.rotate(Y)) > 0.65 * r.neck_len);
        for (i, l) in r.limbs.iter().enumerate() {
            let a = if i < 2 { j.hips[i] } else { j.shoulders[i - 2] };
            let b = l.joint.p;
            let c = l.end.p;
            length(a, b, l.upper);
            length(b, c, l.lower);
            if r.asleep() {
                let sign = if i < 2 { 1. } else { -1. };
                assert!(sign * dot(sub(b, mid(a, c)), r.front()) >= -1e-5);
            }
        }
        length(
            j.hips[0],
            j.shoulders[1],
            len(sub(r.pose.hips[0], r.pose.shoulders[1])),
        );
    }
    #[test]
    fn shotgun_stops_at_cover() {
        let wall = Cover(V(0.9, 0.), V(0.1, 10.), 3);
        let mut r = body(1., 0, 3, V(1., 0.), V(5., 0.));
        for _ in 0..150 {
            r.step(H, &[wall]);
            assert!(points(r.joints()).iter().all(|p| p[0] <= 0.8));
            check(&r);
        }
        assert!(r.asleep() && r.joints().crown[1] < 0.45);
    }
    #[test]
    fn shotgun_carries_the_trunk_further() {
        let distance = |weapon| {
            let mut r = body(1., 1, weapon, V(-1., 0.), V(0., 0.));
            for _ in 0..4 {
                r.step(0.5, &[]);
            }
            -mid(r.shoulder.p, r.pelvis.p)[0]
        };
        assert!((0.7..1.3).contains(&distance(3)));
        assert!(distance(1) < 0.4);
    }
}
