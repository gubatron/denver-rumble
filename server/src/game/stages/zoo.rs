use super::*;
pub(super) const SCRIPT: Script = Script {
    boss,
    always: bananas,
};
// What the bear is doing, in `slot` while `load` counts down. The client draws it.
const SWIPE: u8 = 1;
const CHARGE: u8 = 2;
const DAZED: u8 = 3;
const ROAR: u8 = 4;
const LEAP: u8 = 5;
// How the client tells the attacks apart, in `style`.
const CLAWS: u32 = 1;
const PEANUT: u32 = 2;
const CRASH: u32 = 3;
const BANANA: u32 = 4;
/// He paws the ground this long before he runs.
const PAWING: u32 = 36;
const RUN: f32 = 24. / HZ as f32;
const JUMP: u32 = 46;
/// How long a roar lasts.
const LUNGS: u32 = 84;
/// He walks over anything lower than this.
const KNEE: f32 = 1.5;

/// The monkeys on the goat rocks have joined the struggle.
fn bananas(g: &mut Game, t: u32) {
    let boss = g.s.players.iter().any(|p| p.role.is_boss());
    if boss || t < 10 * HZ || t % (8 * HZ) != 0 {
        return;
    }
    let from = g.s.players.iter().position(|p| p.team == 1 && p.dead == 0);
    if let (Some(i), Some(at)) = (from, g.anyone()) {
        let rock = V(18.5f32.copysign(at.0), -20.4) * SCALE;
        let shot = g.lob(i, at, 2., 12, 50);
        (shot.p, shot.start_h) = (rock, 3.);
        (shot.style, shot.chill, shot.boom) = (BANANA, 45, false);
    }
}
/// Room for a bear.
fn roomy(g: &Game, p: V, room: f32) -> bool {
    p.0.abs() < X - 2.
        && p.1.abs() < Z - 2.
        && !g.walls.iter().any(|&Cover(q, r, kind)| {
            roof_height(kind) > KNEE
                && (q.0 - p.0).abs() < r.0 + room
                && (q.1 - p.1).abs() < r.1 + room
        })
}
fn boss(g: &mut Game, i: usize, beat: u32) {
    let mad = g.angry(i);
    let load = g.s.players[i].load;
    if load > 0 {
        g.s.players[i].load = load - 1;
        act(g, i, load - 1, mad);
        if load == 1 {
            // Catch a breath before the next idea.
            g.s.players[i].last = beat + if mad { 18 } else { 32 };
        }
        return;
    }
    let from = g.s.players[i].p;
    let Some(at) = g.nearest(from) else {
        return g.place(i, from);
    };
    let wait = g.s.players[i].last;
    if beat < wait.max(30) {
        return stalk(g, i, at, mad);
    }
    let plan: &[u8] = if mad {
        &[LEAP, SWIPE, CHARGE, ROAR, SWIPE, CHARGE]
    } else {
        &[SWIPE, CHARGE, ROAR, CHARGE]
    };
    let mut next = plan[g.s.players[i].target as usize % plan.len()];
    // He has to come close for a swipe, but not forever.
    if next == SWIPE && (at - from).len() > 5.8 && beat < wait + 80 {
        return stalk(g, i, at, mad);
    }
    g.s.players[i].target += 1;
    g.place(i, from);
    g.face(i, at);
    let ticks = match next {
        SWIPE => {
            if (at - from).len() > 7. {
                return;
            }
            let paw = from + g.s.players[i].dir * 2.9;
            let shot = g.mark(i, paw, 3.9, 34, 27);
            (shot.style, shot.reach) = (CLAWS, 3.);
            45
        }
        CHARGE => {
            // Lead with somebody he can see, at random, so nobody can relax.
            let prey = g.anyone().unwrap_or(at);
            g.face(i, prey);
            aim(g, i, prey).unwrap_or_else(|| {
                next = ROAR;
                LUNGS
            })
        }
        LEAP => {
            let prey = g.anyone().unwrap_or(at);
            let spots: Vec<_> = (0..16)
                .map(|k| prey + V((k / 8) as f32 * 3., 0.).rot(k as f32 * 0.785))
                .collect();
            let to = spots.into_iter().find(|&p| roomy(g, p, 2.));
            let to = to.unwrap_or(from);
            let a = &mut g.s.players[i];
            (a.landing, a.recoil) = (from, to);
            let shot = g.mark(i, to, 4.6, 42, JUMP);
            (shot.style, shot.reach) = (CRASH, 4.);
            JUMP + 1
        }
        _ => LUNGS,
    };
    let a = &mut g.s.players[i];
    (a.slot, a.load) = (next, ticks);
}
/// Pick the lane of a charge. Returns how long all of it takes, or nothing without a run-up.
fn aim(g: &mut Game, i: usize, prey: V) -> Option<u32> {
    let (from, d) = (g.s.players[i].p, g.s.players[i].dir);
    let side = V(-d.1, d.0);
    let wish = ((prey - from).len() + 9.).clamp(12., 28.);
    let free = [-1.8, 0., 1.8]
        .map(|s| ray(&g.walls, from + side * s, d, wish, KNEE, KNEE))
        .into_iter()
        .fold(wish, f32::min);
    if free < 7. {
        return None;
    }
    let bonk = free < wish - 0.1;
    let far = if bonk { free - 3.3 } else { wish };
    let to = (from + d * far).bounded(g.s.half());
    let a = &mut g.s.players[i];
    a.exhausted = bonk;
    a.recoil = to;
    // It never strikes by itself. The bear does that, and removes it when he starts.
    g.lane(i, from, to + d * 1.5, 2.3, 0, PAWING + 2);
    Some(PAWING + ((to - from).len() / RUN).ceil() as u32 + 1)
}
fn act(g: &mut Game, i: usize, left: u32, mad: bool) {
    let (from, id, to) = {
        let a = &g.s.players[i];
        (a.p, a.id, a.recoil)
    };
    match g.s.players[i].slot {
        CHARGE => {
            let waiting = |b: &Shot| b.owner == id && b.kind == BEAM;
            if g.s.shots.iter().any(|b| waiting(b) && b.time > b.after + 2) {
                return g.place(i, from);
            }
            g.s.shots.retain(|b| !waiting(b));
            let way = to - from;
            let next = from + way.unit() * way.len().min(RUN);
            trample(g, i, from, next);
            g.place(i, next);
            if left == 0 {
                let a = &mut g.s.players[i];
                a.slot = DAZED;
                a.load = 40;
                if a.exhausted {
                    // His own fault.
                    a.load = 100;
                    a.hp = (a.hp - a.max / 25).max(1);
                    a.hurt = g.s.tick;
                    g.news("BONK! He is seeing stars".into());
                }
            }
        }
        ROAR => {
            g.place(i, from);
            if left % 13 == 0 && (13..if mad { 66 } else { 53 }).contains(&left) {
                for _ in 0..1 + g.s.humans() / 3 {
                    let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 5.;
                    if let Some(at) = g.anyone() {
                        let shot = g.mark(i, at + wide, 2.6, 28, 36);
                        shot.style = PEANUT;
                    }
                }
            }
            if left == 45 {
                free_the_birds(g, from);
            }
        }
        LEAP => {
            let start = g.s.players[i].landing;
            let u = 1. - left as f32 / JUMP as f32;
            g.place(i, start + (to - start) * u);
            g.s.players[i].height = 34. * u * (1. - u);
            if left == 0 {
                g.s.players[i].height = 0.;
                g.pulse(i);
                let a = &mut g.s.players[i];
                (a.slot, a.load, a.exhausted) = (DAZED, 34, false);
            }
        }
        _ => g.place(i, from),
    }
}
/// Whoever he runs into is hit once and thrown aside.
fn trample(g: &mut Game, i: usize, from: V, next: V) {
    let id = g.s.players[i].id;
    let wide = 2.6;
    let d = (next - from).unit();
    for j in 0..g.s.players.len() {
        let p = &g.s.players[j];
        let (was, now) = ((p.p - from).len(), (p.p - next).len());
        let fresh = p.recoil_ticks == 0 && (now < wide && now < was || was < wide && now < was);
        if p.bot || p.dead > 0 || p.down > 0 || p.height > 3.2 || !fresh {
            continue;
        }
        let side = V(-d.1, d.0);
        let out = if (p.p - from).dot(side) < 0. { -1. } else { 1. };
        g.damage(j, id, 1, 36, false, d, 2);
        let p = &mut g.s.players[j];
        p.recoil = side * (out * 4.) + d * 1.5;
        p.recoil_ticks = KICK_TICKS;
    }
}
fn free_the_birds(g: &mut Game, from: V) {
    let bird = |p: &&Player| matches!(p.role, Role::Minion(_)) && p.dead == 0;
    let squad = g.s.humans();
    for k in 0..2 + squad / 3 {
        if g.s.players.iter().filter(bird).count() >= 2 + squad {
            return;
        }
        let p = from + V(4., 0.).rot(k as f32 * 2.4);
        let p = g.clearing(p, false).unwrap_or(p);
        let name = stage(Level::Zoo).minion.name;
        g.send_in(Role::Minion(Level::Zoo), name, p, 0.);
    }
}
/// Walk towards somebody, around whatever is too tall to step over.
fn stalk(g: &mut Game, i: usize, at: V, mad: bool) {
    let (from, left) = (g.s.players[i].p, g.s.players[i].left_foot);
    let way = at - from;
    if way.len() < 4. {
        g.place(i, from);
        return g.face(i, at);
    }
    let stride = if mad { 4.6 } else { 3.7 } / HZ as f32;
    let hand = if left { 1. } else { -1. };
    let room = if roomy(g, from, 2.) { 2. } else { 0.5 };
    for turn in 0..7 {
        let d = way.unit().rot(hand * turn as f32 * 0.4);
        if roomy(g, from + d * (stride + 0.4), room) {
            g.place(i, from + d * stride);
            return g.face(i, from + d * 3.);
        }
    }
    // Stuck this way round. Try the other.
    g.s.players[i].left_foot = !left;
    g.walk(i, V(from.0 * 1.2, from.1 * 1.2), 3.);
}
