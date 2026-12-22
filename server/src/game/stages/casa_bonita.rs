use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// What the boss is doing. The client picks his pose from the same numbers in `slot`,
/// with `load` ticks left out of `fuel`.
const HOP: u8 = 0;
const SQUIRT: u8 = 1;
const SHARE: u8 = 2;
const CLIFF: u8 = 3;
const DIVE: u8 = 4;
const SPLAT: u8 = 5;
/// What his attacks look like, in `Shot::style`.
const HONEY: u32 = 1;
const FLOP: u32 = 2;
const DYNAMITE: u32 = 3;
/// Honey stays on the floor this long.
const STICKY: u32 = 6 * HZ;
/// The circle under him stops moving this long before he lands.
const LOCK: u32 = 32;
const SKY: f32 = 14.;
const ROUTINE: [u8; 7] = [HOP, SQUIRT, HOP, SHARE, HOP, SQUIRT, CLIFF];

/// He bounces around the plaza, spills honey and shares his sopapillas with everyone.
/// Then he climbs the divers' cliff and belly flops.
fn boss(g: &mut Game, i: usize, beat: u32) {
    honey(g);
    if beat == 0 {
        begin(g, i, CLIFF);
    }
    let a = &mut g.s.players[i];
    a.load = a.load.saturating_sub(1);
    let (left, all, id) = (a.load, a.fuel.max(1), a.id);
    let done = all - left;
    let (from, to) = (a.recoil, a.landing);
    match a.slot {
        HOP => leap(g, i, from, to, done as f32 / 24., 2.4),
        SQUIRT => {
            look(g, i);
            if done == 18 {
                squirt(g, i);
            }
        }
        SHARE => {
            look(g, i);
            // To each the same, whether they are hungry or not.
            if done == 30 || done == 48 {
                for at in g.marks() {
                    let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 3.;
                    g.lob(i, at + wide, 2.7, 20, 38);
                }
            }
        }
        CLIFF => {
            leap(g, i, from, to, done as f32 / 30., 5.);
            if done > 30 {
                look(g, i);
            }
        }
        DIVE => {
            let mine =
                |b: &&mut Shot| b.owner == id && b.style == FLOP && b.time > b.after && b.time > 0;
            let chase = g.nearest(to);
            let mut at = to;
            if let Some(b) = g.s.shots.iter_mut().find(mine) {
                if let (true, Some(goal)) = (left > LOCK, chase) {
                    // A little slower than a player on foot.
                    let way = goal - b.end;
                    b.end = b.end + way.unit() * way.len().min(5.4 / HZ as f32);
                    b.end_h = surface(&g.walls, b.end);
                }
                at = b.end;
            }
            g.s.players[i].landing = at;
            let up = (done as f32 / 16.).min(1.);
            let start = g.s.players[i].lift;
            let floor = surface(&g.walls, at);
            let down = (1. - left as f32 / 13.).clamp(0., 1.);
            g.place(i, from + (at - from) * up);
            let high = start + (SKY - start) * (1. - (1. - up) * (1. - up));
            g.s.players[i].height = high + (floor - high) * down * down;
        }
        _ => {}
    }
    if left == 0 {
        next(g, i);
    }
}
fn next(g: &mut Game, i: usize) {
    let angry = g.angry(i);
    let a = &mut g.s.players[i];
    match a.slot {
        CLIFF => {
            // How many more times he bounces after this dive.
            a.ammo[1] = if angry { 2 } else { 0 };
            begin(g, i, DIVE);
        }
        DIVE if a.ammo[1] > 0 => {
            a.ammo[1] -= 1;
            begin(g, i, DIVE);
        }
        DIVE => begin(g, i, SPLAT),
        _ => {
            let n = a.ammo[0] as usize % ROUTINE.len();
            a.ammo[0] = (n as u8 + 1) % ROUTINE.len() as u8;
            begin(g, i, ROUTINE[n]);
        }
    }
}
fn begin(g: &mut Game, i: usize, act: u8) {
    let angry = g.angry(i);
    let p = g.s.players[i].p;
    let ticks = match act {
        HOP => 34,
        SQUIRT => 48,
        SHARE => 76,
        CLIFF => 58,
        DIVE => 84,
        _ => 75,
    };
    let mut to = p;
    match act {
        HOP => {
            // Close enough to be a nuisance, never on top of anyone.
            if let Some(at) = g.nearest(p) {
                let way = at - p;
                let far = (way.len() - 5.).clamp(-3., 9.);
                let spot = p + way.unit().rot((g.rng() - 0.5) * 1.2) * far;
                to = g.clearing(spot, false).unwrap_or(p);
                g.face(i, at);
            }
        }
        CLIFF => to = V(-21., -20.6) * SCALE,
        DIVE => {
            to = g.anyone().unwrap_or(p);
            let shot = g.mark(i, to, if angry { 5. } else { 5.6 }, 42, ticks);
            (shot.style, shot.start_h) = (FLOP, 0.);
        }
        _ => {}
    }
    let a = &mut g.s.players[i];
    (a.slot, a.load, a.fuel) = (act, ticks, ticks);
    (a.recoil, a.landing, a.lift) = (p, to, a.height);
}
/// Along an arc that clears whatever is in between. `u` past 1 means he has landed.
fn leap(g: &mut Game, i: usize, from: V, to: V, u: f32, peak: f32) {
    let u = u.min(1.);
    let floor = surface(&g.walls, to);
    let between = (1..8).map(|n| surface(&g.walls, from + (to - from) * (n as f32 / 8.)));
    let peak = peak + between.fold(0., f32::max).min(6.);
    g.place(i, from + (to - from) * u);
    let a = &mut g.s.players[i];
    a.height = a.lift + (floor - a.lift) * u + peak * 4. * u * (1. - u);
}
fn look(g: &mut Game, i: usize) {
    if let Some(at) = g.nearest(g.s.players[i].p) {
        g.face(i, at);
    }
}
fn squirt(g: &mut Game, i: usize) {
    let near = g.nearest(g.s.players[i].p);
    for n in 0..3 + g.s.humans() / 2 {
        let at = if n == 0 { near } else { g.anyone() };
        let wide = V(g.rng() - 0.5, g.rng() - 0.5) * if n == 0 { 1. } else { 9. };
        let Some(at) = at else { return };
        let end_h = surface(&g.walls, at + wide);
        let shot = g.mark(i, at + wide, 2.5, 14, 34);
        shot.end_h = end_h;
        (shot.style, shot.chill, shot.reach) = (HONEY, HZ, end_h + 1.);
        shot.after = STICKY;
        shot.time += STICKY - HZ / 2;
        shot.span = shot.time;
    }
}
/// Whoever walks through a puddle walks slowly.
fn honey(g: &mut Game) {
    for b in &g.s.shots {
        if b.style != HONEY || b.time > b.after {
            continue;
        }
        for p in g.s.players.iter_mut().filter(|p| p.team == 0) {
            if p.height < b.end_h + 0.6 && (p.p - b.end).len() < b.size {
                p.slow = p.slow.max(6);
            }
        }
    }
}
/// Hot sopapillas fly out of the kitchen, and Black Bart brought dynamite.
fn always(g: &mut Game, t: u32) {
    let Some(phase) = g.s.coop.as_ref().map(|c| c.phase) else {
        return;
    };
    let live =
        |f: fn(Role) -> bool| move |p: &Player| p.bot && p.team == 1 && p.dead == 0 && f(p.role);
    let bart = live(|r| matches!(r, Role::Elite(_)));
    if let Some(i) = g.s.players.iter().position(bart) {
        if t % 100 == 50 {
            if let Some(at) = g.nearest(g.s.players[i].p) {
                g.lob(i, at, 3.2, 30, 40).style = DYNAMITE;
            }
        }
        return;
    }
    if phase != Phase::Boss && t > 10 * HZ && t % (9 * HZ) == 0 {
        if let (Some(i), Some(at)) = (g.s.players.iter().position(live(|_| true)), g.anyone()) {
            let shot = g.lob(i, at, 2.7, 20, 50);
            (shot.p, shot.start_h) = (V(0., -18.6) * SCALE, 5.);
        }
    }
}
