use super::*;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
/// Unit vector from x, height and z.
pub(super) fn toward(x: f32, y: f32, z: f32) -> Pt {
    let l = (x * x + y * y + z * z).sqrt();
    [x / l, y / l, z / l]
}
pub(super) fn toward_of(p: Pt) -> Pt {
    toward(p[0], p[1], p[2])
}
/// Time of day and weather for one arena. Colors are linear light.
pub(super) struct Env {
    /// Unit vector towards the sun: x, height, z.
    pub sun: Pt,
    pub sun_color: Pt,
    pub sky: Pt,
    pub ground: Pt,
    pub backdrop: Pt,
    pub exposure: f32,
    /// How much rain is left standing on the streets.
    pub wet: f32,
    /// Strength of street lamps and signs.
    pub lamps: f32,
    pub tints: [Pt; 2],
    /// How thick the mist on the ground is.
    pub haze: f32,
}
impl Env {
    pub fn of(level: Level) -> Self {
        Self::day(level).grim()
    }
    /// The same hour in a darker world: a pale sun, cold shadows and lamps that matter.
    fn grim(self) -> Self {
        let luma = |c: Pt| c[0] * 0.3 + c[1] * 0.58 + c[2] * 0.12;
        // By day the light has further to fall than at night.
        let day = smooth((luma(self.sun_color) - 1.8) / 3.2);
        let fade = |c: Pt, keep: f32, k: f32| c.map(|x| (luma(c) + (x - luma(c)) * keep) * k);
        // At night the lamps do the work, not a glow from everywhere.
        let sun = fade(self.sun_color, 0.8, 0.26 + 0.38 * day);
        let sky = fade(self.sky, 0.72, 0.44 + 0.04 * day);
        Self {
            sun_color: sun,
            sky: [sky[0] * 0.92, sky[1], sky[2] * 1.08],
            ground: fade(self.ground, 0.7, 0.5),
            lamps: (self.lamps * (3.1 - 1.65 * day)).max(0.9),
            // Cold shadows and warm lights everywhere, each arena in its own way.
            tints: {
                let [low, high] = self.tints;
                let mix = |a: Pt, b: Pt| [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
                [
                    mix([0.94, 0.985, 1.04], low),
                    mix([1.015, 1.0, 0.965], high),
                ]
            },
            haze: 1.,
            ..self
        }
    }
    fn day(level: Level) -> Self {
        if let Some(a) = arena(level) {
            return (a.env)();
        }
        match level {
            // Late afternoon after a shower.
            Level::Mall => Self {
                sun: toward(-0.95, 0.92, -0.12),
                sun_color: [6.6, 4.7, 2.9],
                sky: [0.55, 0.70, 1.0],
                ground: [0.30, 0.24, 0.20],
                backdrop: [0.02, 0.025, 0.035],
                exposure: 0.60,
                wet: 0.85,
                lamps: 0.8,
                haze: 0.,
                tints: [[0.95, 1.0, 1.08], [1.04, 1.0, 0.95]],
            },
            // Blue hour outside the station, lamps lit.
            Level::Denver => Self {
                sun: toward(-0.8, 0.85, 0.35),
                sun_color: [2.5, 2.2, 2.6],
                sky: [0.42, 0.56, 1.0],
                ground: [0.20, 0.20, 0.26],
                backdrop: [0.01, 0.015, 0.03],
                exposure: 0.92,
                wet: 1.,
                lamps: 2.3,
                haze: 0.,
                tints: [[0.94, 0.99, 1.12], [1.05, 1.0, 0.94]],
            },
            // First pitch, a clear evening.
            Level::Coors => Self {
                sun: toward(-0.9, 1.05, 0.1),
                sun_color: [6.4, 5.0, 3.5],
                sky: [0.55, 0.72, 1.05],
                ground: [0.34, 0.25, 0.19],
                backdrop: [0.03, 0.03, 0.035],
                exposure: 0.55,
                wet: 0.,
                lamps: 0.6,
                haze: 0.,
                tints: [[0.97, 1.0, 1.06], [1.04, 1.0, 0.95]],
            },
            // Sunset on the sandstone.
            Level::RedRocks => Self {
                sun: toward(-1.1, 0.72, -0.15),
                sun_color: [8.0, 4.4, 2.1],
                sky: [0.50, 0.52, 0.95],
                ground: [0.36, 0.20, 0.14],
                backdrop: [0.03, 0.015, 0.02],
                exposure: 0.62,
                wet: 0.,
                lamps: 1.4,
                haze: 0.,
                tints: [[0.97, 0.97, 1.10], [1.06, 1.0, 0.93]],
            },
            // Night, neon and wet asphalt.
            Level::MeowWolf => Self {
                sun: toward(-0.7, 1.1, 0.3),
                sun_color: [1.35, 1.65, 2.9],
                sky: [0.34, 0.36, 0.86],
                ground: [0.22, 0.14, 0.30],
                backdrop: [0.008, 0.006, 0.02],
                exposure: 1.0,
                wet: 1.,
                lamps: 1.5,
                haze: 0.,
                tints: [[1.0, 0.95, 1.12], [1.02, 0.99, 1.02]],
            },
            // Mid-morning in the park.
            Level::WashPark => Self {
                sun: toward(-0.75, 1.1, -0.05),
                sun_color: [6.6, 5.8, 4.4],
                sky: [0.55, 0.78, 1.1],
                ground: [0.24, 0.28, 0.14],
                backdrop: [0.03, 0.04, 0.03],
                exposure: 0.56,
                wet: 0.,
                lamps: 0.,
                haze: 0.,
                tints: [[0.97, 1.0, 1.05], [1.03, 1.0, 0.94]],
            },
            _ => unreachable!(),
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Light {
    pub at: Pt,
    pub reach: f32,
    pub color: Pt,
    /// Whether it may throw shadows. Lights inside a body would only darken everything.
    pub casts: bool,
}
/// Matches the array size in common.glsl.
const MOST: usize = 24;
pub(super) fn light(p: V, h: f32, reach: f32, color: u32, power: f32) -> Light {
    let c = |shift: u32| (((color >> shift) & 255) as f32 / 255.).powf(2.2) * power;
    Light {
        at: pt(p, h),
        reach,
        color: [c(16), c(8), c(0)],
        casts: true,
    }
}
fn faint(l: Light) -> Light {
    Light { casts: false, ..l }
}
/// Lamps and signs that belong to the arena.
pub(super) fn fixed(
    s: &State,
    lamps: &[V],
    built: Option<&'static [(f32, f32, f32, f32, u32)]>,
) -> Vec<Light> {
    let k = Env::of(s.level).lamps;
    if k == 0. {
        return vec![];
    }
    let mut out: Vec<_> = lamps
        .iter()
        .map(|&p| light(p, 3.7, 9.5, 0xffb768, 11. * k))
        .collect();
    let own: &'static [(f32, f32, f32, f32, u32)] = match s.level {
        Level::Denver => &[
            (0., -12., 4., 15., 0xffa850),
            (-6., -12., 3., 10., 0xffb768),
            (6., -12., 3., 10., 0xffb768),
        ],
        Level::Coors => &[(0., -13., 6., 13., 0xffd9a0)],
        Level::RedRocks => &[
            (0., -17., 6., 16., 0xff9040),
            (-6., -15., 4., 11., 0xff3a7a),
            (6., -15., 4., 11., 0xffa030),
        ],
        Level::MeowWolf => &[
            (0., 5., 5., 14., 0x40fff0),
            (-7., 5., 6., 12., 0xff3080),
            (7., 5., 6., 12., 0x8040ff),
            (-13., -4., 5., 12., 0xff8030),
            (13., -4., 5., 12., 0x3090ff),
        ],
        _ => &[],
    };
    let signs = built.unwrap_or(own);
    let unit = s.plan().1;
    for &(x, z, h, reach, color) in signs {
        out.push(light(V(x, z) * unit, h, reach * 1.3, color, 16. * k));
    }
    out
}
/// Whether to draw a fighter in gold. It blinks for the last three seconds.
pub(super) fn gilded(p: &Player) -> bool {
    p.power > 0 && (p.power > 3 * HZ || p.power / 4 % 2 == 0)
}
/// Lights thrown by the fight, strongest claims first.
pub(super) fn fight(s: &State, sub_tick: f32, time: f32) -> Vec<Light> {
    let mut out = vec![];
    // A hit on a weakness lights up everything around the boss.
    for p in s.players.iter().filter(|p| p.weak > 0) {
        let u = (s.tick as f32 + sub_tick - p.weak as f32) / HZ as f32 / 0.4;
        if (0. ..1.).contains(&u) {
            let up = p.height + p.role.figure().tall * 0.6;
            out.push(light(p.p, up, 15., 0xffd23a, 95. * (1. - u)));
        }
    }
    for b in &s.shots {
        let dir = (b.end - b.p).unit();
        match b.kind {
            ROCKET => {
                let left = moves::descent(b, sub_tick);
                let flash = if left > 0. {
                    0.
                } else {
                    (1. + left * 3.).max(0.)
                };
                out.push(light(
                    b.end,
                    b.end_h + 2. + left.max(0.) * 4.,
                    14. + flash * 14.,
                    0xff7723,
                    55. + flash * 420.,
                ));
            }
            KETTLEBELL | AFUERA | FACT => {
                let (q, h) = moves::position(b, sub_tick);
                let (q, k, power) = match b.kind {
                    KETTLEBELL => (q + moves::swing(time) * (b.size - 1.31), tone(b.team), 25.),
                    AFUERA => (q, 0x258bff, 62.),
                    _ if b.style.is_multiple_of(4) => (q, tone(b.team), 7.),
                    _ => continue,
                };
                out.push(light(q, h + 1.85, 5., k, power));
            }
            7 => {
                let u = ((14. - b.time as f32 + sub_tick) / 14.).clamp(0., 1.);
                let big = b.p.0 >= RAID_RADIUS;
                out.push(light(
                    b.end,
                    b.end_h + 1.8 + u * 2.,
                    if big { 34. } else { 17. },
                    0xff9440,
                    (1. - u).powi(2) * if big { 420. } else { 190. },
                ));
            }
            4 => {
                let left = (b.time as f32 / ((b.end - b.p).len() * 1.4 + 2.)).min(1.);
                let q = b.end + (b.p - b.end) * left;
                out.push(light(
                    q - dir * 0.8,
                    1.3 + left * b.start_h,
                    9.,
                    0xff9038,
                    34.,
                ));
            }
            6 => out.push(light(b.end, b.end_h + 2., 16., 0xff4020, 16.)),
            FLAME => {
                let mid = b.p + (b.end - b.p) * 0.55;
                out.push(light(mid, b.start_h + 1.3, 11., 0xff8428, 46.));
            }
            _ => {}
        }
    }
    let mut last = None;
    for b in s.shots.iter().filter(|b| matches!(b.kind, 2 | 3)) {
        // One flash per trigger pull, not one per pellet.
        if last == Some(b.owner) {
            continue;
        }
        last = Some(b.owner);
        let dir = (b.end - b.p).unit();
        let power = if b.kind == 3 { 60. } else { 30. } * b.time as f32 / 3.;
        out.push(light(b.p + dir * 1.4, 1.2 + b.start_h, 8., 0xffb050, power));
    }
    for p in s.players.iter().filter(|p| p.flying && p.dead == 0) {
        let flicker = 0.85 + 0.15 * (time * 40. + p.id as f32).sin();
        out.push(faint(light(
            p.p,
            p.height + 0.2,
            6.,
            0x40a0ff,
            14. * flicker,
        )));
    }
    for p in s.players.iter().filter(|p| p.burn > 0) {
        let flicker = 0.8 + 0.2 * (time * 31. + p.id as f32).sin();
        out.push(faint(light(
            p.p,
            p.height + 1.2,
            6.,
            0xff8428,
            22. * flicker,
        )));
    }
    for p in s.players.iter().filter(|p| gilded(p)) {
        let pulse = 0.85 + 0.15 * (time * 9.).sin();
        out.push(faint(light(p.p, p.height + 1.3, 8., 0xffb52e, 26. * pulse)));
    }
    for d in s
        .drops
        .iter()
        .filter(|d| d.timer == 0 && d.kind != BAG_KIND)
    {
        out.push(faint(light(d.p, 0.9, 3.4, PICK[d.kind], 3.2)));
    }
    out
}
/// Keep what can reach the screen, preferring the fight over fixed lamps.
pub(super) fn choose(fight: Vec<Light>, fixed: &[Light], cam: V, span: V) -> Vec<Light> {
    let near = |l: &Light| {
        let q = screen(V(l.at[0], l.at[2]) - cam, 0.);
        q.0.abs() < span.0 * 0.5 + l.reach && q.1.abs() < span.1 * 0.5 + l.reach
    };
    let mut out: Vec<_> = fight.into_iter().filter(near).take(MOST - 8).collect();
    let mut lamps: Vec<_> = fixed.iter().copied().filter(near).collect();
    lamps.sort_by(|a, b| {
        let d = |l: &Light| (V(l.at[0], l.at[2]) - cam).len();
        d(a).total_cmp(&d(b))
    });
    out.extend(lamps.into_iter().take(MOST - out.len()));
    out
}
#[test]
fn light_list_fits_the_shader_and_leaves_room_for_lamps() {
    let lots = vec![light(V(1., 1.), 1., 5., 0xffffff, 1.); 60];
    let picked = choose(lots.clone(), &lots, V(0., 0.), V(40., 26.));
    assert_eq!(picked.len(), MOST);
    assert!(choose(lots, &[], V(500., 0.), V(40., 26.)).is_empty());
    for level in Level::ALL.into_iter().chain(Level::CAMPAIGN_ONLY) {
        let sun = Env::of(level).sun;
        assert!((sun.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 1e-4);
        assert!(sun[1] > 0.4, "low suns throw shadows across whole arenas");
    }
}
