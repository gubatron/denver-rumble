use super::*;
pub(super) const SCRIPT: Script = Script { boss, always };
/// It cruises Colfax between the parked cars. Drawing grid.
const LANE: f32 = -7.6;
const STOPS: [f32; 4] = [-12., 5., 14., -5.];
/// How far from the middle it will follow somebody.
const BEAT: f32 = 46.;
const ROUND: u32 = 440;
/// How each attack is drawn: `blow` in `client/src/render/stages/colfax.rs`.
const VACUUM: u32 = 1;
const CASH: u32 = 2;
const STEAM: u32 = 3;
const PULL: f32 = 17.;
/// Manholes over the steam tunnels, in the drawing grid. They match the picture.
const MANHOLES: [V; 12] = [
    V(-17.5, -6.8),
    V(0., -9.2),
    V(17.5, -6.8),
    V(-12., 2.6),
    V(12., 2.6),
    V(-20., 11.2),
    V(1., 10.8),
    V(20., 11.2),
    V(-44., -7.),
    V(44., -7.),
    V(-49., 4.8),
    V(49., 4.8),
];
/// Defund-O-Tron taxes the street.
fn boss(g: &mut Game, i: usize, beat: u32) {
    let (round, t) = (beat / ROUND, beat % ROUND);
    let angry = g.angry(i);
    let at = g.s.players[i].p;
    // Which way the beams go round this time.
    let turn: f32 = if round % 2 == 0 { 0.52 } else { -0.52 };
    // Its pose: throwing, the lighthouse or the vacuum.
    g.s.players[i].slot = match t {
        10..32 | 50..72 | 198..216 => 1,
        105..195 => 2,
        255..352 => 3,
        _ => 0,
    };
    if matches!(t, 0..100 | 200..250 | 365..) {
        let n = round as usize + usize::from(t > 364);
        // The avenue is long, so it works the block where somebody is.
        let block = g
            .nearest(at)
            .map_or(0., |p| (p.0 / SCALE).clamp(-BEAT, BEAT));
        let stop = V(block + STOPS[n % STOPS.len()], LANE) * SCALE;
        g.walk(i, stop, if angry { 5.5 } else { 4.2 });
    } else {
        g.s.players[i].moving = false;
    }
    if !(105..=195).contains(&t)
        && let Some(near) = g.nearest(at)
    {
        g.face(i, near);
    }
    match t {
        // Parking boots: whoever is caught walks slowly for a while.
        20 | 60 | 205 => {
            for _ in 0..1 + g.s.humans() / 2 {
                let wide = V(g.rng() - 0.5, g.rng() - 0.5) * 3.;
                if let Some(spot) = g.anyone() {
                    g.lob(i, spot + wide, 2.4, 18, 38).chill = 80;
                }
            }
        }
        // Below half health the door is open and the takings fall out.
        36 | 215 | 375 if angry => {
            for _ in 0..2 + g.s.humans() / 2 {
                let wide = V(2. + g.rng() * 3., 0.).rot(g.rng() * std::f32::consts::TAU);
                if let Some(spot) = g.anyone() {
                    let bag = g.mark(i, spot + wide, 3.3, 38, 62);
                    (bag.style, bag.boom) = (CASH, true);
                }
            }
        }
        // The neon eye turns like a lighthouse, with a beam ahead and one behind.
        105 => {
            let ahead = g.s.players[i].dir;
            for n in 0..6 {
                let way = ahead.rot(turn * n as f32);
                for side in [-1., 1.] {
                    let way = way * side;
                    g.lane(i, at + way * 1.6, at + way * 26., 0.85, 30, 34 + n * 9);
                }
            }
        }
        // It breathes in, then slams shut.
        255 => g.mark(i, at, 5.2, 42, 95).style = VACUUM,
        _ => {}
    }
    // The head follows the beam that has just fired.
    if (139..184).contains(&t) && (t - 139) % 9 == 0 {
        let a = &mut g.s.players[i];
        a.dir = a.dir.rot(turn);
    }
    if (278..350).contains(&t) {
        breathe_in(g, at, t);
    }
}
/// Pull in everyone who has nothing to hide behind, and their armor first.
fn breathe_in(g: &mut Game, at: V, t: u32) {
    let half = g.s.half();
    for p in &mut g.s.players {
        if p.bot || p.dead > 0 || p.down > 0 || p.power > 0 {
            continue;
        }
        let way = p.p - at;
        let far = way.len();
        let open = ray(&g.walls, at, way.unit(), far, 0.6, p.height + 0.6) >= far;
        if (2. ..PULL).contains(&far) && open {
            p.p = step(
                half,
                &g.walls,
                p.p,
                way.unit() * (-3.8 / HZ as f32),
                p.height,
            );
            if t.is_multiple_of(5) {
                p.armor = (p.armor - 1).max(0);
            }
        }
    }
}
/// Henry vents his steam tunnels through the manholes.
fn always(g: &mut Game, beat: u32) {
    if beat < 11 * HZ
        || !beat.is_multiple_of(8 * HZ)
        || g.s.players.iter().any(|p| p.role.is_boss())
    {
        return;
    }
    let Some(i) = g.s.players.iter().position(|p| p.team == 1 && p.dead == 0) else {
        return;
    };
    let Some(near) = g.anyone() else { return };
    let far = |v: &V| (*v * SCALE - near).len();
    let hole = MANHOLES
        .iter()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .copied();
    if let Some(at) = hole {
        g.mark(i, at * SCALE, 2.6, 24, 45).style = STEAM;
    }
}
