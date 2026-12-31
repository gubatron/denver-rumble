// Three-point cloth chain for champion capes: trails when running, swings through
// on stops and turns, and stays outside the torso and above the floor.
use super::Pt;
use rumble_sim::V;

/// Length of each of the two cape segments in world units (shoulders -> mid -> hem).
const SEG: f32 = 0.44;
/// Gravity downward in world units per second squared.
const GRAVITY: f32 = 15.0;
/// Linear and quadratic air drag coefficients.
const DRAG_LIN: f32 = 1.1;
const DRAG_QUAD: f32 = 0.08;
/// Maximum substep for framerate-independent stability from 30 to 144 Hz and hitches up to 0.5 s.
const MAX_STEP: f32 = 1.0 / 120.0;
/// Minimum height of cape points above the floor plane.
const FLOOR_CLEAR: f32 = 0.04;
/// Torso collision cylinder sits in front of the shoulder mount (along `-back`).
const BODY_OFFSET: f32 = 0.24;
const BODY_RADIUS: f32 = 0.18;

fn plus(a: Pt, b: Pt) -> Pt {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn less(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn times(a: Pt, k: f32) -> Pt {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn len(a: Pt) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// Three-point cloth simulation for one fighter's cape. Stack-only, no heap allocation.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Cape {
    /// World positions: shoulders (pinned), middle, hem.
    p: [Pt; 3],
    /// World velocities of middle and hem.
    v: [Pt; 2],
    ready: bool,
}

impl Cape {
    /// Advance the cape by `dt` seconds (clamped to `[0, 0.5]`).
    /// `shoulders` is the world attachment point, `back` points behind the wearer,
    /// `speed` is the wearer's ground velocity `(vx, vz)`, and `floor` is ground height.
    pub(super) fn step(&mut self, dt: f32, shoulders: Pt, back: Pt, speed: V, floor: f32) {
        let bl = back[0].hypot(back[2]);
        let (bx, bz) = if bl > 1e-5 {
            (back[0] / bl, back[2] / bl)
        } else {
            (-1.0, 0.0)
        };
        let min_y = floor + FLOOR_CLEAR;
        let reset = !self.ready || len(less(shoulders, self.p[0])) > 3.0;
        if reset {
            self.p = [
                shoulders,
                [shoulders[0], (shoulders[1] - SEG).max(min_y), shoulders[2]],
                [
                    shoulders[0],
                    (shoulders[1] - SEG * 2.0).max(min_y),
                    shoulders[2],
                ],
            ];
            self.v = [[0.; 3]; 2];
            self.ready = true;
            if !dt.is_finite() || dt <= 0.0 {
                return;
            }
        }
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.5);
        let steps = (dt / MAX_STEP).ceil().max(1.0) as usize;
        let h = dt / steps as f32;
        let start = self.p[0];

        // If the caller holds `shoulders` still while passing `speed`, add the missing airflow;
        // when `shoulders` translates at `speed`, world air stays still (no double counting).
        let anchor_vx = (shoulders[0] - start[0]) / dt;
        let anchor_vz = (shoulders[2] - start[2]) / dt;
        let anchor_speed = anchor_vx.hypot(anchor_vz);
        let given_speed = speed.len();
        let extra = if given_speed > 1e-4 {
            (1.0 - anchor_speed / given_speed).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let v_air = [-speed.0 * extra, 0.0, -speed.1 * extra];

        for s in 1..=steps {
            let frac = s as f32 / steps as f32;
            let anchor = [
                start[0] + (shoulders[0] - start[0]) * frac,
                start[1] + (shoulders[1] - start[1]) * frac,
                start[2] + (shoulders[2] - start[2]) * frac,
            ];
            let prev = self.p;
            self.p[0] = anchor;
            for i in 0..2 {
                let vr = less(self.v[i], v_air);
                let damp = (-(DRAG_LIN + DRAG_QUAD * len(vr)) * h).exp();
                self.v[i] = plus(v_air, times(vr, damp));
                self.v[i][1] -= GRAVITY * h;
                self.p[i + 1] = plus(self.p[i + 1], times(self.v[i], h));
            }

            let body = [anchor[0] - bx * BODY_OFFSET, anchor[2] - bz * BODY_OFFSET];
            for _ in 0..4 {
                self.constrain_links();
                self.constrain_env(body, (bx, bz), min_y);
            }
            for i in 0..2 {
                self.v[i] = times(less(self.p[i + 1], prev[i + 1]), 1.0 / h);
            }
        }
    }

    fn constrain_links(&mut self) {
        // Segment 0: pinned at p[0], moves p[1].
        let d0 = less(self.p[1], self.p[0]);
        let l0 = len(d0);
        self.p[1] = if l0 > 1e-6 {
            plus(self.p[0], times(d0, SEG / l0))
        } else {
            [self.p[0][0], self.p[0][1] - SEG, self.p[0][2]]
        };
        // Segment 1: splits correction between p[1] and p[2].
        let d1 = less(self.p[2], self.p[1]);
        let l1 = len(d1);
        if l1 > 1e-6 {
            let corr = times(d1, (l1 - SEG) / l1);
            self.p[1] = plus(self.p[1], times(corr, 0.35));
            self.p[2] = less(self.p[2], times(corr, 0.65));
        } else {
            self.p[2] = [self.p[1][0], self.p[1][1] - SEG, self.p[1][2]];
        }
        // Re-pin p[1] so upper stretch stays strictly bounded.
        let d0 = less(self.p[1], self.p[0]);
        let l0 = len(d0);
        if l0 > 1e-6 {
            self.p[1] = plus(self.p[0], times(d0, SEG / l0));
        }
    }

    fn constrain_env(&mut self, body: [f32; 2], (bx, bz): (f32, f32), min_y: f32) {
        for i in 1..=2 {
            // A sudden start must not throw it over the head.
            let high = self.p[0][1] - 0.12;
            self.p[i][1] = self.p[i][1].min(high).max(min_y);
            let dx = self.p[i][0] - body[0];
            let dz = self.p[i][2] - body[1];
            let along = dx * bx + dz * bz;
            let side = -dx * bz + dz * bx;
            let dist = dx.hypot(dz);
            if along < 0.0 && side.abs() < BODY_RADIUS {
                // Never tunnel across the chest: wrap around the closer side.
                let s = if side >= 0.0 { 1.0 } else { -1.0 };
                self.p[i][0] = body[0] - bz * s * BODY_RADIUS;
                self.p[i][2] = body[1] + bx * s * BODY_RADIUS;
            } else if dist < BODY_RADIUS {
                let (nx, nz) = if dist > 1e-5 {
                    (dx / dist, dz / dist)
                } else {
                    (bx, bz)
                };
                self.p[i][0] = body[0] + nx * BODY_RADIUS;
                self.p[i][2] = body[1] + nz * BODY_RADIUS;
            }
        }
    }

    /// World-space offsets of the middle and hem relative to hanging straight down from shoulders.
    pub(super) fn offsets(&self) -> [[f32; 4]; 2] {
        if !self.ready {
            return [[0.; 4]; 2];
        }
        let s = self.p[0];
        [
            [
                self.p[1][0] - s[0],
                self.p[1][1] - (s[1] - SEG),
                self.p[1][2] - s[2],
                0.0,
            ],
            [
                self.p[2][0] - s[0],
                self.p[2][1] - (s[1] - SEG * 2.0),
                self.p[2][2] - s[2],
                0.0,
            ],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Mesh, clay, heroes, models};
    use rumble_sim::*;

    fn assert_copy<T: Copy>() {}

    #[test]
    fn cape_is_stack_only_and_starts_zero() {
        assert_copy::<Cape>();
        let cape = Cape::default();
        assert_eq!(cape.offsets(), [[0.; 4]; 2]);
    }

    #[test]
    fn trails_behind_when_running() {
        let mut cape = Cape::default();
        let back = [-1.0, 0.0, 0.0];
        let speed = V(6.0, 0.0);
        let dt = 1.0 / 60.0;
        let mut x = 0.0;
        for _ in 0..90 {
            x += speed.0 * dt;
            cape.step(dt, [x, 1.4, 0.0], back, speed, 0.0);
        }
        let [mid, hem] = cape.offsets();
        // Trails behind (negative x = along back) and lifts upward (positive y).
        assert!(mid[0] < -0.15, "mid should trail: {mid:?}");
        assert!(hem[0] < mid[0] - 0.15, "hem should trail further: {hem:?}");
        assert!(
            mid[1] > 0.05 && hem[1] > mid[1],
            "cape should lift: {mid:?} {hem:?}"
        );
        assert_eq!((mid[3], hem[3]), (0.0, 0.0));
        // Limited stretch.
        assert!((len(less(cape.p[1], cape.p[0])) - SEG).abs() < 0.03);
        assert!((len(less(cape.p[2], cape.p[1])) - SEG).abs() < 0.03);
    }

    #[test]
    fn swings_through_when_stopping_and_settles() {
        let mut cape = Cape::default();
        let back = [-1.0, 0.0, 0.0];
        let dt = 1.0 / 60.0;
        let mut x = 0.0;
        for _ in 0..80 {
            x += 6.0 * dt;
            cape.step(dt, [x, 1.4, 0.0], back, V(6.0, 0.0), 0.0);
        }
        let trailing = cape.offsets()[1][0];
        assert!(trailing < -0.3, "expected trailing cape: {trailing}");

        // Stop suddenly: inertia should swing the hem forward past vertical (positive x),
        // never penetrating the torso, then settle back near zero.
        let mut max_forward = f32::MIN;
        let body_x = x - back[0] * BODY_OFFSET;
        for _ in 0..180 {
            cape.step(dt, [x, 1.4, 0.0], back, V(0.0, 0.0), 0.0);
            let [_, hem] = cape.offsets();
            max_forward = max_forward.max(hem[0]);
            for i in 1..=2 {
                let d = (cape.p[i][0] - body_x).hypot(cape.p[i][2]);
                assert!(d >= BODY_RADIUS - 1e-3, "entered body: d={d}");
            }
        }
        assert!(
            max_forward > 0.01,
            "expected forward swing-through on stop, got max_forward={max_forward}"
        );
        let [mid, hem] = cape.offsets();
        assert!(
            len([mid[0], mid[1], mid[2]]) < 0.02,
            "mid did not settle: {mid:?}"
        );
        assert!(
            len([hem[0], hem[1], hem[2]]) < 0.02,
            "hem did not settle: {hem:?}"
        );
    }

    #[test]
    fn swings_around_body_when_turning_and_never_enters_body() {
        let mut cape = Cape::default();
        let dt = 1.0 / 60.0;
        let mut pos = [0.0, 1.4, 0.0];
        // Run east (+x), back is west (-x).
        for _ in 0..60 {
            pos[0] += 6.0 * dt;
            cape.step(dt, pos, [-1.0, 0.0, 0.0], V(6.0, 0.0), 0.0);
        }
        // Sharp 90-degree turn to face south (+z), back is north (-z).
        let back = [0.0, 0.0, -1.0];
        let mut max_side = 0.0f32;
        for _ in 0..180 {
            cape.step(dt, pos, back, V(0.0, 0.0), 0.0);
            let [_, hem] = cape.offsets();
            max_side = max_side.max(hem[0].abs());
            let body = [
                pos[0] - back[0] * BODY_OFFSET,
                pos[2] - back[2] * BODY_OFFSET,
            ];
            for i in 1..=2 {
                let d = (cape.p[i][0] - body[0]).hypot(cape.p[i][2] - body[1]);
                assert!(d >= BODY_RADIUS - 1e-3, "entered body on turn: d={d}");
            }
        }
        assert!(
            max_side > 0.15,
            "expected lateral swing on turn: {max_side}"
        );
        // Also verify backpedaling never pushes the cape through the torso.
        for _ in 0..90 {
            pos[2] -= 5.0 * dt;
            cape.step(dt, pos, back, V(0.0, -5.0), 0.0);
            let body = [
                pos[0] - back[0] * BODY_OFFSET,
                pos[2] - back[2] * BODY_OFFSET,
            ];
            for i in 1..=2 {
                let d = (cape.p[i][0] - body[0]).hypot(cape.p[i][2] - body[1]);
                assert!(d >= BODY_RADIUS - 1e-3, "entered body backpedaling: d={d}");
            }
        }
    }

    #[test]
    fn never_enters_floor() {
        let mut cape = Cape::default();
        let floor = 1.5;
        let dt = 1.0 / 60.0;
        for step in 0..120 {
            let y = floor + 1.4 - (step as f32 / 60.0).min(1.0) * 1.1;
            cape.step(dt, [0.0, y, 0.0], [-1.0, 0.0, 0.0], V(0.0, 0.0), floor);
            assert!(cape.p[1][1] >= floor + FLOOR_CLEAR - 1e-4);
            assert!(cape.p[2][1] >= floor + FLOOR_CLEAR - 1e-4);
        }
        // When low to the floor, the hem offset lifts upward so vertices stay above ground.
        let [_, hem] = cape.offsets();
        assert!(hem[1] > 0.3, "expected upward hem lift near floor: {hem:?}");
    }

    #[test]
    fn stable_across_framerates_and_dt_range() {
        let run = |hz: usize| {
            let mut cape = Cape::default();
            let dt = 1.0 / hz as f32;
            let mut x = 0.0;
            for _ in 0..hz {
                x += 5.5 * dt;
                cape.step(dt, [x, 1.4, 0.0], [-1.0, 0.0, 0.0], V(5.5, 0.0), 0.0);
                for pt in cape.p {
                    assert!(pt.iter().all(|v| v.is_finite()));
                }
                assert!(len(less(cape.p[1], cape.p[0])) <= SEG * 1.06);
                assert!(len(less(cape.p[2], cape.p[1])) <= SEG * 1.06);
            }
            cape.offsets()[1]
        };
        let r30 = run(30);
        let r60 = run(60);
        let r144 = run(144);
        assert!(
            (r30[0] - r60[0]).abs() < 0.05,
            "30 vs 60 Hz: {r30:?} vs {r60:?}"
        );
        assert!(
            (r60[0] - r144[0]).abs() < 0.05,
            "60 vs 144 Hz: {r60:?} vs {r144:?}"
        );

        // Edge dt values: 0 and 0.5 s hitch.
        let mut cape = Cape::default();
        cape.step(0.0, [1.0, 1.4, 2.0], [-1.0, 0.0, 0.0], V(0.0, 0.0), 0.0);
        assert_eq!(cape.offsets(), [[0.; 4]; 2]);
        cape.step(0.5, [3.0, 1.4, 2.0], [-1.0, 0.0, 0.0], V(4.0, 0.0), 0.0);
        for row in cape.offsets() {
            assert!(row.iter().all(|v| v.is_finite()));
        }
        assert!(len(less(cape.p[1], cape.p[0])) <= SEG * 1.06);
        assert!(len(less(cape.p[2], cape.p[1])) <= SEG * 1.06);
    }

    #[test]
    fn act_cape_reaches_cloaked_heroes_only() {
        let offsets = [[-0.2, 0.08, 0.05, 0.0], [-0.45, 0.22, 0.1, 0.0]];
        for hero in [1u8, 2u8] {
            let p = Player {
                id: hero as u32,
                hero,
                dir: V(1., 0.),
                slot: 2,
                hp: 100,
                ..Default::default()
            };
            let mut m = Mesh::default();
            models::operator(
                &mut m,
                &p,
                &crate::render::gait::Gait::default(),
                models::Act {
                    t: 1.,
                    cape: offsets,
                    ..Default::default()
                },
            );
            let mut found_cape = false;
            for i in &m.1 {
                if i.clay == 0 {
                    continue;
                }
                let (_, part, _) = heroes::unclay(i.clay as usize - 1);
                if clay::PARTS[part] == "CAPE" {
                    found_cape = true;
                    if hero == 1 {
                        // Hero 1's CAPE slot is a rigid jetpack, not cloth.
                        assert_eq!(&i.data[20..28], &[0.; 8]);
                    } else {
                        assert_eq!(&i.data[20..23], &offsets[0][..3]);
                        assert_eq!(&i.data[24..27], &offsets[1][..3]);
                        assert!(i.data[23] < 0.0);
                    }
                }
            }
            assert!(found_cape);
        }
    }
}
