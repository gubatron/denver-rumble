use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
// Styles, shared with the drawing in `client/src/render/stages/confluence.rs`.
const WAVE: u32 = 1;
const GEYSER: u32 = 2;
const BURROW: u32 = 3;
const KAYAKS: u32 = 4;
const SLAM: u32 = 5;
/// Anyone higher than this is above the water.
const OVER: f32 = 1.1;
const CYCLE: u32 = 460;
const FLOOD: u32 = 180;
/// Ticks between two rows of a wave, and their distance. They must not overlap.
const ROW: u32 = 9;
const WIDE: f32 = 6.2;
/// Ticks to raise the claws, and to dig in or out.
const RAISE: u32 = 28;
const DIG: u32 = 18;

/// A crawdad of state. He wades after people, slams his claws and calls the river.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let id = g.s.players[i].id;
    if g.s.players[i].aboard {
        // Underground, where nobody can hit him.
        let hole =
            g.s.shots
                .iter()
                .find(|b| b.owner == id && b.style == BURROW && b.time > b.after)
                .map(|b| b.end);
        if let Some(at) = hole {
            g.place(i, at);
        } else {
            g.s.players[i].aboard = false;
            g.s.players[i].speed = DIG;
        }
        return;
    }
    let angry = g.angry(i);
    let t = beat % CYCLE;
    let a = &mut g.s.players[i];
    let from = a.p;
    a.moving = false;
    // For the client: `load` while the claws rise, `rapid` while they are in the
    // ground, `speed` for how deep he is and `sprinting` while he conducts the river.
    a.rapid = a.rapid.saturating_sub(1);
    if a.load == 1 {
        a.rapid = 12;
    }
    a.load = a.load.saturating_sub(1);
    a.sprinting = (FLOOD - 20..FLOOD + 85).contains(&t);
    let diving = angry && (400..=400 + DIG).contains(&t);
    a.speed = if diving {
        t - 400
    } else {
        a.speed.saturating_sub(1)
    };
    let busy = a.load + a.rapid + a.speed > 0 || a.sprinting || diving;
    let near = g.nearest(from);
    if t == 45 || t == 115 || t == 350 {
        if let Some(at) = near {
            g.face(i, at);
        }
        slam(g, i, angry);
    } else if !busy {
        if let Some(at) = near {
            if (at - from).len() > 4.5 {
                g.walk(i, at, if angry { 4.2 } else { 3.4 });
            } else {
                g.face(i, at);
            }
        }
    }
    flood(g, i, t, beat / CYCLE, angry);
    if t == 300 || t == 324 {
        geysers(g, i, t == 324);
    }
    if diving && t == 400 + DIG {
        let at = near.unwrap_or(from);
        let shot = g.mark(i, at, 4.4, 40, 44);
        shot.style = BURROW;
        g.s.players[i].aboard = true;
    }
}
/// Both claws come down in front of him. When he is angry the ground cracks further out.
fn slam(g: &mut Game, i: usize, angry: bool) {
    g.s.players[i].load = RAISE;
    let (p, d) = (g.s.players[i].p, g.s.players[i].dir);
    let side = V(-d.1, d.0);
    for s in [-1., 1.] {
        let spot = p + d * 3.7 + side * (2.5 * s);
        g.mark(i, spot, 3., 36, RAISE).style = SLAM;
        if angry {
            let spot = p + d * 8.6 + side * (3.4 * s);
            g.mark(i, spot, 3., 30, RAISE + 14).style = SLAM;
        }
    }
}
/// A wall of water crosses the whole park, one row after the other.
fn flood(g: &mut Game, i: usize, t: u32, round: u32, angry: bool) {
    // From the north, then the south. Angry rivers also come from the sides.
    let along = angry && round % 2 == 1;
    let (reach, half) = if along { (X, Z) } else { (Z, X) };
    let rows = (2. * reach / WIDE).ceil() as u32;
    if t < FLOOD || (t - FLOOD) % ROW != 0 || (t - FLOOD) / ROW >= rows {
        return;
    }
    let way = if round / 2 % 2 == 0 { 1. } else { -1. };
    let at = ((t - FLOOD) / ROW) as f32 * WIDE + WIDE / 2. - reach;
    // The water runs to the left of the line from the first end to the second.
    let (a, b) = if along {
        (V(at * way, half * way), V(at * way, -half * way))
    } else {
        (V(-half * way, at * way), V(half * way, at * way))
    };
    let shot = g.lane(i, a, b, WIDE / 2. - 0.05, 28, 38);
    shot.style = WAVE;
    shot.reach = OVER;
}
/// Bubbles on the black squares of a chessboard, then on the white ones.
fn geysers(g: &mut Game, i: usize, white: bool) {
    if !white {
        // Both halves of the pattern share one center.
        let from = g.s.players[i].p;
        g.s.players[i].recoil = g.anyone().unwrap_or(from);
    }
    let center = g.s.players[i].recoil;
    for n in 0..25 {
        if (n % 2 == 1) == white {
            let cell = V((n % 5) as f32 - 2., (n / 5) as f32 - 2.);
            let shot = g.mark(i, center + cell * 4.4, 2.1, 28, 32);
            shot.style = GEYSER;
        }
    }
}
/// A kayak class comes down the rapids and does not brake.
fn always(g: &mut Game, beat: u32) {
    // The boss brings enough water of his own.
    let calm = g.s.coop.as_ref().is_some_and(|c| c.phase == Phase::Boss);
    if calm || beat < 11 * HZ || beat % (11 * HZ) != 0 {
        return;
    }
    let guide =
        g.s.players
            .iter()
            .position(|p| p.team == 1 && p.dead == 0 && !p.role.is_target());
    if let Some(i) = guide {
        let (a, b) = (V(0., 1.) * SCALE, V(0., 22.) * SCALE);
        let shot = g.lane(i, a, b, 2.6, 20, 40);
        shot.style = KAYAKS;
        (shot.reach, shot.chill) = (OVER, 40);
    }
}
