use super::*;
use crate::render::comrade::fist;
use crate::render::denver::lettering;
pub(super) const SHOW: Show = Show {
    figure,
    blow,
    warn: 0xff3021,
    ..PLAIN
};
// The same numbers as in the script: `Player::slot` and `Shot::style`.
const WALK: u8 = 0;
const VOTE: u8 = 1;
const TAPE: u8 = 2;
const PAPERS: u8 = 3;
const CHARGE: u8 = 4;
const STAMP: u32 = 1;
const RIBBON: u32 = 2;
const RUSH: u32 = 3;
const SPOTLIGHT: u32 = 4;
const WINDUP: f32 = 38.;

const OAK: u32 = 0x713a24;
const PLANK: u32 = 0xae6a38;
const SUIT: u32 = 0x184855;
const RED: u32 = 0xd3141f;
const INK: u32 = 0xff2a30;
const PAPER: u32 = 0xfff6e2;
const BLACK: u32 = 0x1c1a20;
const TAU: f32 = std::f32::consts::TAU;

fn figure(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) -> bool {
    match p.role {
        Role::Target(_) => kiosk(m, p, act),
        Role::Boss(_) => board(m, puffs, p, act),
        Role::Elite(_) => ghost(m, puffs, p, act),
        Role::Minion(_) => form(m, p, act),
        _ => return false,
    }
    true
}
/// Seconds since the body fell.
fn fallen(p: &Player) -> f32 {
    (RESPAWN - p.dead.min(RESPAWN)) as f32 / HZ as f32
}
/// A rubber stamp the size of a person: handle, block and wet red rubber.
fn stamper(m: &mut Mesh, p: &Pose, size: f32, paint: &dyn Fn(u32) -> u32) {
    let p = p.grow(size);
    slab(m, &p, [0., 0., 0.08], [0.9, 1.3, 0.16], paint(RED));
    slab(m, &p, [0., 0., 0.32], [1., 1.4, 0.32], paint(0x6a4e39));
    slab(m, &p, [0., 0., 0.75], [0.26, 0.26, 0.6], paint(PLANK));
    slab(m, &p, [0., 0., 1.15], [0.5, 0.5, 0.34], paint(OAK));
}
/// The boss: three clerks in one jacket behind one desk, on far too many legs.
fn board(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let white = act.hurt > 0.7;
    let paint = |k: u32| if white { 0xffffff } else { k };
    let dead = p.dead > 0;
    let angry = p.hp < p.full() / 2 && !dead;
    let done = p.fuel.saturating_sub(p.load) as f32;
    let pose = if dead { WALK } else { p.slot };
    let rush = pose == CHARGE && done > WINDUP && done < WINDUP + 20.;
    let mut lean = 0.;
    let mut high = 0.;
    // How far down each stamp is, for the left clerk, the chair and the right clerk.
    let mut press = [0.; 3];
    let mut pace = if p.moving && !dead { 9. } else { 0. };
    match pose {
        VOTE => {
            for (n, at) in [(0, 12.), (1, 64.), (2, 38.)] {
                let u = (done - at + 10.) / 10.;
                press[n] = if u < 0. {
                    0.
                } else if u < 1. {
                    -0.35 * (u * TAU / 2.).sin() + u.powi(6)
                } else {
                    (1. - (u - 1.) * 0.7).max(0.)
                };
            }
            // The whole desk jumps when a stamp comes down.
            let hit = press.iter().fold(0f32, |a, &b| a.max(b));
            high = -0.12 * hit;
        }
        TAPE => lean = 0.12 * (done * 0.4).sin(),
        PAPERS => {
            high = 0.18 * (done * 0.9).sin().abs();
            lean = if done > 18. { 0.12 } else { -0.1 };
        }
        CHARGE => {
            if done < WINDUP {
                // Paw the ground like a bull.
                lean = -0.16 * (done / WINDUP);
                pace = 16.;
            } else if rush {
                lean = 0.16;
                pace = 34.;
            }
        }
        _ => {}
    }
    let mut root = Pose::stand(p.p, p.height, p.dir);
    if dead {
        // The legs give way and the desk lands flat.
        let u = (fallen(p) / 0.5).min(1.);
        high = -1.35 * u * u;
        root = root.roll(0.1 * u);
        lean = 0.14 * u;
    }
    let top = root.of(Pose::at(0., 0., 2.02 + high).pitch(lean));

    // Office trousers and good shoes, four on each side.
    for n in 0..8 {
        let row = if n % 2 == 0 { 1. } else { -1. };
        let y = -2.1 + (n / 2) as f32 * 1.4;
        let step = t * pace + n as f32 * 1.9;
        let live = if pace > 0. { 1. } else { 0. };
        let x = row * 0.95 + 0.42 * step.sin() * live;
        let up = 0.32 * step.cos().max(0.) * live;
        let splay = if dead { row * 1.1 } else { 0. };
        let knee = [
            row * 0.95 + (x - row * 0.95) * 0.5,
            y,
            1.1 + up + high * 0.6,
        ];
        let k = paint(if n % 3 == 0 { 0x3c4256 } else { 0x5a5348 });
        let hip = [row * 0.6, y, 1.7 + high];
        let foot = [x + splay, y, 0.16 + up];
        for (a, b) in [(hip, knee), (knee, foot)] {
            let mid = std::array::from_fn(|i| (a[i] + b[i]) / 2.);
            let (dx, dz) = (a[0] - b[0], a[2] - b[2]);
            let long = dx.hypot(dz) + 0.12;
            let at = root.of(Pose {
                o: mid,
                ..Pose::HOME
            });
            slab(m, &at.pitch(dx.atan2(dz)), [0.; 3], [0.36, 0.4, long], k);
        }
        slab(
            m,
            &root,
            [foot[0] + 0.12, y, foot[2] - 0.04],
            [0.66, 0.38, 0.22],
            paint(BLACK),
        );
    }

    // The desk, with the usual answer on both sides.
    slab(m, &top, [0., 0., 0.42], [2.05, 5.7, 0.2], paint(PLANK));
    slab(m, &top, [0., 0., 0.55], [1.7, 5.1, 0.06], paint(0x2f7a4c));
    slab(m, &top, [0., 0., -0.26], [1.86, 5.4, 1.2], paint(OAK));
    for s in [-1., 1.] {
        slab(
            m,
            &top,
            [s * 0.96, 0., -0.3],
            [0.1, 4.4, 1.05],
            paint(BLACK),
        );
        let q = top.point([s * 1.05, 0., -0.3]);
        let along = V(p.dir.1, -p.dir.0) * s;
        if !dead {
            lettering(
                m,
                q,
                along,
                "DENIED",
                0.088,
                if white { 0xffffff } else { INK },
            );
        }
    }

    for s in [-1., 1.] {
        for face in [-1., 1.] {
            let corner = top.of(Pose::at(face * 0.927, s * 2.478, -0.235).yaw(if face > 0. {
                0.
            } else {
                TAU / 2.
            }));
            cast(
                m,
                &corner,
                Model::BILLET,
                [0.; 3],
                [0.185, 0.516, 1.212],
                paint(0x704626),
            );
            strap(
                m,
                &corner.of(Pose::at(0.096, 0., 0.).grow(1.18)),
                0x361f18,
                white,
            );
        }
    }
    // One very wide jacket with room for three.
    let sway = 0.04 * (t * 3.).sin();
    let seat = top.of(Pose::at(-0.25, 0., 0.55).roll(sway));
    slab(m, &seat, [0., 0., 0.55], [0.95, 4.3, 1.1], paint(SUIT));
    slab(m, &seat, [0., 0., 1.12], [0.8, 3.9, 0.16], paint(SUIT));
    // A clenched fist across the back of it.
    fist(
        m,
        &seat.of(Pose::at(-0.49, 0., 0.6)),
        -0.02,
        0.,
        0.95,
        paint(0xffce36),
    );
    for (n, y) in [(0, 1.42), (1, 0.), (2, -1.42)] {
        let tall = if n == 1 { 0.42 } else { 0. };
        slab(m, &seat, [0.49, y, 0.68], [0.05, 0.62, 0.8], paint(PAPER));
        slab(m, &seat, [0.53, y, 0.6], [0.05, 0.2, 0.8], paint(RED));
        if n == 1 {
            slab(m, &seat, [0., 0., 1.3], [0.85, 1.3, 0.5], paint(SUIT));
        }
        for s in [-1., 1.] {
            let lapel = seat.of(Pose::at(0.472, y + s * 0.315, 0.693).roll(-0.39 * s));
            tailor(m, &lapel, [0.; 3], [0.143, 0.426, 1.02], paint(0x346670));
            oval(
                m,
                &seat,
                [-0.025, y + s * 0.42, 0.928],
                [0.96, 0.771, 0.656],
                paint(SUIT),
            );
            for i in 0..3 {
                oval(
                    m,
                    &seat,
                    [0.496, y + s * 0.426, 0.182 + i as f32 * 0.14],
                    [0.083; 3],
                    paint(0xd1a365),
                );
            }
        }
        let talk = (t * 7. + n as f32 * 2.1).sin();
        let head = seat.of(Pose::at(0.05, y, 1.2 + tall)
            .pitch(0.08 * talk - if n == 1 { 0.4 } else { 0.2 })
            .grow(1.75));
        clerk(m, &head, n, talk, angry, &paint);
    }
    // The outer clerks stamp with one hand, the chair with both.
    for (n, s) in [(0, 1.), (2, -1.)] {
        let z = 2.25 - 2.05 * press[n];
        let hand = [0.95, s * 2.35, z];
        arm(m, &seat, [0., s * 2.05, 0.9], hand, &paint);
        let at = seat.of(Pose::at(1., s * 2.35, z - 0.35));
        stamper(m, &at, 0.62, &paint);
    }
    let fly = if pose == TAPE || pose == PAPERS {
        0.25 * (t * 18.).sin()
    } else {
        0.
    };
    // Held high and well back, so the faces stay in view.
    let z = 3.55 - 2.9 * press[1].clamp(-0.3, 1.);
    let x = -0.95 + 2.3 * press[1].max(0.);
    for s in [-1., 1.] {
        arm(
            m,
            &seat,
            [0.1, s * 0.75, 1.2],
            [x, s * 0.42, z + 0.35],
            &paint,
        );
    }
    let stamp = seat.of(Pose::at(x, 0., z - 0.25).roll(fly));
    stamper(m, &stamp, 1.15, &paint);

    // In-trays that never empty.
    for (s, tall) in [(1., 7), (-1., 5)] {
        for n in 0..tall {
            let jog = 0.07 * ((n * 5 + 3) as f32).sin();
            let at = [0.55 + jog, s * 1.35 + jog, 0.62 + n as f32 * 0.09];
            let k = if n % 3 == 1 { 0xffc9b8 } else { PAPER };
            slab(m, &top, at, [0.62, 0.8, 0.075], paint(k));
        }
    }
    if pose == PAPERS || rush || angry {
        // Loose pages everywhere.
        for n in 0..10 {
            let u = (t * 0.7 + n as f32 * 0.618).fract();
            let d = V(1., 0.).rot(n as f32 * 2.4 + t * 0.8);
            let q = p.p + d * (1.4 + 2.2 * u);
            let page = Pose::stand(q, 2.4 + 2.6 * u * (1.4 - u), d).pitch(t * 5. + n as f32);
            slab(m, &page, [0.; 3], [0.36, 0.28, 0.02], PAPER);
        }
    }
    if rush {
        for n in 0..5 {
            let q = p.p - p.dir * (1.2 + n as f32 * 0.7) + V(-p.dir.1, p.dir.0) * (n as f32 - 2.);
            puff(puffs, q, 0.6, 1.1, 0.5);
        }
    }
}
/// A sleeve with a cuff and a hand.
fn arm(m: &mut Mesh, p: &Pose, a: Pt, b: Pt, paint: &dyn Fn(u32) -> u32) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = d[0].hypot(d[1]).hypot(d[2]);
    let front = if d[2].abs() > 0.8 * len {
        [1., 0., 0.]
    } else {
        [0., 0., 1.]
    };
    if len < 0.001 {
        return;
    }
    let sleeve = p.of(Pose::bone(a, b, front));
    oval(
        m,
        &sleeve,
        [len * 0.41, 0., 0.],
        [len + 0.37, 0.65, 0.63],
        paint(SUIT),
    );
    let cuff = sleeve.of(Pose::at(len * 0.81, 0., 0.).pitch(1.57));
    tailor(m, &cuff, [0.; 3], [0.538, 0.543, 0.278], paint(PAPER));
    grasp(
        m,
        &p.of(Pose { o: b, ..Pose::HOME }).grow(0.465),
        if a[1] > 0. { 1. } else { -1. },
        paint(0xe9ad83),
    );
}
/// `p` is at the neck. Each has a face for refusing things.
fn clerk(m: &mut Mesh, p: &Pose, n: usize, talk: f32, angry: bool, paint: &dyn Fn(u32) -> u32) {
    let skin = paint(if angry {
        0xe8806a
    } else {
        [0xf0c3a2, 0xc98d68, 0xf4d2b8][n]
    });
    let mut b = |at, box_, k: u32| oval(m, p, at, box_, paint(k));
    b([0., 0., 0.26], [0.52, 0.54, 0.59], skin);
    b([0.106, 0., 0.092], [0.292, 0.34, 0.217], skin);
    for s in [-1., 1.] {
        b([0.173, s * 0.129, 0.212], [0.156, 0.161, 0.141], skin);
        b([0.19, s * 0.105, 0.318], [0.13, 0.202, 0.158], 0x4d2824);
        b([0., s * 0.253, 0.227], [0.106, 0.078, 0.154], skin);
    }
    b([0.26, 0., 0.22], [0.1, 0.1, 0.13], skin);
    b(
        [0.235, 0., 0.09],
        [0.03, 0.25, 0.05 + 0.04 * talk.abs()],
        0x5a0d12,
    );
    for s in [-1., 1.] {
        b([0.254, s * 0.088, 0.32], [0.03, 0.15, 0.13], 0xffffff);
        b([0.27, s * 0.095, 0.31], [0.02, 0.06, 0.08], BLACK);
        b([0.25, s * 0.088, 0.4], [0.05, 0.18, 0.05], 0x3b2a22);
    }
    // Identical gold teeth, down to the missing incisor.
    for tooth in [-2, -1, 1, 2] {
        b(
            [0.256, tooth as f32 * 0.038, 0.102],
            [0.03, 0.033, 0.045],
            0xeab450,
        );
    }
    match n {
        0 => {
            // Blue bun and cat-eye glasses.
            b([-0.04, 0., 0.56], [0.52, 0.54, 0.16], 0x2058a5);
            b([-0.22, 0., 0.32], [0.14, 0.54, 0.5], 0x2058a5);
            b([-0.1, 0., 0.76], [0.3, 0.3, 0.3], 0x2058a5);
            b([0.27, 0., 0.33], [0.02, 0.1, 0.03], RED);
            for s in [-1., 1.] {
                b([0.265, s * 0.13, 0.4], [0.03, 0.22, 0.05], RED);
                b([0.265, s * 0.13, 0.25], [0.03, 0.2, 0.03], RED);
            }
        }
        1 => {
            // The chair: bald on top, a green visor and a grey moustache.
            b([-0.12, 0., 0.24], [0.3, 0.56, 0.26], 0xcfcbd2);
            b([0.02, 0., 0.47], [0.52, 0.54, 0.09], 0x18181c);
            b([0.32, 0., 0.47], [0.2, 0.54, 0.04], 0x35c46a);
            b([0.28, 0., 0.14], [0.08, 0.34, 0.08], 0xcfcbd2);
        }
        _ => {
            // Pink beehive, higher than policy allows.
            b([-0.03, 0., 0.58], [0.54, 0.56, 0.2], 0xa73562);
            b([-0.05, 0., 0.78], [0.44, 0.46, 0.24], 0xa73562);
            b([-0.06, 0., 0.96], [0.3, 0.32, 0.16], 0xa73562);
            b([-0.22, 0., 0.32], [0.14, 0.56, 0.4], 0xa73562);
            b([0.05, 0., 0.7], [0.5, 0.06, 0.06], 0xfff0a0);
        }
    }
}
/// A variance form that learned to walk, with a pen for a spear.
fn form(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t + p.id as f32;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let go = if p.moving && p.dead == 0 { 1. } else { 0. };
    let mut root = Pose::stand(p.p, p.height, p.dir);
    if p.dead > 0 {
        let u = (fallen(p) / 0.4).min(1.);
        root = root.of(Pose::at(0., 0., 0.1).pitch(-1.5 * u * u));
    }
    let hop = 0.09 * (t * 11.).sin().abs() * go;
    // The page bends in five strips, so it flaps as it runs.
    let page = root.of(Pose::at(0., 0., 0.62 + hop).roll(0.09 * (t * 11.).sin() * go));
    for n in 0..5 {
        let u = n as f32 / 4.;
        let curl = 0.12 * (t * 6. - u * 3.).sin() * u - 0.16 * u * u;
        let z = 0.16 + n as f32 * 0.32;
        slab(m, &page, [curl, 0., z], [0.07, 1.24, 0.34], paint(PAPER));
        // Small print, front and back.
        for s in [-1., 1.] {
            if n == 0 {
                slab(
                    m,
                    &page,
                    [curl + s * 0.05, -0.12, z],
                    [0.02, 0.8, 0.06],
                    paint(0x8a8fa0),
                );
            }
        }
        if n == 4 {
            slab(
                m,
                &page,
                [curl, 0., z],
                [0.1, 1.24, 0.2],
                paint([0x892535, 0x5f314f, 0x775620][p.id as usize % 3]),
            );
        }
    }
    let bend = |z: f32| {
        let u: f32 = (z - 0.16) / 1.28;
        0.12 * (t * 6. - u * 3.).sin() * u - 0.16 * u * u
    };
    for s in [-1., 1.] {
        let x = bend(1.05);
        slab(
            m,
            &page,
            [x + 0.06, s * 0.25, 1.05],
            [0.05, 0.27, 0.27],
            paint(BLACK),
        );
        slab(
            m,
            &page,
            [x + 0.09, s * 0.22, 1.03],
            [0.03, 0.12, 0.13],
            0xffffff,
        );
        let brow = page.of(Pose::at(x + 0.09, s * 0.25, 1.24).roll(s * 0.4));
        slab(m, &brow, [0.; 3], [0.06, 0.38, 0.08], paint(BLACK));
        // A red cross on the back.
        let cross = page.of(Pose::at(bend(0.9) - 0.07, 0., 0.85).roll(s * 0.785));
        slab(m, &cross, [0.; 3], [0.05, 1., 0.16], paint(RED));
        let swing = s * 0.32 * (t * 11.).sin() * go;
        slab(
            m,
            &root,
            [swing * 0.5, s * 0.3, 0.42],
            [0.12, 0.12, 0.5],
            paint(BLACK),
        );
        slab(
            m,
            &root,
            [swing + 0.08, s * 0.3, 0.1],
            [0.4, 0.22, 0.16],
            paint(RED),
        );
    }
    slab(
        m,
        &page,
        [bend(0.62) + 0.06, 0., 0.62],
        [0.05, 0.62, 0.24],
        paint(0x5a0d12),
    );
    for y in [-0.2, 0., 0.2] {
        slab(
            m,
            &page,
            [bend(0.62) + 0.09, y, 0.69],
            [0.03, 0.12, 0.1],
            0xffffff,
        );
    }
    for i in 0..3 {
        let z = 0.249 + i as f32 * 0.426;
        let fastener = page.of(Pose::at(bend(z), 0.557, z).pitch(1.57));
        cast(
            m,
            &fastener,
            Model::BILLET,
            [0.; 3],
            [0.121, 0.121, 0.171],
            paint(0xb87b39),
        );
        slab(m, &fastener, [0.; 3], [0.046, 0.046, 0.19], paint(0x302227));
    }
    let jab = 0.25 * (t * 8.).sin();
    let pen = page.of(Pose::at(0.35 + jab, -0.8, 0.7).pitch(0.15));
    slab(
        m,
        &page,
        [0.15, -0.68, 0.7],
        [0.5, 0.12, 0.12],
        paint(BLACK),
    );
    slab(m, &pen, [0., 0., 0.], [1., 0.13, 0.13], paint(0x562339));
    for x in [0.255, 0.346, 0.437] {
        cast(
            m,
            &pen.of(Pose::at(x, 0., 0.).pitch(1.57)),
            Model::BILLET,
            [0.; 3],
            [0.164, 0.164, 0.047],
            paint(0xb88440),
        );
    }
    slab(m, &pen, [0.6, 0., 0.], [0.22, 0.06, 0.06], paint(0xffce36));
}
/// A theatre ghost in evening dress. She carries the ghost light, the lone bulb
/// that theatres leave burning on an empty stage.
fn ghost(m: &mut Mesh, puffs: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let gone = if p.dead > 0 {
        (fallen(p) / 1.4).min(1.)
    } else {
        0.
    };
    if gone >= 1. {
        return;
    }
    let bright = act.hurt > 0.3;
    let k = |k: u32| if bright { 0xffffff } else { k };
    // She rises and thins out instead of falling.
    let up = p.height + 0.12 * (t * 2.2).sin() + gone * 3.;
    let thin = 1. - gone;
    let side = V(-p.dir.1, p.dir.0);
    let mist = [0x452341, 0x6e3656, 0x925377, 0xc08493];
    let ring = |u: f32, r: f32| {
        // The train of the dress drags behind.
        let back = p.dir * (-0.75 * (1. - u) * (1. - u));
        let drift = side * (0.12 * (t * 2. + u * 4.).sin() * (1. - u));
        (p.p + back + drift, r * thin)
    };
    const N: usize = 14;
    // Height and width of the dress from the ragged hem to the shoulders.
    let cut = [
        (0., 0.95),
        (0.35, 0.8),
        (0.8, 0.58),
        (1.2, 0.3),
        (1.6, 0.4),
        (1.78, 0.2),
    ];
    let point = |j: usize, i: usize| {
        let (h, r) = cut[j];
        let (q, r) = ring(h / 1.8, r);
        let i = i % N;
        let torn = if j == 0 {
            0.28 * (i % 2) as f32 + 0.08 * (t * 5. + i as f32).sin()
        } else {
            0.
        };
        let fold = 1. + 0.1 * f32::from(i % 2 == 0) * (1. - h / 1.8);
        pt(
            q + V(r * fold, 0.).rot(i as f32 * TAU / N as f32),
            up + h + torn,
        )
    };
    m.glow(|m| {
        for j in 0..cut.len() - 1 {
            for i in 0..N {
                let shade = if i % 2 == 0 { 0.62 } else { 0.46 };
                let q = [
                    point(j, i),
                    point(j, i + 1),
                    point(j + 1, i + 1),
                    point(j + 1, i),
                ];
                m.quad(q, k(mist[j.min(3)]), shade);
            }
        }
    });
    let root = Pose::stand(p.p, up, p.dir);
    let head = root.of(Pose::at(0.03, 0., 1.76)
        .pitch(-0.3 + 0.08 * (t * 1.3).sin())
        .grow(thin));
    oval(m, &head, [0., 0., 0.2], [0.32, 0.32, 0.4], k(0xc5af94));
    for s in [-1., 1.] {
        slab(
            m,
            &head,
            [0.165, s * 0.08, 0.22],
            [0.02, 0.09, 0.12],
            0x16242f,
        );
    }
    for side in [-1., 1.] {
        for i in 0..4 {
            let lock = head.of(Pose::at(0.043 - i as f32 * 0.06, side * 0.153, 0.105).pitch(0.174));
            tailor(
                m,
                &lock,
                [0.; 3],
                [0.096, 0.112, 0.428 + i as f32 * 0.034],
                k(if i % 2 == 0 { 0x502535 } else { 0x302132 }),
            );
        }
        let eye = head.of(Pose::at(0.176, side * 0.078, 0.238).roll(side * 0.24));
        oval(m, &eye, [0.; 3], [0.034, 0.152, 0.039], k(0x542333));
        oval(
            m,
            &eye,
            [0.012, 0., -0.035],
            [0.023, 0.041, 0.026],
            k(0xff9c31),
        );
    }
    oval(
        m,
        &head,
        [0.141, 0., 0.109],
        [0.067, 0.094, 0.038],
        k(0x67172a),
    );
    // A wide hat with a plume.
    oval(m, &head, [-0.14, 0., 0.42], [0.74, 0.98, 0.06], k(0x482434));
    oval(m, &head, [-0.14, 0., 0.54], [0.4, 0.46, 0.2], k(0x482434));
    oval(m, &head, [-0.14, 0., 0.48], [0.43, 0.49, 0.06], k(0xc2a193));
    for n in 0..5 {
        let u = n as f32 / 4.;
        let at = [-0.1 - 0.5 * u, 0.2, 0.62 + 0.42 * (u * 2.6).sin()];
        oval(m, &head, at, [0.24, 0.16, 0.2], k(0xd8eef4));
    }
    // Long gloves: one holds the light high, the other points at the next in line.
    for (s, hand) in [(1., [0.45, 0.85, 2.0]), (-1., [0.85, -0.4, 1.45])] {
        let from = [0., s * 0.36, 1.55];
        for n in 0..9 {
            let u = n as f32 / 8.;
            let at = std::array::from_fn(|i| from[i] + (hand[i] - from[i]) * u);
            slab(
                m,
                &root.grow(1.),
                at,
                [0.15 * thin, 0.15 * thin, 0.2 * thin],
                k(0xc2a193),
            );
        }
    }
    let lamp = root.point([0.45, 0.85, 2.4]);
    slab(m, &root, [0.45, 0.85, 1.7], [0.06, 0.06, 1.2 * thin], BLACK);
    let q = V(lamp[0], lamp[2]);
    let flicker = 0.85 + 0.15 * (t * 23.).sin() * (t * 7.).sin();
    m.glow(|m| m.oriented(lamp, [0.24 * thin; 3], 0xfff2b0, p.dir));
    particle(puffs, q, lamp[1], 0.45, 0.6 * flicker * thin, SPARK);
    for n in 0..6 {
        let u = (t * 0.5 + n as f32 / 6.).fract();
        let at = p.p - p.dir * (0.4 + 0.9 * u) + V(0.4, 0.).rot(n as f32 * 2.4);
        puff(
            puffs,
            at,
            up + 0.1 + 0.4 * u,
            0.4 + 0.4 * u,
            0.4 * (1. - u) * thin,
        );
    }
}
/// Take a number. The number is never yours.
fn kiosk(m: &mut Mesh, p: &Player, act: &Act) {
    let t = act.t;
    let paint = |k: u32| if act.hurt > 0.3 { 0xffffff } else { k };
    let f = V(-0.6, 0.8);
    let low = p.hp * 2 < p.full();
    let shake = if low { 0.05 * (t * 31.).sin() } else { 0. };
    let root = Pose::stand(p.p, 0., f).roll(shake);
    m.drum(p.p, 0.03, 0.1, 1.35, 0x3c4256, 24);
    slab(m, &root, [0., 0., 1.05], [1., 1.7, 1.95], paint(0x2c7fa8));
    slab(
        m,
        &root,
        [0.02, 0., 0.28],
        [1.06, 1.76, 0.3],
        paint(0xf4e3bd),
    );
    // The screen, the slot and a ticket that nobody wants.
    slab(m, &root, [0.52, 0., 1.5], [0.06, 1.44, 0.82], paint(BLACK));
    let along = V(f.1, -f.0);
    let text = if (t * 0.8).fract() < 0.6 { "NO" } else { "999" };
    let q = root.point([0.58, 0., 1.5]);
    lettering(m, q, along, text, 0.066, INK);
    slab(m, &root, [0.53, 0., 0.8], [0.05, 0.7, 0.1], paint(BLACK));
    let roll = 0.3 + 0.3 * (t * 0.9).fract();
    slab(
        m,
        &root,
        [0.6, 0., 0.8 - roll / 2.],
        [0.03, 0.46, roll],
        paint(PAPER),
    );
    // A roof and a sign that can be read from across the street.
    slab(m, &root, [-0.2, 0., 2.12], [0.9, 2.1, 0.16], paint(RED));
    slab(m, &root, [-0.2, 0., 2.24], [0.7, 1.8, 0.1], paint(PAPER));
    slab(m, &root, [-0.2, 0., 2.8], [0.16, 2.9, 0.86], paint(PAPER));
    slab(m, &root, [-0.2, 0., 2.8], [0.2, 2.7, 0.7], paint(RED));
    lettering(
        m,
        root.point([-0.07, 0., 2.8]),
        along,
        "PERMITS",
        0.056,
        0xffffff,
    );
    let pulse = 0.08 * (t * 4.).sin();
    m.glow(|m| m.ring(p.p, 0.09, 1.65 + pulse, 0.09, INK, 40));
    if low {
        for n in 0..3 {
            let u = (t * 1.3 + n as f32 / 3.).fract();
            let page = Pose::stand(p.p + V(u, 0.).rot(n as f32 * 2.), 3.2 + u * 1.5, f);
            slab(m, &page.pitch(t * 6.), [0.; 3], [0.36, 0.28, 0.02], PAPER);
        }
    }
}
fn blow(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    match b.style {
        STAMP => verdict(m, puffs, b, u),
        RIBBON => ribbon(m, b, u, t),
        RUSH => hooves(m, b, u),
        SPOTLIGHT => spotlight(m, puffs, b, u, t),
        _ => {}
    }
}
/// A stamp as big as its circle hangs overhead, drops, and leaves the verdict.
fn verdict(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32) {
    // Turned so that everyone can read it.
    let f = V(-0.6, 0.8);
    let y = b.end_h + 0.07;
    // Smaller than its circle, and only at the end, so it hides nobody.
    let size = b.size * 0.55;
    if u > 0.5 && u < 1.15 {
        // Down fast at the last moment, then up and away.
        let h = if u < 1. {
            8. * (1. - ((u - 0.6) / 0.4).max(0.).powi(2))
        } else {
            (u - 1.) * 70.
        };
        stamper(m, &Pose::stand(b.end, b.end_h + 0.1 + h, f), size, &|k| k);
    }
    if u < 1. {
        m.drum(
            b.end,
            y - 0.02,
            0.01,
            b.size * (0.3 + 0.55 * u),
            0x20101c,
            36,
        );
        return;
    }
    let fade = ((2. - u) / 0.15).min(1.);
    let across = V(f.1, -f.0);
    // Flat letters in a double frame.
    m.glow(|m| {
        for (k, w) in [(0.86, 0.16), (0.74, 0.06)] {
            let (a, c) = (across * (b.size * k), f * (b.size * k * 0.46));
            let q = [b.end - a - c, b.end + a - c, b.end + a + c, b.end - a + c];
            for i in 0..4 {
                m.line(q[i], q[(i + 1) % 4], y, w * fade, INK);
            }
        }
    });
    let start = m.0.len();
    lettering(m, [0., 0., 0.], V(1., 0.), "DENIED", b.size * 0.036, INK);
    // Lay the upright letters on the ground.
    for v in m.0[start..].chunks_exact_mut(6) {
        let q = b.end + across * v[0] - f * (v[1] * fade);
        (v[0], v[1], v[2]) = (q.0, y + 0.01, q.1);
    }
    if u < 1.3 {
        for n in 0..10 {
            let d = V(1., 0.).rot(n as f32 * TAU / 10.);
            let w = (u - 1.) / 0.3;
            puff(
                puffs,
                b.end + d * (b.size * (0.8 + 0.5 * w)),
                b.end_h + 0.3,
                0.9,
                0.5 * (1. - w),
            );
        }
    }
}
/// Red tape shoots out from the middle, then hangs at knee height.
fn ribbon(m: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let lane = b.end - b.p;
    let mid = b.p + lane * 0.5;
    let way = lane.unit();
    if u < 1. {
        // The roll that is about to go.
        for s in [-1., 1.] {
            let q = mid + way * (s * lane.len() * 0.5 * u);
            let pose = Pose::stand(q, 0.7, way).pitch(u * 30. * s);
            slab(m, &pose, [0.; 3], [0.6, 0.3, 0.6], RED);
            slab(m, &pose, [0.; 3], [0.24, 0.34, 0.24], PAPER);
        }
        return;
    }
    let snap = ((2. - u) / 0.06).min(1.);
    let parts = (lane.len() / 1.1).ceil().max(1.) as usize;
    let side = V(-way.1, way.0);
    for (off, high) in [(-0.35, 0.62), (0.35, 0.42)] {
        let at = |i: usize| {
            let x = i as f32 / parts as f32;
            let wave = 0.1 * (t * 3. + i as f32 * 0.9 + off).sin();
            let twist = side * (off + 0.22 * (i as f32 * 0.8 + off * 4.).sin());
            (b.p + lane * x + twist, (high + wave) * snap)
        };
        for i in 0..parts {
            let ((p, h), (q, g)) = (at(i), at(i + 1));
            let quad =
                |low: f32, up: f32| [pt(p, h + low), pt(q, g + low), pt(q, g + up), pt(p, h + up)];
            m.glow(|m| m.quad(quad(-0.15, 0.15), 0xe01824, 0.8));
            // A flat edge, so it shows from straight above.
            let lip = side * 0.22;
            m.quad(
                [
                    pt(p - lip, h),
                    pt(q - lip, g),
                    pt(q + lip, g),
                    pt(p + lip, h),
                ],
                0xff4a4a,
                1.,
            );
            if i % 2 == 0 {
                let (a, c) = (p + (q - p) * 0.25, p + (q - p) * 0.75);
                m.glow(|m| m.line(a, c, h.max(g) + 0.03, 0.1, PAPER));
            }
        }
    }
    // Posts at both ends.
    for q in [b.p, b.end] {
        m.drum(q, 0., 1.05 * snap, 0.12, 0xffce36, 10);
        m.drum(q, 0., 0.12, 0.4, BLACK, 12);
    }
}
/// Arrows run down the lane before the desk does.
fn hooves(m: &mut Mesh, b: &Shot, u: f32) {
    if u >= 1. {
        return;
    }
    let lane = b.end - b.p;
    let (way, side) = (lane.unit(), V(-lane.unit().1, lane.unit().0));
    let n = (lane.len() / 2.4) as usize;
    m.glow(|m| {
        for i in 0..n {
            let q = b.p + way * ((i as f32 + (u * 4.).fract()) * 2.4);
            for s in [-1., 1.] {
                m.line(q + side * (s * 1.3) - way, q, 0.09, 0.26, INK);
            }
        }
    });
}
/// The follow spot finds someone. Being on stage is slow, frightening work.
fn spotlight(m: &mut Mesh, puffs: &mut Mesh, b: &Shot, u: f32, t: f32) {
    let y = b.end_h + 0.05;
    let on = if u < 1. { u } else { 2. - u };
    let k = if u < 1. { 0x9cc7dc } else { 0xeaf8ff };
    m.glow(|m| {
        m.ring(b.end, y + 0.03, b.size * 0.9, 0.12 + 0.2 * on, k, 40);
        for n in 0..8 {
            let d = V(1., 0.).rot(n as f32 * TAU / 8. + t * 0.6);
            m.line(
                b.end + d * (b.size * 0.3),
                b.end + d * (b.size * 0.8),
                y + 0.02,
                0.1,
                k,
            );
        }
    });
    // Dust in the beam.
    for n in 0..16 {
        let w = (n as f32 * 0.618 + t * 0.25).fract();
        let d = V(b.size * 0.8 * (1. - w * 0.7), 0.).rot(n as f32 * 2.4 + t * 0.4);
        particle(
            puffs,
            b.end + d,
            b.end_h + w * 8.,
            0.16,
            (0.3 + 0.9 * on) * (1. - w),
            SPARK,
        );
    }
}
