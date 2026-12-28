use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// Styles that `client/src/render/stages/coors.rs` draws.
const CHARGE: u32 = 1;
const BALL: u32 = 2;
const BAR: u32 = 3;
/// Ticks it paws the ground before a charge, and ticks the charge takes.
const PAW: u32 = 34;
const RUN: u32 = 18;

/// The umpire calls three strikes. Without him, somebody keeps hitting foul balls.
fn always(g: &mut Game, beat: u32) {
    let Some(c) = &g.s.coop else { return };
    let (phase, wave) = (c.phase, c.wave);
    if phase != Phase::Wave {
        return;
    }
    let live = |f: fn(Role) -> bool| {
        g.s.players
            .iter()
            .position(|p| p.team == 1 && p.dead == 0 && f(p.role))
    };
    if let Some(i) = live(|r| matches!(r, Role::Elite(_))) {
        if beat % 70 == 20 {
            let n = (beat / 70 % 3) as usize;
            if let Some(at) = g.nearest(g.s.players[i].p) {
                let (size, power) = [(2.2, 14), (2.2, 14), (3.8, 28)][n];
                g.mark(i, at, size, power, 32).style = BALL;
                g.news(["Strike one!", "Strike two!", "Strike three!"][n].into());
            }
        }
    } else if wave > 1 && beat % 360 == 330 {
        if let Some(i) = live(|_| true) {
            if let Some(at) = g.anyone() {
                g.mark(i, at, 2.4, 20, 40).style = BALL;
                g.news("Foul ball!".into());
            }
        }
    }
}
/// The Equalizer walks up, charges, gets dizzy, stomps and brings the baseballs down.
/// Below half health it also settles the score with a giant equals sign.
fn boss(g: &mut Game, i: usize, _: u32) {
    let angry = g.angry(i);
    let a = &mut g.s.players[i];
    // `rest` is its own clock. `recoil` and `landing` are the ends of the charge.
    let beat = a.rest;
    a.rest = (beat + 1) % if angry { 385 } else { 305 };
    a.load = 0;
    a.moving = false;
    const GO: u32 = 60;
    const HIT: u32 = GO + PAW;
    const STOP: u32 = HIT + RUN;
    const REAR: u32 = STOP + 75;
    const STOMP: u32 = REAR + 26;
    const RAIN: u32 = STOMP + 20;
    a.sprinting = (HIT..STOP).contains(&beat);
    // Dizzy after the charge. With `load` as well, it rears up for a stomp.
    a.exhausted = (STOP..STOMP).contains(&beat);
    if angry && !a.left_foot {
        a.left_foot = true;
        level_health(g);
    }
    let from = g.s.players[i].p;
    let near = g.nearest(from);
    match beat {
        0..GO => {
            if let Some(at) = near {
                if (at - from).len() > 6. {
                    g.walk(i, at, if angry { 5.6 } else { 4.4 });
                } else {
                    g.face(i, at);
                }
            }
        }
        GO => {
            let at = near.unwrap_or(V(0., 0.));
            let way = at - from;
            let far = (way.len() + 8.).clamp(15., 27.);
            let end = halt(g, from, way.unit(), far);
            let a = &mut g.s.players[i];
            (a.recoil, a.landing) = (from, end);
            let shot = g.lane(i, from, end, 2.3, 38, PAW);
            shot.style = CHARGE;
            shot.after = RUN;
            shot.span = PAW + RUN;
            shot.time = shot.span;
            g.face(i, end);
        }
        HIT..STOP => trample(g, i, beat - HIT),
        STOMP => g.pulse(i),
        _ => {}
    }
    let a = &mut g.s.players[i];
    if (GO..HIT).contains(&beat) {
        a.load = HIT - beat;
    } else if (REAR..STOMP).contains(&beat) {
        a.load = STOMP - beat;
    }
    if beat == HIT - 1 {
        // Whoever is in the lane is hit when it gets there, not all at once.
        let id = a.id;
        for b in &mut g.s.shots {
            if b.owner == id && b.style == CHARGE && b.time == b.after + 1 {
                b.after = b.time;
            }
        }
    }
    if beat == RAIN || beat == RAIN + 24 {
        for n in 0..2 + g.s.humans() {
            let off = V(g.rng() - 0.5, g.rng() - 0.5) * if n == 0 { 1. } else { 11. };
            if let Some(at) = g.anyone() {
                g.mark(i, at + off, 2.4, 24, 34).style = BALL;
            }
        }
    }
    // Two bars make an equals sign with a safe place between them. The third crosses it out.
    if angry && (beat == RAIN + 60 || beat == RAIN + 84) {
        let along = V(0.8, 0.6);
        for n in 0..1 + g.s.humans() / 3 {
            if beat == RAIN + 60 {
                let Some(at) = g.anyone() else { continue };
                if n == 0 {
                    g.s.players[i].landing = at;
                }
                for s in [-3.1, 3.1] {
                    bar(g, i, at + V(-along.1, along.0) * s, along);
                }
            } else if n == 0 {
                let at = g.s.players[i].landing;
                bar(g, i, at, along.rot(-1.05));
            }
        }
    }
}
/// Where a charge ends. It runs through anything, but stops in the open.
fn halt(g: &Game, from: V, dir: V, far: f32) -> V {
    let at = |far: f32| {
        let end = (from + dir * far).bounded(g.s.half());
        V(end.0, end.1.max(-12. * SCALE))
    };
    let open = |p: V| {
        g.walls.iter().all(|&Cover(q, r, k)| {
            let off = p - q;
            roof_height(k) < 1.5 || off.0.abs() > r.0 + 2.2 || off.1.abs() > r.1 + 2.2
        })
    };
    (0..12)
        .map(|n| far + (n + 1) as f32 / 2. * if n % 2 == 0 { -1. } else { 1. })
        .map(at)
        .find(|&p| open(p))
        .unwrap_or(at(far))
}
fn bar(g: &mut Game, i: usize, at: V, along: V) {
    g.lane(i, at - along * 7.5, at + along * 7.5, 1.5, 28, 36)
        .style = BAR;
}
/// One tick of the charge. Hits whoever it passes.
fn trample(g: &mut Game, i: usize, n: u32) {
    let (from, to) = (g.s.players[i].recoil, g.s.players[i].landing);
    let way = to - from;
    let at = |n: u32| way.len() * n as f32 / RUN as f32;
    g.place(i, from + way.unit() * at(n + 1));
    let (id, dir) = (g.s.players[i].id, way.unit());
    // The horns are this far ahead of its feet.
    const REACH: f32 = 2.5;
    let was = if n == 0 { -1. } else { at(n) + REACH };
    let now = at(n + 1) + REACH;
    for j in 0..g.s.players.len() {
        let p = &g.s.players[j];
        let off = p.p - from;
        let along = off.dot(dir);
        let side = off - dir * along;
        let hit = along > was && along <= now && side.len() < 2.3;
        if p.team == 0 && p.down == 0 && p.height < 3. && hit {
            g.damage(j, id, 1, 38, false, dir, 5);
            let p = &mut g.s.players[j];
            if p.power == 0 {
                (p.recoil, p.recoil_ticks) = (side.unit() * 4., KICK_TICKS);
            }
        }
    }
}
/// Everyone in the squad ends up with the same health. It is only fair.
fn level_health(g: &mut Game) {
    let up = |p: &&mut Player| !p.bot && p.dead == 0 && p.down == 0;
    let (sum, n) =
        g.s.players
            .iter_mut()
            .filter(up)
            .fold((0, 0), |(s, n), p| (s + p.hp, n + 1));
    if n > 1 {
        for p in g.s.players.iter_mut().filter(up) {
            p.hp = (sum / n).max(1);
        }
        g.news("Your health was redistributed".into());
    } else {
        g.news("The Equalizer evens the score".into());
    }
}
