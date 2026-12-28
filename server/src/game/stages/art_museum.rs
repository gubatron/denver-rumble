use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
// Must match the pictures in the client's stage of the same name.
const SHOUT: u32 = 1;
const FRAME: u32 = 2;
const POINT: u32 = 3;
const SPIKE: u32 = 4;
const BROOM: u32 = 5;
const STAMP: u32 = 6;
const SPACE: u32 = 7;

/// The Struggle Sessionist walks the open ground between the big frame and the name wall. It takes turns:
/// shout, frame people, then surround somebody with pointing fingers.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let angry = g.angry(i);
    let round = if angry { 112 } else { 140 };
    let (turn, now) = (beat / round % 3, beat % round);
    let from = g.s.players[i].p;
    g.s.players[i].load = g.s.players[i].load.saturating_sub(1);
    // It holds still while it shouts, so the lanes stay where they were drawn.
    if turn != 0 || !(18..88).contains(&now) {
        if let Some(at) = g.nearest(from) {
            let x = at.0.clamp(-6.5 * SCALE, 6.5 * SCALE);
            let row = V(x, 5.6 * SCALE);
            let near = (at - from).len() < 6.;
            if near || now > 88 || g.walk(i, row, if angry { 3.6 } else { 2.6 }) {
                g.s.players[i].moving = false;
            }
            g.face(i, at);
        }
    }
    match (turn, now) {
        (0, 20) => shout(g, i, &[-0.44, 0., 0.44], 34),
        // Whoever stepped into a gap has to step again.
        (0, 48) if angry => shout(g, i, &[-0.66, -0.22, 0.22, 0.66], 30),
        (1, 15 | 40 | 65) => {
            g.s.players[i].load = 20;
            for at in g.marks() {
                let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 1.5;
                let shot = g.mark(i, at + wide, 2.2, 20, 34);
                shot.style = FRAME;
                shot.chill = 2 * HZ;
                linger(shot, 20);
            }
        }
        (2, 10) => {
            g.s.players[i].load = 70;
            for _ in 0..1 + g.s.humans() / 4 {
                if let Some(at) = g.anyone() {
                    session(g, i, at);
                }
            }
        }
        _ => {}
    }
    // It insists on its personal space. Back off when the circle appears.
    if now == 92 && g.nearest(from).is_some_and(|at| (at - from).len() < 6.) {
        g.s.players[i].load = 26;
        g.mark(i, from, 5.2, 30, 26).style = SPACE;
    }
    // Below half health the installation expands.
    if angry && now == 78 {
        for _ in 0..1 + g.s.humans() / 3 {
            if let Some(at) = g.anyone() {
                spikes(g, i, at);
            }
        }
    }
}
/// Keep something in sight for longer after it strikes.
fn linger(shot: &mut Shot, ticks: u32) {
    shot.time += ticks;
    shot.span += ticks;
    shot.after += ticks;
}
/// Denunciations fan out from the megaphone. Solid cover stops them.
fn shout(g: &mut Game, i: usize, fan: &[f32], ticks: u32) {
    let (from, dir) = (g.s.players[i].p, g.s.players[i].dir);
    g.s.players[i].load = ticks;
    for &a in fan {
        let d = dir.rot(a);
        let far = ray(&g.walls, from, d, 25., 0., 0.);
        g.lane(i, from + d * 1.5, from + d * far.max(3.), 1.35, 27, ticks)
            .style = SHOUT;
    }
}
/// Fingers close in around one place from outside. One side stays open.
fn session(g: &mut Game, i: usize, at: V) {
    let gap = g.rng() * std::f32::consts::TAU;
    for (far, n, free, ticks) in [(6.3, 13, 2, 42), (3.4, 7, 1, 60)] {
        for k in free..=n - free {
            let a = gap + k as f32 * std::f32::consts::TAU / n as f32;
            let spot = at + V(far, 0.).rot(a);
            // Fingers outside the arena would pile up on its edge.
            if (spot - spot.bounded(g.s.half())).len() < 0.1 {
                g.mark(i, spot, 1.65, 18, ticks).style = POINT;
            }
        }
    }
    g.mark(i, at, 2.7, 36, 80).style = STAMP;
}
/// Titanium grows out of the ground, one spike after the other, towards somebody.
fn spikes(g: &mut Game, i: usize, at: V) {
    let from = g.s.players[i].p;
    let d = (at - from).unit();
    for k in 0..9 {
        let spot = from + d * (2.6 + k as f32 * 2.1);
        if (spot - spot.bounded(g.s.half())).len() < 0.1 {
            g.mark(i, spot, 1.4, 24, 26 + k * 4).style = SPIKE;
        }
    }
}
/// The giant broom next door cleans up between fights.
fn always(g: &mut Game, tick: u32) {
    let boss = g.s.coop.as_ref().is_some_and(|c| c.phase == Phase::Boss);
    if boss || tick % (24 * HZ) != 14 * HZ {
        return;
    }
    let foe = |p: &Player| p.team == 1 && p.dead == 0;
    let (Some(i), Some(at)) = (g.s.players.iter().position(foe), g.anyone()) else {
        return;
    };
    // Short pieces, so that each strikes when the broom gets there.
    let (n, top) = (9, -21. * SCALE);
    let long = -2. * top / n as f32;
    for k in 0..n {
        let z = top + k as f32 * long;
        let shot = g.lane(i, V(at.0, z), V(at.0, z + long), 1.6, 18, 45 + k * 5);
        shot.style = BROOM;
    }
}
