use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// What the pictures show: the attack goes in `slot`, the ticks it has left in `load`.
const BREATH: u8 = 1;
const SLAM: u8 = 2;
const DOORS: u8 = 3;
const FLAKE: u8 = 4;
/// Styles of shots. The furniture is 0 to 2.
const SOAP: u32 = 3;
const ICICLE: u32 = 4;
const SNOWFLAKE: u32 = 5;
/// The Rent Freezer waddles after the squad, stops to attack, and freezes the block.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let a = &mut g.s.players[i];
    a.load = a.load.saturating_sub(1);
    let (from, busy, pose, left) = (a.p, a.load > 0, a.slot, a.load);
    let angry = g.angry(i);
    if let (false, Some(at)) = (busy, g.nearest(from)) {
        stomp(g, i, at, if angry { 3.2 } else { 2.4 });
    }
    // The furniture flies once the door is open.
    if busy && pose == DOORS && left == 32 {
        for n in 0..2 + g.s.humans() / 3 {
            let wide = V(g.rng() - 0.5, g.rng() - 0.5) * (3. + n as f32 * 2.);
            if let Some(at) = g.anyone() {
                let kind = (g.rng() * 3.) as u32;
                g.lob(i, at + wide, 3.2, 34, 42).style = kind.min(2);
            }
        }
    }
    let turn = if angry { 270 } else { 230 };
    match beat % turn {
        30 => spikes(g, i, angry),
        90 => breath(g, i, angry),
        160 => act(g, i, DOORS, 44),
        // A snowflake as big as the block, then another one between its arms.
        200 if angry => {
            act(g, i, FLAKE, 66);
            snowflake(g, i, beat / turn, 0.);
        }
        234 if angry => snowflake(g, i, beat / turn, 0.5),
        _ => {}
    }
}
fn act(g: &mut Game, i: usize, pose: u8, ticks: u32) {
    let a = &mut g.s.players[i];
    (a.slot, a.load, a.moving) = (pose, ticks, false);
}
/// Six lanes out from the boss, `off` of a gap further round. Stand between them.
fn snowflake(g: &mut Game, i: usize, round: u32, off: f32) {
    let from = g.s.players[i].p;
    for n in 0..6 {
        let a = round as f32 * 0.8 + (n as f32 + off) * std::f32::consts::FRAC_PI_3;
        let ray = V(1., 0.).rot(a);
        let shot = g.lane(i, from + ray * 2., from + ray * 24., 1.4, 26, 32);
        (shot.style, shot.chill) = (SNOWFLAKE, 45);
    }
}
/// Lines of ice spikes that run at the nearest player and on past them.
fn spikes(g: &mut Game, i: usize, angry: bool) {
    let from = g.s.players[i].p;
    let Some(at) = g.nearest(from) else { return };
    g.face(i, at);
    act(g, i, SLAM, 34);
    let ahead = (at - from).unit();
    let fan: &[f32] = if angry || g.s.humans() > 3 {
        &[-0.55, 0., 0.55]
    } else {
        &[0.]
    };
    for &a in fan {
        for n in 0..8 {
            let spot = from + ahead.rot(a) * (3. + n as f32 * 2.7);
            // The ice is lower than a good jump.
            g.mark(i, spot, 1.7, 30, 24 + n * 5).reach = 2.4;
        }
    }
}
/// A cold wind down a lane. It slows whoever it catches. An angry one sweeps around.
fn breath(g: &mut Game, i: usize, angry: bool) {
    let from = g.s.players[i].p;
    let Some(at) = g.anyone() else { return };
    g.face(i, at);
    act(g, i, BREATH, if angry { 66 } else { 44 });
    let ahead = (at - from).unit();
    let sweep: &[f32] = if angry { &[-0.45, 0., 0.45] } else { &[0.] };
    for (n, &a) in sweep.iter().enumerate() {
        let way = ahead.rot(a);
        let (near, far) = (from + way * 1.5, from + way * 19.);
        g.lane(i, near, far, 2., 28, 30 + n as u32 * 12).chill = 60;
    }
}
/// Walk towards a place with room for a wide body, sliding around whatever is in the way.
fn stomp(g: &mut Game, i: usize, to: V, speed: f32) {
    let p = g.s.players[i].p;
    g.face(i, to);
    let way = to - p;
    let stride = way.unit() * (speed / HZ as f32);
    let free = |a: V| {
        g.walls
            .iter()
            .all(|&Cover(q, r, _)| (a.0 - q.0).abs() > r.0 + 1.5 || (a.1 - q.1).abs() > r.1 + 1.5)
    };
    let next = if way.len() < 5. {
        None
    } else {
        [0., 0.8, -0.8, 1.57, -1.57]
            .into_iter()
            .map(|a| p + stride.rot(a))
            .find(|&q| free(q))
    };
    g.place(i, next.unwrap_or(p));
}
/// Icicles drop from the strings of lights, until the boss takes over. The salesman throws soap.
fn always(g: &mut Game, beat: u32) {
    let seller = |p: &Player| matches!(p.role, Role::Elite(_)) && p.dead == 0;
    if let Some(i) = g.s.players.iter().position(seller) {
        if beat % 80 != 40 {
            return;
        }
        if let Some(at) = g.anyone() {
            let shot = g.lob(i, at, 2.6, 18, 40);
            (shot.style, shot.chill) = (SOAP, 50);
        }
        return;
    }
    let boss = g.s.players.iter().any(|p| p.role.is_boss());
    if boss || beat < 12 * HZ || beat % 200 != 0 {
        return;
    }
    // They need an owner. Any enemy will do.
    let foe = g.s.players.iter().position(|p| p.bot && p.dead == 0);
    if let (Some(i), Some(at)) = (foe, g.anyone()) {
        g.mark(i, at, 1.9, 20, 40).style = ICICLE;
    }
}
