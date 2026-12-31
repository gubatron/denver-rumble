// Joint bend vectors that let rigid limb instances meet smoothly on the bisecting plane.
use super::Pt;
use super::models::Pose;

fn dot(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: Pt) -> Pt {
    let l = dot(a, a).sqrt();
    if l < 1e-12 {
        [0., 0., 0.]
    } else {
        a.map(|v| v / l)
    }
}

/// Rotation vector in `here`'s local space (axis times angle) that maps `here`'s `+x`
/// axis onto `neighbor`'s `+x` axis, with the joint position `x` packed in `w`.
/// Handles scaled poses and y-mirrored poses (`at.y = -at.y`).
pub(super) fn meet(here: &Pose, neighbor: &Pose, x: f32) -> [f32; 4] {
    let (hx, hy, hz) = (norm(here.x), norm(here.y), norm(here.z));
    let nx = norm(neighbor.x);
    // Express neighbor's +x direction in `here`'s orthonormal basis.
    let v = [dot(nx, hx), dot(nx, hy), dot(nx, hz)];
    // Shortest-arc rotation from (1, 0, 0) to v has axis (1, 0, 0) x v = (0, -v.z, v.y).
    let s = v[1].hypot(v[2]);
    if s < 1e-6 {
        return if v[0] < 0. {
            [0., std::f32::consts::PI, 0., x]
        } else {
            [0., 0., 0., x]
        };
    }
    let k = s.atan2(v[0]) / s;
    [0., -v[2] * k, v[1] * k, x]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Mesh, heroes, models};
    use rumble_sim::*;

    /// Rodrigues rotation matching `spin()` in model.vert.
    fn spin(v: Pt, r: Pt) -> Pt {
        let a = dot(r, r).sqrt();
        if a < 1e-6 {
            return v;
        }
        let k = r.map(|c| c / a);
        let (s, c) = a.sin_cos();
        let cross = [
            k[1] * v[2] - k[2] * v[1],
            k[2] * v[0] - k[0] * v[2],
            k[0] * v[1] - k[1] * v[0],
        ];
        let kv = dot(k, v);
        std::array::from_fn(|i| v[i] * c + cross[i] * s + k[i] * kv * (1. - c))
    }

    fn map_x(here: &Pose, bend: [f32; 4]) -> Pt {
        norm(here.dir(spin([1., 0., 0.], [bend[0], bend[1], bend[2]])))
    }

    #[test]
    fn straight_bones_produce_zero_bend() {
        let a = Pose::stand(V(1., -2.), 0.5, V(0.6, 0.8)).grow(0.92);
        let b = a.of(Pose::at(0.4, 0., 0.));
        assert_eq!(meet(&a, &b, 0.4), [0., 0., 0., 0.4]);
    }

    #[test]
    fn full_angle_maps_here_x_onto_neighbor_x_up_to_150_deg() {
        let root = Pose::stand(V(2., 3.), 0., V(0.6, 0.8));
        for deg in [5., 30., 60., 90., 120., 150.] {
            let rad = (deg as f32).to_radians();
            for (scale_a, scale_b) in [(1., 1.), (0.92, 0.92), (1.8, 1.8), (0.92, 1.4)] {
                for mirror in [1., -1.] {
                    let mut here = root.of(Pose::HOME.yaw(0.3).pitch(-0.2)).grow(scale_a);
                    // Put neighbor at an exact angle `rad` in an oblique plane.
                    let oblique = Pose::HOME.roll(0.7).pitch(rad).roll(-0.7);
                    let mut neighbor = root
                        .of(Pose::HOME.yaw(0.3).pitch(-0.2).of(oblique))
                        .grow(scale_b);
                    here.y = here.y.map(|v| v * mirror);
                    neighbor.y = neighbor.y.map(|v| v * mirror);

                    let b = meet(&here, &neighbor, 0.31);
                    assert_eq!(b[3], 0.31);
                    let angle = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
                    assert!(
                        (angle - rad).abs() < 1e-4,
                        "deg={deg} scale=({scale_a},{scale_b}) mirror={mirror} angle={angle}"
                    );
                    let got = map_x(&here, b);
                    let want = norm(neighbor.x);
                    let d = dot(got, want);
                    assert!(
                        d > 0.9999,
                        "deg={deg} mirror={mirror} got={got:?} want={want:?} dot={d}"
                    );
                }
            }
        }
    }

    #[test]
    fn both_sides_meet_on_bisecting_plane_with_mirror_and_scale() {
        let root = Pose::stand(V(-4., 7.), 1., V(-0.8, 0.6)).grow(0.92);
        let hip = [0., -0.125, 0.87];
        let knee = [0.22, -0.14, 0.54];
        let ankle = [-0.15, -0.16, 0.40];
        for mirror in [1., -1.] {
            let mut thigh = root.of(Pose::bone(hip, knee, [1., 0., 0.35]));
            let mut shin = root.of(Pose::bone(knee, ankle, [1., 0., 0.1]));
            thigh.y = thigh.y.map(|v| v * mirror);
            shin.y = shin.y.map(|v| v * mirror);

            let bt = meet(&thigh, &shin, 0.4);
            let bs = meet(&shin, &thigh, 0.);
            let half_t = [bt[0] * 0.5, bt[1] * 0.5, bt[2] * 0.5];
            let half_s = [bs[0] * 0.5, bs[1] * 0.5, bs[2] * 0.5];

            // The rotated +x normal of both cross-sections must be identical (the bisecting plane).
            let nt = norm(thigh.dir(spin([1., 0., 0.], half_t)));
            let ns = norm(shin.dir(spin([1., 0., 0.], half_s)));
            assert!(
                dot(nt, ns) > 0.9999,
                "mirror={mirror} nt={nt:?} ns={ns:?} dot={}",
                dot(nt, ns)
            );
            // Distance from joint center must be preserved (no collapse).
            let r = [0., 0.05, 0.06];
            let rt = spin(r, half_t);
            let rs = spin(r, half_s);
            assert!((dot(rt, rt) - dot(r, r)).abs() < 1e-6);
            assert!((dot(rs, rs) - dot(r, r)).abs() < 1e-6);
        }
    }

    #[test]
    fn operator_bends_only_limb_parts() {
        let limb_models = [
            models::Model::THIGH,
            models::Model::SHIN,
            models::Model::ARM,
            models::Model::FORE,
            models::Model::DENIM,
            models::Model::GAITER,
            models::Model::CUFF,
            models::Model::MITT,
        ];
        let limb_clay = ["THIGH", "SHIN", "ARM", "FORE"];
        let cases = [
            Player {
                id: 1,
                hero: 2,
                dir: V(1., 0.),
                slot: 2,
                load: 15,
                height: 0.4,
                hp: 100,
                ..Default::default()
            },
            Player {
                id: 2,
                role: Role::Comrade,
                dir: V(0.6, 0.8),
                slot: 3,
                height: 0.4,
                hp: 70,
                ..Default::default()
            },
            Player {
                id: 3,
                role: Role::Minion(Level::Mall),
                dir: V(0., 1.),
                slot: 2,
                height: 0.4,
                hp: 50,
                ..Default::default()
            },
        ];
        for p in cases {
            let mut m = Mesh::default();
            let mut gait = crate::render::gait::Gait::default();
            gait.follow(&p, models::size_of(&p), 1., &[]);
            models::operator(
                &mut m,
                &p,
                &gait,
                models::Act {
                    t: 1.,
                    ..Default::default()
                },
            );
            let mut bent_limbs = 0;
            for i in &m.1 {
                let has_bend = i.data[20..23].iter().any(|&v| v.abs() > 1e-5)
                    || i.data[24..27].iter().any(|&v| v.abs() > 1e-5);
                let is_limb = if i.clay > 0 {
                    let (_, part, _) = heroes::unclay(i.clay as usize - 1);
                    limb_clay.contains(&crate::render::clay::PARTS[part])
                } else {
                    limb_models.contains(&i.model)
                };
                if is_limb {
                    if has_bend {
                        bent_limbs += 1;
                    }
                } else {
                    assert!(
                        !has_bend,
                        "non-limb part got bend: role={:?} hero={} model={:?} clay={}",
                        p.role, p.hero, i.model, i.clay
                    );
                }
            }
            assert!(bent_limbs >= 4, "expected bent limbs for {:?}", p.role);
        }
    }
}
