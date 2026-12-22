use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// The graves he comes up from, in turn, in the drawing grid.
const HAUNTS: [V; 5] = [
    V(0., 9.),
    V(-15., -3.6),
    V(15., -3.6),
    V(-22.5, 8.5),
    V(22.5, 8.5),
];
/// Ticks he spends at each one, and when he starts to sink.
const STAY: u32 = 365;
const LEAVE: u32 = 318;
const SINK: u32 = 24;
/// How each circle is drawn: `blow` in `client/src/render/stages/cheesman.rs`.
const SHADOW: u32 = 1;
const ARRIVAL: u32 = 2;
/// The Ghost of Karl haunts one grave after another.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let (visit, t) = (beat / STAY, beat % STAY);
    let grave = |n: u32| HAUNTS[n as usize % HAUNTS.len()] * SCALE;
    let at = grave(visit);
    if t == 0 {
        g.place(i, at);
    }
    // How deep he is, for the picture. Nothing hurts him while he is on his way.
    let deep = match t {
        0..SINK if visit > 0 => SINK - t,
        LEAVE.. => (t - LEAVE).min(SINK),
        _ => 0,
    };
    let k = &mut g.s.players[i];
    k.load = deep;
    k.safe = if deep > 0 { 2 } else { 0 };
    // His pose: clawing, swinging the chain or reading aloud.
    k.slot = match t {
        22..125 => 1,
        150..222 => 2,
        228..305 => 3,
        _ => 0,
    };
    if !(150..222).contains(&t)
        && let Some(near) = g.nearest(at)
    {
        g.face(i, near);
    }
    let angry = g.angry(i);
    match t {
        // Hands come up under everyone, again and again. Keep moving.
        30 | 60 | 90 => {
            for spot in g.marks() {
                g.mark(i, spot, 2.1, 24, 30).chill = 40;
                if angry {
                    let side = V(4.2, 0.).rot(g.rng() * std::f32::consts::TAU);
                    g.mark(i, spot + side, 2.1, 24, 30).chill = 40;
                }
            }
        }
        // The chain of unpaid bills sweeps from one side to the other, low enough to jump.
        150 => {
            let ahead = g.s.players[i].dir;
            let turn = if visit % 2 == 0 { 0.5 } else { -0.5 };
            for n in 0..3 {
                let way = ahead.rot(turn * (n as f32 - 1.));
                let ticks = 32 + n * 11;
                g.lane(i, at + way * 1.5, at + way * 18., 1.5, 30, ticks)
                    .reach = 1.;
            }
        }
        235 => raise(g, at),
        // The last chapter: hands in a spiral around him. The gaps turn with it.
        238 if angry => {
            for arm in 0..3 {
                for n in 0..6 {
                    let a = arm as f32 * std::f32::consts::TAU / 3. + n as f32 * 0.42;
                    let spot = at + V(3.2 + 2.3 * n as f32, 0.).rot(a + visit as f32);
                    g.mark(i, spot, 1.7, 24, 30 + 6 * n).chill = 40;
                }
            }
        }
        // The next grave opens the moment he leaves this one.
        LEAVE => g.mark(i, grave(visit + 1), 4., 30, STAY - LEAVE).style = ARRIVAL,
        _ => {}
    }
}
/// Skeletons climb out around him.
fn raise(g: &mut Game, at: V) {
    let level = g.s.level;
    let here = |p: &&Player| matches!(p.role, Role::Minion(_)) && p.dead == 0;
    let up = g.s.players.iter().filter(here).count();
    let squad = g.s.humans();
    for n in up..(up + 1 + squad / 2).min(2 + squad) {
        let spot = at + V(4., 0.).rot(n as f32 * 2.4);
        if let Some(spot) = g.clearing(spot, false) {
            let j = g.send_in(Role::Minion(level), stage(level).minion.name, spot, 0.);
            // Safe while it climbs, which is also how it is drawn.
            g.s.players[j].safe = 30;
        }
    }
}
/// Legend says one tree here casts no shadow. It got loose.
fn always(g: &mut Game, beat: u32) {
    if beat < 12 * HZ
        || !beat.is_multiple_of(9 * HZ)
        || g.s.players.iter().any(|p| p.role.is_boss())
    {
        return;
    }
    let Some(i) = g.s.players.iter().position(|p| p.team == 1 && p.dead == 0) else {
        return;
    };
    let Some(at) = g.anyone() else { return };
    let shadow = g.mark(i, at, 3., 18, 50);
    (shadow.style, shadow.chill) = (SHADOW, 60);
    if beat < 19 * HZ {
        g.news("A tree lost its shadow. Run!".into());
    }
}
