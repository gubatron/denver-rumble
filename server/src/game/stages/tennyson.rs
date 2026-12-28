use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// What the board is doing. The client picks its pose from the same numbers in `slot`,
/// with `load` ticks left out of `fuel`.
const WALK: u8 = 0;
const VOTE: u8 = 1;
const TAPE: u8 = 2;
const PAPERS: u8 = 3;
const CHARGE: u8 = 4;
/// What the attacks look like, in `Shot::style`.
const STAMP: u32 = 1;
const RIBBON: u32 = 2;
const RUSH: u32 = 3;
const SPOTLIGHT: u32 = 4;
/// Red tape stays up this long.
const STUCK: u32 = 5 * HZ;
/// Warning before the desk charges, and how long the run takes.
const WINDUP: u32 = 38;
const RUN: u32 = 18;
const ROUTINE: [u8; 6] = [WALK, VOTE, WALK, TAPE, WALK, PAPERS];
/// Once it loses patience.
const OVERTIME: [u8; 7] = [WALK, VOTE, CHARGE, TAPE, CHARGE, VOTE, PAPERS];

/// Three clerks, one desk. They stamp, they string red tape and they send forms.
fn boss(g: &mut Game, i: usize, beat: u32) {
    tangle(g);
    if beat == 0 {
        begin(g, i, WALK);
    }
    let a = &mut g.s.players[i];
    a.load = a.load.saturating_sub(1);
    let (left, all, p) = (a.load, a.fuel.max(1), a.p);
    let done = all - left;
    let (from, to) = (a.recoil, a.landing);
    let near = g.nearest(p);
    match g.s.players[i].slot {
        WALK => {
            g.s.players[i].moving = false;
            if let Some(at) = near {
                if (at - p).len() > 5.5 {
                    trot(g, i, at);
                } else {
                    g.face(i, at);
                }
            }
        }
        VOTE => {
            if let Some(at) = near {
                g.face(i, at);
            }
            // The clerks vote one after another. It is always no.
            if done % 26 == 12 && done < 90 {
                let last = done > 60;
                for n in 0..1 + g.s.humans() / 3 {
                    let at = if n == 0 && !last { near } else { g.anyone() };
                    if let Some(at) = at {
                        let big = last && g.angry(i);
                        stamp(g, i, at, if big { 5.6 } else { 3.5 }, 32);
                    }
                }
            }
        }
        TAPE => {
            if done == 14 {
                let angry = g.angry(i);
                for _ in 0..1 + g.s.humans() / 4 + usize::from(angry) {
                    if let Some(at) = g.anyone() {
                        ribbons(g, i, at);
                    }
                }
            }
        }
        PAPERS => {
            if let Some(at) = near {
                g.face(i, at);
            }
            if done == 24 {
                summon(g, i);
            }
        }
        _ => {
            // Stand still while the lane shows, then gallop along it.
            if done > WINDUP {
                let u = ((done - WINDUP) as f32 / RUN as f32).min(1.);
                g.place(i, from + (to - from) * u);
            }
        }
    }
    if left == 0 {
        g.s.players[i].moving = false;
        let list: &[u8] = if g.angry(i) { &OVERTIME } else { &ROUTINE };
        let a = &mut g.s.players[i];
        let n = a.ammo[0] as usize % list.len();
        a.ammo[0] = ((n + 1) % list.len()) as u8;
        begin(g, i, list[n]);
    }
}
fn begin(g: &mut Game, i: usize, act: u8) {
    let p = g.s.players[i].p;
    let ticks = match act {
        WALK => 66,
        VOTE => 112,
        TAPE => 64,
        PAPERS => 54,
        _ => WINDUP + RUN + 16,
    };
    let mut to = p;
    if act == CHARGE {
        if let Some(at) = g.anyone() {
            to = runway(g, p, at);
            g.face(i, at);
            // It strikes as the desk comes past.
            let shot = g.lane(i, p, to, 2.3, 38, WINDUP + RUN / 3);
            shot.style = RUSH;
        }
    }
    let a = &mut g.s.players[i];
    (a.slot, a.load, a.fuel) = (act, ticks, ticks);
    (a.recoil, a.landing) = (p, to);
}
/// Room for the whole desk. It steps over planters and cars, not over buildings.
fn roomy(g: &Game, p: V) -> bool {
    let tall = |&&Cover(_, _, k): &&Cover| roof_height(k) > 1.75;
    let hit =
        |&Cover(q, r, _): &Cover| (p.0 - q.0).abs() < r.0 + 2. && (p.1 - q.1).abs() < r.1 + 2.;
    !g.walls.iter().filter(tall).any(hit)
}
/// Head for `at`, turning aside for whatever is too tall to step over.
fn trot(g: &mut Game, i: usize, at: V) {
    let p = g.s.players[i].p;
    let stride = (at - p).unit() * (3.6 / HZ as f32);
    // Lean to the same side for a while, or it would dither in front of a truck.
    let side = if g.s.players[i].ammo[0] % 2 == 0 {
        1.
    } else {
        -1.
    };
    for turn in [0., 0.6, 1.2, 1.7, -0.6, -1.2, -1.7] {
        let next = p + stride.rot(turn * side);
        if roomy(g, next) || !roomy(g, p) {
            g.face(i, at);
            g.place(i, next);
            return;
        }
    }
}
/// As far past `at` as the desk can go before it meets something it cannot trample.
fn runway(g: &Game, p: V, at: V) -> V {
    let way = (at - p).unit();
    let far = ((at - p).len() + 7.).min(24.);
    let mut end = p;
    let mut gone = 0.;
    while gone < far {
        let next = p + way * (gone + 0.5);
        if (next - next.bounded(g.s.half())).len() > 0.001 || !roomy(g, next) {
            break;
        }
        end = next;
        gone += 0.5;
    }
    // Never park on top of a planter.
    g.clearing(end, false).unwrap_or(p)
}
fn stamp(g: &mut Game, i: usize, at: V, size: f32, power: i32) {
    let end_h = surface(&g.walls, at);
    let shot = g.mark(i, at, size, power, if size > 4. { 48 } else { 38 });
    shot.end_h = end_h;
    shot.style = STAMP;
    // The verdict stays readable for a while.
    shot.after = 2 * HZ;
    shot.time += 2 * HZ - HZ / 2;
    shot.span = shot.time;
}
/// Two ribbons that cross over someone.
fn ribbons(g: &mut Game, i: usize, at: V) {
    let way = V(1., 0.).rot(g.rng() * std::f32::consts::PI);
    for d in [way, V(-way.1, way.0)] {
        let (from, to) = (at - d * 11., at + d * 11.);
        let shot = g.lane(
            i,
            from.bounded(g.s.half()),
            to.bounded(g.s.half()),
            0.9,
            20,
            38,
        );
        (shot.style, shot.chill, shot.reach) = (RIBBON, HZ, 1.);
        shot.after = STUCK;
        shot.time += STUCK - HZ / 2;
        shot.span = shot.time;
    }
}
/// Red tape slows whoever wades through it. Jumping over it is free.
fn tangle(g: &mut Game) {
    for b in &g.s.shots {
        if b.style != RIBBON || b.time > b.after {
            continue;
        }
        let lane = b.end - b.p;
        for p in g.s.players.iter_mut().filter(|p| p.team == 0) {
            let along = (p.p - b.p).dot(lane.unit()).clamp(0., lane.len());
            let off = (p.p - (b.p + lane.unit() * along)).len();
            if p.height < 1. && off < b.size {
                p.slow = p.slow.max(6);
            }
        }
    }
}
/// Fresh forms jump off the desk.
fn summon(g: &mut Game, i: usize) {
    let role = Role::Minion(g.s.level);
    let forms = g.s.players.iter().filter(|p| p.role == role && p.dead == 0);
    let squad = g.s.humans();
    let room = (3 + squad).saturating_sub(forms.count());
    let (p, dir) = (g.s.players[i].p, g.s.players[i].dir);
    for n in 0..room.min(2 + squad / 2) {
        let at = p + dir.rot(n as f32 * 0.8 - 0.8) * 3.4;
        let at = g.clearing(at, false).unwrap_or(p);
        g.send_in(role, role.figure().name, at, 0.);
    }
}
/// The ghost calls for the spotlight. Without her, a lone inspector stamps the street.
fn always(g: &mut Game, t: u32) {
    let Some(phase) = g.s.coop.as_ref().map(|c| c.phase) else {
        return;
    };
    let ghost = |p: &Player| matches!(p.role, Role::Elite(_)) && p.dead == 0;
    if let Some(i) = g.s.players.iter().position(ghost) {
        if t % 105 == 40 {
            if let Some(at) = g.anyone() {
                let shot = g.mark(i, at, 3., 18, 40);
                (shot.style, shot.chill) = (SPOTLIGHT, 2 * HZ);
            }
        }
        return;
    }
    if phase != Phase::Boss && t > 10 * HZ && t % (10 * HZ) == 0 {
        let foe = |p: &Player| p.team == 1 && p.dead == 0;
        if let (Some(i), Some(at)) = (g.s.players.iter().position(foe), g.anyone()) {
            stamp(g, i, at, 3.5, 20);
        }
    }
}
