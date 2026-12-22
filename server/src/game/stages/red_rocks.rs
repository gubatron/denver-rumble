use super::*;
pub(super) const SCRIPT: Script = Script { boss, always: calm };
/// DJ Marx paces the stage, throws records and drops the bass.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let deck = V(0., -17. * SCALE);
    let sway = (beat as f32 / HZ as f32 * 0.7).sin() * 7. * SCALE;
    g.place(i, deck + V(sway, 0.));
    let from = g.s.players[i].p;
    if let Some(at) = g.nearest(from) {
        g.face(i, at);
    }
    let angry = g.angry(i);
    if beat % if angry { 85 } else { 130 } == 60 {
        g.pulse(i);
    }
    if beat % if angry { 45 } else { 70 } == 20 {
        for _ in 0..1 + g.s.humans() / 3 {
            let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 3.;
            if let Some(at) = g.anyone() {
                g.lob(i, at + wide, 3.5, 45, 42);
            }
        }
    }
}
