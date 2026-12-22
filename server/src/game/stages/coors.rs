use super::*;
pub(super) const SCRIPT: Script = Script { boss, always: calm };
fn boss(g: &mut Game, i: usize, beat: u32) {
    if beat % 120 == 60 {
        g.pulse(i);
    }
}
