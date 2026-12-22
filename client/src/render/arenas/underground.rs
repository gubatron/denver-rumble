use super::*;
use crate::render::light::toward;
// A placeholder hall. The stage team replaces it.
pub(super) const ARENA: Arena = Arena {
    area: "Under Denver International Airport",
    focus: V(0., 0.),
    reach: 33.,
    ground: 0x56505a,
    env,
    signs: &[(0., 0., 4., 14., 0x60ff80)],
    build: |_, _| {},
    live: |_, _, _| {},
};
fn env() -> Env {
    Env {
        sun: toward(-0.4, 0.9, 0.3),
        sun_color: [1.6, 1.8, 2.2],
        sky: [0.3, 0.5, 0.5],
        ground: [0.2, 0.2, 0.2],
        backdrop: [0.01, 0.015, 0.02],
        exposure: 0.9,
        wet: 0.4,
        lamps: 2.,
        tints: [[0.95, 1.03, 1.0], [1.0, 1.0, 1.0]],
    }
}
