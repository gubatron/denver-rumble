// Reuse the fire billboards, including jets and burning rubble. Streaks and
// round puffs both put opposite corners in vertices zero and two.
use super::*;

const LIMIT: usize = 48;
const QUAD: usize = 6 * 6;

pub(super) fn gather(out: &mut Mesh, puffs: &Mesh, cam: V, span: V) {
    out.0.clear();
    let mut centers = [(V(0., 0.), 0.); LIMIT];
    let mut count = 0;
    for a in puffs.0.chunks_exact(QUAD).take(8192) {
        if a[3] != FIERY - 1. || -a[5] < 0.09 {
            continue;
        }
        let center = V(a[0] + a[12], a[2] + a[14]) * 0.5;
        let y = (a[1] + a[13]) * 0.5;
        let q = screen(center - cam, y);
        let corner = screen(V(a[0], a[2]) - center, a[1] - y);
        let other = screen(V(a[6], a[8]) - center, a[7] - y);
        if q.0.abs() > span.0 * 0.5 + corner.0.abs().max(other.0.abs())
            || q.1.abs() > span.1 * 0.5 + corner.1.abs().max(other.1.abs())
        {
            continue;
        }
        let r = (corner.len() * 1.35 + 0.38).min(3.8);
        // Several tongues usually share one plume. Avoid repeatedly shading
        // the same area even if the stream draws its tongues out of order.
        if centers[..count].iter().rev().any(|&(at, radius)| {
            let d = q - at;
            d.dot(d) < 0.41 * radius * radius && r < radius * 1.4
        }) {
            continue;
        }
        centers[count] = (q, r);
        count += 1;
        puff(out, center, y + r * 0.42, r, (-a[5]).min(1.));
        if count == LIMIT {
            break;
        }
    }
}

#[test]
fn only_visible_fire_heats_the_air_and_cost_is_bounded() {
    let mut src = Mesh::default();
    let mut out = Mesh::default();
    let cam = V(0., 0.);
    let span = V(40., 30.);
    particle(&mut src, cam, 1., 1., 1., SPARK);
    particle(&mut src, V(80., 0.), 1., 1., 1., FIERY);
    gather(&mut out, &src, cam, span);
    assert!(out.0.is_empty());
    for i in 0..100 {
        for _ in 0..2 {
            particle(
                &mut src,
                V((i % 10) as f32 * 2. - 9., (i / 10) as f32 * 2. - 9.),
                1.,
                0.5,
                1.,
                FIERY,
            );
        }
        gather(&mut out, &src, cam, span);
        assert_eq!(out.0.len(), (i + 1).min(LIMIT) * QUAD);
        assert!(out.0.iter().all(|x| x.is_finite()));
    }
    gather(&mut out, &Mesh::default(), cam, span);
    assert!(out.0.is_empty());
}
