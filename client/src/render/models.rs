use super::*;
struct Facet([Pt; 3], Pt, u32);
include!(concat!(env!("OUT_DIR"), "/models.rs"));

fn draw(m: &mut Mesh, model: &[Facet], q: V, h: f32, f: V, accent: u32) {
    emit(m, model, q, h, f, accent, true);
}
pub(super) fn tree(m: &mut Mesh, q: V) {
    draw(m, TREE, q, 0., V(1., 0.).rot(q.0 + q.1), 0);
}
pub(super) fn helmet(m: &mut Mesh, q: V, f: V, c: u32) {
    draw(m, HEAD, q, -0.17, f, c);
}
fn emit(m: &mut Mesh, model: &[Facet], q: V, h: f32, f: V, accent: u32, cull: bool) {
    let side = V(-f.1, f.0);
    // Transform once into the local object's frame for culling and flat lighting.
    let view = V(-0.6 * C, 0.8 * C);
    let eye = [view.dot(f), view.dot(side), S];
    let sun = V(-0.45, 0.28);
    let light = [sun.dot(f), sun.dot(side), 0.82];
    for &Facet(p, n, material) in model {
        let dot = |v: Pt| v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
        let facing = dot(eye);
        if cull && facing <= 0. {
            continue;
        }
        let shade = 0.66 + 0.53 * dot(light).max(0.) + 0.14 * (1. - facing).powi(2);
        let [a, b, c] = p.map(|[x, y, z]| pt(q + f * x + side * y, h + z));
        m.tri(
            a,
            b,
            c,
            if material == 0 { accent } else { material },
            shade,
        );
    }
}
pub(super) fn operator(m: &mut Mesh, p: &Player, t: f32, bob: f32) {
    // Falling bodies rotate after posing, so keep the reverse faces too.
    let draw = |m: &mut Mesh, model: &[Facet], q, h, f, c| emit(m, model, q, h, f, c, p.dead == 0);
    let q = p.p;
    let f = p.dir;
    let side = V(-f.1, f.0);
    let c = TEAM[p.team];
    let h = 0.995 + bob.abs() * 0.062 + 0.014 * (t * 3. + p.id as f32).sin();
    for s in [-1., 1.] {
        let stride = bob * s;
        draw(
            m,
            LEG,
            q + side * (s * 0.211) + f * (stride * 0.245),
            stride.max(0.) * 0.145,
            f,
            c,
        );
        draw(
            m,
            ARM,
            q + side * (s * 0.49) + f * 0.074,
            h + 0.14,
            f.rot(-0.44 * s + 0.18),
            c,
        );
    }
    draw(m, BODY, q, h, f, c);
    draw(m, HEAD, q + f * 0.055, h, f, c);
    let weapon = equipped(p.slot);
    let ready = if p.load > 0 { 0.25 } else { 0. };
    draw(m, weapon, q + f * 0.46 + side * 0.16, h + 0.2 - ready, f, c);
    if !p.chute && (p.flying || (p.height > 0. && !(0..=17).any(|k| p.height == roof_height(k)))) {
        for sign in [-1., 1.] {
            let tank = q - f * 0.55 + side * (sign * 0.285);
            draw(m, JET, tank, h, f, c);
            if p.flying {
                let length = 0.68 + (t * 48. + sign).sin() * 0.15;
                m.drum(tank, h - 0.6 - length, length, 0.119, 0x21bdf7, 6);
                m.drum(
                    tank,
                    h - 0.6 - length * 0.56,
                    length * 0.56,
                    0.145,
                    0xbcffff,
                    6,
                );
            }
        }
    }
}
pub(super) fn pickup(m: &mut Mesh, d: &DropSite, t: f32) {
    let q = d.p;
    let c = PICK[d.kind];
    let angle = t * 1.24 + q.0;
    let f = V(1., 0.).rot(angle);
    let h = 0.95 + 0.12 * (t * 3. + q.0).sin();
    m.drum(q, 0.047, 0.048, 0.74, DARK, 12);
    m.ring(q, 0.105, 0.65, 0.06, c, 16);
    for i in 0..3 {
        let v = V(0.79, 0.).rot(angle + i as f32 * std::f32::consts::TAU / 3.);
        m.line(q + v, q + v.rot(0.49), 0.108, 0.096, c);
    }
    if d.kind <= 4 {
        draw(m, [ARMOR, FIRST, BOOST, RAPID, JETICON][d.kind], q, h, f, c);
    } else {
        let r = V(-f.1, f.0);
        draw(m, CASE, q, 0.47, f, c);
        match d.kind {
            6 | 7 => {
                for j in -1..=1 {
                    draw(
                        m,
                        if d.kind == 6 { BULLET } else { SHELL },
                        q + f * (j as f32 * 0.35),
                        0.99,
                        f,
                        c,
                    )
                }
            }
            8 => draw(m, ROCKET, q, 0.94, f, c),
            _ => {
                for s in [-1., 1.] {
                    draw(m, GRN, q + f * (0.325 * s) + r * 0.04, 1., f, c)
                }
            }
        }
    }
}

#[test]
fn baked_models_are_visible_from_every_quadrant() {
    for model in [
        HEAD, ARM, BODY, LEG, JET, MG, SG, RKT, GRN, RAD, CASE, FIRST, ARMOR, BOOST, RAPID,
        JETICON, BULLET, SHELL, ROCKET, TREE,
    ] {
        for i in 0..8 {
            let mut mesh = Mesh::default();
            draw(
                &mut mesh,
                model,
                V(0., 0.),
                0.,
                V(1., 0.).rot(i as f32 * std::f32::consts::FRAC_PI_4),
                TEAM[0],
            );
            assert!(!mesh.0.is_empty());
            assert_eq!(mesh.0.len() % 18, 0);
            assert!(mesh.0.iter().all(|x| x.is_finite()));
        }
    }
}

fn equipped(slot: u8) -> &'static [Facet] {
    match slot {
        2 => MG,
        3 => SG,
        4 => RKT,
        5 => GRN,
        _ => RAD,
    }
}
pub(super) fn prone_weapon(m: &mut Mesh, p: &Player) {
    let f = p.dir;
    draw(
        m,
        equipped(p.slot),
        p.p + f * 0.58 + V(-f.1, f.0) * 0.55,
        if p.load > 0 { 0.31 } else { 0.49 },
        f,
        TEAM[p.team],
    );
}
