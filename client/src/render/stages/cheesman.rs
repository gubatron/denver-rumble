use super::*;
use std::f32::consts::TAU;
pub(super) const SHOW: Show = Show {
    tint: |_| 0x23232c,
    helmet: |_| false,
    dress,
    figure,
    scene,
    blow,
    // The lawn is green and so is the ghost. Purple belongs to neither.
    warn: 0xd838ff,
    ..PLAIN
};
/// Beard and hands, skin, and the darker shine of the tail and the graves.
/// Painted, so that the sun shows every lock.
const HAIR: u32 = 0xf0fbf2;
const LOCK: u32 = 0x77ae9d;
const MIST: u32 = 0xa6dcbc;
const PALE: u32 = 0x5fc48c;
const DEEP: u32 = 0x1f9a68;
const COAT: u32 = 0x211932;
const LINING: u32 = 0x513568;
const BONE: u32 = 0xece6cf;
const IRON: u32 = 0x3b4048;
const STONE: u32 = 0xa9aca2;
const DUSK: u32 = 0x16121f;
/// Ticks of sinking in `server/src/game/stages/cheesman.rs`.
const SINK: f32 = 24.;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Boss(_) => karl(m, p, act),
        Role::Minion(_) => skeleton(m, p, act),
        Role::Target(_) => seance(m, puffs, p, act),
        _ => return false,
    }
    true
}
/// How far along a fallen enemy is, from 0 to 1.
fn fallen(p: &Player) -> f32 {
    if p.dead == 0 {
        return 0.;
    }
    1. - p.dead.min(RESPAWN) as f32 / RESPAWN as f32
}
/// A slab that shines.
fn shine(m: &mut Mesh, p: &Pose, at: Pt, size: Pt, k: u32) {
    m.glow(|m| slab(m, p, at, size, k));
}
/// Links from `a` to `b` in `p`, sagging in the middle, with bills hanging from them.
fn chain(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, sag: f32, n: usize, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let at = [0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * u);
        let q = p.of(Pose::at(at[0], at[1], at[2] - sag * 4. * u * (1. - u)));
        let link = q.roll(if i % 2 == 0 { 0.5 } else { -0.9 });
        slab(m, &link, [0., 0., 0.], [0.2, 0.24, 0.17], paint(0x767f92));
        if i % 3 == 1 {
            // Final notice. The stamp is red on both sides.
            let bill = q.roll(0.25 * (i as f32 * 2.).sin());
            slab(m, &bill, [0., 0., -0.4], [0.05, 0.46, 0.6], paint(0xf6f1df));
            slab(
                m,
                &bill,
                [0., 0., -0.3],
                [0.07, 0.34, 0.12],
                paint(0xd8202a),
            );
            slab(m, &bill, [0., 0., -0.5], [0.07, 0.3, 0.05], paint(0x4a4a55));
        }
    }
}
/// An open hand reaching along +x from the wrist, palm down.
fn hand(m: &mut Mesh, p: &Pose, size: f32, curl: f32, k: u32) {
    let p = p.grow(size);
    shine(m, &p, [0.2, 0., 0.], [0.42, 0.46, 0.17], k);
    for i in 0..4 {
        let y = -0.18 + 0.12 * i as f32;
        let joint = p.of(Pose::at(0.4, y, 0.).yaw(y * 1.1).pitch(curl * 0.5));
        shine(m, &joint, [0.14, 0., 0.], [0.3, 0.09, 0.11], k);
        let tip = joint.of(Pose::at(0.28, 0., 0.).pitch(curl));
        shine(m, &tip, [0.12, 0., 0.], [0.26, 0.07, 0.08], k);
    }
    let thumb = p.of(Pose::at(0.12, 0.24, 0.).yaw(0.9).pitch(curl * 0.4));
    shine(m, &thumb, [0.14, 0., 0.], [0.32, 0.1, 0.11], k);
}
/// A philosopher with more beard than body, dragging every bill he never paid.
fn karl(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let white = act.hurt > 0.3;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let gone = fallen(p);
    // He sinks into the grave to travel, and for good when he is beaten.
    let deep = (p.load as f32 / SINK).max(gone * gone);
    let mut root = Pose::stand(p.p, p.height + 0.14 * (t * 1.7).sin() - 7. * deep, p.dir);
    if gone > 0. {
        root = root.yaw(gone * 9.).pitch(-0.5 * gone);
    } else {
        root = root.yaw(p.load as f32 * 0.14);
    }
    // No legs: a tail that curls away to nothing.
    for i in 0..7 {
        let u = i as f32 / 6.;
        let sway = (t * 2.4 - u * 3.4).sin() * 0.5 * (1. - u);
        let ring = root.of(Pose::at(-0.5 * (1. - u), sway, 0.15 + 1.75 * u).yaw(u * 2. - t));
        let w = 0.22 + 1.15 * u;
        m.glow(|m| {
            oval(
                m,
                &ring,
                [0., 0., 0.],
                [w, w, 0.46],
                paint(if i % 2 == 0 { PALE } else { DEEP }),
            )
        });
    }
    let casting = p.slot == 2;
    let twist = if casting { 0.5 * (t * 5.).sin() } else { 0. };
    let body = root.of(Pose::at(0., 0., 1.9).yaw(twist).pitch(0.06));
    let mut b = |at, size, k| slab(m, &body, at, size, paint(k));
    // The frock coat, open over a waistcoat, with rags for a hem.

    b([-0.05, 0., 0.2], [1.2, 1.95, 0.5], COAT);
    b([-0.05, 0., 1.72], [1.1, 2.5, 0.42], COAT);
    b([0.5, 0., 0.9], [0.1, 0.72, 1.5], 0xb8c4b4);
    for s in [-1., 1.] {
        b([0.53, s * 0.5, 1.05], [0.12, 0.34, 1.3], LINING);
        b([-0.05, s * 1.22, 1.7], [0.9, 0.35, 0.62], LINING);
        b([-0.6, s * 0.14, 1.], [0.06, 0.07, 1.4], LINING);
        b([-0.63, s * 0.36, 0.55], [0.06, 0.16, 0.16], 0xd8b040);
    }
    tailor(m, &body, [-0.05, 0., 0.95], [1.32, 2.43, 1.83], paint(COAT));
    for s in [-1., 1.] {
        let pad = body.of(Pose::at(0., s * 1.17, 1.75).roll(-s * 0.37));
        for i in 0..3 {
            let u = i as f32;
            oval(
                m,
                &pad,
                [0., s * 0.14 * u, 0.22 - 0.146 * u],
                [1.16 - 0.094 * u, 0.737, 0.51],
                paint([0x695a73, 0x493651, 0x362741][i]),
            );
        }
        strap(
            m,
            &body.of(Pose::at(0.568, s * 0.64, 1.).roll(-s * 0.31).grow(1.36)),
            0x432728,
            white,
        );
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let long = 0.5 + 0.38 * (i as f32 * 2.7).sin().abs();
        let flap = 0.16 + 0.12 * (t * 3. + i as f32 * 1.3).sin();
        let rag = body.of(Pose::at(0.55 * a.cos() - 0.05, 0.9 * a.sin(), 0.02)
            .yaw(a)
            .pitch(-flap));
        let k = if i % 2 == 0 { COAT } else { LINING };
        tailor(m, &rag, [0., 0., -long / 2.], [0.1, 0.42, long], paint(k));
    }
    // Chains across the chest and the back.
    for x in [0.72, -0.72] {
        chain(m, &body, [x, 1.1, 1.75], [x, -0.95, 0.35], 0.15, 9, white);
    }
    head(m, &body, t, white);
    arms(m, &body, p.slot, t, white);
}
/// The hair is the ghost. Everything else hangs from it.
fn head(m: &mut Mesh, body: &Pose, t: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let head = body.of(Pose::at(0.16, 0., 2.4).pitch(-0.42 + 0.06 * (t * 1.9).sin()));
    oval(m, &head, [0.1, 0., 0.5], [0.96, 1.18, 1.31], paint(PALE));
    slab(
        m,
        &head,
        [0.58, 0., 0.42],
        [0.18, 0.22, 0.2],
        paint(0x86dcab),
    );
    for s in [-1., 1.] {
        oval(
            m,
            &head,
            [0.43, s * 0.34, 0.365],
            [0.33, 0.42, 0.29],
            paint(0x6fae8c),
        );
        oval(
            m,
            &head,
            [0.52, s * 0.115, 0.43],
            [0.31, 0.145, 0.23],
            paint(0x549476),
        );
        oval(
            m,
            &head,
            [0.65, s * 0.1, 0.395],
            [0.095, 0.066, 0.09],
            paint(DUSK),
        );
    }
    // Hollow eyes with a spark in each, under brows like hedges.
    for s in [-1., 1.] {
        oval(m, &head, [0.52, s * 0.27, 0.6], [0.06, 0.36, 0.36], DUSK);
        shine(
            m,
            &head,
            [0.57, s * 0.24, 0.58],
            [0.05, 0.17, 0.18],
            0xff4a1a,
        );
        let brow = head.of(Pose::at(0.6, s * 0.29, 0.86).roll(s * 0.3));
        oval(m, &brow, [0., 0., 0.], [0.26, 0.5, 0.17], paint(HAIR));
    }
    // A mane that stands up as if he had read the electricity bill.
    oval(m, &head, [-0.3, 0., 0.6], [0.8, 1.5, 1.3], paint(LOCK));
    for (row, x) in [0.12, -0.45].into_iter().enumerate() {
        let n = 11 - 2 * row;
        for i in 0..n {
            let a = -0.5 + 4.14 * i as f32 / (n - 1) as f32;
            let wave = 0.07 * (t * 2.6 + i as f32 * 1.9 + row as f32).sin();
            let long = 0.6 + 0.26 * (i as f32 * 2.3 + row as f32).sin().abs();
            let lock = head.of(Pose::at(x, 0., 0.55).roll(a + wave).yaw(row as f32 * -0.35));
            let k = if (i + row) % 2 == 0 { HAIR } else { LOCK };
            oval(
                m,
                &lock,
                [0., 0.55 + long / 2., 0.],
                [0.63, long * 1.27, 0.45],
                paint(k),
            );
            // The tips burn with grave light.
            m.glow(|m| oval(m, &lock, [0., 0.57 + long, 0.], [0.24, 0.24, 0.156], PALE));
        }
    }
    // Mustache, then a beard down to the waist, wide as a barn door.
    for s in [-1., 1.] {
        let tash = head.of(Pose::at(0.7, s * 0.29, 0.22).roll(s * -0.35));
        oval(m, &tash, [0., 0., 0.], [0.28, 0.6, 0.22], paint(0xffffff));
        slab(
            m,
            &head,
            [0.24, s * 0.6, 0.15],
            [0.66, 0.4, 0.9],
            paint(LOCK),
        );
    }
    for (row, (z, wide, n)) in [
        (-0.12, 1.4, 5),
        (-0.58, 1.65, 6),
        (-1.06, 1.35, 5),
        (-1.5, 0.9, 3),
        (-1.88, 0.42, 1),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n {
            let y = wide * ((i as f32 + 0.5) / n as f32 - 0.5);
            let wave = 0.06 * (t * 2.2 + i as f32 + row as f32 * 0.8).sin();
            let odd = (i % 2) as f32;
            let at = [0.62 + wave + 0.12 * odd, y, z - 0.1 * odd];
            let k = if (i + row) % 2 == 0 { HAIR } else { LOCK };
            let tuft = head.of(Pose {
                o: at,
                ..Pose::HOME
            }
            .roll(0.4 * y + wave * 2.)
            .pitch(-0.21));
            tailor(
                m,
                &tuft,
                [0.; 3],
                [0.59, wide / n as f32 * 1.48, 0.91],
                paint(k),
            );
            oval(m, &tuft, [0.22, 0., 0.03], [0.14, 0.14, 0.6], paint(HAIR));
        }
    }
    shine(m, &head, [0.62, 0., -2.2], [0.2, 0.2, 0.2], PALE);
}
/// The left hand holds the book. The right one does the work.
fn arms(m: &mut Mesh, body: &Pose, pose: u8, t: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    let shake = 0.1 * (t * 11.).sin();
    // Turn, tip and curl of each arm: book first, then the working hand.
    let (left, right) = match pose {
        // Claws up, dragging the hands out of the ground.
        1 => ([0.5, -1. + shake, 0.8], [-0.5, -1. - shake, 0.8]),
        2 => ([0.7, 0.1, 0.5], [-0.3 + 0.9 * (t * 5.).sin(), -0.25, 1.1]),
        3 => ([-0.25, -0.1, 0.3], [-0.7, -1.25 + shake, 0.2]),
        _ => ([0.1, 0.25, 0.4], [-0.35, 0.35 + shake * 0.5, 0.7]),
    };
    for (s, [turn, tip, curl]) in [(1., left), (-1., right)] {
        let arm = body.of(Pose::at(0.1, s * 1.25, 1.65).yaw(turn).pitch(tip));
        oval(m, &arm, [0.55, 0., 0.], [1.5, 0.69, 0.69], paint(COAT));
        // Wide sleeves, torn at the cuff.
        oval(m, &arm, [1.25, 0., -0.08], [0.5, 0.68, 0.72], paint(LINING));
        slab(m, &arm, [1.3, 0., -0.5], [0.3, 0.4, 0.4], paint(COAT));
        hand(m, &arm.of(Pose::at(1.5, 0., 0.)), 1.45, curl, paint(PALE));
        if s > 0. {
            book(
                m,
                &arm.of(Pose::at(2., 0., 0.42).pitch(-tip - 0.35)),
                t,
                white,
            );
        } else {
            let end = [2.2 + 0.2 * (t * 3.).sin(), 0.4, -1.7];
            chain(m, &arm, [1.6, 0., -0.1], end, 0.1, 7, white);
        }
    }
}
/// Volume four, unfinished and glowing.
fn book(m: &mut Mesh, p: &Pose, t: f32, white: bool) {
    let paint = |k: u32| if white { 0xffffff } else { k };
    for s in [-1., 1.] {
        let half = p.of(Pose::at(0., 0., 0.).roll(s * 0.3));
        slab(
            m,
            &half,
            [0., s * 0.44, 0.],
            [1.15, 0.86, 0.1],
            paint(0xc41f2c),
        );
        shine(m, &half, [0., s * 0.42, 0.1], [1., 0.76, 0.1], 0xd89a30);
        for line in 0..4 {
            let x = 0.3 - 0.2 * line as f32;
            slab(m, &half, [x, s * 0.42, 0.16], [0.06, 0.56, 0.02], 0x8a4a18);
        }
    }
    // Loose pages go up like sparks.
    for i in 0..4 {
        let u = (t * 0.45 + i as f32 * 0.25).fract();
        let page = p.of(Pose::at(
            0.2 * (i as f32).sin(),
            0.7 * (i as f32 * 2. + t).sin(),
            0.2 + 1.5 * u,
        )
        .yaw(t * 2. + i as f32)
        .pitch(u * 3.));
        let w = 0.3 * (1. - u);
        shine(m, &page, [0., 0., 0.], [w, w * 0.8, 0.03], 0xe0b860);
    }
}
/// Bones that never paid rent. They climb out while `safe` runs down.
fn skeleton(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32 * 0.7;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let up = p.safe.min(30) as f32 / 30.;
    let mut root = Pose::stand(p.p, p.height - 2.1 * up, p.dir);
    let gone = fallen(p);
    if gone > 0. {
        root = root.of(Pose::at(0., 0., 0.12 * gone).pitch(-(gone * 4.).min(1.5)));
    }
    let run = if p.moving && up == 0. && gone == 0. {
        (t * 9.).sin()
    } else {
        0.
    };
    let body = root.of(Pose::at(0., 0., 0.9 + 0.05 * run.abs()).pitch(0.16));
    // Backbone, ribs, pelvis and shoulders.
    slab(m, &body, [-0.06, 0., 0.32], [0.1, 0.1, 0.7], paint(BONE));
    slab(m, &body, [0., 0., 0.02], [0.2, 0.42, 0.16], paint(BONE));
    slab(m, &body, [-0.02, 0., 0.66], [0.14, 0.66, 0.1], paint(BONE));
    for i in 0..3 {
        let z = 0.28 + 0.13 * i as f32;
        slab(
            m,
            &body,
            [0.03, 0., z],
            [0.3, 0.4 + 0.05 * i as f32, 0.07],
            paint(BONE),
        );
    }
    let head = body.of(Pose::at(0.04, 0., 0.76).roll(0.12 * (t * 5.).sin()));
    for side in [-1., 1.] {
        for i in 0..3 {
            let rib = body.of(Pose::at(
                0.068,
                side * (0.191 + i as f32 * 0.021),
                0.258 + i as f32 * 0.13,
            )
            .roll(side * 0.48));
            oval(m, &rib, [0.; 3], [0.29, 0.094, 0.13], paint(0xc7af83));
        }
        oval(
            m,
            &head,
            [0.144, side * 0.124, 0.141],
            [0.134, 0.125, 0.105],
            paint(BONE),
        );
        for i in 0..3 {
            tailor(
                m,
                &head,
                [0.2, side * (0.019 + 0.039 * i as f32), 0.094],
                [0.04, 0.033, 0.067],
                paint(BONE),
            );
        }
    }
    oval(
        m,
        &head,
        [0.02, 0., 0.24],
        [0.416, 0.428, 0.39],
        paint(BONE),
    );
    slab(
        m,
        &head,
        [0.08, 0., 0.03 - 0.04 * (t * 12.).sin().max(0.)],
        [0.26, 0.26, 0.1],
        paint(BONE),
    );
    for s in [-1., 1.] {
        slab(m, &head, [0.21, s * 0.095, 0.24], [0.03, 0.12, 0.13], DUSK);
        shine(
            m,
            &head,
            [0.23, s * 0.095, 0.24],
            [0.02, 0.05, 0.05],
            0x5affa0,
        );
    }
    slab(m, &head, [0.215, 0., 0.13], [0.02, 0.05, 0.05], DUSK);
    // A red beret, worn to every meeting since 1890.
    oval(
        m,
        &head,
        [-0.03, 0.04, 0.43],
        [0.46, 0.5, 0.1],
        paint(0xc8202c),
    );
    slab(
        m,
        &head,
        [-0.03, 0.04, 0.5],
        [0.06, 0.06, 0.08],
        paint(0xc8202c),
    );
    for s in [-1., 1.] {
        let hip = root.of(Pose::at(0., s * 0.14, 0.9).pitch(-0.7 * run * s));
        slab(m, &hip, [0., 0., -0.24], [0.1, 0.1, 0.44], paint(BONE));
        let knee = hip.of(Pose::at(0., 0., -0.46).pitch(0.35 + 0.35 * run * s));
        slab(m, &knee, [0., 0., -0.2], [0.08, 0.08, 0.42], paint(BONE));
        slab(m, &knee, [0.08, 0., -0.41], [0.26, 0.12, 0.07], paint(BONE));
        // Arms straight out, as tradition demands.
        let arm = body.of(Pose::at(0.02, s * 0.32, 0.64).pitch(-0.15 + 0.2 * run * s));
        slab(m, &arm, [0.32, 0., 0.], [0.62, 0.08, 0.08], paint(BONE));
        slab(m, &arm, [0.68, 0., -0.03], [0.16, 0.16, 0.05], paint(BONE));
    }
}
fn dress(k: &mut Kit, p: &Player) {
    uniform(k, p);
    if !matches!(p.role, Role::Elite(_)) {
        return;
    }
    const BLACK: u32 = 0x2b2838;
    const SKIN: u32 = 0xc9c3a6;
    // A long face, sideburns, and a hat as tall as his invoices.
    oval(
        k.m,
        &k.root.of(k.head),
        [0.02, 0., 0.15],
        [0.26, 0.24, 0.38],
        if k.hurt { 0xffffff } else { SKIN },
    );
    k.head([0.17, 0., 0.13], [0.07, 0.06, 0.09], SKIN);
    for s in [-1., 1.] {
        k.head([0.05, s * 0.13, 0.06], [0.16, 0.04, 0.2], 0x3a3430);
        k.head([0.155, s * 0.07, 0.2], [0.02, 0.06, 0.05], BLACK);
        k.head([0.17, s * 0.09, 0.05], [0.04, 0.16, 0.035], 0x3a3430);
    }
    k.head([0., 0., 0.35], [0.54, 0.54, 0.05], BLACK);
    oval(
        k.m,
        &k.root.of(k.head),
        [0., 0., 0.62],
        [0.34, 0.34, 0.52],
        if k.hurt { 0xffffff } else { BLACK },
    );
    k.head([0., 0., 0.42], [0.36, 0.36, 0.09], 0x9a35c8);
    // White shirt, purple tie and coat tails down to the boots.
    k.body([0.2, 0., 0.42], [0.06, 0.18, 0.4], 0xe9e6da);
    k.body([0.235, 0., 0.4], [0.03, 0.07, 0.34], 0x9a35c8);
    for s in [-1., 1.] {
        k.stand([-0.12, s * 0.15, 0.6], [0.2, 0.26, 0.72], BLACK);
        k.stand([0.1, s * 0.22, 0.7], [0.2, 0.12, 0.5], BLACK);
    }
    // One coffin on his back, with a brass plate and a sale sticker.
    k.body([-0.34, 0., 0.5], [0.24, 0.5, 0.4], 0x8a5a32);
    k.body([-0.34, 0., 0.86], [0.24, 0.38, 0.36], 0x8a5a32);
    k.body([-0.34, 0., 0.12], [0.24, 0.36, 0.4], 0x8a5a32);
    k.body([-0.475, 0., 0.74], [0.03, 0.24, 0.12], 0xe0c060);
    k.body([-0.475, 0., 0.38], [0.03, 0.34, 0.2], 0xd8202a);
    k.body([-0.49, 0., 0.38], [0.03, 0.24, 0.06], 0xffffff);
    // The shovel, raised to strike.
    let up = Pose::at(0.34, 0.44, 1.5 + 0.12 * (k.t * 6.).sin());
    k.block(up, [0., 0., 0.], [0.07, 0.07, 1.2], 0x9a6a3a);
    k.block(up, [0., 0., -0.6], [0.08, 0.26, 0.07], 0x9a6a3a);
    k.block(up, [0., 0., 0.78], [0.08, 0.4, 0.44], 0xc6cdd4);
    k.block(up, [0., 0., 1.03], [0.07, 0.24, 0.1], 0xc6cdd4);
    k.block(up, [-0.045, 0., 0.7], [0.02, 0.24, 0.1], 0x7a4b2c);
}
/// The table in the middle of the circle: a crystal ball that somebody has to guard.
fn seance(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    m.drum(p.p, 0.05, 0.75, 0.55, 0x5b3a24, 16);
    m.drum(p.p, 0.8, 0.1, 0.95, 0x7b2a86, 24);
    for i in 0..8 {
        let d = V(0.9, 0.).rot(i as f32 * TAU / 8.);
        m.oriented(pt(p.p + d, 0.62), [0.06, 0.4, 0.5], 0x7b2a86, d.unit());
    }
    m.drum(p.p, 0.9, 0.16, 0.3, 0xd8b040, 14);
    let ball = Pose::stand(p.p, 1.45, V(1., 0.)).yaw(t * 0.6);
    for i in 0..3 {
        let turned = ball.yaw(i as f32 * 0.52).pitch(0.5 * i as f32);
        shine(
            m,
            &turned,
            [0.; 3],
            [0.56; 3],
            [0x7dffc0, DEEP, 0x7dffc0][i],
        );
    }
    particle(puffs, p.p, 1.5, 0.9, 0.12, SPARK);
}
/// The crypt he comes out of, the lanterns around it and two cracked tombs.
fn scene(m: &mut Mesh, puffs: &mut Mesh, s: &State, t: f32) {
    let Some(c) = &s.coop else { return };
    let at = V(0., 9.) * SCALE;
    let open = matches!(c.phase, Phase::Boss | Phase::Won);
    crypt(m, at, open, t);
    if !open {
        let lit = match c.phase {
            Phase::Objective => (c.goal as f32 / 100. * LANTERNS as f32) as usize,
            _ => 0,
        };
        let ready = c.phase == Phase::Objective;
        if ready {
            m.ring(at, 0.1, HOLD, 0.12, 0x7dffc0, 64);
        }
        for i in 0..LANTERNS {
            let q = at + V(HOLD, 0.).rot((i as f32 + 0.5) * TAU / LANTERNS as f32);
            lantern(m, puffs, q, ready && i <= lit, i < lit, t + i as f32);
        }
    }
    for s in [-1., 1.] {
        tomb(m, V(s * 12.5, -7.5) * SCALE, t);
    }
}
const LANTERNS: usize = 10;
fn lantern(m: &mut Mesh, puffs: &mut Mesh, q: V, near: bool, lit: bool, t: f32) {
    m.drum(q, 0.03, 0.12, 0.3, IRON, 10);
    m.bx(pt(q, 0.75), [0.1, 1.3, 0.1], IRON);
    m.bx(pt(q, 1.42), [0.42, 0.07, 0.42], IRON);
    m.bx(pt(q, 1.95), [0.46, 0.09, 0.46], IRON);
    m.bx(pt(q, 2.06), [0.2, 0.14, 0.2], IRON);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        m.bx(pt(q + V(x, z) * 0.17, 1.68), [0.05, 0.5, 0.05], IRON);
    }
    let flicker = 0.03 * (t * 11.).sin();
    if lit {
        m.glow(|m| m.bx(pt(q, 1.67), [0.26, 0.4 + flicker, 0.26], 0x7dffc0));
        particle(puffs, q, 1.7, 1.1, 0.35, SPARK);
    } else {
        m.bx(pt(q, 1.6), [0.16, 0.24, 0.16], 0xd8d2bc);
        if near {
            // The next one is catching.
            m.glow(|m| m.bx(pt(q, 1.76), [0.08, 0.16 + flicker, 0.08], 0xffa030));
        }
    }
}
/// A sealed slab until the boss breaks it. Low enough to walk over.
fn crypt(m: &mut Mesh, q: V, open: bool, t: f32) {
    for (x, z, w, d) in [
        (0., -1.75, 4.6, 0.5),
        (0., 1.75, 4.6, 0.5),
        (-2.05, 0., 0.5, 3.),
        (2.05, 0., 0.5, 3.),
    ] {
        m.bx(pt(q + V(x, z), 0.09), [w, 0.18, d], STONE);
    }
    if !open {
        m.bx(pt(q, 0.12), [3.5, 0.14, 2.9], 0xc3c6ba);
        m.bx(pt(q, 0.2), [0.24, 0.03, 2.1], 0x7c8078);
        m.bx(pt(q + V(0., -0.4), 0.2), [1.3, 0.03, 0.24], 0x7c8078);
        // Something knocks from below.
        let knock = (t * 2.5).sin().max(0.).powi(8);
        m.glow(|m| {
            for (a, b) in [
                (V(-1.7, 0.9), V(-0.5, 0.3)),
                (V(-0.5, 0.3), V(0.3, 1.)),
                (V(0.3, 1.), V(1.7, 0.2)),
            ] {
                m.line(q + a, q + b, 0.215, 0.05 + 0.08 * knock, DEEP);
            }
        });
        return;
    }
    // The pit, and both halves of the lid thrown aside.
    m.bx(pt(q, 0.04), [3.6, 0.03, 3.], 0x081410);
    m.glow(|m| {
        for i in 0..4 {
            let u = (t * 0.35 + i as f32 * 0.25).fract();
            m.ring(q, 0.07, 1.4 * (1. - u) + 0.05, 0.09, DEEP, 20);
        }
    });
    for (side, turn) in [(-1., 0.35), (1., -0.6)] {
        let half = Pose::stand(q + V(side * 3.3, 0.4 * side), 0.34, V(1., 0.).rot(turn))
            .roll(0.05)
            .pitch(side * 0.16);
        slab(m, &half, [0.; 3], [1.7, 2.8, 0.2], 0xc3c6ba);
        slab(m, &half, [side * 0.95, 0.6, 0.], [0.4, 1.1, 0.2], 0xc3c6ba);
    }
    // Sparks of grave light drift up.
    m.glow(|m| {
        for i in 0..6 {
            let u = (t * 0.25 + i as f32 / 6.).fract();
            let d = V(1.3, 0.).rot(i as f32 * 2.1 + t * 0.4);
            m.bx(pt(q + d, u * 3.), [0.12 * (1. - u); 3], PALE);
        }
    });
}
/// A cracked mausoleum built around cover that is already there.
fn tomb(m: &mut Mesh, q: V, t: f32) {
    let top = roof_height(24);
    m.bx(pt(q, 0.12), [4.5, 0.24, 4.5], STONE);
    m.bx(pt(q, top / 2.), [3.7, top - 0.1, 3.7], 0xc3c6ba);
    m.bx(pt(q, top - 0.11), [4.3, 0.22, 4.3], STONE);
    // A door towards the viewer, with light behind the crack.
    for (f, side) in [(V(0., 1.), V(1., 0.)), (V(-1., 0.), V(0., 1.))] {
        let wall = q + f * 1.87;
        for s in [-1., 1.] {
            let at = wall + side * (s * 1.5) + f * 0.12;
            m.drum(at, 0.24, top - 0.46, 0.2, 0xe2e3d8, 12);
        }
        m.oriented(pt(wall, 0.98), [0.06, 1.7, 1.35], 0x565c5a, f);
        let glow = 0.09 + 0.03 * (t * 2.).sin();
        m.glow(|m| {
            for (y, x) in [(0.5, 0.08), (0.95, -0.06), (1.4, 0.1)] {
                m.oriented(
                    pt(wall + side * x + f * 0.04, y),
                    [0.04, 0.5, glow],
                    DEEP,
                    f,
                );
            }
        });
        m.oriented(pt(wall + f * 0.05, 1.98), [0.06, 0.2, 1.7], 0x7c8078, f);
    }
    // Broken corners of the gable. The middle of the roof stays clear to stand on.
    for (x, z, h, turn) in [
        (-1.6, -1.6, 0.7, 0.2),
        (1.5, -1.7, 1.1, -0.3),
        (1.7, 1.4, 0.4, 0.5),
    ] {
        m.oriented(
            pt(q + V(x, z), top + h / 2.),
            [0.5, h, 0.5],
            0xc3c6ba,
            V(1., 0.).rot(turn),
        );
    }
}
/// Hands from the grave, the chain, the loose shadow and the next grave opening.
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    if b.kind == BEAM {
        return swing(m, b, u);
    }
    match b.style {
        1 => shadow(m, b, u, t),
        2 => {
            // A whirl of light over the grave he is about to leave.
            m.glow(|m| {
                for i in 0..5 {
                    let a = i as f32 * TAU / 5. + t * 3.;
                    let r = b.size * (1. - 0.5 * u.min(1.));
                    let (from, to) = (V(r, 0.).rot(a), V(r * 0.35, 0.).rot(a + 0.9));
                    m.line(b.end + from, b.end + to, 0.1, 0.22, DEEP);
                }
            });
            let up = if u > 1. { 2. - u } else { u * 0.5 };
            for i in 0..6 {
                let d = V(b.size * 0.6, 0.).rot(i as f32 * TAU / 6.);
                particle(puffs, b.end + d, 0.5 + up, 1.1, 0.6 * up, 0.);
            }
        }
        _ => grasp(m, puffs, b, u, t),
    }
}
/// The soil bulges, fingertips show, then a hand as big as a man grabs at the air.
fn grasp(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let grow = u.min(1.);
    m.drum(
        b.end,
        0.02,
        0.05 + 0.12 * grow,
        b.size * 0.5 * grow,
        0x4a3524,
        14,
    );
    for i in 0..7 {
        let d = V(b.size * (0.35 + 0.25 * grow), 0.).rot(i as f32 * 0.9);
        m.oriented(
            pt(b.end + d, 0.1),
            [0.3, 0.2 * grow + 0.05, 0.24],
            0x6a4a32,
            d.unit(),
        );
    }
    let high = if u < 0.45 {
        return;
    } else if u < 1. {
        0.7 * (u - 0.45) / 0.55
    } else {
        // Up at once, then slowly back down.
        2.9 * (1. - (u - 1.).powi(2)).max(0.)
    };
    let turn = V(1., 0.).rot(b.end.0 * 3. + b.end.1);
    let shake = if u < 1. { 0.12 * (t * 30.).sin() } else { 0. };
    let wrist = Pose::stand(b.end, high - 2., turn)
        .pitch(-std::f32::consts::FRAC_PI_2 + shake)
        .roll(shake);
    let curl = if u < 1. { 0.1 } else { ((u - 1.) * 3.).min(1.) };
    shine(m, &wrist, [-0.5, 0., 0.], [1.4, 0.44, 0.4], PALE);
    hand(m, &wrist, 2.1, curl, PALE);
    slab(m, &wrist, [-0.35, 0., 0.], [0.6, 0.72, 0.66], COAT);
    if u > 1. {
        particle(puffs, b.end, 0.4, 1.3, 0.4 * (2. - u), 0.);
    }
}
/// The chain lies in wait along the lane, then whips up through it.
fn swing(m: &mut Mesh, b: &Shot, u: f32) {
    let way = b.end - b.p;
    let f = way.unit();
    let side = V(-f.1, f.0);
    if u < 1. {
        // Dashes run outwards along the lane.
        m.glow(|m| {
            for i in 0..9 {
                let d = ((i as f32 + u * 4.) / 9.).fract() * way.len();
                m.line(b.p + f * d, b.p + f * (d + 0.8), 0.1, 0.16, MIST);
            }
        });
        return;
    }
    let left = 2. - u;
    let lane = Pose::stand(b.p, 0.75 + 0.25 * left, f);
    for s in [-0.5, 0.5] {
        let y = s * b.size;
        chain(
            m,
            &lane,
            [0., y, 0.],
            [way.len(), y, 0.],
            -0.3 * left,
            26,
            false,
        );
    }
    m.glow(|m| {
        let w = b.size * left;
        m.line(
            b.p - side * w * 0.4,
            b.end - side * w * 0.4,
            0.14,
            w * 0.5,
            DEEP,
        );
        m.line(
            b.p + side * w * 0.4,
            b.end + side * w * 0.4,
            0.14,
            w * 0.5,
            DEEP,
        );
    });
}
/// A tree's shadow with no tree. The branches close when it strikes.
fn shadow(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let grow = u.min(1.);
    let turn = 0.25 * (t * 1.3).sin();
    let fade = if u > 1. { 2. - u } else { 1. };
    m.drum(b.end, 0.03, 0.01, 0.6 * fade, DUSK, 12);
    for i in 0..7 {
        let a = i as f32 * TAU / 7. + turn;
        let out = V(1., 0.).rot(a);
        let r = b.size * grow * fade;
        let knee = b.end + out * (r * 0.5);
        m.line(b.end, knee, 0.05, 0.34, DUSK);
        for s in [-0.45, 0.1, 0.5] {
            let tip = knee + out.rot(s) * (r * 0.48);
            m.line(knee, tip, 0.05, 0.16, DUSK);
            if u > 1. {
                // For a moment the branches are real.
                let claw = Pose::stand(tip, 0., out.rot(s)).pitch(-0.35);
                slab(m, &claw, [0., 0., fade], [0.14, 0.14, 2. * fade], DUSK);
            }
        }
    }
}
