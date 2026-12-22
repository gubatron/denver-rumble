use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
// Styles, shared with the drawing in `client/src/render/stages/meow_wolf.rs`.
const PORTAL: u32 = 1;
const FALSE_PORTAL: u32 = 2;
const GAZE: u32 = 3;
const GLITTER: u32 = 4;
const HUBCAP: u32 = 5;
/// Places with room to fight, in the drawing grid.
const SPOTS: [V; 7] = [
    V(0., 6.5),
    V(0., 14.5),
    V(-12.5, 12.5),
    V(12.5, 12.5),
    V(-9., 6.),
    V(9., 6.),
    V(0., 19.),
];
/// Ticks to shrink away, and to grow back.
const FADE: u32 = 10;
const CYCLE: u32 = 330;
const FAN: u32 = 95;
const LANES: u32 = 7;
/// Ticks between two lanes of the fan, and the warning before each.
const STEP: u32 = 9;
const WARN: u32 = 30;

/// A painting that blinks from portal to portal and sweeps the plaza with its eye.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let id = g.s.players[i].id;
    let mine: Vec<Shot> =
        g.s.shots
            .iter()
            .filter(|b| b.owner == id && b.kind == STRIKE && b.time >= b.after)
            .copied()
            .collect();
    // `load` tells the client how far it has faded.
    g.s.players[i].load = g.s.players[i].load.saturating_sub(1);
    for b in mine {
        let left = b.time - b.after;
        if b.style == PORTAL && left == 0 {
            g.place(i, b.end);
            g.s.players[i].load = FADE;
        } else if b.style == PORTAL && left <= FADE {
            g.s.players[i].load = FADE + 1 - left;
        } else if b.style == FALSE_PORTAL && left == 0 {
            copy(g, b.end);
        }
    }
    let angry = g.angry(i);
    let from = g.s.players[i].p;
    let t = beat % CYCLE;
    let turn = if beat / CYCLE % 2 == 0 { 0.38 } else { -0.38 };
    if t == 35 || t == 205 {
        blink(g, i, if angry { 2 } else { 1 });
    }
    if t == FAN {
        // Start to one side of the closest player and sweep across.
        let at = g.nearest(from).unwrap_or(V(0., 30.));
        g.s.players[i].recoil = (at - from).unit().rot(-turn * (LANES / 2) as f32);
    }
    let first = g.s.players[i].recoil;
    let sweep = FAN..FAN + STEP * LANES + WARN;
    if sweep.contains(&t) {
        let k = (t - FAN) / STEP;
        if (t - FAN) % STEP == 0 && k < LANES {
            let d = first.rot(turn * k as f32);
            gaze(g, i, d);
            if angry {
                // The face on its back has woken up too.
                gaze(g, i, d * -1.);
            }
        }
        // The eye follows the lane that is about to burn.
        let seen = (t as f32 - (FAN + WARN) as f32).max(0.) / STEP as f32;
        g.face(i, from + first.rot(turn * seen.min(LANES as f32 - 1.)));
    } else if !(280..315).contains(&t) {
        if let Some(at) = g.nearest(from) {
            g.face(i, at);
        }
    }
    if t == 280 {
        // A hard stare at a few people at once.
        let mut marks = g.marks();
        marks.sort_by(|a, b| (*a - from).len().total_cmp(&(*b - from).len()));
        for at in marks.into_iter().take(3) {
            gaze(g, i, (at - from).unit());
        }
    }
    if angry && t >= 225 && t < 275 && t % 7 == 0 {
        let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 9.;
        if let Some(at) = g.anyone() {
            let shot = g.mark(i, at + wide, 2.6, 24, 32);
            (shot.style, shot.chill) = (GLITTER, 45);
        }
    }
}
/// Open a portal to jump through, and some that only let copies out.
fn blink(g: &mut Game, i: usize, copies: usize) {
    let here = g.s.players[i].p;
    let mut free: Vec<V> = SPOTS
        .iter()
        .map(|&s| s * SCALE)
        .filter(|&s| (s - here).len() > 4.)
        .collect();
    for n in 0..=copies {
        if free.is_empty() {
            return;
        }
        let k = (g.rng() * free.len() as f32) as usize;
        let at = free.swap_remove(k.min(free.len() - 1));
        let shot = g.mark(i, at, 3.2, 30, 38);
        shot.style = if n == 0 { PORTAL } else { FALSE_PORTAL };
    }
}
fn copy(g: &mut Game, at: V) {
    let level = g.s.level;
    let role = Role::Minion(level);
    let here =
        g.s.players
            .iter()
            .filter(|p| p.role == role && p.dead == 0)
            .count();
    if here < 2 + g.s.humans() / 2 {
        g.send_in(role, stage(level).minion.name, at, 0.);
    }
}
/// One lane of the eye beam. It stops at the first thing tall enough to hide behind.
fn gaze(g: &mut Game, i: usize, d: V) {
    let from = g.s.players[i].p;
    let far = ray(&g.walls, from, d, 24., 0., 0.).max(1.5);
    g.lane(i, from, from + d * far, 1.25, 26, WARN).style = GAZE;
}
/// Things fall off the highway. Everyone who drives in Denver knows this.
fn always(g: &mut Game, beat: u32) {
    if beat < 11 * HZ || beat % (9 * HZ) != 0 {
        return;
    }
    let driver =
        g.s.players
            .iter()
            .position(|p| p.team == 1 && p.dead == 0 && !p.role.is_target());
    let (Some(i), Some(at)) = (driver, g.anyone()) else {
        return;
    };
    let at = at + V(g.rng() - 0.5, g.rng() - 0.5) * 7.;
    let shot = g.lob(i, at, 2.2, 20, 48);
    shot.style = HUBCAP;
    shot.p = V(17. * SCALE * at.0.signum(), at.1);
    shot.start_h = 10.;
}
