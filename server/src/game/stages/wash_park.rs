use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
// Must match the pictures in the client's stage of the same name.
const CITE: u32 = 1;
const MOW: u32 = 2;
const WATER: u32 = 3;
const STOMP: u32 = 4;
const BOIL: u32 = 5;
/// Ticks in the air for a leap.
const LEAP: u32 = 30;
/// When in its round a gnome leaps.
const JUMP: u32 = 74;

/// Each member of the Politburo has a clock (`rest`), a destination (`landing`) and a
/// countdown that the client shows (`load`). The clocks run faster with every loss.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let up = |p: &&Player| p.role.is_boss() && p.dead == 0;
    let alive = g.s.players.iter().filter(up).count().clamp(1, 3);
    let round = [106, 124, 150][alive - 1];
    let me = &mut g.s.players[i];
    if beat == 0 {
        // They take turns to speak. It is the only rule they follow.
        me.rest = match me.name.as_str() {
            "Treasurer" => 100,
            "Secretary" => 50,
            _ => 0,
        };
    }
    me.rest = (me.rest + 1) % round;
    me.load = me.load.saturating_sub(1);
    let now = me.rest;
    // Hurt or alone, they forget their dignity and jump on people.
    if g.angry(i) || alive == 1 {
        if now == JUMP {
            let from = g.s.players[i].p;
            if let Some(at) = g.nearest(from) {
                let at = g.clearing(at, false).unwrap_or(at);
                g.s.players[i].landing = at;
                g.mark(i, at, 3.3, 38, LEAP).style = STOMP;
            }
        }
        if (JUMP + 1..=JUMP + LEAP).contains(&now) {
            leap(g, i, JUMP + LEAP - now);
            return;
        }
    }
    g.s.players[i].height = 0.;
    match g.s.players[i].name.as_str() {
        "Treasurer" => mow(g, i, now),
        "Secretary" => water(g, i, now),
        _ => cite(g, i, now),
    }
}
fn leap(g: &mut Game, i: usize, left: u32) {
    let me = &g.s.players[i];
    // A dodge of the clock could start this halfway, so always close the distance.
    let at = me.p + (me.landing - me.p) * (1. / (left + 1) as f32);
    g.face(i, at);
    g.place(i, at);
    let u = left as f32 / LEAP as f32;
    g.s.players[i].height = 22. * u * (1. - u);
}
/// Waddle up to the nearest player, but not into their face.
fn waddle(g: &mut Game, i: usize, near: f32) {
    let from = g.s.players[i].p;
    g.s.players[i].moving = false;
    let id = g.s.players[i].id;
    // Whoever parks a mower on them gets some room.
    let crowd = g.s.players.iter().find_map(|p| {
        let way = p.p - from;
        let other = p.role.is_boss() && p.dead == 0 && p.id != id;
        (other && way.len() < 4.6).then_some(way)
    });
    if let Some(at) = g.nearest(from) {
        if let Some(way) = crowd {
            let out = if way.len() > 0.1 {
                way.unit()
            } else {
                V(1., 0.)
            };
            g.walk(i, from - out * 3., 3.2);
        } else if (at - from).len() > near {
            g.walk(i, at, 3.2);
        }
        g.face(i, at);
    }
}
/// The Chairman writes citations. They follow people, so keep moving.
fn cite(g: &mut Game, i: usize, now: u32) {
    waddle(g, i, 5.5);
    if now == 14 {
        g.s.players[i].load = 60;
    }
    if matches!(now, 20 | 35 | 50) {
        for at in g.marks() {
            g.mark(i, at, 2., 22, 30).style = CITE;
        }
    }
}
/// The Treasurer collects fines on a riding mower, in a straight line. Walls stop it.
fn mow(g: &mut Game, i: usize, now: u32) {
    const WARN: u32 = 32;
    const STEP: f32 = 1.15;
    let from = g.s.players[i].p;
    if now < 10 {
        g.s.players[i].moving = false;
        if let Some(at) = g.nearest(from) {
            g.face(i, at);
        }
    } else if now == 10 {
        let mark = g.anyone().unwrap_or_default();
        // With a wall in the way, drive somewhere open first.
        let reach = |at: V| {
            let d = (at - from).unit();
            (d, ray(&g.walls, from, d, 27., 0., 0.) - 1.8)
        };
        let ways = [
            mark,
            V(0., 0.),
            V(0., 14.),
            V(0., -14.),
            V(from.0 * 0.4, 0.),
        ]
        .map(reach);
        let longest = ways
            .into_iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or(ways[0]);
        let (d, far) = if ways[0].1 > 7. { ways[0] } else { longest };
        let end = (from + d * far.max(1.)).bounded(g.s.half());
        g.face(i, end);
        g.s.players[i].landing = end;
        g.s.players[i].load = WARN;
        // Pieces of the lane strike as the mower gets to them.
        let (long, piece) = ((end - from).len(), STEP * 4.);
        for k in 0..(long / piece).ceil() as u32 {
            let near = k as f32 * piece;
            let far = (near + piece).min(long + 0.5);
            g.lane(i, from + d * near, from + d * far, 1.7, 34, WARN + k * 4)
                .style = MOW;
        }
    } else if now >= 10 + WARN {
        let way = g.s.players[i].landing - from;
        if now < JUMP && way.len() > 0.2 {
            g.place(i, from + way.unit() * way.len().min(STEP));
        } else {
            g.s.players[i].moving = false;
        }
    }
}
/// The Secretary is also the sprinkler. The jets turn, and they stay low.
fn water(g: &mut Game, i: usize, now: u32) {
    const FIRST: u32 = 12;
    const EVERY: u32 = 10;
    const TURNS: u32 = 6;
    if !(FIRST..FIRST + TURNS * EVERY).contains(&now) {
        return waddle(g, i, 7.);
    }
    g.s.players[i].moving = false;
    if now == FIRST {
        g.s.players[i].load = TURNS * EVERY + 26;
    }
    if (now - FIRST) % EVERY == 0 {
        let arms = if g.angry(i) { 3 } else { 2 };
        let (from, dir) = (g.s.players[i].p, g.s.players[i].dir);
        for k in 0..arms {
            let d = dir.rot(k as f32 * std::f32::consts::TAU / arms as f32);
            let shot = g.lane(i, from + d * 1.2, from + d * 14., 0.8, 16, 27);
            shot.style = WATER;
            shot.reach = HOP;
            shot.chill = 20;
        }
        g.s.players[i].dir = dir.rot(0.42);
    }
}
/// The lake boils when people misbehave, says the legend. Today it comes to them.
fn always(g: &mut Game, tick: u32) {
    let boss = g.s.coop.as_ref().is_some_and(|c| c.phase == Phase::Boss);
    if boss || tick % (18 * HZ) != 12 * HZ {
        return;
    }
    let foe = |p: &Player| p.team == 1 && p.dead == 0;
    let (Some(i), Some(at)) = (g.s.players.iter().position(foe), g.anyone()) else {
        return;
    };
    for (off, size, ticks) in [
        (V(0., 0.), 2.8, 42),
        (V(3.9, 1.4), 1.8, 54),
        (V(-2.8, 3.3), 1.6, 62),
    ] {
        let shot = g.mark(i, at + off, size, 18, ticks);
        shot.style = BOIL;
        shot.chill = HZ;
    }
}
