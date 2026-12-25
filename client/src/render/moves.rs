//! What the champions' signature moves look like. See `rumble_sim::MOVES`.
use super::*;

/// Draws one piece of a move. `by` is whoever made it, if they are still here.
pub(super) fn draw(
    m: &mut Mesh,
    puffs: &mut Mesh,
    b: &Shot,
    by: Option<&Player>,
    sub_tick: f32,
    t: f32,
) {
    let _ = (m, puffs, b, by, sub_tick, t);
}
