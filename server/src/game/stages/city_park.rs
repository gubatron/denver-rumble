use super::*;
pub(super) const SCRIPT: Script = Script {
    boss,
    always: droppings,
};
// What a goose is doing, in `slot` while `load` counts down. The client draws it.
const HONK: u8 = 1;
const STOMP: u8 = 2;
// How the client tells the attacks apart, in `style`.
const SOUND: u32 = 1;
const SPOT: u32 = 2;
const DIVE: u32 = 3;
const SPLAT: u32 = 4;
const HATCH: u32 = 5;
/// One meeting: walk about, fly two times over the squad, bomb it, land.
const MEETING: u32 = 600;
const UP: u32 = 230;
const FIRST: u32 = 275;
const SECOND: u32 = 365;
const BOMBS: u32 = 419;
const DOWN: u32 = 530;
const LANDED: u32 = 575;
const DIVE_WARNING: u32 = 40;
const SWOOP: u32 = 28;
/// The spotlight stops following this long before it strikes.
const LOCK: u32 = 26;

/// A drone flies over and does what geese do.
fn droppings(g: &mut Game, t: u32) {
    let boss = g.s.players.iter().any(|p| p.role.is_boss());
    if boss || t < 10 * HZ || t % (7 * HZ) != 0 {
        return;
    }
    let from = g.s.players.iter().position(|p| p.team == 1 && p.dead == 0);
    if let (Some(i), Some(at)) = (from, g.anyone()) {
        let shot = g.mark(i, at, 2., 12, 42);
        (shot.style, shot.chill, shot.reach) = (SPLAT, 50, 3.);
    }
}
/// The living members, in the order of their chairs.
fn members(g: &Game) -> Vec<(usize, usize)> {
    let chairs = stage(Level::CityPark).bosses;
    let mut all: Vec<_> =
        g.s.players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.role.is_boss() && p.dead == 0)
            .map(|(i, p)| (chairs.iter().position(|c| c.0 == p.name).unwrap_or(0), i))
            .collect();
    all.sort();
    all
}
fn boss(g: &mut Game, i: usize, beat: u32) {
    let all = members(g);
    let Some(&(n, _)) = all.iter().find(|m| m.1 == i) else {
        return;
    };
    let lead = all[0].1 == i;
    let t = beat % MEETING;
    let mad = g.angry(i) || all.len() < 3;
    let a = &mut g.s.players[i];
    a.load = a.load.saturating_sub(1);
    if lead {
        follow(g);
        hatch(g);
        match t {
            UP => formation(g, &all),
            t if t == FIRST + DIVE_WARNING + SWOOP / 2 => formation(g, &all),
            DOWN => {
                for &(_, i) in &all {
                    let spot = perch(g);
                    g.s.players[i].landing = spot;
                }
            }
            _ => {}
        }
    }
    match t {
        0..UP => ground(
            g,
            i,
            n,
            t,
            mad,
            all[(beat / MEETING) as usize % all.len()].1,
        ),
        UP..BOMBS => {
            let start = if t < FIRST + DIVE_WARNING + SWOOP / 2 {
                FIRST
            } else {
                SECOND
            };
            dive(g, i, t, start);
        }
        BOMBS..DOWN => bombs(g, i, n, t, mad),
        DOWN..LANDED => {
            let spot = g.s.players[i].landing;
            glide(g, i, spot, 0., LANDED - t);
        }
        // Out of breath. The best moment to shoot.
        _ => stay(g, i),
    }
}
fn stay(g: &mut Game, i: usize) {
    let at = g.s.players[i].p;
    g.place(i, at);
}
fn ground(g: &mut Game, i: usize, n: usize, t: u32, mad: bool, watcher: usize) {
    let from = g.s.players[i].p;
    g.s.players[i].height = 0.;
    let near = g.nearest(from);
    // The camera of one member looks for a dissident.
    if i == watcher && (t == 50 || mad && t == 130) {
        for _ in 0..1 + g.s.humans() / 3 {
            if let Some(at) = g.anyone() {
                let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 9.;
                let shot = g.mark(i, at + wide, 2.6, 36, 90);
                shot.style = SPOT;
            }
        }
    }
    // Below half health they all jump at once, almost.
    if mad && t == 160 + n as u32 * 16 {
        (g.s.players[i].slot, g.s.players[i].load) = (STOMP, 45);
    }
    let (slot, load) = (g.s.players[i].slot, g.s.players[i].load);
    if load > 0 {
        stay(g, i);
        match (slot, load) {
            (STOMP, 15) => g.pulse(i),
            (HONK, 20) => shove(g, i),
            _ => {}
        }
        return;
    }
    let Some(at) = near else {
        return stay(g, i);
    };
    let honks = t < if mad { 125 } else { 185 };
    if honks && (t + n as u32 * 37) % 111 == 40 && (at - from).len() < 12. {
        g.face(i, at);
        stay(g, i);
        let a = &mut g.s.players[i];
        (a.slot, a.load) = (HONK, 50);
        let to = from + a.dir * 11.;
        let shot = g.lane(i, from, to, 2.4, 20, 30);
        (shot.style, shot.chill, shot.reach) = (SOUND, 40, 3.);
        return;
    }
    // Keep some room between the members.
    let away = (from - at).unit().rot((n as f32 - 1.) * 0.35);
    let goal = at + away * 5.;
    if (goal - from).len() > 0.8 {
        g.walk(i, goal, if mad { 3.8 } else { 3. });
    } else {
        stay(g, i);
    }
    g.face(i, at);
}
/// The honk blows everyone in front backwards.
fn shove(g: &mut Game, i: usize) {
    let (from, dir) = (g.s.players[i].p, g.s.players[i].dir);
    for p in g.s.players.iter_mut().filter(|p| !p.bot && p.dead == 0) {
        let v = p.p - from;
        let along = v.dot(dir);
        if (0. ..11.).contains(&along) && (v - dir * along).len() < 2.4 && p.height < 3. {
            p.recoil = dir * 4.;
            p.recoil_ticks = KICK_TICKS;
        }
    }
}
/// Spotlights chase the nearest player, slower than a player walks.
fn follow(g: &mut Game) {
    let marks = g.marks();
    let eyes: Vec<_> = g.s.players.iter().map(|p| (p.id, p.p, p.height)).collect();
    for b in g.s.shots.iter_mut() {
        if b.kind != STRIKE || b.style != SPOT || b.time <= b.after {
            continue;
        }
        if let Some(e) = eyes.iter().find(|e| e.0 == b.owner) {
            (b.p, b.start_h) = (e.1, e.2);
        }
        let end = b.end;
        let far = |p: &V| (*p - end).len();
        let prey = marks.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        if let (Some(&at), true) = (prey, b.time > b.after + LOCK) {
            let way = at - end;
            b.end = end + way.unit() * way.len().min(5.4 / HZ as f32);
        }
    }
}
/// Eggs with a red light hatch where they land.
fn hatch(g: &mut Game) {
    let nests: Vec<_> =
        g.s.shots
            .iter()
            .filter(|b| b.kind == LOB && b.style == HATCH && b.time == 1)
            .map(|b| b.end)
            .collect();
    for at in nests {
        let small = |p: &&Player| matches!(p.role, Role::Minion(_)) && p.dead == 0;
        if g.s.players.iter().filter(small).count() < 3 + g.s.humans() {
            let p = g.clearing(at, false).unwrap_or(at);
            let name = stage(Level::CityPark).minion.name;
            g.send_in(Role::Minion(Level::CityPark), name, p, 0.);
        }
    }
}
/// Three lanes side by side over somebody. The long way of the park has the most room.
fn formation(g: &mut Game, all: &[(usize, usize)]) {
    let at = g.anyone().unwrap_or(V(0., 0.));
    let away = if g.s.players[all[0].1].p.0 > at.0 {
        -1.
    } else {
        1.
    };
    let d = V(away, 0.).rot((g.rng() - 0.5) * 1.3);
    let side = V(-d.1, d.0);
    for &(n, i) in all {
        let n = n as f32 - 1.;
        let half = g.s.half();
        let a = &mut g.s.players[i];
        a.landing = (at - d * (19. + 3.5 * n.abs()) + side * (n * 4.6)).bounded(half);
        // Scripted enemies never recoil, so the end of the lane can wait there.
        a.recoil = (at + d * (19. - 3.5 * n.abs()) + side * (n * 4.6)).bounded(half);
    }
}
fn dive(g: &mut Game, i: usize, t: u32, start: u32) {
    let (from, to) = (g.s.players[i].landing, g.s.players[i].recoil);
    let swoop = start + DIVE_WARNING - SWOOP / 2;
    if t < start {
        glide(g, i, from, 6.5, start - t);
        return;
    }
    if t == start {
        let shot = g.lane(i, from, to, 1.9, 34, DIVE_WARNING);
        (shot.style, shot.reach) = (DIVE, 4.5);
    }
    if t < swoop {
        g.place(i, from);
        g.s.players[i].height = 6.5;
    } else {
        // They pass the middle of the lane at the moment it strikes.
        let u = ((t - swoop) as f32 / SWOOP as f32).min(1.);
        g.place(i, from + (to - from) * u);
        g.s.players[i].height = 0.8 + 5.7 * (2. * u - 1.).powi(2);
    }
    g.face(i, to + (to - from).unit());
}
fn bombs(g: &mut Game, i: usize, n: usize, t: u32, mad: bool) {
    let from = g.s.players[i].p;
    let middle = g.nearest(from).unwrap_or(V(0., 0.));
    let turn = t as f32 * 0.045 + n as f32 * std::f32::consts::TAU / 3.;
    let ring = V(6., 0.).rot(turn);
    glide(g, i, middle + ring, 6.2, 14);
    g.face(i, g.s.players[i].p + V(-ring.1, ring.0));
    let every = if mad { 24 } else { 33 };
    if t > BOMBS + 15 && (t + n as u32 * 11) % every == 0 {
        for k in 0..1 + g.s.humans() / 4 {
            let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 4.;
            if let Some(at) = g.anyone() {
                let shot = g.lob(i, at + wide, 2.7, 26, 38);
                if mad && k == 0 && (t / every) % 2 == 0 {
                    shot.style = HATCH;
                }
            }
        }
    }
}
/// Fly there in `left` ticks.
fn glide(g: &mut Game, i: usize, to: V, height: f32, left: u32) {
    let part = 1. / left.max(1) as f32;
    let (from, h) = (g.s.players[i].p, g.s.players[i].height);
    g.face(i, to);
    g.place(i, from + (to - from) * part);
    g.s.players[i].height = h + (height - h) * part;
}
/// Open ground near the squad with room for a goose.
fn perch(g: &mut Game) -> V {
    let at = g.anyone().unwrap_or(V(0., 0.));
    for _ in 0..24 {
        let p = at + V(6. + 5. * g.rng(), 0.).rot(g.rng() * 6.3);
        let taken =
            g.s.players
                .iter()
                .any(|a| a.role.is_boss() && (a.landing - p).len() < 4.5);
        let clear = (0..9).all(|k| {
            let edge = if k == 8 { 0. } else { 1.8 };
            surface(&g.walls, p + V(edge, 0.).rot(k as f32 * 0.785)) == 0.
        });
        if clear && !taken && p.0.abs() < X - 3. && p.1.abs() < Z - 3. {
            return p;
        }
    }
    V(g.rng() * 14. - 7., 0.)
}
