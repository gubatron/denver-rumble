use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// Styles that `client/src/render/stages/union_station.rs` draws.
const TRAIN: u32 = 1;
const TICKET: u32 = 2;
const STEAM: u32 = 3;
const COLD: u32 = 4;
/// Half the width of a ghost train, its length, and how long it takes to pass.
const WIDE: f32 = 2.2;
const LONG: f32 = 24.;
const PASS: u32 = 34;

/// Between fights: the ghost lady's cold spots, and a train through the objective.
fn always(g: &mut Game, beat: u32) {
    roll(g);
    let phase = g.s.coop.as_ref().map(|c| c.phase);
    let find =
        |g: &Game, f: fn(Role) -> bool| g.s.players.iter().position(|p| f(p.role) && p.dead == 0);
    if phase == Some(Phase::Wave) && beat % 90 == 40 {
        if let Some(i) = find(g, |r| matches!(r, Role::Elite(_))) {
            if let Some(at) = g.nearest(g.s.players[i].p) {
                let shot = g.mark(i, at, 2.8, 14, 30);
                (shot.style, shot.chill) = (COLD, 2 * HZ);
            }
        }
    }
    if phase == Some(Phase::Objective) && beat % 420 == 310 {
        if let Some(i) = find(g, Role::is_target) {
            let at = g.s.players[i].p;
            // Weaker than his own trains. A warning of what is coming.
            train(g, i, at, beat % 840 > 420, 54, 20);
        }
    }
}
/// Send a ghost train through `at`, along the front of the station or straight out of it.
fn train(g: &mut Game, i: usize, at: V, out: bool, warn: u32, power: i32) {
    let (from, to) = if out {
        let x = at.0.clamp(-X + 3., X - 3.);
        (V(x, -14.5 * SCALE), V(x, Z))
    } else {
        let z = at.1.clamp(-12. * SCALE, Z - 3.);
        (V(-X, z), V(X, z))
    };
    let shot = g.lane(i, from, to, WIDE, power, warn);
    shot.style = TRAIN;
    // Jetpacks clear the roof.
    shot.reach = 3.;
    shot.after = PASS;
    shot.span = warn + PASS;
    shot.time = shot.span;
}
/// Trains hit people when they get there, not all along the lane at once.
fn roll(g: &mut Game) {
    for k in 0..g.s.shots.len() {
        let b = g.s.shots[k];
        if b.kind != BEAM || b.style != TRAIN {
            continue;
        }
        if b.time == b.after + 1 {
            // Step past the moment when the whole lane would strike.
            g.s.shots[k].after = b.time;
        }
        if b.time >= b.after {
            continue;
        }
        let lane = b.end - b.p;
        let (len, dir) = (lane.len(), lane.unit());
        let front = |left: u32| (len + LONG) * (1. - left as f32 / PASS as f32);
        let (was, now) = (front(b.time + 1), front(b.time));
        for j in 0..g.s.players.len() {
            let p = &g.s.players[j];
            let off = p.p - b.p;
            let along = off.dot(dir);
            let side = off - dir * along;
            let here = along <= len && along > was && along <= now;
            if p.team == 0 && p.down == 0 && here && side.len() < b.size && p.height <= b.reach {
                g.damage(j, b.owner, 1, b.power, false, dir, 5);
                shove(g, j, dir * 3. + side.unit() * 2.5);
            }
        }
    }
}
/// Slide a player along by this much. Cover stops them.
fn shove(g: &mut Game, j: usize, by: V) {
    let p = &mut g.s.players[j];
    if p.power == 0 {
        (p.recoil, p.recoil_ticks) = (by, KICK_TICKS);
    }
}
/// His loop of track in the drawing grid: place and direction `s` along it. The client
/// draws the same loop.
fn track(mut s: f32) -> (V, V) {
    use std::f32::consts::FRAC_PI_2;
    const HALF: V = V(13., 12.);
    const BEND: f32 = 4.;
    let (long, high) = (2. * (HALF.0 - BEND), 2. * (HALF.1 - BEND));
    s %= 2. * (long + high) + 4. * BEND * FRAC_PI_2;
    let (mut p, mut d) = (V(0., 0.5 - HALF.1), V(1., 0.));
    for leg in [long / 2., high, long, high, long / 2.] {
        if s <= leg {
            return (p + d * s, d);
        }
        s -= leg;
        p = p + d * leg;
        let hub = p + V(-d.1, d.0) * BEND;
        let turn = (s / BEND).min(FRAC_PI_2);
        p = hub + (p - hub).rot(turn);
        d = d.rot(turn);
        if turn < FRAC_PI_2 {
            break;
        }
        s -= BEND * FRAC_PI_2;
    }
    (p, d)
}
/// The People's Conductor steams around his loop. He calls ghost trains, punches tickets
/// and blows off steam. Below half health it is rush hour.
fn boss(g: &mut Game, i: usize, _: u32) {
    let angry = g.angry(i);
    let a = &mut g.s.players[i];
    // `rest` is his own clock and `stride` how far he has come.
    let beat = a.rest;
    a.rest = (beat + 1) % if angry { 270 } else { 290 };
    a.cooldown = a.cooldown.saturating_sub(1);
    // He stands still to build up steam, and shows it.
    let steam = (215..265).contains(&beat);
    a.load = if (215..251).contains(&beat) {
        251 - beat
    } else {
        0
    };
    a.sprinting = angry;
    if steam {
        a.moving = false;
    } else {
        a.stride += if angry { 6.4 } else { 4.6 } / HZ as f32 / SCALE;
        let (at, dir) = track(a.stride);
        a.dir = dir;
        g.place(i, at * SCALE);
    }
    let here = g.s.players[i].p;
    if beat == 30 {
        if let Some(at) = g.anyone() {
            let out = g.rng() < 0.5;
            train(g, i, at, out, 45, 35);
            if angry {
                // Three abreast, then two more through the gaps they left.
                let step = if out { V(1., 0.) } else { V(0., 1.) } * (WIDE * 4.4);
                for s in [-1., 1.] {
                    side_train(g, i, at + step * s, out, 45);
                    side_train(g, i, at + step * (s * 0.5), out, 88);
                }
            }
        }
    }
    let volley = if angry { 3 } else { 2 };
    if (140..140 + volley * 24).contains(&beat) && (beat - 140) % 24 == 0 {
        for _ in 0..1 + g.s.humans() / 2 {
            let off = V(g.rng() - 0.5, g.rng() - 0.5) * 2.5;
            if let Some(at) = g.anyone() {
                g.mark(i, at + off, 2.6, 24, 30).style = TICKET;
            }
        }
    }
    const BURST: f32 = 7.5;
    if beat == 215 {
        g.mark(i, here, BURST, 22, 36).style = STEAM;
    }
    if beat == 251 {
        for j in 0..g.s.players.len() {
            let p = &g.s.players[j];
            let away = p.p - here;
            if p.team == 0 && p.dead == 0 && p.down == 0 && away.len() < BURST {
                shove(g, j, away.unit() * 6.);
            }
        }
    }
}
/// One of several trains side by side, unless its track is off the map.
fn side_train(g: &mut Game, i: usize, at: V, out: bool, warn: u32) {
    let fits = if out {
        at.0.abs() < X - 3.
    } else {
        at.1 > -12. * SCALE && at.1 < Z - 3.
    };
    if fits {
        train(g, i, at, out, warn, 35);
    }
}
