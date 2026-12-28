use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
// What the horse is doing, kept in `slot` so that players see it, with the ticks since it
// began in `load`. The numbers match `client/src/render/stages/airport.rs`.
const LEAP: u8 = 10;
const TROT: u8 = 11;
const PAW: u8 = 12;
const GALLOP: u8 = 13;
const REAR: u8 = 14;
const STOMP: u8 = 15;
const GLARE: u8 = 16;
// Styles tell the pictures of the attacks apart.
const HOOVES: u32 = 1;
const TRAIL: u32 = 2;
const EYES: u32 = 3;
const CART: u32 = 4;

/// Ticks from the warning to the start of the gallop, and units per tick after that.
const WARNING: u32 = 34;
const GALLOPING: f32 = 1.15;
/// The gallop is cut in pieces, so that each one strikes as the horse gets there.
const PIECE: f32 = 6.;
const BURN: u32 = 45;
const REARING: u32 = 34;
const LASERS: u32 = 9;
const SWEEP: u32 = 5;

/// Blucifer has left his pedestal. He runs people down, stomps, and glares.
fn boss(g: &mut Game, i: usize, _: u32) {
    burn(g, i);
    if g.angry(i) && g.s.players[i].wait == 0 {
        g.s.players[i].wait = 1;
        g.news("The storm is here, and so are the baggage carts".into());
    }
    let angry = g.angry(i);
    let p = g.s.players[i].p;
    let Some(near) = g.nearest(p) else { return };
    let a = &mut g.s.players[i];
    a.load += 1;
    let (now, pose) = (a.load, a.slot);
    match pose {
        LEAP => {
            let a = &g.s.players[i];
            let (from, to) = (a.fall, a.landing);
            let u = (now as f32 / 36.).min(1.);
            g.place(i, from + (to - from) * u);
            g.s.players[i].height = 1.2 * (1. - u) + 14. * u * (1. - u);
            if now >= 36 {
                g.s.players[i].height = 0.;
                g.pulse(i);
                turn(g, i, STOMP);
            }
        }
        TROT => {
            // Wide circles around the closest player, with lightning on the way.
            let round = near + (p - near).unit().rot(0.7) * 9.;
            g.walk(i, round, if angry { 7. } else { 5.5 });
            settle(g, i);
            if now == 8 {
                lightning(g, i, angry);
            }
            if now >= if angry { 34 } else { 56 } {
                g.s.players[i].rest += 1;
                let next = [PAW, REAR, GLARE][g.s.players[i].rest as usize % 3];
                turn(g, i, next);
            }
        }
        PAW => {
            if now == 1 {
                aim(g, i);
            }
            if now >= WARNING {
                turn(g, i, GALLOP);
            }
        }
        GALLOP => {
            let to = g.s.players[i].landing;
            let way = to - p;
            g.place(i, p + way.unit() * GALLOPING.min(way.len()));
            settle(g, i);
            if way.len() <= GALLOPING {
                // Below half health he comes straight back.
                let a = &mut g.s.players[i];
                a.target += 1;
                let again = angry && a.target % 3 != 0;
                turn(g, i, if again { PAW } else { TROT });
            }
        }
        REAR => {
            settle(g, i);
            if now == 1 {
                g.face(i, near);
                let front = p + g.s.players[i].dir * 2.4;
                g.mark(i, front, 4., 40, REARING).style = HOOVES;
            }
            if now >= REARING {
                g.pulse(i);
                turn(g, i, STOMP);
            }
        }
        STOMP => {
            settle(g, i);
            if now >= 16 {
                let a = &mut g.s.players[i];
                a.stamina += 1;
                let again = angry && a.stamina % 2 == 1;
                turn(g, i, if again { REAR } else { TROT });
            }
        }
        GLARE => glare(g, i, near, now),
        _ => {
            // Still on the pedestal: jump down beside the squad, but not onto it.
            let front = p + V((near.0 - p.0).clamp(-12., 12.), 13.);
            let to = g.clearing(front, false).unwrap_or(front);
            g.face(i, to);
            let a = &mut g.s.players[i];
            (a.fall, a.landing) = (p, to);
            (a.rest, a.target, a.stamina, a.wait) = (2, 0, 1, 0);
            g.mark(i, to, 4.5, 40, 36).style = HOOVES;
            turn(g, i, LEAP);
        }
    }
}
fn turn(g: &mut Game, i: usize, pose: u8) {
    let a = &mut g.s.players[i];
    (a.slot, a.load) = (pose, 0);
}
/// He clears cars and solar panels in his stride, and comes back down after them.
fn settle(g: &mut Game, i: usize) {
    let a = &g.s.players[i];
    let ahead = if a.slot == GALLOP { 5. } else { 0. };
    let under = [-1.5, 0., 1.5, ahead].map(|x| surface(&g.walls, a.p + a.dir * x));
    let floor = under.into_iter().fold(0., f32::max);
    let a = &mut g.s.players[i];
    a.height += (floor - a.height) * 0.3;
    if a.height < 0.02 {
        a.height = 0.;
    }
}
/// Pick somebody, and mark the whole lane before running it.
fn aim(g: &mut Game, i: usize) {
    let p = g.s.players[i].p;
    let Some(prey) = g.anyone() else { return };
    let far = ((prey - p).len() + 9.).clamp(18., 34.);
    let want = (p + (prey - p).unit() * far).bounded(g.s.half());
    let to = g.clearing(want, false).unwrap_or(want);
    g.face(i, to);
    g.s.players[i].landing = to;
    let (way, all) = ((to - p).unit(), (to - p).len());
    let pieces = (all / PIECE).ceil().max(1.) as u32;
    let long = all / pieces as f32;
    for n in 0..pieces {
        let from = p + way * (long * n as f32);
        let wait = WARNING + (long * n as f32 / GALLOPING) as u32;
        let shot = g.lane(i, from, from + way * long, 2.1, 40, wait);
        shot.style = TRAIL;
        // A jetpack is above all this.
        shot.reach = 3.6;
        // It keeps burning after he is gone.
        shot.span += BURN - shot.after;
        shot.time += BURN - shot.after;
        shot.after = BURN;
    }
}
/// Blue fire where he ran. It nips at whoever stands in it.
fn burn(g: &mut Game, i: usize) {
    if g.s.tick % 10 != 0 {
        return;
    }
    let owner = g.s.players[i].id;
    let hot = |b: &&Shot| b.style == TRAIL && b.time + 8 < b.after && b.time > 8;
    let fires: Vec<Shot> = g.s.shots.iter().filter(hot).copied().collect();
    for j in 0..g.s.players.len() {
        let t = &g.s.players[j];
        if t.team == 1 || t.down > 0 || t.height > HOP {
            continue;
        }
        let q = t.p;
        let inside = fires.iter().any(|b| {
            let lane = b.end - b.p;
            let along = (q - b.p).dot(lane.unit()).clamp(0., lane.len());
            (q - b.p - lane.unit() * along).len() < b.size * 0.8
        });
        if inside {
            g.damage(j, owner, 1, 5, false, V(0., 0.), 0);
        }
    }
}
/// Red beams from both eyes that sweep a wide fan. He cannot look behind himself.
fn glare(g: &mut Game, i: usize, near: V, now: u32) {
    let angle = |n: f32| (n / (LASERS - 1) as f32 - 0.5) * 1.9;
    if now == 1 {
        g.face(i, near);
        let a = &mut g.s.players[i];
        a.landing = a.dir;
        // Left to right, then the other way next time.
        a.lift = if a.rest % 2 == 0 { 1. } else { -1. };
        let (p, d, side) = (a.p, a.dir, a.lift);
        for n in 0..LASERS {
            let v = d.rot(angle(n as f32) * side);
            let wait = 32 + n * SWEEP;
            g.lane(i, p + v * 2., p + v * 19., 1.5, 32, wait).style = EYES;
        }
    }
    let a = &mut g.s.players[i];
    let n = (now as f32 - 32.) / SWEEP as f32;
    let look = angle(n.clamp(0., (LASERS - 1) as f32)) * a.lift;
    // He turns to where the sweep begins first.
    a.dir = a.landing.rot(look * (now as f32 / 14.).min(1.));
    if now >= 32 + LASERS * SWEEP + 10 {
        turn(g, i, TROT);
    }
}
fn lightning(g: &mut Game, i: usize, angry: bool) {
    for q in g.marks() {
        g.mark(i, q, 2.8, 30, 36);
    }
    // Strays keep people moving.
    for _ in 0..if angry { 5 } else { 1 } {
        let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 16.;
        if let Some(q) = g.anyone() {
            let late = (g.rng() * 14.) as u32;
            g.mark(i, q + wide, 2.8, 30, 38 + late);
        }
    }
}
/// The automatic baggage system never quite died: now and then a train of carts crosses
/// the prairie at full speed, and far more often once the storm is here.
fn always(g: &mut Game, beat: u32) {
    let storm = g.s.players.iter().position(|p| p.role.is_boss());
    let every = match storm {
        Some(i) if g.angry(i) => 210,
        Some(_) => return,
        None => 660,
    };
    if beat < 10 * HZ || beat % every != 0 || g.s.shots.iter().any(|b| b.style == CART) {
        return;
    }
    let Some(i) = g.s.players.iter().position(|p| p.team == 1 && p.dead == 0) else {
        return;
    };
    // The open rows between the roads and the solar panels. Take the one with company.
    let near = g.anyone().map_or(0., |q| q.1);
    let row = [-12.3, 4.2, 16.2]
        .map(|z| z * SCALE)
        .into_iter()
        .min_by(|a, b| (a - near).abs().total_cmp(&(b - near).abs()))
        .unwrap_or(0.);
    let way = if g.rng() < 0.5 { 1. } else { -1. };
    let long = X * 2. / 10.;
    for n in 0..10 {
        let x = |n: u32| (n as f32 * long - X) * way;
        let shot = g.lane(i, V(x(n), row), V(x(n + 1), row), 1.4, 35, 36 + n * 9);
        shot.style = CART;
        shot.reach = 1.9;
    }
}
