use super::*;
pub(super) const SHOW: Show = Show {
    tint: |role| if role.is_boss() { 0x912032 } else { 0x57513c },
    helmet: |_| false,
    dress,
    figure,
    scene: |m, _, _, t| booth(m, t),
    missile: |m, _, _, at, h, t| {
        m.drum(at, h, 0.07, 0.75, 0x0d0d12, 28);
        m.drum(at, h + 0.07, 0.015, 0.27, 0xd01028, 18);
        m.line(at, at + V(0.7, 0.).rot(t * 20.), h + 0.09, 0.05, 0xf3ead2);
    },
    ..PLAIN
};
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    match p.role {
        Role::Boss(_) => {
            let h = k.root.of(k.head);
            let b = k.root.of(k.body);
            let white = k.hurt;
            let c = |v| if white { 0xffffff } else { v };
            let m = &mut *k.m;
            let silver = 0xc2bbaa;
            let leather = 0x301918;
            let brass = 0xc78a3a;
            oval(m, &h, [0., 0., 0.151], [0.338, 0.345, 0.387], c(0xb97654));
            oval(m, &h, [-0.1, 0., 0.196], [0.322, 0.548, 0.468], c(0x625752));
            for i in -4..=4 {
                let u = i as f32 * 0.057;
                let curl = h.of(Pose::at(-0.044, u, 0.336 - 1.43 * u * u).roll(-2. * u));
                oval(
                    m,
                    &curl,
                    [0.; 3],
                    [0.34, 0.103, 0.227],
                    c(if i % 2 == 0 { silver } else { 0x968577 }),
                );
                let tuft = h.of(Pose::at(0.127, u * 0.73, -0.078 + 1.74 * u * u)
                    .roll(1.79 * u)
                    .pitch(-0.24));
                tailor(
                    m,
                    &tuft,
                    [0.; 3],
                    [0.18, 0.091, 0.39 - 2.61 * u * u],
                    c(if i % 2 == 0 { silver } else { 0x8d7761 }),
                );
            }
            oval(m, &h, [0.174, 0., 0.127], [0.116, 0.09, 0.123], c(0xbd7958));
            slab(m, &h, [0.168, 0., 0.209], [0.045, 0.36, 0.028], c(brass));
            oval(m, &h, [-0.04, 0., 0.452], [0.106, 0.56, 0.09], c(leather));
            for s in [-1., 1.] {
                oval(
                    m,
                    &h,
                    [0.124, s * 0.091, 0.113],
                    [0.101, 0.152, 0.101],
                    c(0xbc7654),
                );
                let lens = h.of(Pose::at(0.166, s * 0.091, 0.191).roll(s * 0.22));
                oval(m, &lens, [0.; 3], [0.077, 0.193, 0.134], c(brass));
                oval(
                    m,
                    &lens,
                    [0.016, 0., 0.],
                    [0.072, 0.173, 0.114],
                    c(0x0e111f),
                );
                // The two channels watch the crowd independently.
                oval(
                    m,
                    &lens,
                    [0.05, 0.027 * (k.t * 4. + s).sin(), 0.],
                    [0.018, 0.021, 0.047],
                    c(0xff2932),
                );
                oval(
                    m,
                    &h.of(Pose::at(0.19, s * 0.067, 0.058).roll(-s * 0.37)),
                    [0.; 3],
                    [0.087, 0.18, 0.074],
                    c(0xe6d6bd),
                );
                oval(
                    m,
                    &h.of(Pose::at(-0.04, s * 0.241, 0.361).roll(0.69 * s)),
                    [0.; 3],
                    [0.11, 0.079, 0.245],
                    c(leather),
                );
                for (y, d, color) in [
                    (0.27, 0.264, leather),
                    (0.312, 0.218, brass),
                    (0.329, 0.145, 0x282027),
                    (0.348, 0.063, 0xb51529),
                ] {
                    oval(m, &h, [-0.04, s * y, 0.19], [d, 0.087, d], c(color));
                }
                strap(
                    m,
                    &b.of(Pose::at(0.195, s * 0.17, 0.36).roll(-s * 0.28).grow(0.48)),
                    leather,
                    white,
                );
            }
        }
        Role::Elite(_) => {
            // Where the head should be.
            k.head([0., 0., -0.02], [0.13, 0.13, 0.08], 0x7a1420);
            // Raised high, so nobody misses it.
            let up = Pose::at(0.3, 0.46, 1.5 + 0.12 * (k.t * 6.).sin());
            k.block(up, [0., 0., 0.], [0.07, 0.07, 1.], 0x6b4526);
            k.block(up, [0.17, 0., 0.36], [0.36, 0.06, 0.3], 0xd7dee2);
            k.block(up, [0.36, 0., 0.36], [0.06, 0.065, 0.38], 0xc01525);
            for i in -3..=3 {
                let pleat = Pose::at(0., 0., 0.419).yaw(i as f32 * 0.67).pitch(-0.17);
                tailor(
                    k.m,
                    &k.root.of(pleat),
                    [0.223, 0., 0.],
                    [0.121, 0.163, 0.537],
                    if k.hurt { 0xffffff } else { 0x46372f },
                );
            }
            // A long skirt.
            k.stand([0., 0., 0.62], [0.36, 0.42, 0.42], 0x5b7f78);
            k.stand([-0.02, 0., 0.3], [0.5, 0.58, 0.34], 0x4d6e68);
        }
        Role::Minion(_) => {
            let h = k.root.of(k.head);
            let white = k.hurt;
            let c = |v| if white { 0xffffff } else { v };
            oval(k.m, &h, [0., 0., 0.22], [0.382, 0.383, 0.46], c(0x714234));
            tailor(k.m, &h, [0., 0., 0.398], [0.462, 0.481, 0.219], c(0x782330));
            k.head([0.157, 0., 0.129], [0.145, 0.339, 0.189], 0x261e25);
            for side in [-1., 1.] {
                k.head([0.18, side * 0.079, 0.263], [0.054, 0.079, 0.041], 0xe0ad59);
                oval(
                    k.m,
                    &h,
                    [0., side * 0.213, 0.244],
                    [0.184, 0.104, 0.227],
                    c(0x2b2022),
                );
            }
        }
        _ => {}
    }
}
fn figure(m: &mut Mesh, _: &mut Mesh, p: &Player, act: &Act) -> bool {
    if p.role.is_target() {
        speaker(m, p, act.hurt, act.t);
    }
    p.role.is_target()
}
/// A stack of speakers whose cones pump with the music.
fn speaker(m: &mut Mesh, p: &Player, hurt: f32, t: f32) {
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
fn booth(m: &mut Mesh, t: f32) {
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
