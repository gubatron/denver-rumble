use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// What the pictures show: the act goes in `slot`.
const WALK: u8 = 0;
const THROW: u8 = 1;
const SPEECH: u8 = 2;
const RIBBON: u8 = 3;
const HOMES: u8 = 4;
/// Styles of shots: `client/src/render/stages/capitol.rs`.
const KEYS: u32 = 1;
const HOME: u32 = 2;
const STAMP: u32 = 3;
const ROUND: u32 = 430;
/// Where he likes to be seen, around the star. Drawing grid.
const STOPS: [V; 4] = [V(0., -9.), V(6., 0.), V(0., 9.), V(-6., 0.)];

/// The mayor hands out hotel keys, gives a speech, cuts a ribbon and announces housing.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let (round, t) = (beat / ROUND, beat % ROUND);
    let angry = g.angry(i);
    let at = g.s.players[i].p;
    let squad = g.s.humans();
    g.s.players[i].slot = match t {
        10..75 => THROW,
        95..165 => SPEECH,
        185..260 => RIBBON,
        290..350 => HOMES,
        _ => WALK,
    };
    if matches!(t, 0..10 | 75..95 | 165..185 | 260..290 | 350..) {
        let n = round as usize + usize::from(t >= 165);
        let pace = if angry { 6. } else { 4.6 };
        g.walk(i, STOPS[n % STOPS.len()] * SCALE, pace);
    } else {
        g.s.players[i].moving = false;
    }
    if g.s.players[i].slot != WALK
        && !(200..260).contains(&t)
        && let Some(near) = g.nearest(at)
    {
        g.face(i, near);
    }
    match t {
        // A free room for everyone. Do not be in it.
        20 | 40 | 60 => {
            for _ in 0..1 + squad.div_ceil(2) {
                let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 3.5;
                if let Some(spot) = g.anyone() {
                    g.lob(i, spot + wide, 2.5, 20, 36).style = KEYS;
                }
            }
        }
        // The speech goes on longer when it goes badly.
        110 => g.pulse(i),
        140 if angry => g.pulse(i),
        // Ribbons fan out from him, then the scissors run along them.
        200 => {
            let ahead = g.s.players[i].dir;
            let side: i32 = if angry { 2 } else { 1 };
            for n in -side..=side {
                let way = ahead.rot(n as f32 * 0.5);
                g.lane(i, at + way * 1.4, at + way * 24., 1.2, 34, 42);
            }
        }
        // Housing first, warnings second.
        300 => {
            for spot in g.marks() {
                g.mark(i, spot, 2.8, 32, 45).style = HOME;
            }
            for _ in 0..if angry { 5 } else { 3 } {
                let wide = V(4. + 5. * g.rng(), 0.).rot(g.rng() * std::f32::consts::TAU);
                if let Some(spot) = g.anyone() {
                    g.mark(i, spot + wide, 2.8, 32, 58).style = HOME;
                }
            }
        }
        // Somebody already lives in them.
        345 => tenants(g, at),
        _ => {}
    }
}
/// A few more of the horde come out from behind him.
fn tenants(g: &mut Game, at: V) {
    let squad = g.s.humans();
    let role = Role::Minion(Level::Capitol);
    for n in 0..3 + squad / 2 {
        let foes = g.s.players.iter().filter(|p| p.bot && p.dead == 0);
        if foes.count() > 8 + squad * 2 {
            return;
        }
        let door = at + V(3.2, 0.).rot(n as f32 * 1.3);
        let Some(p) = g.clearing(door, false) else {
            return;
        };
        g.send_in(role, breed(role, g.seq + 1).1, p, 0.);
    }
}
/// While the secretary is around, people get struck off the list.
fn always(g: &mut Game, beat: u32) {
    if beat % 55 != 25 {
        return;
    }
    let busy = |p: &Player| matches!(p.role, Role::Elite(_)) && p.dead == 0;
    let Some(i) = g.s.players.iter().position(busy) else {
        return;
    };
    for _ in 0..1 + g.s.humans() / 3 {
        if let Some(at) = g.anyone() {
            g.mark(i, at, 2.5, 24, 34).style = STAMP;
        }
    }
}
