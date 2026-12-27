//! Z-up botanical models. Keep the wind and the shadow pass on the same geometry.
use super::{BTreeMap, Point as P, Vertex, cross, unit};
use std::f32::consts::TAU;

const UP: P = [0., 0., 1.];
const BARK: u32 = 0x75503a;
fn offset(p: P, d: P, r: f32) -> P {
    std::array::from_fn(|i| p[i] + r * d[i])
}
fn polar(a: f32, r: f32, z: f32) -> P {
    [a.cos() * r, a.sin() * r, z]
}
fn step(p: P, a: f32, r: f32, z: f32) -> P {
    offset(p, polar(a, r, z), 1.)
}
fn paint(rgb: u32, k: f32, s: u8) -> [u8; 4] {
    let [_, r, g, b] = rgb.to_be_bytes();
    let [r, g, b] = [r, g, b].map(|v| (v as f32 * k) as u8);
    [r, g, b, s]
}
struct Plant {
    out: Vec<Vertex>,
    seed: u32,
}
impl Plant {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    fn limb(&mut self, a: P, b: P, r: f32, s: f32, c: u32, sides: usize) {
        let axis = unit(offset(b, a, -1.));
        let x = unit(cross([0.; 3], axis, [0.32, 1., 0.11]));
        let y = cross([0.; 3], axis, x);
        let edge = |i: usize| {
            let t = TAU * (i % sides) as f32 / sides as f32;
            let n = offset(x.map(|v| v * t.cos()), y, t.sin());
            [
                (offset(a, n, r), n, paint(c, 0.76, 7)),
                (offset(b, n, s), n, paint(c, 1., 7)),
            ]
        };
        for i in 0..sides {
            let [a, b] = edge(i);
            let [d, e] = edge(i + 1);
            self.out.extend([a, d, b, b, d, e]);
        }
    }
    fn blade(&mut self, root: P, tip: P, w: P, n: P, color: [u8; 4]) {
        let mid = offset(root, offset(tip, root, -1.), 0.42);
        let v = |p| (p, n, color);
        let a = v(root);
        let b = v(tip);
        self.out
            .extend([a, v(offset(mid, w, 1.)), b, a, b, v(offset(mid, w, -1.))]);
    }
    // Radiate sprays around a twig. Shade by exposure to the sky and to the
    // outside of the crown, independently of each individual leaf's tilt.
    fn spray(&mut self, p: P, a: f32, r: f32, count: usize, c: u32) {
        for i in 0..count {
            let t = i as f32 * 2.4 + a;
            let z = self.rand() * 1.6 - 0.65;
            let d = unit(polar(t, (1. - z * z).sqrt(), z));
            let n = unit(offset(polar(a, 0.5, 0.63), d, 0.85));
            let start = offset(p, d, r * self.rand() * 0.63);
            let end = offset(start, d, r * (0.5 + self.rand() * 0.54));
            let w = polar(t + 1.57, r * 0.224, r * (self.rand() - 0.5) * 0.4);
            let tint = if self.rand() < 0.009 { 0x947139 } else { c };
            let light = 0.68 + 0.31 * z + 0.43 * self.rand();
            self.blade(start, end, w, n, paint(tint, light, 8));
        }
    }
    // Match the original model envelope even when the highest twig varies.
    fn height(&mut self, target: f32) {
        let top = self.out.iter().map(|v| v.0[2]).fold(0., f32::max);
        let scale = target / top;
        for (p, n, _) in &mut self.out {
            p[2] *= scale;
            n[2] /= scale;
            *n = unit(*n);
        }
    }
    fn tree(&mut self) {
        let fork = [0.05, -0.04, 1.52];
        self.limb([0.; 3], [0., 0., 0.32], 0.29, 0.18, BARK, 9);
        self.limb([0., 0., 0.28], fork, 0.18, 0.13, BARK, 9);
        self.limb(fork, [0., 0., 2.86], 0.14, 0.045, BARK, 8);
        for i in 0..12 {
            let t = i as f32 / 11.;
            let a = i as f32 * 2.4 + self.rand() * 0.6;
            let root = offset(fork, [-0.05, 0.04, 1.34], t * 0.9);
            let knee = step(root, a, 0.33 - 0.2 * t, 0.21);
            self.limb(root, knee, 0.088 - 0.05 * t, 0.055 - 0.03 * t, BARK, 6);
            let reach = (0.39 + self.rand() * 0.48) * (1. - t * t);
            let hub = step(knee, a, reach * 0.6, 0.28 + self.rand() * 0.2);
            self.limb(knee, hub, 0.058 - 0.03 * t, 0.027, BARK, 5);
            for j in -1..=1 {
                let b = a + j as f32 * 1.23;
                let tip = step(hub, b, 0.246, 0.23 * self.rand() - 0.05);
                self.limb(hub, tip, 0.026, 0.009, BARK, 4);
                let c = [0x437941, 0x58903d, 0x739f41][i / 4];
                self.spray(tip, b, 0.252, 51, c);
            }
        }
        self.height(3.5992);
    }
    fn shrub(&mut self) {
        for i in 0..10 {
            let a = i as f32 * 2.4;
            let p = polar(
                a,
                if i < 7 { 0.19 } else { 0.08 },
                if i < 7 { 0.16 } else { 0.28 },
            );
            self.limb([0.; 3], p, 0.018, 0.006, BARK, 3);
            self.spray(p, a, 0.14, 26, if i < 7 { 0x498238 } else { 0x79a746 });
            if i < 7 {
                let center = offset(p, UP, 0.16);
                for j in 0..6 {
                    let b = a + j as f32 * 1.047;
                    self.blade(
                        center,
                        step(center, b, 0.064, 0.027),
                        polar(b + 1.57, 0.025, 0.),
                        UP,
                        [255, 255, 255, 129],
                    );
                }
            }
        }
        self.height(0.475);
    }
    fn palm(&mut self) {
        let trunk = |t: f32| [0.5 * t * t, 0., 5. * t];
        for i in 0..20 {
            let t = i as f32 / 20.;
            let r = 0.20 - 0.08 * t;
            self.limb(
                trunk(t),
                trunk(t + 0.05),
                r + 0.025,
                r,
                if i % 2 == 0 { 0xa37e54 } else { 0x946f4c },
                8,
            );
        }
        for i in 0..22 {
            let dead = i >= 18;
            let a = i as f32 * 2.4;
            let len = if dead { 0.6 } else { 1.66 + self.rand() * 0.53 };
            let lift = if dead { 0.1 } else { 1.42 - 0.073 * i as f32 };
            let arch = |t: f32| step(trunk(1.), a, len * t, lift * t - 1.48 * t * t);
            let c = if dead { 0xb08a50 } else { 0xffffff };
            for j in 0..6 {
                let t = j as f32 / 6.;
                self.limb(
                    arch(t),
                    arch(t + 1. / 6.),
                    0.033 - 0.024 * t,
                    0.029 - 0.024 * t,
                    if dead { BARK } else { 0x879344 },
                    3,
                );
            }
            for j in 0..19 {
                let t = 0.1 + j as f32 * 0.049;
                for s in [-1., 1.] {
                    let w = (t * 3.05).sin().sqrt() * (0.23 + self.rand() * 0.16);
                    let tip = step(
                        arch(t + 0.13),
                        a + s * 1.57,
                        w,
                        -w * (0.31 + 0.6 * self.rand()),
                    );
                    let n = unit(polar(a + s * 0.83, 0.7, 1.));
                    let light = 0.74 + 0.46 * self.rand();
                    self.blade(
                        arch(t),
                        tip,
                        polar(a, 0.082, 0.04 - 0.11 * t),
                        n,
                        paint(c, light, if dead { 8 } else { 136 }),
                    );
                }
            }
        }
    }
    fn spruce(&mut self, snow: bool) {
        self.limb([0.; 3], [0., 0., 5.], 0.176, 0.014, BARK, 8);
        for i in 0..8 {
            let u = i as f32 / 8.;
            for j in 0..9 {
                let a = TAU * j as f32 / 9. + i as f32 * 1.08 + self.rand() * 0.26;
                let r = (1.08 + self.rand() * 0.32) * (1. - u * 0.91);
                let z = 1.32 + u * 3.92 + self.rand() * 0.24;
                let branch =
                    |t: f32| polar(a, r * t, z + r * (0.54 * t * t - 1.09 * t) + u * t * 0.08);
                let n = unit(polar(a, 0.8, 0.65));
                let color = |k| paint(0xffffff, k, 136);
                let light = 0.69 + 0.24 * self.rand() + 0.2 * u;
                self.blade(
                    branch(0.),
                    branch(1.),
                    polar(a + 1.57, r * 0.21, 0.),
                    n,
                    color(light * 0.68),
                );
                for k in 0..8 {
                    let t = k as f32 * 0.112;
                    for s in [-1., 1.] {
                        let w = r * (0.37 - 0.27 * t);
                        let tip = step(
                            branch(t + 0.22),
                            a + s * 1.2,
                            w,
                            -w * (0.19 + self.rand() * 0.57),
                        );
                        let shade = light * (0.72 + 0.37 * t + 0.27 * self.rand());
                        let start = branch(t);
                        self.blade(start, tip, polar(a, r * 0.11, -0.047 * r), n, color(shade));
                        if snow && (j + i) % 2 == 0 && k % 3 == 1 {
                            self.blade(
                                offset(start, UP, 0.025),
                                offset(tip, UP, 0.025),
                                polar(a, r * 0.076, -0.04 * r),
                                n,
                                [230, 237, 239, 1],
                            );
                        }
                    }
                }
            }
        }
    }
    fn acacia(&mut self) {
        let crotch = [0., 0., 2.5];
        self.limb([0.; 3], crotch, 0.24, 0.16, BARK, 9);
        for i in 0..7 {
            let a = i as f32 * 2.4;
            let fork = polar(a, 0.7 + self.rand() * 0.45, 3.65 + self.rand() * 0.25);
            self.limb(crotch, fork, 0.115, 0.062, BARK, 6);
            for j in -2..=2 {
                let b = a + j as f32 * 0.85;
                let tip = step(
                    fork,
                    b,
                    0.64 + self.rand() * 0.25,
                    0.41 + self.rand() * 0.19,
                );
                self.limb(fork, tip, 0.064, 0.016, BARK, 4);
                self.spray(
                    tip,
                    b,
                    0.51,
                    58,
                    if i % 2 == 0 { 0x558b44 } else { 0x739c41 },
                );
            }
        }
        let leader = [-0.22, 0.17, 4.38];
        self.limb(crotch, leader, 0.09, 0.025, BARK, 6);
        for i in 0..4 {
            let a = i as f32 * 2.4;
            let tip = step(leader, a, 0.39, 0.09);
            self.limb(leader, tip, 0.024, 0.01, BARK, 4);
            self.spray(tip, a, 0.48, 52, 0x80a44c);
        }
        // Flatten the umbrella above the forks.
        for (p, _, _) in &mut self.out {
            if p[2] > 4.2 {
                p[2] = 4.2 + (p[2] - 4.2) * 0.49;
            }
        }
    }
    fn winter(&mut self) {
        let bark = 0xcfc8ba;
        self.limb([0.; 3], [0., 0., 3.4], 0.17, 0.045, bark, 8);
        for i in 0..13 {
            let t = i as f32 / 13.;
            let a = i as f32 * 2.4;
            let base = [0., 0., 1.4 + 1.94 * t];
            let fork = step(base, a, 0.71 - 0.44 * t, 0.5 + self.rand() * 0.25);
            self.limb(base, fork, 0.074, 0.038, bark, 5);
            for j in -1..=1 {
                let b = a + j as f32 * 0.86;
                let tip = step(
                    fork,
                    b,
                    0.31 + 0.35 * self.rand() - 0.2 * t,
                    0.53 + self.rand() * 0.21,
                );
                self.limb(fork, tip, 0.039, 0.013, bark, 4);
                for k in 0..4 {
                    let p = offset(tip, offset(fork, tip, -1.), k as f32 / 5.);
                    let d = b + if k % 2 == 0 { 1. } else { -1. };
                    let end = step(p, d, 0.12 + 0.24 * self.rand(), 0.15 + 0.27 * self.rand());
                    self.limb(p, end, 0.016, 0.004, bark, 3);
                    if k % 2 == 1 {
                        self.blade(
                            end,
                            step(end, d, 0.14, -0.12),
                            polar(d + 1.57, 0.065, 0.),
                            UP,
                            paint(0xd89429, 1., 8),
                        );
                    }
                }
            }
        }
    }
}
pub fn bake(groups: &mut BTreeMap<String, Vec<Vertex>>) {
    for (name, seed, limit) in [
        ("ACACIA", 834, 5000),
        ("PALM", 54, 3000),
        ("SPRUCE", 913, 3000),
        ("FROST", 913, 3000),
        ("ASPEN", 33, 3000),
        ("TREE", 821, 5000),
        ("ELM", 1563, 5000),
        ("LINDEN", 82133, 5000),
        ("SHRUB", 272, 700),
    ] {
        let mut plant = Plant { out: vec![], seed };
        match name {
            "ACACIA" => plant.acacia(),
            "PALM" => plant.palm(),
            "SPRUCE" | "FROST" => plant.spruce(name == "FROST"),
            "ASPEN" => plant.winter(),
            "SHRUB" => plant.shrub(),
            _ => plant.tree(),
        }
        assert!(plant.out.len() <= 3 * limit, "{name}");
        groups.insert(name.into(), plant.out);
    }
}
