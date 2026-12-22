use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// What the pictures show: the act goes in `slot`, the ticks it has left in `load`.
const PARK: u8 = 0;
const REV: u8 = 1;
const HONK: u8 = 2;
const DOORS: u8 = 3;
/// Styles of shots.
const RIDE: u32 = 0;
const EXHAUST: u32 = 1;
const FINE: u32 = 2;
/// Where the bus can stop and turn, in the drawing grid. Every straight line
/// between two of them is a street without anything in the way.
const STOPS: [V; 12] = [
    V(0., -19.),
    V(-11.6, -19.),
    V(11.6, -19.),
    V(0., 19.),
    V(-11.6, 19.),
    V(11.6, 19.),
    V(0., -2.3),
    V(-16.5, -2.3),
    V(16.5, -2.3),
    V(0., 2.3),
    V(-16.5, 2.3),
    V(16.5, 2.3),
];
/// From the middle of the bus to its bumper, and half the width of its lane.
const NOSE: f32 = 3.7;
const LANE: f32 = 2.1;
/// The bus parks, does something rude, then takes the street nearest to a player.
fn boss(g: &mut Game, i: usize, _: u32) {
    let (id, here) = (g.s.players[i].id, g.s.players[i].p);
    let angry = g.angry(i);
    let mut riding = false;
    let mut next: Option<Shot> = None;
    for b in &mut g.s.shots {
        if b.owner != id || b.kind != BEAM {
            continue;
        }
        // The bus does the hitting where it is, so the lane itself never strikes.
        if b.time == b.after + 1 {
            b.time = b.after;
        }
        riding = true;
        if next.is_none_or(|n| b.time < n.time) {
            next = Some(*b);
        }
    }
    let a = &mut g.s.players[i];
    a.load = a.load.saturating_sub(1);
    if let Some(b) = next {
        a.dir = turn(a.dir, (b.end - b.p).unit(), 0.22);
        if b.time <= b.after {
            drive(g, i, b, angry);
        } else {
            a.moving = false;
        }
    }
    if riding {
        return;
    }
    // Parked. `rest` counts the ticks and `target` the stops so far.
    let a = &mut g.s.players[i];
    a.moving = false;
    a.rest += 1;
    let (rest, stops) = (a.rest, a.target);
    let wait = if angry { 62 } else { 84 };
    if rest == 10 {
        (a.slot, a.load) = if stops % 2 == 0 {
            (HONK, 34)
        } else {
            (DOORS, 44)
        };
    }
    if rest == 36 && stops % 2 == 0 {
        g.pulse(i);
    }
    if rest == 24 && stops % 2 == 1 {
        passengers(g, here);
    }
    if rest >= wait {
        let a = &mut g.s.players[i];
        (a.rest, a.target) = (0, stops + 1);
        depart(g, i, angry);
    }
}
/// Mark the next street, or the next two when it is angry.
fn depart(g: &mut Game, i: usize, angry: bool) {
    let mut from = g.s.players[i].p;
    let mut wait = if angry { 30 } else { 36 };
    let mut first = wait;
    for leg in 0..if angry { 2 } else { 1 } {
        let Some(prey) = g.anyone() else { return };
        // Whichever street leads closest to somebody. Longer is better.
        let cost = |to: V| {
            let way = to - from;
            let along = (prey - from).dot(way.unit()).clamp(0., way.len());
            (prey - from - way.unit() * along).len() - way.len() * 0.12
        };
        let to = STOPS
            .into_iter()
            .map(|s| s * SCALE)
            .filter(|&s| {
                let v = s - from;
                v.0.abs().min(v.1.abs()) < 0.6 && v.len() > 12.
            })
            .min_by(|&a, &b| cost(a).total_cmp(&cost(b)));
        let Some(to) = to else { return };
        let way = to - from;
        let ride = (way.len() * if angry { 0.95 } else { 1.1 }) as u32;
        let shot = g.lane(i, from, to + way.unit() * NOSE, LANE, 0, wait);
        (shot.after, shot.time, shot.span) = (ride, wait + ride, wait + ride);
        shot.style = RIDE;
        first = first.min(wait);
        wait += ride;
        from = to;
        if leg == 0 {
            let a = &mut g.s.players[i];
            (a.slot, a.load) = (REV, first);
        }
    }
}
/// Move along the lane `b` and run over whoever the bumper meets.
fn drive(g: &mut Game, i: usize, b: Shot, angry: bool) {
    let id = g.s.players[i].id;
    let lane = b.end - b.p;
    let (way, far) = (lane.unit(), lane.len() - NOSE);
    let at = |left: u32| far * (1. - left as f32 / b.after.max(1) as f32);
    let now = at(b.time.saturating_sub(1));
    // The first bump clears everyone who leaned on the bus.
    let was = if b.time == b.after {
        -2. * NOSE
    } else {
        at(b.time)
    };
    g.place(i, b.p + way * now);
    let a = &mut g.s.players[i];
    (a.slot, a.moving) = (PARK, true);
    for j in 0..g.s.players.len() {
        let p = &g.s.players[j];
        let off = p.p - b.p;
        let along = off.dot(way);
        let side = off - way * along;
        if p.dead > 0
            || p.height > 3.
            || side.len() > LANE
            || along <= was + NOSE
            || along > now + NOSE
        {
            continue;
        }
        let push = way + side * 0.4;
        if p.team == 0 && p.down == 0 {
            g.damage(j, id, 1, 42, false, push, 0);
        } else if matches!(p.role, Role::Comrade | Role::Minion(_)) {
            // It does not brake for comrades either. A good trick to use against them.
            g.damage(j, id, 0, 999, false, push, 0);
        }
    }
    // An angry engine leaves clouds that blow up.
    if angry && b.time % 8 == 4 {
        g.mark(i, b.p + way * (now - NOSE), 2.3, 24, 36).style = EXHAUST;
    }
}
/// Everybody out.
fn passengers(g: &mut Game, here: V) {
    let squad = g.s.humans();
    let level = g.s.level;
    for n in 0..2 + squad / 4 {
        let foes = g.s.players.iter().filter(|p| p.bot && p.dead == 0);
        if foes.count() > 4 + squad {
            return;
        }
        let door = here + V(3., 0.).rot(n as f32 * 2.1 + 0.6);
        let Some(p) = g.clearing(door, false) else {
            return;
        };
        if n % 2 == 0 {
            g.send_in(Role::Comrade, "Passenger", p, 0.);
        } else {
            g.send_in(Role::Minion(level), stage(level).minion.name, p, 0.);
        }
    }
}
/// Swing `dir` towards `to` by at most `most` radians.
fn turn(dir: V, to: V, most: f32) -> V {
    let gap = (dir.0 * to.1 - dir.1 * to.0).atan2(dir.dot(to));
    dir.rot(gap.clamp(-most, most)).unit()
}
/// The inspector has nothing to inspect, so everybody gets a fine.
fn always(g: &mut Game, beat: u32) {
    let busy = |p: &Player| matches!(p.role, Role::Elite(_)) && p.dead == 0;
    if beat % 75 != 30 {
        return;
    }
    if let (Some(i), Some(at)) = (g.s.players.iter().position(busy), g.anyone()) {
        g.mark(i, at, 2.4, 22, 32).style = FINE;
    }
}
