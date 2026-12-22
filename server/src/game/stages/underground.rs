use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
// What the client draws for each attack. The same numbers are in its stage file.
const PLAN: u32 = 1;
const STAMP: u32 = 2;
const TONGUE: u32 = 3;
const SAUCER: u32 = 4;
const RECORD: u32 = 5;
const TRAIN: u32 = 6;
const HONEY: u32 = 7;
const GOOSE: u32 = 8;
const SNIPPY: u32 = 9;
// Poses. A scripted boss has no use for its weapon slot and reload time, so they
// tell the client what it is doing and for how long.
const LICK: u8 = 1;
const DECREE: u8 = 2;
const STOMP: u8 = 3;
const RAGE: u8 = 4;

/// Snippy, the horse the saucers took, gallops through now and then.
fn always(g: &mut Game, beat: u32) {
    let boss = g.s.coop.as_ref().is_some_and(|c| c.phase == Phase::Boss);
    if boss || beat < 11 * HZ || beat % (12 * HZ) != 0 || g.s.players.is_empty() {
        return;
    }
    let Some(at) = g.anyone() else { return };
    let (from, to) = if g.rng() < 0.5 {
        (V(at.0, -Z), V(at.0, Z))
    } else {
        (V(-X, at.1), V(X, at.1))
    };
    let run = g.lane(0, from, to, 1.5, 28, 48);
    // Nobody's horse, so nobody gets the credit.
    (run.style, run.owner) = (SNIPPY, 0);
}
/// The plan has three parts, by health, and each one is stricter.
fn part(p: &Player) -> u32 {
    match p.hp * 3 / p.full().max(1) {
        2.. => 1,
        1 => 2,
        _ => 3,
    }
}
fn boss(g: &mut Game, i: usize, beat: u32) {
    let b = &mut g.s.players[i];
    b.load = b.load.saturating_sub(1);
    let now = part(b);
    if b.saves < now {
        // Remembers which part was announced.
        b.saves = now;
        if now > 1 {
            pose(g, i, RAGE, 50);
            // A breather: the old plan is torn up.
            g.s.shots.retain(|s| s.team == 0);
            let word = [
                "The plan has been revised",
                "Emergency meeting! Attendance is mandatory",
            ];
            g.news(word[now as usize - 2].into());
        }
    }
    let b = &g.s.players[i];
    let (from, busy) = (b.p, b.load > 0);
    if !busy {
        // A slow figure of eight over the seal.
        let a = beat as f32 / HZ as f32 * 0.25;
        let to = V(a.cos() * 5., (a * 2.).sin() * 3.) * SCALE;
        g.walk(i, to, [1.8, 2.2, 2.8][now as usize - 1]);
    } else {
        g.s.players[i].moving = false;
    }
    if let Some(at) = g.nearest(from) {
        g.face(i, at);
    }
    let b = &g.s.players[i];
    if b.slot == RAGE && b.load > 0 {
        return;
    }
    match now {
        1 => match beat % 330 {
            40 => tongue(g, i, 1),
            110 => rows(g, i, 22, 48),
            175 => quota(g, i, 0),
            245 => stomp(g, i),
            265 => g.pulse(i),
            _ => {}
        },
        2 => match beat % 390 {
            20 => echo(g, i, beat / 390),
            85 => rows(g, i, 22, 42),
            130 => columns(g, i, 22, 42),
            t @ 185..=290 if t % 9 == 5 => saucer(g, i, 4.6),
            300 => stomp(g, i),
            320 => g.pulse(i),
            335 => quota(g, i, 2),
            _ => {}
        },
        _ => match beat % 360 {
            // Both at once. The squares in between are safe.
            10 => {
                rows(g, i, 18, 48);
                columns(g, i, 18, 48);
            }
            70 => stomp(g, i),
            90 => g.pulse(i),
            105 => quota(g, i, 3),
            t @ 140..=250 if t % 9 == 5 => saucer(g, i, 5.2),
            165 | 280 => echo(g, i, beat / 115),
            // Two waves: hop twice, or fly.
            255 => stomp(g, i),
            275 | 293 => g.pulse(i),
            315 => tongue(g, i, 3),
            _ => {}
        },
    }
}
fn pose(g: &mut Game, i: usize, what: u8, ticks: u32) {
    let b = &mut g.s.players[i];
    (b.slot, b.load) = (what, ticks);
}
/// Front legs up, then the shockwave.
fn stomp(g: &mut Game, i: usize) {
    pose(g, i, STOMP, 24);
}
/// The five-year plan is a grid with empty squares, eight apart.
const STEP: f32 = 8.;
fn rows(g: &mut Game, i: usize, power: i32, warn: u32) {
    pose(g, i, DECREE, warn + 8);
    let mut z = -Z + g.rng() * STEP;
    while z < Z {
        g.lane(i, V(-X, z), V(X, z), 2.1, power, warn).style = PLAN;
        z += STEP;
    }
}
fn columns(g: &mut Game, i: usize, power: i32, warn: u32) {
    pose(g, i, DECREE, warn + 8);
    let mut x = -X + g.rng() * STEP;
    while x < X {
        g.lane(i, V(x, -Z), V(x, Z), 2.1, power, warn).style = PLAN;
        x += STEP;
    }
}
/// A rubber stamp for everyone, and `extra` for whoever stands beside them.
fn quota(g: &mut Game, i: usize, extra: usize) {
    for at in g.marks() {
        g.mark(i, at, 3., 32, 36).style = STAMP;
    }
    for n in 0..extra {
        if let Some(at) = g.anyone() {
            let side = V(5.5, 0.).rot(g.rng() * std::f32::consts::TAU);
            g.mark(i, at + side, 3., 32, 42 + 6 * n as u32).style = STAMP;
        }
    }
}
/// Punch cards lash out of the slot, in a fan when it is desperate.
fn tongue(g: &mut Game, i: usize, n: i32) {
    pose(g, i, LICK, 50);
    let from = g.s.players[i].p;
    let Some(at) = g.nearest(from) else { return };
    let way = (at - from).unit();
    for k in 0..n {
        let way = way.rot((k as f32 - (n - 1) as f32 / 2.) * 0.55);
        g.lane(i, from + way * 2., from + way * 17., 1.4, 30, 34)
            .style = TONGUE;
    }
}
/// The next step of the saucer's beam. It is a little slower than a player.
fn saucer(g: &mut Game, i: usize, speed: f32) {
    let last = g.s.shots.iter().rev().find(|b| b.style == SAUCER);
    let from = last.map_or(g.s.players[i].p, |b| b.end);
    if let Some(at) = g.nearest(from) {
        let way = at - from;
        let next = from + way.unit() * way.len().min(speed * 0.3);
        g.mark(i, next, 2.5, 11, 30).style = SAUCER;
    }
}
/// Old colleagues send their regards: DJ Marx, the train, the honey and the geese.
fn echo(g: &mut Game, i: usize, turn: u32) {
    let each = 2 + g.s.humans() / 3;
    let Some(at) = g.anyone() else { return };
    match turn % 4 {
        1 => {
            let lane = g.lane(i, V(-X, at.1), V(X, at.1), 2.2, 34, 44);
            lane.style = TRAIN;
        }
        n => {
            for k in 0..each {
                let wide = V(3.5 * k as f32, 0.).rot(g.rng() * std::f32::consts::TAU);
                let Some(at) = g.anyone() else { return };
                match n {
                    0 => g.lob(i, at + wide, 3.2, 28, 40).style = RECORD,
                    2 => {
                        let pot = g.mark(i, at + wide, 3.4, 14, 34);
                        (pot.style, pot.chill) = (HONEY, 2 * HZ);
                    }
                    _ => g.lob(i, at + wide, 2.8, 26, 38 + 5 * k as u32).style = GOOSE,
                }
            }
        }
    }
}
