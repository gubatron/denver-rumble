use super::*;
pub(super) const SHOW: Show = Show {
    tint: |role| if role.is_boss() { 0xd01028 } else { 0x9fd8c8 },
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
    match p.role {
        Role::Boss(_) => {
            const HAIR: u32 = 0xd9d6cf;
            const SKIN: u32 = 0xc98d68;
            const BLACK: u32 = 0x15161c;
            // Face, mane and beard, then the sunglasses and headphones.
            k.head([0.02, 0., 0.14], [0.26, 0.28, 0.34], SKIN);
            k.head([-0.06, 0., 0.36], [0.36, 0.44, 0.16], HAIR);
            k.head([-0.13, 0., 0.16], [0.22, 0.54, 0.38], HAIR);
            k.head([0.12, 0., 0.0], [0.16, 0.4, 0.14], HAIR);
            k.head([0.14, 0., -0.12], [0.15, 0.32, 0.16], HAIR);
            k.head([0.15, 0., -0.23], [0.12, 0.2, 0.1], HAIR);
            k.head([0.17, 0., 0.13], [0.06, 0.08, 0.08], SKIN);
            k.head([0.16, 0., 0.2], [0.05, 0.32, 0.08], BLACK);
            k.head([-0.04, 0., 0.47], [0.09, 0.6, 0.06], BLACK);
            for s in [-1., 1.] {
                k.head([-0.04, s * 0.29, 0.36], [0.09, 0.06, 0.24], BLACK);
                k.head([-0.04, s * 0.31, 0.2], [0.2, 0.09, 0.22], 0xffcf30);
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
            // A long skirt.
            k.stand([0., 0., 0.62], [0.36, 0.42, 0.42], 0x5b7f78);
            k.stand([-0.02, 0., 0.3], [0.5, 0.58, 0.34], 0x4d6e68);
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
