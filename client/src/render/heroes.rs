// The champions a player can pick, and the two weapons that are built from boxes.
use super::clay::PARTS;
use super::comrade::slab;
use super::models::{Act, Model, Pose};
use super::*;

/// How every champion is built, piece by piece. See clay.rs.
pub(super) const CLAY: &str = concat!(
    include_str!("heads.clay"),
    include_str!("heroes.clay"),
    include_str!("comrades.clay")
);
/// The champions, then the comrades, then the plain soldier.
pub(super) const FIGURES: usize = SOLDIER + 1;
const SOLDIER: usize = HEROES.len() + comrade::TYPES;
/// Every part of every figure, once for the arena and once for close-ups.
pub(super) const CLAYS: usize = FIGURES * PARTS.len() * 2;
/// Mesh detail in the arena, where a figure is as tall as a thumb, and up close.
const DETAIL: [f32; 2] = [0.42, 1.7];
pub(super) fn clay(hero: usize, part: &str, close: bool) -> u16 {
    let part = PARTS.iter().position(|p| *p == part).unwrap();
    (1 + hero * PARTS.len() + part + if close { CLAYS / 2 } else { 0 }) as u16
}
/// Champion, part and detail behind a number from `clay`, counted from zero.
pub(super) fn unclay(n: usize) -> (usize, usize, f32) {
    let (close, n) = (n >= CLAYS / 2, n % (CLAYS / 2));
    (n / PARTS.len(), n % PARTS.len(), DETAIL[usize::from(close)])
}
/// Draw one part of a champion instead of the armor `part` that would be at `p`.
pub(super) fn wear(m: &mut Mesh, who: &Player, part: Model, p: &Pose, act: &Act, look: Look) {
    let n = match who.hero as usize {
        0 => SOLDIER,
        n => n.min(HEROES.len()) - 1,
    };
    // A helmet hides the eyes, and soldiers get no cape.
    let plain = n == SOLDIER;
    let close = act.star.is_some();
    let mut put = |name: &str, p: Pose| m.clay(clay(n, name, close), p, look);
    match part {
        Model::BODY => {
            put("BODY", *p);
            if plain {
                return;
            }
            // A cape hangs cleanly in the arena (cloth.rs drives it) and sways in the studio.
            let sway = if close || n == 0 {
                0.1 + 0.05 * (act.t * 3.1 + who.id as f32).sin()
            } else {
                0.08
            };
            let mut cape_look = look;
            if n != 0 {
                // The cloth knows where it should hang in the world. Take off where the
                // body already holds it, so that leaning does not count twice.
                let hang = p
                    .of(Pose::at(-0.17, 0., 0.62))
                    .pitch(sway)
                    .dir([0., 0., -0.94]);
                let long = hang.iter().map(|v| v * v).sum::<f32>().sqrt();
                let loose = act.cape[1][3];
                cape_look.bend = [(act.cape[0], 0.5), (act.cape[1], 1.)].map(|(o, u)| {
                    [
                        o[0] - hang[0] * u * loose,
                        o[1] - (hang[1] + long) * u * loose,
                        o[2] - hang[2] * u * loose,
                        0.,
                    ]
                });
                // Negative w marks cape offsets so non-cape pieces in the slot never joint-bend.
                cape_look.bend[0][3] = -1.;
            }
            m.clay(
                clay(n, "CAPE", close),
                p.of(Pose::at(-0.17, 0., 0.62)).pitch(sway),
                cape_look,
            );
        }
        Model::HEAD => {
            put("HEAD", *p);
            if plain {
                return;
            }
            let calm = Star::default();
            let star = act.star.as_ref().map_or(&calm, |s| &s.0);
            put("BROW", p.of(Pose::at(0., 0., 0.012 * star.brow)));
            let eye = eye(n);
            for s in [1., -1.] {
                let at = p.of(Pose::at(eye.0[0], eye.0[1] * s, eye.0[2]));
                put(
                    "EYE",
                    at.yaw(star.eyes.0 * 0.57)
                        .pitch(star.eyes.1 * 0.55)
                        .grow(eye.1),
                );
                if star.blink > 0. {
                    let shut = at.pitch(-1.5 * (1. - star.blink)).grow(eye.1 * 1.12);
                    put("LID", shut);
                }
            }
            // The sculpt has a fixed mouth. Give the fact stream a hinged lower jaw.
            if who.hero == FACT - MOVE && who.act > 0 && who.dead == 0 {
                let gape = 0.5 + 0.5 * (act.t * 8. * std::f32::consts::TAU).sin();
                let jaw = p.of(Pose::at(0.045, 0., 0.14)).pitch(0.82 * gape);
                slab(
                    m,
                    p,
                    [0.202, 0., 0.15 - 0.045 * gape],
                    [0.044, 0.126, 0.045 + 0.09 * gape],
                    0x4a1210,
                );
                slab(m, &jaw, [0.096, 0., -0.044], [0.163, 0.16, 0.086], 0xe2ad88);
                slab(m, &jaw, [0.158, 0., 0.002], [0.05, 0.126, 0.025], 0xfff9e4);
            }
        }
        Model::THIGH => put("THIGH", *p),
        Model::SHIN => put("SHIN", *p),
        Model::FOOT => put("FOOT", *p),
        Model::ARM => put("ARM", *p),
        Model::FORE => put("FORE", *p),
        _ => {}
    }
}
/// Where the eyes sit. They move on their own, so the sculpt leaves them out.
fn eye(n: usize) -> clay::Eye {
    #[cfg(feature = "atelier")]
    if let Some(e) = SKETCH.with_borrow(|e| e.get(n).copied()) {
        return e;
    }
    static EYES: std::sync::OnceLock<Vec<clay::Eye>> = std::sync::OnceLock::new();
    EYES.get_or_init(|| clay::Atelier::new(CLAY).eyes)[n]
}
#[cfg(feature = "atelier")]
thread_local! {
    pub(super) static SKETCH: std::cell::RefCell<Vec<clay::Eye>> = const { std::cell::RefCell::new(vec![]) };
}
/// The figure on the champion screen, and how it is seen.
#[derive(Clone, Copy, Debug)]
pub struct Star {
    pub hero: u8,
    /// Turned to the side, and tipped towards the camera.
    pub turn: f32,
    pub tilt: f32,
    /// 0 shows the whole figure, 1 the face.
    pub close: f32,
    /// Where the figure stands: -1 to 1 across the screen, and down it.
    pub at: V,
    /// The most of the screen the figure may fill, sideways and upwards.
    pub room: V,
    /// Yaw and pitch of the head, then of the eyes.
    pub gaze: (f32, f32),
    pub eyes: (f32, f32),
    pub blink: f32,
    pub brow: f32,
}
impl Default for Star {
    fn default() -> Self {
        Self {
            hero: 1,
            turn: 0.,
            tilt: 0.,
            close: 0.,
            at: V(0., 0.),
            room: V(1., 1.),
            gaze: (0., 0.),
            eyes: (0., 0.),
            blink: 0.,
            brow: 0.,
        }
    }
}
/// Directions in the world as the camera sees them.
const RIGHT: Pt = [0.8, 0., 0.6];
const UP: Pt = [0.453, 0.656, -0.604];
const EYE: Pt = [-0.3936, 0.755, 0.5248];
fn seen(right: f32, up: f32, near: f32) -> Pt {
    std::array::from_fn(|i| RIGHT[i] * right + UP[i] * up + EYE[i] * near)
}
/// Colors of each champion: two of their own, then the glow from behind on either side.
const SETS: [[u32; 4]; 6] = [
    [0x1f6f96, 0x12405c, 0x46d8ff, 0xff7a3c],
    [0x7d6a2a, 0x453a18, 0xffd45a, 0x9ad0ff],
    [0xa8401c, 0x5c1f10, 0xff8a3c, 0x4ac8ff],
    [0x2a46a8, 0x17265e, 0xff4a5a, 0x5a9aff],
    [0x8a2430, 0x4c121c, 0xffb45a, 0x6a8aff],
    [0xb07a14, 0x64400c, 0xffd83c, 0xff5a2a],
];
pub(super) fn ready(m: &mut Mesh, p: &Player, t: f32) {
    let color = SETS[(p.hero as usize - 1).min(5)][2];
    m.glow(|m| {
        for i in 0..4 {
            let u = (t * 1.6 + i as f32 * 0.25).fract();
            let q = p.p + V(0.76, 0.).rot(t * 3. + i as f32 * 2.4);
            let h = p.height + 0.5 + u * 1.85;
            let w = 0.12 * (u * std::f32::consts::PI).sin();
            let a = V(0.8, 0.6) * w;
            m.quad(
                [
                    pt(q - a, h),
                    pt(q, h + w * 2.),
                    pt(q + a, h),
                    pt(q, h - w * 2.),
                ],
                color,
                1.,
            );
        }
    });
}
/// Where the two torches burn, seen from the feet of the figure: on either side of
/// the head, however close the camera is and however narrow the screen.
fn torches(star: &Star, span: V) -> [(f32, f32); 2] {
    let (tall, middle) = framing(star);
    let aside = (span.1 * 0.4).min(span.0 * 0.36);
    [
        (-aside * 0.93, middle + tall * 0.2),
        (aside, middle + tall * 0.17),
    ]
}
const WALL: f32 = -1.5;
/// An old wall of rough stone, with iron for the torches.
fn hall(m: &mut Mesh, star: &Star, span: V) {
    let (stand, middle) = (feet(star, span), framing(star).1);
    let (wide, high) = (0.46, 0.235);
    let rows = (span.1 / high) as i32 + 4;
    let columns = (span.0 / wide) as i32 + 4;
    let wall = |x: f32, y: f32, z: f32| {
        let p = seen(x, y, WALL + z);
        [stand[0] + p[0], stand[1] + p[1], stand[2] + p[2]]
    };
    let off = -(stand[0] * RIGHT[0] + stand[1] * RIGHT[1] + stand[2] * RIGHT[2]);
    for j in 0..rows {
        let y = (j - rows / 2) as f32 * high + middle;
        for i in 0..columns {
            let odd = (i * 73 + j * 151).rem_euclid(97) as f32 / 97.;
            let bond = if j % 2 == 0 { 0. } else { 0.5 };
            let base = ((off / wide).round() + (i - columns / 2) as f32 + bond) * wide;
            let block = Pose {
                x: EYE,
                y: RIGHT.map(|v| -v),
                z: UP,
                o: wall(base, y, 0.11 * odd),
            }
            .yaw((odd - 0.5) * 0.13)
            .pitch((odd * 7.).fract() * 0.12 - 0.06);
            let k =
                [0x211f20, 0x272526, 0x19191d, 0x242125][(i * 7 + j * 3).rem_euclid(4) as usize];
            slab(m, &block, [0.; 3], [0.3, wide * 0.975, high * 0.955], k);
        }
    }
    for (x, y) in torches(star, span) {
        let iron = Pose {
            x: EYE,
            y: RIGHT.map(|v| -v),
            z: UP,
            o: wall(x, y, 0.42),
        };
        slab(m, &iron, [-0.1, 0., -0.24], [0.34, 0.05, 0.05], 0x26231f);
        slab(m, &iron, [0., 0., -0.2], [0.07, 0.07, 0.34], 0x3a2a1c);
        slab(m, &iron, [0., 0., -0.05], [0.17, 0.17, 0.07], 0x26231f);
    }
}
/// Fire, smoke and sparks in the hall.
pub(super) fn smoulder(puffs: &mut Mesh, star: &Star, view: &View, t: f32) {
    let stand = feet(star, view.span);
    for (n, (x, y)) in torches(star, view.span).into_iter().enumerate() {
        let n = n as f32;
        // Small and not too hot, or its halo swallows the wall.
        // Tall tongues that lean and leap, and scraps that tear off at the top.
        for i in 0..9 {
            let k = i as f32;
            let loose = i > 5;
            let u = (t * 1.5 + n * 0.37 + k / 3.).fract();
            let beat = (t * (5. + k * 0.9) + k * 2.4 + n * 1.7).sin();
            let side = (k % 3. - 1.) * 0.026;
            let (low, tall, wide) = if loose {
                (0.1 + 0.2 * u, 0.09 * (1. - u), 0.022 * (1. - u))
            } else {
                (-0.005, 0.24 + 0.05 * beat - side.abs() * 2.6, 0.05)
            };
            let sway = 0.02 * beat;
            let place = |x: f32, y: f32| {
                let p = seen(x, y, WALL + 0.45);
                [stand[0] + p[0], stand[1] + p[1], stand[2] + p[2]]
            };
            super::effects::streak(
                puffs,
                place(x + side, y + low),
                place(x + side * 0.4 + sway, y + low + tall),
                wide,
                if loose { 0.5 * (1. - u) } else { 0.56 },
                FIERY,
            );
        }
    }
    let mut put = |x: f32, y: f32, z: f32, r: f32, strength: f32, kind: f32| {
        let p = seen(x, y, z);
        let at = V(stand[0] + p[0], stand[2] + p[2]);
        particle(puffs, at, stand[1] + p[1], r, strength, kind);
    };
    for i in 0..34 {
        let n = i as f32;
        let u = (t * (0.07 + 0.05 * (n * 0.73).fract()) + n * 0.618).fract();
        let x = ((n * 0.377).fract() - 0.5) * 4.4 + 0.16 * (t * 0.9 + n).sin();
        let show = (u * 6.).min((1. - u) * 3.).min(1.) * (0.6 + 0.4 * (t * 8. + n * 3.).sin());
        put(
            x,
            u * 2.9 - 0.2,
            -0.9 + (n * 0.531).fract() * 1.8,
            0.012,
            0.55 * show,
            SPARK,
        );
    }
}
/// Height and width of what the camera sees, and the middle of it over the feet.
fn framing(star: &Star) -> (f32, f32) {
    let mix = |a: f32, b: f32| a + (b - a) * star.close;
    (mix(2.3, 0.74), mix(1.02, 1.68))
}
fn feet(star: &Star, span: V) -> Pt {
    seen(
        star.at.0 * span.0 * 0.5,
        -star.at.1 * span.1 * 0.5 - framing(star).1,
        0.,
    )
}
/// Puts the figure on its stage and returns the camera and the light.
pub(super) fn pose(m: &mut Mesh, star: &Star, wh: V, t: f32) -> (View<'static>, Env) {
    static STILL: std::sync::OnceLock<Mesh> = std::sync::OnceLock::new();
    static NONE: std::sync::OnceLock<Env> = std::sync::OnceLock::new();
    // Height of what fills the room, and of its middle over the feet.
    let mix = |a: f32, b: f32| a + (b - a) * star.close;
    let (tall, _) = framing(star);
    let span = (tall / star.room.1).max(mix(1.9, 0.72) / star.room.0 * wh.1 / wh.0);
    let span = V(span * wh.0 / wh.1, span);
    let stand = feet(star, span);
    let front = Pose {
        x: EYE,
        y: RIGHT.map(|v| -v),
        z: UP,
        o: stand,
    };
    let root = front.pitch(star.tilt).yaw(star.turn);
    let who = Player {
        id: 1,
        hero: star.hero,
        hp: 100,
        slot: if star.hero == LION { CHAINSAW } else { 2 },
        ..Default::default()
    };
    // Numbers after the champions show the comrades to whoever sculpts them.
    #[cfg(feature = "atelier")]
    let who = match (star.hero as usize).checked_sub(HEROES.len() + 1) {
        Some(comrade::TYPES) => Player {
            hero: 0,
            slot: 2,
            ..who
        },
        Some(n) => Player {
            id: n as u32,
            role: Role::Comrade,
            slot: 2,
            ..who
        },
        None => who,
    };
    let act = Act {
        t,
        star: Some((*star, root)),
        ..Default::default()
    };
    models::operator(m, &who, &gait::Gait::default(), act);
    hall(m, star, span);
    let env = Env {
        sun: light::toward_of(seen(-0.62, 0.62, 0.62)),
        sun_color: [2.5, 2.35, 2.3],
        sky: [0.13, 0.17, 0.26],
        ground: [0.15, 0.10, 0.08],
        backdrop: [0.02, 0.02, 0.03],
        exposure: 0.95,
        wet: 0.,
        lamps: 0.,
        haze: 0.,
        tints: [[0.92, 0.98, 1.08], [1.05, 1.0, 0.93]],
    };
    let view = View {
        cam: V(0., 0.),
        span,
        time: t,
        tick: 0.,
        zone: V(0., 0.),
        cutaway: false,
        env: NONE.get_or_init(|| Env::of(Level::Mall)),
        lights: &[],
        focus: 0.,
        deep: 0.,
        rings: &[],
        mirror: false,
        pan: None,
        moves: STILL.get_or_init(Mesh::default),
        studio: true,
    };
    (view, env)
}
/// The torches, the champion's own color from behind, and a soft one that fills the face.
pub(super) fn lamps(star: &Star, view: &View, t: f32) -> [Light; 5] {
    let [.., warm, cool] = SETS[(star.hero as usize - 1).min(5)];
    let stand = feet(star, view.span);
    let lamp = |at: Pt, reach: f32, color: u32, power: f32| Light {
        at,
        ..light::light(V(0., 0.), 0., reach, color, power)
    };
    let torch = |n: usize| {
        let (x, y) = torches(star, view.span)[n];
        let p = seen(x, y + 0.2, WALL + 0.75);
        let flicker = 0.86 + 0.09 * (t * 11. + n as f32 * 2.).sin() + 0.05 * (t * 27.).sin();
        lamp(
            std::array::from_fn(|i| stand[i] + p[i]),
            5.,
            0xff8a35,
            8. * flicker,
        )
    };
    [
        torch(0),
        torch(1),
        lamp(seen(1.9, 1.1, -1.2), 7., warm, 15.),
        lamp(seen(-2., 0.6, -1.2), 7., cool, 13.),
        lamp(seen(1.3, 0.1, 2.4), 7., 0xf0e3da, 4.),
    ]
}
/// A chainsaw nobody should be able to lift. `gun` points along the blade.
pub(super) fn chainsaw(
    m: &mut Mesh,
    gun: &Pose,
    t: f32,
    running: bool,
    lion: bool,
    look: Look,
    close: bool,
) {
    let shiver = if running { (t * 90.).sin() * 0.012 } else { 0. };
    let gun = &gun.of(Pose::at(0., 0., shiver));
    let owner = if lion { LION as usize - 1 } else { 0 };
    m.clay(clay(owner, "SAW", close), *gun, look);
    // Teeth run out along the top and back along the bottom.
    let (from, step) = (0.46, 1.29 / 8.);
    let run = if running { (t * 9.).fract() * step } else { 0. };
    for i in 0..8 {
        let x = i as f32 * step;
        for (s, x) in [(1., x + run), (-1., x + step - run)] {
            // The blade narrows towards its tip.
            let tall = 0.148 - 0.0152 * x;
            let mut tooth = gun.of(Pose::at(from + x, 0., s * tall));
            if s < 0. {
                (tooth.x, tooth.z) = (tooth.x.map(|v| -v), tooth.z.map(|v| -v));
            }
            m.clay(clay(0, "TOOTH", close), tooth, look);
        }
    }
}
/// The gun of a flamethrower. Its tanks go on the back.
pub(super) fn flamer(m: &mut Mesh, gun: &Pose, t: f32, look: Look, close: bool) {
    m.clay(clay(0, "FLAMER", close), *gun, look);
    let flick = 0.06 + 0.03 * (t * 23.).sin().abs();
    m.glow(|m| slab(m, gun, [1.06, 0., -0.06], [flick, 0.05, 0.05], 0xffa030));
}
pub(super) fn tanks(m: &mut Mesh, body: &Pose, look: Look, close: bool) {
    m.clay(clay(0, "TANKS", close), *body, look);
}
#[test]
fn every_champion_is_complete_and_unlike_the_others() {
    let atelier = clay::Atelier::new(CLAY);
    let mut heads = vec![];
    for hero in 0..FIGURES {
        let mut total = 0;
        let mut drawn = 0;
        for part in 0..PARTS.len() {
            let mesh = atelier.part(hero, part, DETAIL[0]);
            // Weapons are counted with the weapons.
            if part < 11 {
                let triangles = mesh.len() / 60;
                total += triangles;
                // In play both limbs and both eyes draw. Only the studio blinks.
                drawn += triangles
                    * match PARTS[part] {
                        "ARM" | "FORE" | "THIGH" | "SHIN" | "FOOT" | "EYE" => 2,
                        "LID" => 0,
                        _ => 1,
                    };
            }
            // Everybody has a body. Not everybody has a cape or a chainsaw.
            assert!(
                !mesh.is_empty() || part == 7 || part > 10 || hero >= HEROES.len() && part > 6,
                "{hero} {}",
                PARTS[part]
            );
            for v in mesh.chunks_exact(20) {
                let at = |i: usize| f32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap());
                assert!((0..3).all(|i| at(i).abs() < 2.9));
            }
            if part == 0 {
                assert!(!heads.contains(&mesh));
                heads.push(mesh);
            }
        }
        // Keep the cost of fifty champions within 25% of the original cast.
        let baseline = [13_760, 15_832, 12_516, 10_360, 13_208, 16_396];
        if let Some(&before) = baseline.get(hero) {
            println!(
                "Champion {} draws {drawn} triangles ({total} unique)",
                hero + 1
            );
            assert!(drawn * 4 <= before * 5, "{hero} draws {drawn} triangles");
        }
        assert!(
            total < if hero < HEROES.len() { 14_500 } else { 9_000 },
            "{hero} has {total} triangles"
        );
    }
}
#[test]
fn every_part_has_its_own_number() {
    for n in 0..CLAYS {
        let (hero, part, detail) = unclay(n);
        assert_eq!(clay(hero, PARTS[part], detail > 1.) as usize, n + 1);
    }
}
#[test]
#[ignore = "prints how long every part takes"]
fn how_long_sculpting_takes() {
    let atelier = clay::Atelier::new(CLAY);
    for hero in 0..FIGURES {
        for detail in DETAIL {
            let mut line = String::new();
            let start = std::time::Instant::now();
            let mut all = 0;
            for (part, name) in PARTS.iter().enumerate() {
                let t = std::time::Instant::now();
                let n = atelier.part(hero, part, detail).len() / 60;
                all += n;
                line += &format!("{name} {}ms {n} · ", t.elapsed().as_millis());
            }
            println!(
                "{hero} x{detail}: {}ms {all} triangles: {line}",
                start.elapsed().as_millis()
            );
        }
    }
}

#[test]
#[ignore = "prints times, run with --release"]
fn how_long_close_ups_take() {
    let atelier = clay::Atelier::new(CLAY);
    for hero in 0..HEROES.len() {
        let mut line = String::new();
        for (part, name) in PARTS.iter().enumerate().take(11) {
            let start = std::time::Instant::now();
            let n = atelier.part(hero, part, DETAIL[1]).len() / 60;
            let ms = start.elapsed().as_millis();
            line += &format!(" {name} {ms} ms {n}");
        }
        println!("Champion {}{line}", hero + 1);
    }
}
