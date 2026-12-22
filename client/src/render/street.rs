use super::*;

const PAINTS: [u32; 6] = [0xb9c2c8, 0x23486c, 0x8e2320, 0xf0a51e, 0x35564a, 0xd9d2c0];
/// Parked car in a cover footprint. `f` is the way it points.
pub(super) fn car(m: &mut Mesh, q: V, f: V, color: u32, h: f32, cut: bool) {
    m.model(
        Model::CAR,
        Pose::stand(q, h, f),
        Look {
            cut,
            ..Look::of(color)
        },
    );
}
pub(super) fn parked(m: &mut Mesh, p: V) {
    let n = (p.0 * 1.3 + p.1 * 2.7).abs() as usize;
    // Taxis keep the north lane by the station. Elsewhere they stay rare,
    // because yellow is a team color.
    let color = match n % PAINTS.len() {
        _ if n % 9 == 3 => PAINTS[3],
        3 => PAINTS[4],
        k => PAINTS[k],
    };
    car(
        m,
        p,
        V(if n % 2 == 0 { 1. } else { -1. }, 0.),
        color,
        0.,
        false,
    );
}
/// Street lamps at the ends of the planters, where bodies cannot reach them.
/// Returns their positions so that they can throw light.
pub(super) fn dress(m: &mut Mesh, layout: &[Cover], level: Level) -> Vec<V> {
    if level == Level::WashPark {
        return vec![];
    }
    let mut lamps = vec![];
    for &Cover(p, r, k) in layout {
        if k != 5 || r.0 < 1.4 {
            continue;
        }
        let side = if p.0 * p.1 > 0. { 1. } else { -1. };
        let q = p + V(side * (r.0 - 0.32), 0.);
        m.model(
            Model::LAMP,
            Pose::stand(q, 1.1, V(1., 0.)),
            Look {
                glow: 1.6,
                ..Look::of(0xffffff)
            },
        );
        lamps.push(q);
    }
    lamps
}
/// Shrubs and flowers in a raised bed.
pub(super) fn bed(m: &mut Mesh, p: V, r: V) {
    let n = (r.0 * 2.6) as i32;
    for i in 0..=n {
        for row in [-1., 1.] {
            let seed = (p.0 * 3.1 + p.1 * 1.7 + i as f32 * 2.3 + row).sin();
            let x = (i as f32 / n as f32 * 2. - 1.) * (r.0 - 0.36);
            let q = p + V(x + seed * 0.1, row * (r.1 - 0.42) * 0.6);
            let bloom = [0xffb52e, 0xff5a4a, 0xf4f0ff, 0xd04ae0][(seed.abs() * 3.99) as usize];
            m.model(
                Model::SHRUB,
                Pose::stand(q, 1.2, V(1., 0.).rot(seed * 9.)).grow(0.9 + 0.3 * seed),
                Look::of(bloom),
            );
        }
    }
}
